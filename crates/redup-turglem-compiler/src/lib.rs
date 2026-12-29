//! Compiler for turglem dictionaries.
//!
//! The compiler turns the XML sources (`paradigms.xml` and `lemmas.xml`) into
//! the three binary artifacts read by [`redup_turglem`]:
//!
//! * a word MAFSA automaton (`dict_<language>.auto`);
//! * a prediction MAFSA automaton (`prediction_<language>.auto`);
//! * a paradigms table (`paradigms_<language>.bin`).
//!
//! The binary formats and the prediction statistics rules match the original
//! turglem compiler. Paradigm form records are zero-padded to a 4-byte
//! boundary, which keeps output deterministic.
//!
//! ```no_run
//! use redup_turglem_compiler::{Language, compile_language};
//!
//! # fn main() -> Result<(), redup_turglem_compiler::CompileError> {
//! let paradigms = std::fs::read_to_string("paradigms.xml").map_err(|e| {
//!     redup_turglem_compiler::CompileError::io("paradigms.xml", e)
//! })?;
//! let lemmas = std::fs::read_to_string("lemmas.xml").map_err(|e| {
//!     redup_turglem_compiler::CompileError::io("lemmas.xml", e)
//! })?;
//! let compiled = compile_language(Language::English, &paradigms, &lemmas)?;
//! println!("{} word bytes", compiled.words.len());
//! # Ok(())
//! # }
//! ```

mod compiler;
mod dafsa;
mod error;
mod fastmap;
mod xml;

pub use compiler::{CompiledDictionary, compile};
pub use error::CompileError;

use redup_turglem::{Adapter, EnglishUtf8, RussianUtf8};

/// Dictionary language supported by the compiler and its command-line tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    /// Russian dictionary (`RussianUtf8` alphabet).
    Russian,
    /// English dictionary (`EnglishUtf8` alphabet).
    English,
}

impl Language {
    /// Parses a language name or two-letter code (`russian`/`ru`,
    /// `english`/`en`), ignoring ASCII case.
    pub fn parse(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "russian" | "ru" => Some(Language::Russian),
            "english" | "en" => Some(Language::English),
            _ => None,
        }
    }

    /// Canonical language name (`russian` or `english`).
    pub fn name(self) -> &'static str {
        match self {
            Language::Russian => "russian",
            Language::English => "english",
        }
    }

    /// Compiles XML dictionary sources with this language's alphabet adapter.
    pub fn compile(
        self,
        paradigms_xml: &str,
        lemmas_xml: &str,
    ) -> Result<CompiledDictionary, CompileError> {
        match self {
            Language::Russian => compile_with_adapter::<RussianUtf8>(paradigms_xml, lemmas_xml),
            Language::English => compile_with_adapter::<EnglishUtf8>(paradigms_xml, lemmas_xml),
        }
    }
}

fn compile_with_adapter<A: Adapter>(
    paradigms_xml: &str,
    lemmas_xml: &str,
) -> Result<CompiledDictionary, CompileError> {
    compile::<A>(paradigms_xml, lemmas_xml)
}

/// Compiles XML dictionary sources for the given [`Language`].
pub fn compile_language(
    language: Language,
    paradigms_xml: &str,
    lemmas_xml: &str,
) -> Result<CompiledDictionary, CompileError> {
    language.compile(paradigms_xml, lemmas_xml)
}
