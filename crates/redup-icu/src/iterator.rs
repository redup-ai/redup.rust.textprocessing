//! Break iterators over UTF-16 text.

use rust_icu_sys::UBreakIteratorType;
use rust_icu_ubrk::UBreakIterator;

use crate::error::IcuError;

/// The kind of text boundary produced by a [`BreakIterator`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BreakKind {
    /// Extended grapheme cluster boundaries.
    Grapheme,
    /// Word boundaries (including punctuation and whitespace boundaries).
    Word,
    /// Line break opportunities.
    Line,
    /// Sentence boundaries.
    Sentence,
}

impl BreakKind {
    fn to_icu(self) -> UBreakIteratorType {
        match self {
            BreakKind::Grapheme => UBreakIteratorType::UBRK_CHARACTER,
            BreakKind::Word => UBreakIteratorType::UBRK_WORD,
            BreakKind::Line => UBreakIteratorType::UBRK_LINE,
            BreakKind::Sentence => UBreakIteratorType::UBRK_SENTENCE,
        }
    }
}

/// A stateful ICU break iterator over a text string.
///
/// The iterator owns an ICU `UBreakIterator` and the UTF-16 copy of the current
/// text. It is not `Sync` and is not safe to share between threads; create one
/// iterator per thread or per task.
///
/// Offsets are measured in UTF-16 code units, matching the ICU C API. For text
/// containing characters outside the Basic Multilingual Plane, one character
/// therefore occupies two units.
pub struct BreakIterator {
    inner: UBreakIterator,
    kind: BreakKind,
}

impl BreakIterator {
    /// Opens a break iterator of the given kind for `locale` with empty text.
    pub fn new(kind: BreakKind, locale: &str) -> Result<Self, IcuError> {
        let inner = UBreakIterator::try_new(kind.to_icu(), locale, "")
            .map_err(|e| IcuError::new(e.to_string()))?;
        Ok(Self { inner, kind })
    }

    /// Opens a break iterator of the given kind and sets its text.
    pub fn with_text(kind: BreakKind, locale: &str, text: &str) -> Result<Self, IcuError> {
        let inner = UBreakIterator::try_new(kind.to_icu(), locale, text)
            .map_err(|e| IcuError::new(e.to_string()))?;
        Ok(Self { inner, kind })
    }

    /// Opens a word break iterator for `locale` with empty text.
    pub fn word(locale: &str) -> Result<Self, IcuError> {
        Self::new(BreakKind::Word, locale)
    }

    /// Opens a sentence break iterator for `locale` with empty text.
    pub fn sentence(locale: &str) -> Result<Self, IcuError> {
        Self::new(BreakKind::Sentence, locale)
    }

    /// Opens a grapheme cluster break iterator for `locale` with empty text.
    pub fn grapheme(locale: &str) -> Result<Self, IcuError> {
        Self::new(BreakKind::Grapheme, locale)
    }

    /// Opens a line break iterator for `locale` with empty text.
    pub fn line(locale: &str) -> Result<Self, IcuError> {
        Self::new(BreakKind::Line, locale)
    }

    /// Kind of boundaries produced by this iterator.
    pub fn kind(&self) -> BreakKind {
        self.kind
    }

    /// Sets the text to iterate over and resets the position to the start.
    pub fn set_text(&mut self, text: &str) -> Result<(), IcuError> {
        self.inner
            .set_text(text)
            .map_err(|e| IcuError::new(e.to_string()))
    }

    /// Moves to the first boundary (offset `0`) and returns it.
    pub fn first(&mut self) -> i32 {
        self.inner.first()
    }

    /// Moves to the last boundary (the text end in UTF-16 code units) and
    /// returns it.
    pub fn last_boundary(&mut self) -> i32 {
        self.inner.last_boundary()
    }

    /// Current boundary position in UTF-16 code units.
    pub fn current(&self) -> i32 {
        self.inner.current()
    }

    /// Advances to the next boundary and returns its offset in UTF-16 code
    /// units.
    ///
    /// A freshly opened or reset iterator is positioned at offset `0`, so the
    /// first call returns the first boundary after the start of the text.
    /// Returns `None` once the end of the text has been passed.
    pub fn next_boundary(&mut self) -> Option<i32> {
        self.inner.next()
    }

    /// Moves to the previous boundary and returns its offset, if any.
    pub fn previous(&mut self) -> Option<i32> {
        self.inner.previous()
    }

    /// Moves to the last boundary strictly before `offset` and returns it, if any.
    pub fn preceding(&mut self, offset: i32) -> Option<i32> {
        non_negative(self.inner.preceding(offset))
    }

    /// Moves to the first boundary strictly after `offset` and returns it, if any.
    pub fn following(&mut self, offset: i32) -> Option<i32> {
        non_negative(self.inner.following(offset))
    }

    /// Reports whether `offset` is a boundary of this iterator.
    pub fn is_boundary(&self, offset: i32) -> bool {
        self.inner.is_boundary(offset)
    }

    /// Returns an iterator over the boundaries following the current position.
    ///
    /// The iterator borrows this break iterator, so it yields the same sequence
    /// as repeated calls to [`BreakIterator::next_boundary`].
    pub fn boundaries(&mut self) -> Boundaries<'_> {
        Boundaries { iter: self }
    }
}

fn non_negative(value: i32) -> Option<i32> {
    if value < 0 { None } else { Some(value) }
}

/// Iterator over boundaries produced by [`BreakIterator::next_boundary`].
pub struct Boundaries<'a> {
    iter: &'a mut BreakIterator,
}

impl Iterator for Boundaries<'_> {
    type Item = i32;

    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next_boundary()
    }
}
