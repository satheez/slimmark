import AppKit
import SlimmarkKit
import SwiftUI
import UniformTypeIdentifiers

/// Choices about saving and the app itself, kept between launches.
struct Prefs: Codable, Equatable {
    var location = "same"          // same | folder | ask
    var folder: String?
    var suffix = "-min"
    var existing: ExistingPolicy = .number
    var keepFolders = true
    var reveal = true
    var language = "system"        // system | en | ta
    var compare = "split"          // split | side | flip

    private static let key = "prefs"
    static func load() -> Prefs {
        guard let data = UserDefaults.standard.data(forKey: key),
              let p = try? JSONDecoder().decode(Prefs.self, from: data) else { return Prefs() }
        return p
    }
    func save() {
        if let data = try? JSONEncoder().encode(self) { UserDefaults.standard.set(data, forKey: Self.key) }
    }
}

struct Banner: Identifiable, Equatable {
    let id = UUID()
    var text: String
    var reveal: [URL] = []
    var isError = false
}

/// One image in the list.
@MainActor
final class ImageItem: ObservableObject, Identifiable {
    enum Status { case waiting, working, done, kept, error }

    let id = UUID()
    let url: URL
    /// The folder inside a dropped folder ("Holiday/Day 1"), or "" for files added on their own.
    let folder: String
    let bytes: Int64
    @Published var status: Status = .waiting
    @Published var result: CompressResult?
    @Published var output: URL?
    @Published var errorText: String?
    /// Errors about the file itself, which another try with other settings won't fix.
    var permanent = false
    var standIn: URL?

    init(url: URL, folder: String, bytes: Int64) {
        self.url = url
        self.folder = folder
        self.bytes = bytes
    }

    var name: String { url.lastPathComponent }
    var isFinished: Bool { status == .done || status == .kept }
    var outputBytes: Int64? { isFinished ? result?.outputBytes : nil }
}

@MainActor
final class AppModel: ObservableObject {
    static let shared = AppModel()

    let files: SharedFiles
    let engine: EngineAbout
    let workDir: URL
    @Published var strings: Strings
    @Published var items: [ImageItem] = []
    @Published var selection: UUID?
    @Published var settings: EngineSettings {
        didSet { if settings != oldValue { settingsChanged() } }
    }
    @Published var prefs: Prefs {
        didSet {
            guard prefs != oldValue else { return }
            prefs.save()
            strings.language = Self.language(prefs.language)
        }
    }
    @Published var banner: Banner?
    @Published var showSettings = true
    @Published var confirmReplace = false

    private var generation = 0
    private var running = 0
    private var debounce: Task<Void, Never>?
    private var bannerTimer: Task<Void, Never>?

    init(files: SharedFiles? = nil) {
        guard let files = files ?? SharedFiles.locate().flatMap({ try? SharedFiles.load(from: $0) }) else {
            fatalError("Slimmark's shared files are missing from the app.")
        }
        self.files = files
        engine = Engine.about()
        let prefs = Prefs.load()
        self.prefs = prefs
        strings = Strings(table: files.strings, language: Self.language(prefs.language))
        if let data = UserDefaults.standard.data(forKey: "settings"),
           let saved = try? JSONDecoder().decode(EngineSettings.self, from: data) {
            settings = saved
        } else {
            settings = files.defaultSettings
        }
        workDir = FileManager.default.temporaryDirectory
            .appendingPathComponent("Slimmark-\(ProcessInfo.processInfo.processIdentifier)", isDirectory: true)
        try? FileManager.default.createDirectory(at: workDir, withIntermediateDirectories: true)
    }

    static func language(_ choice: String) -> String {
        if SharedFiles.languages.contains(choice) { return choice }
        let preferred = Locale.preferredLanguages.first ?? "en"
        return preferred.hasPrefix("ta") ? "ta" : "en"
    }

    func t(_ key: String, _ values: [String: String] = [:]) -> String { strings.t(key, values) }

    func cleanUp() { try? FileManager.default.removeItem(at: workDir) }

    // MARK: - The list

    var selectedItem: ImageItem? { items.first { $0.id == selection } }
    var finished: [ImageItem] { items.filter(\.isFinished) }
    var workingCount: Int { items.filter { $0.status == .working || $0.status == .waiting }.count }

    func add(_ urls: [URL]) {
        let exts = Set(files.extensions)
        var known = Set(items.map { $0.url.standardizedFileURL.path })
        var added: [ImageItem] = []
        let fm = FileManager.default

        func consider(_ url: URL, folder: String) {
            guard items.count + added.count < files.limits.maxBatch else { return }
            let path = url.standardizedFileURL.path
            guard exts.contains(url.pathExtension.lowercased()), !known.contains(path) else { return }
            known.insert(path)
            let size = (try? url.resourceValues(forKeys: [.fileSizeKey]))?.fileSize ?? 0
            let item = ImageItem(url: url, folder: folder, bytes: Int64(size))
            if Int64(size) > Int64(files.limits.maxFileMegabytes) * 1_000_000 {
                item.status = .error
                item.permanent = true
                item.errorText = t("error.fileTooLarge", ["limit": Formatting.bytes(Int64(files.limits.maxFileMegabytes) * 1_000_000)])
            }
            added.append(item)
        }

        for url in urls {
            var isDir: ObjCBool = false
            guard fm.fileExists(atPath: url.path, isDirectory: &isDir) else { continue }
            if isDir.boolValue {
                let root = url.standardizedFileURL
                let parent = root.deletingLastPathComponent().path
                guard let walker = fm.enumerator(at: root, includingPropertiesForKeys: [.isRegularFileKey],
                                                 options: [.skipsHiddenFiles, .skipsPackageDescendants]) else { continue }
                for case let file as URL in walker {
                    guard (try? file.resourceValues(forKeys: [.isRegularFileKey]).isRegularFile) == true else { continue }
                    var folder = file.standardizedFileURL.deletingLastPathComponent().path
                    if folder.hasPrefix(parent) { folder = String(folder.dropFirst(parent.count)) }
                    consider(file, folder: folder.trimmingCharacters(in: CharacterSet(charactersIn: "/")))
                }
            } else {
                consider(url, folder: "")
            }
        }
        guard !added.isEmpty else { return }
        added.sort { $0.url.path.localizedStandardCompare($1.url.path) == .orderedAscending }
        items.append(contentsOf: added)
        if selection == nil { selection = added.first?.id }
        pump()
    }

    /// Files and pictures from a drop. A file is added as it is; a picture with no file behind it
    /// (from a browser, Photos or Preview) keeps its own bytes, so its size is the real one.
    func load(_ providers: [NSItemProvider]) {
        for provider in providers {
            let name = provider.suggestedName
            if provider.hasItemConformingToTypeIdentifier(UTType.fileURL.identifier) {
                provider.loadItem(forTypeIdentifier: UTType.fileURL.identifier) { item, _ in
                    let url = (item as? URL) ?? (item as? Data).flatMap { URL(dataRepresentation: $0, relativeTo: nil) }
                    guard let url, url.isFileURL else { return }
                    Task { @MainActor in self.add([url]) }
                }
            } else if let kept = Incoming.keptType(provider.registeredTypeIdentifiers) {
                provider.loadDataRepresentation(forTypeIdentifier: kept.id) { data, _ in
                    guard let data, let picture = Incoming.picture(data: data, ext: kept.ext, name: name) else { return }
                    Task { @MainActor in self.addPicture(picture) }
                }
            } else if provider.hasItemConformingToTypeIdentifier(UTType.image.identifier) {
                provider.loadDataRepresentation(forTypeIdentifier: UTType.image.identifier) { data, _ in
                    guard let data, let picture = Incoming.picture(data: data, ext: nil, name: name) else { return }
                    Task { @MainActor in self.addPicture(picture) }
                }
            }
        }
    }

    func pasteFromClipboard() {
        let (files, pictures) = Incoming.read(NSPasteboard.general)
        if !files.isEmpty { add(files) }
        pictures.forEach(addPicture)
    }

    /// A picture with no file is written to the work folder first, so it can be compressed like any file.
    private func addPicture(_ picture: Incoming.Picture) {
        let dir = workDir.appendingPathComponent("pasted", isDirectory: true)
        try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let url = Incoming.destination(for: picture, in: dir)
        guard (try? picture.data.write(to: url)) != nil else { return }
        add([url])
    }

    func chooseFiles() {
        let panel = NSOpenPanel()
        panel.allowsMultipleSelection = true
        panel.canChooseDirectories = true
        panel.allowedContentTypes = files.extensions.compactMap { UTType(filenameExtension: $0) }
        panel.prompt = t("drop.choose")
        if panel.runModal() == .OK { add(panel.urls) }
    }

    func remove(_ ids: Set<UUID>) {
        for item in items where ids.contains(item.id) {
            if let o = item.output { try? FileManager.default.removeItem(at: o) }
            if let s = item.standIn { try? FileManager.default.removeItem(at: s) }
        }
        items.removeAll { ids.contains($0.id) }
        if let s = selection, ids.contains(s) { selection = items.first?.id }
    }

    func clear() { remove(Set(items.map(\.id))) }

    // MARK: - Compressing

    func applyPreset(_ id: String) {
        guard let p = files.preset(id) else { return }
        settings = p.apply(to: settings)
    }

    func resetSettings() { settings = files.defaultSettings }

    private func settingsChanged() {
        if let data = try? JSONEncoder().encode(settings) { UserDefaults.standard.set(data, forKey: "settings") }
        generation += 1
        debounce?.cancel()
        debounce = Task { [weak self] in
            try? await Task.sleep(for: .milliseconds(350))
            guard let self, !Task.isCancelled else { return }
            for item in self.items where !item.permanent && item.status != .working {
                item.status = .waiting
            }
            self.objectWillChange.send()
            self.pump()
        }
    }

    func pump() {
        let limit = max(1, ProcessInfo.processInfo.activeProcessorCount - 1)
        while running < limit, let next = items.first(where: { $0.status == .waiting }) {
            running += 1
            next.status = .working
            let (id, url, standIn, settings, dir, gen) = (next.id, next.url, next.standIn, settings, workDir, generation)
            let name = "\(id.uuidString)-\(gen)"
            Task.detached(priority: .userInitiated) {
                let outcome = Compressor.run(source: url, standIn: standIn, settings: settings, workDir: dir, name: name)
                await MainActor.run { self.finish(id, generation: gen, outcome: outcome) }
            }
        }
        objectWillChange.send()
    }

    private func finish(_ id: UUID, generation gen: Int, outcome: Compressor.Outcome) {
        running -= 1
        defer { pump() }
        guard let item = items.first(where: { $0.id == id }) else {
            if let o = outcome.output { try? FileManager.default.removeItem(at: o) }
            return
        }
        if let s = outcome.standIn { item.standIn = s }
        guard gen == generation else {
            // The settings changed while this one ran: throw it away and run it again.
            if let o = outcome.output { try? FileManager.default.removeItem(at: o) }
            item.status = .waiting
            return
        }
        if let old = item.output, old != outcome.output { try? FileManager.default.removeItem(at: old) }
        item.result = outcome.result
        item.output = outcome.output
        if outcome.result.ok {
            item.status = outcome.result.keptOriginal == true ? .kept : .done
            item.errorText = nil
        } else {
            item.status = .error
            item.errorText = errorText(outcome.result)
            item.permanent = ["notFound", "unsupported", "needsSystemDecoder", "tooLarge", "decodeFailed", "readFailed"]
                .contains(outcome.result.error ?? "")
        }
    }

    func errorText(_ r: CompressResult) -> String {
        let code = r.error ?? "internal"
        switch code {
        case "needsSystemDecoder":
            return t("error.needsSystemDecoder", ["format": (r.detail ?? "").uppercased()])
        case "tooLarge":
            return t("error.tooLarge", ["detail": r.detail ?? ""])
        default:
            let key = "error.\(code)"
            let text = t(key)
            return text == key ? t("error.internal") : text
        }
    }

    func warnings(_ r: CompressResult?) -> [String] {
        (r?.warnings ?? []).map { t("warning.\($0)") }
    }

    // MARK: - Totals

    struct Totals {
        var count = 0
        var original: Int64 = 0
        var output: Int64 = 0
    }

    var totals: Totals {
        var t = Totals()
        for item in finished {
            t.count += 1
            t.original += item.result?.originalBytes ?? item.bytes
            t.output += item.result?.outputBytes ?? item.bytes
        }
        return t
    }

    // MARK: - Saving

    private func askFolder() -> URL? {
        let panel = NSOpenPanel()
        panel.canChooseDirectories = true
        panel.canChooseFiles = false
        panel.canCreateDirectories = true
        panel.prompt = t("bottom.saveAll")
        return panel.runModal() == .OK ? panel.url : nil
    }

    func chooseSaveFolder() {
        if let url = askFolder() {
            prefs.folder = url.path
            prefs.location = "folder"
        }
    }

    func saveAll(_ only: [ImageItem]? = nil) {
        let ready = (only ?? items).filter { $0.isFinished && $0.output != nil }
        guard !ready.isEmpty else { show(Banner(text: t("save.nothing"))); return }
        var root: URL?
        switch prefs.location {
        case "folder":
            if let f = prefs.folder { root = URL(fileURLWithPath: f, isDirectory: true) }
            else {
                guard let chosen = askFolder() else { return }
                prefs.folder = chosen.path
                root = chosen
            }
        case "ask":
            guard let chosen = askFolder() else { return }
            root = chosen
        default:
            break
        }

        let fm = FileManager.default
        var saved: [URL] = []
        var skipped = 0
        var original: Int64 = 0, output: Int64 = 0
        for item in ready {
            guard let temp = item.output, let r = item.result else { continue }
            var dest = root ?? item.url.deletingLastPathComponent()
            if root != nil, prefs.keepFolders, !item.folder.isEmpty {
                dest = dest.appendingPathComponent(item.folder, isDirectory: true)
            }
            // Pasted pictures live in the work folder; without a chosen folder they go to Pictures.
            if root == nil, item.url.path.hasPrefix(workDir.path) {
                dest = fm.urls(for: .picturesDirectory, in: .userDomainMask).first ?? dest
            }
            do {
                try fm.createDirectory(at: dest, withIntermediateDirectories: true)
                let existing = Set((try? fm.contentsOfDirectory(atPath: dest.path)) ?? [])
                guard let name = Naming.outputName(original: item.name, suffix: prefs.suffix,
                                                   extension: r.fileExtension ?? temp.pathExtension,
                                                   existing: existing, policy: prefs.existing) else {
                    skipped += 1
                    continue
                }
                let target = dest.appendingPathComponent(name)
                if fm.fileExists(atPath: target.path) { try fm.removeItem(at: target) }
                try fm.copyItem(at: temp, to: target)
                saved.append(target)
                original += r.originalBytes ?? item.bytes
                output += r.outputBytes ?? 0
            } catch {
                show(Banner(text: t("save.failed", ["name": item.name, "reason": error.localizedDescription]), isError: true))
                return
            }
        }
        var text = saved.count == 1
            ? t("save.doneOne", sizes(original, output))
            : t("save.done", sizes(original, output).merging(["count": "\(saved.count)"]) { $1 })
        if skipped > 0 { text += " " + t("save.skipped", ["count": "\(skipped)"]) }
        if saved.isEmpty { text = t("save.skipped", ["count": "\(skipped)"]) }
        show(Banner(text: text, reveal: saved))
        if prefs.reveal, !saved.isEmpty { NSWorkspace.shared.activateFileViewerSelecting(saved) }
    }

    func sizes(_ o: Int64, _ n: Int64) -> [String: String] {
        ["original": Formatting.bytes(o), "output": Formatting.bytes(n), "percent": Formatting.saved(original: o, output: n)]
    }

    func saveOne(_ item: ImageItem) {
        guard let temp = item.output, let r = item.result else { return }
        let panel = NSSavePanel()
        panel.nameFieldStringValue = Naming.outputName(original: item.name, suffix: prefs.suffix,
                                                       extension: r.fileExtension ?? temp.pathExtension,
                                                       existing: [], policy: .number) ?? item.name
        panel.directoryURL = item.url.deletingLastPathComponent()
        guard panel.runModal() == .OK, let url = panel.url else { return }
        do {
            if FileManager.default.fileExists(atPath: url.path) { try FileManager.default.removeItem(at: url) }
            try FileManager.default.copyItem(at: temp, to: url)
            show(Banner(text: t("save.doneOne", sizes(r.originalBytes ?? item.bytes, r.outputBytes ?? 0)), reveal: [url]))
        } catch {
            show(Banner(text: t("save.failed", ["name": item.name, "reason": error.localizedDescription]), isError: true))
        }
    }

    func saveZip() {
        let ready = finished.filter { $0.output != nil }
        guard !ready.isEmpty else { show(Banner(text: t("save.nothing"))); return }
        let panel = NSSavePanel()
        panel.allowedContentTypes = [.zip]
        panel.nameFieldStringValue = "Slimmark.zip"
        guard panel.runModal() == .OK, let url = panel.url else { return }
        let entries = ready.map { item -> ZipEntry in
            let name = Naming.outputName(original: item.name, suffix: prefs.suffix,
                                         extension: item.result?.fileExtension ?? item.output!.pathExtension,
                                         existing: [], policy: .number) ?? item.name
            let path = prefs.keepFolders && !item.folder.isEmpty ? item.folder + "/" + name : name
            return ZipEntry(path: item.output!.path, name: path)
        }
        if let code = Engine.zip(output: url.path, entries: entries) {
            show(Banner(text: t("save.failed", ["name": url.lastPathComponent, "reason": t("error.\(code)")]), isError: true))
        } else {
            show(Banner(text: t("save.zipDone", ["name": url.lastPathComponent]), reveal: [url]))
            if prefs.reveal { NSWorkspace.shared.activateFileViewerSelecting([url]) }
        }
    }

    /// Moves each original to the Trash and puts the compressed file in its place.
    func replaceOriginals() {
        let fm = FileManager.default
        var saved: [URL] = []
        var original: Int64 = 0, output: Int64 = 0
        for item in finished where !item.url.path.hasPrefix(workDir.path) {
            guard let temp = item.output, let r = item.result else { continue }
            let folder = item.url.deletingLastPathComponent()
            do {
                try fm.trashItem(at: item.url, resultingItemURL: nil)
                let existing = Set((try? fm.contentsOfDirectory(atPath: folder.path)) ?? [])
                let name = Naming.outputName(original: item.name, suffix: "", extension: r.fileExtension ?? temp.pathExtension,
                                             existing: existing, policy: .number) ?? item.name
                let target = folder.appendingPathComponent(name)
                try fm.copyItem(at: temp, to: target)
                saved.append(target)
                original += r.originalBytes ?? item.bytes
                output += r.outputBytes ?? 0
            } catch {
                show(Banner(text: t("save.failed", ["name": item.name, "reason": error.localizedDescription]), isError: true))
                return
            }
        }
        show(Banner(text: saved.count == 1
                    ? t("save.doneOne", sizes(original, output))
                    : t("save.done", sizes(original, output).merging(["count": "\(saved.count)"]) { $1 }),
                    reveal: saved))
    }

    func copy(_ item: ImageItem) {
        guard let out = item.output else { return }
        let pb = NSPasteboard.general
        pb.clearContents()
        pb.writeObjects([out as NSURL])
        if let image = NSImage(contentsOf: out) { pb.writeObjects([image]) }
    }

    func show(_ banner: Banner) {
        self.banner = banner
        bannerTimer?.cancel()
        bannerTimer = Task { [weak self] in
            try? await Task.sleep(for: .seconds(banner.isError ? 12 : 8))
            guard !Task.isCancelled else { return }
            self?.banner = nil
        }
    }
}
