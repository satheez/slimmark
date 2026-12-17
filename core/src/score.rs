//! How close the result looks to the original: a SSIMULACRA2 score from 0 to 100.
//! 90 and up looks identical, 70 to 90 has minor differences, below 70 they're visible.

use image::{imageops::FilterType, RgbaImage};
use ssimulacra2::{compute_frame_ssimulacra2, ColorPrimaries, Rgb, TransferCharacteristic};

/// Pictures are scored at most this wide or tall, which keeps scoring under a second.
const SCORE_SIDE: u32 = 1024;

pub fn label(score: f64) -> &'static str {
    if score >= 90.0 {
        "identical"
    } else if score >= 70.0 {
        "minor"
    } else {
        "visible"
    }
}

fn prepare(img: &RgbaImage) -> RgbaImage {
    let (w, h) = img.dimensions();
    let long = w.max(h);
    if long <= SCORE_SIDE {
        return img.clone();
    }
    let scale = SCORE_SIDE as f64 / long as f64;
    let nw = ((w as f64 * scale).round() as u32).max(1);
    let nh = ((h as f64 * scale).round() as u32).max(1);
    image::imageops::resize(img, nw, nh, FilterType::Triangle)
}

fn to_frame(img: &RgbaImage) -> Option<Rgb> {
    // Transparent areas are judged on a mid-grey background.
    let data: Vec<[f32; 3]> = img
        .pixels()
        .map(|p| {
            let a = p.0[3] as f32 / 255.0;
            let c = |v: u8| (v as f32 / 255.0) * a + 0.5 * (1.0 - a);
            [c(p.0[0]), c(p.0[1]), c(p.0[2])]
        })
        .collect();
    Rgb::new(
        data,
        img.width() as usize,
        img.height() as usize,
        TransferCharacteristic::SRGB,
        ColorPrimaries::BT709,
    )
    .ok()
}

/// None when the pictures differ in size or are too small to score (under 8 × 8).
pub fn score(reference: &RgbaImage, result: &RgbaImage) -> Option<f64> {
    if reference.dimensions() != result.dimensions() || reference.width() < 8 || reference.height() < 8 {
        return None;
    }
    let a = prepare(reference);
    let b = prepare(result);
    let s = compute_frame_ssimulacra2(to_frame(&a)?, to_frame(&b)?).ok()?;
    Some(s.clamp(0.0, 100.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_picture_scores_100() {
        let img = RgbaImage::from_fn(64, 48, |x, y| image::Rgba([(x * 4) as u8, (y * 5) as u8, 128, 255]));
        let s = score(&img, &img).unwrap();
        assert!(s > 99.0, "{s}");
        assert_eq!(label(s), "identical");
    }

    #[test]
    fn different_picture_scores_low() {
        let a = RgbaImage::from_fn(64, 64, |x, y| image::Rgba([(x * 4) as u8, (y * 4) as u8, 0, 255]));
        let b = RgbaImage::from_fn(64, 64, |x, _| image::Rgba([0, 0, (x * 4) as u8, 255]));
        let s = score(&a, &b).unwrap();
        assert!(s < 50.0, "{s}");
    }

    #[test]
    fn tiny_or_mismatched_is_none() {
        let a = RgbaImage::new(4, 4);
        assert!(score(&a, &a).is_none());
        assert!(score(&RgbaImage::new(10, 10), &RgbaImage::new(10, 11)).is_none());
    }
}
