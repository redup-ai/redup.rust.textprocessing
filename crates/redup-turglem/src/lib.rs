//! Pure Rust runtime for the libturglem and libMAFSA lemmatizer.
//!
//! Turglem is a fast dictionary-based morphological lemmatizer. This crate
//! implements the runtime parts of its C libraries in Rust:
//!
//! * [`Automaton`] — read-only MAFSA word automata (`*.auto` files) with
//!   exact lookup and integer-pair enumeration;
//! * [`Paradigms`] — morphological paradigms (`*.bin` files) with prefixes,
//!   suffixes, parts of speech, and grammeme masks;
//! * [`Lemmatizer`] — lemmatization with suffix stripping and prediction
//!   automata, plus normal-form construction;
//! * [`LemmaScratch`] — reusable workspace for allocation-free lemmatization
//!   through `lemmatize_first_into`, `lemmatize_into`, `lemmatize_with_prediction_into`,
//!   `is_known_into`, and `build_form_into`;
//! * [`Adapter`] implementations — [`RussianUtf8`] and [`EnglishUtf8`] map
//!   UTF-8 words to dictionary letter codes.
//!
//! No dictionaries are bundled: dictionary files are supplied by the caller
//! through [`Lemmatizer::load`] or [`Lemmatizer::from_bytes`].
//!
//! # Language and license
//!
//! The crate is a port of the LGPL-licensed libturglem and libMAFSA runtime
//! and is distributed under the LGPL-2.1-only; see `LICENSE`.
//!
//! # Example
//!
//! ```no_run
//! use redup_turglem::{EnglishUtf8, Lemmatizer};
//!
//! # fn main() -> Result<(), redup_turglem::TurglemError> {
//! let lemmatizer = Lemmatizer::load(
//!     "dict_english.auto",
//!     "prediction_english.auto",
//!     "paradigms_english.bin",
//! )?;
//!
//! let variants = lemmatizer.lemmatize::<EnglishUtf8>("books");
//! if let Some(first) = variants.first() {
//!     println!("{} => {}", "books", first.normal_form);
//! }
//! # Ok(())
//! # }
//! ```

mod adapters;
mod error;
mod lemmatizer;
mod mafsa;
mod paradigms;

pub use adapters::{Adapter, EnglishUtf8, RussianUtf8, WordLanguage};
pub use error::TurglemError;
pub use lemmatizer::{LemmaRef, LemmaScratch, Lemmas, Lemmatized, Lemmatizer};
pub use mafsa::Automaton;
pub use paradigms::{FormData, Paradigms};
