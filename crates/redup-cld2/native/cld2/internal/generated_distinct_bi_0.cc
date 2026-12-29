// Copyright 2013 Google Inc. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
// Modified for distribution: non-code comments removed; table data and code unchanged.
#include "cld2tablesummary.h"
namespace CLD2 {
static const uint32 kDistinctBiTableBuildDate = 20130101;
static const uint32 kDistinctBiTableSize = 1;
static const uint32 kDistinctBiTableKeyMask = 0xffffffff;
static const char* const kDistinctBiTableRecognizedLangScripts = "";
static const IndirectProbBucket4 kDistinctBiTable[kDistinctBiTableSize] = {
  { {0x00000000,0x00000000,0x00000000,0x00000000}},
};
static const uint32 kDistinctBiTableSizeOne = 1;
extern const uint32 kDistinctBiTableIndSize = 1;
static const uint32 kDistinctBiTableInd[kDistinctBiTableIndSize] = {
  0x00000000, };
extern const CLD2TableSummary kDistinctBiTable_obj = {
  kDistinctBiTable,
  kDistinctBiTableInd,
  kDistinctBiTableSizeOne,
  kDistinctBiTableSize,
  kDistinctBiTableKeyMask,
  kDistinctBiTableBuildDate,
  kDistinctBiTableRecognizedLangScripts,
};
}
