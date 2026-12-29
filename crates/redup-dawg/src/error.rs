//! Errors returned while loading or decoding a dictionary.

use std::fmt;

/// Error reading a DAWG dictionary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DawgError {
    message: String,
}

impl DawgError {
    /// Creates an error with the given message.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    /// Error message.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for DawgError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "dawg error: {}", self.message)
    }
}

impl std::error::Error for DawgError {}

impl From<std::io::Error> for DawgError {
    fn from(e: std::io::Error) -> Self {
        DawgError::new(e.to_string())
    }
}
