// C interface for the CLD2 detector used by the Rust wrapper.
//
// The CLD2 sources are compiled as a static C++ library; this shim exposes a
// flat C ABI and keeps all C++ containers on the native side.

#include <cstddef>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <vector>

#include "compact_lang_det.h"
#include "encodings.h"
#include "lang_script.h"

namespace {

constexpr int kCodeSize = 32;

void write_language_code(char* out, CLD2::Language language) {
  std::memset(out, 0, kCodeSize);
  const char* code = CLD2::LanguageCode(language);
  if (code != nullptr) {
    std::strncpy(out, code, kCodeSize - 1);
  }
}

}  // namespace

extern "C" int redup_cld2_detect(
    const char* utf8,
    int len,
    int is_plain_text,
    const char* content_language_hint,
    const char* tld_hint,
    int encoding_hint,
    int language_hint,
    int flags,
    int collect_chunks,
    char* codes_out,
    int* percents_out,
    double* scores_out,
    int* language_ids_out,
    void** chunks_out,
    int* chunk_count_out,
    int* text_bytes_out,
    int* reliable_out,
    int* valid_prefix_out) {
  *chunks_out = nullptr;
  *chunk_count_out = 0;
  *text_bytes_out = 0;
  *reliable_out = 0;
  *valid_prefix_out = 0;
  for (int i = 0; i < 3; ++i) {
    write_language_code(codes_out + i * kCodeSize, CLD2::UNKNOWN_LANGUAGE);
    percents_out[i] = 0;
    scores_out[i] = 0.0;
    language_ids_out[i] = static_cast<int>(CLD2::UNKNOWN_LANGUAGE);
  }

  CLD2::CLDHints hints;
  hints.content_language_hint = content_language_hint;
  hints.tld_hint = tld_hint;
  hints.encoding_hint = encoding_hint;
  hints.language_hint = static_cast<CLD2::Language>(language_hint);

  CLD2::Language language3[3] = {
      CLD2::UNKNOWN_LANGUAGE, CLD2::UNKNOWN_LANGUAGE, CLD2::UNKNOWN_LANGUAGE};
  int percent3[3] = {0, 0, 0};
  double score3[3] = {0.0, 0.0, 0.0};
  int text_bytes = 0;
  bool is_reliable = false;
  int valid_prefix_bytes = 0;
  CLD2::ResultChunkVector chunk_vector;

  // The wrapper passes a zero-padded copy of the input buffer; every CLD2
  // stage below (including in-place squeezing and recursive summary passes)
  // uses this same buffer and original length.
  CLD2::ExtDetectLanguageSummaryCheckUTF8(
      utf8,
      len,
      is_plain_text != 0,
      &hints,
      flags,
      language3,
      percent3,
      score3,
      collect_chunks != 0 ? &chunk_vector : nullptr,
      &text_bytes,
      &is_reliable,
      &valid_prefix_bytes);

  *text_bytes_out = text_bytes;
  *reliable_out = is_reliable ? 1 : 0;
  *valid_prefix_out = valid_prefix_bytes;

  // Do not expose partially initialized results for rejected input.
  if (valid_prefix_bytes < len) {
    return 0;
  }

  for (int i = 0; i < 3; ++i) {
    write_language_code(codes_out + i * kCodeSize, language3[i]);
    percents_out[i] = percent3[i];
    scores_out[i] = score3[i];
    language_ids_out[i] = static_cast<int>(language3[i]);
  }

  if (collect_chunks != 0) {
    const std::size_t count = chunk_vector.size();
    if (count > 0) {
      CLD2::ResultChunk* out = static_cast<CLD2::ResultChunk*>(
          std::malloc(sizeof(CLD2::ResultChunk) * count));
      if (out == nullptr) {
        return -1;
      }
      std::memcpy(out, chunk_vector.data(),
                  sizeof(CLD2::ResultChunk) * count);
      *chunks_out = out;
      *chunk_count_out = static_cast<int>(count);
    }
  }
  return 0;
}

extern "C" void redup_cld2_free_chunks(void* chunks) {
  std::free(chunks);
}

extern "C" void redup_cld2_language_code(int language_id, char* out) {
  write_language_code(out, static_cast<CLD2::Language>(language_id));
}
