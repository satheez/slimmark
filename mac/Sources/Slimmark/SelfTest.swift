import AppKit
import ImageIO
import SlimmarkKit
import UniformTypeIdentifiers

/// `Slimmark --self-test <folder>`: makes a few images, compresses them the way the app does
/// (HEIC through macOS), checks the results and writes self-test.log into the folder.
/// Exits 0 when everything worked.
enum SelfTest {
    static var log = ""
    static var folder = URL(fileURLWithPath: NSTemporaryDirectory())

    static func note(_ s: String) {
        print(s)
        log += s + "\n"
        try? log.write(to: folder.appendingPathComponent("self-test.log"), atomically: true, encoding: .utf8)
    }

    /// A photo-like picture: soft gradients, circles and fine noise.
    static func makeImage(width: Int, height: Int, alpha: Bool, flat: Bool) -> CGImage? {
        let space = CGColorSpace(name: CGColorSpace.sRGB)!
        guard let ctx = CGContext(data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: 0, space: space,
                                  bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return nil }
        if !alpha || flat {
            let colors = [CGColor(red: 0.36, green: 0.13, blue: 0.71, alpha: 1), CGColor(red: 0.98, green: 0.45, blue: 0.09, alpha: 1)]
            if flat {
                ctx.setFillColor(colors[0]); ctx.fill(CGRect(x: 0, y: 0, width: width, height: height / 2))
                ctx.setFillColor(colors[1]); ctx.fill(CGRect(x: 0, y: height / 2, width: width, height: height / 2))
            } else {
                let g = CGGradient(colorsSpace: space, colors: colors as CFArray, locations: [0, 1])!
                ctx.drawLinearGradient(g, start: .zero, end: CGPoint(x: width, y: height), options: [])
            }
        }
        if alpha { ctx.clear(CGRect(x: 0, y: 0, width: width / 3, height: height)) }
        for i in 0..<12 {
            ctx.setFillColor(CGColor(red: Double(i % 3) / 2, green: Double(i % 5) / 4, blue: 0.6, alpha: 0.7))
            let r = Double(min(width, height)) / Double(6 + i)
            ctx.fillEllipse(in: CGRect(x: Double(i * width / 13), y: Double((i * 37) % height), width: r * 2, height: r * 2))
        }
        if !flat, let data = ctx.data {
            let p = data.bindMemory(to: UInt8.self, capacity: ctx.bytesPerRow * height)
            var seed: UInt32 = 12345
            for y in 0..<height {
                for x in 0..<width {
                    seed = seed &* 1103515245 &+ 12345
                    let n = Int((seed >> 16) % 13) - 6
                    let o = y * ctx.bytesPerRow + x * 4
                    guard p[o + 3] == 255 else { continue }
                    for c in 0..<3 { p[o + c] = UInt8(max(0, min(255, Int(p[o + c]) + n))) }
                }
            }
        }
        return ctx.makeImage()
    }

    static func write(_ image: CGImage, _ type: UTType, _ name: String, quality: Double = 0.95) -> URL? {
        let url = folder.appendingPathComponent(name)
        guard let dest = CGImageDestinationCreateWithURL(url as CFURL, type.identifier as CFString, 1, nil) else { return nil }
        CGImageDestinationAddImage(dest, image, [kCGImageDestinationLossyCompressionQuality: quality] as CFDictionary)
        return CGImageDestinationFinalize(dest) ? url : nil
    }

    static func run(folder: URL) -> Int32 {
        self.folder = folder
        try? FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        guard let dir = SharedFiles.locate(), let files = try? SharedFiles.load(from: dir) else {
            note("✗ shared files not found"); return 1
        }
        note("Shared files: \(dir.path)")
        note("Engine \(Engine.about().version)")
        let work = folder.appendingPathComponent("work", isDirectory: true)
        try? FileManager.default.createDirectory(at: work, withIntermediateDirectories: true)

        guard let photo = makeImage(width: 2400, height: 1600, alpha: false, flat: false),
              let logo = makeImage(width: 900, height: 600, alpha: true, flat: true),
              let jpg = write(photo, .jpeg, "photo.jpg"),
              let png = write(logo, .png, "logo.png") else {
            note("✗ couldn't make the test images"); return 1
        }
        let heic = write(photo, .heic, "photo.heic", quality: 0.9)
        note(heic == nil ? "! this Mac can't write HEIC, so the HEIC check is skipped" : "✓ made photo.heic")

        var ok = true
        func check(_ label: String, _ url: URL, _ change: (inout EngineSettings) -> Void, expect: String, smaller: Bool = true) {
            var s = files.defaultSettings
            change(&s)
            let o = Compressor.run(source: url, standIn: nil, settings: s, workDir: work, name: label)
            let r = o.result
            guard r.ok, let out = o.output, FileManager.default.fileExists(atPath: out.path) else {
                note("✗ \(label): \(r.error ?? "?") \(r.detail ?? "")"); ok = false; return
            }
            let before = r.originalBytes ?? 0, after = r.outputBytes ?? 0
            var line = "\(label): \(Formatting.bytes(before)) → \(Formatting.bytes(after)) (\(Formatting.percent(original: before, output: after))) as \(r.format ?? "?")"
            if let score = r.score { line += String(format: ", score %.1f", score) }
            line += ", \(r.elapsedMs ?? 0) ms"
            let good = r.format == expect && (!smaller || after < before) && NSImage(contentsOf: out) != nil
            note((good ? "✓ " : "✗ ") + line)
            if !good { ok = false }
        }

        check("jpeg-balanced", jpg, { _ in }, expect: "jpeg")
        check("jpeg-smallest", jpg, { $0 = files.preset("smallest")!.apply(to: $0) }, expect: "jpeg")
        check("jpeg-to-webp", jpg, { $0.format = "webp" }, expect: "webp")
        check("jpeg-to-avif", jpg, { $0.format = "avif"; $0.avif.speed = 8 }, expect: "avif")
        check("jpeg-target-200kb", jpg, { $0.targetKb = 200 }, expect: "jpeg")
        check("jpeg-resize", jpg, { $0.resize.mode = "fit"; $0.resize.width = 800; $0.resize.height = 800 }, expect: "jpeg")
        check("png-palette", png, { _ in }, expect: "png")
        check("png-lossless", png, { $0 = files.preset("lossless")!.apply(to: $0) }, expect: "png", smaller: false)
        check("png-to-jpeg", png, { $0.format = "jpeg" }, expect: "jpeg", smaller: false)
        if let heic { check("heic-to-jpeg", heic, { _ in }, expect: "jpeg", smaller: false) }

        // A picture pasted or dropped without a file keeps its own bytes, so its size is the real one.
        if let bytes = try? Data(contentsOf: jpg) {
            let pb = NSPasteboard(name: NSPasteboard.Name("slimmark.self-test.\(UUID().uuidString)"))
            defer { pb.releaseGlobally() }
            func expect(_ label: String, _ good: Bool, _ detail: String) {
                note((good ? "✓ " : "✗ ") + "\(label): \(detail)")
                if !good { ok = false }
            }

            pb.clearContents()
            pb.setData(bytes, forType: NSPasteboard.PasteboardType("public.jpeg"))
            let jpeg = Incoming.read(pb).pictures.first
            expect("paste-jpeg", jpeg?.ext == "jpg" && jpeg?.data == bytes,
                   "\(Formatting.bytes(Int64(bytes.count))) in, \(Formatting.bytes(Int64(jpeg?.data.count ?? 0))) as \(jpeg?.ext ?? "nothing")")

            pb.clearContents()
            pb.writeObjects([jpg as NSURL])
            let urls = Incoming.read(pb).files
            expect("paste-file", urls.map(\.standardizedFileURL) == [jpg.standardizedFileURL], urls.map(\.lastPathComponent).joined(separator: ", "))

            pb.clearContents()
            if let tiff = NSImage(contentsOf: jpg)?.tiffRepresentation { pb.setData(tiff, forType: .tiff) }
            let pixels = Incoming.read(pb).pictures.first
            expect("paste-pixels", pixels?.ext == "png", "pixels saved as \(pixels?.ext ?? "nothing")")

            let kind = Incoming.keptType(["com.apple.NSFilePromiseItemMetaData", "public.jpeg", "public.tiff"])
            expect("drop-keeps-jpeg", kind?.ext == "jpg", "a dropped photo is read as \(kind?.id ?? "nothing")")
            expect("drop-name", Incoming.cleanName("81254.jpg") == "81254" && Incoming.cleanName("../x") == nil,
                   "81254.jpg is named \(Incoming.cleanName("81254.jpg") ?? "nothing")")
        }

        // Saving uses the shared naming rules.
        let name = Naming.outputName(original: "photo.jpg", suffix: "-min", extension: "jpg", existing: ["photo-min.jpg"], policy: .number)
        note((name == "photo-min 2.jpg" ? "✓" : "✗") + " naming: \(name ?? "nil")")
        if name != "photo-min 2.jpg" { ok = false }

        note(ok ? "✓ self-test passed" : "✗ self-test failed")
        return ok ? 0 : 1
    }
}
