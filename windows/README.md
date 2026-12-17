# Slimmark for Windows

WPF on .NET 10, with the Fluent look. The engine (`../core`) is built as `slimmark_core.dll` and sits next to `Slimmark.exe`.

- `Slimmark.Core`: what can be tested without the window: settings, presets, strings, file names, sizes, and the calls into the engine.
- `Slimmark`: the app: the list, the comparison, settings and saving. HEIC and AVIF are opened with the Windows Imaging Component and handed to the engine as a PNG.
- `Slimmark.Tests`: runs the cases in `../shared/tests` and compresses a small image through the engine.

`./build.ps1` builds the engine, runs the tests and builds `out/x64/Slimmark.exe`. `-Zip` also packs it into `../dist`.

`Slimmark.exe --self-test <folder>` compresses a few test images the way the app does and writes `self-test.log`.
