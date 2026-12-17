using System.Runtime.InteropServices;
using System.Text.Json;
using System.Text.Json.Serialization;

namespace Slimmark.Core;

/// <summary>What to compress. Original is set when Source is a stand-in Windows decoded (HEIC, AVIF).</summary>
public sealed record CompressRequest(string Source, string? Original, string Output, EngineSettings Settings, bool Score = true);

/// <summary>The engine's answer. On failure only Ok, Error and Detail are set.</summary>
public sealed class CompressResult
{
    public bool Ok { get; set; }
    public string? Error { get; set; }
    public string? Detail { get; set; }
    public string? Format { get; set; }
    public string? Extension { get; set; }
    public string? OriginalFormat { get; set; }
    public int? Width { get; set; }
    public int? Height { get; set; }
    public int? OriginalWidth { get; set; }
    public int? OriginalHeight { get; set; }
    public long? OriginalBytes { get; set; }
    public long? OutputBytes { get; set; }
    public double? SavedPercent { get; set; }
    public int? Quality { get; set; }
    public double? Score { get; set; }
    public string? ScoreLabel { get; set; }
    public bool KeptOriginal { get; set; }
    public bool HasAlpha { get; set; }
    public List<string> Warnings { get; set; } = [];
    public long ElapsedMs { get; set; }

    public static CompressResult Failure(string code, string detail = "") => new() { Ok = false, Error = code, Detail = detail };
}

public sealed record ZipEntry(string Path, string Name);

public sealed record ProbeResult(bool Ok, string? Format, int Width, int Height, long Bytes, bool NeedsSystemDecoder);

public sealed record EngineAbout(string Version, List<string> Reads, List<string> Writes);

/// <summary>Calls into the Rust engine (slimmark_core.dll, next to the app). Thread-safe.</summary>
public static class Engine
{
    const string Lib = "slimmark_core";

    [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
    static extern IntPtr slimmark_version();
    [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
    static extern IntPtr slimmark_compress([MarshalAs(UnmanagedType.LPUTF8Str)] string requestJson);
    [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
    static extern IntPtr slimmark_probe([MarshalAs(UnmanagedType.LPUTF8Str)] string path);
    [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
    static extern IntPtr slimmark_zip([MarshalAs(UnmanagedType.LPUTF8Str)] string requestJson);
    [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
    static extern void slimmark_free(IntPtr s);

    static string Take(IntPtr p)
    {
        if (p == IntPtr.Zero) return """{"ok":false,"error":"internal","detail":"no answer"}""";
        try { return Marshal.PtrToStringUTF8(p) ?? "{}"; }
        finally { slimmark_free(p); }
    }

    static readonly JsonSerializerOptions Json = EngineSettings.Json;

    public static EngineAbout About()
    {
        try { return JsonSerializer.Deserialize<EngineAbout>(Take(slimmark_version()), Json) ?? new("?", [], []); }
        catch (Exception) { return new("?", [], []); }
    }

    public static CompressResult Compress(CompressRequest request)
    {
        var answer = Take(slimmark_compress(JsonSerializer.Serialize(request, Json)));
        try { return JsonSerializer.Deserialize<CompressResult>(answer, Json) ?? CompressResult.Failure("internal", answer); }
        catch (JsonException) { return CompressResult.Failure("internal", answer); }
    }

    /// <summary>The format and size of a file without decoding it, or null if the engine can't tell.</summary>
    public static ProbeResult? Probe(string path)
    {
        var r = JsonSerializer.Deserialize<ProbeResult>(Take(slimmark_probe(path)), Json);
        return r is { Ok: true } ? r : null;
    }

    /// <summary>Writes a zip of the files, stored without recompressing. Returns an error code, or null when it worked.</summary>
    public static string? Zip(string output, IEnumerable<ZipEntry> entries)
    {
        var json = JsonSerializer.Serialize(new { output, entries = entries.ToList() }, Json);
        using var doc = JsonDocument.Parse(Take(slimmark_zip(json)));
        var root = doc.RootElement;
        if (root.TryGetProperty("ok", out var ok) && ok.ValueKind == JsonValueKind.True) return null;
        return root.TryGetProperty("error", out var e) ? e.GetString() : "internal";
    }
}
