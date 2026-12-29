# redup.rust.textprocessing

Open-source text-processing crates in Rust: language detection, text boundary
analysis, a morphological lemmatizer runtime, and readers for DAWG
dictionary files.

## Crates

| Crate | Purpose | License |
|---|---|---|
| [`redup-cld2`](crates/redup-cld2) | Compact Language Detector 2 with the full 2014 language tables | Apache-2.0 |
| [`redup-dawg`](crates/redup-dawg) | Read-only readers for DAWG 0.8 dictionary files | MIT |
| [`redup-icu`](crates/redup-icu) | Safe ICU4C text boundary iterators (grapheme, word, line, sentence) | MIT |
| [`redup-turglem`](crates/redup-turglem) | Pure Rust runtime of the libturglem / libMAFSA lemmatizer; dictionaries are separate crates | LGPL-2.1-only |
| [`redup-turglem-compiler`](crates/redup-turglem-compiler) | Compiles turglem XML dictionaries into MAFSA automata and paradigms (workspace tool, not published) | LGPL-2.1-only |
| [`redup-turglem-dict-english`](crates/redup-turglem-dict-english) | English dictionary data for `redup-turglem` | LGPL-2.1-only |
| [`redup-turglem-dict-russian`](crates/redup-turglem-dict-russian) | Russian dictionary data for `redup-turglem` | LGPL-2.1-only |

Each crate has its own `README.md` with usage details and its own `LICENSE`
file.

## Requirements

* Rust 1.98 or newer (workspace MSRV).
* `redup-cld2`: a C++ compiler for the vendored CLD2 sources.
* `redup-icu`: `pkg-config`, ICU4C development headers (`icu-uc`,
  `icu-i18n`), and `libclang` (used by `bindgen` through the `rust_icu`
  dependency). ICU is linked dynamically from the system installation.

## Building and testing

```sh
cargo build --workspace
cargo test --workspace
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
scripts/build-dictionaries.sh --check   # dictionary artifacts match XML sources
```

On systems where ICU headers define `U_DISABLE_RENAMING=1`, test or build
`redup-icu` without its default `renaming` feature:

```sh
cargo test -p redup-icu --no-default-features
```

## License

The repository root is MIT-licensed (see [`LICENSE`](LICENSE)). Individual
crates carry their own license:

* `redup-cld2` — Apache-2.0 (a derivative of Google's CLD2; see
  `crates/redup-cld2/NOTICE`);
* `redup-dawg` — MIT;
* `redup-icu` — MIT;
* `redup-turglem`, `redup-turglem-compiler`, `redup-turglem-dict-english`, and
  `redup-turglem-dict-russian` — LGPL-2.1-only (ports/data derived from
  libturglem and libMAFSA; see the `NOTICE` files).
