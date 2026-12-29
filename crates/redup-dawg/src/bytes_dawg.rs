//! `BytesDAWG`: keys followed by a separator and base64-encoded payloads.

use std::path::Path;

use crate::base64;
use crate::completion_dawg::{collect_from, completion_keys};
use crate::core::DawgData;
use crate::error::DawgError;
use crate::guide::Guide;
use crate::replaces::CharReplaces;

/// Separator between a key and its payload (`PAYLOAD_SEPARATOR` in DAWG 0.8).
pub const PAYLOAD_SEPARATOR: u8 = 0x01;

/// A loaded `BytesDAWG` (DAWG 0.8 format).
#[derive(Debug, Clone)]
pub struct BytesDawg {
    data: DawgData,
    guide: Guide,
}

impl BytesDawg {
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

    /// Checks whether the key is present.
    pub fn contains(&self, key: &str) -> bool {
        self.follow_key(key.as_bytes()).is_some()
    }

    /// Returns the list of payloads for the key, or `None` if the key is absent.
    pub fn get(&self, key: &str) -> Option<Vec<Vec<u8>>> {
        let index = self.follow_key(key.as_bytes())?;
        let values = self.value_for_index(index);
        if values.is_empty() {
            None
        } else {
            Some(values)
        }
    }

    /// Returns all keys with the given prefix (repeated for multiple payloads).
    pub fn keys(&self, prefix: &str) -> Vec<String> {
        let b_prefix = prefix.as_bytes();
        let index = if b_prefix.is_empty() {
            0
        } else {
            match self.data.follow_bytes(b_prefix, 0) {
                Some(i) if i != 0 => i,
                _ => return Vec::new(),
            }
        };
        let keys = collect_from(&self.data, &self.guide, index, b_prefix);
        let mut out = Vec::new();
        for key in keys {
            if let Some(pos) = key.iter().position(|&b| b == PAYLOAD_SEPARATOR) {
                let part = &key[..pos];
                out.push(String::from_utf8_lossy(part).into_owned());
            }
        }
        out
    }

    /// Returns `(key, payloads)` pairs for every spelling of `key` reachable
    /// via single-character replacements.
    pub fn similar_items(&self, key: &str, replaces: &CharReplaces) -> Vec<(String, Vec<Vec<u8>>)> {
        let chars: Vec<char> = key.chars().collect();
        self.similar_items_rec("", &chars, 0, 0, replaces)
    }

    /// Returns payload lists for every spelling of `key` reachable via
    /// single-character replacements.
    pub fn similar_item_values(&self, key: &str, replaces: &CharReplaces) -> Vec<Vec<Vec<u8>>> {
        self.similar_items(key, replaces)
            .into_iter()
            .map(|(_, values)| values)
            .collect()
    }

    fn follow_key(&self, key: &[u8]) -> Option<usize> {
        let index = self.data.follow_bytes(key, 0)?;
        if index == 0 {
            return None;
        }
        let sep = self.data.follow_bytes(&[PAYLOAD_SEPARATOR], index)?;
        if sep == 0 { None } else { Some(sep) }
    }

    fn value_for_index(&self, index: usize) -> Vec<Vec<u8>> {
        collect_from(&self.data, &self.guide, index, &[])
            .into_iter()
            .map(|key| base64::decode(&key))
            .collect()
    }

    fn similar_items_rec(
        &self,
        current_prefix: &str,
        key_chars: &[char],
        start_pos: usize,
        index: usize,
        replaces: &CharReplaces,
    ) -> Vec<(String, Vec<Vec<u8>>)> {
        let mut res = Vec::new();
        let mut idx = index;
        let end_pos = key_chars.len();
        let mut word_pos = start_pos;

        while word_pos < end_pos {
            let ch = key_chars[word_pos];
            let mut buf = [0u8; 4];
            let step = ch.encode_utf8(&mut buf).as_bytes();

            if let Some(rep) = replaces.replacement(ch) {
                let mut rbuf = [0u8; 4];
                let rstep = rep.encode_utf8(&mut rbuf).as_bytes();
                if let Some(next) = self.data.follow_bytes(rstep, idx)
                    && next != 0
                {
                    let mut new_prefix = String::with_capacity(
                        current_prefix.len() + (word_pos - start_pos) + rep.len_utf8(),
                    );
                    new_prefix.push_str(current_prefix);
                    for &c in &key_chars[start_pos..word_pos] {
                        new_prefix.push(c);
                    }
                    new_prefix.push(rep);
                    let extras = self.similar_items_rec(
                        &new_prefix,
                        key_chars,
                        word_pos + 1,
                        next,
                        replaces,
                    );
                    res.extend(extras);
                }
            }

            match self.data.follow_bytes(step, idx) {
                Some(next) if next != 0 => {
                    idx = next;
                    word_pos += 1;
                }
                _ => break,
            }
        }

        if word_pos == end_pos
            && let Some(sep_idx) = self.data.follow_bytes(&[PAYLOAD_SEPARATOR], idx)
            && sep_idx != 0
        {
            let mut found = String::with_capacity(current_prefix.len() + (end_pos - start_pos));
            found.push_str(current_prefix);
            for &c in &key_chars[start_pos..end_pos] {
                found.push(c);
            }
            let values = self.value_for_index(sep_idx);
            res.insert(0, (found, values));
        }
        res
    }

    /// Number of units in the dictionary (for diagnostics).
    pub fn unit_count(&self) -> usize {
        self.data.len()
    }

    /// Raw completion keys (including separators and payloads) with `prefix`.
    pub fn completion_keys(&self, prefix: &str) -> Vec<String> {
        completion_keys(&self.data, &self.guide, prefix)
    }
}
