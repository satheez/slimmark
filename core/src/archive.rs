//! "Save as zip": one .zip with the results, keeping sub-folders and file names.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

use serde::Deserialize;
use zip::write::SimpleFileOptions;
use zip::CompressionMethod;

use crate::error::{Error, Result};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZipEntry {
    /// The file to put in.
    pub path: String,
    /// Its name inside the zip, with / between folders.
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZipRequest {
    pub output: String,
    pub entries: Vec<ZipEntry>,
}

/// Cleans a name for inside the zip: forward slashes, no leading slash, no "..".
pub fn safe_name(name: &str) -> String {
    name.replace('\\', "/")
        .split('/')
        .filter(|p| !p.is_empty() && *p != "." && *p != "..")
        .collect::<Vec<_>>()
        .join("/")
}

pub fn write_zip(req: &ZipRequest) -> Result<u64> {
    let out = Path::new(&req.output);
    let tmp = out.with_extension("zip.slimmark-part");
    if let Some(dir) = out.parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir).map_err(|e| Error::write(e.to_string()))?;
        }
    }
    let file = File::create(&tmp).map_err(|e| Error::write(e.to_string()))?;
    let mut z = zip::ZipWriter::new(BufWriter::new(file));
    // Images are already compressed, so they're stored as they are.
    let opts = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Stored)
        .large_file(true);
    let mut used = std::collections::HashSet::new();
    let result = (|| -> Result<()> {
        for e in &req.entries {
            let mut name = safe_name(&e.name);
            if name.is_empty() {
                name = "image".into();
            }
            // Two files with one name: add a number, like the app does when saving to a folder.
            let mut n = 2;
            let base = name.clone();
            while !used.insert(name.clone()) {
                name = numbered(&base, n);
                n += 1;
            }
            let data = std::fs::read(&e.path).map_err(|err| Error::new("readFailed", format!("{}: {err}", e.path)))?;
            z.start_file(name, opts).map_err(|err| Error::write(err.to_string()))?;
            z.write_all(&data).map_err(|err| Error::write(err.to_string()))?;
        }
        let mut w = z.finish().map_err(|err| Error::write(err.to_string()))?;
        w.flush().map_err(|err| Error::write(err.to_string()))?;
        Ok(())
    })();
    if let Err(e) = result {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    std::fs::rename(&tmp, out).map_err(|e| Error::write(e.to_string()))?;
    Ok(std::fs::metadata(out).map(|m| m.len()).unwrap_or(0))
}

/// "photo.jpg" + 2 → "photo 2.jpg"
pub fn numbered(name: &str, n: u32) -> String {
    let (dir, file) = match name.rfind('/') {
        Some(i) => (&name[..=i], &name[i + 1..]),
        None => ("", name),
    };
    match file.rfind('.') {
        Some(i) if i > 0 => format!("{dir}{} {n}{}", &file[..i], &file[i..]),
        _ => format!("{dir}{file} {n}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(safe_name("../a\\b/./c.png"), "a/b/c.png");
        assert_eq!(numbered("a/photo.jpg", 2), "a/photo 2.jpg");
        assert_eq!(numbered(".hidden", 3), ".hidden 3");
    }
}
