//! Compiles the vendored CLD2 C++ sources with the full 2014 tables and the
//! C shim into a static library linked into the crate.

use std::env;
use std::path::PathBuf;

const COMMON_SOURCES: &[&str] = &[
    "cldutil.cc",
    "cldutil_shared.cc",
    "compact_lang_det.cc",
    "compact_lang_det_hint_code.cc",
    "compact_lang_det_impl.cc",
    "debug.cc",
    "fixunicodevalue.cc",
    "generated_entities.cc",
    "generated_language.cc",
    "generated_ulscript.cc",
    "getonescriptspan.cc",
    "lang_script.cc",
    "offsetmap.cc",
    "scoreonescriptspan.cc",
    "tote.cc",
    "utf8statetable.cc",
];

// Full CLD2 tables (0122 data set, 2014), not the smaller Chrome set.
const FULL_TABLE_SOURCES: &[&str] = &[
    "generated_distinct_bi_0.cc",
    "cld_generated_cjk_uni_prop_80.cc",
    "cld2_generated_cjk_compatible.cc",
    "cld_generated_cjk_delta_bi_32.cc",
    "cld2_generated_quad0122.cc",
    "cld2_generated_deltaocta0122.cc",
    "cld2_generated_distinctocta0122.cc",
    "cld_generated_score_quad_octa_0122.cc",
];

fn main() {
    let manifest = match env::var("CARGO_MANIFEST_DIR") {
        Ok(dir) => PathBuf::from(dir),
        Err(_) => PathBuf::from("."),
    };
    let root = manifest.join("native/cld2");
    let internal = root.join("internal");
    let public = root.join("public");

    println!("cargo:rerun-if-changed=native/shim.cc");
    println!("cargo:rerun-if-changed=native/cld2");

    let mut build = cc::Build::new();
    build
        .cpp(true)
        .include(&public)
        .include(&internal)
        .file(manifest.join("native/shim.cc"));
    for source in COMMON_SOURCES.iter().chain(FULL_TABLE_SOURCES) {
        build.file(internal.join(source));
    }
    build
        .flag_if_supported("-std=c++11")
        .flag_if_supported("-w")
        .flag_if_supported("-Wno-narrowing")
        .flag_if_supported("-fpermissive");
    build.compile("redup_cld2");
}
