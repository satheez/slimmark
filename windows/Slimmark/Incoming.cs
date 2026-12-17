using System.Windows;

namespace Slimmark;

/// <summary>What arrives through a paste or a drop: files, or a picture with no file behind it.
/// A picture that comes as JPEG, PNG or WebP bytes is kept exactly as it came, so the size shown is
/// the picture's real size. Only a bare bitmap (a screen copy) is turned into a PNG first.</summary>
public static class Incoming
{
    /// <summary>Clipboard and drag formats that carry a picture's own bytes, with the extension each is saved under.</summary>
    static readonly (string Format, string Ext)[] Kept =
    [
        ("JFIF", "jpg"), ("image/jpeg", "jpg"), ("PNG", "png"), ("image/png", "png"), ("image/webp", "webp"),
    ];

    /// <summary>Files in the data, or none.</summary>
    public static string[] Files(IDataObject data) =>
        data.GetDataPresent(DataFormats.FileDrop) && data.GetData(DataFormats.FileDrop) is string[] paths ? paths : [];

    /// <summary>The picture's own bytes, when the data carries them in a format that is kept.</summary>
    public static (byte[] Data, string Ext)? Picture(IDataObject data)
    {
        foreach (var (format, ext) in Kept)
        {
            try
            {
                if (!data.GetDataPresent(format)) continue;
                var bytes = data.GetData(format) switch
                {
                    MemoryStream m => m.ToArray(),
                    byte[] b => b,
                    Stream s => ReadAll(s),
                    _ => null,
                };
                if (bytes != null && Looks(bytes, ext)) return (bytes, ext);
            }
            catch (Exception) { /* a format another app put there but can't hand over */ }
        }
        return null;
    }

    /// <summary>Whether a drag holds anything this app can add.</summary>
    public static bool HasAnything(IDataObject data) =>
        data.GetDataPresent(DataFormats.FileDrop) || Kept.Any(k => data.GetDataPresent(k.Format));

    /// <summary>"Pasted image.jpg", then "Pasted image 2.jpg", never over another file.</summary>
    public static string Destination(string dir, string ext)
    {
        var path = Path.Combine(dir, $"Pasted image.{ext}");
        for (var n = 2; File.Exists(path); n++) path = Path.Combine(dir, $"Pasted image {n}.{ext}");
        return path;
    }

    static byte[] ReadAll(Stream s)
    {
        using var m = new MemoryStream();
        s.CopyTo(m);
        return m.ToArray();
    }

    /// <summary>The bytes start the way that format starts, so a mislabelled format is never kept.</summary>
    static bool Looks(byte[] b, string ext) => ext switch
    {
        "jpg" => b.Length > 3 && b[0] == 0xFF && b[1] == 0xD8 && b[2] == 0xFF,
        "png" => b.Length > 8 && b[0] == 0x89 && b[1] == 0x50 && b[2] == 0x4E && b[3] == 0x47,
        "webp" => b.Length > 12 && b[0] == (byte)'R' && b[1] == (byte)'I' && b[2] == (byte)'F' && b[3] == (byte)'F'
                  && b[8] == (byte)'W' && b[9] == (byte)'E' && b[10] == (byte)'B' && b[11] == (byte)'P',
        _ => false,
    };
}
