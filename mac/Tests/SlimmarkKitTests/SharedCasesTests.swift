import XCTest
@testable import SlimmarkKit

/// Runs the cases in shared/tests. The Windows tests run the same files, so both apps behave alike.
final class SharedCasesTests: XCTestCase {
    static let repo = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
    static let shared = repo.appendingPathComponent("shared")

    func cases(_ name: String) throws -> [String: Any] {
        let data = try Data(contentsOf: Self.shared.appendingPathComponent("tests/\(name)"))
        return try XCTUnwrap(JSONSerialization.jsonObject(with: data) as? [String: Any])
    }

    func testNaming() throws {
        for case let c as [String: Any] in try XCTUnwrap(cases("naming.json")["cases"] as? [Any]) {
            let got = Naming.outputName(original: c["name"] as! String,
                                        suffix: c["suffix"] as! String,
                                        extension: c["extension"] as! String,
                                        existing: Set(c["existing"] as! [String]),
                                        policy: ExistingPolicy(rawValue: c["policy"] as! String)!)
            XCTAssertEqual(got, c["expected"] as? String, "\(c)")
        }
    }

    func testFormatting() throws {
        let file = try cases("formatting.json")
        for case let c as [String: Any] in try XCTUnwrap(file["bytes"] as? [Any]) {
            let b = (c["bytes"] as! NSNumber).int64Value
            XCTAssertEqual(Formatting.bytes(b), c["expected"] as? String, "\(b)")
        }
        for case let c as [String: Any] in try XCTUnwrap(file["percent"] as? [Any]) {
            let o = (c["original"] as! NSNumber).int64Value, n = (c["output"] as! NSNumber).int64Value
            XCTAssertEqual(Formatting.percent(original: o, output: n), c["expected"] as? String, "\(o) → \(n)")
        }
        XCTAssertEqual(Formatting.saved(original: 1000, output: 280), "72%")
        XCTAssertEqual(Formatting.saved(original: 1000, output: 1100), "0%")
    }

    func testStringsMatchInEveryLanguage() throws {
        let files = try SharedFiles.load(from: Self.shared)
        let en = try XCTUnwrap(files.strings["en"])
        for lang in SharedFiles.languages {
            XCTAssertEqual(Set(try XCTUnwrap(files.strings[lang]).keys), Set(en.keys), lang)
        }
        let s = Strings(table: files.strings, language: "ta")
        XCTAssertNotEqual(s.t("bottom.saveAll"), "bottom.saveAll")
        XCTAssertTrue(Strings(table: files.strings, language: "en").t("queue.count", ["count": "3"]).contains("3"))
    }

    func testPresets() throws {
        let files = try SharedFiles.load(from: Self.shared)
        XCTAssertEqual(files.presets.map(\.id), ["smallest", "balanced", "best", "lossless"])
        let base = files.defaultSettings
        XCTAssertEqual(files.presetMatching(base), "balanced")
        let best = try XCTUnwrap(files.preset("best")).apply(to: base)
        XCTAssertEqual(best.quality, 92)
        XCTAssertEqual(best.jpeg.chroma, "444")
        XCTAssertEqual(files.presetMatching(best), "best")
        var custom = base
        custom.quality = 71
        XCTAssertNil(files.presetMatching(custom))
        // Format and resize belong to no preset, so changing them keeps the preset.
        var webp = base
        webp.format = "webp"
        XCTAssertEqual(files.presetMatching(webp), "balanced")
    }

    func testSettingsRoundTripThroughJSON() throws {
        var s = EngineSettings()
        s.targetKb = 200
        s.resize.mode = "fit"
        let data = try JSONEncoder().encode(s)
        let text = String(decoding: data, as: UTF8.self)
        XCTAssertTrue(text.contains("\"targetKb\":200"))
        XCTAssertTrue(text.contains("\"keepOriginalIfLarger\":true"))
        XCTAssertEqual(try JSONDecoder().decode(EngineSettings.self, from: data), s)
    }
}

/// Calls the real engine, linked from core/.
final class EngineTests: XCTestCase {
    /// A 24-bit BMP with a smooth gradient, which every image library reads.
    func makeBMP(width: Int, height: Int) -> Data {
        let row = (width * 3 + 3) & ~3
        let size = 54 + row * height
        var d = Data(count: size)
        func put32(_ v: Int, _ at: Int) { for i in 0..<4 { d[at + i] = UInt8((v >> (8 * i)) & 0xFF) } }
        func put16(_ v: Int, _ at: Int) { for i in 0..<2 { d[at + i] = UInt8((v >> (8 * i)) & 0xFF) } }
        d[0] = 0x42; d[1] = 0x4D
        put32(size, 2); put32(54, 10); put32(40, 14); put32(width, 18); put32(height, 22)
        put16(1, 26); put16(24, 28); put32(row * height, 34)
        for y in 0..<height {
            for x in 0..<width {
                let o = 54 + y * row + x * 3
                d[o] = UInt8(x * 255 / max(width - 1, 1))
                d[o + 1] = UInt8(y * 255 / max(height - 1, 1))
                d[o + 2] = UInt8((x + y) * 255 / max(width + height - 2, 1))
            }
        }
        return d
    }

    func testCompressesAndZips() throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("slimmark-tests-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let src = dir.appendingPathComponent("gradient.bmp")
        try makeBMP(width: 320, height: 200).write(to: src)

        XCTAssertFalse(Engine.about().version.isEmpty)
        XCTAssertEqual(Engine.probe(src.path)?.format, "bmp")

        var s = EngineSettings()
        s.format = "jpeg"
        let out = dir.appendingPathComponent("out.jpg")
        let r = Engine.compress(CompressRequest(source: src.path, output: out.path, settings: s))
        XCTAssertTrue(r.ok, "\(r)")
        XCTAssertEqual(r.format, "jpeg")
        XCTAssertEqual(r.fileExtension, "jpg")
        XCTAssertEqual(r.width, 320)
        XCTAssertLessThan(try XCTUnwrap(r.outputBytes), try XCTUnwrap(r.originalBytes))
        XCTAssertNotNil(r.score)

        let missing = Engine.compress(CompressRequest(source: dir.appendingPathComponent("nope.png").path,
                                                      output: out.path, settings: s))
        XCTAssertFalse(missing.ok)
        XCTAssertEqual(missing.error, "notFound")

        let zip = dir.appendingPathComponent("images.zip")
        XCTAssertNil(Engine.zip(output: zip.path, entries: [ZipEntry(path: out.path, name: "a/out.jpg")]))
        XCTAssertTrue(FileManager.default.fileExists(atPath: zip.path))
    }
}
