using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using Slimmark.Core;

namespace Slimmark;

/// <summary>HEIC and AVIF are opened by Windows (WIC, with the Store's image extensions) and handed
/// to the engine as a PNG stand-in.</summary>
public static class SystemDecoder
{
    public static string? DecodeToPng(string path, string dir)
    {
        try
        {
            using var stream = File.OpenRead(path);
            var decoder = BitmapDecoder.Create(stream, BitmapCreateOptions.PreservePixelFormat, BitmapCacheOption.OnLoad);
            BitmapSource frame = decoder.Frames[0];
            // The stand-in can't carry the photo's rotation, so apply it now.
            var angle = Orientation(decoder.Frames[0].Metadata as BitmapMetadata) switch { 3 => 180, 6 => 90, 8 => 270, _ => 0 };
            if (angle != 0) frame = new TransformedBitmap(frame, new RotateTransform(angle));
            var encoder = new PngBitmapEncoder();
            encoder.Frames.Add(BitmapFrame.Create(frame));
            var output = Path.Combine(dir, $"standin-{Guid.NewGuid():N}.png");
            using var file = File.Create(output);
            encoder.Save(file);
            return output;
        }
        catch (Exception)
        {
            return null;
        }
    }

    static int Orientation(BitmapMetadata? meta)
    {
        try { return meta?.GetQuery("System.Photo.Orientation") is ushort o ? o : 1; }
        catch (Exception) { return 1; }
    }
}

public static class Pictures
{
    /// <summary>A picture for the screen, read fully so the file isn't kept open. Null if Windows can't read it.</summary>
    public static BitmapSource? Load(string? path, int decodeWidth = 0)
    {
        if (path == null || !File.Exists(path)) return null;
        try
        {
            var image = new BitmapImage();
            image.BeginInit();
            image.CacheOption = BitmapCacheOption.OnLoad;
            image.CreateOptions = BitmapCreateOptions.IgnoreColorProfile;
            image.UriSource = new Uri(path);
            if (decodeWidth > 0) image.DecodePixelWidth = decodeWidth;
            image.EndInit();
            image.Freeze();
            return image;
        }
        catch (Exception)
        {
            return null;
        }
    }

    /// <summary>Like <see cref="Load"/>, but when Windows can't read the file (WebP without the Store extension),
    /// the engine turns it into a PNG in the work folder for the screen. Runs off the UI thread.</summary>
    public static BitmapSource? Preview(string? path, string workDir)
    {
        if (Load(path) is { } picture) return picture;
        if (path == null || !File.Exists(path)) return null;
        try
        {
            var png = Path.Combine(workDir, "preview-" + Convert.ToHexString(System.Security.Cryptography.SHA1.HashData(
                System.Text.Encoding.UTF8.GetBytes(path + File.GetLastWriteTimeUtc(path).Ticks))) + ".png");
            if (!File.Exists(png))
            {
                var settings = new EngineSettings { Format = "png", Mode = "lossless", KeepOriginalIfLarger = false, Metadata = "remove" };
                settings.Png.Level = 1;
                var result = Engine.Compress(new CompressRequest(path, null, png, settings, Score: false));
                if (!result.Ok) return null;
            }
            return Load(png);
        }
        catch (Exception)
        {
            return null;
        }
    }
}

/// <summary>One compression, run off the UI thread. Writes into the app's work folder.</summary>
public static class Compressor
{
    public sealed record Outcome(CompressResult Result, string? Output, string? StandIn);

    public static Outcome Run(string source, string? standIn, EngineSettings settings, string workDir, string name)
    {
        var tmp = Path.Combine(workDir, name + ".part");
        CompressResult Attempt() => Engine.Compress(new CompressRequest(standIn ?? source, standIn == null ? null : source, tmp, settings));
        var result = Attempt();
        if (!result.Ok && result.Error == "needsSystemDecoder" && standIn == null)
        {
            var decoded = SystemDecoder.DecodeToPng(source, workDir);
            if (decoded != null)
            {
                standIn = decoded;
                result = Attempt();
            }
        }
        if (!result.Ok)
        {
            TryDelete(tmp);
            return new Outcome(result, null, standIn);
        }
        var output = Path.Combine(workDir, $"{name}.{result.Extension ?? "img"}");
        try
        {
            File.Move(tmp, output, true);
        }
        catch (Exception e)
        {
            return new Outcome(CompressResult.Failure("writeFailed", e.Message), null, standIn);
        }
        return new Outcome(result, output, standIn);
    }

    public static void TryDelete(string? path)
    {
        if (path == null) return;
        try { File.Delete(path); } catch (Exception) { }
    }
}

/// <summary>The Recycle Bin and File Explorer.</summary>
public static class Shell
{
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    struct FileOp
    {
        public IntPtr Hwnd;
        public uint Func;
        public string From;
        public string? To;
        public ushort Flags;
        public int Aborted;
        public IntPtr NameMappings;
        public string? Title;
    }

    [DllImport("shell32.dll", CharSet = CharSet.Unicode, EntryPoint = "SHFileOperationW")]
    static extern int SHFileOperation(ref FileOp op);

    /// <summary>Moves a file to the Recycle Bin, so it can be brought back.</summary>
    public static void Recycle(string path)
    {
        const uint delete = 3;
        const ushort allowUndo = 0x40, noConfirmation = 0x10, silent = 0x4, noErrorUi = 0x400;
        var op = new FileOp { Func = delete, From = path + "\0\0", Flags = allowUndo | noConfirmation | silent | noErrorUi };
        var code = SHFileOperation(ref op);
        if (code != 0 || op.Aborted != 0) throw new IOException($"Couldn't move {Path.GetFileName(path)} to the Recycle Bin ({code}).");
    }

    public static void Reveal(string path)
    {
        try { Process.Start("explorer.exe", $"/select,\"{path}\""); } catch (Exception) { }
    }

    public static void RevealAll(IReadOnlyList<string> paths)
    {
        if (paths.Count == 0) return;
        var folders = paths.Select(p => Path.GetDirectoryName(p)!).Distinct().ToList();
        if (folders.Count == 1 && paths.Count == 1) Reveal(paths[0]);
        else
        {
            foreach (var f in folders.Take(3))
            {
                try { Process.Start("explorer.exe", $"\"{f}\""); } catch (Exception) { }
            }
        }
    }
}
