// swift-tools-version: 6.0
// Generator of merge/clock conformance vectors. Calls the public API of the mobile TimetableCore, by path.
import Foundation
import PackageDescription

let core = ProcessInfo.processInfo.environment["TIMETABLE_CORE_PATH"]
    ?? "../../../school_timetable/Packages/TimetableCore"

let package = Package(
    name: "MergeVectors",
    platforms: [.macOS("15.0")],
    dependencies: [.package(name: "TimetableCore", path: core)],
    targets: [
        .executableTarget(name: "MergeVectors",
                          dependencies: [.product(name: "TimetableCore", package: "TimetableCore")]),
    ],
    swiftLanguageModes: [.v6]
)
