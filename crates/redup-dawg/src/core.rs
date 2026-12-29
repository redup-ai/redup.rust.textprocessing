//! Common DAWG core: the array of units and lookup operations.

use crate::error::DawgError;
use crate::units;

/// Internal representation of a DAWG unit array.
#[derive(Debug, Clone)]
pub(crate) struct DawgData {
    units: Vec<u32>,
}

impl DawgData {
    /// Reads a dictionary from a byte slice: a `u32` unit count followed by
    /// that many little-endian `u32` units.
    ///
    /// Returns the dictionary and the byte offset immediately after the unit
    /// array.
    pub(crate) fn parse_prefix(bytes: &[u8], what: &str) -> Result<(Self, usize), DawgError> {
        if bytes.len() < 4 {
            return Err(DawgError::new(format!("truncated {what} header")));
        }
        let count = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize;
        let need = count
            .checked_mul(4)
            .and_then(|body| body.checked_add(4))
            .ok_or_else(|| DawgError::new(format!("{what} size overflow")))?;
        if bytes.len() < need {
            return Err(DawgError::new(format!("truncated {what} body")));
        }
        let mut units = Vec::with_capacity(count);
        for chunk in bytes[4..need].as_chunks::<4>().0 {
            units.push(u32::from_le_bytes(*chunk));
        }
        Ok((Self { units }, need))
    }

    /// Number of units in the dictionary.
    pub(crate) fn len(&self) -> usize {
        self.units.len()
    }

    /// Follows a transition by `label` from the node at `index`.
    pub(crate) fn follow_char(&self, label: u32, index: usize) -> Option<usize> {
        let base = *self.units.get(index)?;
        let offset = units::offset(base);
        let next_index = ((index as u32) ^ offset ^ label) as usize;
        let next = *self.units.get(next_index)?;
        if units::label(next) != label {
            return None;
        }
        Some(next_index)
    }

    /// Follows a byte sequence from the node at `index`.
    pub(crate) fn follow_bytes(&self, bytes: &[u8], mut index: usize) -> Option<usize> {
        for &b in bytes {
            index = self.follow_char(b as u32, index)?;
        }
        Some(index)
    }

    /// Whether the unit at `index` has a leaf child (the key ends here).
    pub(crate) fn has_value(&self, index: usize) -> bool {
        match self.units.get(index) {
            Some(&base) => units::has_leaf(base),
            None => false,
        }
    }

    /// Value of the leaf of the node at `index`.
    pub(crate) fn value(&self, index: usize) -> Option<u32> {
        let base = *self.units.get(index)?;
        let offset = units::offset(base);
        let value_index = ((index as u32) ^ offset) as usize;
        let unit = *self.units.get(value_index)?;
        Some(units::value(unit))
    }

    /// Exact key lookup returning the stored value.
    pub(crate) fn find(&self, key: &str) -> Option<u32> {
        let index = self.follow_bytes(key.as_bytes(), 0)?;
        if !self.has_value(index) {
            return None;
        }
        self.value(index)
    }

    /// Dictionary keys that are prefixes of `key` (`DAWG.prefixes`).
    pub(crate) fn prefixes(&self, key: &str) -> Vec<String> {
        let mut res = Vec::new();
        let bytes = key.as_bytes();
        let mut index = 0usize;
        for (pos, &b) in (1usize..).zip(bytes.iter()) {
            match self.follow_char(b as u32, index) {
                Some(next) if next != 0 => index = next,
                _ => break,
            }
            if self.has_value(index) && pos <= bytes.len() {
                let part = &bytes[..pos];
                if let Ok(s) = std::str::from_utf8(part) {
                    res.push(s.to_string());
                }
            }
        }
        res
    }
}
