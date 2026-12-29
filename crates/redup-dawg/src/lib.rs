//! Read-only readers for dictionary files in the DAWG 0.8 format.
//!
//! The crate reads DAFSA-based dictionaries produced by the DAWG 0.8 library
//! without any native code: a dictionary is a compact array of 32-bit units
//! (plus an optional guide table for key enumeration), stored in a single file.
//!
//! Supported formats:
//!
//! * [`Dawg`] — a set of keys with optional 31-bit values and prefix lookup;
//! * [`IntDawg`] — keys mapped to non-negative 32-bit integers;
//! * [`CompletionDawg`] — a set of keys with prefix enumeration;
//! * [`IntCompletionDawg`] — keys mapped to integers with prefix enumeration;
//! * [`BytesDawg`] — keys mapped to lists of byte payloads;
//! * [`RecordDawg`] — [`BytesDawg`] whose payloads decode to fixed-width
//!   records of big-endian `u16` values.
//!
//! Every dictionary can be loaded from a file with `load` or from an in-memory
//! byte slice with `from_bytes`. The crate never mutates dictionaries and does
//! not bundle any dictionary data.

mod base64;
mod bytes_dawg;
mod completer;
mod completion_dawg;
mod core;
mod dawg;
mod error;
mod guide;
mod int_completion_dawg;
mod int_dawg;
mod record_dawg;
mod replaces;
mod units;

pub use bytes_dawg::{BytesDawg, PAYLOAD_SEPARATOR};
pub use completion_dawg::CompletionDawg;
pub use dawg::Dawg;
pub use error::DawgError;
pub use int_completion_dawg::IntCompletionDawg;
pub use int_dawg::IntDawg;
pub use record_dawg::RecordDawg;
pub use replaces::CharReplaces;
