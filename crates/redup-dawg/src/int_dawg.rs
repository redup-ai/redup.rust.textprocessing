//! `IntDAWG`: UTF-8 keys mapped to non-negative integers.

use std::path::Path;

use crate::core::DawgData;
use crate::error::DawgError;

/// A loaded `IntDAWG` (DAWG 0.8 format).
#[derive(Debug, Clone)]
pub struct IntDawg {
    data: DawgData,
}

impl IntDawg {
    /// Loads a dictionary from a file.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, DawgError> {
        let bytes = std::fs::read(path)?;
        Self::from_bytes(&bytes)
    }

    /// Loads a dictionary from bytes of a file.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, DawgError> {
        let (data, _) = DawgData::parse_prefix(bytes, "dawg")?;
        Ok(Self { data })
    }

    /// Checks whether the exact key is present.
    pub fn contains(&self, key: &str) -> bool {
        self.get(key).is_some()
    }

    /// Returns the value of the key, or `None` if the key is absent.
    pub fn get(&self, key: &str) -> Option<u32> {
        self.data.find(key)
    }

    /// Number of units in the dictionary (for diagnostics).
    pub fn unit_count(&self) -> usize {
        self.data.len()
    }
}
