//! Errors returned by the CLD2 detector wrapper.

use std::fmt;

/// Error from the CLD2 detector wrapper.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cld2Error {
    /// The input contains a byte sequence or character that CLD2 rejects.
    ///
    /// `valid_prefix_bytes` is the length of the leading part accepted by
    /// CLD2 before the offending character.
    InvalidText {
        /// Length of the valid leading prefix, in bytes.
        valid_prefix_bytes: usize,
        /// Total input length, in bytes.
        total_bytes: usize,
    },
    /// A hint string contains an interior NUL byte.
    HintContainsNul {
        /// Which hint contained the NUL byte.
        hint: &'static str,
    },
    /// The input is too long for CLD2's 32-bit length parameter.
    InputTooLarge {
        /// Input length in bytes.
        bytes: usize,
    },
    /// CLD2 failed to allocate memory for the result chunks.
    AllocationFailed,
}

impl Cld2Error {
    /// Human-readable error message.
    pub fn message(&self) -> String {
        self.to_string()
    }
}

impl fmt::Display for Cld2Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Cld2Error::InvalidText {
                valid_prefix_bytes,
                total_bytes,
            } => write!(
                f,
                "cld2 rejected input after byte {valid_prefix_bytes} of {total_bytes}"
            ),
            Cld2Error::HintContainsNul { hint } => {
                write!(f, "cld2 {hint} contains a NUL byte")
            }
            Cld2Error::InputTooLarge { bytes } => {
                write!(f, "cld2 input of {bytes} bytes exceeds the 32-bit limit")
            }
            Cld2Error::AllocationFailed => write!(f, "cld2 failed to allocate result chunks"),
        }
    }
}

impl std::error::Error for Cld2Error {}
