//! Safe wrapper around the CLD2 detection entry point.

use std::ffi::{CString, c_void};
use std::ptr;

use crate::error::Cld2Error;
use crate::ffi::{RawChunk, redup_cld2_detect, redup_cld2_free_chunks};
use crate::options::DetectOptions;
use crate::result::{Chunk, DetectedLanguage, Detection};

const CODE_SIZE: usize = 32;

/// Number of zero bytes appended after the input text before calling CLD2.
///
/// CLD2 reads up to four bytes past `buffer_length` while classifying the
/// last character, and in-place squeezing inspects the byte after the end of
/// a chunk. Passing a zero-padded copy makes those reads deterministic instead
/// of depending on memory beyond the caller's string.
const ZERO_PADDING: usize = 8;

/// Detects the languages of `text` using CLD2.
///
/// The input must be valid UTF-8 (guaranteed by `&str`) and must consist of
/// characters CLD2 accepts as interchange-valid; otherwise
/// [`Cld2Error::InvalidText`] is returned.
///
/// # Examples
///
/// ```
/// use redup_cld2::{detect, DetectOptions};
///
/// let result = detect(
///     "This is a sufficiently long English sentence used to train the language detector on English text.",
///     DetectOptions::default(),
/// )?;
/// assert_eq!(result.primary_language().code, "en");
/// # Ok::<(), redup_cld2::Cld2Error>(())
/// ```
#[allow(unsafe_code)]
pub fn detect(text: &str, options: DetectOptions<'_>) -> Result<Detection, Cld2Error> {
    let len =
        i32::try_from(text.len()).map_err(|_| Cld2Error::InputTooLarge { bytes: text.len() })?;

    let mut input = Vec::with_capacity(text.len() + ZERO_PADDING);
    input.extend_from_slice(text.as_bytes());
    input.resize(text.len() + ZERO_PADDING, 0);

    let content_hint = c_string(options.content_language_hint, "content language hint")?;
    let tld_hint = c_string(options.tld_hint, "TLD hint")?;

    let mut codes_buf = [0u8; 3 * CODE_SIZE];
    let mut percents = [0i32; 3];
    let mut scores = [0.0f64; 3];
    let mut language_ids = [0i32; 3];
    let mut chunks_ptr: *mut c_void = ptr::null_mut();
    let mut chunk_count = 0i32;
    let mut text_bytes = 0i32;
    let mut reliable = 0i32;
    let mut valid_prefix = 0i32;

    // SAFETY: all output pointers reference live local buffers; `input` is
    // zero-padded past `text.len()` and outlives the call; hint CStrings
    // outlive the call; `chunks_ptr` is either null or a malloc allocation
    // owned by the native side and freed below.
    let rc = unsafe {
        redup_cld2_detect(
            input.as_ptr(),
            len,
            i32::from(options.is_plain_text),
            content_hint.as_ref().map_or(ptr::null(), |s| s.as_ptr()),
            tld_hint.as_ref().map_or(ptr::null(), |s| s.as_ptr()),
            options.encoding_hint,
            options.language_hint,
            options.flags,
            i32::from(options.collect_chunks),
            codes_buf.as_mut_ptr(),
            percents.as_mut_ptr(),
            scores.as_mut_ptr(),
            language_ids.as_mut_ptr(),
            &mut chunks_ptr,
            &mut chunk_count,
            &mut text_bytes,
            &mut reliable,
            &mut valid_prefix,
        )
    };

    let valid_prefix = valid_prefix.max(0);
    let valid_prefix_usize = usize::try_from(valid_prefix).unwrap_or(text.len());

    let mut chunks = Vec::new();
    if !chunks_ptr.is_null() {
        if chunk_count > 0 {
            let count = chunk_count as usize;
            // SAFETY: the native shim returned an allocation of `chunk_count`
            // `ResultChunk` values laid out as `RawChunk`.
            let raw = unsafe { std::slice::from_raw_parts(chunks_ptr.cast::<RawChunk>(), count) };
            chunks.reserve(count);
            for item in raw {
                chunks.push(Chunk {
                    offset: item.offset,
                    length: item.bytes,
                    language_id: item.lang1,
                });
            }
        }
        // SAFETY: `chunks_ptr` came from `malloc` in the native shim and has
        // not been freed yet.
        unsafe { redup_cld2_free_chunks(chunks_ptr) };
    }

    if rc != 0 {
        return Err(Cld2Error::AllocationFailed);
    }
    if valid_prefix_usize < text.len() {
        return Err(Cld2Error::InvalidText {
            valid_prefix_bytes: valid_prefix_usize,
            total_bytes: text.len(),
        });
    }

    let mut languages = Vec::with_capacity(3);
    for i in 0..3 {
        let start = i * CODE_SIZE;
        let slot = &codes_buf[start..start + CODE_SIZE];
        let end = slot.iter().position(|&b| b == 0).unwrap_or(CODE_SIZE);
        languages.push(DetectedLanguage {
            language_id: language_ids[i],
            code: String::from_utf8_lossy(&slot[..end]).into_owned(),
            percent: percents[i],
            score: scores[i],
        });
    }
    let languages: [DetectedLanguage; 3] = languages
        .try_into()
        .map_err(|_| Cld2Error::AllocationFailed)?;

    Ok(Detection {
        is_reliable: reliable != 0,
        text_bytes,
        languages,
        chunks,
    })
}

fn c_string(value: Option<&str>, what: &'static str) -> Result<Option<CString>, Cld2Error> {
    match value {
        Some(s) => CString::new(s)
            .map(Some)
            .map_err(|_| Cld2Error::HintContainsNul { hint: what }),
        None => Ok(None),
    }
}
