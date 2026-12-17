using System.Text.Json;
using System.Text.Json.Nodes;

namespace Slimmark.Core;

/// <summary>One preset from shared/presets.json. Its settings are laid over the current ones.</summary>
public sealed class Preset(string id, JsonObject patch)
{
    public string Id { get; } = id;
    public JsonObject Patch { get; } = patch;
    public EngineSettings Apply(EngineSettings settings) => settings.Applying(Patch);
}

public sealed record Limits(int MaxFileMegabytes, int MaxMegapixels, int MaxBatch);

/// <summary>The files in shared/ that both apps read.</summary>
public sealed class SharedFiles
{
    public static readonly string[] Languages = ["en", "ta"];

    public required string Directory { get; init; }
    public required List<Preset> Presets { get; init; }
    public required string DefaultPreset { get; init; }
    public required Limits Limits { get; init; }
    public required List<string> Extensions { get; init; }
    public required Dictionary<string, Dictionary<string, string>> Strings { get; init; }

    public Preset? Find(string id) => Presets.FirstOrDefault(p => p.Id == id);

    /// <summary>The engine's own settings, with the default preset laid over them.</summary>
    public EngineSettings DefaultSettings => Find(DefaultPreset)?.Apply(new EngineSettings()) ?? new EngineSettings();

    /// <summary>The preset these settings match, or null for Custom.</summary>
    public string? PresetMatching(EngineSettings s) => Presets.FirstOrDefault(p => p.Apply(s).Same(s))?.Id;

    public static SharedFiles Load(string dir)
    {
        var root = JsonNode.Parse(File.ReadAllText(Path.Combine(dir, "presets.json")))!.AsObject();
        var presets = root["presets"]!.AsArray()
            .Select(p => new Preset(p!["id"]!.GetValue<string>(), p["settings"]!.AsObject().DeepClone().AsObject()))
            .ToList();
        var limits = root["limits"]!.Deserialize<Limits>(new JsonSerializerOptions { PropertyNameCaseInsensitive = true })!;
        var strings = new Dictionary<string, Dictionary<string, string>>();
        foreach (var lang in Languages)
        {
            strings[lang] = JsonSerializer.Deserialize<Dictionary<string, string>>(
                File.ReadAllText(Path.Combine(dir, "strings", lang + ".json"))) ?? new();
        }
        return new SharedFiles
        {
            Directory = dir,
            Presets = presets,
            DefaultPreset = root["default"]?.GetValue<string>() ?? "balanced",
            Limits = limits,
            Extensions = root["extensions"]!.AsArray().Select(e => e!.GetValue<string>().ToLowerInvariant()).ToList(),
            Strings = strings,
        };
    }

    /// <summary>The shared folder next to the app, or the repository's while developing.</summary>
    public static string? Locate(string start)
    {
        var dir = new DirectoryInfo(start);
        while (dir != null)
        {
            var candidate = Path.Combine(dir.FullName, "shared");
            if (File.Exists(Path.Combine(candidate, "presets.json"))) return candidate;
            dir = dir.Parent;
        }
        return null;
    }
}

/// <summary>Looks up UI text in shared/strings/&lt;lang&gt;.json and fills in {placeholders}.</summary>
public sealed class Strings(Dictionary<string, Dictionary<string, string>> table, string language)
{
    public string Language { get; } = table.ContainsKey(language) ? language : "en";

    public string T(string key, params (string Name, string Value)[] values)
    {
        string? s = null;
        if (table.TryGetValue(Language, out var lang)) lang.TryGetValue(key, out s);
        if (s == null && table.TryGetValue("en", out var en)) en.TryGetValue(key, out s);
        s ??= key;
        foreach (var (name, value) in values) s = s.Replace("{" + name + "}", value);
        return s;
    }
}
