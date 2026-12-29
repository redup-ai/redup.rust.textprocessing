#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

MODE=()
if [[ "${1:-}" == "--check" ]]; then
    MODE=(--check)
elif [[ $# -gt 0 ]]; then
    echo "usage: $0 [--check]" >&2
    exit 2
fi

compile() {
    local language=$1
    local crate_dir=$2
    cargo run --quiet --release -p redup-turglem-compiler -- \
        "$language" \
        "dictionaries/$language/paradigms.xml" \
        "dictionaries/$language/lemmas.xml" \
        "$crate_dir/data/dict_$language.auto" \
        "$crate_dir/data/paradigms_$language.bin" \
        "$crate_dir/data/prediction_$language.auto" \
        "${MODE[@]}"
}

compile russian crates/redup-turglem-dict-russian
compile english crates/redup-turglem-dict-english
