// swift-tools-version:5.9
import PackageDescription

// build.sh builds the engine (core/, Rust) into .rust/libslimmark_core.a before Swift builds.
let engineLibrary = Context.packageDirectory + "/.rust"

let package = Package(
    name: "Slimmark",
    platforms: [.macOS(.v14)],
    targets: [
        // The engine's C interface (core/include/slimmark.h).
        .target(name: "CSlimmark", path: "Sources/CSlimmark"),
        // What the Mac app shares with the Windows app: settings, presets, strings, file names and
        // sizes, and calls into the engine. Foundation only, with tests.
        .target(
            name: "SlimmarkKit",
            dependencies: ["CSlimmark"],
            path: "Sources/SlimmarkKit",
            linkerSettings: [
                .unsafeFlags(["-L", engineLibrary]),
                .linkedLibrary("slimmark_core"),
                .linkedFramework("CoreFoundation"),
                .linkedFramework("Security"),
            ]
        ),
        // The Mac app.
        .executableTarget(name: "Slimmark", dependencies: ["SlimmarkKit"], path: "Sources/Slimmark"),
        // Runs the cases in shared/tests, the same ones the Windows tests run.
        .testTarget(name: "SlimmarkKitTests", dependencies: ["SlimmarkKit"], path: "Tests/SlimmarkKitTests"),
    ]
)
