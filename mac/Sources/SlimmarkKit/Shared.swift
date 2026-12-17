import Foundation

/// One preset from shared/presets.json. Its settings are kept as JSON and laid over the current ones.
public struct Preset: Identifiable, Sendable {
    public let id: String
    let json: Data

    public var patch: [String: Any] {
        (try? JSONSerialization.jsonObject(with: json) as? [String: Any]) ?? [:]
    }
    public func apply(to settings: EngineSettings) -> EngineSettings { settings.applying(patch) }
}

public struct Limits: Codable, Sendable {
    public let maxFileMegabytes: Int
    public let maxMegapixels: Int
    public let maxBatch: Int
}

/// Everything in shared/, loaded once.
public struct SharedFiles: Sendable {
    public let directory: URL
    public let presets: [Preset]
    public let defaultPreset: String
    public let limits: Limits
    public let extensions: [String]
    public let strings: [String: [String: String]]
    public static let languages = ["en", "ta"]

    public func preset(_ id: String) -> Preset? { presets.first { $0.id == id } }

    /// The default settings: the engine's own, with the default preset laid over them.
    public var defaultSettings: EngineSettings {
        preset(defaultPreset)?.apply(to: EngineSettings()) ?? EngineSettings()
    }

    /// The preset these settings match, or nil for Custom.
    public func presetMatching(_ s: EngineSettings) -> String? {
        presets.first { $0.apply(to: s) == s }?.id
    }

    public static func load(from dir: URL) throws -> SharedFiles {
        let data = try Data(contentsOf: dir.appendingPathComponent("presets.json"))
        guard let root = try JSONSerialization.jsonObject(with: data) as? [String: Any],
              let list = root["presets"] as? [[String: Any]] else {
            throw CocoaError(.fileReadCorruptFile)
        }
        let presets = try list.map { p -> Preset in
            Preset(id: p["id"] as? String ?? "",
                   json: try JSONSerialization.data(withJSONObject: p["settings"] as? [String: Any] ?? [:]))
        }
        let limits = try JSONDecoder().decode(Limits.self, from: JSONSerialization.data(withJSONObject: root["limits"] ?? [:]))
        var strings: [String: [String: String]] = [:]
        for lang in languages {
            strings[lang] = try JSONDecoder().decode([String: String].self,
                                                     from: Data(contentsOf: dir.appendingPathComponent("strings/\(lang).json")))
        }
        return SharedFiles(directory: dir,
                           presets: presets,
                           defaultPreset: root["default"] as? String ?? "balanced",
                           limits: limits,
                           extensions: (root["extensions"] as? [String] ?? []).map { $0.lowercased() },
                           strings: strings)
    }

    /// The shared/ folder: inside the app bundle, or (when run from the repo) the repo's own shared/.
    public static func locate(bundle: Bundle = .main) -> URL? {
        let fm = FileManager.default
        if let res = bundle.resourceURL?.appendingPathComponent("shared"),
           fm.fileExists(atPath: res.appendingPathComponent("presets.json").path) {
            return res
        }
        var starts = [URL(fileURLWithPath: fm.currentDirectoryPath)]
        if let exe = bundle.executableURL { starts.append(exe.deletingLastPathComponent()) }
        for start in starts {
            var dir = start
            for _ in 0..<8 {
                let candidate = dir.appendingPathComponent("shared")
                if fm.fileExists(atPath: candidate.appendingPathComponent("presets.json").path) { return candidate }
                dir.deleteLastPathComponent()
            }
        }
        return nil
    }
}

/// Looks up UI text in shared/strings/<lang>.json and fills in {placeholders}.
public struct Strings: Sendable {
    public let table: [String: [String: String]]
    public var language: String

    public init(table: [String: [String: String]], language: String) {
        self.table = table
        self.language = table[language] == nil ? "en" : language
    }

    public func t(_ key: String, _ values: [String: String] = [:]) -> String {
        var s = table[language]?[key] ?? table["en"]?[key] ?? key
        for (name, value) in values { s = s.replacingOccurrences(of: "{\(name)}", with: value) }
        return s
    }
}
