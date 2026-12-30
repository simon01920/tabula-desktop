import Foundation
import TimetableCore

/// One replica of the `secondary` golden database, mutated only through `MutationStamper`.
struct Replica {
    var db: TabulaDatabase
    var clock: HybridLogicalClock
    var log: [J] = []
    var step: Int64 = 0

    init(_ base: TabulaDatabase, node: UInt64) {
        db = base
        clock = HybridLogicalClock(node: node, last: base.latestTimestamp)
    }

    /// Mutation n of either replica happens in the same millisecond, so node order decides conflicts.
    mutating func now() -> Date {
        step += 1
        return date(1_791_879_600_000 + step * 60_000)
    }
    mutating func note(_ op: String, _ type: EntityType, _ id: String) {
        log.append(.object(["n": .integer(step), "op": .string(op), "type": .string(type.rawValue), "id": .string(id)]))
    }

    mutating func edit<E: SyncEntity>(_ path: WritableKeyPath<TabulaDatabase, [E]>, _ id: String,
                                      op: String = "edit", _ change: (inout [String: J]) -> Void) throws {
        let index = db[keyPath: path].firstIndex { $0.id.uuidString == id }!
        let old = db[keyPath: path][index]
        let time = now()
        db[keyPath: path][index] = try MutationStamper.stamp(old: old, new: edited(old, change), clock: &clock, now: time)
        note(op, E.entityType, id)
    }

    mutating func delete<E: SyncEntity>(_ path: WritableKeyPath<TabulaDatabase, [E]>, _ id: String) throws {
        let index = db[keyPath: path].firstIndex { $0.id.uuidString == id }!
        let time = now()
        db[keyPath: path][index] = try MutationStamper.delete(db[keyPath: path][index], clock: &clock, now: time)
        note("delete", E.entityType, id)
    }

    mutating func create<E: SyncEntity>(_ path: WritableKeyPath<TabulaDatabase, [E]>, copying source: String,
                                        id: String, _ change: (inout [String: J]) -> Void) throws {
        let template = db[keyPath: path].first { $0.id.uuidString == source }!
        let entity = try edited(template) { $0["id"] = .string(id); change(&$0) }
        let time = now()
        db[keyPath: path].append(try MutationStamper.stamp(old: nil, new: entity, clock: &clock, now: time))
        note("create", E.entityType, id)
    }

    /// The mobile caller rule for completing a repeating task (DatabaseMutation.completeTask).
    mutating func complete(_ id: String) throws {
        let index = db.tasks.firstIndex { $0.id.uuidString == id }!
        let old = db.tasks[index]
        var done = old
        let time = now()
        done.completedAt = time
        db.tasks[index] = try MutationStamper.stamp(old: old, new: done, clock: &clock, now: time)
        note("complete", .task, id)
        if let next = old.nextOccurrence(createdAt: clock.last), !db.tasks.contains(where: { $0.id == next.id }) {
            db.tasks.append(try MutationStamper.stamp(old: nil, new: next, clock: &clock, now: time))
            note("createNextOccurrence", .task, next.id.uuidString)
        }
    }

    mutating func settings(_ change: (inout [String: J]) -> Void) throws {
        let time = now()
        db.settings = try MutationStamper.stamp(old: db.settings, new: edited(db.settings, change), clock: &clock, now: time)
        note("edit", .settings, db.settings.id.uuidString)
    }

    /// Injects keys of a newer app version at JSON level (the core keeps them in `unknownFields`).
    mutating func injectUnknown(_ change: (inout [String: J]) -> Void) throws {
        var root = try parse(db.encoded()).obj
        change(&root)
        db = try TabulaDatabase.decode(from: TabulaJSON.makeEncoder().encode(J.object(root)))
    }
}

func g(_ n: String) -> String { "7AB0DE30-0000-4000-8000-0000000000\(n)" }
func n(_ n: String) -> String { "DE5C0000-0000-4000-8000-0000000000\(n)" }

/// An absence of the occurrence (lesson, date); its ID is derived, so two devices create the same record.
func addAbsence(_ r: inout Replica, lesson: String, subject: String, on day: String) throws {
    let lessonID: Lesson.ID = try J.string(g(lesson)).decoded(as: Lesson.ID.self)
    let id = Absence.id(lessonID: lessonID, date: try J.string(day).decoded(as: LocalDate.self)).uuidString
    let time = r.now()
    let record: J = .object(["id": .string(id), "meta": metaJSON(updated: clockString(0)), "timetableID": .string(g("01")),
                             "lessonID": .string(g(lesson)), "date": .string(day), "subjectID": .string(g(subject))])
    r.db.absences.append(try MutationStamper.stamp(old: nil, new: record.decoded(as: Absence.self), clock: &r.clock, now: time))
    r.note("create", .absence, id)
}

func divergedReplicas(_ base: TabulaDatabase) throws -> (Replica, Replica) {
    var a = Replica(base, node: 0xA1), b = Replica(base, node: 0xB2)
    func s(_ v: String) -> J { .string(v) }

    // Local device
    try a.edit(\.tasks, g("42")) { $0["title"] = s("Vocabulary (local)") }
    try a.edit(\.tasks, g("43")) { $0["priority"] = s("high") }
    try a.edit(\.tasks, g("44")) { $0["notes"] = s("two pages") }
    try a.delete(\.tasks, g("45"))
    try a.edit(\.tasks, g("48")) { $0["completedAt"] = .integer(1_791_879_600_000) }
    try a.complete(g("49"))
    try a.edit(\.tasks, g("42")) {
        $0["subtasks"] = .array([.object(["id": s(n("11")), "meta": metaJSON(updated: clockString(0)),
                                          "title": s("page 1"), "sortIndex": .integer(0)])])
    }
    try a.create(\.tasks, copying: g("43"), id: n("A1")) { $0["title"] = s("New local task") }
    try a.create(\.tasks, copying: g("43"), id: n("A2")) { $0["title"] = s("Local task, then deleted") }
    try a.delete(\.tasks, n("A2"))
    try a.edit(\.exams, g("46")) { $0["topics"] = .array([s("alkanes"), s("alkenes"), s("alkynes")]) }
    try a.edit(\.exams, g("47")) { $0["room"] = s("101") }
    try a.delete(\.exams, g("51"))
    try a.edit(\.grades, g("56")) { $0["valueHundredths"] = .integer(200) }
    try a.delete(\.grades, g("57"))
    try a.create(\.grades, copying: g("58"), id: n("A3")) { $0["title"] = s("Local grade") }
    try a.edit(\.subjects, g("10")) { $0["defaultRoom"] = s("12") }
    try a.edit(\.subjects, g("11")) { $0["notes"] = s("local note") }
    try a.delete(\.subjects, g("16"))
    try a.edit(\.lessons, g("1C")) { $0["room"] = s("Aula") }
    try a.edit(\.lessons, g("1D")) { $0["teacher"] = s("Cover teacher") }
    try a.delete(\.lessons, g("20"))
    try a.create(\.lessons, copying: g("21"), id: n("A4")) { $0["notes"] = s("extra lesson") }
    try a.edit(\.breaks, g("3C")) { $0["name"] = s("Autumn holiday") }
    try a.delete(\.overrides, g("3E"))
    try a.edit(\.terms, g("0B")) { $0["name"] = s("Term 1") }
    try a.edit(\.timetables, g("01")) { $0["name"] = s("Local name") }
    try a.edit(\.bellSchedules, g("3D")) { $0["name"] = s("Short day") }
    try a.settings { $0["appearance"] = s("dark") }
    try addAbsence(&a, lesson: "22", subject: "11", on: "2026-10-13")
    try a.edit(\.tasks, g("4F")) { $0["title"] = s("Project draft 2") }
    try a.edit(\.tasks, g("53")) { $0["completedAt"] = .integer(1_791_879_600_000) }
    try a.delete(\.tasks, g("55"))

    // Remote device
    try b.edit(\.tasks, g("42")) { $0["title"] = s("Vocabulary (remote)") }
    try b.edit(\.tasks, g("43")) { $0["notes"] = s("remote note") }
    try b.delete(\.tasks, g("44"))
    try b.edit(\.tasks, g("45")) { $0["title"] = s("Edited after local delete") }
    try b.complete(g("49"))
    try b.edit(\.tasks, g("48")) { $0["priority"] = s("urgent") }
    try b.edit(\.tasks, g("42")) {
        $0["subtasks"] = .array([.object(["id": s(n("12")), "meta": metaJSON(updated: clockString(0)),
                                          "title": s("page 2"), "sortIndex": .integer(1)])])
    }
    try b.create(\.tasks, copying: g("44"), id: n("B1")) { $0["title"] = s("New remote task") }
    try b.edit(\.exams, g("46")) { $0["room"] = s("Lab 3") }
    try b.edit(\.exams, g("47")) { $0["topics"] = .array([s("cells")]) }
    try b.edit(\.exams, g("51")) { $0["notes"] = s("edited, delete wins only if later") }
    try b.edit(\.grades, g("56")) { $0["weightHundredths"] = .integer(200) }
    try b.edit(\.grades, g("57")) { $0["title"] = s("Retitled") }
    try b.create(\.grades, copying: g("60"), id: n("B2")) { $0["title"] = s("Grade of a subject deleted elsewhere") }
    try b.edit(\.subjects, g("10")) { $0["defaultTeacher"] = s("Remote teacher") }
    try b.edit(\.subjects, g("11")) { $0["notes"] = s("remote note") }
    try b.edit(\.subjects, g("12")) { $0["name"] = s("Renamed subject") }
    try b.delete(\.lessons, g("1C"))
    try b.edit(\.lessons, g("1D")) { $0["room"] = s("7") }
    try b.edit(\.lessons, g("20")) { $0["room"] = s("after local delete") }
    try b.edit(\.breaks, g("3C")) { $0["name"] = s("Holiday") }
    try b.edit(\.overrides, g("3F")) { $0["date"] = s("2026-10-22") }
    try b.create(\.breaks, copying: g("3C"), id: n("B3")) {
        $0["name"] = s("Day off"); $0["range"] = .object(["start": s("2026-11-16"), "end": s("2026-11-16")])
    }
    try b.edit(\.timetables, g("01")) { $0["emoji"] = s("🎓") }
    try b.settings { $0["hourCycle"] = s("h12") }
    try addAbsence(&b, lesson: "22", subject: "11", on: "2026-10-13")
    try addAbsence(&b, lesson: "23", subject: "14", on: "2026-10-13")
    try b.edit(\.tasks, g("4F")) { $0["due"] = .object(["kind": s("date"), "date": s("2026-10-28")]) }
    try b.edit(\.tasks, g("54")) { $0["completedAt"] = .integer(1_791_879_600_000) }
    try b.delete(\.tasks, g("50"))
    try b.complete(g("43"))

    try a.injectUnknown { root in
        root["futureWidgets"] = .array([.object(["id": s(n("C1")), "meta": metaJSON(updated: clockString(5000, 0xA1)),
                                                 "name": s("local widget")])])
        root["futureSetting"] = .object(["v": .integer(1)])
    }
    try b.injectUnknown { root in
        root["futureWidgets"] = .array([.object(["id": s(n("C2")), "meta": metaJSON(updated: clockString(6000, 0xB2)),
                                                 "name": s("remote widget")])])
        root["futureSetting"] = .object(["v": .integer(2)])
        root["tasks"] = .array(root["tasks"]!.arr.map { task in
            var t = task.obj
            if t["id"] == s(g("43")) { t["futureField"] = .array([.integer(1)]) }
            return .object(t)
        })
    }
    return (a, b)
}

/// The two post-merge clean-ups that live in the core, applied as the mobile app applies them.
func cleanUp(_ name: String, _ input: TabulaDatabase, nowMs: Int64, node: UInt64) throws -> J {
    var db = input
    var clock = HybridLogicalClock(node: node, last: input.latestTimestamp)
    let absences = AbsenceCounter.orphanedRecordIDs(in: db)
    for id in absences {
        let i = db.absences.firstIndex { $0.id == id }!
        db.absences[i] = try MutationStamper.delete(db.absences[i], clock: &clock, now: date(nowMs))
    }
    let grades = GradeAverage.orphanedRecordIDs(in: db)
    for id in grades {
        let i = db.grades.firstIndex { $0.id == id }!
        db.grades[i] = try MutationStamper.delete(db.grades[i], clock: &clock, now: date(nowMs))
    }
    return .object(["name": .string(name), "input": try parse(input.encoded()), "nowMs": .integer(nowMs),
                    "node": .string(hex(node)),
                    "expectedAbsenceIDs": .array(absences.map { .string($0.uuidString) }),
                    "expectedGradeIDs": .array(grades.map { .string($0.uuidString) }),
                    "expected": try parse(db.canonicalized().encoded())])
}

/// A small database (one timetable, two subjects, their grades and absences) for the clean-up cases.
func cleanUpCases(_ base: TabulaDatabase) throws -> [J] {
    var small = base
    small.subjects = base.subjects.filter { [g("10"), g("16")].contains($0.id.uuidString) }
    small.grades = base.grades.filter { [g("56"), g("60")].contains($0.id.uuidString) }
    small.bellSchedules = []; small.lessons = []; small.terms = []; small.breaks = []; small.overrides = []
    small.tasks = []; small.exams = []; small.reminderRules = []
    var seeded = Replica(small, node: 0xA1)
    try addAbsence(&seeded, lesson: "22", subject: "10", on: "2026-10-13")
    let now: Int64 = 1_791_900_000_000

    var out = [try cleanUp("nothing orphaned", seeded.db, nowMs: now, node: 0xC3)]
    var subjectGone = seeded
    try subjectGone.delete(\.subjects, g("10"))
    out.append(try cleanUp("deleted subject: its grades go, its absences stay", subjectGone.db, nowMs: now, node: 0xC3))
    var timetableGone = seeded
    try timetableGone.delete(\.timetables, g("01"))
    out.append(try cleanUp("deleted timetable: absences and grades go", timetableGone.db, nowMs: now, node: 0xC3))
    var other = Replica(seeded.db, node: 0xB2)
    try addAbsence(&other, lesson: "23", subject: "16", on: "2026-10-14")
    out.append(try cleanUp("absence added on one device, timetable deleted on the other",
                           try SyncMerge.merge(local: timetableGone.db, remote: other.db), nowMs: now, node: 0xC3))
    return out
}

/// Writes the diverged pair and the expected merge; returns the summary.
func databaseVectors(_ base: TabulaDatabase, baseBytes: Data, to out: URL) throws -> J {
    try check(try base.encoded() == baseBytes, "golden secondary database is not byte-stable in the core")
    let (a, b) = try divergedReplicas(base)
    let merged = try SyncMerge.merge(local: a.db, remote: b.db)
    let bytes = try merged.encoded()
    try check(try SyncMerge.merge(local: b.db, remote: a.db).encoded() == bytes, "database merge not commutative")
    try check(try SyncMerge.merge(local: merged, remote: a.db).encoded() == bytes, "database merge not absorbing (local)")
    try check(try SyncMerge.merge(local: merged, remote: b.db).encoded() == bytes, "database merge not absorbing (remote)")
    try a.db.encoded().write(to: out.appending(path: "secondary-merge.local.database.json"))
    try b.db.encoded().write(to: out.appending(path: "secondary-merge.remote.database.json"))
    try bytes.write(to: out.appending(path: "secondary-merge.merged.database.json"))
    var clock = HybridLogicalClock(node: a.clock.node, last: a.clock.last)
    let received = clock.receive(merged.latestTimestamp, now: date(1_791_900_000_000))
    print("database merge: \(a.log.count) local and \(b.log.count) remote mutations")
    return .object([
        "base": .string("../mobile-golden/secondary.database.json"),
        "local": .string("secondary-merge.local.database.json"),
        "remote": .string("secondary-merge.remote.database.json"),
        "expected": .string("secondary-merge.merged.database.json"),
        "localMutations": .array(a.log), "remoteMutations": .array(b.log),
        "expectedLatestTimestamp": .string(merged.latestTimestamp.stringValue),
        "receiveAfterMerge": .object(["node": .string(hex(a.clock.node)), "last": .string(a.clock.last.stringValue),
                                      "nowMs": .integer(1_791_900_000_000), "expected": .string(received.stringValue)]),
        "expectedOrphanedAbsenceIDs": .array(AbsenceCounter.orphanedRecordIDs(in: merged).map { .string($0.uuidString) }),
        "expectedOrphanedGradeIDs": .array(GradeAverage.orphanedRecordIDs(in: merged).map { .string($0.uuidString) }),
    ])
}
