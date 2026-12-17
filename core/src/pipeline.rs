//! One image through the engine: decode → turn → colour → resize → encode → measure → save.

use std::fs;
use std::path::Path;
use std::time::Instant;

use image::metadata::Orientation;
use image::{imageops::FilterType, DynamicImage, RgbaImage};
use serde::{Deserialize, Serialize};

use crate::decode::{decode, sniff, SourceFormat};
use crate::encode::{self, Extras, Target};
use crate::error::{Error, Result};
use crate::settings::{ColorProfile, Metadata, Mode, OutputFormat, Resize, ResizeFilter, ResizeMode, Settings};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    /// The file the engine reads.
    pub source: String,
    /// The user's own file, when `source` is a PNG the system made from a HEIC or AVIF.
    /// Sizes and "keep the original" use this one.
    #[serde(default)]
    pub original: Option<String>,
    /// Where to write the result. Nothing else is written.
    pub output: String,
    #[serde(default)]
    pub settings: Settings,
    /// Measure how close the result looks to the original (SSIMULACRA2). Takes a little longer.
    #[serde(default = "yes")]
    pub score: bool,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Response {
    pub ok: bool,
    /// What was written: jpeg, png, webp or avif.
    pub format: String,
    pub extension: String,
    pub original_format: String,
    pub width: u32,
    pub height: u32,
    pub original_width: u32,
    pub original_height: u32,
    pub original_bytes: u64,
    pub output_bytes: u64,
    /// Percent smaller than the original; negative when larger.
    pub saved_percent: f64,
    /// The quality the encoder used, after any search for a target size.
    pub quality: Option<u8>,
    pub score: Option<f64>,
    /// identical, minor or visible
    pub score_label: Option<String>,
    /// The result was larger, so the original was written unchanged.
    pub kept_original: bool,
    pub has_alpha: bool,
    /// Short codes the apps turn into sentences: see warning.* in shared/strings.
    pub warnings: Vec<String>,
    pub elapsed_ms: u64,
}

/// A format the pipeline tried: the bytes, the quality used and the score.
type Tried = (Target, Vec<u8>, Option<u8>, Option<f64>);

pub fn compress(req: &Request) -> Result<Response> {
    let started = Instant::now();
    let s = &req.settings;
    let original_path = req.original.as_deref().unwrap_or(&req.source);
    let original_bytes = read(original_path)?;
    let original_format = sniff(&original_bytes).ok_or_else(|| Error::unsupported("unknown format"))?;
    let source_bytes = match &req.original {
        Some(_) => read(&req.source)?,
        None => original_bytes.clone(),
    };

    let mut warnings: Vec<String> = Vec::new();
    let resize_off = s.resize.mode == ResizeMode::Off;

    // Lossless and nothing to change: squeeze the original file itself, which keeps every pixel.
    if s.mode == Mode::Lossless && resize_off && req.original.is_none() {
        if let Some(r) = lossless_passthrough(&original_bytes, original_format, s)? {
            let (w, h) = crate::decode::probe(&original_bytes).map(|p| (p.width, p.height)).unwrap_or((0, 0));
            return finish(
                req,
                r.0,
                r.1,
                original_format,
                &original_bytes,
                (w, h),
                (w, h),
                Some(100.0),
                None,
                false,
                false,
                warnings,
                started,
            );
        }
    }

    let dec = decode(&source_bytes)?;
    let has_alpha = dec.has_alpha;
    if dec.format == SourceFormat::Gif {
        warnings.push("gifFirstFrame".into());
    }

    let mut img = dec.pixels;
    // EXIF orientation: turn the pixels, or keep the tag so viewers turn them.
    let mut orientation_left: Option<u16> = None;
    if dec.orientation != Orientation::NoTransforms {
        if s.apply_orientation {
            let mut d = DynamicImage::ImageRgba8(img);
            d.apply_orientation(dec.orientation);
            img = d.into_rgba8();
        } else {
            orientation_left = Some(orientation_code(dec.orientation));
        }
    }
    let original_dims = img.dimensions();

    let candidates = targets(s.format, original_format, has_alpha);
    let fixed_target = (candidates.len() == 1).then(|| candidates[0]);

    // Colour profile: keep it only where the user asked and the format can carry it.
    let mut keep_icc: Option<Vec<u8>> = None;
    if let Some(icc) = dec.icc.as_deref() {
        let can_keep = s.color_profile == ColorProfile::Keep && matches!(fixed_target, Some(Target::Jpeg) | Some(Target::Png));
        if can_keep {
            keep_icc = Some(icc.to_vec());
        } else if !to_srgb(&mut img, icc) {
            warnings.push("profileIgnored".into());
        }
    }

    if let Some(r) = resized(&img, &s.resize, has_alpha) {
        img = r;
    }
    let dims = img.dimensions();

    // EXIF the user chose to keep, for JPEG and AVIF.
    let exif = match s.metadata {
        Metadata::Remove => crate::exif::minimal(orientation_left, None, None),
        Metadata::Copyright => {
            let (a, c) = dec.exif.as_deref().map(crate::exif::artist_and_copyright).unwrap_or((None, None));
            crate::exif::minimal(orientation_left, a.as_deref(), c.as_deref())
        }
        Metadata::Keep => dec.exif.as_deref().map(|e| {
            let mut v = if e.starts_with(b"Exif\0\0") {
                e.to_vec()
            } else {
                [b"Exif\0\0".as_slice(), e].concat()
            };
            if orientation_left.is_none() {
                crate::exif::reset_orientation(&mut v);
            }
            v
        }),
    };
    if s.metadata != Metadata::Remove && candidates.iter().any(|t| matches!(t, Target::Png | Target::Webp)) {
        warnings.push("metadataJpegOnly".into());
    }
    let extras = Extras { icc: keep_icc, exif };

    let limit = target_limit(s, original_bytes.len());
    if limit.is_some() && s.mode == Mode::Lossless {
        warnings.push("targetNeedsLossy".into());
    }

    let want_score = req.score || candidates.len() > 1;
    // Each format tried: its bytes, the quality used and the score.
    let mut tried: Vec<Tried> = Vec::new();
    for t in &candidates {
        let t = *t;
        if s.mode == Mode::Lossless && t == Target::Jpeg {
            warnings.push("jpegNotLossless".into());
        }
        if s.mode == Mode::Lossless && t == Target::Avif {
            warnings.push("avifNotLossless".into());
        }
        if t == Target::Jpeg && has_alpha {
            warnings.push("flattened".into());
        }
        let (bytes, q) = match (limit, s.mode) {
            (Some(max), Mode::Lossy) => {
                let (b, q, reached) = search(|q| encode::encode(&img, t, q, s, &extras), max)?;
                if !reached {
                    warnings.push("targetNotReached".into());
                }
                (b, Some(q))
            }
            _ => {
                let q = if s.mode == Mode::Lossless { None } else { Some(s.quality.min(100)) };
                (encode::encode(&img, t, s.quality.min(100), s, &extras)?, q)
            }
        };
        let score = if want_score { measure(&img, &bytes, t, s) } else { None };
        tried.push((t, bytes, q, score));
    }

    let best = if tried.len() == 1 {
        tried.pop()
    } else {
        // Auto: the smallest result that looks about as good as the best-looking one.
        let top = tried.iter().filter_map(|c| c.3).fold(f64::MIN, f64::max);
        let pick = tried
            .iter()
            .enumerate()
            .filter(|(_, c)| c.3.map_or(top == f64::MIN, |sc| sc >= top - 3.0))
            .min_by_key(|(_, c)| c.1.len())
            .map(|(i, _)| i)
            .unwrap_or(0);
        Some(tried.swap_remove(pick))
    };
    let (target, bytes, q, score) = best.expect("at least one target");

    // A bigger file is no use: write the original instead, when nothing else changed.
    let same_format = Some(target) == same_target(original_format) && req.original.is_none();
    if s.keep_original_if_larger && same_format && resize_off && bytes.len() >= original_bytes.len() {
        warnings.retain(|w| w != "targetNotReached");
        return finish(
            req,
            target,
            original_bytes.clone(),
            original_format,
            &original_bytes,
            original_dims,
            original_dims,
            Some(100.0),
            None,
            true,
            has_alpha,
            warnings,
            started,
        );
    }
    finish(
        req,
        target,
        bytes,
        original_format,
        &original_bytes,
        original_dims,
        dims,
        score,
        q,
        false,
        has_alpha && target.supports_alpha(),
        warnings,
        started,
    )
}

#[allow(clippy::too_many_arguments)]
fn finish(
    req: &Request,
    target: Target,
    bytes: Vec<u8>,
    original_format: SourceFormat,
    original: &[u8],
    original_dims: (u32, u32),
    dims: (u32, u32),
    score: Option<f64>,
    quality: Option<u8>,
    kept_original: bool,
    has_alpha: bool,
    mut warnings: Vec<String>,
    started: Instant,
) -> Result<Response> {
    write_atomic(Path::new(&req.output), &bytes)?;
    warnings.sort();
    warnings.dedup();
    let o = original.len() as u64;
    let n = bytes.len() as u64;
    Ok(Response {
        ok: true,
        format: target.name().into(),
        extension: if kept_original {
            original_extension(original_format, target)
        } else {
            target.extension().into()
        },
        original_format: original_format.name().into(),
        width: dims.0,
        height: dims.1,
        original_width: original_dims.0,
        original_height: original_dims.1,
        original_bytes: o,
        output_bytes: n,
        saved_percent: if o == 0 {
            0.0
        } else {
            ((o as f64 - n as f64) / o as f64 * 1000.0).round() / 10.0
        },
        quality,
        score: score.map(|v| (v * 10.0).round() / 10.0),
        score_label: score.map(|v| crate::score::label(v).to_string()),
        kept_original,
        has_alpha,
        warnings,
        elapsed_ms: started.elapsed().as_millis() as u64,
    })
}

fn original_extension(f: SourceFormat, t: Target) -> String {
    match f {
        SourceFormat::Jpeg => "jpg".into(),
        _ => t.extension().into(),
    }
}

fn read(path: &str) -> Result<Vec<u8>> {
    fs::read(path).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => Error::not_found(path),
        _ => Error::new("readFailed", e.to_string()),
    })
}

pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(dir) = path.parent() {
        if !dir.as_os_str().is_empty() {
            fs::create_dir_all(dir).map_err(|e| Error::write(e.to_string()))?;
        }
    }
    let tmp = path.with_extension(format!(
        "{}slimmark-part",
        path.extension().map(|e| format!("{}.", e.to_string_lossy())).unwrap_or_default()
    ));
    fs::write(&tmp, bytes).map_err(|e| Error::write(e.to_string()))?;
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        Error::write(e.to_string())
    })
}

/// The format "Same as original" writes. HEIC, TIFF, BMP, GIF and the rest become JPEG,
/// or PNG when they have transparency.
pub fn same_target(f: SourceFormat) -> Option<Target> {
    match f {
        SourceFormat::Jpeg => Some(Target::Jpeg),
        SourceFormat::Png => Some(Target::Png),
        SourceFormat::Webp => Some(Target::Webp),
        SourceFormat::Avif => Some(Target::Avif),
        _ => None,
    }
}

pub fn targets(f: OutputFormat, original: SourceFormat, has_alpha: bool) -> Vec<Target> {
    let fallback = if has_alpha { Target::Png } else { Target::Jpeg };
    match f {
        OutputFormat::Same => vec![same_target(original).unwrap_or(fallback)],
        OutputFormat::Jpeg => vec![Target::Jpeg],
        OutputFormat::Png => vec![Target::Png],
        OutputFormat::Webp => vec![Target::Webp],
        OutputFormat::Avif => vec![Target::Avif],
        // AVIF is left out: the engine can't decode it to check how it looks.
        OutputFormat::Auto => vec![fallback, Target::Webp],
    }
}

fn target_limit(s: &Settings, original: usize) -> Option<usize> {
    let a = s.target_kb.filter(|k| *k > 0).map(|k| k as usize * 1000);
    let b = s
        .target_reduction
        .filter(|r| *r > 0 && *r < 100)
        .map(|r| original * (100 - r as usize) / 100);
    match (a, b) {
        (Some(x), Some(y)) => Some(x.min(y)),
        (x, y) => x.or(y),
    }
}

/// The highest quality from 1 to 95 whose file fits in `max` bytes. Returns (file, quality, fits).
pub fn search(mut enc: impl FnMut(u8) -> Result<Vec<u8>>, max: usize) -> Result<(Vec<u8>, u8, bool)> {
    let top = enc(95)?;
    if top.len() <= max {
        return Ok((top, 95, true));
    }
    let (mut lo, mut hi) = (1u8, 94u8);
    let mut best: Option<(Vec<u8>, u8)> = None;
    while lo <= hi {
        let mid = lo + (hi - lo) / 2;
        let b = enc(mid)?;
        if b.len() <= max {
            best = Some((b, mid));
            lo = mid + 1;
        } else {
            if mid == 1 {
                break;
            }
            hi = mid - 1;
        }
    }
    match best {
        Some((b, q)) => Ok((b, q, true)),
        None => Ok((enc(1)?, 1, false)),
    }
}

fn measure(reference: &RgbaImage, bytes: &[u8], t: Target, s: &Settings) -> Option<f64> {
    let fmt = match t {
        Target::Jpeg => image::ImageFormat::Jpeg,
        Target::Png => image::ImageFormat::Png,
        Target::Webp => image::ImageFormat::WebP,
        Target::Avif => return None,
    };
    let out = image::load_from_memory_with_format(bytes, fmt).ok()?.into_rgba8();
    if t == Target::Jpeg && reference.pixels().any(|p| p.0[3] < 255) {
        let bg = s.background_rgb();
        let flat = encode::flatten(reference, bg);
        let rgba = RgbaImage::from_fn(reference.width(), reference.height(), |x, y| {
            let i = (y as usize * reference.width() as usize + x as usize) * 3;
            image::Rgba([flat[i], flat[i + 1], flat[i + 2], 255])
        });
        return crate::score::score(&rgba, &out);
    }
    crate::score::score(reference, &out)
}

fn lossless_passthrough(bytes: &[u8], f: SourceFormat, s: &Settings) -> Result<Option<(Target, Vec<u8>)>> {
    let wants = match s.format {
        OutputFormat::Same => same_target(f),
        OutputFormat::Png => Some(Target::Png),
        OutputFormat::Jpeg => Some(Target::Jpeg),
        _ => None,
    };
    match (f, wants) {
        (SourceFormat::Png, Some(Target::Png)) => Ok(Some((Target::Png, encode::optimise_png(bytes, s)?))),
        (SourceFormat::Jpeg, Some(Target::Jpeg)) => {
            // Same pixels, fewer extra blocks. The orientation tag stays so the photo isn't turned.
            let exif = crate::decode::decode_exif_only(bytes);
            let orientation = exif.as_deref().and_then(crate::exif::orientation);
            let keep: Option<Vec<u8>> = match s.metadata {
                Metadata::Remove => crate::exif::minimal(orientation, None, None),
                Metadata::Copyright => {
                    let (a, c) = exif.as_deref().map(crate::exif::artist_and_copyright).unwrap_or((None, None));
                    crate::exif::minimal(orientation, a.as_deref(), c.as_deref())
                }
                Metadata::Keep => exif.map(|e| {
                    if e.starts_with(b"Exif\0\0") {
                        e
                    } else {
                        [b"Exif\0\0".as_slice(), &e].concat()
                    }
                }),
            };
            Ok(encode::strip_jpeg(bytes, keep.as_deref(), true).map(|b| (Target::Jpeg, b)))
        }
        _ => Ok(None),
    }
}

fn orientation_code(o: Orientation) -> u16 {
    match o {
        Orientation::NoTransforms => 1,
        Orientation::FlipHorizontal => 2,
        Orientation::Rotate180 => 3,
        Orientation::FlipVertical => 4,
        Orientation::Rotate90FlipH => 5,
        Orientation::Rotate90 => 6,
        Orientation::Rotate270FlipH => 7,
        Orientation::Rotate270 => 8,
    }
}

/// Converts the pixels from their embedded profile to sRGB. False when the profile can't be used.
fn to_srgb(img: &mut RgbaImage, icc: &[u8]) -> bool {
    let Ok(src) = lcms2::Profile::new_icc(icc) else { return false };
    if let Some(desc) = src.info(lcms2::InfoType::Description, lcms2::Locale::none()) {
        if desc.contains("sRGB") {
            return true;
        }
    }
    let dst = lcms2::Profile::new_srgb();
    let Ok(t) = lcms2::Transform::<[u8; 4], [u8; 4]>::new(
        &src,
        lcms2::PixelFormat::RGBA_8,
        &dst,
        lcms2::PixelFormat::RGBA_8,
        lcms2::Intent::Perceptual,
    ) else {
        return false;
    };
    let px: &mut [[u8; 4]] = bytemuck::cast_slice_mut(img.as_mut());
    t.transform_in_place(px);
    true
}

/// The new size for the resize setting, never larger than the original.
pub fn new_size(w: u32, h: u32, r: &Resize) -> Option<(u32, u32)> {
    let fit = |bw: u32, bh: u32| -> (u32, u32) {
        let bw = if bw == 0 { u32::MAX } else { bw };
        let bh = if bh == 0 { u32::MAX } else { bh };
        let scale = (bw as f64 / w as f64).min(bh as f64 / h as f64).min(1.0);
        (
            ((w as f64 * scale).round() as u32).max(1),
            ((h as f64 * scale).round() as u32).max(1),
        )
    };
    let (nw, nh) = match r.mode {
        ResizeMode::Off => return None,
        ResizeMode::Fit => fit(r.width, r.height),
        ResizeMode::Exact if r.keep_aspect => fit(r.width, r.height),
        ResizeMode::Exact => (r.width.clamp(1, w), r.height.clamp(1, h)),
        ResizeMode::Percent => {
            let p = (r.percent as f64).clamp(1.0, 100.0) / 100.0;
            (((w as f64 * p).round() as u32).max(1), ((h as f64 * p).round() as u32).max(1))
        }
    };
    ((nw, nh) != (w, h)).then_some((nw, nh))
}

fn resized(img: &RgbaImage, r: &Resize, has_alpha: bool) -> Option<RgbaImage> {
    let (nw, nh) = new_size(img.width(), img.height(), r)?;
    let filter = match r.filter {
        ResizeFilter::Lanczos => FilterType::Lanczos3,
        ResizeFilter::Bicubic => FilterType::CatmullRom,
        ResizeFilter::Bilinear => FilterType::Triangle,
    };
    if !has_alpha {
        return Some(image::imageops::resize(img, nw, nh, filter));
    }
    // Premultiply so transparent edges don't turn dark.
    let pre = image::Rgba32FImage::from_fn(img.width(), img.height(), |x, y| {
        let p = img.get_pixel(x, y).0;
        let a = p[3] as f32 / 255.0;
        image::Rgba([p[0] as f32 / 255.0 * a, p[1] as f32 / 255.0 * a, p[2] as f32 / 255.0 * a, a])
    });
    let small = image::imageops::resize(&pre, nw, nh, filter);
    Some(RgbaImage::from_fn(nw, nh, |x, y| {
        let p = small.get_pixel(x, y).0;
        let a = p[3].clamp(0.0, 1.0);
        let un = |c: f32| {
            if a > 0.0 {
                ((c / a).clamp(0.0, 1.0) * 255.0).round() as u8
            } else {
                0
            }
        };
        image::Rgba([un(p[0]), un(p[1]), un(p[2]), (a * 255.0).round() as u8])
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        let r = |mode, width, height, percent| Resize {
            mode,
            width,
            height,
            percent,
            ..Resize::default()
        };
        assert_eq!(new_size(4000, 3000, &r(ResizeMode::Fit, 1920, 1920, 0.0)), Some((1920, 1440)));
        assert_eq!(new_size(4000, 3000, &r(ResizeMode::Fit, 1000, 0, 0.0)), Some((1000, 750)));
        assert_eq!(new_size(800, 600, &r(ResizeMode::Fit, 1920, 1920, 0.0)), None, "never larger");
        assert_eq!(new_size(4000, 3000, &r(ResizeMode::Percent, 0, 0, 50.0)), Some((2000, 1500)));
        let mut e = r(ResizeMode::Exact, 500, 500, 0.0);
        e.keep_aspect = false;
        assert_eq!(new_size(4000, 3000, &e), Some((500, 500)));
        assert_eq!(new_size(4000, 3000, &r(ResizeMode::Off, 1, 1, 1.0)), None);
    }

    #[test]
    fn search_finds_highest_fit() {
        // A fake encoder whose size grows with quality.
        let (b, q, ok) = search(|q| Ok(vec![0; q as usize * 10]), 505).unwrap();
        assert!(ok);
        assert_eq!(q, 50);
        assert_eq!(b.len(), 500);
        let (_, q, ok) = search(|q| Ok(vec![0; 100 + q as usize]), 50).unwrap();
        assert!(!ok);
        assert_eq!(q, 1);
    }

    #[test]
    fn same_format_rules() {
        assert_eq!(targets(OutputFormat::Same, SourceFormat::Heic, false), vec![Target::Jpeg]);
        assert_eq!(targets(OutputFormat::Same, SourceFormat::Tiff, true), vec![Target::Png]);
        assert_eq!(targets(OutputFormat::Same, SourceFormat::Webp, true), vec![Target::Webp]);
        assert_eq!(
            targets(OutputFormat::Auto, SourceFormat::Jpeg, false),
            vec![Target::Jpeg, Target::Webp]
        );
    }
}
