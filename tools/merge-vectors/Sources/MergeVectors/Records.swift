import Foundation
import TimetableCore

let collectionKeys: [EntityType: String] = [
    .task: "tasks", .subject: "subjects", .lesson: "lessons", .bellSchedule: "bellSchedules", .settings: "settings",
    .exam: "exams", .grade: "grades", .timetable: "timetables", .absence: "absences",
]

/// A database holding just one record, so that unknown keys go through the public database API.
func wrap(_ type: EntityType, _ record: J) throws -> TabulaDatabase {
    var root: [String: J] = ["schemaVersion": .integer(1),
                             "settings": try J(encoding: AppSettings.untouchedDefaults)]
    let key = collectionKeys[type]!
    root[key] = type == .settings ? record : .array([record])
    return try TabulaDatabase.decode(from: TabulaJSON.makeEncoder().encode(J.object(root)))
}

func unwrap(_ type: EntityType, _ db: TabulaDatabase) throws -> J {
    let value = try parse(db.encoded()).obj[collectionKeys[type]!]!
    return type == .settings ? value : value.arr[0]
}

/// The record as the mobile app would write it back.
func stored(_ type: EntityType, _ record: J) throws -> J { try unwrap(type, wrap(type, record)) }

func mergeRecords(_ type: EntityType, _ a: J, _ b: J) throws -> J {
    try unwrap(type, SyncMerge.merge(local: wrap(type, a), remote: wrap(type, b)))
}

/// One vector. Fails if the core's merge is not commutative and absorbing on this input.
func mergeCase(_ name: String, _ type: EntityType, _ a: J, _ b: J) throws -> J {
    let local = try stored(type, a), remote = try stored(type, b)
    let merged = try mergeRecords(type, local, remote)
    try check(try mergeRecords(type, remote, local) == merged, "not commutative: \(name)")
    try check(try mergeRecords(type, merged, local) == merged, "not absorbing (local): \(name)")
    try check(try mergeRecords(type, merged, remote) == merged, "not absorbing (remote): \(name)")
    return .object(["name": .string(name), "type": .string(type.rawValue), "local": local, "remote": remote,
                    "expected": merged])
}

// MARK: - Hand-made rule cases

let t0: Int64 = 1_791_273_600_000
let nodeA: UInt64 = 0x0000_0000_0000_00AA, nodeB: UInt64 = 0x0000_0000_0000_00BB
func clockString(_ offset: Int64, _ node: UInt64 = nodeA, _ logical: UInt32 = 0) -> J {
    .string(stamp(t0 + offset, logical, node).stringValue)
}
func metaJSON(created: J = clockString(0), updated: J, deleted: Bool = false, clocks: [String: J] = [:]) -> J {
    .object(["createdAt": created, "updatedAt": updated, "isDeleted": .bool(deleted), "fieldClocks": .object(clocks)])
}

let taskID = "DE5C0000-0000-4000-8000-000000000001"
func taskRecord(_ fields: [String: J] = [:], meta: J = metaJSON(updated: clockString(0))) -> J {
    var record: [String: J] = ["id": .string(taskID), "meta": meta, "title": .string("Worksheet"),
                               "kind": .string("homework"), "priority": .string("normal"),
                               "subtasks": .array([]), "attachments": .array([])]
    for (key, value) in fields { record[key] = value == .null ? nil : value }
    return .object(record)
}
/// The base task with `fields` written at `at` (every given key, `.null` = removed, gets that clock).
func write(_ fields: [String: J], at: J, deleted: Bool = false) -> J {
    var clocks: [String: J] = [:]
    for key in fields.keys { clocks[key] = at }
    return taskRecord(fields, meta: metaJSON(updated: at, deleted: deleted, clocks: clocks))
}

func subtask(_ n: Int, _ title: String, sortIndex: Int, meta: J) -> J {
    .object(["id": .string("DE5C0000-0000-4000-8000-00000000010\(n)"), "meta": meta, "title": .string(title),
             "sortIndex": .integer(Int64(sortIndex))])
}
func attachment(_ n: Int, _ title: String, meta: J) -> J {
    .object(["id": .string("DE5C0000-0000-4000-8000-00000000020\(n)"), "meta": meta, "kind": .string("link"),
             "title": .string(title), "url": .string("https://example.org/a/b?x=1"), "sortIndex": .integer(0)])
}

func ruleCases() throws -> [J] {
    var out: [J] = []
    func add(_ name: String, _ a: J, _ b: J) throws { out.append(try mergeCase(name, .task, a, b)) }
    let early = clockString(1000), late = clockString(2000, nodeB)

    try add("identical records", taskRecord(), taskRecord())
    try add("different fields", write(["title": .string("A")], at: early),
            write(["priority": .string("high")], at: late))
    try add("same field, later clock wins (local earlier)", write(["title": .string("zzz")], at: early),
            write(["title": .string("aaa")], at: late))
    try add("same field, later clock wins (local later)", write(["title": .string("zzz")], at: late),
            write(["title": .string("aaa")], at: early))
    try add("same ms, logical counter decides", write(["title": .string("zzz")], at: clockString(1000, nodeB, 1)),
            write(["title": .string("aaa")], at: clockString(1000, nodeA, 2)))
    try add("same ms and logical, node decides", write(["title": .string("zzz")], at: clockString(1000, nodeA)),
            write(["title": .string("aaa")], at: clockString(1000, nodeB)))

    let tie = clockString(1000)
    let pairs: [(String, String, J, J)] = [
        ("strings", "title", .string("alpha"), .string("beta")),
        ("string prefix (closing quote sorts before letters)", "title", .string("ab"), .string("abc")),
        ("string prefix before space", "title", .string("ab"), .string("ab c")),
        ("non-ASCII compares as raw UTF-8", "title", .string("zebra"), .string("úloha")),
        ("control character is escaped", "title", .string("a\nb"), .string("a b")),
        ("quote is escaped", "title", .string("a\"b"), .string("a#b")),
        ("slash is not escaped", "title", .string("a/b"), .string("a.b")),
        ("numbers compare as text", "durationMinutes", .integer(45), .integer(120)),
        ("arrays", "xList", .array([.integer(1), .integer(2)]), .array([.integer(1)])),
        ("number vs string", "xAny", .integer(9), .string("1")),
        ("bools: true vs false", "xAny", .bool(true), .bool(false)),
        ("objects", "due", .object(["kind": .string("date"), "date": .string("2026-10-14")]),
         .object(["kind": .string("date"), "date": .string("2026-10-13")])),
    ]
    for (label, key, x, y) in pairs {
        try add("clock tie, bytes decide: \(label)", write([key: x], at: tie), write([key: y], at: tie))
    }

    try add("bool vs absent on a clock tie (absent loses)", write(["xAny": .bool(false)], at: tie), write(["xAny": .null], at: tie))
    try add("later absent beats an earlier bool", write(["xAny": .bool(true)], at: early), write(["xAny": .null], at: late))

    try add("absent beats value with a later clock", write(["notes": .string("old")], at: early),
            write(["notes": .null], at: late))
    try add("value beats absent with a later clock", write(["notes": .null], at: early),
            write(["notes": .string("new")], at: late))
    try add("absent loses a clock tie", write(["notes": .null], at: tie), write(["notes": .string("kept")], at: tie))
    try add("field absent on one side without a field clock (clock = createdAt)", taskRecord(),
            write(["notes": .string("added")], at: early))
    try add("createdAt differs: the later one is the default clock",
            taskRecord(["title": .string("first")], meta: metaJSON(created: early, updated: early)),
            taskRecord(["title": .string("second")], meta: metaJSON(created: late, updated: late)))

    try add("delete wins over an earlier edit", write(["title": .string("edited")], at: early),
            taskRecord(meta: metaJSON(updated: late, deleted: true)))
    try add("later edit resurrects, keeps all fields", taskRecord(meta: metaJSON(updated: early, deleted: true)),
            write(["title": .string("edited later")], at: late))
    try add("delete clock equal to live clock keeps the delete", taskRecord(meta: metaJSON(updated: tie, deleted: true)),
            write(["title": .string("same instant")], at: tie))
    try add("delete and live differ only by node: higher node is later",
            taskRecord(meta: metaJSON(updated: clockString(1000, nodeA), deleted: true)),
            write(["title": .string("node B")], at: clockString(1000, nodeB)))
    try add("both deleted, field values still merge", write(["title": .string("x")], at: early, deleted: true),
            write(["priority": .string("low")], at: late, deleted: true))

    let base = metaJSON(updated: clockString(0))
    func tasks(_ subtasks: [J] = [], _ attachments: [J] = [], updated: J = clockString(0)) -> J {
        taskRecord(["subtasks": .array(subtasks), "attachments": .array(attachments)], meta: metaJSON(updated: updated))
    }
    let s1 = subtask(1, "one", sortIndex: 0, meta: base), s2 = subtask(2, "two", sortIndex: 1, meta: base)
    try add("subtasks: disjoint children are united", tasks([s1], updated: early), tasks([s2], updated: late))
    try add("subtasks: ordered by sortIndex then id", tasks([subtask(3, "c", sortIndex: 1, meta: base), s2]),
            tasks([subtask(4, "d", sortIndex: -1, meta: base), s1]))
    try add("subtasks: same child, different fields",
            tasks([subtask(1, "renamed", sortIndex: 0, meta: metaJSON(updated: early, clocks: ["title": early]))]),
            tasks([subtask(1, "one", sortIndex: 7, meta: metaJSON(updated: late, clocks: ["sortIndex": late]))]))
    try add("subtasks: child delete after edit",
            tasks([subtask(1, "edited", sortIndex: 0, meta: metaJSON(updated: early, clocks: ["title": early]))]),
            tasks([subtask(1, "one", sortIndex: 0, meta: metaJSON(updated: late, deleted: true))]))
    try add("subtasks: child edit after delete resurrects",
            tasks([subtask(1, "one", sortIndex: 0, meta: metaJSON(updated: early, deleted: true))]),
            tasks([subtask(1, "edited", sortIndex: 0, meta: metaJSON(updated: late, clocks: ["title": late]))]))
    try add("subtasks: tombstone present on one side only is kept",
            tasks([subtask(1, "gone", sortIndex: 0, meta: metaJSON(updated: early, deleted: true))]), tasks([s2]))
    try add("attachments: union and same child merge",
            tasks([], [attachment(1, "syllabus", meta: base), attachment(2, "local", meta: base)]),
            tasks([], [attachment(1, "syllabus v2", meta: metaJSON(updated: late, clocks: ["title": late]))]))
    try add("deleted task still set-merges its children",
            taskRecord(["subtasks": .array([s1])], meta: metaJSON(updated: late, deleted: true)), tasks([s2]))

    try add("unknown keys on both sides are all kept",
            write(["futureA": .object(["b": .integer(1), "a": .array([.string("x/y")])])], at: early),
            write(["futureB": .string("ž")], at: late))
    try add("same unknown key, later clock wins", write(["future": .integer(1)], at: late),
            write(["future": .integer(2)], at: early))
    try add("unknown key without a field clock loses to a written one", taskRecord(["future": .string("z")]),
            write(["future": .string("a")], at: early))
    try add("unknown key removed later", write(["future": .integer(1)], at: early),
            write(["future": .null], at: late))
    var newerChild = s1.obj
    newerChild["futureChild"] = .integer(3)
    try add("unknown key on a child", tasks([.object(newerChild)]),
            tasks([subtask(1, "renamed", sortIndex: 0, meta: metaJSON(updated: late, clocks: ["title": late]))]))

    let settings = try J(encoding: AppSettings.untouchedDefaults).obj
    var s = settings, u = settings
    s["profile"] = .string("university")
    s["meta"] = metaJSON(created: .string(HLCTimestamp.zero.stringValue), updated: early, clocks: ["profile": early])
    u["syncEnabled"] = .bool(false)
    u["meta"] = metaJSON(created: .string(HLCTimestamp.zero.stringValue), updated: late, clocks: ["syncEnabled": late])
    out.append(try mergeCase("settings: edits on top of untouched defaults", .settings, .object(s), .object(u)))
    out += try nullCases()
    return out
}
