//! `RecordDAWG`: a `BytesDAWG` whose payloads decode to fixed-width records.

use std::path::Path;

use crate::bytes_dawg::BytesDawg;
use crate::error::DawgError;
use crate::replaces::CharReplaces;

/// A loaded `RecordDAWG` with big-endian `u16` records.
#[derive(Debug, Clone)]
pub struct RecordDawg {
    inner: BytesDawg,
    width: usize,
}

impl RecordDawg {
    /// Loads a dictionary; `width` is the number of `u16` values in a record.
    pub fn load(path: impl AsRef<Path>, width: usize) -> Result<Self, DawgError> {
        if width == 0 {
            return Err(DawgError::new("record width must be positive"));
        }
        Ok(Self {
            inner: BytesDawg::load(path)?,
            width,
        })
    }

    /// Loads a dictionary from bytes of a file.
    pub fn from_bytes(bytes: &[u8], width: usize) -> Result<Self, DawgError> {
        if width == 0 {
            return Err(DawgError::new("record width must be positive"));
        }
        Ok(Self {
            inner: BytesDawg::from_bytes(bytes)?,
            width,
        })
    }

    /// Checks whether the key is present.
    pub fn contains(&self, key: &str) -> bool {
        self.inner.contains(key)
    }

    /// Returns the records for the key, or `None` if the key is absent.
    pub fn get(&self, key: &str) -> Result<Option<Vec<Vec<u16>>>, DawgError> {
        let Some(values) = self.inner.get(key) else {
            return Ok(None);
        };
        let mut out = Vec::with_capacity(values.len());
        for value in values {
            out.push(self.decode(&value)?);
        }
        Ok(Some(out))
    }

    /// Returns `(key, records)` pairs for every spelling of `key` reachable
    /// via single-character replacements.
    #[allow(clippy::type_complexity)]
    pub fn similar_items(
        &self,
        key: &str,
        replaces: &CharReplaces,
    ) -> Result<Vec<(String, Vec<Vec<u16>>)>, DawgError> {
        let items = self.inner.similar_items(key, replaces);
        let mut out = Vec::with_capacity(items.len());
        for (word, values) in items {
            let mut records = Vec::with_capacity(values.len());
            for value in values {
                records.push(self.decode(&value)?);
            }
            out.push((word, records));
        }
        Ok(out)
    }

    /// Returns record lists for every spelling of `key` reachable via
    /// single-character replacements.
    #[allow(clippy::type_complexity)]
    pub fn similar_item_values(
        &self,
        key: &str,
        replaces: &CharReplaces,
    ) -> Result<Vec<Vec<Vec<u16>>>, DawgError> {
        let items = self.inner.similar_items(key, replaces);
        let mut out = Vec::with_capacity(items.len());
        for (_, values) in items {
            let mut records = Vec::with_capacity(values.len());
            for value in values {
                records.push(self.decode(&value)?);
            }
            out.push(records);
        }
        Ok(out)
    }

    /// Returns all keys with the given prefix (repeated for multiple records).
    pub fn keys(&self, prefix: &str) -> Vec<String> {
        self.inner.keys(prefix)
    }

    /// Number of units in the dictionary (for diagnostics).
    pub fn unit_count(&self) -> usize {
        self.inner.unit_count()
    }

    fn decode(&self, bytes: &[u8]) -> Result<Vec<u16>, DawgError> {
        if bytes.len() != self.width * 2 {
            return Err(DawgError::new(format!(
                "record size mismatch: expected {}, got {}",
                self.width * 2,
                bytes.len()
            )));
        }
        let mut out = Vec::with_capacity(self.width);
        for chunk in bytes.as_chunks::<2>().0 {
            out.push(u16::from_be_bytes(*chunk));
        }
        Ok(out)
    }
}
