# Slimmark for Mac

SwiftUI, for macOS 14 and later. The engine (`../core`) is built as a static library and linked in.

- `Sources/SlimmarkKit`: what can be tested without the window: settings, presets, strings, file names, sizes, and the calls into the engine.
- `Sources/Slimmark`: the app: the list, the comparison, settings and saving. HEIC and AVIF are opened with ImageIO and handed to the engine as a PNG.
- `Tests/SlimmarkKitTests`: runs the cases in `../shared/tests` and compresses a small image through the engine.

`./build.sh` builds the engine and the app into `build/Slimmark.app`. Options: `--run`, `--install` (copies it to /Applications), `--zip`. `SLIMMARK_UNIVERSAL=1` builds for Apple silicon and Intel together.

`Slimmark.app/Contents/MacOS/Slimmark --self-test <folder>` compresses a few test images the way the app does and writes `self-test.log`.
