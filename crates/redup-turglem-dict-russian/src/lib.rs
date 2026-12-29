//! Russian dictionary files for [`redup_turglem`].
//!
//! The crate embeds the three binary artifacts compiled from the XML sources
//! in `dictionaries/russian`:
//!
//! * [`WORDS`] — word MAFSA automaton (`dict_russian.auto`);
//! * [`PREDICTION`] — prediction MAFSA automaton (`prediction_russian.auto`);
//! * [`PARADIGMS`] — paradigms table (`paradigms_russian.bin`).
//!
//! Use [`lemmatizer`] to build a ready-to-use [`redup_turglem::Lemmatizer`]
//! for the [`redup_turglem::RussianUtf8`] adapter.

/// Word MAFSA automaton (`dict_russian.auto`).
pub const WORDS: &[u8] = include_bytes!("../data/dict_russian.auto");

/// Prediction MAFSA automaton (`prediction_russian.auto`).
pub const PREDICTION: &[u8] = include_bytes!("../data/prediction_russian.auto");

/// Paradigms table (`paradigms_russian.bin`).
pub const PARADIGMS: &[u8] = include_bytes!("../data/paradigms_russian.bin");

/// Builds a [`redup_turglem::Lemmatizer`] loaded with the bundled Russian
/// dictionary.
///
/// # Errors
///
/// Returns an error if the bundled dictionary data is malformed.
pub fn lemmatizer() -> Result<redup_turglem::Lemmatizer, redup_turglem::TurglemError> {
    redup_turglem::Lemmatizer::from_bytes(WORDS, PREDICTION, PARADIGMS)
}
