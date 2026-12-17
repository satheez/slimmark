using System.Runtime.CompilerServices;
using System.Text.Json;
using Slimmark.Core;
using Xunit;

namespace Slimmark.Tests;

/// <summary>Runs the cases in shared/tests. The Mac tests run the same files, so both apps behave alike.</summary>
public class SharedCasesTests
{
    public static string SharedDir([CallerFilePath] string here = "") =>
        Path.GetFullPath(Path.Combine(Path.GetDirectoryName(here)!, "..", "..", "shared"));

    readonly SharedFiles files = SharedFiles.Load(SharedDir());

    static JsonElement Cases(string name) =>
        JsonDocument.Parse(File.ReadAllText(Path.Combine(SharedDir(), "tests", name))).RootElement;

    [Fact]
    public void Naming_()
    {
        foreach (var c in Cases("naming.json").GetProperty("cases").EnumerateArray())
        {
            var got = Naming.OutputName(c.GetProperty("name").GetString()!, c.GetProperty("suffix").GetString()!,
                c.GetProperty("extension").GetString()!,
                c.GetProperty("existing").EnumerateArray().Select(e => e.GetString()!),
                Naming.ParsePolicy(c.GetProperty("policy").GetString()!));
            var expected = c.GetProperty("expected");
            Assert.Equal(expected.ValueKind == JsonValueKind.Null ? null : expected.GetString(), got);
        }
    }

    [Fact]
    public void Formatting_()
    {
        var file = Cases("formatting.json");
        foreach (var c in file.GetProperty("bytes").EnumerateArray())
            Assert.Equal(c.GetProperty("expected").GetString(), Formatting.Bytes(c.GetProperty("bytes").GetInt64()));
        foreach (var c in file.GetProperty("percent").EnumerateArray())
            Assert.Equal(c.GetProperty("expected").GetString(),
                Formatting.Percent(c.GetProperty("original").GetInt64(), c.GetProperty("output").GetInt64()));
        Assert.Equal("72%", Formatting.Saved(1000, 280));
        Assert.Equal("0%", Formatting.Saved(1000, 1100));
    }

    [Fact]
    public void StringsMatchInEveryLanguage()
    {
        var en = files.Strings["en"].Keys.ToHashSet();
        foreach (var lang in SharedFiles.Languages) Assert.True(en.SetEquals(files.Strings[lang].Keys), lang);
        Assert.NotEqual("bottom.saveAll", new Strings(files.Strings, "ta").T("bottom.saveAll"));
        Assert.Contains("3", new Strings(files.Strings, "en").T("queue.count", ("count", "3")));
    }

    [Fact]
    public void Presets()
    {
        Assert.Equal(new[] { "smallest", "balanced", "best", "lossless" }, files.Presets.Select(p => p.Id));
        var baseSettings = files.DefaultSettings;
        Assert.Equal("balanced", files.PresetMatching(baseSettings));
        var best = files.Find("best")!.Apply(baseSettings);
        Assert.Equal(92, best.Quality);
        Assert.Equal("444", best.Jpeg.Chroma);
        Assert.Equal("best", files.PresetMatching(best));
        var custom = baseSettings.Clone();
        custom.Quality = 71;
        Assert.Null(files.PresetMatching(custom));
        var webp = baseSettings.Clone();
        webp.Format = "webp";
        Assert.Equal("balanced", files.PresetMatching(webp));
    }

    [Fact]
    public void SettingsRoundTripThroughJson()
    {
        var s = new EngineSettings { TargetKb = 200 };
        s.Resize.Mode = "fit";
        var json = s.ToJson();
        Assert.Contains("\"targetKb\":200", json);
        Assert.Contains("\"keepOriginalIfLarger\":true", json);
        Assert.DoesNotContain("targetReduction", json);
        Assert.True(EngineSettings.FromJson(json).Same(s));
    }
}

/// <summary>Calls the real engine (slimmark_core.dll, built by build.ps1).</summary>
public class EngineTests
{
    /// <summary>A 24-bit BMP with a smooth gradient, which every image library reads.</summary>
    static byte[] MakeBmp(int width, int height)
    {
        var row = (width * 3 + 3) & ~3;
        var size = 54 + row * height;
        var d = new byte[size];
        void Put32(int v, int at) { for (var i = 0; i < 4; i++) d[at + i] = (byte)((v >> (8 * i)) & 0xFF); }
        void Put16(int v, int at) { for (var i = 0; i < 2; i++) d[at + i] = (byte)((v >> (8 * i)) & 0xFF); }
        d[0] = 0x42; d[1] = 0x4D;
        Put32(size, 2); Put32(54, 10); Put32(40, 14); Put32(width, 18); Put32(height, 22);
        Put16(1, 26); Put16(24, 28); Put32(row * height, 34);
        for (var y = 0; y < height; y++)
            for (var x = 0; x < width; x++)
            {
                var o = 54 + y * row + x * 3;
                d[o] = (byte)(x * 255 / Math.Max(width - 1, 1));
                d[o + 1] = (byte)(y * 255 / Math.Max(height - 1, 1));
                d[o + 2] = (byte)((x + y) * 255 / Math.Max(width + height - 2, 1));
            }
        return d;
    }

    [Fact]
    public void CompressesAndZips()
    {
        var dir = Path.Combine(Path.GetTempPath(), "slimmark-tests-" + Guid.NewGuid());
        Directory.CreateDirectory(dir);
        try
        {
            var src = Path.Combine(dir, "gradient.bmp");
            File.WriteAllBytes(src, MakeBmp(320, 200));
            Assert.NotEqual("?", Engine.About().Version);
            Assert.Equal("bmp", Engine.Probe(src)?.Format);

            var s = new EngineSettings { Format = "jpeg" };
            var output = Path.Combine(dir, "out.jpg");
            var r = Engine.Compress(new CompressRequest(src, null, output, s));
            Assert.True(r.Ok, r.Error + " " + r.Detail);
            Assert.Equal("jpeg", r.Format);
            Assert.Equal("jpg", r.Extension);
            Assert.Equal(320, r.Width);
            Assert.True(r.OutputBytes < r.OriginalBytes);
            Assert.NotNull(r.Score);

            var missing = Engine.Compress(new CompressRequest(Path.Combine(dir, "nope.png"), null, output, s));
            Assert.False(missing.Ok);
            Assert.Equal("notFound", missing.Error);

            // Non-ASCII paths go through as UTF-8.
            var tamil = Path.Combine(dir, "நிழற்படம்.jpg");
            Assert.True(Engine.Compress(new CompressRequest(src, null, tamil, s)).Ok);
            Assert.True(File.Exists(tamil));

            var zip = Path.Combine(dir, "images.zip");
            Assert.Null(Engine.Zip(zip, new[] { new ZipEntry(output, "a/out.jpg") }));
            Assert.True(File.Exists(zip));
        }
        finally
        {
            Directory.Delete(dir, true);
        }
    }
}
