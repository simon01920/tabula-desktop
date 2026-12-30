import Foundation
import TimetableCore

func stampCase<E: SyncEntity>(_ name: String, before: E?, after: E, node: UInt64, last: HLCTimestamp,
                              nowMs: Int64) throws -> J {
    var clock = HybridLogicalClock(node: node, last: last)
    let result = try MutationStamper.stamp(old: before, new: after, clock: &clock, now: date(nowMs))
    let old = try before.map { try J(encoding: $0) } ?? .null
    let new = try J(encoding: after)
    var changed: [J] = []
    if before != nil {
        for key in Set(old.obj.keys).union(new.obj.keys).sorted()
            where key != "id" && key != "meta" && old.obj[key] != new.obj[key] { changed.append(.string(key)) }
    }
    return .object([
        "name": .string(name), "type": .string(E.entityType.rawValue), "before": old, "after": new,
        "changedKeys": .array(changed), "nowMs": .integer(nowMs),
        "clock": .object(["node": .string(hex(node)), "last": .string(last.stringValue)]),
        "expected": try J(encoding: result), "expectedClockLast": .string(clock.last.stringValue),
    ])
}

func stamperCases(_ db: TabulaDatabase) throws -> [J] {
    var out: [J] = []
    let now = t0 + 3_600_000
    let last = db.latestTimestamp
    var scratch = HybridLogicalClock(node: nodeA) // prepares stamper inputs
    let task = try J.object(taskRecord(["subtasks": .array([
        subtask(1, "one", sortIndex: 0, meta: metaJSON(updated: clockString(0))),
        subtask(2, "two", sortIndex: 1, meta: metaJSON(updated: clockString(0)))]),
        "notes": .string("page 12")]).obj).decoded(as: TaskItem.self)

    func change<E: SyncEntity>(_ name: String, _ entity: E, at ms: Int64 = now, last l: HLCTimestamp? = nil,
                               _ edit: (inout [String: J]) throws -> Void) throws {
        out.append(try stampCase(name, before: entity, after: edited(entity, edit), node: nodeB, last: l ?? last,
                                 nowMs: ms))
    }
    out.append(try stampCase("create: task with subtasks (children created at t)", before: nil, after: task,
                             node: nodeA, last: last, nowMs: now))
    out.append(try stampCase("create: subject", before: nil, after: db.subjects[0], node: nodeA, last: .zero,
                             nowMs: now))
    let settings: AppSettings = try edited(AppSettings.untouchedDefaults) { $0["profile"] = .string("university") }
    out.append(try stampCase("create: settings stamps only non-default fields", before: nil, after: settings,
                             node: nodeA, last: .zero, nowMs: now))
    out.append(try stampCase("create: untouched settings stays untouched", before: nil,
                             after: AppSettings.untouchedDefaults, node: nodeA, last: .zero, nowMs: now))

    try change("no change: clock is not ticked", task) { _ in }
    try change("one field", task) { $0["title"] = .string("Renamed") }
    try change("several fields, one timestamp", task) {
        $0["title"] = .string("Renamed"); $0["priority"] = .string("urgent"); $0["completedAt"] = .integer(now)
    }
    try change("optional removed", task) { $0["notes"] = nil }
    try change("optional added", task) { $0["durationMinutes"] = .integer(45) }
    try change("meta supplied by the caller is ignored except isDeleted", task) {
        $0["title"] = .string("Renamed")
        $0["meta"] = metaJSON(created: clockString(999), updated: clockString(999), clocks: ["kind": clockString(999)])
    }
    try change("wall clock behind the entity's clocks", task, at: t0 - 60_000, last: .zero) {
        $0["title"] = .string("Past")
    }
    try change("same millisecond as the entity's clocks", task, at: t0, last: .zero) { $0["title"] = .string("Tie") }
    try change("delete (tombstone)", task) { $0["meta"] = metaJSON(updated: clockString(0), deleted: true) }
    let tombstone = try MutationStamper.stamp(
        old: task, new: edited(task) { $0["meta"] = metaJSON(updated: clockString(0), deleted: true) },
        clock: &scratch, now: date(now))
    try change("restore", tombstone, at: now + 1000) { $0["meta"] = metaJSON(updated: clockString(0)) }
    try change("edit a tombstone without restoring", tombstone, at: now + 1000) { $0["title"] = .string("Still gone") }

    func subtasks(_ record: inout [String: J], _ edit: (inout [J]) -> Void) {
        var list = record["subtasks"]!.arr
        edit(&list)
        record["subtasks"] = .array(list)
    }
    try change("child added", task) { r in
        subtasks(&r) { $0.append(subtask(3, "three", sortIndex: 2, meta: metaJSON(updated: clockString(0)))) }
    }
    try change("child field changed", task) { r in
        subtasks(&r) { var c = $0[0].obj; c["completedAt"] = .integer(now); $0[0] = .object(c) }
    }
    try change("child missing from the new array becomes a tombstone", task) { r in subtasks(&r) { $0.removeFirst() } }
    let childGone = try MutationStamper.stamp(old: task, new: edited(task) { r in subtasks(&r) { $0.removeFirst() } },
                                              clock: &scratch, now: date(now))
    try change("existing child tombstone is carried over", childGone, at: now + 1000) { r in
        r["title"] = .string("Renamed"); subtasks(&r) { $0.removeAll { $0.obj["meta"]!.obj["isDeleted"] == .bool(true) } }
    }

    try change("lesson: room and bring list", db.lessons[0]) {
        $0["room"] = .string("Aula"); $0["bringList"] = .array([.string("atlas")])
    }
    try change("bell schedule: periods is one field", db.bellSchedules[0]) {
        $0["periods"] = .array(Array($0["periods"]!.arr.dropLast()))
    }
    try change("settings edit", db.settings) { $0["appearance"] = .string("dark") }
    try change("grade", db.grades[0]) { $0["valueHundredths"] = .integer(300) }
    try change("exam: topics", db.exams[0]) { $0["topics"] = .array([.string("alkány")]) }
    return out
}

