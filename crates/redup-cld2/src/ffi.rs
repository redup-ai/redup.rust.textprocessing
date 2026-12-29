//! FFI declarations for the CLD2 C shim.

#![allow(unsafe_code)]

use std::ffi::c_void;

/// Raw chunk layout of `CLD2::ResultChunk`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub(crate) struct RawChunk {
    pub offset: i32,
    pub bytes: i32,
    pub lang1: u16,
    pub pad: u16,
}

unsafe extern "C" {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn redup_cld2_detect(
        utf8: *const u8,
        len: i32,
        is_plain_text: i32,
        content_language_hint: *const std::ffi::c_char,
        tld_hint: *const std::ffi::c_char,
        encoding_hint: i32,
        language_hint: i32,
        flags: i32,
        collect_chunks: i32,
        codes_out: *mut u8,
        percents_out: *mut i32,
        scores_out: *mut f64,
        language_ids_out: *mut i32,
        chunks_out: *mut *mut c_void,
        chunk_count_out: *mut i32,
        text_bytes_out: *mut i32,
        reliable_out: *mut i32,
        valid_prefix_out: *mut i32,
    ) -> i32;

    pub(crate) fn redup_cld2_free_chunks(chunks: *mut c_void);

    pub(crate) fn redup_cld2_language_code(language_id: i32, out: *mut std::ffi::c_char);
}
