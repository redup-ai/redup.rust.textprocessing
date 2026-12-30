# redup-cld2

Rust wrapper for Compact Language Detector 2 (CLD2) with the full CLD2
language tables (2014 `0122` data set). The full tables cover the
extended set of CLD2 languages, including languages absent from the smaller
Chrome table set such as Sanskrit and Assamese.

The CLD2 runtime sources and tables are vendored under `native/cld2` and
compiled into a static library at build time; no system CLD2 library is
required. Non-code comments were removed from the generated table sources to
keep the package within the crates.io size limit; table data and code are
unchanged.

## Features

* top three detected languages with codes, ids, percentages, and normalized
  scores;
* HTML-aware or plain-text processing;
* hints for `Content-Language`, top-level domain, encoding, and language;
* CLD2 flags such as `FLAG_BEST_EFFORT` and `FLAG_SCORE_AS_QUADS`;
* optional per-language byte chunks of the input;
* language id to code lookup.

## Example

```rust
use redup_cld2::{detect, DetectOptions};

fn main() -> Result<(), redup_cld2::Cld2Error> {
    let result = detect(
        "Les sanglots longs des violons de l'automne blessent mon coeur d'une langueur monotone.",
        DetectOptions {
            is_plain_text: true,
            ..DetectOptions::default()
        },
    )?;
    let primary = result.primary_language();
    println!("{} ({}%)", primary.code, primary.percent);
    Ok(())
}
```

## Input and result notes

* Input text must be valid UTF-8 and interchange-valid for CLD2. Text
  containing characters CLD2 rejects yields `Cld2Error::InvalidText` with the
  length of the valid prefix.
* The input is copied into an internal buffer padded with zero bytes past its
  end before calling CLD2, so boundary reads by the native detector do not
  depend on memory surrounding the caller's string. The buffer is reused
  across calls on the same thread; an input whose padded size exceeds 1 MiB
  is copied into a temporary buffer that is released after the call.
* Chunk offsets and lengths are byte positions in the UTF-8 input; chunks are
  listed in input order.
* Unknown or unused language entries use id `UNKNOWN_LANGUAGE` (26) and code
  `"un"`.
* Set `DetectOptions::collect_chunks` to `false` when only the top languages
  and percentages are needed.

## Build requirements

A C++11 compiler is needed to build the vendored CLD2 sources. The
`cld2_generated_*0122.cc` tables are large; release builds may take a while
to compile.

## License

Apache-2.0 (see `LICENSE` and `NOTICE`). CLD2 is copyright Google Inc. and is
distributed under the Apache License 2.0.
