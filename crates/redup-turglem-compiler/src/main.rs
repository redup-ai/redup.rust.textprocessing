//! Command-line compiler for turglem XML dictionaries.
//!
//! Usage:
//! `redup-turglem-compiler <russian|english> <paradigms.xml> <lemmas.xml> <dict.auto> <paradigms.bin> <prediction.auto> [--check]`
//!
//! With `--check`, the generated artifacts are compared with the existing
//! output files instead of being written.

use std::fs;
use std::path::Path;
use std::process::ExitCode;

use redup_turglem_compiler::{CompileError, Language, compile_language};

const USAGE: &str = "usage: redup-turglem-compiler <russian|english> \
<paradigms.xml> <lemmas.xml> <dict.auto> <paradigms.bin> <prediction.auto> [--check]";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut check = false;
    let mut positional: Vec<String> = Vec::new();
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--check" => check = true,
            other if other.starts_with('-') => {
                return Err(format!("unknown option {other:?}\n{USAGE}"));
            }
            other => positional.push(other.to_owned()),
        }
    }
    if positional.len() != 6 {
        return Err(USAGE.to_owned());
    }

    let language = Language::parse(&positional[0]).ok_or_else(|| {
        format!(
            "unknown language {:?}; expected russian or english",
            positional[0]
        )
    })?;
    let paradigms_xml = read_text(&positional[1])?;
    let lemmas_xml = read_text(&positional[2])?;

    let compiled =
        compile_language(language, &paradigms_xml, &lemmas_xml).map_err(|err| err.to_string())?;
    let outputs: [(&str, &[u8]); 3] = [
        (&positional[3], &compiled.words),
        (&positional[4], &compiled.paradigms),
        (&positional[5], &compiled.prediction),
    ];

    if check {
        for (path, expected) in outputs {
            let actual = fs::read(path).map_err(|err| CompileError::io(path, err).to_string())?;
            if actual != expected {
                return Err(format!("{path} is out of date"));
            }
        }
    } else {
        for (path, bytes) in outputs {
            if let Some(parent) = Path::new(path).parent()
                && !parent.as_os_str().is_empty()
            {
                fs::create_dir_all(parent)
                    .map_err(|err| CompileError::io(parent, err).to_string())?;
            }
            fs::write(path, bytes).map_err(|err| CompileError::io(path, err).to_string())?;
        }
    }
    Ok(())
}

fn read_text(path: &str) -> Result<String, String> {
    fs::read_to_string(path).map_err(|err| CompileError::io(path, err).to_string())
}
