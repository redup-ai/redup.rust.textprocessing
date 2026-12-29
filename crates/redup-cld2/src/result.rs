//! Detection results.

use crate::language_code;

/// One of the top three languages identified by CLD2.
#[derive(Debug, Clone, PartialEq)]
pub struct DetectedLanguage {
    /// CLD2 internal language id.
    pub language_id: i32,
    /// ISO or CLD2 language code, for example `"en"` or `"zh-Hant"`.
    pub code: String,
    /// Estimated percentage of the text in this language, `0..=100`.
    pub percent: i32,
    /// CLD2 normalized score for this language (zero for unused entries).
    pub score: f64,
}

/// A contiguous byte range of the input attributed to one language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chunk {
    /// Start offset in the UTF-8 input, in bytes.
    pub offset: i32,
    /// Chunk length in bytes.
    pub length: i32,
    /// CLD2 internal language id of the chunk.
    pub language_id: u16,
}

impl Chunk {
    /// Returns the language code for this chunk.
    pub fn language_code(&self) -> String {
        language_code(i32::from(self.language_id))
    }
}

/// Result of a CLD2 detection call.
#[derive(Debug, Clone, PartialEq)]
pub struct Detection {
    /// Whether CLD2 considers the primary language sufficiently reliable.
    pub is_reliable: bool,
    /// Amount of text bytes considered by CLD2.
    pub text_bytes: i32,
    /// Top three languages; unused entries are `UNKNOWN_LANGUAGE` with
    /// percent and score zero.
    pub languages: [DetectedLanguage; 3],
    /// Language chunks in input order. Empty when
    /// [`crate::DetectOptions::collect_chunks`] is disabled.
    pub chunks: Vec<Chunk>,
}

impl Detection {
    /// The most likely language (the first entry of [`Detection::languages`]).
    pub fn primary_language(&self) -> &DetectedLanguage {
        &self.languages[0]
    }
}
