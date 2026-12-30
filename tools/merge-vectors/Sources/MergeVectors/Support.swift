import Foundation
import TimetableCore

typealias J = JSONValue

/// SplitMix64: a fixed-seed generator, so every run produces the same cases.
struct Rng {
    var state: UInt64
    mutating func next() -> UInt64 {
        state &+= 0x9E37_79B9_7F4A_7C15
        var z = state
        z = (z ^ (z >> 30)) &* 0xBF58_476D_1CE4_E5B9
        z = (z ^ (z >> 27)) &* 0x94D0_49BB_1331_11EB
        return z ^ (z >> 31)
    }
    mutating func int(_ bound: Int) -> Int { Int(next() % UInt64(bound)) }
    mutating func chance(_ percent: Int) -> Bool { int(100) < percent }
    mutating func pick<T>(_ items: [T]) -> T { items[int(items.count)] }
}

func check(_ condition: Bool, _ message: @autoclosure () -> String) throws {
    if !condition { throw Failure(message: message()) }
}
struct Failure: Error { let message: String }

func date(_ ms: Int64) -> Date { TabulaJSON.date(fromMilliseconds: ms) }
func hex(_ node: UInt64) -> String {
    let raw = String(node, radix: 16)
    return String(repeating: "0", count: 16 - raw.count) + raw
}
func stamp(_ ms: Int64, _ logical: UInt32, _ node: UInt64) -> HLCTimestamp {
    HLCTimestamp(physicalMillis: ms, logical: logical, node: node)
}

extension J {
    var obj: [String: J] { if case .object(let o) = self { return o }; return [:] }
    var arr: [J] { if case .array(let a) = self { return a }; return [] }
    var int: Int64? { if case .integer(let i) = self { return i }; return nil }
}

func canonical(_ value: J) throws -> String {
    String(decoding: try TabulaJSON.makeEncoder().encode(value), as: UTF8.self)
}
func parse(_ data: Data) throws -> J { try TabulaJSON.makeDecoder().decode(J.self, from: data) }

/// Applies `edit` to the JSON form of an entity and decodes it again.
func edited<E: Codable>(_ entity: E, _ edit: (inout [String: J]) throws -> Void) throws -> E {
    var object = try J(encoding: entity).obj
    try edit(&object)
    return try J.object(object).decoded(as: E.self)
}

/// `{"format":…, "cases":[one case per line]}`.
func write(_ cases: [J], format: String, to url: URL) throws {
    let lines = try cases.map { try canonical($0) }.joined(separator: ",\n")
    let text = "{\"format\":\(try canonical(.string(format))),\"cases\":[\n\(lines)\n]}\n"
    try Data(text.utf8).write(to: url)
    print("wrote \(url.lastPathComponent): \(cases.count) cases")
}
