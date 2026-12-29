//! Text boundary analysis through ICU4C.
//!
//! This crate is a small, safe facade over the ICU4C break iterator API
//! (`ubrk_*`) provided by the `rust_icu` bindings. It works with the system
//! ICU library discovered through `pkg-config`, so no fixed ICU version is
//! linked statically.
//!
//! Four boundary kinds are available through [`BreakKind`]: grapheme
//! clusters, words, lines, and sentences. Offsets returned by [`BreakIterator`]
//! are UTF-16 code unit offsets, as defined by ICU.
//!
//! # Features
//!
//! * `renaming` (default) — ICU was built with versioned symbol names
//!   (`ubrk_open_74` and similar), which is the usual configuration on Linux
//!   distributions. Disable default features when the installed ICU headers
//!   define `U_DISABLE_RENAMING=1`.
//!
//! # Example
//!
//! ```
//! use redup_icu::{BreakIterator, BreakKind};
//!
//! # fn main() -> Result<(), redup_icu::IcuError> {
//! let mut iter = BreakIterator::word("en")?;
//! iter.set_text("Hello world.")?;
//! let boundaries: Vec<i32> = iter.boundaries().collect();
//! assert_eq!(boundaries, vec![5, 6, 11, 12]);
//! # Ok(())
//! # }
//! ```

mod error;
mod iterator;

pub use error::IcuError;
pub use iterator::{Boundaries, BreakIterator, BreakKind};
