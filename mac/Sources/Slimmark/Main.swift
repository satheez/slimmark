import AppKit
import SwiftUI

/// `Slimmark --self-test <folder>` compresses a few made-up images without a window (the GitHub build
/// runs it). Otherwise the app starts normally.
@main
enum Main {
    @MainActor static func main() {
        let args = CommandLine.arguments
        if let i = args.firstIndex(of: "--self-test") {
            let folder = i + 1 < args.count ? args[i + 1] : NSTemporaryDirectory() + "slimmark-self-test"
            exit(SelfTest.run(folder: URL(fileURLWithPath: folder, isDirectory: true)))
        }
        SlimmarkApp.main()
    }
}

final class AppDelegate: NSObject, NSApplicationDelegate {
    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }

    @MainActor func applicationWillTerminate(_ notification: Notification) {
        AppModel.shared.cleanUp()
    }

    @MainActor func application(_ application: NSApplication, open urls: [URL]) {
        AppModel.shared.add(urls)
    }
}

struct SlimmarkApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var delegate
    @StateObject private var model = AppModel.shared

    var body: some Scene {
        WindowGroup("Slimmark", id: "main") {
            ContentView()
                .environmentObject(model)
                .frame(minWidth: 980, minHeight: 600)
        }
        .defaultSize(width: 1320, height: 840)
        .windowResizability(.contentMinSize)
        .commands {
            CommandGroup(replacing: .newItem) {
                Button(model.t("toolbar.add") + "…") { model.chooseFiles() }
                    .keyboardShortcut("o", modifiers: .command)
            }
            CommandGroup(replacing: .saveItem) {
                Button(model.t("bottom.saveAll")) { model.saveAll() }
                    .keyboardShortcut("s", modifiers: .command)
                    .disabled(model.finished.isEmpty)
                Button(model.t("bottom.saveZip")) { model.saveZip() }
                    .keyboardShortcut("s", modifiers: [.command, .shift])
                    .disabled(model.finished.isEmpty)
            }
            CommandGroup(after: .pasteboard) {
                Button(model.t("toolbar.paste")) { model.pasteFromClipboard() }
                    .keyboardShortcut("v", modifiers: [.command, .shift])
            }
            CommandGroup(replacing: .appSettings) {
                Button(model.t("toolbar.settings")) { model.showSettings.toggle() }
                    .keyboardShortcut(",", modifiers: .command)
            }
        }
    }
}
