import Foundation
import TimetableCore

/// Checks the hand-written expectations of scenarios.json against the mobile resolver.
func checkScenarios(_ fixtures: URL) throws {
    let doc = try parse(Data(contentsOf: fixtures.appending(path: "scenarios.json"))).obj
    let today = doc["today"]!.obj
    let db = try TabulaDatabase.decode(from: Data(contentsOf: fixtures.appending(path: today["database"]!.stringValue!)))
    let context = CalendarContext(timeZoneIdentifier: today["timeZone"]!.stringValue!, firstWeekday: .monday)!
    let resolver = ScheduleResolver.all(database: db, context: context)[0]
    for instant in today["instants"]!.arr {
        let i = instant.obj, expected = i["expected"]!.obj
        let result = resolver.nowAndNext(at: date(i["epochMillis"]!.int!))
        let state: String
        if case .inBreak(let id) = result.state {
            state = "inBreak"
            try check(expected["breakID"] == .string(id.uuidString), "wrong break at \(i["name"]!)")
        } else {
            state = "\(result.state)"
        }
        func id(_ lesson: ResolvedLesson?) -> J { lesson.map { .string("\($0.id)") } ?? .null }
        let actual: [String: J] = ["state": .string(state), "current": id(result.current), "next": id(result.next)]
        for (key, value) in actual {
            try check(expected[key] == value, "scenario \(i["name"]!): \(key) is \(value), expected \(expected[key] ?? .null)")
        }
        print("scenario \(i["name"]!.stringValue!): \(state) ok")
    }
}

@main struct MergeVectors {
    static func main() throws {
        let args = CommandLine.arguments
        let fixtures = URL(filePath: args[1]), out = URL(filePath: args[2])
        let desktop = URL(filePath: args[3])
        try checkScenarios(fixtures)
        let bytes = try Data(contentsOf: fixtures.appending(path: "mobile-golden/secondary.database.json"))
        let base = try TabulaDatabase.decode(from: bytes)
        try write(clockVectors(), format: "hlc-clock/1", to: out.appending(path: "clock.json"))
        try write(stamperCases(base), format: "mutation-stamper/1", to: out.appending(path: "stamper.json"))
        try write(ruleCases(), format: "record-merge/1", to: out.appending(path: "record-merge.json"))
        try write(randomCases(base), format: "record-merge/1", to: out.appending(path: "record-merge-random.json"))
        try write([databaseVectors(base, baseBytes: bytes, to: out)], format: "database-merge/1",
                  to: out.appending(path: "database-merge.json"))
        try write(cleanUpCases(base), format: "merge-cleanup/1", to: out.appending(path: "cleanup.json"))
        try write(duplicateCases(), format: "merge-duplicates/1", to: out.appending(path: "duplicates.json"))
        try write(derivedIDCases(), format: "derived-ids/1", to: out.appending(path: "derived-ids.json"))
        try scheduleFixtures(fixtures, base: base, to: desktop)
    }
}
