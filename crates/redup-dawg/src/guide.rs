//! Guide table used to enumerate keys of completion dictionaries.

use crate::error::DawgError;

/// Guide table in the DAWG 0.8 format.
#[derive(Debug, Clone)]
pub(crate) struct Guide {
    /// `(child, sibling)` label pairs, one pair per dictionary node.
    units: Vec<u8>,
}

impl Guide {
    /// Parses a guide table: a `u32` pair count followed by `count * 2` bytes.
    ///
    /// Returns the table and the byte offset immediately after it.
    pub(crate) fn parse_prefix(bytes: &[u8]) -> Result<(Self, usize), DawgError> {
        if bytes.len() < 4 {
            return Err(DawgError::new("truncated guide header"));
        }
        let count = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize;
        let bytes_len = count
            .checked_mul(2)
            .ok_or_else(|| DawgError::new("guide size overflow"))?;
        let need = bytes_len
            .checked_add(4)
            .ok_or_else(|| DawgError::new("guide size overflow"))?;
        if bytes.len() < need {
            return Err(DawgError::new("truncated guide body"));
        }
        Ok((
            Self {
                units: bytes[4..need].to_vec(),
            },
            need,
        ))
    }

    /// Number of bytes in the guide table.
    pub(crate) fn size(&self) -> usize {
        self.units.len()
    }

    /// Label of the first child transition of the node at `index`.
    pub(crate) fn child(&self, index: usize) -> u8 {
        self.units.get(index * 2).copied().unwrap_or(0)
    }

    /// Label of the next sibling transition of the node at `index`.
    pub(crate) fn sibling(&self, index: usize) -> u8 {
        self.units.get(index * 2 + 1).copied().unwrap_or(0)
    }
}
