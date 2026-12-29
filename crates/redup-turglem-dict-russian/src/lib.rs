//! Russian dictionary files for turglem-compatible lemmatizers.
//!
//! The crate embeds the three binary artifacts compiled from the XML sources
//! in `dictionaries/russian`:
//!
//! * [`WORDS`] — word MAFSA automaton (`dict_russian.auto`);
//! * [`PREDICTION`] — prediction MAFSA automaton (`prediction_russian.auto`);
//! * [`PARADIGMS`] — paradigms table (`paradigms_russian.bin`).
//!
//! The data crate has no dependencies and can be used by any turglem
//! implementation. With `redup-turglem`, build a lemmatizer from the slices:
//!
//! ```no_run
//! use redup_turglem::{Lemmatizer, RussianUtf8};
//! # fn main() -> Result<(), redup_turglem::TurglemError> {
//! let lemmatizer = Lemmatizer::from_bytes(
//!     redup_turglem_dict_russian::WORDS,
//!     redup_turglem_dict_russian::PREDICTION,
//!     redup_turglem_dict_russian::PARADIGMS,
//! )?;
//! # let _ = lemmatizer;
//! # Ok(())
//! # }
//! ```

/// Word MAFSA automaton (`dict_russian.auto`).
pub const WORDS: &[u8] = include_bytes!("../data/dict_russian.auto");

/// Prediction MAFSA automaton (`prediction_russian.auto`).
pub const PREDICTION: &[u8] = include_bytes!("../data/prediction_russian.auto");

/// Paradigms table (`paradigms_russian.bin`).
pub const PARADIGMS: &[u8] = include_bytes!("../data/paradigms_russian.bin");
