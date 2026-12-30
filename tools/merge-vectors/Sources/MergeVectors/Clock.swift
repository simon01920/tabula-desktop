import Foundation
import TimetableCore

func components(_ t: HLCTimestamp) -> J {
    .object(["physicalMillis": .integer(t.physicalMillis), "logical": .integer(Int64(t.logical)),
             "node": .string(hex(t.node))])
}

func clockVectors() -> [J] {
    var cases: [J] = []
    var rng = Rng(state: 0xC10C)
    let base: Int64 = 1_791_273_600_000
    let maxMs = HLCTimestamp.maxPhysicalMillis

    var samples = [HLCTimestamp.zero, stamp(base, 0, 0xA), stamp(base, 0, 0xB), stamp(base, 1, 0xA),
                   stamp(base + 1, 0, 0), stamp(maxMs, .max, .max), stamp(base, 3, 0xCAFE_BABE),
                   stamp(1, .max, 1), stamp(base, 10, 0xFFFF_FFFF_FFFF_FFFF), stamp(base, 9, 1)]
    for _ in 0..<20 {
        samples.append(stamp(base + Int64(rng.int(3)), UInt32(rng.int(12)), rng.next() >> rng.int(60)))
    }
    for t in samples {
        cases.append(.object(["kind": .string("format"), "input": components(t), "expected": .string(t.stringValue)]))
    }

    let good = stamp(base, 3, 0xCAFE_BABE).stringValue
    let invalid = ["", good.uppercased(), String(good.dropLast()), good + "0",
                   good.replacingOccurrences(of: "-", with: "_"), "00179127360000x-0000000003-00000000cafebabe",
                   "001791273600000-4294967296-00000000cafebabe", " " + good.dropFirst(),
                   "001791273600000-000000000300000000000cafebabe"]
    for s in [good, "001791273600000-4294967295-00000000cafebabe"] + invalid {
        cases.append(.object(["kind": .string("parse"), "input": .string(s),
                              "expected": HLCTimestamp(s).map(components) ?? .null]))
    }

    for n in [samples, Array(samples.reversed()), samples.map { stamp(base, $0.logical % 4, $0.node % 3) }] {
        cases.append(.object(["kind": .string("order"), "input": .array(n.map { .string($0.stringValue) }),
                              "expected": .array(n.sorted().map { .string($0.stringValue) })]))
    }

    /// A stateful run of one clock. `remote == nil` is a tick.
    func sequence(_ name: String, node: UInt64, last: HLCTimestamp, events: [(Int64, HLCTimestamp?)]) {
        var clock = HybridLogicalClock(node: node, last: last)
        let out: [J] = events.map { now, remote in
            let t = remote.map { clock.receive($0, now: date(now)) } ?? clock.tick(now: date(now))
            var event: [String: J] = ["op": .string(remote == nil ? "tick" : "receive"), "nowMs": .integer(now),
                                      "expected": .string(t.stringValue)]
            if let remote { event["remote"] = .string(remote.stringValue) }
            return .object(event)
        }
        cases.append(.object(["kind": .string("sequence"), "name": .string(name), "node": .string(hex(node)),
                              "last": .string(last.stringValue), "events": .array(out)]))
    }
    sequence("tick: fresh, same ms, wall goes back, wall advances", node: 0xA, last: .zero,
             events: [(base, nil), (base, nil), (base - 5000, nil), (base + 1, nil)])
    sequence("tick: wall before 1970 and zero are clamped to 0", node: 0xA, last: .zero,
             events: [(-5000, nil), (0, nil)])
    sequence("tick: logical overflow carries into physical", node: 0xA, last: stamp(base, .max, 0xB),
             events: [(base, nil), (base, nil)])
    sequence("tick: saturates at the maximum", node: 0xA, last: stamp(maxMs, .max, 0xB), events: [(base, nil)])
    sequence("receive: remote ahead of wall and clock", node: 0xA, last: stamp(base, 2, 0xA),
             events: [(base, stamp(base + 9000, 4, 0xB)), (base + 1, nil)])
    sequence("receive: same physical, remote logical higher", node: 0xA, last: stamp(base, 2, 0xA),
             events: [(base - 1, stamp(base, 7, 0xB))])
    sequence("receive: same physical, local logical higher", node: 0xA, last: stamp(base, 9, 0xA),
             events: [(base - 1, stamp(base, 7, 0xB))])
    sequence("receive: remote behind, local ahead of wall", node: 0xA, last: stamp(base + 100, 1, 0xA),
             events: [(base, stamp(base - 100, 50, 0xB))])
    sequence("receive: wall ahead of both resets logical", node: 0xA, last: stamp(base, 5, 0xA),
             events: [(base + 60_000, stamp(base + 10, 8, 0xB))])
    sequence("receive: remote logical overflow", node: 0xA, last: .zero,
             events: [(base, stamp(base + 1, .max, 0xB))])
    for i in 0..<30 {
        let events: [(Int64, HLCTimestamp?)] = (0..<8).map { _ in
            let now = base + Int64(rng.int(6))
            let remote = rng.chance(45) ? stamp(base + Int64(rng.int(6)), UInt32(rng.int(5)), UInt64(rng.int(3) + 10)) : nil
            return (now, remote)
        }
        sequence("random \(i)", node: UInt64(i + 1), last: stamp(base + Int64(rng.int(3)), UInt32(rng.int(3)), 99),
                 events: events)
    }
    return cases
}
