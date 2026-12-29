//! English dictionary files for turglem-compatible lemmatizers.
//!
//! The crate embeds the three binary artifacts compiled from the XML sources
//! in `dictionaries/english`:
//!
//! * [`WORDS`] — word MAFSA automaton (`dict_english.auto`);
//! * [`PREDICTION`] — prediction MAFSA automaton (`prediction_english.auto`);
//! * [`PARADIGMS`] — paradigms table (`paradigms_english.bin`).
//!
//! The data crate has no dependencies and can be used by any turglem
//! implementation. With `redup-turglem`, build a lemmatizer from the slices:
//!
//! ```no_run
//! use redup_turglem::{Lemmatizer, EnglishUtf8};
//! # fn main() -> Result<(), redup_turglem::TurglemError> {
//! let lemmatizer = Lemmatizer::from_bytes(
//!     redup_turglem_dict_english::WORDS,
//!     redup_turglem_dict_english::PREDICTION,
//!     redup_turglem_dict_english::PARADIGMS,
//! )?;
//! # let _ = lemmatizer;
//! # Ok(())
//! # }
//! ```

/// Word MAFSA automaton (`dict_english.auto`).
pub const WORDS: &[u8] = include_bytes!("../data/dict_english.auto");

/// Prediction MAFSA automaton (`prediction_english.auto`).
pub const PREDICTION: &[u8] = include_bytes!("../data/prediction_english.auto");

/// Paradigms table (`paradigms_english.bin`).
pub const PARADIGMS: &[u8] = include_bytes!("../data/paradigms_english.bin");
