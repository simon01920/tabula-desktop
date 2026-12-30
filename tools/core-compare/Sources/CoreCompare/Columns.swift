import Foundation
import TimetableCore

/// A value that can stand in one column of a line, written as tests/fixtures/README.md says.
protocol Column { var column: String { get } }

extension String: Column { var column: String { self } }
extension Int: Column { var column: String { String(self) } }
extension Bool: Column { var column: String { self ? "1" : "0" } }
extension Date: Column { var column: String { String(Int((timeIntervalSince1970 * 1_000).rounded())) } }
extension UUID: Column { var column: String { uuidString } }
extension EntityID: Column { var column: String { uuidString } }
extension ReminderID: Column { var column: String { rawValue } }
extension OccurrenceID: Column { var column: String { rawValue } }
extension LocalDate: Column { var column: String { isoString } }
extension LocalTime: Column { var column: String { isoString } }
extension DayKey: Column {
    var column: String {
        switch self {
        case .weekday(let weekday): "w\(weekday.rawValue)"
        case .cycleDay(let index): "c\(index)"
        }
    }
}
extension Optional: Column where Wrapped: Column { var column: String { map(\.column) ?? "" } }
extension Array: Column where Element: Column { var column: String { map(\.column).joined(separator: ";") } }

func row(_ tag: String, _ columns: any Column...) -> String {
    columns.reduce(tag) { line, value in line + "|" + value.column }
}

/// Whole milliseconds, written as nanoseconds.
func duration(_ seconds: TimeInterval?) -> Int? { seconds.map { Int(($0 * 1_000).rounded()) * 1_000_000 } }

func canonical(_ value: some Encodable) throws -> String {
    String(decoding: try TabulaJSON.makeEncoder().encode(value), as: UTF8.self)
}
