# redup-dawg

Pure Rust, read-only readers for dictionary files in the DAWG 0.8 format.
The crate parses the binary layout directly and does not bundle any dictionary
data.

## Supported formats

| Type | File contents |
|---|---|
| `Dawg` | Set of keys with optional 31-bit values and prefix lookup |
| `IntDawg` | Keys mapped to non-negative integers |
| `CompletionDawg` | Set of keys with a guide table for prefix enumeration |
| `IntCompletionDawg` | Integer-valued keys with prefix enumeration (`keys`, `items`) |
| `BytesDawg` | Keys mapped to lists of byte payloads (base64 in the file) |
| `RecordDawg` | `BytesDawg` payloads decoded as fixed-width records of big-endian `u16` values |
| `CharReplaces` | Single-character replacement map for `similar_items` / `similar_item_values` |

## Example

```rust
use redup_dawg::IntDawg;

fn main() -> Result<(), redup_dawg::DawgError> {
    let bytes = std::fs::read("frequencies.dawg")?;
    let dawg = IntDawg::from_bytes(&bytes)?;
    if let Some(value) = dawg.get("word") {
        println!("weight: {value}");
    }
    Ok(())
}
```

All dictionaries can be loaded from a path with `load` or from an in-memory
byte slice with `from_bytes`. Lookups reject malformed or truncated files with
`DawgError`.

## Format notes

* File byte order is little-endian for the unit array and guide table.
* Keys are UTF-8 strings; enumeration APIs convert recovered bytes lossily.
* `BytesDawg` stores keys as `key + 0x01 + base64(payload)`; multiple payloads
  for one key share the key and appear as repeated entries.
* `RecordDawg` decodes each payload into `width` big-endian `u16` values and
  reports a size mismatch as `DawgError`.

## Attribution and license

This crate is distributed under the MIT License (see `LICENSE`).

The DAWG 0.8 file format and reference implementation are by Mikhail Korobov
(https://github.com/pytries/DAWG, MIT License); the bundled `dawgdic` C++
library it builds on is by Susumu Yata (BSD 3-Clause License). `redup-dawg` is
an independent pure-Rust reader for that format. See
[`THIRD_PARTY_NOTICES.txt`](THIRD_PARTY_NOTICES.txt) for the third-party
license texts.
