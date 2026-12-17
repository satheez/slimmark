//! Slimmark's engine, shared by the Mac and Windows apps (through the C interface in ffi.rs) and
//! by the `slimmark` command-line tool. Everything runs on the user's computer.

pub mod archive;
pub mod decode;
pub mod encode;
pub mod error;
pub mod exif;
pub mod ffi;
pub mod pipeline;
pub mod score;
pub mod settings;

pub use error::{Error, Result};
pub use pipeline::{compress, Request, Response};
pub use settings::Settings;

use serde_json::{json, Value};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The engine's version and what it can read and write.
pub fn about() -> Value {
    json!({
        "version": VERSION,
        "reads": ["jpeg", "png", "webp", "tiff", "bmp", "gif", "ico", "tga", "qoi"],
        "readsWithSystem": ["heic", "avif"],
        "writes": ["jpeg", "png", "webp", "avif"],
        "encoders": {
            "jpeg": "mozjpeg",
            "png": "exoquant + oxipng",
            "webp": "libwebp",
            "avif": "rav1e (ravif)"
        }
    })
}

pub fn probe_file(path: &str) -> Result<Value> {
    let bytes = std::fs::read(path).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => Error::not_found(path),
        _ => Error::new("readFailed", e.to_string()),
    })?;
    let p = decode::probe(&bytes)?;
    Ok(json!({
        "ok": true,
        "format": p.format.name(),
        "width": p.width,
        "height": p.height,
        "bytes": bytes.len(),
        "needsSystemDecoder": p.format.needs_system_decoder(),
    }))
}
