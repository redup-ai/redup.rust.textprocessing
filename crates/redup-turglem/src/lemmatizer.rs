//! Lemmatizer built from a MAFSA word automaton, a prediction automaton and
//! a paradigms table.

use std::iter::FusedIterator;
use std::path::Path;

use crate::adapters::Adapter;
use crate::error::TurglemError;
use crate::mafsa::{Automaton, WalkScratch};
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

/// Borrowed lemmatization result stored in a [`LemmaScratch`] workspace.
///
/// Mirrors [`Lemmatized`] without allocating a separate string per result.
/// The normal form borrows the scratch workspace and is overwritten by the
/// next call that uses it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LemmaRef<'a> {
    /// Normal form (lemma) in uppercase.
    pub normal_form: &'a str,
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

#[derive(Debug, Clone, Copy)]
struct LemmaEntry {
    normal_start: usize,
    normal_end: usize,
    paradigm: u32,
    form: u32,
    in_dictionary: bool,
    part_of_speech: u8,
    grammem: u64,
}

/// Iterator over lemmatization results stored in a [`LemmaScratch`].
#[derive(Debug, Clone)]
pub struct Lemmas<'a> {
    normal_forms: &'a str,
    entries: std::slice::Iter<'a, LemmaEntry>,
}

impl<'a> Lemmas<'a> {
    fn new(normal_forms: &'a str, entries: &'a [LemmaEntry]) -> Self {
        Self {
            normal_forms,
            entries: entries.iter(),
        }
    }
}

impl<'a> Iterator for Lemmas<'a> {
    type Item = LemmaRef<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let entry = self.entries.next()?;
        Some(lemma_ref(self.normal_forms, entry))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.entries.size_hint()
    }
}

impl DoubleEndedIterator for Lemmas<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        let entry = self.entries.next_back()?;
        Some(lemma_ref(self.normal_forms, entry))
    }
}

impl ExactSizeIterator for Lemmas<'_> {}

impl FusedIterator for Lemmas<'_> {}

fn lemma_ref<'a>(normal_forms: &'a str, entry: &LemmaEntry) -> LemmaRef<'a> {
    LemmaRef {
        normal_form: &normal_forms[entry.normal_start..entry.normal_end],
        paradigm: entry.paradigm,
        form: entry.form,
        in_dictionary: entry.in_dictionary,
        part_of_speech: entry.part_of_speech,
        grammem: entry.grammem,
    }
}

/// Reusable workspace for allocation-free lemmatization.
///
/// The workspace owns the buffers used for letter conversion, automaton
/// traversal, normal-form construction, and result metadata. Reusing the same
/// workspace across calls avoids heap allocations once its buffers are large
/// enough for the words being processed. Results from the latest call are
/// available through [`LemmaScratch::lemmas`] and [`LemmaScratch::first`].
#[derive(Debug, Clone)]
pub struct LemmaScratch {
    letters: Vec<u8>,
    raw_pairs: Vec<(i32, i32)>,
    walk: WalkScratch,
    form_letters: Vec<u8>,
    normal_forms: String,
    entries: Vec<LemmaEntry>,
}

impl LemmaScratch {
    /// Creates a workspace with buffers sized for typical words.
    pub fn new() -> Self {
        Self {
            letters: Vec::with_capacity(64),
            raw_pairs: Vec::with_capacity(8),
            walk: WalkScratch::with_capacity(16, 16),
            form_letters: Vec::with_capacity(64),
            normal_forms: String::with_capacity(128),
            entries: Vec::with_capacity(8),
        }
    }

    /// Number of results stored by the latest lemmatization call.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the latest lemmatization call produced no results.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Clears stored results while keeping allocated buffers for reuse.
    pub fn clear(&mut self) {
        self.normal_forms.clear();
        self.entries.clear();
    }

    /// Iterates over results stored by the latest lemmatization call.
    pub fn lemmas(&self) -> Lemmas<'_> {
        Lemmas::new(&self.normal_forms, &self.entries)
    }

    /// Returns the first stored result, if any.
    pub fn first(&self) -> Option<LemmaRef<'_>> {
        self.lemmas().next()
    }
}

impl Default for LemmaScratch {
    fn default() -> Self {
        Self::new()
    }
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

    /// Returns all lemmatization variants of `word` with prediction enabled,
    /// using a reusable workspace.
    ///
    /// This is the buffered counterpart of [`Lemmatizer::lemmatize`] with the
    /// same results and order. The returned iterator borrows `scratch`.
    pub fn lemmatize_into<'a, A: Adapter>(
        &self,
        word: &str,
        scratch: &'a mut LemmaScratch,
    ) -> Lemmas<'a> {
        self.lemmatize_with_prediction_into::<A>(word, true, scratch)
    }

    /// Returns all lemmatization variants of `word`, using a reusable
    /// workspace.
    ///
    /// This is the buffered counterpart of
    /// [`Lemmatizer::lemmatize_with_prediction`] with the same results and
    /// order. The returned iterator borrows `scratch`.
    pub fn lemmatize_with_prediction_into<'a, A: Adapter>(
        &self,
        word: &str,
        use_prediction: bool,
        scratch: &'a mut LemmaScratch,
    ) -> Lemmas<'a> {
        self.fill_into::<A>(word, use_prediction, None, scratch);
        scratch.lemmas()
    }

    /// Returns the first lemmatization variant of `word`, using a reusable
    /// workspace.
    ///
    /// This is the buffered counterpart of [`Lemmatizer::lemmatize_first`]
    /// with the same result. The normal form borrows `scratch`.
    pub fn lemmatize_first_into<'a, A: Adapter>(
        &self,
        word: &str,
        scratch: &'a mut LemmaScratch,
    ) -> Option<LemmaRef<'a>> {
        self.fill_into::<A>(word, true, Some(1), scratch);
        scratch.first()
    }

    /// Checks whether `word` is present in the dictionary without applying
    /// suffix stripping or prediction, using a reusable workspace.
    ///
    /// This is the buffered counterpart of [`Lemmatizer::is_known`] with the
    /// same semantics. Stored lemmatization results are cleared.
    pub fn is_known_into<A: Adapter>(&self, word: &str, scratch: &mut LemmaScratch) -> bool {
        scratch.clear();
        if !A::to_letters_into(word, &mut scratch.letters) || scratch.letters.is_empty() {
            return false;
        }
        let LemmaScratch {
            letters,
            raw_pairs,
            walk,
            ..
        } = scratch;
        raw_pairs.clear();
        self.words
            .enumerate_int_pair_into_with(letters, A::DELIMITER, Some(1), raw_pairs, walk)
            > 0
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

    /// Builds `target_form` of `paradigm` from `word` analyzed as
    /// `source_form`, writing the result into a reusable workspace.
    ///
    /// This is the buffered counterpart of [`Lemmatizer::build_form`] with
    /// the same result. The returned string borrows `scratch`.
    pub fn build_form_into<'a, A: Adapter>(
        &self,
        word: &str,
        paradigm: u32,
        source_form: u32,
        target_form: u32,
        scratch: &'a mut LemmaScratch,
    ) -> Option<&'a str> {
        scratch.clear();
        if !A::to_letters_into(word, &mut scratch.letters) {
            return None;
        }
        let LemmaScratch {
            letters,
            form_letters,
            normal_forms,
            ..
        } = scratch;
        if !self.build_form_letters_into(letters, paradigm, source_form, target_form, form_letters)
        {
            return None;
        }
        A::push_string(form_letters, normal_forms);
        Some(normal_forms.as_str())
    }

    fn fill_into<A: Adapter>(
        &self,
        word: &str,
        use_prediction: bool,
        limit: Option<usize>,
        scratch: &mut LemmaScratch,
    ) {
        scratch.clear();
        if !A::to_letters_into(word, &mut scratch.letters) || scratch.letters.is_empty() {
            return;
        }
        let LemmaScratch {
            letters,
            raw_pairs,
            walk,
            form_letters,
            normal_forms,
            entries,
        } = scratch;
        let in_dictionary = self.lookup_into::<A>(letters, use_prediction, limit, raw_pairs, walk);
        for &(raw_paradigm, raw_form) in raw_pairs.iter() {
            let paradigm = raw_paradigm as u32;
            let form = raw_form as u32;
            if !self.build_form_letters_into(letters, paradigm, form, 0, form_letters) {
                continue;
            }
            let Some(form_data) = self.paradigms.form_data(paradigm, form) else {
                continue;
            };
            let normal_start = normal_forms.len();
            A::push_string(form_letters, normal_forms);
            let normal_end = normal_forms.len();
            entries.push(LemmaEntry {
                normal_start,
                normal_end,
                paradigm,
                form,
                in_dictionary,
                part_of_speech: form_data.part_of_speech,
                grammem: form_data.grammem,
            });
        }
    }

    fn lookup<A: Adapter>(
        &self,
        letters: &[u8],
        use_prediction: bool,
        limit: Option<usize>,
    ) -> (Vec<(u32, u32)>, bool) {
        let mut raw = Vec::new();
        let mut walk = WalkScratch::default();
        let in_dictionary =
            self.lookup_into::<A>(letters, use_prediction, limit, &mut raw, &mut walk);
        let pairs = raw
            .into_iter()
            .map(|(paradigm, form)| (paradigm as u32, form as u32))
            .collect();
        (pairs, in_dictionary)
    }

    fn lookup_into<A: Adapter>(
        &self,
        letters: &[u8],
        use_prediction: bool,
        limit: Option<usize>,
        raw: &mut Vec<(i32, i32)>,
        walk: &mut WalkScratch,
    ) -> bool {
        let delimiter = A::DELIMITER;
        raw.clear();
        self.words
            .enumerate_int_pair_into_with(letters, delimiter, limit, raw, walk);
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
                        .enumerate_int_pair_into_with(suffix, delimiter, limit, raw, walk)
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
                    if self.prediction.enumerate_int_pair_into_with(
                        suffix,
                        delimiter,
                        Some(1),
                        raw,
                        walk,
                    ) > 0
                    {
                        break;
                    }
                }
            }
        }
        in_dictionary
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
        let mut out = Vec::new();
        self.build_form_letters_into(input, paradigm, source_form, target_form, &mut out)
            .then_some(out)
    }

    fn build_form_letters_into(
        &self,
        input: &[u8],
        paradigm: u32,
        source_form: u32,
        target_form: u32,
        out: &mut Vec<u8>,
    ) -> bool {
        let Some(old) = self.paradigms.form_data(paradigm, source_form) else {
            return false;
        };
        let Some(new) = self.paradigms.form_data(paradigm, target_form) else {
            return false;
        };
        out.clear();
        let Some(stem_len) = input
            .len()
            .checked_sub(old.prefix.len())
            .and_then(|len| len.checked_sub(old.suffix.len()))
        else {
            return true;
        };
        let stem_start = old.prefix.len();
        let stem = &input[stem_start..stem_start + stem_len];
        out.extend_from_slice(new.prefix);
        out.extend_from_slice(stem);
        out.extend_from_slice(new.suffix);
        true
    }
}
