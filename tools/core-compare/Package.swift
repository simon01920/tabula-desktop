// swift-tools-version: 6.0
// Prints what the mobile core computes for random databases. Calls the public API of the mobile packages, by path.
import Foundation
import PackageDescription

let mobile = ProcessInfo.processInfo.environment["TABULA_MOBILE_REPO"] ?? "../../../school_timetable"

let package = Package(
    name: "CoreCompare",
    platforms: [.macOS("15.0")],
    dependencies: [
        .package(path: mobile + "/Packages/TimetableCore"),
        .package(path: mobile + "/Packages/TimetableUI"),
    ],
    targets: [
        .executableTarget(name: "CoreCompare",
                          dependencies: [.product(name: "TimetableCore", package: "TimetableCore"),
                                         .product(name: "TimetableUI", package: "TimetableUI")]),
    ],
    swiftLanguageModes: [.v6]
)
