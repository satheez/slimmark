using System.Text.Json;
using Slimmark.Core;

namespace Slimmark;

/// <summary>Choices about saving and the app itself, and the last compression settings, kept in
/// %APPDATA%\Slimmark\settings.json.</summary>
public sealed class AppSettings
{
    public string Location { get; set; } = "same";       // same | folder | ask
    public string? Folder { get; set; }
    public string Suffix { get; set; } = "-min";
    public string Existing { get; set; } = "number";     // number | replace | skip
    public bool KeepFolders { get; set; } = true;
    public bool Reveal { get; set; } = true;
    public string Language { get; set; } = "system";     // system | en | ta
    public string Compare { get; set; } = "split";       // split | side | flip
    public EngineSettings? Engine { get; set; }

    static string FilePath => Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "Slimmark", "settings.json");

    public static AppSettings Load()
    {
        try
        {
            if (File.Exists(FilePath))
                return JsonSerializer.Deserialize<AppSettings>(File.ReadAllText(FilePath), EngineSettings.Json) ?? new AppSettings();
        }
        catch (Exception) { }
        return new AppSettings();
    }

    public void Save()
    {
        try
        {
            Directory.CreateDirectory(Path.GetDirectoryName(FilePath)!);
            File.WriteAllText(FilePath, JsonSerializer.Serialize(this, EngineSettings.Json));
        }
        catch (Exception) { }
    }
}
