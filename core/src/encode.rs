//! The encoders: mozjpeg for JPEG, a palette quantiser plus oxipng for PNG, libwebp for WebP and
//! rav1e (through ravif) for AVIF. Each takes RGBA pixels and returns the finished file's bytes.

use std::borrow::Cow;

use image::RgbaImage;

use crate::error::{Error, Result};
use crate::settings::{Chroma, Mode, Settings};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Jpeg,
    Png,
    Webp,
    Avif,
}

impl Target {
    pub fn name(self) -> &'static str {
        match self {
            Target::Jpeg => "jpeg",
            Target::Png => "png",
            Target::Webp => "webp",
            Target::Avif => "avif",
        }
    }
    pub fn extension(self) -> &'static str {
        match self {
            Target::Jpeg => "jpg",
            Target::Png => "png",
            Target::Webp => "webp",
            Target::Avif => "avif",
        }
    }
    pub fn supports_alpha(self) -> bool {
        self != Target::Jpeg
    }
}

/// Extra blocks to put in the file, already chosen by the pipeline.
#[derive(Default, Clone)]
pub struct Extras {
    pub icc: Option<Vec<u8>>,
    /// With the "Exif\0\0" prefix.
    pub exif: Option<Vec<u8>>,
}

pub fn encode(img: &RgbaImage, target: Target, quality: u8, s: &Settings, extras: &Extras) -> Result<Vec<u8>> {
    let lossless = s.mode == Mode::Lossless;
    match target {
        Target::Jpeg => jpeg(img, if lossless { 100 } else { quality }, s, extras, lossless),
        Target::Png => {
            if lossless {
                png_lossless(img, s, extras)
            } else {
                png_lossy(img, quality, s, extras)
            }
        }
        Target::Webp => webp(img, quality, s, lossless),
        Target::Avif => avif(img, if lossless { 100 } else { quality }, s, extras),
    }
}

/// Puts transparent pixels on a solid colour, for formats without transparency.
pub fn flatten(img: &RgbaImage, bg: [u8; 3]) -> Vec<u8> {
    let mut out = Vec::with_capacity(img.width() as usize * img.height() as usize * 3);
    for p in img.pixels() {
        let [r, g, b, a] = p.0;
        if a == 255 {
            out.extend_from_slice(&[r, g, b]);
        } else {
            let a = a as u32;
            let mix = |c: u8, k: u8| ((c as u32 * a + k as u32 * (255 - a) + 127) / 255) as u8;
            out.extend_from_slice(&[mix(r, bg[0]), mix(g, bg[1]), mix(b, bg[2])]);
        }
    }
    out
}

fn jpeg(img: &RgbaImage, quality: u8, s: &Settings, extras: &Extras, lossless: bool) -> Result<Vec<u8>> {
    let rgb = flatten(img, s.background_rgb());
    let (w, h) = (img.width() as usize, img.height() as usize);
    let quality = quality.clamp(1, 100);
    // mozjpeg reports errors by panicking; turn that into an error the app can show.
    std::panic::catch_unwind(|| -> std::io::Result<Vec<u8>> {
        let mut c = mozjpeg::Compress::new(mozjpeg::ColorSpace::JCS_RGB);
        c.set_size(w, h);
        c.set_quality(quality as f32);
        let chroma = if lossless { Chroma::C444 } else { s.jpeg.chroma };
        let sub = match chroma {
            Chroma::C420 => (2, 2),
            Chroma::C422 => (2, 1),
            Chroma::C444 => (1, 1),
        };
        c.set_chroma_sampling_pixel_sizes(sub, sub);
        if s.jpeg.progressive {
            c.set_progressive_mode();
            c.set_optimize_scans(true);
        }
        c.set_optimize_coding(true);
        if s.jpeg.smoothing > 0 {
            c.set_smoothing_factor(s.jpeg.smoothing.min(100));
        }
        let mut started = c.start_compress(Vec::with_capacity(w * h / 4))?;
        if let Some(exif) = &extras.exif {
            if exif.len() < 65_000 {
                started.write_marker(mozjpeg::Marker::APP(1), exif);
            }
        }
        if let Some(icc) = &extras.icc {
            started.write_icc_profile(icc);
        }
        started.write_scanlines(&rgb)?;
        started.finish()
    })
    .map_err(|_| Error::encode("jpeg encoder stopped"))?
    .map_err(|e| Error::encode(e.to_string()))
}

/// Palette size from the quality slider: 256 colours from quality 70 up, fewer below.
pub fn png_colors(quality: u8, s: &Settings) -> usize {
    if s.png.max_colors >= 2 {
        return s.png.max_colors.min(256) as usize;
    }
    let q = quality.min(100) as f32;
    if q >= 70.0 {
        256
    } else {
        (16.0 + (q / 70.0) * 240.0).round().clamp(2.0, 256.0) as usize
    }
}

fn png_lossy(img: &RgbaImage, quality: u8, s: &Settings, extras: &Extras) -> Result<Vec<u8>> {
    use exoquant::{ditherer, optimizer, Color, Remapper, SimpleColorSpace};
    let colors = png_colors(quality, s);
    // Few colours already (logos, many screenshots): keep them exactly; oxipng makes the palette.
    if fits_palette(img, colors) {
        return png_lossless(img, s, extras);
    }
    let (w, h) = (img.width() as usize, img.height() as usize);
    let pixels: Vec<Color> = img.pixels().map(|p| Color::new(p.0[0], p.0[1], p.0[2], p.0[3])).collect();

    // The palette comes from a sample of at most ~400,000 pixels, so big photos stay quick.
    let step = ((w * h) / 400_000).max(1);
    let sample: exoquant::Histogram = pixels.iter().step_by(step).cloned().collect();
    let space = SimpleColorSpace::default();
    let palette = exoquant::generate_palette(&sample, &space, &optimizer::KMeans, colors);
    let palette = optimizer::Optimizer::optimize_palette(&optimizer::KMeans, &space, &palette, &sample, 4);
    let indexed = if s.png.dithering == 0 {
        Remapper::new(&palette, &space, &ditherer::None).remap(&pixels, w)
    } else if s.png.dithering < 60 {
        Remapper::new(&palette, &space, &ditherer::FloydSteinberg::checkered()).remap(&pixels, w)
    } else {
        Remapper::new(&palette, &space, &ditherer::FloydSteinberg::new()).remap(&pixels, w)
    };
    let (palette, indexed) = exoquant::sort_palette(&palette, &indexed);

    let mut rgb = Vec::with_capacity(palette.len() * 3);
    let mut trns = Vec::with_capacity(palette.len());
    for c in &palette {
        rgb.extend_from_slice(&[c.r, c.g, c.b]);
        trns.push(c.a);
    }
    while trns.last() == Some(&255) {
        trns.pop();
    }

    let mut raw = Vec::new();
    {
        let mut info = png::Info::with_size(w as u32, h as u32);
        info.color_type = png::ColorType::Indexed;
        info.bit_depth = png::BitDepth::Eight;
        info.palette = Some(Cow::Owned(rgb));
        if !trns.is_empty() {
            info.trns = Some(Cow::Owned(trns));
        }
        if let Some(icc) = &extras.icc {
            info.icc_profile = Some(Cow::Owned(icc.clone()));
        }
        let mut enc = png::Encoder::with_info(&mut raw, info).map_err(|e| Error::encode(e.to_string()))?;
        enc.set_compression(png::Compression::Fast);
        let mut wr = enc.write_header().map_err(|e| Error::encode(e.to_string()))?;
        wr.write_image_data(&indexed).map_err(|e| Error::encode(e.to_string()))?;
    }
    let lossy = optimise_png(&raw, s)?;
    // Screenshots and drawings with a few thousand colours (soft text edges) can come out smaller
    // without the palette, because dithering adds noise that compresses badly. Try that too.
    if fits_palette(img, FLAT_COLORS) {
        let exact = png_lossless(img, s, extras)?;
        if exact.len() < lossy.len() {
            return Ok(exact);
        }
    }
    Ok(lossy)
}

/// Up to this many colours, a picture is a screenshot or a drawing rather than a photo.
const FLAT_COLORS: usize = 8192;

fn png_lossless(img: &RgbaImage, s: &Settings, extras: &Extras) -> Result<Vec<u8>> {
    let mut raw = Vec::new();
    {
        let mut info = png::Info::with_size(img.width(), img.height());
        info.color_type = png::ColorType::Rgba;
        info.bit_depth = png::BitDepth::Eight;
        if let Some(icc) = &extras.icc {
            info.icc_profile = Some(Cow::Owned(icc.clone()));
        }
        let mut enc = png::Encoder::with_info(&mut raw, info).map_err(|e| Error::encode(e.to_string()))?;
        enc.set_compression(png::Compression::Fast);
        let mut wr = enc.write_header().map_err(|e| Error::encode(e.to_string()))?;
        wr.write_image_data(img.as_raw()).map_err(|e| Error::encode(e.to_string()))?;
    }
    optimise_png(&raw, s)
}

/// True when the picture has at most `limit` different colours.
fn fits_palette(img: &RgbaImage, limit: usize) -> bool {
    let mut seen = std::collections::HashSet::with_capacity(limit + 1);
    for p in img.pixels() {
        if seen.insert(p.0) && seen.len() > limit {
            return false;
        }
    }
    true
}

/// Lossless PNG squeeze with oxipng. Keeps only the chunks that change how the image looks.
pub fn optimise_png(data: &[u8], s: &Settings) -> Result<Vec<u8>> {
    let mut o = oxipng::Options::from_preset(s.png.level.clamp(1, 6));
    o.strip = oxipng::StripChunks::Safe;
    o.interlace = Some(s.png.interlace);
    o.optimize_alpha = true;
    oxipng::optimize_from_memory(data, &o).map_err(|e| Error::encode(e.to_string()))
}

fn webp(img: &RgbaImage, quality: u8, s: &Settings, lossless: bool) -> Result<Vec<u8>> {
    let opaque = img.pixels().all(|p| p.0[3] == 255);
    let rgb;
    let enc = if opaque {
        rgb = flatten(img, [255, 255, 255]);
        webp::Encoder::from_rgb(&rgb, img.width(), img.height())
    } else {
        webp::Encoder::from_rgba(img.as_raw(), img.width(), img.height())
    };
    let mut config = webp::WebPConfig::new().map_err(|_| Error::encode("webp config"))?;
    config.method = s.webp.effort.min(6) as i32;
    config.alpha_quality = s.webp.alpha_quality.min(100) as i32;
    config.exact = 0;
    if lossless {
        config.lossless = 1;
        config.quality = 100.0;
    } else if s.webp.near_lossless {
        config.lossless = 1;
        config.near_lossless = quality.clamp(0, 100) as i32;
        config.quality = 100.0;
    } else {
        config.quality = quality.clamp(0, 100) as f32;
    }
    let mem = enc.encode_advanced(&config).map_err(|e| Error::encode(format!("{e:?}")))?;
    Ok(mem.to_vec())
}

fn avif(img: &RgbaImage, quality: u8, s: &Settings, extras: &Extras) -> Result<Vec<u8>> {
    let px: Vec<ravif::RGBA8> = img.pixels().map(|p| ravif::RGBA8::new(p.0[0], p.0[1], p.0[2], p.0[3])).collect();
    let mut enc = ravif::Encoder::new()
        .with_quality(quality.clamp(1, 100) as f32)
        .with_alpha_quality(s.avif.alpha_quality.clamp(1, 100) as f32)
        .with_speed(s.avif.speed.clamp(1, 10));
    if let Some(exif) = &extras.exif {
        enc = enc.with_exif(crate::exif::tiff_part(exif).to_vec());
    }
    let out = enc
        .encode_rgba(ravif::Img::new(&px[..], img.width() as usize, img.height() as usize))
        .map_err(|e| Error::encode(e.to_string()))?;
    Ok(out.avif_file)
}

/// Removes EXIF, XMP, comments and other extra blocks from a JPEG without re-encoding it.
/// Keeps JFIF (APP0), the colour profile (APP2 ICC_PROFILE) and Adobe (APP14), which change how it
/// looks. `exif` replaces the EXIF block when given.
pub fn strip_jpeg(data: &[u8], exif: Option<&[u8]>, keep_icc: bool) -> Option<Vec<u8>> {
    if !data.starts_with(&[0xFF, 0xD8]) {
        return None;
    }
    let mut out = Vec::with_capacity(data.len());
    out.extend_from_slice(&[0xFF, 0xD8]);
    let mut i = 2;
    let mut exif_written = false;
    loop {
        // Skip fill bytes before a marker.
        while i < data.len() && data[i] == 0xFF && data.get(i + 1) == Some(&0xFF) {
            i += 1;
        }
        if i + 4 > data.len() || data[i] != 0xFF {
            return None;
        }
        let marker = data[i + 1];
        if marker == 0xDA || marker == 0xD9 {
            // Start of scan: the rest is image data.
            if let (Some(e), false) = (exif, exif_written) {
                push_segment(&mut out, 0xE1, e)?;
            }
            out.extend_from_slice(&data[i..]);
            return Some(out);
        }
        let len = u16::from_be_bytes([data[i + 2], data[i + 3]]) as usize;
        if len < 2 || i + 2 + len > data.len() {
            return None;
        }
        let seg = &data[i..i + 2 + len];
        let body = &data[i + 4..i + 2 + len];
        let keep = match marker {
            0xE0 => true,
            0xE2 => keep_icc && body.starts_with(b"ICC_PROFILE\0"),
            0xEE => true,
            0xE1 | 0xE3..=0xED | 0xEF | 0xFE => false,
            _ => true,
        };
        if keep {
            out.extend_from_slice(seg);
        }
        // Put the new EXIF block straight after JFIF, where readers expect it.
        if marker == 0xE0 || (!exif_written && marker != 0xE0) {
            if let (Some(e), false) = (exif, exif_written) {
                push_segment(&mut out, 0xE1, e)?;
                exif_written = true;
            }
        }
        i += 2 + len;
    }
}

fn push_segment(out: &mut Vec<u8>, marker: u8, body: &[u8]) -> Option<()> {
    let len = body.len() + 2;
    if len > 0xFFFF {
        return None;
    }
    out.extend_from_slice(&[0xFF, marker]);
    out.extend_from_slice(&(len as u16).to_be_bytes());
    out.extend_from_slice(body);
    Some(())
}
