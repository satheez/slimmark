import AppKit
import SlimmarkKit
import SwiftUI

/// `SLIMMARK_SCREENSHOTS=<folder> SLIMMARK_SAMPLES=<folder>`: adds the sample pictures, waits for them to
/// compress, saves a PNG of the window for each view with `screencapture`, then quits. The GitHub build runs
/// this to make the README pictures. It works on copies of the samples, so the originals are left alone.
@MainActor
enum ScreenshotTour {
    static var folder: URL? {
        guard let path = ProcessInfo.processInfo.environment["SLIMMARK_SCREENSHOTS"], !path.isEmpty else { return nil }
        return URL(fileURLWithPath: path, isDirectory: true)
    }

    private static var log = ""

    static func run(into folder: URL) async {
        let fm = FileManager.default
        try? fm.createDirectory(at: folder, withIntermediateDirectories: true)
        let model = AppModel.shared
        model.prefs.language = "en"
        model.prefs.compare = "split"
        model.prefs.location = "same"
        model.prefs.reveal = false
        model.resetSettings()
        model.showSettings = true
        NSApp.appearance = NSAppearance(named: .aqua)

        try? await Task.sleep(for: .seconds(1))
        guard let window = NSApp.windows.first(where: { $0.isVisible && $0.canBecomeMain }) else {
            note("No window", folder); NSApp.terminate(nil); return
        }
        window.setContentSize(NSSize(width: 1440, height: 900))
        window.center()
        NSApp.activate(ignoringOtherApps: true)

        await capture(window, as: "mac-empty.png", in: folder)

        // Copies of the samples, so that saving writes next to the copies.
        let samples = URL(fileURLWithPath: ProcessInfo.processInfo.environment["SLIMMARK_SAMPLES"] ?? "docs/samples", isDirectory: true)
        let work = fm.temporaryDirectory.appendingPathComponent("Slimmark samples", isDirectory: true)
        try? fm.removeItem(at: work)
        try? fm.createDirectory(at: work, withIntermediateDirectories: true)
        var copies: [URL] = []
        for file in (try? fm.contentsOfDirectory(at: samples, includingPropertiesForKeys: nil)) ?? [] where !file.lastPathComponent.hasPrefix(".") {
            let copy = work.appendingPathComponent(file.lastPathComponent)
            if (try? fm.copyItem(at: file, to: copy)) != nil { copies.append(copy) }
        }
        note("Samples: \(copies.count)", folder)
        model.add(copies)
        await waitForWork(model, folder)

        func select(_ name: String) {
            if let item = model.items.first(where: { $0.name.hasPrefix(name) }) { model.selection = item.id }
        }

        select("Sunrise")
        await capture(window, as: "mac-split.png", in: folder)

        model.prefs.compare = "side"
        select("City")
        await capture(window, as: "mac-side-by-side.png", in: folder)

        model.prefs.compare = "split"
        select("Lake")
        NSApp.appearance = NSAppearance(named: .darkAqua)
        await capture(window, as: "mac-dark.png", in: folder)

        select("Team logo")
        await capture(window, as: "mac-png.png", in: folder)

        model.prefs.language = "ta"
        select("Sunrise")
        await capture(window, as: "mac-tamil.png", in: folder)
        model.prefs.language = "en"
        NSApp.appearance = NSAppearance(named: .aqua)

        // WebP for everything, then save: the banner shows what was saved.
        model.settings.format = "webp"
        try? await Task.sleep(for: .seconds(1))
        await waitForWork(model, folder)
        select("Dashboard")
        await capture(window, as: "mac-webp.png", in: folder)
        model.saveAll()
        await capture(window, as: "mac-saved.png", in: folder)

        note("Done", folder)
        try? fm.removeItem(at: work)
        NSApp.terminate(nil)
    }

    private static func waitForWork(_ model: AppModel, _ folder: URL) async {
        for _ in 0..<480 where model.workingCount > 0 {
            try? await Task.sleep(for: .milliseconds(500))
        }
        let errors = model.items.filter { $0.status == .error }.map { "\($0.name): \($0.errorText ?? "?")" }
        note("Finished \(model.finished.count) of \(model.items.count)" + (errors.isEmpty ? "" : "; errors: " + errors.joined(separator: "; ")), folder)
    }

    private static func capture(_ window: NSWindow, as name: String, in folder: URL) async {
        window.displayIfNeeded()
        try? await Task.sleep(for: .milliseconds(2000))
        let file = folder.appendingPathComponent(name)
        let process = Process()
        process.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture")
        process.arguments = ["-x", "-o", "-l\(window.windowNumber)", file.path]
        await withCheckedContinuation { (done: CheckedContinuation<Void, Never>) in
            process.terminationHandler = { _ in done.resume() }
            do { try process.run() } catch { process.terminationHandler = nil; done.resume() }
        }
        note(FileManager.default.fileExists(atPath: file.path) ? "Saved \(name)" : "Could not save \(name)", folder)
    }

    private static func note(_ line: String, _ folder: URL) {
        log += line + "\n"
        try? log.write(to: folder.appendingPathComponent("screenshots.log"), atomically: true, encoding: .utf8)
    }
}
