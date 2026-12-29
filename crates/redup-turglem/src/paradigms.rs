//! Morphological paradigms binary format.
//!
//! A paradigms file starts with a little-endian `u32` header array followed
//! by form records aligned to 4 bytes. `header[0]` is the paradigm count.
//! For paradigm `p`, `header[p + 1]` is the header index of its block; the
//! block starts with the number of forms and then one byte-offset per form.
//! Each form record stores alignment byte, part of speech, prefix and suffix
//! lengths, an eight-byte grammeme bit mask, then prefix and suffix letters.

use std::path::Path;

use crate::error::TurglemError;

/// Parsed data of one paradigm form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormData<'a> {
    /// Part-of-speech id.
    pub part_of_speech: u8,
    /// Grammeme bit mask.
    pub grammem: u64,
    /// Prefix letters.
    pub prefix: &'a [u8],
    /// Suffix letters.
    pub suffix: &'a [u8],
}

/// A loaded paradigms file.
#[derive(Debug, Clone)]
pub struct Paradigms {
    buffer: Vec<u8>,
}

impl Paradigms {
    /// Parses paradigms from bytes of a binary paradigms file.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, TurglemError> {
        let paradigm_count = header_word(bytes, 0)
            .ok_or_else(|| TurglemError::format("paradigms", "missing paradigm count"))?
            as usize;
        let first_block = paradigm_count
            .checked_add(1)
            .ok_or_else(|| TurglemError::format("paradigms", "size overflow"))?;

        for paradigm in 0..paradigm_count {
            let block = header_word(bytes, paradigm + 1)
                .ok_or_else(|| TurglemError::format("paradigms", "truncated header"))?
                as usize;
            if block < first_block {
                return Err(TurglemError::format(
                    "paradigms",
                    format!("paradigm {paradigm} block overlaps the header"),
                ));
            }
            let form_count = header_word(bytes, block)
                .ok_or_else(|| TurglemError::format("paradigms", "truncated block"))?
                as usize;
            let entries_end = block
                .checked_add(1)
                .and_then(|v| v.checked_add(form_count))
                .ok_or_else(|| TurglemError::format("paradigms", "size overflow"))?;
            for form in 0..form_count {
                let offset = header_word(bytes, block + 1 + form)
                    .ok_or_else(|| TurglemError::format("paradigms", "truncated form table"))?
                    as usize;
                validate_form(bytes, offset)?;
            }
            let _ = entries_end;
        }
        Ok(Self {
            buffer: bytes.to_vec(),
        })
    }

    /// Loads paradigms from a file.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, TurglemError> {
        let path = path.as_ref();
        let bytes = std::fs::read(path).map_err(|source| TurglemError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Self::from_bytes(&bytes)
    }

    /// Number of paradigms in the file.
    pub fn paradigm_count(&self) -> u32 {
        header_word(&self.buffer, 0).unwrap_or(0)
    }

    /// Number of forms in a paradigm, or `None` if the paradigm does not exist.
    pub fn form_count(&self, paradigm: u32) -> Option<usize> {
        let block = self.block_index(paradigm)?;
        header_word(&self.buffer, block).map(|count| count as usize)
    }

    /// Returns parsed data for a form, or `None` if the paradigm or form
    /// index is out of range.
    pub fn form_data(&self, paradigm: u32, form: u32) -> Option<FormData<'_>> {
        let block = self.block_index(paradigm)?;
        let count = header_word(&self.buffer, block)? as usize;
        if form as usize >= count {
            return None;
        }
        let offset = header_word(&self.buffer, block + 1 + form as usize)? as usize;
        let pos = *self.buffer.get(offset + 1)?;
        let prefix_len = *self.buffer.get(offset + 2)? as usize;
        let suffix_len = *self.buffer.get(offset + 3)? as usize;
        let grammem =
            u64::from_le_bytes(self.buffer.get(offset + 4..offset + 12)?.try_into().ok()?);
        let prefix_start = offset + 12;
        let prefix = self.buffer.get(prefix_start..prefix_start + prefix_len)?;
        let suffix = self
            .buffer
            .get(prefix_start + prefix_len..prefix_start + prefix_len + suffix_len)?;
        Some(FormData {
            part_of_speech: pos,
            grammem,
            prefix,
            suffix,
        })
    }

    /// Grammeme mask of a paradigm form.
    pub fn grammem(&self, paradigm: u32, form: u32) -> Option<u64> {
        self.form_data(paradigm, form).map(|data| data.grammem)
    }

    /// Part-of-speech id of a paradigm form.
    pub fn part_of_speech(&self, paradigm: u32, form: u32) -> Option<u8> {
        self.form_data(paradigm, form)
            .map(|data| data.part_of_speech)
    }

    fn block_index(&self, paradigm: u32) -> Option<usize> {
        if paradigm >= self.paradigm_count() {
            return None;
        }
        header_word(&self.buffer, paradigm as usize + 1).map(|value| value as usize)
    }
}

fn header_word(bytes: &[u8], index: usize) -> Option<u32> {
    let start = index.checked_mul(4)?;
    let chunk = bytes.get(start..start.checked_add(4)?)?;
    Some(u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
}

fn validate_form(bytes: &[u8], offset: usize) -> Result<(), TurglemError> {
    let header_end = offset
        .checked_add(12)
        .ok_or_else(|| TurglemError::format("paradigms", "size overflow"))?;
    let record = bytes
        .get(offset..header_end)
        .ok_or_else(|| TurglemError::format("paradigms", "truncated form record"))?;
    let prefix_len = record[2] as usize;
    let suffix_len = record[3] as usize;
    let end = header_end
        .checked_add(prefix_len)
        .and_then(|v| v.checked_add(suffix_len))
        .ok_or_else(|| TurglemError::format("paradigms", "size overflow"))?;
    if end > bytes.len() {
        return Err(TurglemError::format(
            "paradigms",
            "form prefix or suffix exceeds the file",
        ));
    }
    Ok(())
}
