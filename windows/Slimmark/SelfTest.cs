using System.Text;
using System.Windows;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using Slimmark.Core;

namespace Slimmark;

/// <summary>Slimmark.exe --self-test &lt;folder&gt;: makes a few images, compresses them the way the app does,
/// checks the results and writes self-test.log into the folder. Exits 0 when everything worked.</summary>
public static class SelfTest
{
    static readonly StringBuilder Log = new();
    static string folder = Path.GetTempPath();

    static void Note(string s)
    {
        Console.WriteLine(s);
        Log.AppendLine(s);
        try { File.WriteAllText(Path.Combine(folder, "self-test.log"), Log.ToString()); } catch (Exception) { }
    }

    /// <summary>A photo-like picture (gradient, circles, fine noise), or a flat logo with a transparent band.</summary>
    static BitmapSource MakeImage(int width, int height, bool alpha, bool flat)
    {
        var pixels = new byte[width * height * 4];
        uint seed = 12345;
        for (var y = 0; y < height; y++)
        {
            for (var x = 0; x < width; x++)
            {
                var o = (y * width + x) * 4;
                double t = flat ? (y < height / 2 ? 0 : 1) : (x / (double)width + y / (double)height) / 2;
                double r = 0.36 + (0.98 - 0.36) * t, g = 0.13 + (0.45 - 0.13) * t, b = 0.71 + (0.09 - 0.71) * t;
                for (var i = 0; i < 12; i++)
                {
                    var radius = Math.Min(width, height) / (double)(6 + i);
                    var cx = i * width / 13.0 + radius;
                    var cy = (i * 37) % height + radius;
                    if ((x - cx) * (x - cx) + (y - cy) * (y - cy) <= radius * radius)
                    {
                        r = r * 0.3 + (i % 3) / 2.0 * 0.7;
                        g = g * 0.3 + (i % 5) / 4.0 * 0.7;
                        b = b * 0.3 + 0.6 * 0.7;
                    }
                }
                var noise = 0;
                if (!flat)
                {
                    seed = seed * 1103515245 + 12345;
                    noise = (int)((seed >> 16) % 13) - 6;
                }
                var transparent = alpha && x < width / 3;
                pixels[o] = transparent ? (byte)0 : Clamp(b * 255 + noise);
                pixels[o + 1] = transparent ? (byte)0 : Clamp(g * 255 + noise);
                pixels[o + 2] = transparent ? (byte)0 : Clamp(r * 255 + noise);
                pixels[o + 3] = transparent ? (byte)0 : (byte)255;
            }
        }
        var bitmap = BitmapSource.Create(width, height, 96, 96, PixelFormats.Bgra32, null, pixels, width * 4);
        bitmap.Freeze();
        return bitmap;
    }

    static byte Clamp(double v) => (byte)Math.Clamp((int)Math.Round(v), 0, 255);

    static string Write(BitmapSource image, BitmapEncoder encoder, string name)
    {
        var path = Path.Combine(folder, name);
        encoder.Frames.Add(BitmapFrame.Create(image));
        using var file = File.Create(path);
        encoder.Save(file);
        return path;
    }

    public static int Run(SharedFiles files, string target)
    {
        folder = Path.GetFullPath(target);
        Directory.CreateDirectory(folder);
        Note($"Shared files: {files.Directory}");
        Note($"Engine {Engine.About().Version}");
        var work = Path.Combine(folder, "work");
        Directory.CreateDirectory(work);

        string jpg, png;
        try
        {
            jpg = Write(MakeImage(2400, 1600, false, false), new JpegBitmapEncoder { QualityLevel = 95 }, "photo.jpg");
            png = Write(MakeImage(900, 600, true, true), new PngBitmapEncoder(), "logo.png");
        }
        catch (Exception e)
        {
            Note($"✗ couldn't make the test images: {e.Message}");
            return 1;
        }

        var ok = true;
        void Check(string label, string path, Func<EngineSettings, EngineSettings> change, string expect, bool smaller = true)
        {
            var s = change(files.DefaultSettings);
            var outcome = Compressor.Run(path, null, s, work, label);
            var r = outcome.Result;
            if (!r.Ok || outcome.Output == null || !File.Exists(outcome.Output))
            {
                Note($"✗ {label}: {r.Error} {r.Detail}");
                ok = false;
                return;
            }
            var before = r.OriginalBytes ?? 0;
            var after = r.OutputBytes ?? 0;
            var line = $"{label}: {Formatting.Bytes(before)} → {Formatting.Bytes(after)} ({Formatting.Percent(before, after)}) as {r.Format}";
            if (r.Score is double score) line += $", score {score:0.0}";
            line += $", {r.ElapsedMs} ms";
            // Windows reads JPEG and PNG itself; WebP and AVIF need Store extensions, so only those two are opened.
            var opens = r.Format is not ("jpeg" or "png") || Pictures.Load(outcome.Output) != null;
            var good = r.Format == expect && (!smaller || after < before) && opens;
            Note((good ? "✓ " : "✗ ") + line + (opens ? "" : ", Windows couldn't open the result"));
            if (!good) ok = false;
        }

        EngineSettings With(EngineSettings s, Action<EngineSettings> edit) { edit(s); return s; }

        Check("jpeg-balanced", jpg, s => s, "jpeg");
        Check("jpeg-smallest", jpg, s => files.Find("smallest")!.Apply(s), "jpeg");
        Check("jpeg-to-webp", jpg, s => With(s, x => x.Format = "webp"), "webp");
        Check("jpeg-to-avif", jpg, s => With(s, x => { x.Format = "avif"; x.Avif.Speed = 8; }), "avif");
        Check("jpeg-target-200kb", jpg, s => With(s, x => x.TargetKb = 200), "jpeg");
        Check("jpeg-resize", jpg, s => With(s, x => { x.Resize.Mode = "fit"; x.Resize.Width = 800; x.Resize.Height = 800; }), "jpeg");
        Check("png-palette", png, s => s, "png");
        Check("png-lossless", png, s => files.Find("lossless")!.Apply(s), "png", smaller: false);
        Check("png-to-jpeg", png, s => With(s, x => x.Format = "jpeg"), "jpeg", smaller: false);

        // A file name in Tamil goes through the engine and back.
        var tamil = Path.Combine(folder, "படம்.jpg");
        File.Copy(jpg, tamil, true);
        Check("tamil-name", tamil, s => s, "jpeg");

        // A picture pasted or dropped without a file keeps its own bytes, so its size is the real one.
        var jpgBytes = File.ReadAllBytes(jpg);
        var pngBytes = File.ReadAllBytes(png);
        void Expect(string label, bool good, string detail)
        {
            Note((good ? "✓ " : "✗ ") + $"{label}: {detail}");
            if (!good) ok = false;
        }
        var jfif = new DataObject();
        jfif.SetData("JFIF", new MemoryStream(jpgBytes));
        var keptJpeg = Incoming.Picture(jfif);
        Expect("paste-jpeg", keptJpeg is { Ext: "jpg" } k1 && k1.Data.SequenceEqual(jpgBytes),
            $"{Formatting.Bytes(jpgBytes.Length)} in, {Formatting.Bytes(keptJpeg?.Data.Length ?? 0)} as {keptJpeg?.Ext ?? "nothing"}");
        var pngData = new DataObject();
        pngData.SetData("PNG", new MemoryStream(pngBytes));
        var keptPng = Incoming.Picture(pngData);
        Expect("paste-png", keptPng is { Ext: "png" } k2 && k2.Data.SequenceEqual(pngBytes),
            $"{Formatting.Bytes(pngBytes.Length)} in, {Formatting.Bytes(keptPng?.Data.Length ?? 0)} as {keptPng?.Ext ?? "nothing"}");
        var wrong = new DataObject();
        wrong.SetData("JFIF", new MemoryStream(pngBytes));
        Expect("paste-mislabelled", Incoming.Picture(wrong) == null, "PNG bytes labelled as JPEG are not kept");
        var drop = new DataObject(DataFormats.FileDrop, new[] { jpg });
        Expect("drop-file", Incoming.Files(drop).SequenceEqual(new[] { jpg }), Path.GetFileName(jpg));

        // Saving uses the shared naming rules.
        var name = Naming.OutputName("photo.jpg", "-min", "jpg", ["photo-min.jpg"], ExistingPolicy.Number);
        Note((name == "photo-min 2.jpg" ? "✓" : "✗") + $" naming: {name ?? "null"}");
        if (name != "photo-min 2.jpg") ok = false;

        Note(ok ? "✓ self-test passed" : "✗ self-test failed");
        return ok ? 0 : 1;
    }
}
