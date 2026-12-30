# redup-turglem

Pure Rust runtime port of libturglem and libMAFSA: a dictionary-based
morphological lemmatizer. The runtime crate does not bundle dictionaries: pass
dictionary files or bytes to `Lemmatizer`, or depend on a separate dictionary
crate such as [`redup-turglem-dict-russian`](../redup-turglem-dict-russian) or
[`redup-turglem-dict-english`](../redup-turglem-dict-english).

## Components

* `Automaton` — read-only MAFSA word automata (`*.auto` files) with exact
  lookup, prefix search, and integer/integer-pair enumeration;
* `Paradigms` — paradigms tables (`*.bin` files) with prefixes, suffixes,
  parts of speech, and grammeme bit masks;
* `Lemmatizer` — lemmatization using a word automaton, a prediction automaton,
  and a paradigms table, including suffix stripping and normal-form
  construction;
* UTF-8 adapters — `RussianUtf8` (`а`–`я`, `ё`, hyphen, and Ukrainian-aware
  letter mapping) and `EnglishUtf8` (`a`–`z`, hyphen, apostrophe);
* `WordLanguage` — character-alphabet language guess for a single word.

Adapters reject words containing characters outside their alphabet instead of
truncating them at the first foreign character (`Adapter::to_letters_prefix`
exposes the original prefix-truncating conversion used by the compiler).
Lemmas are returned in uppercase.

## Example

```rust
use redup_turglem::{Lemmatizer, RussianUtf8};

fn main() -> Result<(), redup_turglem::TurglemError> {
    let lemmatizer = Lemmatizer::load(
        "dict_russian.auto",
        "prediction_russian.auto",
        "paradigms_russian.bin",
    )?;
    for variant in lemmatizer.lemmatize::<RussianUtf8>("книги") {
        println!("{} (known: {})", variant.normal_form, variant.in_dictionary);
    }
    Ok(())
}
```

## Reusable scratch buffers

`lemmatize`, `lemmatize_with_prediction`, `lemmatize_first`, `is_known`, and
`build_form` return owned values and allocate per call. For token-by-token
processing, reuse a `LemmaScratch` workspace through the buffered methods:

* `lemmatize_into` and `lemmatize_with_prediction_into` return an iterator of
  borrowed `LemmaRef` results;
* `lemmatize_first_into` returns the first borrowed result;
* `is_known_into` performs exact dictionary lookup;
* `build_form_into` builds a form into the workspace and returns a borrowed
  `&str`.

The results and semantics match the allocating methods; buffers are reused
across calls, so typical words need no heap allocations after warm-up.

```rust
use redup_turglem::{EnglishUtf8, LemmaScratch, Lemmatizer};

fn main() -> Result<(), redup_turglem::TurglemError> {
    let lemmatizer = Lemmatizer::load(
        "dict_english.auto",
        "prediction_english.auto",
        "paradigms_english.bin",
    )?;
    let mut scratch = LemmaScratch::new();
    if let Some(lemma) = lemmatizer.lemmatize_first_into::<EnglishUtf8>("books", &mut scratch) {
        println!("{}", lemma.normal_form);
    }
    let known = lemmatizer.is_known_into::<EnglishUtf8>("books", &mut scratch);
    println!("known: {known}");
    Ok(())
}
```

## Dictionary files

The crate reads dictionary files but does not produce or ship them:

* word and prediction automata in the MAFSA binary format (node descriptors
  and link arrays, little-endian `u32`);
* paradigms in the turglem binary format (header array plus aligned form
  records).

Malformed or truncated files are rejected with `TurglemError`; cyclic
automata are rejected as well.

## License

GNU Lesser General Public License v2.1 (LGPL-2.1-only); see
`LICENSE` and `NOTICE`. The crate is a Rust port of the runtime parts of
libturglem and libMAFSA by the libturglem development team
(https://github.com/bachan/libturglem, https://github.com/bachan/libMAFSA).
