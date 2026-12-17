import CSlimmark
import Foundation

/// What to compress. `original` is set when `source` is a stand-in the system decoded (HEIC, AVIF).
public struct CompressRequest: Codable, Sendable {
    public var source: String
    public var original: String?
    public var output: String
    public var settings: EngineSettings
    public var score = true

    public init(source: String, original: String? = nil, output: String, settings: EngineSettings, score: Bool = true) {
        self.source = source
        self.original = original
        self.output = output
        self.settings = settings
        self.score = score
    }
}

/// The engine's answer. On failure only ok, error and detail are set.
public struct CompressResult: Codable, Equatable, Sendable {
    public var ok: Bool
    public var error: String?
    public var detail: String?
    public var format: String?
    public var fileExtension: String?
    public var originalFormat: String?
    public var width: Int?
    public var height: Int?
    public var originalWidth: Int?
    public var originalHeight: Int?
    public var originalBytes: Int64?
    public var outputBytes: Int64?
    public var savedPercent: Double?
    public var quality: Int?
    public var score: Double?
    public var scoreLabel: String?
    public var keptOriginal: Bool?
    public var hasAlpha: Bool?
    public var warnings: [String]?
    public var elapsedMs: Int?

    enum CodingKeys: String, CodingKey {
        case ok, error, detail, format, originalFormat, width, height, originalWidth, originalHeight,
             originalBytes, outputBytes, savedPercent, quality, score, scoreLabel, keptOriginal,
             hasAlpha, warnings, elapsedMs
        case fileExtension = "extension"
    }

    public static func failure(_ code: String, _ detail: String = "") -> CompressResult {
        CompressResult(ok: false, error: code, detail: detail)
    }

    public init(ok: Bool, error: String? = nil, detail: String? = nil) {
        self.ok = ok
        self.error = error
        self.detail = detail
    }
}

public struct ZipEntry: Codable, Sendable {
    public var path: String
    public var name: String
    public init(path: String, name: String) {
        self.path = path
        self.name = name
    }
}

public struct EngineAbout: Codable, Sendable {
    public var version: String
    public var reads: [String]
    public var writes: [String]
}

/// Calls into the Rust engine through its C interface (core/include/slimmark.h). Thread-safe.
public enum Engine {
    private static func take(_ p: UnsafeMutablePointer<CChar>?) -> Data {
        guard let p else { return Data(#"{"ok":false,"error":"internal","detail":"no answer"}"#.utf8) }
        defer { slimmark_free(p) }
        return Data(String(cString: p).utf8)
    }

    private static func json<T: Encodable>(_ value: T) -> String {
        guard let data = try? JSONEncoder().encode(value) else { return "{}" }
        return String(decoding: data, as: UTF8.self)
    }

    public static func about() -> EngineAbout {
        (try? JSONDecoder().decode(EngineAbout.self, from: take(slimmark_version())))
            ?? EngineAbout(version: "?", reads: [], writes: [])
    }

    public static func compress(_ request: CompressRequest) -> CompressResult {
        let answer = json(request).withCString { take(slimmark_compress($0)) }
        do {
            return try JSONDecoder().decode(CompressResult.self, from: answer)
        } catch {
            return .failure("internal", String(decoding: answer, as: UTF8.self))
        }
    }

    /// The format and size of a file, without decoding it. nil if the engine can't tell.
    public static func probe(_ path: String) -> (format: String, width: Int, height: Int, needsSystemDecoder: Bool)? {
        let answer = path.withCString { take(slimmark_probe($0)) }
        guard let o = try? JSONSerialization.jsonObject(with: answer) as? [String: Any], o["ok"] as? Bool == true else { return nil }
        return (o["format"] as? String ?? "", o["width"] as? Int ?? 0, o["height"] as? Int ?? 0,
                o["needsSystemDecoder"] as? Bool ?? false)
    }

    /// Writes a zip of the files, stored without recompressing. Returns an error code, or nil when it worked.
    public static func zip(output: String, entries: [ZipEntry]) -> String? {
        struct Request: Encodable { let output: String; let entries: [ZipEntry] }
        let answer = json(Request(output: output, entries: entries)).withCString { take(slimmark_zip($0)) }
        guard let o = try? JSONSerialization.jsonObject(with: answer) as? [String: Any] else { return "internal" }
        return o["ok"] as? Bool == true ? nil : (o["error"] as? String ?? "internal")
    }
}
