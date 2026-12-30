import Foundation
import TimetableCore

/// Two replicas of one record diverge through real `MutationStamper` mutations. Times repeat on purpose, and
/// some cases give both replicas the same node, so node and byte tie-breaks are exercised.
func randomCases(_ db: TabulaDatabase) throws -> [J] {
    var rng = Rng(state: 0x7AB_0001)
    var out: [J] = []
    let words = ["alpha", "beta", "gamma", "úloha", "a/b", "quote\"d", "line\nbreak", "", "Z"]

    func childID(_ prefix: Int, _ rng: inout Rng) -> String {
        "DE5C0000-0000-4000-8000-000000000\(prefix)0\(rng.int(4) + 1)"
    }
    func mutate(_ r: inout [String: J], now: Int64, rng: inout Rng) {
        let meta = r["meta"]!.obj
        switch rng.int(14) {
        case 0: r["title"] = .string(rng.pick(words))
        case 1: r["notes"] = rng.chance(40) ? nil : .string(rng.pick(words))
        case 2: r["priority"] = .string(rng.pick(["low", "normal", "high", "urgent"]))
        case 3: r["due"] = rng.chance(30) ? nil
            : .object(["kind": .string("date"), "date": .string("2026-10-\(10 + rng.int(20))")])
        case 4: r["completedAt"] = r["completedAt"] == nil ? .integer(now) : nil
        case 5: r["durationMinutes"] = rng.chance(30) ? nil : .integer(Int64(rng.pick([25, 45, 60, 90])))
        case 6, 7, 8:
            let key = rng.chance(65) ? "subtasks" : "attachments"
            var list = r[key]!.arr
            let id = childID(key == "subtasks" ? 1 : 2, &rng)
            let index = list.firstIndex { $0.obj["id"] == .string(id) }
            if let index, rng.chance(35) {
                list.remove(at: index)
            } else if let index {
                var child = list[index].obj
                if rng.chance(50) { child["title"] = .string(rng.pick(words)) } else {
                    child["sortIndex"] = .integer(Int64(rng.int(5)))
                }
                list[index] = .object(child)
            } else {
                var child: [String: J] = ["id": .string(id), "meta": metaJSON(updated: clockString(0)),
                                          "title": .string(rng.pick(words)), "sortIndex": .integer(Int64(rng.int(5)))]
                if key == "attachments" { child["kind"] = .string("link"); child["url"] = .string("https://example.org/") }
                list.append(.object(child))
            }
            r[key] = .array(list)
        case 9, 10: var m = meta; m["isDeleted"] = .bool(true); r["meta"] = .object(m)
        case 11: var m = meta; m["isDeleted"] = .bool(false); r["meta"] = .object(m)
        case 12: r["kind"] = .string(rng.pick(["homework", "assignment", "todo"]))
        default: r["timetableID"] = rng.chance(50) ? nil : .string("7AB0DE30-0000-4000-8000-000000000001")
        }
    }

    for n in 0..<240 {
        var baseClock = HybridLogicalClock(node: 0x10)
        let seed = try J.object(taskRecord(["subtasks": .array([
            subtask(1, "one", sortIndex: 0, meta: metaJSON(updated: clockString(0))),
            subtask(2, "two", sortIndex: 1, meta: metaJSON(updated: clockString(0)))])]).obj).decoded(as: TaskItem.self)
        let base = try MutationStamper.stamp(old: nil, new: seed, clock: &baseClock, now: date(t0))
        let sameNode = rng.chance(20)
        var sides: [J] = []
        for side in 0..<2 {
            var clock = HybridLogicalClock(node: sameNode || side == 0 ? nodeA : nodeB, last: base.meta.updatedAt)
            var current = base
            for _ in 0..<(1 + rng.int(5)) {
                let now = t0 + 1000 * Int64(1 + rng.int(4))
                let next = try edited(current) { mutate(&$0, now: now, rng: &rng) }
                current = try MutationStamper.stamp(old: current, new: next, clock: &clock, now: date(now))
            }
            var record = try J(encoding: current).obj
            if rng.chance(25) { // a key from a newer app version, with or without its field clock
                let key = rng.pick(["futureFlag", "futureList"])
                record[key] = key == "futureList" ? .array([.integer(Int64(rng.int(3)))]) : .string(rng.pick(words))
                if rng.chance(70) {
                    var meta = record["meta"]!.obj, clocks = meta["fieldClocks"]!.obj
                    clocks[key] = meta["updatedAt"]!
                    meta["fieldClocks"] = .object(clocks)
                    record["meta"] = .object(meta)
                }
            }
            sides.append(.object(record))
        }
        out.append(try mergeCase("random task \(n)\(sameNode ? " (same node)" : "")", .task, sides[0], sides[1]))
    }

    /// Other entity types: each replica rewrites a few scalar fields.
    func other<E: SyncEntity>(_ label: String, _ entity: E, _ edits: [(String, [J?])]) throws {
        for n in 0..<20 {
            var sides: [J] = []
            let sameNode = rng.chance(20)
            for side in 0..<2 {
                var clock = HybridLogicalClock(node: sameNode || side == 0 ? nodeA : nodeB, last: entity.meta.updatedAt)
                var current = entity
                for _ in 0..<(1 + rng.int(4)) {
                    let now = entity.meta.updatedAt.physicalMillis + 1000 * Int64(1 + rng.int(3))
                    let (key, values) = rng.pick(edits)
                    let next = try edited(current) { r in
                        if rng.chance(8) {
                            var m = r["meta"]!.obj; m["isDeleted"] = .bool(!current.meta.isDeleted); r["meta"] = .object(m)
                        } else { r[key] = rng.pick(values) }
                    }
                    current = try MutationStamper.stamp(old: current, new: next, clock: &clock, now: date(now))
                }
                sides.append(try J(encoding: current))
            }
            out.append(try mergeCase("random \(label) \(n)", E.entityType, sides[0], sides[1]))
        }
    }
    try other("subject", db.subjects[0], [("name", [.string("A"), .string("Š")]), ("notes", [nil, .string("n")]),
                                          ("sortIndex", [nil, .integer(1), .integer(12)]),
                                          ("color", [.string("#112233"), .string("#AABBCCDD")])])
    try other("lesson", db.lessons[0], [("room", [nil, .string("101"), .string("Aula")]),
                                        ("teacher", [nil, .string("T")]),
                                        ("bringList", [.array([]), .array([.string("atlas")])])])
    try other("settings", db.settings, [("appearance", [.string("auto"), .string("dark")]),
                                        ("syncEnabled", [.bool(true), .bool(false)]),
                                        ("profile", [.string("secondary"), .string("other")])])
    return out
}
