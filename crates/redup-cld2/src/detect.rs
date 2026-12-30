//! Safe wrapper around the CLD2 detection entry point.

use std::cell::RefCell;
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

/// Maximum padded input size kept in the per-thread buffer between calls.
///
/// Larger inputs are copied into a temporary allocation that is released when
/// the call returns, so a single large document does not keep a large buffer
/// attached to the thread.
const MAX_RETAINED_INPUT: usize = 1024 * 1024;

thread_local! {
    // Zero-padded input buffer reused by `detect` calls on the same thread.
    static INPUT_BUFFER: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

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
    let rc = with_padded_input(text, |input| unsafe {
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
    });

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

/// Calls `f` with `text` copied into a zero-padded buffer.
///
/// The buffer is reused across calls on the same thread when its padded size
/// does not exceed [`MAX_RETAINED_INPUT`]. A nested or reentrant call, a
/// buffer above the limit, or a destroyed thread-local falls back to a
/// temporary allocation. The eight bytes after the text are always rewritten
/// with zeroes so a shorter call cannot observe data left by an earlier one.
fn with_padded_input<R>(text: &str, mut f: impl FnMut(&[u8]) -> R) -> R {
    let required = text.len() + ZERO_PADDING;
    if required <= MAX_RETAINED_INPUT {
        let retained = INPUT_BUFFER.try_with(|cell| {
            cell.try_borrow_mut().ok().map(|mut buffer| {
                prepare_input(&mut buffer, text, required);
                f(&buffer[..required])
            })
        });
        if let Ok(Some(result)) = retained {
            return result;
        }
    }

    let mut buffer = Vec::with_capacity(required);
    prepare_input(&mut buffer, text, required);
    f(&buffer[..required])
}

fn prepare_input(buffer: &mut Vec<u8>, text: &str, required: usize) {
    buffer.clear();
    buffer.reserve_exact(required);
    buffer.extend_from_slice(text.as_bytes());
    buffer.resize(required, 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn padding_is_overwritten_when_buffer_shrinks() {
        let long = "x".repeat(256);
        let long_ptr = with_padded_input(&long, |input| {
            assert_eq!(input.len(), long.len() + ZERO_PADDING);
            assert!(input[..long.len()].iter().all(|&b| b == b'x'));
            assert!(input[long.len()..].iter().all(|&b| b == 0));
            input.as_ptr() as usize
        });
        let short = "abc";
        let short_ptr = with_padded_input(short, |input| {
            assert_eq!(input, b"abc\0\0\0\0\0\0\0\0".as_slice());
            input.as_ptr() as usize
        });
        assert_eq!(short_ptr, long_ptr);
    }

    #[test]
    fn buffer_reuse_is_bounded() {
        let small = "a".repeat(64);
        let small_ptr = with_padded_input(&small, |input| {
            assert_eq!(input.len(), small.len() + ZERO_PADDING);
            assert_eq!(&input[..small.len()], small.as_bytes());
            assert_eq!(&input[small.len()..], &[0; ZERO_PADDING]);
            input.as_ptr() as usize
        });
        let small_capacity = INPUT_BUFFER.with(|cell| cell.borrow().capacity());
        assert!(small_capacity >= small.len() + ZERO_PADDING);

        // An input whose padded size exceeds the limit uses a temporary
        // allocation and leaves the retained buffer untouched.
        let huge_len = MAX_RETAINED_INPUT - ZERO_PADDING + 1;
        let huge = "b".repeat(huge_len);
        let huge_ptr = with_padded_input(&huge, |input| {
            assert_eq!(input.len(), huge_len + ZERO_PADDING);
            assert_eq!(&input[huge_len..], &[0; ZERO_PADDING]);
            input.as_ptr() as usize
        });
        assert_ne!(huge_ptr, small_ptr);
        assert_eq!(
            INPUT_BUFFER.with(|cell| cell.borrow().capacity()),
            small_capacity
        );
        let small_again = with_padded_input(&small, |input| {
            assert_eq!(&input[small.len()..], &[0; ZERO_PADDING]);
            input.as_ptr() as usize
        });
        assert_eq!(small_again, small_ptr);

        // The exact limit is still retained and reused.
        let at_limit_len = MAX_RETAINED_INPUT - ZERO_PADDING;
        let at_limit = "c".repeat(at_limit_len);
        let at_limit_ptr = with_padded_input(&at_limit, |input| {
            assert_eq!(input.len(), MAX_RETAINED_INPUT);
            assert_eq!(&input[at_limit_len..], &[0; ZERO_PADDING]);
            input.as_ptr() as usize
        });
        assert_ne!(at_limit_ptr, small_ptr);
        let limit_capacity = INPUT_BUFFER.with(|cell| cell.borrow().capacity());
        assert!(limit_capacity >= MAX_RETAINED_INPUT);
        let at_limit_again = with_padded_input(&at_limit, |input| input.as_ptr() as usize);
        assert_eq!(at_limit_again, at_limit_ptr);

        // One byte over the limit is temporary again.
        let over_len = MAX_RETAINED_INPUT - ZERO_PADDING + 1;
        let over = "d".repeat(over_len);
        let over_ptr = with_padded_input(&over, |input| {
            assert_eq!(input.len(), over_len + ZERO_PADDING);
            assert_eq!(&input[over_len..], &[0; ZERO_PADDING]);
            input.as_ptr() as usize
        });
        assert_ne!(over_ptr, at_limit_ptr);
        assert_eq!(
            INPUT_BUFFER.with(|cell| cell.borrow().capacity()),
            limit_capacity
        );
        let at_limit_after = with_padded_input(&at_limit, |input| input.as_ptr() as usize);
        assert_eq!(at_limit_after, at_limit_ptr);
    }

    #[test]
    fn nested_calls_use_a_temporary_buffer() {
        let outer = "outer";
        let inner = "inner";
        with_padded_input(outer, |outer_input| {
            assert_eq!(&outer_input[..outer.len()], outer.as_bytes());
            let inner_result = with_padded_input(inner, |inner_input| {
                assert_eq!(inner_input, b"inner\0\0\0\0\0\0\0\0".as_slice());
                42
            });
            assert_eq!(inner_result, 42);
            assert_eq!(
                outer_input,
                b"outer\0\0\0\0\0\0\0\0".as_slice(),
                "nested call modified the outer buffer"
            );
        });
    }
}
