//! `IntCompletionDAWG`: integer values with prefix enumeration.

use std::path::Path;

use crate::completer::Completer;
use crate::completion_dawg::completion_keys;
use crate::core::DawgData;
use crate::error::DawgError;
use crate::guide::Guide;

/// A loaded `IntCompletionDAWG` (DAWG 0.8 format).
#[derive(Debug, Clone)]
pub struct IntCompletionDawg {
    data: DawgData,
    guide: Guide,
}

impl IntCompletionDawg {
    /// Loads a dictionary from a file (unit array followed by the guide table).
    pub fn load(path: impl AsRef<Path>) -> Result<Self, DawgError> {
        let bytes = std::fs::read(path)?;
        Self::from_bytes(&bytes)
    }

    /// Loads a dictionary from bytes of a file.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, DawgError> {
        let (data, offset) = DawgData::parse_prefix(bytes, "dawg")?;
        let (guide, _) = Guide::parse_prefix(&bytes[offset..])?;
        Ok(Self { data, guide })
    }

    /// Checks whether the exact key is present.
    pub fn contains(&self, key: &str) -> bool {
        self.data.find(key).is_some()
    }

    /// Returns the value of the key, or `None` if the key is absent.
    pub fn get(&self, key: &str) -> Option<u32> {
        self.data.find(key)
    }

    /// Returns all keys starting with `prefix` in guide traversal order.
    pub fn keys(&self, prefix: &str) -> Vec<String> {
        completion_keys(&self.data, &self.guide, prefix)
    }

    /// Returns `(key, value)` pairs for all keys starting with `prefix`.
    pub fn items(&self, prefix: &str) -> Vec<(String, u32)> {
        let b_prefix = prefix.as_bytes();
        let index = if b_prefix.is_empty() {
            0
        } else {
            match self.data.follow_bytes(b_prefix, 0) {
                Some(i) if i != 0 => i,
                _ => return Vec::new(),
            }
        };
        let mut completer = Completer::new(&self.data, &self.guide);
        completer.start(index, b_prefix);
        let mut out = Vec::new();
        while completer.next() {
            let text = String::from_utf8_lossy(completer.key()).into_owned();
            if let Some(value) = completer.value() {
                out.push((text, value));
            }
        }
        out
    }

    /// Number of units in the dictionary (for diagnostics).
    pub fn unit_count(&self) -> usize {
        self.data.len()
    }
}
