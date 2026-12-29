#![allow(dead_code)]

//! Synthetic MAFSA automaton, prediction, and paradigms builders for tests.

use std::collections::BTreeMap;

use redup_turglem::EnglishUtf8;

pub(crate) const EN_DELIM: u8 = 28;
pub(crate) const RU_DELIM: u8 = 33;

#[derive(Default)]
struct TrieNode {
    children: BTreeMap<u8, usize>,
    final_: bool,
}

/// Builds MAFSA binary automata from trie keys.
pub(crate) struct MafsaBuilder {
    nodes: Vec<TrieNode>,
}

impl MafsaBuilder {
    pub(crate) fn new() -> Self {
        Self {
            nodes: vec![TrieNode::default()],
        }
    }

    pub(crate) fn insert(&mut self, key: &[u8]) -> &mut Self {
        assert!(!key.is_empty());
        assert!(!key.contains(&0xFF));
        let mut node = 0usize;
        for &label in key {
            let next = match self.nodes[node].children.get(&label) {
                Some(&next) => next,
                None => {
                    let next = self.nodes.len();
                    self.nodes.push(TrieNode::default());
                    self.nodes[node].children.insert(label, next);
                    next
                }
            };
            node = next;
        }
        self.nodes[node].final_ = true;
        self
    }

    pub(crate) fn to_bytes(&self) -> Vec<u8> {
        let mut links: Vec<u32> = Vec::new();
        let mut nodes: Vec<u32> = Vec::with_capacity(self.nodes.len());
        for node in &self.nodes {
            let start = links.len() as u32;
            for (&label, &child) in &node.children {
                links.push((u32::from(label) << 24) | child as u32);
            }
            links.push(0xFF00_0000);
            nodes.push((if node.final_ { 0x8000_0000 } else { 0 }) | start);
        }
        let mut out = Vec::with_capacity(8 + (nodes.len() + links.len()) * 4);
        out.extend_from_slice(&(nodes.len() as u32).to_le_bytes());
        out.extend_from_slice(&(links.len() as u32).to_le_bytes());
        for word in nodes {
            out.extend_from_slice(&word.to_le_bytes());
        }
        for link in links {
            out.extend_from_slice(&link.to_le_bytes());
        }
        out
    }
}

/// Encodes an integer as base-`delimiter` digits, least significant first.
pub(crate) fn encode_digits(delimiter: u8, mut value: u32) -> Vec<u8> {
    let mut out = Vec::new();
    while value > 0 {
        out.push((value % u32::from(delimiter)) as u8);
        value /= u32::from(delimiter);
    }
    out
}

/// Builds a dictionary key: `word + delim + paradigm + delim + form`.
pub(crate) fn dict_key(word: &[u8], delimiter: u8, paradigm: u32, form: u32) -> Vec<u8> {
    let mut key = Vec::new();
    key.extend_from_slice(word);
    key.push(delimiter);
    key.extend_from_slice(&encode_digits(delimiter, paradigm));
    key.push(delimiter);
    key.extend_from_slice(&encode_digits(delimiter, form));
    key
}

/// Builds a prediction key: `suffix + delim + paradigm + delim + form`.
pub(crate) fn prediction_key(suffix: &[u8], delimiter: u8, paradigm: u32, form: u32) -> Vec<u8> {
    dict_key(suffix, delimiter, paradigm, form)
}

pub(crate) struct FormSpec {
    pub(crate) prefix: Vec<u8>,
    pub(crate) suffix: Vec<u8>,
    pub(crate) pos: u8,
    pub(crate) grammem: u64,
}

pub(crate) fn form(prefix: &[u8], suffix: &[u8], pos: u8, grammem: u64) -> FormSpec {
    FormSpec {
        prefix: prefix.to_vec(),
        suffix: suffix.to_vec(),
        pos,
        grammem,
    }
}

/// Serializes paradigms in the format produced by the turglem compiler.
pub(crate) fn build_paradigms(paradigms: &[Vec<FormSpec>]) -> Vec<u8> {
    let count = paradigms.len();
    let mut header = vec![0u32; count + 1];
    header[0] = count as u32;

    let header_words = 1 + paradigms.iter().map(|forms| forms.len() + 2).sum::<usize>();
    let mut body = Vec::new();

    for (i, forms) in paradigms.iter().enumerate() {
        header[i + 1] = header.len() as u32;
        header.push(forms.len() as u32);
        for spec in forms {
            header.push((header_words * 4 + body.len()) as u32);
            let mut record = vec![
                0u8,
                spec.pos,
                spec.prefix.len() as u8,
                spec.suffix.len() as u8,
            ];
            record.extend_from_slice(&spec.grammem.to_le_bytes());
            record.extend_from_slice(&spec.prefix);
            record.extend_from_slice(&spec.suffix);
            let aligned = (record.len() + 3) & !3;
            record.resize(aligned, 0);
            body.extend_from_slice(&record);
        }
    }

    let mut out = Vec::with_capacity(header.len() * 4 + body.len());
    for word in header {
        out.extend_from_slice(&word.to_le_bytes());
    }
    out.extend_from_slice(&body);
    out
}

pub(crate) struct Fixture {
    pub(crate) words: Vec<u8>,
    pub(crate) prediction: Vec<u8>,
    pub(crate) paradigms: Vec<u8>,
}

fn english_codes(word: &str) -> Vec<u8> {
    <EnglishUtf8 as redup_turglem::Adapter>::to_letters(word).expect("valid English word")
}

pub(crate) fn english_fixture() -> Fixture {
    // Paradigm 0: cat / cats / uncats.
    // Paradigm 1: exact lemma form and possessive form.
    let un = english_codes("un");
    let s = english_codes("s");
    let paradigms = build_paradigms(&[
        vec![
            form(&[], &[], 0, 1),
            form(&[], &s, 0, 2),
            form(&un, &s, 1, 4),
        ],
        vec![form(&[], &[], 2, 8), form(&[], &[27, 18], 2, 16)],
    ]);

    let mut words = MafsaBuilder::new();
    for (word, paradigm, form_id) in [("cat", 0, 0), ("cats", 0, 1), ("uncats", 0, 2)] {
        words.insert(&dict_key(&english_codes(word), EN_DELIM, paradigm, form_id));
    }
    // Two parses for "bats".
    let bats = english_codes("bats");
    words.insert(&dict_key(&bats, EN_DELIM, 0, 1));
    words.insert(&dict_key(&bats, EN_DELIM, 1, 0));

    let mut prediction = MafsaBuilder::new();
    prediction.insert(&prediction_key(&english_codes("gs"), EN_DELIM, 0, 1));

    Fixture {
        words: words.to_bytes(),
        prediction: prediction.to_bytes(),
        paradigms,
    }
}

fn russian_codes(word: &str) -> Vec<u8> {
    <redup_turglem::RussianUtf8 as redup_turglem::Adapter>::to_letters(word)
        .expect("valid Russian word")
}

pub(crate) fn russian_fixture() -> Fixture {
    let a = russian_codes("а");
    let paradigms = build_paradigms(&[vec![form(&[], &a, 0, 1), form(&[], &[8], 0, 2)]]);

    let mut words = MafsaBuilder::new();
    for (word, paradigm, form_id) in [("книга", 0, 0), ("книги", 0, 1), ("елка", 0, 0)]
    {
        words.insert(&dict_key(&russian_codes(word), RU_DELIM, paradigm, form_id));
    }

    let mut prediction = MafsaBuilder::new();
    prediction.insert(&prediction_key(&russian_codes("ги"), RU_DELIM, 0, 1));

    Fixture {
        words: words.to_bytes(),
        prediction: prediction.to_bytes(),
        paradigms,
    }
}
