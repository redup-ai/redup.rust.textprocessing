# redup-icu

Safe Rust wrappers for ICU4C text boundary analysis (`ubrk_*`). The crate
provides grapheme cluster, word, line, and sentence break iterators using the
`rust_icu` bindings and the system ICU library discovered by `pkg-config`.
No fixed ICU version is linked statically.

## Requirements

* `pkg-config`
* ICU4C development headers (`icu-uc`, `icu-i18n`)
* `libclang`, required by `rust_icu`'s build-time bindgen

## Features

* `renaming` (default) — ICU was built with versioned symbol names
  (`ubrk_open_74` and similar), the usual configuration on Linux
  distributions. Disable default features when the installed ICU headers
  define `U_DISABLE_RENAMING=1`:

  ```toml
  redup-icu = { version = "0.1", default-features = false }
  ```

## Example

```rust
use redup_icu::{BreakIterator, BreakKind};

fn main() -> Result<(), redup_icu::IcuError> {
    let mut iter = BreakIterator::with_text(BreakKind::Word, "en", "Hello world.")?;
    let boundaries: Vec<i32> = iter.boundaries().collect();
    assert_eq!(boundaries, vec![5, 6, 11, 12]);
    Ok(())
}
```

## Offsets

All offsets are UTF-16 code unit positions, matching the ICU C API. A character
outside the Basic Multilingual Plane occupies two units. A new or reset
iterator starts at offset 0, so the first `next_boundary()` returns the first
boundary after the start of the text. Use `first()`, `last_boundary()`,
`preceding()`, `following()`, and `is_boundary()` for random access.

## License

MIT (see `LICENSE`). The crate depends on `rust_icu_ubrk`/`rust_icu_sys`
(Apache-2.0) and links against the system ICU4C library.
