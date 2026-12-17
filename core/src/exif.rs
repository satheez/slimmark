//! Just enough EXIF reading and writing for Slimmark's metadata choices: read the orientation,
//! author and copyright, set the orientation to "normal" after rotating the pixels, and build a
//! tiny EXIF block that holds only what the user chose to keep. Nothing here touches pixels.

const ORIENTATION: u16 = 0x0112;
const ARTIST: u16 = 0x013B;
const COPYRIGHT: u16 = 0x8298;

/// Raw TIFF data without the "Exif\0\0" prefix, whichever way the decoder handed it over.
pub fn tiff_part(exif: &[u8]) -> &[u8] {
    if exif.starts_with(b"Exif\0\0") {
        &exif[6..]
    } else {
        exif
    }
}

struct Reader<'a> {
    d: &'a [u8],
    le: bool,
}

impl<'a> Reader<'a> {
    fn new(tiff: &'a [u8]) -> Option<Self> {
        if tiff.len() < 8 {
            return None;
        }
        let le = match &tiff[0..2] {
            b"II" => true,
            b"MM" => false,
            _ => return None,
        };
        let r = Reader { d: tiff, le };
        (r.u16(2)? == 42).then_some(r)
    }
    fn u16(&self, at: usize) -> Option<u16> {
        let b = self.d.get(at..at + 2)?;
        Some(if self.le {
            u16::from_le_bytes([b[0], b[1]])
        } else {
            u16::from_be_bytes([b[0], b[1]])
        })
    }
    fn u32(&self, at: usize) -> Option<u32> {
        let b = self.d.get(at..at + 4)?;
        let a = [b[0], b[1], b[2], b[3]];
        Some(if self.le { u32::from_le_bytes(a) } else { u32::from_be_bytes(a) })
    }
    /// (entry offset, type, count) for each IFD0 entry.
    fn ifd0(&self) -> Vec<(usize, u16, u16, u32)> {
        let mut out = Vec::new();
        let Some(start) = self.u32(4).map(|v| v as usize) else { return out };
        let Some(n) = self.u16(start) else { return out };
        for i in 0..n as usize {
            let e = start + 2 + i * 12;
            if let (Some(tag), Some(typ), Some(count)) = (self.u16(e), self.u16(e + 2), self.u32(e + 4)) {
                out.push((e, tag, typ, count));
            }
        }
        out
    }
    fn ascii(&self, tag: u16) -> Option<String> {
        let (e, _, typ, count) = self.ifd0().into_iter().find(|x| x.1 == tag)?;
        if typ != 2 || count == 0 || count > 4096 {
            return None;
        }
        let count = count as usize;
        let at = if count <= 4 { e + 8 } else { self.u32(e + 8)? as usize };
        let raw = self.d.get(at..at + count)?;
        let s = String::from_utf8_lossy(raw).trim_end_matches('\0').trim().to_string();
        (!s.is_empty()).then_some(s)
    }
}

pub fn orientation(exif: &[u8]) -> Option<u16> {
    let r = Reader::new(tiff_part(exif))?;
    let (e, _, _, _) = r.ifd0().into_iter().find(|x| x.1 == ORIENTATION)?;
    r.u16(e + 8)
}

/// Sets the orientation tag to 1 (normal), for when the pixels have already been turned.
pub fn reset_orientation(exif: &mut [u8]) {
    let start = if exif.starts_with(b"Exif\0\0") { 6 } else { 0 };
    let entry = {
        let Some(r) = Reader::new(&exif[start..]) else { return };
        let le = r.le;
        r.ifd0().into_iter().find(|x| x.1 == ORIENTATION && x.2 == 3).map(|x| (x.0, le))
    };
    if let Some((e, le)) = entry {
        let v = if le { 1u16.to_le_bytes() } else { 1u16.to_be_bytes() };
        let at = start + e + 8;
        exif[at..at + 2].copy_from_slice(&v);
    }
}

pub fn artist_and_copyright(exif: &[u8]) -> (Option<String>, Option<String>) {
    match Reader::new(tiff_part(exif)) {
        Some(r) => (r.ascii(ARTIST), r.ascii(COPYRIGHT)),
        None => (None, None),
    }
}

/// A new EXIF block (with the "Exif\0\0" prefix) holding only the given tags.
pub fn minimal(orientation: Option<u16>, artist: Option<&str>, copyright: Option<&str>) -> Option<Vec<u8>> {
    let mut entries: Vec<(u16, u16, u32, Vec<u8>)> = Vec::new(); // tag, type, count, value bytes
    if let Some(o) = orientation.filter(|o| *o > 1 && *o <= 8) {
        entries.push((ORIENTATION, 3, 1, o.to_be_bytes().to_vec()));
    }
    for (tag, text) in [(ARTIST, artist), (COPYRIGHT, copyright)] {
        if let Some(t) = text.filter(|t| !t.is_empty()) {
            let mut v = t.as_bytes().to_vec();
            v.push(0);
            entries.push((tag, 2, v.len() as u32, v));
        }
    }
    if entries.is_empty() {
        return None;
    }
    entries.sort_by_key(|e| e.0);
    let ifd_len = 2 + entries.len() * 12 + 4;
    let mut extra: Vec<u8> = Vec::new();
    let mut ifd: Vec<u8> = Vec::new();
    ifd.extend_from_slice(&(entries.len() as u16).to_be_bytes());
    for (tag, typ, count, value) in &entries {
        ifd.extend_from_slice(&tag.to_be_bytes());
        ifd.extend_from_slice(&typ.to_be_bytes());
        ifd.extend_from_slice(&count.to_be_bytes());
        if value.len() <= 4 {
            let mut v = value.clone();
            v.resize(4, 0);
            ifd.extend_from_slice(&v);
        } else {
            let offset = 8 + ifd_len + extra.len();
            ifd.extend_from_slice(&(offset as u32).to_be_bytes());
            extra.extend_from_slice(value);
            if extra.len() % 2 == 1 {
                extra.push(0);
            }
        }
    }
    ifd.extend_from_slice(&0u32.to_be_bytes());
    let mut out = b"Exif\0\0MM\0\x2a\0\0\0\x08".to_vec();
    out.extend_from_slice(&ifd);
    out.extend_from_slice(&extra);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minimal_round_trip() {
        let e = minimal(Some(6), Some("Satheez"), Some("© 2026")).unwrap();
        assert_eq!(orientation(&e), Some(6));
        let (a, c) = artist_and_copyright(&e);
        assert_eq!(a.as_deref(), Some("Satheez"));
        assert_eq!(c.as_deref(), Some("© 2026"));
        let mut e2 = e.clone();
        reset_orientation(&mut e2);
        assert_eq!(orientation(&e2), Some(1));
    }

    #[test]
    fn nothing_to_keep() {
        assert!(minimal(Some(1), None, Some("")).is_none());
    }

    #[test]
    fn junk_is_ignored() {
        assert_eq!(orientation(b"nonsense"), None);
        assert_eq!(artist_and_copyright(&[0u8; 3]), (None, None));
    }
}
