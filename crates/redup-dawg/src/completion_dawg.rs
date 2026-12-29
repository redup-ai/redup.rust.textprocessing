//! `CompletionDAWG`: a set of keys with a guide table for prefix enumeration.

use std::path::Path;

use crate::completer::Completer;
use crate::core::DawgData;
use crate::error::DawgError;
use crate::guide::Guide;

/// A loaded `CompletionDAWG` (DAWG 0.8 format).
#[derive(Debug, Clone)]
pub struct CompletionDawg {
    pub(crate) data: DawgData,
    pub(crate) guide: Guide,
}

impl CompletionDawg {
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

    /// Returns all keys starting with `prefix` in guide traversal order.
    pub fn keys(&self, prefix: &str) -> Vec<String> {
        completion_keys(&self.data, &self.guide, prefix)
    }

    /// Number of units in the dictionary (for diagnostics).
    pub fn unit_count(&self) -> usize {
        self.data.len()
    }
}

/// Collects all keys below the node at `index` in completer traversal order.
pub(crate) fn collect_from(
    dic: &DawgData,
    guide: &Guide,
    index: usize,
    prefix: &[u8],
) -> Vec<Vec<u8>> {
    let mut completer = Completer::new(dic, guide);
    completer.start(index, prefix);
    let mut out = Vec::new();
    while completer.next() {
        out.push(completer.key().to_vec());
    }
    out
}

/// Enumerates keys of a completion dictionary with the given prefix.
pub(crate) fn completion_keys(dic: &DawgData, guide: &Guide, prefix: &str) -> Vec<String> {
    let b_prefix = prefix.as_bytes();
    let index = match dic.follow_bytes(b_prefix, 0) {
        Some(i) => i,
        None => return Vec::new(),
    };
    let keys = collect_from(dic, guide, index, b_prefix);
    keys.into_iter()
        .map(|k| String::from_utf8_lossy(&k).into_owned())
        .collect()
}
