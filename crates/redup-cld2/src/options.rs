//! Options for language detection.

/// Encoding hint value meaning "unknown encoding" (`UNKNOWN_ENCODING` in CLD2).
pub const UNKNOWN_ENCODING: i32 = 23;

/// Language hint value meaning "unknown language" (`UNKNOWN_LANGUAGE` in CLD2).
pub const UNKNOWN_LANGUAGE: i32 = 26;

/// CLD2 flag `kCLDFlagBestEffort`: return the best guess instead of
/// `UNKNOWN_LANGUAGE` for short or ambiguous text.
pub const FLAG_BEST_EFFORT: i32 = 0x4000;

/// CLD2 flag `kCLDFlagScoreAsQuads`: score script-identified languages with
/// quadgrams instead of their Unicode script. The default tables do not
/// support this mode.
pub const FLAG_SCORE_AS_QUADS: i32 = 0x0100;

/// Parameters for [`crate::detect`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DetectOptions<'a> {
    /// Treat the input as plain text rather than HTML/XML. When `false`,
    /// CLD2 skips tags and scripts and expands HTML entities.
    pub is_plain_text: bool,
    /// `Content-Language` hint, for example `"en,fr"`, boosting the listed
    /// languages.
    pub content_language_hint: Option<&'a str>,
    /// Top-level domain hint, for example `"fr"`, boosting languages
    /// associated with that domain.
    pub tld_hint: Option<&'a str>,
    /// Encoding hint (`Encoding` enum value from CLD2); [`UNKNOWN_ENCODING`]
    /// means no hint.
    pub encoding_hint: i32,
    /// Language hint (`Language` enum value from CLD2); [`UNKNOWN_LANGUAGE`]
    /// means no hint.
    pub language_hint: i32,
    /// CLD2 flags, for example [`FLAG_BEST_EFFORT`].
    pub flags: i32,
    /// Whether to collect chunks of text attributed to each language.
    /// Disable when only the top three languages and their percentages are
    /// needed.
    pub collect_chunks: bool,
}

impl Default for DetectOptions<'_> {
    fn default() -> Self {
        Self {
            is_plain_text: false,
            content_language_hint: None,
            tld_hint: None,
            encoding_hint: UNKNOWN_ENCODING,
            language_hint: UNKNOWN_LANGUAGE,
            flags: 0,
            collect_chunks: true,
        }
    }
}
