# Contributing

## How the repository is laid out

| Folder | What's in it |
| --- | --- |
| `core/` | The image engine, in Rust: reading, resizing, compressing, scoring and zipping. Both apps call it through a small C interface (`core/include/slimmark.h`) that takes and returns JSON. |
| `cli/` | `slimmark`, a command-line tool around the engine, for testing and scripts |
| `shared/` | What both apps use: presets and limits (`presets.json`), text in English and Tamil (`strings/`), and test cases (`tests/`) |
| `mac/` | The Mac app: Swift and SwiftUI, built with Swift Package Manager. It links the engine as a static library. |
| `windows/` | The Windows app: C# and WPF on .NET 10. It loads the engine as `slimmark_core.dll`. |
| `scripts/` | `check-shared.mjs` checks `shared/`; `make-icon.py` draws the app icon; `make-samples.py` draws the sample pictures in `docs/samples` |
| `docs/` | The sample pictures and the README screenshots. The Build workflow makes new screenshots each time; run **Actions > Update screenshots** to copy them into `docs/images`. |

The rule: anything both apps must agree on goes in `shared/` or in the engine, with a test case. Both apps' tests run the cases in `shared/tests/`, so they can't drift apart.

## Building

You need [Rust](https://rustup.rs) for the engine, and [NASM](https://www.nasm.us) for the fast JPEG and AVIF code.

- **Engine:** `cargo test` runs the engine's tests. `cargo run --release -p slimmark-cli -- compress photo.jpg` compresses one file.
- **Shared:** `node scripts/check-shared.mjs`
- **Mac** (macOS 14+, Xcode 16 or the Swift 6 toolchain, and `brew install nasm`): `./mac/build.sh` builds the engine, tests, and builds `mac/build/Slimmark.app`. `./mac/build.sh --run` also opens it.
- **Windows** (the .NET 10 SDK, and `choco install nasm`): `./windows/build.ps1` builds the engine, tests, and builds `windows/out/x64/Slimmark.exe`.

Both apps have a self-test that makes images, compresses them the way the app does and checks the results: `Slimmark --self-test <folder>`. The Build workflow runs it on GitHub's Mac and Windows machines.

## Adding text

Add the key to both `shared/strings/en.json` and `shared/strings/ta.json`. The shared check fails if a key is missing from either.

## Making a release

1. Put the new version in `Cargo.toml` (`[workspace.package]`), `mac/Resources/Info.plist` (`CFBundleShortVersionString` and `CFBundleVersion`) and `windows/Directory.Build.props` (`<Version>`).
2. Add a `## <version>` section at the top of `CHANGELOG.md`.
3. Commit and push, then either press **Run workflow** on GitHub under **Actions > Release**, or push a tag: `git tag v0.1.0 && git push origin v0.1.0`.
4. The release is saved as a draft. Read it over under **Releases**, then press **Publish release**.
