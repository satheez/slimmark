import AppKit
import ImageIO
import SlimmarkKit
import UniformTypeIdentifiers

/// HEIC and AVIF are opened by macOS (ImageIO) and handed to the engine as a PNG stand-in.
enum SystemDecoder {
    static func decodeToPNG(_ url: URL, into dir: URL) -> URL? {
        guard let src = CGImageSourceCreateWithURL(url as CFURL, nil),
              let props = CGImageSourceCopyPropertiesAtIndex(src, 0, nil) as? [CFString: Any] else { return nil }
        let w = props[kCGImagePropertyPixelWidth] as? Int ?? 0
        let h = props[kCGImagePropertyPixelHeight] as? Int ?? 0
        guard w > 0, h > 0 else { return nil }
        // A "thumbnail" at full size applies the photo's rotation, which the stand-in can't carry.
        let options: [CFString: Any] = [
            kCGImageSourceCreateThumbnailFromImageAlways: true,
            kCGImageSourceCreateThumbnailWithTransform: true,
            kCGImageSourceThumbnailMaxPixelSize: max(w, h),
            kCGImageSourceShouldCacheImmediately: true,
        ]
        guard let image = CGImageSourceCreateThumbnailAtIndex(src, 0, options as CFDictionary) else { return nil }
        let out = dir.appendingPathComponent("standin-\(UUID().uuidString).png")
        guard let dest = CGImageDestinationCreateWithURL(out as CFURL, UTType.png.identifier as CFString, 1, nil) else { return nil }
        CGImageDestinationAddImage(dest, image, nil)
        return CGImageDestinationFinalize(dest) ? out : nil
    }
}

enum Thumbnails {
    static func make(_ url: URL, maxPixels: Int) -> CGImage? {
        guard let src = CGImageSourceCreateWithURL(url as CFURL, nil) else { return nil }
        let options: [CFString: Any] = [
            kCGImageSourceCreateThumbnailFromImageAlways: true,
            kCGImageSourceCreateThumbnailWithTransform: true,
            kCGImageSourceThumbnailMaxPixelSize: maxPixels,
        ]
        return CGImageSourceCreateThumbnailAtIndex(src, 0, options as CFDictionary)
    }
}

/// One compression, run off the main thread. Writes into the app's work folder.
enum Compressor {
    struct Outcome: @unchecked Sendable {
        var result: CompressResult
        var output: URL?
        var standIn: URL?
    }

    static func run(source url: URL, standIn: URL?, settings: EngineSettings, workDir: URL, name: String) -> Outcome {
        var standIn = standIn
        let tmp = workDir.appendingPathComponent("\(name).part")
        func attempt() -> CompressResult {
            Engine.compress(CompressRequest(source: (standIn ?? url).path,
                                            original: standIn == nil ? nil : url.path,
                                            output: tmp.path,
                                            settings: settings))
        }
        var result = attempt()
        if !result.ok, result.error == "needsSystemDecoder", standIn == nil,
           let decoded = SystemDecoder.decodeToPNG(url, into: workDir) {
            standIn = decoded
            result = attempt()
        }
        guard result.ok else {
            try? FileManager.default.removeItem(at: tmp)
            return Outcome(result: result, output: nil, standIn: standIn)
        }
        let out = workDir.appendingPathComponent("\(name).\(result.fileExtension ?? "img")")
        try? FileManager.default.removeItem(at: out)
        do {
            try FileManager.default.moveItem(at: tmp, to: out)
        } catch {
            return Outcome(result: .failure("writeFailed", error.localizedDescription), output: nil, standIn: standIn)
        }
        return Outcome(result: result, output: out, standIn: standIn)
    }
}
