//! Compact Language Detector 2 (CLD2) with the full language tables.
//!
//! This crate wraps the CLD2 C++ library (Apache-2.0) and bundles its runtime
//! sources together with the full 2014 tables (`0122` data set), so the
//! detector knows the extended set of CLD2 languages rather than only the
//! reduced Chrome table set. The native library is compiled from the vendored
//! sources at build time; there is no runtime dependency on CLD2 libraries.
//!
//! # Example
//!
//! ```
//! use redup_cld2::{detect, DetectOptions};
//!
//! let detection = detect(
//!     "Les sanglots longs des violons de l'automne blessent mon coeur d'une langueur monotone.",
//!     DetectOptions {
//!         is_plain_text: true,
//!         ..DetectOptions::default()
//!     },
//! )?;
//! assert_eq!(detection.primary_language().code, "fr");
//! assert!(detection.primary_language().percent > 90);
//! # Ok::<(), redup_cld2::Cld2Error>(())
//! ```

mod detect;
mod error;
mod ffi;
mod options;
mod result;

pub use detect::detect;
pub use error::Cld2Error;
pub use options::{
    DetectOptions, FLAG_BEST_EFFORT, FLAG_SCORE_AS_QUADS, UNKNOWN_ENCODING, UNKNOWN_LANGUAGE,
};
pub use result::{Chunk, DetectedLanguage, Detection};

/// Returns the CLD2 language code for an internal language id.
///
/// Unknown or out-of-range ids map to `"un"`.
#[allow(unsafe_code)]
pub fn language_code(language_id: i32) -> String {
    let mut buf = [0u8; 32];
    // SAFETY: `buf` has the size expected by the shim (32 bytes), which
    // writes a NUL-terminated code string.
    unsafe {
        ffi::redup_cld2_language_code(language_id, buf.as_mut_ptr().cast::<std::ffi::c_char>());
    }
    let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    String::from_utf8_lossy(&buf[..end]).into_owned()
}
