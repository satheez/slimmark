//! Opening images: recognise the format from the first bytes, decode to RGBA, and keep the
//! colour profile, EXIF block and orientation for later.

use std::io::Cursor;

use image::metadata::Orientation;
use image::{ImageDecoder, ImageReader, Limits, RgbaImage};

use crate::error::{Error, Result};

/// Formats Slimmark recognises. AVIF and HEIC are read by the system (Apple ImageIO or Windows
/// WIC); the app turns them into PNG for the engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceFormat {
    Jpeg,
    Png,
    Webp,
    Avif,
    Heic,
    Tiff,
    Bmp,
    Gif,
    Ico,
    Tga,
    Qoi,
}

impl SourceFormat {
    pub fn name(self) -> &'static str {
        match self {
            SourceFormat::Jpeg => "jpeg",
            SourceFormat::Png => "png",
            SourceFormat::Webp => "webp",
            SourceFormat::Avif => "avif",
            SourceFormat::Heic => "heic",
            SourceFormat::Tiff => "tiff",
            SourceFormat::Bmp => "bmp",
            SourceFormat::Gif => "gif",
            SourceFormat::Ico => "ico",
            SourceFormat::Tga => "tga",
            SourceFormat::Qoi => "qoi",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        Some(match s.to_ascii_lowercase().as_str() {
            "jpeg" | "jpg" => SourceFormat::Jpeg,
            "png" => SourceFormat::Png,
            "webp" => SourceFormat::Webp,
            "avif" => SourceFormat::Avif,
            "heic" | "heif" => SourceFormat::Heic,
            "tiff" | "tif" => SourceFormat::Tiff,
            "bmp" => SourceFormat::Bmp,
            "gif" => SourceFormat::Gif,
            "ico" => SourceFormat::Ico,
            "tga" => SourceFormat::Tga,
            "qoi" => SourceFormat::Qoi,
            _ => return None,
        })
    }

    /// Only the system can decode these (see the type's note).
    pub fn needs_system_decoder(self) -> bool {
        matches!(self, SourceFormat::Avif | SourceFormat::Heic)
    }
}

/// Recognises a format from its first bytes. Extensions lie; the bytes don't.
pub fn sniff(b: &[u8]) -> Option<SourceFormat> {
    if b.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some(SourceFormat::Jpeg);
    }
    if b.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some(SourceFormat::Png);
    }
    if b.len() >= 12 && &b[0..4] == b"RIFF" && &b[8..12] == b"WEBP" {
        return Some(SourceFormat::Webp);
    }
    if b.len() >= 12 && &b[4..8] == b"ftyp" {
        // The ISO media brands: AVIF and the HEIF family.
        let size = u32::from_be_bytes([b[0], b[1], b[2], b[3]]) as usize;
        let end = size.clamp(16, 64).min(b.len());
        let brands: Vec<&[u8]> = std::iter::once(&b[8..12]).chain(b[16.min(end)..end].chunks(4)).collect();
        if brands.iter().any(|x| *x == b"avif" || *x == b"avis") {
            return Some(SourceFormat::Avif);
        }
        if brands
            .iter()
            .any(|x| matches!(*x, b"heic" | b"heix" | b"hevc" | b"hevx" | b"heim" | b"heis" | b"mif1" | b"msf1"))
        {
            return Some(SourceFormat::Heic);
        }
        return None;
    }
    if b.starts_with(b"II*\0") || b.starts_with(b"MM\0*") {
        return Some(SourceFormat::Tiff);
    }
    if b.starts_with(b"BM") {
        return Some(SourceFormat::Bmp);
    }
    if b.starts_with(b"GIF87a") || b.starts_with(b"GIF89a") {
        return Some(SourceFormat::Gif);
    }
    if b.starts_with(b"qoif") {
        return Some(SourceFormat::Qoi);
    }
    if b.starts_with(&[0, 0, 1, 0]) {
        return Some(SourceFormat::Ico);
    }
    None
}

pub struct Decoded {
    pub pixels: RgbaImage,
    pub format: SourceFormat,
    /// Some pixel is less than fully opaque.
    pub has_alpha: bool,
    pub icc: Option<Vec<u8>>,
    pub exif: Option<Vec<u8>>,
    pub orientation: Orientation,
}

/// Biggest picture the engine opens, so a broken or hostile file can't use up all memory.
pub const MAX_PIXELS: u64 = 400_000_000;

pub fn decode(bytes: &[u8]) -> Result<Decoded> {
    let format = sniff(bytes).ok_or_else(|| Error::unsupported("unknown format"))?;
    if format.needs_system_decoder() {
        return Err(Error::needs_system_decoder(format.name()));
    }
    let image_format = match format {
        SourceFormat::Jpeg => image::ImageFormat::Jpeg,
        SourceFormat::Png => image::ImageFormat::Png,
        SourceFormat::Webp => image::ImageFormat::WebP,
        SourceFormat::Tiff => image::ImageFormat::Tiff,
        SourceFormat::Bmp => image::ImageFormat::Bmp,
        SourceFormat::Gif => image::ImageFormat::Gif,
        SourceFormat::Ico => image::ImageFormat::Ico,
        SourceFormat::Tga => image::ImageFormat::Tga,
        SourceFormat::Qoi => image::ImageFormat::Qoi,
        SourceFormat::Avif | SourceFormat::Heic => unreachable!(),
    };
    let mut reader = ImageReader::with_format(Cursor::new(bytes), image_format);
    let mut limits = Limits::default();
    limits.max_alloc = Some(4 * 1024 * 1024 * 1024);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().map_err(|e| Error::decode(e.to_string()))?;
    let (w, h) = decoder.dimensions();
    if w == 0 || h == 0 {
        return Err(Error::decode("empty image"));
    }
    if w as u64 * h as u64 > MAX_PIXELS {
        return Err(Error::too_large(format!("{w}×{h}")));
    }
    let icc = decoder.icc_profile().ok().flatten();
    let exif = decoder.exif_metadata().ok().flatten();
    let mut orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    if orientation == Orientation::NoTransforms {
        if let Some(o) = exif
            .as_deref()
            .and_then(crate::exif::orientation)
            .and_then(|v| Orientation::from_exif(v as u8))
        {
            orientation = o;
        }
    }
    let color_has_alpha = decoder.color_type().has_alpha();
    let img = image::DynamicImage::from_decoder(decoder).map_err(|e| Error::decode(e.to_string()))?;
    let pixels = img.into_rgba8();
    let has_alpha = color_has_alpha && pixels.pixels().any(|p| p.0[3] < 255);
    Ok(Decoded {
        pixels,
        format,
        has_alpha,
        icc,
        exif,
        orientation,
    })
}

/// The EXIF block of a JPEG, read from its headers only.
pub fn decode_exif_only(bytes: &[u8]) -> Option<Vec<u8>> {
    let reader = ImageReader::with_format(Cursor::new(bytes), image::ImageFormat::Jpeg);
    let mut d = reader.into_decoder().ok()?;
    d.exif_metadata().ok().flatten()
}

/// Size and format without decoding the pixels, for the list.
pub struct Probe {
    pub format: SourceFormat,
    pub width: u32,
    pub height: u32,
}

pub fn probe(bytes: &[u8]) -> Result<Probe> {
    let format = sniff(bytes).ok_or_else(|| Error::unsupported("unknown format"))?;
    if format.needs_system_decoder() {
        return Ok(Probe {
            format,
            width: 0,
            height: 0,
        });
    }
    let reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| Error::decode(e.to_string()))?;
    let (width, height) = reader.into_dimensions().map_err(|e| Error::decode(e.to_string()))?;
    Ok(Probe { format, width, height })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sniffs_magic_bytes() {
        assert_eq!(sniff(&[0xFF, 0xD8, 0xFF, 0xE0]), Some(SourceFormat::Jpeg));
        assert_eq!(sniff(b"\x89PNG\r\n\x1a\n...."), Some(SourceFormat::Png));
        assert_eq!(sniff(b"RIFF\0\0\0\0WEBPVP8 "), Some(SourceFormat::Webp));
        assert_eq!(sniff(b"\0\0\0\x1cftypavif\0\0\0\0avifmif1miaf"), Some(SourceFormat::Avif));
        assert_eq!(sniff(b"\0\0\0\x18ftypheic\0\0\0\0mif1heic"), Some(SourceFormat::Heic));
        assert_eq!(sniff(b"\0\0\0\x18ftypmif1\0\0\0\0mif1heic"), Some(SourceFormat::Heic));
        assert_eq!(sniff(b"\0\0\0\x18ftypisom\0\0\0\0isomiso2"), None);
        assert_eq!(sniff(b"GIF89a"), Some(SourceFormat::Gif));
        assert_eq!(sniff(b"hello"), None);
    }

    #[test]
    fn system_formats_are_handed_back() {
        let e = decode(b"\0\0\0\x18ftypheic\0\0\0\0mif1heic").err().unwrap();
        assert_eq!(e.code, "needsSystemDecoder");
    }
}
