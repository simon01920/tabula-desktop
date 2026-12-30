import Foundation
import TimetableCore

// MARK: - Results lines, as specified in tests/fixtures/README.md

/// A value that can stand in one column of a results line.
protocol Column { var column: String { get } }

extension String: Column { var column: String { self } }
extension Int: Column { var column: String { String(self) } }
extension Bool: Column { var column: String { self ? "1" : "0" } }
/// Durations in seconds are written as whole nanoseconds.
extension Double: Column { var column: String { String(Int((self * 1_000_000_000).rounded())) } }
/// Instants are written as whole milliseconds since 1970.
extension Date: Column { var column: String { String(Int((timeIntervalSince1970 * 1_000).rounded())) } }
extension UUID: Column { var column: String { uuidString } }
extension EntityID: Column { var column: String { uuidString } }
extension LocalDate: Column { var column: String { isoString } }
extension LocalTime: Column { var column: String { isoString } }
extension OccurrenceID: Column { var column: String { rawValue } }
extension DayKey: Column {
    var column: String {
        switch self {
        case .weekday(let weekday): "w\(weekday.rawValue)"
        case .cycleDay(let index): "c\(index)"
        }
    }
}
/// A missing value is an empty column.
extension Optional: Column where Wrapped: Column { var column: String { map(\.column) ?? "" } }
extension Array: Column where Element: Column { var column: String { map(\.column).joined(separator: ";") } }

func row(_ tag: String, _ columns: any Column...) -> String {
    columns.reduce(tag) { line, value in line + "|" + value.column }
}

private func dayLine(_ resolution: DayResolution) -> String {
    let day = resolution.schedule
    return row("D", day.date, day.dayKey, day.cycleWeek, day.cycleLabel, day.isSchoolDay, day.activeBreakID,
               day.cancellingOverrideID, day.bellScheduleID, day.termID, resolution.naturalDayKey,
               resolution.naturalCycleWeek, resolution.followDayOverrideID, resolution.bellScheduleOverrideID)
}

private func lessonLine(_ lesson: ResolvedLesson) -> String {
    row("L", lesson.id, lesson.startTime, lesson.endTime, lesson.start, lesson.end, lesson.subject.name,
        lesson.subject.shortName, lesson.periodID, lesson.periodLabel, lesson.periodNumber, lesson.periodSpan, lesson.room,
        lesson.building, lesson.teacher, lesson.lessonType?.rawValue, lesson.notes, lesson.bringList, lesson.status.rawValue,
        lesson.appliedOverrideIDs)
}

private func warningLine(_ warning: ResolutionWarning) -> String {
    row("W", warning.kind.rawValue, warning.date, warning.occurrenceID, warning.lessonID, warning.overrideID,
        warning.supersededByID, warning.periodID, warning.bellScheduleID, warning.subjectID)
}

/// Seven days from `start`; each day is its D line followed by its L, K, M and W lines.
func weekLines(_ start: LocalDate, _ resolver: ScheduleResolver) -> [String] {
    (0..<7).flatMap { offset -> [String] in
        let resolution = resolver.resolution(for: start.adding(days: offset))
        var lines = [dayLine(resolution)]
        lines += resolution.schedule.entries.map(lessonLine)
        lines += resolution.schedule.conflicts.map { row("K", $0.kind.rawValue, $0.date, $0.occurrenceIDs) }
        lines += resolution.changes.map { row("M", $0.occurrenceID, $0.reasons.map(\.rawValue)) }
        lines += resolution.warnings.map(warningLine)
        return lines
    }
}

/// The resolver sections of a results file: `scenario`, `weekCurrent`, `weekNext`, `week3`…, `templateConflicts`, `nowNext`.
func results(_ db: TabulaDatabase, timetableID: String?, zone: String, nowMs: Int64, today: String, firstWeekday: Int,
             weeks: Int) throws -> [String: [String]] {
    let context = CalendarContext(settings: db.settings, deviceTimeZone: TimeZone(identifier: zone)!,
                                  localeFirstWeekday: try J.integer(Int64(firstWeekday)).decoded(as: Weekday.self))
    let todayDate = try J.string(today).decoded(as: LocalDate.self)
    let all = ScheduleResolver.all(database: db, context: context)
    let resolver = timetableID.map { id in all.first { $0.timetable.id.uuidString == id }! } ?? all[0]
    let start = context.startOfWeek(containing: todayDate)
    let now = resolver.nowAndNext(at: date(nowMs))
    var sections: [String: [String]] = [
        "scenario": [row("S", zone, date(nowMs), todayDate, firstWeekday, resolver.timetable.id)],
        "templateConflicts": ConflictDetector.templateConflicts(in: resolver).map {
            row("Q", $0.dayKey, $0.cycleWeek, $0.lessonIDs)
        },
        "nowNext": [row("N", now.at, "\(now.state)", now.current?.id, now.remaining, now.next?.id, now.untilNext)],
    ]
    for i in 0..<weeks {
        let key = i == 0 ? "weekCurrent" : i == 1 ? "weekNext" : "week\(i + 1)"
        sections[key] = weekLines(start.adding(days: 7 * i), resolver)
    }
    return sections
}

/// Proves the formatting above against the mobile golden files before it is used for new ones.
func checkFormat(_ fixtures: URL) throws {
    for name in ["elementary", "secondary", "secondary-en", "university", "university-uk", "preview"] {
        let golden = try parse(Data(contentsOf: fixtures.appending(path: "mobile-golden/\(name).results.json"))).obj
        let db = try TabulaDatabase.decode(from: Data(contentsOf: fixtures.appending(path: "mobile-golden/\(name).database.json")))
        let s = golden["scenario"]!.arr[0].stringValue!.split(separator: "|").map(String.init)
        let mine = try results(db, timetableID: nil, zone: s[1], nowMs: Int64(s[2])!, today: s[3],
                               firstWeekday: Int(s[4])!, weeks: 2)
        for (key, lines) in mine {
            try check(golden[key] == J.array(lines.map { .string($0) }), "\(name) \(key) differs from the mobile results")
        }
        print("format check \(name): \(mine.keys.sorted().joined(separator: ", ")) equal the mobile results")
    }
}

// MARK: - Day-cycle database

func cycleID(_ n: Int) -> String {
    let s = String(n)
    return "DC000000-0000-4000-8000-" + String(repeating: "0", count: 12 - s.count) + s
}

/// A synthetic secondary-style database with two day-cycle timetables (one pauses on breaks, one does not).
func dayCycleDatabase(_ base: TabulaDatabase) throws -> TabulaDatabase {
    let root = try parse(base.encoded()).obj
    let meta = metaJSON(updated: clockString(0))
    let subjects = Array(root["subjects"]!.arr.prefix(6)), bells = root["bellSchedules"]!.arr
    let weekdays = J.array((1...5).map { .integer($0) })
    var timetables: [J] = [], allSubjects: [J] = [], allBells: [J] = [], lessons: [J] = []

    for t in 0..<2 {
        let offset = t * 1000, timetable = cycleID(offset + 1)
        var bellIDs: [String] = []
        for (i, bell) in bells.enumerated() {
            var b = bell.obj
            bellIDs.append(cycleID(offset + 10 + i))
            b["id"] = .string(bellIDs[i]); b["timetableID"] = .string(timetable); b["meta"] = meta
            allBells.append(.object(b))
        }
        var subjectIDs: [J] = []
        for (i, subject) in subjects.enumerated() {
            var s = subject.obj
            subjectIDs.append(.string(cycleID(offset + 20 + i)))
            s["id"] = subjectIDs[i]; s["timetableID"] = .string(timetable); s["meta"] = meta
            allSubjects.append(.object(s))
        }
        let periods = bells[0].obj["periods"]!.arr.map { $0.obj["id"]! }
        for day in 1...6 {
            for p in 0..<(3 + day % 3) {
                if day == 3 && p == 3 { continue } // covered by the two-period lesson before it
                lessons.append(.object([
                    "id": .string(cycleID(offset + 100 * day + p)), "meta": meta, "timetableID": .string(timetable),
                    "subjectID": subjectIDs[(day + p) % 6], "bringList": .array([]),
                    "occurrence": .object(["day": .object(["kind": .string("cycleDay"), "index": .integer(Int64(day))])]),
                    "slot": .object(["kind": .string("period"), "periodID": periods[p],
                                     "span": .integer(day == 3 && p == 2 ? 2 : 1)]),
                    "validity": .object(["kind": .string("always")]),
                ]))
            }
        }
        var rotation: [String: J] = [
            "length": .integer(6), "schoolDays": weekdays, "skipsBreaks": .bool(t == 0),
            // Both anchors fall on a weekend: Saturday for A, Sunday for B.
            "anchorDate": .string(t == 0 ? "2026-10-17" : "2026-10-18"), "anchorIndex": .integer(t == 0 ? 1 : 4),
        ]
        if t == 0 { rotation["labels"] = .array((1...6).map { .string("D\($0)") }) }
        var table = root["timetables"]!.arr[0].obj
        table["id"] = .string(timetable); table["meta"] = meta; table["sortIndex"] = .integer(Int64(t))
        table["name"] = .string(t == 0 ? "Day cycle – breaks pause" : "Day cycle – breaks count")
        table["emoji"] = nil
        table["rotation"] = .object(["kind": .string("dayCycle"), "dayCycle": .object(rotation)])
        table["timeStructure"] = .object(["kind": .string("bellSchedule"), "defaultID": .string(bellIDs[0]),
                                          "perWeekday": .object([:])])
        timetables.append(.object(table))
    }
    func holiday(_ n: Int, _ name: String, _ from: String, _ to: String) -> J {
        .object(["id": .string(cycleID(n)), "meta": meta, "kind": .string("holiday"), "name": .string(name),
                 "range": .object(["start": .string(from), "end": .string(to)])])
    }
    var settings = root["settings"]!.obj
    settings["activeTimetableID"] = .string(cycleID(1))

    var new: [String: J] = [
        "schemaVersion": .integer(1), "settings": .object(settings), "timetables": .array(timetables),
        "subjects": .array(allSubjects), "bellSchedules": .array(allBells), "lessons": .array(lessons),
        "breaks": .array([holiday(2001, "School day off", "2026-10-07", "2026-10-07"),
                          holiday(2002, "Autumn holiday", "2026-10-29", "2026-10-30")]),
    ]
    func build(_ overrides: [J]) throws -> TabulaDatabase {
        new["overrides"] = .array(overrides)
        return try TabulaDatabase.decode(from: TabulaJSON.makeEncoder().encode(J.object(new))).canonicalized()
    }
    var n = 3000
    func change(_ day: String, _ value: [String: J]) -> J {
        n += 1
        return .object(["id": .string(cycleID(n)), "meta": meta, "timetableID": .string(cycleID(1)),
                        "date": .string(day), "change": .object(value)])
    }
    func follow(_ index: Int) -> [String: J] {
        ["kind": .string("followDay"), "day": .object(["kind": .string("cycleDay"), "index": .integer(Int64(index))])]
    }
    var overrides = [
        change("2026-10-13", follow(3)),
        change("2026-10-24", follow(1)), // a Saturday becomes a school day
        change("2026-10-21", ["kind": .string("useBellSchedule"), "bellScheduleID": .string(cycleID(11))]),
    ]
    // Cancel and modify whatever falls on two dates, so the lesson IDs match the cycle day.
    let resolver = ScheduleResolver.all(database: try build(overrides),
                                        context: CalendarContext(timeZoneIdentifier: "Europe/Bratislava", firstWeekday: .monday)!)[0]
    func lessonID(on day: String) throws -> J {
        let entry = resolver.day(try J.string(day).decoded(as: LocalDate.self)).entries[0]
        return .string(String(entry.id.rawValue.split(separator: ":")[1]))
    }
    overrides.append(change("2026-10-20", ["kind": .string("cancelLesson"), "lessonID": try lessonID(on: "2026-10-20")]))
    overrides.append(change("2026-11-03", ["kind": .string("modifyLesson"), "lessonID": try lessonID(on: "2026-11-03"),
                                           "patch": .object(["room": .string("Aula")])]))
    return try build(overrides)
}

// MARK: - Warnings and conflicts database

func warningID(_ n: Int) -> String {
    let s = String(n)
    return "DF000000-0000-4000-8000-" + String(repeating: "0", count: 12 - s.count) + s
}

/// A synthetic database, without rotation, that makes the resolver report every warning and conflict kind.
func warningsDatabase(_ base: TabulaDatabase) throws -> TabulaDatabase {
    let root = try parse(base.encoded()).obj
    let meta = metaJSON(updated: clockString(0))
    let timetable = J.string(warningID(1)), otherTimetable = J.string(warningID(2))
    let gone = J.string(warningID(999)) // referenced, never defined

    // Bell schedule A: the secondary default. B: its first five periods under new IDs.
    let source = root["bellSchedules"]!.arr[0].obj
    var full = source, short = source
    full["id"] = .string(warningID(10)); short["id"] = .string(warningID(11))
    full["timetableID"] = timetable; short["timetableID"] = timetable
    full["meta"] = meta; short["meta"] = meta
    short["periods"] = .array(source["periods"]!.arr.prefix(5).enumerated().map { i, period in
        var p = period.obj
        p["id"] = .string(warningID(20 + i))
        return .object(p)
    })
    let periods = source["periods"]!.arr.map { $0.obj["id"]! }

    var table = root["timetables"]!.arr[0].obj
    table["id"] = timetable; table["meta"] = meta; table["emoji"] = nil
    table["name"] = .string("Warnings and conflicts")
    table["rotation"] = .object(["kind": .string("none")])
    // Tuesday uses the short schedule, Wednesday one that does not exist.
    table["timeStructure"] = .object(["kind": .string("bellSchedule"), "defaultID": .string(warningID(10)),
                                      "perWeekday": .object(["2": .string(warningID(11)), "3": gone])])

    var subject = root["subjects"]!.arr[0].obj
    subject["id"] = .string(warningID(30)); subject["timetableID"] = timetable; subject["meta"] = meta
    let known = J.string(warningID(30))

    func period(_ id: J, _ span: Int64 = 1) -> J { .object(["kind": .string("period"), "periodID": id, "span": .integer(span)]) }
    func time(_ start: String, _ end: String) -> J {
        .object(["kind": .string("time"), "start": .string(start), "end": .string(end)])
    }
    func lesson(_ n: Int, weekday: Int64, _ slot: J, subject: J? = nil) -> J {
        .object(["id": .string(warningID(n)), "meta": meta, "timetableID": timetable, "subjectID": subject ?? known,
                 "bringList": .array([]), "slot": slot, "validity": .object(["kind": .string("always")]),
                 "occurrence": .object(["day": .object(["kind": .string("weekday"), "weekday": .integer(weekday)])])])
    }
    let lessons = [
        lesson(101, weekday: 1, period(periods[0])),
        lesson(102, weekday: 1, time("08:30", "09:00")), // overlaps 101 and, through 103, forms one group
        lesson(103, weekday: 1, time("08:50", "09:10")),
        lesson(104, weekday: 1, period(periods[7], 3)),  // span past the last period
        lesson(105, weekday: 1, period(periods[2]), subject: gone),
        lesson(106, weekday: 1, time("11:00", "10:00")),
        lesson(107, weekday: 1, period(gone)),
        lesson(201, weekday: 2, period(periods[0])),     // mapped by ordinal
        lesson(202, weekday: 2, period(periods[7])),     // no eighth period in B
        lesson(301, weekday: 3, period(periods[0])),     // no bell schedule at all
        lesson(401, weekday: 4, period(periods[1])),
        lesson(501, weekday: 5, period(periods[1])),
    ]

    func change(_ n: Int, _ day: String, _ kind: String, _ fields: [String: J] = [:], updated: Int64 = 0) -> J {
        var value = fields
        value["kind"] = .string(kind)
        return .object(["id": .string(warningID(n)), "meta": metaJSON(updated: clockString(updated)),
                        "timetableID": timetable, "date": .string(day), "change": .object(value)])
    }
    func follow(_ weekday: Int64) -> [String: J] {
        ["day": .object(["kind": .string("weekday"), "weekday": .integer(weekday)])]
    }
    func bell(_ id: J) -> [String: J] { ["bellScheduleID": id] }
    func add(_ slot: J, subject: J) -> [String: J] {
        ["lesson": .object(["slot": slot, "subjectID": subject, "bringList": .array([])])]
    }
    let overrides = [
        // Thursday: the later update wins although its ID is lower; with equal times the higher ID wins.
        change(3001, "2026-10-08", "followDay", follow(1), updated: 1),
        change(3002, "2026-10-08", "followDay", follow(2)),
        change(3003, "2026-10-08", "useBellSchedule", bell(.string(warningID(11)))),
        change(3004, "2026-10-08", "useBellSchedule", bell(.string(warningID(10)))),
        change(3011, "2026-10-09", "useBellSchedule", bell(gone)),
        change(3012, "2026-10-09", "somethingNewer"),
        change(3013, "2026-10-09", "cancelLesson", ["lessonID": .string(warningID(101))]),
        change(3014, "2026-10-09", "modifyLesson",
               ["lessonID": .string(warningID(501)), "patch": .object(["subjectID": gone])]),
        change(3015, "2026-10-09", "addLesson", add(period(periods[3]), subject: gone)),
        change(3016, "2026-10-09", "addLesson", add(time("12:00", "12:00"), subject: known)),
        change(3017, "2026-10-09", "addLesson", add(period(gone), subject: known)),
        change(3018, "2026-10-09", "addLesson", add(period(periods[7], 2), subject: known)),
        change(3021, "2026-10-12", "followDay", ["day": .object(["kind": .string("cycleDay"), "index": .integer(1)])]),
        change(3031, "2026-10-19", "cancelDay"), // problems of cancelled lessons warn but are no conflicts
    ]

    func holiday(_ n: Int, _ day: String, _ owner: J) -> J {
        .object(["id": .string(warningID(n)), "meta": meta, "kind": .string("holiday"), "name": .string("One day off"),
                 "timetableID": owner, "range": .object(["start": .string(day), "end": .string(day)])])
    }
    var settings = root["settings"]!.obj
    settings["activeTimetableID"] = timetable

    let new: [String: J] = [
        "schemaVersion": .integer(1), "settings": .object(settings), "timetables": .array([.object(table)]),
        "subjects": .array([.object(subject)]), "bellSchedules": .array([.object(full), .object(short)]),
        "lessons": .array(lessons), "overrides": .array(overrides),
        // 10-13 is this timetable's day off; 10-15 belongs to another timetable and must not apply.
        "breaks": .array([holiday(2001, "2026-10-13", timetable), holiday(2002, "2026-10-15", otherTimetable)]),
    ]
    return try TabulaDatabase.decode(from: TabulaJSON.makeEncoder().encode(J.object(new))).canonicalized()
}

/// Every warning kind, conflict kind and a template conflict must appear, or the fixture has lost its purpose.
func checkCoverage(_ sections: [String: [String]]) throws {
    let found = Set(sections.values.joined().compactMap { line -> String? in
        let columns = line.split(separator: "|", omittingEmptySubsequences: false)
        return ["K", "W"].contains(columns[0]) ? "\(columns[0]) \(columns[1])" : nil
    })
    let wanted = ResolutionWarning.Kind.allCases.map { "W \($0.rawValue)" } + Conflict.Kind.allCases.map { "K \($0.rawValue)" }
    let missing = wanted.filter { !found.contains($0) }
    try check(missing.isEmpty, "warnings fixture misses: \(missing.joined(separator: ", "))")
    try check(!sections["templateConflicts"]!.isEmpty, "warnings fixture has no template conflict")
    print("warnings fixture: \(wanted.count) warning and conflict kinds present")
}

// MARK: - Now / next

func nowNextCase(_ name: String, database: String, _ resolver: ScheduleResolver, zone: String, local: String,
                 plusMs: Int64 = 0) -> J {
    let ms = Int64(ISO8601DateFormatter().date(from: local)!.timeIntervalSince1970) * 1000 + plusMs
    let now = resolver.nowAndNext(at: date(ms))
    func id(_ lesson: ResolvedLesson?) -> J { lesson.map { .string($0.id.rawValue) } ?? .null }
    func millis(_ seconds: TimeInterval?) -> J { seconds.map { .integer(Int64(($0 * 1000).rounded())) } ?? .null }
    var expected: [String: J] = ["current": id(now.current), "next": id(now.next), "remainingMillis": millis(now.remaining),
                                 "untilNextMillis": millis(now.untilNext)]
    if case .inBreak(let breakID) = now.state {
        expected["state"] = .string("inBreak"); expected["breakID"] = .string(breakID.uuidString)
    } else {
        expected["state"] = .string("\(now.state)")
    }
    return .object(["name": .string(name), "database": .string(database), "timetableID": .string(resolver.timetable.id.uuidString),
                    "timeZone": .string(zone), "local": .string(local), "epochMillis": .integer(ms),
                    "expected": .object(expected)])
}

func nowNextCases(_ fixtures: URL, cycle: TabulaDatabase) throws -> [J] {
    let zone = "Europe/Bratislava"
    let context = CalendarContext(timeZoneIdentifier: zone, firstWeekday: .monday)!
    let file = "../mobile-golden/secondary.database.json"
    let db = try TabulaDatabase.decode(from: Data(contentsOf: fixtures.appending(path: "mobile-golden/secondary.database.json")))
    let secondary = ScheduleResolver.all(database: db, context: context)[0]
    var out: [J] = []
    func add(_ name: String, _ local: String, _ plus: Int64 = 0) {
        out.append(nowNextCase(name, database: file, secondary, zone: zone, local: local, plusMs: plus))
    }
    add("scripted: before school", "2026-10-13T07:15:00+02:00")
    add("scripted: in lesson", "2026-10-13T10:20:00+02:00")
    add("scripted: break", "2026-10-13T10:50:00+02:00")
    add("scripted: after school", "2026-10-13T15:00:00+02:00")
    add("scripted: holiday", "2026-10-29T09:00:00+01:00")

    add("1 ms before the first lesson", "2026-10-13T07:59:59+02:00", 999)
    add("first lesson starts", "2026-10-13T08:00:00+02:00")
    add("1 ms before it ends", "2026-10-13T08:44:59+02:00", 999)
    add("lesson ends (end is exclusive)", "2026-10-13T08:45:00+02:00")
    add("next lesson starts", "2026-10-13T08:55:00+02:00")
    add("last lesson ends", "2026-10-13T14:25:00+02:00")
    add("1 ms before midnight", "2026-10-13T23:59:59+02:00", 999)
    add("midnight", "2026-10-14T00:00:00+02:00")
    add("inside the two-period lesson", "2026-10-14T11:45:00+02:00")
    add("shortened day, free period from a cancelled lesson", "2026-10-15T10:00:00+02:00")
    add("shortened day, changed lesson", "2026-10-15T08:40:00+02:00")

    add("week boundary: Friday after school", "2026-10-16T18:00:00+02:00")
    add("week boundary: Sunday before midnight", "2026-10-18T23:59:59+02:00", 999)
    add("week boundary: Monday midnight", "2026-10-19T00:00:00+02:00")
    add("week B seventh period", "2026-10-13T13:45:00+02:00")
    add("week A seventh period", "2026-10-20T13:45:00+02:00")
    add("week B Friday, week-dependent period", "2026-10-16T11:55:00+02:00")
    add("week A Friday, week-dependent period", "2026-10-23T11:55:00+02:00")

    add("Friday before the end of summer time", "2026-10-23T18:00:00+02:00")
    add("Saturday before the change", "2026-10-24T23:59:59+02:00")
    add("first 02:30 (summer time)", "2026-10-25T02:30:00+02:00")
    add("second 02:30 (standard time)", "2026-10-25T02:30:00+01:00")
    add("Monday after the change, 1 ms before school", "2026-10-26T07:59:59+01:00", 999)
    add("Monday after the change, school starts", "2026-10-26T08:00:00+01:00")
    add("last day before the holiday, after school", "2026-10-28T18:00:00+01:00")
    add("holiday starts at midnight", "2026-10-29T00:00:00+01:00")
    add("Sunday after the holiday", "2026-11-01T12:00:00+01:00")
    add("start of summer time: Saturday", "2027-03-27T12:00:00+01:00")
    add("start of summer time: Sunday after the gap", "2027-03-28T03:30:00+02:00")

    let cycleFile = "day-cycle.database.json"
    for (t, resolver) in ScheduleResolver.all(database: cycle, context: context).enumerated() {
        for (name, local) in [("day off", "2026-10-07T09:00:00+02:00"), ("weekend anchor day", "2026-10-17T12:00:00+02:00"),
                              ("first day after the anchor", "2026-10-19T08:10:00+02:00"),
                              ("Saturday that follows a cycle day", "2026-10-24T08:10:00+02:00"),
                              ("holiday", "2026-10-29T09:00:00+01:00"), ("after the holiday", "2026-11-02T08:10:00+01:00")] {
            out.append(nowNextCase("day cycle \(t == 0 ? "A" : "B"): \(name)", database: cycleFile, resolver, zone: zone, local: local))
        }
    }
    return out
}

func writeSections(_ sections: [String: [String]], to url: URL) throws {
    let encoder = JSONEncoder()
    encoder.outputFormatting = [.sortedKeys, .withoutEscapingSlashes, .prettyPrinted]
    try encoder.encode(sections).write(to: url)
}

/// Writes `tests/fixtures/desktop/`.
func scheduleFixtures(_ fixtures: URL, base: TabulaDatabase, to out: URL) throws {
    try checkFormat(fixtures)
    let cycle = try dayCycleDatabase(base)
    try cycle.encoded().write(to: out.appending(path: "day-cycle.database.json"))
    for (i, name) in ["day-cycle", "day-cycle.keeps-breaks"].enumerated() {
        let sections = try results(cycle, timetableID: cycleID(i * 1000 + 1), zone: "Europe/Bratislava",
                                   nowMs: 1_791_879_600_000 - 8 * 86_400_000, today: "2026-10-05", firstWeekday: 1, weeks: 6)
        try writeSections(sections, to: out.appending(path: "\(name).results.json"))
    }
    let warnings = try warningsDatabase(base)
    try warnings.encoded().write(to: out.appending(path: "warnings.database.json"))
    let sections = try results(warnings, timetableID: warningID(1), zone: "Europe/Bratislava",
                               nowMs: 1_791_879_600_000 - 8 * 86_400_000, today: "2026-10-05", firstWeekday: 1, weeks: 3)
    try checkCoverage(sections)
    try writeSections(sections, to: out.appending(path: "warnings.results.json"))
    try write(nowNextCases(fixtures, cycle: cycle), format: "now-next/1", to: out.appending(path: "now-next.json"))
}
