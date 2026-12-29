//! Error type for ICU operations.

use std::fmt;

/// Error opening a break iterator or setting its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcuError {
    message: String,
}

impl IcuError {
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

impl fmt::Display for IcuError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "icu error: {}", self.message)
    }
}

impl std::error::Error for IcuError {}
