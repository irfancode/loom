// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "Loom",
    platforms: [
        .macOS(.v15)
    ],
    products: [
        .executable(name: "Loom", targets: ["LoomApp"]),
        .library(name: "LoomCore", targets: ["LoomCore"]),
        .library(name: "LoomEditor", targets: ["LoomEditor"]),
        .library(name: "LoomUI", targets: ["LoomUI"]),
    ],
    dependencies: [],
    targets: [
        .target(
            name: "CLoomEngine",
            dependencies: [],
            linkerSettings: [
                .linkedLibrary("loom_engine"),
                .unsafeFlags([
                    "-L.build/linker",
                ])
            ]
        ),
        .executableTarget(
            name: "LoomApp",
            dependencies: ["LoomCore", "LoomEditor", "LoomUI"]
        ),
        .target(
            name: "LoomCore",
            dependencies: ["CLoomEngine"]
        ),
        .target(
            name: "LoomEditor",
            dependencies: ["LoomCore"]
        ),
        .target(
            name: "LoomUI",
            dependencies: ["LoomCore", "LoomEditor"]
        ),
    ]
)
