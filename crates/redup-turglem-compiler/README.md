# redup-turglem-compiler

Compiles turglem XML dictionary sources into the three binary artifacts read by
[`redup-turglem`](../redup-turglem):

* word MAFSA automaton (`dict_<language>.auto`);
* prediction MAFSA automaton (`prediction_<language>.auto`);
* paradigms table (`paradigms_<language>.bin`).

The binary formats and prediction statistics follow the original turglem
compiler. Paradigm form records are zero-padded to a 4-byte boundary, making
the output deterministic for a given XML input.

The crate is a workspace build tool and is not published to crates.io.

## Library

```rust
use redup_turglem_compiler::{CompileError, Language, compile_language};

fn main() -> Result<(), CompileError> {
    let paradigms = std::fs::read_to_string("paradigms.xml")
        .map_err(|err| CompileError::io("paradigms.xml", err))?;
    let lemmas = std::fs::read_to_string("lemmas.xml")
        .map_err(|err| CompileError::io("lemmas.xml", err))?;
    let compiled = compile_language(Language::English, &paradigms, &lemmas)?;
    println!("{} word bytes", compiled.words.len());
    Ok(())
}
```

## Command line

```sh
redup-turglem-compiler <russian|english> <paradigms.xml> <lemmas.xml> \
    <dict.auto> <paradigms.bin> <prediction.auto> [--check]
```

With `--check`, the generated artifacts are compared with the files on disk
instead of being written, and the command fails if any artifact is out of
date.

## License

LGPL-2.1-only (see `LICENSE` and `NOTICE`). The compiler is a Rust port of the
libturglem morphological compiler and the libMAFSA Daciuk automaton builder.
