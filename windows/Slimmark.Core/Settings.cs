using System.Text.Json;
using System.Text.Json.Nodes;
using System.Text.Json.Serialization;

namespace Slimmark.Core;

/// <summary>The engine's settings, as JSON (see core/src/settings.rs). Every field has the engine's default.</summary>
public sealed class EngineSettings
{
    public sealed class ResizeOptions
    {
        public string Mode { get; set; } = "off";          // off | fit | exact | percent
        public int Width { get; set; } = 1920;
        public int Height { get; set; } = 1920;
        public double Percent { get; set; } = 50;
        public bool KeepAspect { get; set; } = true;
        public string Filter { get; set; } = "lanczos";
    }
    public sealed class JpegOptions
    {
        public bool Progressive { get; set; } = true;
        public string Chroma { get; set; } = "420";
        public int Smoothing { get; set; }
    }
    public sealed class PngOptions
    {
        public int MaxColors { get; set; }                  // 0: from the quality
        public int Dithering { get; set; } = 100;
        public int Level { get; set; } = 3;
        public bool Interlace { get; set; }
    }
    public sealed class WebpOptions
    {
        public int Effort { get; set; } = 4;
        public int AlphaQuality { get; set; } = 100;
        public bool NearLossless { get; set; }
    }
    public sealed class AvifOptions
    {
        public int Speed { get; set; } = 6;
        public int AlphaQuality { get; set; } = 90;
        public string Chroma { get; set; } = "420";
    }

    public string Mode { get; set; } = "lossy";            // lossy | lossless
    public int Quality { get; set; } = 80;
    public int? TargetKb { get; set; }
    public int? TargetReduction { get; set; }
    public string Format { get; set; } = "same";           // same | jpeg | png | webp | avif | auto
    public ResizeOptions Resize { get; set; } = new();
    public string Metadata { get; set; } = "remove";       // remove | copyright | keep
    public string ColorProfile { get; set; } = "srgb";     // srgb | keep
    public bool ApplyOrientation { get; set; } = true;
    public string Background { get; set; } = "#FFFFFF";
    public bool KeepOriginalIfLarger { get; set; } = true;
    public JpegOptions Jpeg { get; set; } = new();
    public PngOptions Png { get; set; } = new();
    public WebpOptions Webp { get; set; } = new();
    public AvifOptions Avif { get; set; } = new();

    [JsonIgnore] public bool IsLossless => Mode == "lossless";

    public static readonly JsonSerializerOptions Json = new()
    {
        PropertyNamingPolicy = JsonNamingPolicy.CamelCase,
        PropertyNameCaseInsensitive = true,
        DefaultIgnoreCondition = JsonIgnoreCondition.WhenWritingNull,
    };

    public string ToJson() => JsonSerializer.Serialize(this, Json);

    public static EngineSettings FromJson(string json) =>
        JsonSerializer.Deserialize<EngineSettings>(json, Json) ?? new EngineSettings();

    public EngineSettings Clone() => FromJson(ToJson());

    public bool Same(EngineSettings other) => ToJson() == other.ToJson();

    /// <summary>These settings with a preset's values laid over them (a preset sets only some fields).</summary>
    public EngineSettings Applying(JsonObject patch)
    {
        var node = JsonNode.Parse(ToJson())!.AsObject();
        Merge(node, patch);
        return FromJson(node.ToJsonString());
    }

    static void Merge(JsonObject into, JsonObject from)
    {
        foreach (var (key, value) in from)
        {
            if (value is JsonObject inner && into[key] is JsonObject existing) Merge(existing, inner);
            else into[key] = value?.DeepClone();
        }
    }
}
