//! Error type for dictionary loading and format validation.

use std::fmt;
use std::path::PathBuf;

/// Error returned while loading a turglem dictionary file.
#[derive(Debug)]
pub enum TurglemError {
    /// A file could not be read.
    Io {
        /// Path of the file that failed to load.
        path: PathBuf,
        /// Underlying I/O error.
        source: std::io::Error,
    },
    /// A file is truncated, malformed, or violates the format invariants.
    InvalidFormat {
        /// Which kind of file was being parsed.
        what: &'static str,
        /// Description of the format violation.
        message: String,
    },
}

impl TurglemError {
    pub(crate) fn format(what: &'static str, message: impl Into<String>) -> Self {
        TurglemError::InvalidFormat {
            what,
            message: message.into(),
        }
    }
}

impl fmt::Display for TurglemError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TurglemError::Io { path, source } => {
                write!(f, "failed to read {}: {source}", path.display())
            }
            TurglemError::InvalidFormat { what, message } => {
                write!(f, "invalid {what}: {message}")
            }
        }
    }
}

impl std::error::Error for TurglemError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            TurglemError::Io { source, .. } => Some(source),
            TurglemError::InvalidFormat { .. } => None,
        }
    }
}
