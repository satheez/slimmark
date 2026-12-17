import Foundation

/// The engine's settings, as JSON (see core/src/settings.rs). Every field has the engine's default.
public struct EngineSettings: Codable, Equatable, Sendable {
    public struct Resize: Codable, Equatable, Sendable {
        public var mode = "off"            // off | fit | exact | percent
        public var width = 1920
        public var height = 1920
        public var percent = 50.0
        public var keepAspect = true
        public var filter = "lanczos"      // lanczos | bicubic | bilinear
        public init() {}
    }
    public struct Jpeg: Codable, Equatable, Sendable {
        public var progressive = true
        public var chroma = "420"          // 420 | 422 | 444
        public var smoothing = 0
        public init() {}
    }
    public struct Png: Codable, Equatable, Sendable {
        public var maxColors = 0           // 0: from the quality
        public var dithering = 100
        public var level = 3
        public var interlace = false
        public init() {}
    }
    public struct Webp: Codable, Equatable, Sendable {
        public var effort = 4
        public var alphaQuality = 100
        public var nearLossless = false
        public init() {}
    }
    public struct Avif: Codable, Equatable, Sendable {
        public var speed = 6
        public var alphaQuality = 90
        public var chroma = "420"
        public init() {}
    }

    public var mode = "lossy"              // lossy | lossless
    public var quality = 80
    public var targetKb: Int?
    public var targetReduction: Int?
    public var format = "same"             // same | jpeg | png | webp | avif | auto
    public var resize = Resize()
    public var metadata = "remove"         // remove | copyright | keep
    public var colorProfile = "srgb"       // srgb | keep
    public var applyOrientation = true
    public var background = "#FFFFFF"
    public var keepOriginalIfLarger = true
    public var jpeg = Jpeg()
    public var png = Png()
    public var webp = Webp()
    public var avif = Avif()

    public init() {}

    public var isLossless: Bool { mode == "lossless" }

    /// These settings with a preset's values laid over them (a preset sets only some fields).
    public func applying(_ patch: [String: Any]) -> EngineSettings {
        guard let data = try? JSONEncoder().encode(self),
              let base = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let merged = try? JSONSerialization.data(withJSONObject: Self.merge(base, patch)),
              let out = try? JSONDecoder().decode(EngineSettings.self, from: merged) else { return self }
        return out
    }

    static func merge(_ a: [String: Any], _ b: [String: Any]) -> [String: Any] {
        var out = a
        for (k, v) in b {
            if let inner = v as? [String: Any], let existing = out[k] as? [String: Any] {
                out[k] = merge(existing, inner)
            } else {
                out[k] = v
            }
        }
        return out
    }
}
