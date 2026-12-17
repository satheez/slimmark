use std::fmt;

/// A failure the apps can show. `code` picks the sentence from shared/strings (error.<code>).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub code: &'static str,
    pub detail: String,
}

impl Error {
    pub fn new(code: &'static str, detail: impl Into<String>) -> Self {
        Error {
            code,
            detail: detail.into(),
        }
    }

    pub fn not_found(d: impl Into<String>) -> Self {
        Self::new("notFound", d)
    }
    /// A format the engine can't open. On Mac and Windows the app then tries the system's decoder.
    pub fn unsupported(d: impl Into<String>) -> Self {
        Self::new("unsupported", d)
    }
    pub fn needs_system_decoder(d: impl Into<String>) -> Self {
        Self::new("needsSystemDecoder", d)
    }
    pub fn too_large(d: impl Into<String>) -> Self {
        Self::new("tooLarge", d)
    }
    pub fn decode(d: impl Into<String>) -> Self {
        Self::new("decodeFailed", d)
    }
    pub fn encode(d: impl Into<String>) -> Self {
        Self::new("encodeFailed", d)
    }
    pub fn write(d: impl Into<String>) -> Self {
        Self::new("writeFailed", d)
    }
    pub fn request(d: impl Into<String>) -> Self {
        Self::new("badRequest", d)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.detail)
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;
