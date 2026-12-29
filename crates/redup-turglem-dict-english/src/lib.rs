//! English dictionary files for [`redup_turglem`].
//!
//! The crate embeds the three binary artifacts compiled from the XML sources
//! in `dictionaries/english`:
//!
//! * [`WORDS`] — word MAFSA automaton (`dict_english.auto`);
//! * [`PREDICTION`] — prediction MAFSA automaton (`prediction_english.auto`);
//! * [`PARADIGMS`] — paradigms table (`paradigms_english.bin`).
//!
//! Use [`lemmatizer`] to build a ready-to-use [`redup_turglem::Lemmatizer`]
//! for the [`redup_turglem::EnglishUtf8`] adapter.

/// Word MAFSA automaton (`dict_english.auto`).
pub const WORDS: &[u8] = include_bytes!("../data/dict_english.auto");

/// Prediction MAFSA automaton (`prediction_english.auto`).
pub const PREDICTION: &[u8] = include_bytes!("../data/prediction_english.auto");

/// Paradigms table (`paradigms_english.bin`).
pub const PARADIGMS: &[u8] = include_bytes!("../data/paradigms_english.bin");

/// Builds a [`redup_turglem::Lemmatizer`] loaded with the bundled English
/// dictionary.
///
/// # Errors
///
/// Returns an error if the bundled dictionary data is malformed.
pub fn lemmatizer() -> Result<redup_turglem::Lemmatizer, redup_turglem::TurglemError> {
    redup_turglem::Lemmatizer::from_bytes(WORDS, PREDICTION, PARADIGMS)
}
