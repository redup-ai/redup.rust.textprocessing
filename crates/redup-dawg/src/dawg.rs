//! Base `DAWG`: a set of keys with optional integer values and no guide table.

use std::path::Path;

use crate::core::DawgData;
use crate::error::DawgError;

/// A loaded `DAWG` (DAWG 0.8 format).
#[derive(Debug, Clone)]
pub struct Dawg {
    data: DawgData,
}

impl Dawg {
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
        self.data.find(key).is_some()
    }

    /// Returns the value stored for the key, if the key is present.
    pub fn find(&self, key: &str) -> Option<u32> {
        self.data.find(key)
    }

    /// Returns the dictionary keys that are prefixes of `key`.
    pub fn prefixes(&self, key: &str) -> Vec<String> {
        self.data.prefixes(key)
    }

    /// Number of units in the dictionary (for diagnostics).
    pub fn unit_count(&self) -> usize {
        self.data.len()
    }
}
