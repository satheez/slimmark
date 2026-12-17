//! End-to-end checks: real files in, real files out, with sizes and scores measured.

use std::path::{Path, PathBuf};

use image::{Rgba, RgbaImage};
use slimmark_core::{compress, Request, Settings};

/// A photo-like picture: smooth light, shapes and fine noise, which is what cameras produce.
fn photo(w: u32, h: u32) -> RgbaImage {
    let mut seed = 12345u32;
    RgbaImage::from_fn(w, h, |x, y| {
        seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
        let n = ((seed >> 16) % 13) as i32 - 6;
        let fx = x as f32 / w as f32;
        let fy = y as f32 / h as f32;
        let sky = (fy * 120.0 + 80.0) as i32;
        let sun = (((fx - 0.7).powi(2) + (fy - 0.3).powi(2)).sqrt() * 400.0) as i32;
        let c = |v: i32| (v + n).clamp(0, 255) as u8;
        Rgba([c(220 - sun.min(120) + (fx * 30.0) as i32), c(sky), c(255 - sky / 2), 255])
    })
}

/// A screenshot-like picture with flat colours, "text" lines and a transparent corner.
fn screenshot(w: u32, h: u32) -> RgbaImage {
    RgbaImage::from_fn(w, h, |x, y| {
        if x < w / 6 && y < h / 6 {
            return Rgba([0, 0, 0, 0]);
        }
        if y < 40 {
            return Rgba([40, 44, 52, 255]);
        }
        if (y / 6) % 4 == 0 && (x / 5) % 7 != 0 && x > 30 && x < w - 30 {
            return Rgba([30, 30, 30, 255]);
        }
        if x > w / 2 && y > h / 2 {
            return Rgba([91, 33, 182, (128 + (x % 64) * 2) as u8]);
        }
        Rgba([250, 250, 250, 255])
    })
}

fn save(dir: &Path, name: &str, img: &RgbaImage, fmt: image::ImageFormat) -> PathBuf {
    let p = dir.join(name);
    if fmt == image::ImageFormat::Jpeg {
        image::DynamicImage::ImageRgba8(img.clone())
            .to_rgb8()
            .save_with_format(&p, fmt)
            .unwrap();
    } else {
        img.save_with_format(&p, fmt).unwrap();
    }
    p
}

/// A plain (libjpeg-style, quality 95) JPEG, like many cameras and apps write.
fn camera_jpeg(dir: &Path, name: &str, img: &RgbaImage, exif: Option<&[u8]>) -> PathBuf {
    let rgb = image::DynamicImage::ImageRgba8(img.clone()).to_rgb8();
    let mut buf = Vec::new();
    let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, 95);
    enc.encode_image(&rgb).unwrap();
    if let Some(e) = exif {
        // Insert an APP1 segment straight after SOI.
        let mut out = vec![0xFF, 0xD8, 0xFF, 0xE1];
        out.extend_from_slice(&((e.len() + 2) as u16).to_be_bytes());
        out.extend_from_slice(e);
        out.extend_from_slice(&buf[2..]);
        buf = out;
    }
    let p = dir.join(name);
    std::fs::write(&p, buf).unwrap();
    p
}

fn run(source: &Path, out: &Path, settings: serde_json::Value) -> slimmark_core::Response {
    let s: Settings = serde_json::from_value(settings).unwrap();
    compress(&Request {
        source: source.to_string_lossy().into(),
        original: None,
        output: out.to_string_lossy().into(),
        settings: s,
        score: true,
    })
    .unwrap()
}

#[test]
fn jpeg_gets_smaller_and_still_looks_good() {
    let d = tempfile::tempdir().unwrap();
    let src = camera_jpeg(d.path(), "photo.jpg", &photo(800, 600), None);
    let out = d.path().join("photo-min.jpg");
    let r = run(&src, &out, serde_json::json!({}));
    assert_eq!(r.format, "jpeg");
    assert!(r.output_bytes < r.original_bytes, "{} -> {}", r.original_bytes, r.output_bytes);
    assert!(r.saved_percent > 20.0, "saved {}%", r.saved_percent);
    assert!(r.score.unwrap() > 60.0, "score {:?}", r.score);
    assert_eq!(std::fs::metadata(&out).unwrap().len(), r.output_bytes);
    assert_eq!((r.width, r.height), (800, 600));
}

#[test]
fn png_palette_keeps_transparency() {
    let d = tempfile::tempdir().unwrap();
    let src = save(d.path(), "shot.png", &screenshot(640, 400), image::ImageFormat::Png);
    let out = d.path().join("shot-min.png");
    let r = run(&src, &out, serde_json::json!({}));
    assert_eq!(r.format, "png");
    assert!(r.has_alpha);
    assert!(r.saved_percent > 30.0, "saved {}%", r.saved_percent);
    let back = image::open(&out).unwrap().into_rgba8();
    assert_eq!(back.get_pixel(5, 5).0[3], 0, "transparent corner stays transparent");
    assert_eq!(back.get_pixel(320, 20).0[3], 255);
}

#[test]
fn converts_to_webp_and_avif() {
    let d = tempfile::tempdir().unwrap();
    let src = camera_jpeg(d.path(), "photo.jpg", &photo(400, 300), None);
    let w = run(&src, &d.path().join("a.webp"), serde_json::json!({"format": "webp"}));
    assert_eq!(w.format, "webp");
    assert!(w.output_bytes < w.original_bytes);
    assert!(w.score.is_some());
    let a = run(
        &src,
        &d.path().join("a.avif"),
        serde_json::json!({"format": "avif", "avif": {"speed": 9}}),
    );
    assert_eq!(a.format, "avif");
    assert!(a.output_bytes < a.original_bytes);
    assert!(a.score.is_none(), "AVIF can't be scored by the engine");
    let head = std::fs::read(d.path().join("a.avif")).unwrap();
    assert_eq!(&head[4..8], b"ftyp");
}

#[test]
fn target_size_is_met() {
    let d = tempfile::tempdir().unwrap();
    let src = camera_jpeg(d.path(), "photo.jpg", &photo(1000, 800), None);
    let r = run(&src, &d.path().join("t.jpg"), serde_json::json!({"targetKb": 40}));
    assert!(r.output_bytes <= 40_000, "{}", r.output_bytes);
    assert!(r.quality.is_some());
    assert!(!r.warnings.contains(&"targetNotReached".to_string()));
}

#[test]
fn keeps_the_original_when_the_result_is_bigger() {
    let d = tempfile::tempdir().unwrap();
    // Already squeezed hard: quality 100 can only grow it.
    let first = camera_jpeg(d.path(), "p.jpg", &photo(300, 200), None);
    let small = d.path().join("small.jpg");
    run(&first, &small, serde_json::json!({"quality": 30}));
    let r = run(&small, &d.path().join("again.jpg"), serde_json::json!({"quality": 100}));
    assert!(r.kept_original);
    assert_eq!(r.output_bytes, r.original_bytes);
    assert_eq!(std::fs::read(&small).unwrap(), std::fs::read(d.path().join("again.jpg")).unwrap());
}

#[test]
fn lossless_png_and_jpeg() {
    let d = tempfile::tempdir().unwrap();
    let img = screenshot(300, 200);
    let src = save(d.path(), "s.png", &img, image::ImageFormat::Png);
    let out = d.path().join("s-min.png");
    let r = run(&src, &out, serde_json::json!({"mode": "lossless"}));
    assert!(r.output_bytes <= r.original_bytes);
    assert_eq!(
        image::open(&out).unwrap().into_rgba8().as_raw(),
        img.as_raw(),
        "every pixel the same"
    );

    // A JPEG with a big EXIF block: lossless removes the block, not a single pixel changes.
    let mut exif = slimmark_core::exif::minimal(None, Some("Someone"), Some("Mine")).unwrap();
    exif.extend(std::iter::repeat_n(0u8, 30_000));
    let j = camera_jpeg(d.path(), "e.jpg", &photo(200, 150), Some(&exif));
    let out = d.path().join("e-min.jpg");
    let r = run(&j, &out, serde_json::json!({"mode": "lossless"}));
    assert!(
        r.original_bytes - r.output_bytes > 29_000,
        "{} -> {}",
        r.original_bytes,
        r.output_bytes
    );
    let a = image::open(&j).unwrap().into_rgb8();
    let b = image::open(&out).unwrap().into_rgb8();
    assert_eq!(a.as_raw(), b.as_raw());
}

#[test]
fn turns_photos_by_their_orientation_tag() {
    let d = tempfile::tempdir().unwrap();
    let exif = slimmark_core::exif::minimal(Some(6), None, None).unwrap();
    let src = camera_jpeg(d.path(), "turned.jpg", &photo(400, 200), Some(&exif));
    let r = run(&src, &d.path().join("o.jpg"), serde_json::json!({}));
    assert_eq!((r.width, r.height), (200, 400));
    let r = run(
        &src,
        &d.path().join("o.webp"),
        serde_json::json!({"format": "webp", "resize": {"mode": "fit", "width": 100, "height": 100}}),
    );
    assert_eq!((r.width, r.height), (50, 100));
}

#[test]
fn jpeg_with_transparency_goes_on_the_background() {
    let d = tempfile::tempdir().unwrap();
    let src = save(d.path(), "s.png", &screenshot(200, 200), image::ImageFormat::Png);
    let out = d.path().join("s.jpg");
    let r = run(&src, &out, serde_json::json!({"format": "jpeg", "background": "#FF0000"}));
    assert!(r.warnings.contains(&"flattened".to_string()));
    let back = image::open(&out).unwrap().into_rgb8();
    let p = back.get_pixel(3, 3).0;
    assert!(p[0] > 200 && p[1] < 60 && p[2] < 60, "{p:?}");
}

#[test]
fn auto_picks_a_format() {
    let d = tempfile::tempdir().unwrap();
    let src = camera_jpeg(d.path(), "photo.jpg", &photo(500, 400), None);
    let r = run(&src, &d.path().join("auto"), serde_json::json!({"format": "auto"}));
    assert!(r.format == "jpeg" || r.format == "webp");
    assert!(r.output_bytes < r.original_bytes);
}

#[test]
fn heic_is_handed_to_the_system() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("x.heic");
    std::fs::write(&p, b"\0\0\0\x18ftypheic\0\0\0\0mif1heic....").unwrap();
    let e = compress(&Request {
        source: p.to_string_lossy().into(),
        original: None,
        output: d.path().join("o.jpg").to_string_lossy().into(),
        settings: Settings::default(),
        score: true,
    })
    .unwrap_err();
    assert_eq!(e.code, "needsSystemDecoder");

    // The app makes a PNG with the system decoder and names the HEIC as the original.
    let stand_in = save(d.path(), "x.png", &photo(300, 200), image::ImageFormat::Png);
    let r = compress(&Request {
        source: stand_in.to_string_lossy().into(),
        original: Some(p.to_string_lossy().into()),
        output: d.path().join("o.jpg").to_string_lossy().into(),
        settings: Settings::default(),
        score: false,
    })
    .unwrap();
    assert_eq!(r.format, "jpeg");
    assert_eq!(r.original_format, "heic");
}

#[test]
fn c_interface_round_trip() {
    use std::ffi::{CStr, CString};
    let d = tempfile::tempdir().unwrap();
    let src = camera_jpeg(d.path(), "photo.jpg", &photo(200, 100), None);
    let out = d.path().join("out.webp");
    let req = serde_json::json!({"source": src, "output": out, "settings": {"format": "webp"}}).to_string();
    let c = CString::new(req).unwrap();
    let p = slimmark_core::ffi::slimmark_compress(c.as_ptr());
    let text = unsafe { CStr::from_ptr(p) }.to_str().unwrap().to_owned();
    unsafe { slimmark_core::ffi::slimmark_free(p) };
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["ok"], true, "{text}");
    assert_eq!(v["format"], "webp");

    let bad = CString::new("{nope").unwrap();
    let p = slimmark_core::ffi::slimmark_compress(bad.as_ptr());
    let v: serde_json::Value = serde_json::from_str(unsafe { CStr::from_ptr(p) }.to_str().unwrap()).unwrap();
    unsafe { slimmark_core::ffi::slimmark_free(p) };
    assert_eq!(v["ok"], false);
    assert_eq!(v["error"], "badRequest");

    let path = CString::new(src.to_string_lossy().as_bytes()).unwrap();
    let p = slimmark_core::ffi::slimmark_probe(path.as_ptr());
    let v: serde_json::Value = serde_json::from_str(unsafe { CStr::from_ptr(p) }.to_str().unwrap()).unwrap();
    unsafe { slimmark_core::ffi::slimmark_free(p) };
    assert_eq!(v["format"], "jpeg");
    assert_eq!(v["width"], 200);
}

#[test]
fn zips_keep_names_and_folders() {
    let d = tempfile::tempdir().unwrap();
    let a = camera_jpeg(d.path(), "a.jpg", &photo(50, 50), None);
    let b = save(d.path(), "b.png", &screenshot(60, 60), image::ImageFormat::Png);
    let z = d.path().join("out.zip");
    let req = slimmark_core::archive::ZipRequest {
        output: z.to_string_lossy().into(),
        entries: vec![
            slimmark_core::archive::ZipEntry {
                path: a.to_string_lossy().into(),
                name: "trip/a.jpg".into(),
            },
            slimmark_core::archive::ZipEntry {
                path: b.to_string_lossy().into(),
                name: "b.png".into(),
            },
            slimmark_core::archive::ZipEntry {
                path: b.to_string_lossy().into(),
                name: "b.png".into(),
            },
        ],
    };
    slimmark_core::archive::write_zip(&req).unwrap();
    let mut zr = zip::ZipArchive::new(std::fs::File::open(&z).unwrap()).unwrap();
    let names: Vec<String> = (0..zr.len()).map(|i| zr.by_index(i).unwrap().name().to_string()).collect();
    assert_eq!(names, vec!["trip/a.jpg", "b.png", "b 2.png"]);
}
