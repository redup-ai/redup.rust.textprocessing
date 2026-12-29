//! Integration tests for ICU break iterators.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use redup_icu::{BreakIterator, BreakKind, IcuError};

#[test]
fn word_boundaries_match_icu() {
    let mut iter = BreakIterator::with_text(BreakKind::Word, "en", "Hello, world! 123").unwrap();
    assert_eq!(iter.kind(), BreakKind::Word);
    assert_eq!(iter.current(), 0);
    assert_eq!(
        iter.boundaries().collect::<Vec<_>>(),
        vec![5, 6, 7, 12, 13, 14, 17]
    );
}

#[test]
fn word_iterator_can_be_reused_with_new_text() {
    let mut iter = BreakIterator::word("en").unwrap();
    iter.set_text("Hello world.").unwrap();
    assert_eq!(iter.first(), 0);
    let mut bounds = Vec::new();
    while let Some(boundary) = iter.next_boundary() {
        bounds.push(boundary);
    }
    assert_eq!(bounds, vec![5, 6, 11, 12]);

    iter.set_text("One two").unwrap();
    assert_eq!(iter.boundaries().collect::<Vec<_>>(), vec![3, 4, 7]);
}

#[test]
fn navigation_methods_follow_icu_semantics() {
    let mut iter = BreakIterator::with_text(BreakKind::Word, "en", "Hello world.").unwrap();
    assert_eq!(iter.first(), 0);
    assert_eq!(iter.current(), 0);
    assert_eq!(iter.last_boundary(), 12);
    assert!(iter.is_boundary(5));
    assert!(!iter.is_boundary(3));
    assert_eq!(iter.following(3), Some(5));
    assert_eq!(iter.preceding(3), Some(0));
    assert_eq!(iter.preceding(12), Some(11));
    assert_eq!(iter.following(12), None);
    assert_eq!(iter.previous(), Some(11));
}

#[test]
fn sentence_boundaries_match_icu() {
    let mut iter =
        BreakIterator::with_text(BreakKind::Sentence, "en", "Hello world. How are you? Fine!")
            .unwrap();
    assert_eq!(iter.boundaries().collect::<Vec<_>>(), vec![13, 26, 31]);
    assert!(BreakIterator::sentence("en").is_ok());
}

#[test]
fn grapheme_offsets_are_utf16_code_units() {
    let mut iter = BreakIterator::with_text(BreakKind::Grapheme, "en", "a😀e\u{301}b").unwrap();
    assert_eq!(iter.kind(), BreakKind::Grapheme);
    // a = 1 unit, 😀 = 2 units, e + combining acute = 2 units, b = 1 unit.
    assert_eq!(iter.boundaries().collect::<Vec<_>>(), vec![1, 3, 5, 6]);
    assert!(BreakIterator::grapheme("en").is_ok());
}

#[test]
fn line_boundaries_are_available() {
    let mut iter = BreakIterator::with_text(BreakKind::Line, "en", "one\ntwo").unwrap();
    assert_eq!(iter.kind(), BreakKind::Line);
    assert_eq!(iter.boundaries().collect::<Vec<_>>(), vec![4, 7]);
    assert!(BreakIterator::line("en").is_ok());
}

#[test]
fn error_display_contains_message() {
    let err = IcuError::new("boom");
    assert_eq!(err.message(), "boom");
    assert_eq!(err.to_string(), "icu error: boom");
}
