//! What the user chose: the same JSON shape the Mac and Windows apps send (see shared/presets.json).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Lossy,
    Lossless,
}

/// The format to write. `Same` keeps the original's format where Slimmark can write it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum OutputFormat {
    #[default]
    Same,
    Jpeg,
    Png,
    Webp,
    Avif,
    /// Tries JPEG or PNG, and WebP, and keeps the smallest that still looks the same.
    Auto,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ResizeMode {
    #[default]
    Off,
    /// Fit inside width × height, keeping the aspect ratio.
    Fit,
    /// Exactly width × height. With keepAspect, it fits and then stops (same as Fit).
    Exact,
    Percent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ResizeFilter {
    #[default]
    Lanczos,
    Bicubic,
    Bilinear,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Resize {
    pub mode: ResizeMode,
    pub width: u32,
    pub height: u32,
    pub percent: f32,
    pub keep_aspect: bool,
    pub filter: ResizeFilter,
}

impl Default for Resize {
    fn default() -> Self {
        Resize {
            mode: ResizeMode::Off,
            width: 1920,
            height: 1920,
            percent: 50.0,
            keep_aspect: true,
            filter: ResizeFilter::Lanczos,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Metadata {
    /// Removes EXIF, XMP, comments and thumbnails. GPS goes with them.
    #[default]
    Remove,
    /// Keeps the EXIF block (JPEG output only), with GPS removed.
    Copyright,
    /// Keeps the EXIF block, GPS included (JPEG output only).
    Keep,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ColorProfile {
    /// Converts to sRGB and drops the profile, which every screen and browser shows correctly.
    #[default]
    Srgb,
    /// Keeps the original profile in the file (JPEG and PNG output).
    Keep,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Chroma {
    #[default]
    #[serde(rename = "420")]
    C420,
    #[serde(rename = "422")]
    C422,
    #[serde(rename = "444")]
    C444,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct JpegOptions {
    pub progressive: bool,
    pub chroma: Chroma,
    /// 0 to 100
    pub smoothing: u8,
}

impl Default for JpegOptions {
    fn default() -> Self {
        JpegOptions {
            progressive: true,
            chroma: Chroma::C420,
            smoothing: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PngOptions {
    /// 2 to 256. 0 means "from the quality slider".
    pub max_colors: u16,
    /// 0 to 100
    pub dithering: u8,
    /// Lossless optimisation level, 1 to 6
    pub level: u8,
    pub interlace: bool,
}

impl Default for PngOptions {
    fn default() -> Self {
        PngOptions {
            max_colors: 0,
            dithering: 100,
            level: 3,
            interlace: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WebpOptions {
    /// 0 (fast) to 6 (smallest)
    pub effort: u8,
    pub alpha_quality: u8,
    pub near_lossless: bool,
}

impl Default for WebpOptions {
    fn default() -> Self {
        WebpOptions {
            effort: 4,
            alpha_quality: 100,
            near_lossless: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AvifOptions {
    /// 0 (slowest, smallest) to 10 (fastest)
    pub speed: u8,
    pub alpha_quality: u8,
    pub chroma: Chroma,
}

impl Default for AvifOptions {
    fn default() -> Self {
        AvifOptions {
            speed: 6,
            alpha_quality: 90,
            chroma: Chroma::C420,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub mode: Mode,
    /// 0 to 100
    pub quality: u8,
    /// Highest quality whose file fits in this many kilobytes (1 KB = 1,000 bytes).
    pub target_kb: Option<u32>,
    /// Highest quality that makes the file at least this many percent smaller.
    pub target_reduction: Option<u8>,
    pub format: OutputFormat,
    pub resize: Resize,
    pub metadata: Metadata,
    pub color_profile: ColorProfile,
    pub apply_orientation: bool,
    /// Colour behind transparent pixels when the result can't be transparent (JPEG), as #RRGGBB.
    pub background: String,
    pub keep_original_if_larger: bool,
    pub jpeg: JpegOptions,
    pub png: PngOptions,
    pub webp: WebpOptions,
    pub avif: AvifOptions,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            mode: Mode::Lossy,
            quality: 80,
            target_kb: None,
            target_reduction: None,
            format: OutputFormat::Same,
            resize: Resize::default(),
            metadata: Metadata::Remove,
            color_profile: ColorProfile::Srgb,
            apply_orientation: true,
            background: "#FFFFFF".into(),
            keep_original_if_larger: true,
            jpeg: JpegOptions::default(),
            png: PngOptions::default(),
            webp: WebpOptions::default(),
            avif: AvifOptions::default(),
        }
    }
}

impl Settings {
    pub fn background_rgb(&self) -> [u8; 3] {
        parse_hex(&self.background).unwrap_or([255, 255, 255])
    }
}

fn parse_hex(s: &str) -> Option<[u8; 3]> {
    let h = s.trim().trim_start_matches('#');
    if h.len() != 6 {
        return None;
    }
    let v = u32::from_str_radix(h, 16).ok()?;
    Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_json_gives_defaults() {
        let s: Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(s.quality, 80);
        assert_eq!(s.format, OutputFormat::Same);
        assert!(s.keep_original_if_larger);
        assert_eq!(s.background_rgb(), [255, 255, 255]);
    }

    #[test]
    fn reads_app_json() {
        let s: Settings = serde_json::from_str(
            r##"{"mode":"lossless","format":"webp","targetKb":200,"resize":{"mode":"fit","width":800},"jpeg":{"chroma":"444"},"background":"#102030"}"##,
        )
        .unwrap();
        assert_eq!(s.mode, Mode::Lossless);
        assert_eq!(s.format, OutputFormat::Webp);
        assert_eq!(s.target_kb, Some(200));
        assert_eq!(s.resize.mode, ResizeMode::Fit);
        assert_eq!(s.resize.width, 800);
        assert_eq!(s.resize.height, 1920);
        assert_eq!(s.jpeg.chroma, Chroma::C444);
        assert_eq!(s.background_rgb(), [0x10, 0x20, 0x30]);
    }
}
