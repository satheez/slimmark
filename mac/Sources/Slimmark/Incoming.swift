import AppKit
import UniformTypeIdentifiers

/// What arrives through a paste or a drop: files, or a picture with no file behind it.
///
/// A picture that comes as JPEG, PNG, WebP, HEIC or AVIF bytes is kept exactly as it came, so the
/// size shown is the picture's real size and "same format" saves it in that format. Only raw pixels
/// (TIFF, which is what a screen copy gives) are turned into a PNG first.
enum Incoming {
    struct Picture: Equatable {
        let data: Data
        let ext: String
        let name: String?
    }

    /// The formats kept byte for byte, with the extension each is saved under.
    static let kept: [(type: UTType, ext: String)] = [
        ("public.jpeg", "jpg"), ("public.png", "png"), ("org.webmproject.webp", "webp"), ("public.heic", "heic"),
        ("public.avif", "avif"), ("public.heif", "heif"), ("com.compuserve.gif", "gif"), ("com.microsoft.bmp", "bmp"),
    ].compactMap { id, ext in UTType(id).map { ($0, ext) } }

    /// The first type, in the sender's order, that is kept as it is.
    static func keptType(_ identifiers: [String]) -> (id: String, ext: String)? {
        for id in identifiers {
            guard let type = UTType(id) else { continue }
            if let k = kept.first(where: { type.conforms(to: $0.type) }) { return (id, k.ext) }
        }
        return nil
    }

    /// The picture's own bytes when `ext` is given, otherwise its pixels as a PNG.
    static func picture(data: Data, ext: String?, name: String?) -> Picture? {
        guard !data.isEmpty else { return nil }
        if let ext { return Picture(data: data, ext: ext, name: cleanName(name)) }
        guard let rep = NSBitmapImageRep(data: data), let png = rep.representation(using: .png, properties: [:]) else { return nil }
        return Picture(data: png, ext: "png", name: cleanName(name))
    }

    /// "81254.jpg" → "81254". Nothing that could reach another folder.
    static func cleanName(_ name: String?) -> String? {
        guard let name else { return nil }
        let base = (name as NSString).deletingPathExtension
            .components(separatedBy: CharacterSet(charactersIn: "/:\\")).joined(separator: " ")
            .trimmingCharacters(in: .whitespacesAndNewlines)
        guard !base.isEmpty, !base.hasPrefix(".") else { return nil }
        return String(base.prefix(120))
    }

    /// Files on the pasteboard, or else the pictures on it.
    static func read(_ pb: NSPasteboard) -> (files: [URL], pictures: [Picture]) {
        if let urls = pb.readObjects(forClasses: [NSURL.self], options: [.urlReadingFileURLsOnly: true]) as? [URL], !urls.isEmpty {
            return (urls, [])
        }
        var pictures: [Picture] = []
        for item in pb.pasteboardItems ?? [] {
            let types = item.types.map(\.rawValue)
            if let k = keptType(types), let data = item.data(forType: NSPasteboard.PasteboardType(k.id)),
               let p = picture(data: data, ext: k.ext, name: nil) {
                pictures.append(p)
            } else if let data = item.data(forType: .tiff), let p = picture(data: data, ext: nil, name: nil) {
                pictures.append(p)
            }
        }
        return ([], pictures)
    }

    /// Where a picture is written: its own name when it has one, "Pasted image" otherwise, never over another file.
    static func destination(for picture: Picture, in dir: URL) -> URL {
        let base = picture.name ?? "Pasted image"
        var url = dir.appendingPathComponent("\(base).\(picture.ext)")
        var n = 2
        while FileManager.default.fileExists(atPath: url.path) {
            url = dir.appendingPathComponent("\(base) \(n).\(picture.ext)")
            n += 1
        }
        return url
    }
}
