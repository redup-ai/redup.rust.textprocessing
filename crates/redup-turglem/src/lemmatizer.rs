//! Lemmatizer built from a MAFSA word automaton, a prediction automaton and
//! a paradigms table.

use std::path::Path;

use crate::adapters::Adapter;
use crate::error::TurglemError;
use crate::mafsa::Automaton;
use crate::paradigms::Paradigms;

/// One lemmatization result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lemmatized {
    /// Normal form (lemma) in uppercase.
    pub normal_form: String,
    /// Paradigm id.
    pub paradigm: u32,
    /// Form id of the analyzed word within the paradigm.
    pub form: u32,
    /// Whether the word itself was found in the dictionary (rather than
    /// derived by suffix stripping or prediction).
    pub in_dictionary: bool,
    /// Part-of-speech id of the analyzed form.
    pub part_of_speech: u8,
    /// Grammeme bit mask of the analyzed form.
    pub grammem: u64,
}

/// Lemmatizer over turglem dictionary files.
///
/// The lemmatizer does not include dictionaries; pass the word automaton, the
/// prediction automaton, and the paradigms table explicitly.
#[derive(Debug, Clone)]
pub struct Lemmatizer {
    words: Automaton,
    prediction: Automaton,
    paradigms: Paradigms,
}

impl Lemmatizer {
    /// Builds a lemmatizer from in-memory dictionary files.
    pub fn from_bytes(
        words: &[u8],
        prediction: &[u8],
        paradigms: &[u8],
    ) -> Result<Self, TurglemError> {
        Ok(Self {
            words: Automaton::from_bytes(words)?,
            prediction: Automaton::from_bytes(prediction)?,
            paradigms: Paradigms::from_bytes(paradigms)?,
        })
    }

    /// Loads the lemmatizer from three dictionary files: the word automaton,
    /// the prediction automaton, and the paradigms table.
    pub fn load(
        words: impl AsRef<Path>,
        prediction: impl AsRef<Path>,
        paradigms: impl AsRef<Path>,
    ) -> Result<Self, TurglemError> {
        Ok(Self {
            words: Automaton::load(words)?,
            prediction: Automaton::load(prediction)?,
            paradigms: Paradigms::load(paradigms)?,
        })
    }

    /// The word automaton.
    pub fn words(&self) -> &Automaton {
        &self.words
    }

    /// The prediction automaton.
    pub fn prediction(&self) -> &Automaton {
        &self.prediction
    }

    /// The paradigms table.
    pub fn paradigms(&self) -> &Paradigms {
        &self.paradigms
    }

    /// Returns all lemmatization variants of `word` with prediction enabled.
    ///
    /// A word containing characters outside the adapter's alphabet produces
    /// an empty result.
    pub fn lemmatize<A: Adapter>(&self, word: &str) -> Vec<Lemmatized> {
        self.lemmatize_with_prediction::<A>(word, true)
    }

    /// Returns all lemmatization variants of `word`.
    ///
    /// When the word is not in the dictionary and `use_prediction` is `true`,
    /// shorter suffixes are tried in the word automaton first and then in the
    /// prediction automaton.
    pub fn lemmatize_with_prediction<A: Adapter>(
        &self,
        word: &str,
        use_prediction: bool,
    ) -> Vec<Lemmatized> {
        let Some(letters) = A::to_letters(word) else {
            return Vec::new();
        };
        if letters.is_empty() {
            return Vec::new();
        }
        let (pairs, in_dictionary) = self.lookup::<A>(&letters, use_prediction, None);
        pairs
            .into_iter()
            .filter_map(|(paradigm, form)| {
                self.build_item::<A>(&letters, paradigm, form, in_dictionary)
            })
            .collect()
    }

    /// Returns the first lemmatization variant of `word`, if any.
    ///
    /// Equivalent to the first element of [`Lemmatizer::lemmatize`].
    pub fn lemmatize_first<A: Adapter>(&self, word: &str) -> Option<Lemmatized> {
        let letters = A::to_letters(word)?;
        if letters.is_empty() {
            return None;
        }
        let (pairs, in_dictionary) = self.lookup::<A>(&letters, true, Some(1));
        let &(paradigm, form) = pairs.first()?;
        self.build_item::<A>(&letters, paradigm, form, in_dictionary)
    }

    /// Checks whether `word` is present in the dictionary without applying
    /// suffix stripping or prediction.
    pub fn is_known<A: Adapter>(&self, word: &str) -> bool {
        let Some(letters) = A::to_letters(word) else {
            return false;
        };
        if letters.is_empty() {
            return false;
        }
        let mut pairs = Vec::new();
        self.words
            .enumerate_int_pair_into(&letters, A::DELIMITER, Some(1), &mut pairs);
        !pairs.is_empty()
    }

    /// Builds `target_form` of `paradigm` from `word` analyzed as
    /// `source_form`.
    ///
    /// Returns `None` for unknown paradigms or form indices, or when the word
    /// contains characters outside the adapter's alphabet.
    pub fn build_form<A: Adapter>(
        &self,
        word: &str,
        paradigm: u32,
        source_form: u32,
        target_form: u32,
    ) -> Option<String> {
        let letters = A::to_letters(word)?;
        let built = self.build_form_letters(&letters, paradigm, source_form, target_form)?;
        Some(A::to_string(&built))
    }

    fn lookup<A: Adapter>(
        &self,
        letters: &[u8],
        use_prediction: bool,
        limit: Option<usize>,
    ) -> (Vec<(u32, u32)>, bool) {
        let delimiter = A::DELIMITER;
        let mut raw: Vec<(i32, i32)> = Vec::new();
        self.words
            .enumerate_int_pair_into(letters, delimiter, limit, &mut raw);
        let in_dictionary = !raw.is_empty();

        if raw.is_empty() && use_prediction && !letters.is_empty() {
            let n = letters.len();
            let mut found = false;
            if n >= 5 {
                let mut i = n - 2;
                while i >= 3 {
                    let start = n - i - 1;
                    let suffix = &letters[start..n];
                    if self
                        .words
                        .enumerate_int_pair_into(suffix, delimiter, limit, &mut raw)
                        > 0
                    {
                        found = true;
                        break;
                    }
                    i -= 1;
                }
            }
            if !found {
                for pred_len in (2..=5).rev() {
                    if n <= pred_len {
                        continue;
                    }
                    let suffix = &letters[n - pred_len..];
                    if self
                        .prediction
                        .enumerate_int_pair_into(suffix, delimiter, Some(1), &mut raw)
                        > 0
                    {
                        break;
                    }
                }
            }
        }

        let pairs = raw
            .into_iter()
            .map(|(paradigm, form)| (paradigm as u32, form as u32))
            .collect();
        (pairs, in_dictionary)
    }

    fn build_item<A: Adapter>(
        &self,
        letters: &[u8],
        paradigm: u32,
        form: u32,
        in_dictionary: bool,
    ) -> Option<Lemmatized> {
        let normal_letters = self.build_form_letters(letters, paradigm, form, 0)?;
        let form_data = self.paradigms.form_data(paradigm, form)?;
        Some(Lemmatized {
            normal_form: A::to_string(&normal_letters),
            paradigm,
            form,
            in_dictionary,
            part_of_speech: form_data.part_of_speech,
            grammem: form_data.grammem,
        })
    }

    fn build_form_letters(
        &self,
        input: &[u8],
        paradigm: u32,
        source_form: u32,
        target_form: u32,
    ) -> Option<Vec<u8>> {
        let old = self.paradigms.form_data(paradigm, source_form)?;
        let new = self.paradigms.form_data(paradigm, target_form)?;
        let Some(stem_len) = input
            .len()
            .checked_sub(old.prefix.len())
            .and_then(|len| len.checked_sub(old.suffix.len()))
        else {
            return Some(Vec::new());
        };
        let stem_start = old.prefix.len();
        let stem = &input[stem_start..stem_start + stem_len];
        let mut out = Vec::with_capacity(new.prefix.len() + stem.len() + new.suffix.len());
        out.extend_from_slice(new.prefix);
        out.extend_from_slice(stem);
        out.extend_from_slice(new.suffix);
        Some(out)
    }
}
