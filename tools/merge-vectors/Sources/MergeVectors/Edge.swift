import Foundation
import TimetableCore

/// A record-merge case whose inputs are given to the core exactly as written (explicit nulls survive in the
/// vector). If the core rejects an input, the vector records `expectedError`.
func rawCase(_ name: String, _ a: J, _ b: J) throws -> J {
    let forward = try? mergeRecords(.task, a, b), backward = try? mergeRecords(.task, b, a)
    try check(forward == backward, "not commutative: \(name)")
    var out: [String: J] = ["name": .string(name), "type": .string("task"), "local": a, "remote": b]
    if let forward { out["expected"] = forward } else { out["expectedError"] = .bool(true) }
    return .object(out)
}

/// `record` with an explicit `"key": null`.
func withNull(_ record: J, _ key: String) -> J {
    var o = record.obj
    o[key] = .null
    return .object(o)
}

/// Explicit JSON null against a value and against an absent key, for a known optional field (the decoder
/// reads null as absent) and for an unknown key (null is a value).
func nullCases() throws -> [J] {
    let early = clockString(1000), late = clockString(2000, nodeB), tie = clockString(1000)
    func nulled(_ key: String, _ at: J) -> J { withNull(write([key: .null], at: at), key) }
    func absent(_ key: String, _ at: J) -> J { write([key: .null], at: at) } // `.null` removes the key
    var out: [J] = []
    for (key, value) in [("notes", J.string("value")), ("future", J.string("zzz")), ("future", J.integer(5)),
                         ("future", J.bool(true))] {
        let label = "\(key == "future" ? "unknown" : "known") key, \(try canonical(value))"
        out.append(try rawCase("null vs value on a clock tie: \(label)", nulled(key, tie), write([key: value], at: tie)))
        out.append(try rawCase("later null vs earlier value: \(label)", nulled(key, late), write([key: value], at: early)))
        out.append(try rawCase("later value vs earlier null: \(label)", nulled(key, early), write([key: value], at: late)))
    }
    for key in ["notes", "future"] {
        out.append(try rawCase("null vs absent on a clock tie: \(key)", nulled(key, tie), absent(key, tie)))
        out.append(try rawCase("later absent vs earlier null: \(key)", nulled(key, early), absent(key, late)))
        out.append(try rawCase("later null vs earlier absent: \(key)", nulled(key, late), absent(key, early)))
        out.append(try rawCase("identical records with an explicit null: \(key)", nulled(key, tie), nulled(key, tie)))
    }
    out.append(try rawCase("null in a required field is rejected", withNull(taskRecord(), "title"), taskRecord()))
    return out
}

/// Duplicate IDs inside one collection or child array. Both sides are whole collections.
func duplicateCases() throws -> [J] {
    func database(_ tasks: [J]) throws -> TabulaDatabase {
        try TabulaDatabase.decode(from: TabulaJSON.makeEncoder().encode(J.object([
            "schemaVersion": .integer(1), "settings": try J(encoding: AppSettings.untouchedDefaults),
            "tasks": .array(tasks)])))
    }
    func merged(_ a: [J], _ b: [J]) throws -> [J] {
        try parse(SyncMerge.merge(local: database(a), remote: database(b)).encoded()).obj["tasks"]!.arr
    }
    var out: [J] = []
    func add(_ name: String, _ a: [J], _ b: [J]) throws {
        let result = try merged(a, b)
        try check(try merged(b, a) == result, "duplicates not commutative: \(name)")
        out.append(.object(["name": .string(name), "type": .string("task"), "local": .array(a),
                            "remote": .array(b), "expected": .array(result)]))
    }
    let early = clockString(1000), late = clockString(2000, nodeB)
    let x = write(["title": .string("later title")], at: late), y = write(["notes": .string("earlier note")], at: early)
    try add("duplicate entity on one side, absent on the other", [x, y], [])
    try add("duplicate entity on one side, order reversed", [y, x], [])
    try add("duplicate entity on one side, record on the other", [x, y],
            [write(["priority": .string("high")], at: early)])
    try add("duplicates on both sides", [x, y], [y, x])
    try add("duplicate entity, one is a tombstone", [taskRecord(meta: metaJSON(updated: late, deleted: true)), y], [])

    let one = subtask(1, "one", sortIndex: 0, meta: metaJSON(updated: clockString(0)))
    let renamed = subtask(1, "renamed", sortIndex: 0, meta: metaJSON(updated: late, clocks: ["title": late]))
    let doubled = taskRecord(["subtasks": .array([one, renamed])])
    try add("duplicate subtask, task only on one side", [doubled], [])
    try add("duplicate subtask, identical task on both sides", [doubled], [doubled])
    try add("duplicate subtask, the other side differs", [doubled],
            [write(["title": .string("other side")], at: early)])
    try add("duplicate subtask, the other side holds it once", [doubled],
            [taskRecord(["subtasks": .array([one])], meta: metaJSON(updated: early))])
    return out
}

/// name → UUID for every frozen derived-ID scheme; the UUIDs come from the public Swift functions.
func derivedIDCases() throws -> [J] {
    var out: [J] = []
    func add(_ scheme: String, _ name: String, _ uuid: String) {
        out.append(.object(["scheme": .string(scheme), "name": .string(name), "expected": .string(uuid)]))
    }
    func id<E>(_ n: Int, _ type: E.Type = E.self) throws -> EntityID<E> {
        try J.string("DE5C0000-0000-4000-8000-000000000\(300 + n)").decoded(as: EntityID<E>.self)
    }
    func day(_ s: String) throws -> LocalDate { try J.string(s).decoded(as: LocalDate.self) }
    func time(_ s: String) throws -> LocalTime { try J.string(s).decoded(as: LocalTime.self) }

    for n in 1...6 {
        let task: TaskItem.ID = try id(n)
        add("taskNext", "tabula.task.next.v1|\(task.uuidString)", TaskItem.nextOccurrenceID(after: task).uuidString)
    }
    for n in 7...8 {
        let children = (1...4).map { i in
            J.object(["id": .string("DE5C0000-0000-4000-8000-000000000\(400 + n * 10 + i)"),
                      "meta": metaJSON(updated: clockString(0)), "title": .string("step \(i)"), "sortIndex": .integer(Int64(i))])
        }
        var record = taskRecord(["subtasks": .array(children), "due": .object(["kind": .string("date"), "date": .string("2026-10-13")]),
                                 "repeatRule": .object(["frequency": .string("daily"), "interval": .integer(1), "weekdays": .array([])])]).obj
        record["id"] = .string("DE5C0000-0000-4000-8000-000000000\(300 + n)")
        let task = try J.object(record).decoded(as: TaskItem.self)
        let next = task.nextOccurrence(createdAt: .zero)!
        for (old, new) in zip(task.subtasks, next.subtasks) {
            add("subtaskNext", "tabula.subtask.next.v1|\(next.id.uuidString)|\(old.id.uuidString)", new.id.uuidString)
        }
    }
    let dates = ["2026-10-13", "2026-12-31", "2027-01-01", "2028-02-29", "2026-03-05", "2030-09-30"]
    for (n, d) in dates.enumerated() {
        let lesson: Lesson.ID = try id(n + 20)
        add("absence", "tabula.absence.v1|\(lesson.uuidString)|\(d)", Absence.id(lessonID: lesson, date: try day(d)).uuidString)
    }
    for (n, d) in dates.enumerated() {
        let exam: Exam.ID = try id(n + 40)
        let start = ["08:00", "00:00", "23:15", "15:45", "09:05", "17:30"][n]
        let session = StudySession(date: try day(d), start: try time(start), end: try time("23:59"))
        for attempt in [0, 1 + n % 3 * 5] {
            let name = "tabula.study.v1|\(exam.uuidString)|\(d)|\(start)" + (attempt > 0 ? "|\(attempt)" : "")
            add("study", name, session.taskID(examID: exam, attempt: attempt).uuidString)
        }
    }
    return out
}
