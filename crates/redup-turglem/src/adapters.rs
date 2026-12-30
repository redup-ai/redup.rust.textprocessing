//! UTF-8 alphabet adapters for turglem dictionaries.
//!
//! An adapter maps words between UTF-8 text and the single-byte letter codes
//! stored in MAFSA automata. The two standard turglem languages are Russian
//! and English. The Russian adapter treats `ё` as `е`, supports hyphens, and
//! switches to a Ukrainian-aware mapping (for example, `є` becomes `е` while
//! `е` becomes `э`) when a word contains Ukrainian letters or the apostrophe
//! `’`.
//!
//! Conversions are strict: a word containing a character outside the
//! adapter's alphabet is rejected as a whole instead of being silently
//! truncated at the first foreign character.

/// Converts between UTF-8 words and MAFSA letter codes.
pub trait Adapter {
    /// Delimiter letter code separating keys from encoded values.
    const DELIMITER: u8;

    /// Converts a word to letter codes.
    ///
    /// Returns `None` if the word contains a character not supported by this
    /// adapter.
    fn to_letters(word: &str) -> Option<Vec<u8>>;

    /// Converts a word to letter codes in `out`, reusing its allocation.
    ///
    /// Clears `out` first. Returns `true` on success; on failure `out` is
    /// empty and `false` is returned. The built-in adapters perform this
    /// conversion without allocating when `out` has enough capacity; the
    /// default implementation delegates to [`Adapter::to_letters`].
    fn to_letters_into(word: &str, out: &mut Vec<u8>) -> bool {
        out.clear();
        match Self::to_letters(word) {
            Some(letters) => {
                out.extend_from_slice(&letters);
                true
            }
            None => false,
        }
    }

    /// Converts the longest supported prefix of `word`, stopping at the first
    /// character outside the alphabet.
    ///
    /// This is the streaming conversion rule of the original turglem
    /// adapters, used by the dictionary compiler.
    fn to_letters_prefix(word: &str) -> Vec<u8>;

    /// Converts letter codes back to UTF-8 text (lemmas are uppercase).
    fn to_string(letters: &[u8]) -> String;

    /// Appends the UTF-8 text for `letters` to `out`.
    ///
    /// The built-in adapters append directly without allocating intermediate
    /// strings; the default implementation delegates to [`Adapter::to_string`].
    fn push_string(letters: &[u8], out: &mut String) {
        out.push_str(&Self::to_string(letters));
    }
}

/// Russian UTF-8 adapter (`а`–`я` and `ё`, hyphen, Ukrainian letters).
///
/// Letter codes: `а`–`я` map to `0..=31`, `ё` maps to `5` (the same letter as
/// `е`), hyphen maps to `32`, and `33` is the delimiter.
#[derive(Debug, Clone, Copy, Default)]
pub struct RussianUtf8;

impl RussianUtf8 {
    fn is_ukrainian_marker(ch: char) -> bool {
        matches!(
            ch,
            '\u{0404}' // Є
                | '\u{0454}' // є
                | '\u{0406}' // І
                | '\u{0456}' // і
                | '\u{0407}' // Ї
                | '\u{0457}' // ї
                | '\u{0490}' // Ґ
                | '\u{0491}' // ґ
                | '\u{2019}' // ’
        )
    }

    fn is_alphabet_char(ch: char) -> bool {
        matches!(
            ch,
            '-' | '\u{0410}'..='\u{042F}'
                | '\u{0430}'..='\u{044F}'
                | '\u{0401}'
                | '\u{0451}'
                | '\u{0404}'
                | '\u{0454}'
                | '\u{0406}'
                | '\u{0456}'
                | '\u{0407}'
                | '\u{0457}'
                | '\u{0490}'
                | '\u{0491}'
                | '\u{2019}'
        )
    }

    fn letter_code(ch: char, ukrainian: bool) -> Option<u8> {
        Some(match ch {
            '-' => 32,
            '\u{0401}' | '\u{0451}' => 5,
            '\u{0415}' | '\u{0435}' => {
                if ukrainian {
                    29
                } else {
                    5
                }
            }
            '\u{0418}' | '\u{0438}' => {
                if ukrainian {
                    27
                } else {
                    8
                }
            }
            '\u{0410}'..='\u{042F}' => (ch as u32 - 0x0410) as u8,
            '\u{0430}'..='\u{044F}' => (ch as u32 - 0x0430) as u8,
            '\u{0404}' | '\u{0454}' => 5,
            '\u{0406}' | '\u{0456}' | '\u{0407}' | '\u{0457}' => 8,
            '\u{0490}' | '\u{0491}' => 3,
            '\u{2019}' => 26,
            _ => return None,
        })
    }
}

impl Adapter for RussianUtf8 {
    const DELIMITER: u8 = 33;

    fn to_letters(word: &str) -> Option<Vec<u8>> {
        let ukrainian = word.chars().any(Self::is_ukrainian_marker);
        let mut out = Vec::with_capacity(word.chars().count());
        for ch in word.chars() {
            out.push(Self::letter_code(ch, ukrainian)?);
        }
        Some(out)
    }

    fn to_letters_into(word: &str, out: &mut Vec<u8>) -> bool {
        out.clear();
        let ukrainian = word.chars().any(Self::is_ukrainian_marker);
        for ch in word.chars() {
            let Some(code) = Self::letter_code(ch, ukrainian) else {
                out.clear();
                return false;
            };
            out.push(code);
        }
        true
    }

    fn to_letters_prefix(word: &str) -> Vec<u8> {
        let end = word
            .char_indices()
            .find_map(|(idx, ch)| {
                if Self::is_alphabet_char(ch) {
                    None
                } else {
                    Some(idx)
                }
            })
            .unwrap_or(word.len());
        Self::to_letters(&word[..end]).unwrap_or_default()
    }

    fn to_string(letters: &[u8]) -> String {
        letters
            .iter()
            .map(|&code| match code {
                0..=31 => char::from_u32(0x0410 + u32::from(code)).unwrap_or('?'),
                32 => '-',
                _ => '|',
            })
            .collect()
    }

    fn push_string(letters: &[u8], out: &mut String) {
        for &code in letters {
            out.push(match code {
                0..=31 => char::from_u32(0x0410 + u32::from(code)).unwrap_or('?'),
                32 => '-',
                _ => '|',
            });
        }
    }
}

/// English UTF-8 adapter (`a`–`z`, hyphen, apostrophe).
///
/// Letter codes: `a`–`z` and `A`–`Z` map to `0..=25`, hyphen maps to `26`,
/// apostrophe maps to `27`, and `28` is the delimiter.
#[derive(Debug, Clone, Copy, Default)]
pub struct EnglishUtf8;

impl EnglishUtf8 {
    fn letter_code(ch: char) -> Option<u8> {
        Some(match ch {
            'a'..='z' => ch as u8 - b'a',
            'A'..='Z' => ch as u8 - b'A',
            '-' => 26,
            '\'' => 27,
            _ => return None,
        })
    }
}

impl Adapter for EnglishUtf8 {
    const DELIMITER: u8 = 28;

    fn to_letters(word: &str) -> Option<Vec<u8>> {
        let mut out = Vec::with_capacity(word.len());
        for ch in word.chars() {
            out.push(Self::letter_code(ch)?);
        }
        Some(out)
    }

    fn to_letters_into(word: &str, out: &mut Vec<u8>) -> bool {
        out.clear();
        for ch in word.chars() {
            let Some(code) = Self::letter_code(ch) else {
                out.clear();
                return false;
            };
            out.push(code);
        }
        true
    }

    fn to_letters_prefix(word: &str) -> Vec<u8> {
        let mut out = Vec::new();
        for ch in word.chars() {
            let code = match ch {
                'a'..='z' => ch as u8 - b'a',
                'A'..='Z' => ch as u8 - b'A',
                '-' => 26,
                '\'' => 27,
                _ => break,
            };
            out.push(code);
        }
        out
    }

    fn to_string(letters: &[u8]) -> String {
        letters
            .iter()
            .map(|&code| match code {
                0..=25 => char::from(b'A' + code),
                26 => '-',
                27 => '\'',
                _ => '|',
            })
            .collect()
    }

    fn push_string(letters: &[u8], out: &mut String) {
        for &code in letters {
            out.push(match code {
                0..=25 => char::from(b'A' + code),
                26 => '-',
                27 => '\'',
                _ => '|',
            });
        }
    }
}

/// Language guessed from the alphabet of a single word.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WordLanguage {
    /// Latin letters and hyphen.
    English,
    /// Cyrillic `а`–`я`, `ё`, and hyphen.
    Russian,
    /// The word does not consist entirely of one supported alphabet.
    Unknown,
}

impl WordLanguage {
    /// Classifies a word by its characters.
    ///
    /// Hyphens are allowed in both alphabets. An apostrophe is not considered part
    /// of the English detection alphabet, so words such as `l'homme` are not
    /// classified as English here. An empty word is classified as
    /// [`WordLanguage::English`], matching the character-wise rule.
    pub fn detect(word: &str) -> Self {
        let mut can_english = true;
        let mut can_russian = true;
        for ch in word.chars() {
            let is_english = ch.is_ascii_alphabetic() || ch == '-';
            let is_russian = matches!(
                ch,
                'а'..='я' | 'А'..='Я' | 'ё' | 'Ё' | '-'
            );
            can_english &= is_english;
            can_russian &= is_russian;
            if !can_english && !can_russian {
                return WordLanguage::Unknown;
            }
        }
        if can_english {
            WordLanguage::English
        } else if can_russian {
            WordLanguage::Russian
        } else {
            WordLanguage::Unknown
        }
    }
}
