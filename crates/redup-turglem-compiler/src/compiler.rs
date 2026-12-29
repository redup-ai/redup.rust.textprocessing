//! Compilation of turglem XML dictionaries into binary artifacts.

use redup_turglem::Adapter;

use crate::dafsa::build_automaton;
use crate::error::CompileError;
use crate::fastmap::FastMap;
use crate::xml::{parse_lemmas, parse_paradigms};

/// Binary artifacts of a compiled dictionary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledDictionary {
    /// Word MAFSA automaton (`dict_<language>.auto`).
    pub words: Vec<u8>,
    /// Prediction MAFSA automaton (`prediction_<language>.auto`).
    pub prediction: Vec<u8>,
    /// Paradigms table (`paradigms_<language>.bin`).
    pub paradigms: Vec<u8>,
}

struct EncodedForm {
    prefix: Vec<u8>,
    suffix: Vec<u8>,
    pos: u8,
    grammem: u64,
}

struct EncodedParadigm {
    forms: Vec<EncodedForm>,
}

/// Compiles a `paradigms.xml` and `lemmas.xml` pair for the given adapter.
///
/// The returned files are byte-identical to the format produced by the
/// original turglem compiler (with zeroed alignment padding in paradigms).
pub fn compile<A: Adapter>(
    paradigms_xml: &str,
    lemmas_xml: &str,
) -> Result<CompiledDictionary, CompileError> {
    let raw_paradigms = parse_paradigms(paradigms_xml)?;
    let raw_lemmas = parse_lemmas(lemmas_xml)?;

    let mut paradigms = Vec::with_capacity(raw_paradigms.len());
    for raw_forms in &raw_paradigms {
        let mut forms = Vec::with_capacity(raw_forms.len());
        for raw in raw_forms {
            let prefix = encode::<A>(&raw.prefix);
            let suffix = encode::<A>(&raw.suffix);
            forms.push(EncodedForm {
                prefix,
                suffix,
                pos: raw.pos,
                grammem: raw.grammem,
            });
        }
        paradigms.push(EncodedParadigm { forms });
    }

    let paradigms_bytes = build_paradigms(&paradigms)?;
    let delimiter = A::DELIMITER;

    let key_capacity: usize = raw_lemmas
        .iter()
        .filter_map(|lemma| paradigms.get(lemma.paradigm as usize))
        .map(|paradigm| paradigm.forms.len())
        .sum();
    let mut keys: Vec<Vec<u8>> = Vec::with_capacity(key_capacity);
    let mut stats: FastMap<u64, FastMap<u64, u32>> = FastMap::default();
    let mut buf: Vec<u8> = Vec::new();

    for lemma in &raw_lemmas {
        let paradigm_idx = lemma.paradigm as usize;
        let Some(paradigm) = paradigms.get(paradigm_idx) else {
            return Err(CompileError::ParadigmOutOfRange {
                lemma: lemma.word.clone(),
                paradigm: lemma.paradigm,
                count: paradigms.len(),
            });
        };
        let word = encode::<A>(&lemma.word);

        for (form_idx, form) in paradigm.forms.iter().enumerate() {
            buf.clear();
            buf.extend_from_slice(&form.prefix);
            buf.extend_from_slice(&word);
            buf.extend_from_slice(&form.suffix);
            let stem_len = buf.len();

            if form.pos < 3 || form.pos >= 18 || form.pos == 8 {
                let max_affix = form.prefix.len().max(form.suffix.len());
                let pair = pair_key(lemma.paradigm, form_idx)?;
                for length in 2usize..=5 {
                    if stem_len < length || max_affix >= length {
                        continue;
                    }
                    let suffix = suffix_key(&buf[stem_len - length..]);
                    let group = stats.entry(suffix).or_default();
                    let count = group.entry(pair).or_insert(0);
                    *count = count.saturating_add(1);
                }
            }

            buf.push(delimiter);
            push_digits(&mut buf, delimiter, lemma.paradigm);
            buf.push(delimiter);
            let form_idx_u32 = u32::try_from(form_idx).map_err(|_| CompileError::TooLarge {
                what: "paradigm forms",
                value: form_idx,
            })?;
            push_digits(&mut buf, delimiter, form_idx_u32);
            keys.push(buf.clone());
        }
    }

    let mut prediction_keys = Vec::with_capacity(stats.len());
    for (suffix, pairs) in stats {
        let mut best_pair: u64 = 0;
        let mut best_count: u32 = 0;
        for (pair, count) in pairs {
            if count > best_count || (count == best_count && pair > best_pair) {
                best_pair = pair;
                best_count = count;
            }
        }
        let length = (suffix >> 56) as usize;
        let mut key = Vec::with_capacity(length + 9);
        for i in 0..length {
            key.push(((suffix >> (8 * i)) & 0xFF) as u8);
        }
        key.push(delimiter);
        push_digits(&mut key, delimiter, (best_pair >> 32) as u32);
        key.push(delimiter);
        push_digits(&mut key, delimiter, (best_pair & 0xFFFF_FFFF) as u32);
        prediction_keys.push(key);
    }

    let words = build_automaton(keys)?;
    let prediction = build_automaton(prediction_keys)?;
    Ok(CompiledDictionary {
        words,
        prediction,
        paradigms: paradigms_bytes,
    })
}

fn encode<A: Adapter>(text: &str) -> Vec<u8> {
    A::to_letters_prefix(text)
}

fn pair_key(paradigm: u32, form: usize) -> Result<u64, CompileError> {
    let form = u32::try_from(form).map_err(|_| CompileError::TooLarge {
        what: "paradigm forms",
        value: form,
    })?;
    Ok((u64::from(paradigm) << 32) | u64::from(form))
}

fn suffix_key(bytes: &[u8]) -> u64 {
    let mut key = (bytes.len() as u64) << 56;
    for (idx, &byte) in bytes.iter().enumerate() {
        key |= u64::from(byte) << (8 * idx);
    }
    key
}

fn push_digits(out: &mut Vec<u8>, delimiter: u8, mut value: u32) {
    let base = u32::from(delimiter);
    while value > 0 {
        out.push((value % base) as u8);
        value /= base;
    }
}

fn build_paradigms(paradigms: &[EncodedParadigm]) -> Result<Vec<u8>, CompileError> {
    let paradigm_count = u32::try_from(paradigms.len()).map_err(|_| CompileError::TooLarge {
        what: "paradigms",
        value: paradigms.len(),
    })?;
    let mut header: Vec<u32> = vec![0; paradigms.len() + 1];
    header[0] = paradigm_count;

    let mut header_words = 1usize;
    for paradigm in paradigms {
        header_words =
            header_words
                .checked_add(paradigm.forms.len() + 2)
                .ok_or(CompileError::TooLarge {
                    what: "paradigm header",
                    value: usize::MAX,
                })?;
    }
    let body_start = header_words
        .checked_mul(4)
        .filter(|value| u32::try_from(*value).is_ok())
        .ok_or(CompileError::TooLarge {
            what: "paradigm header",
            value: header_words,
        })?;

    let mut body: Vec<u8> = Vec::new();
    for (paradigm_idx, paradigm) in paradigms.iter().enumerate() {
        let block_start = u32::try_from(header.len()).map_err(|_| CompileError::TooLarge {
            what: "paradigm header",
            value: header.len(),
        })?;
        header[paradigm_idx + 1] = block_start;
        header.push(
            u32::try_from(paradigm.forms.len()).map_err(|_| CompileError::TooLarge {
                what: "paradigm forms",
                value: paradigm.forms.len(),
            })?,
        );

        for form in &paradigm.forms {
            let offset =
                u32::try_from(body_start + body.len()).map_err(|_| CompileError::TooLarge {
                    what: "paradigm body",
                    value: body.len(),
                })?;
            header.push(offset);

            let prefix_len =
                u8::try_from(form.prefix.len()).map_err(|_| CompileError::TooLarge {
                    what: "form prefix",
                    value: form.prefix.len(),
                })?;
            let suffix_len =
                u8::try_from(form.suffix.len()).map_err(|_| CompileError::TooLarge {
                    what: "form suffix",
                    value: form.suffix.len(),
                })?;

            let mut record = Vec::with_capacity(12 + form.prefix.len() + form.suffix.len() + 3);
            record.push(0);
            record.push(form.pos);
            record.push(prefix_len);
            record.push(suffix_len);
            record.extend_from_slice(&form.grammem.to_le_bytes());
            record.extend_from_slice(&form.prefix);
            record.extend_from_slice(&form.suffix);
            while record.len() % 4 != 0 {
                record.push(0);
            }
            body.extend_from_slice(&record);
        }
    }

    let mut out = Vec::with_capacity(header.len() * 4 + body.len());
    for word in header {
        out.extend_from_slice(&word.to_le_bytes());
    }
    out.extend_from_slice(&body);
    Ok(out)
}
