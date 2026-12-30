//! Allocation regression test for the scratch-based lemmatization API.
//!
//! A wrapping global allocator counts heap allocations on the current thread:
//! after warming up a [`LemmaScratch`], the scratch-based methods must not
//! allocate.

#![allow(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use redup_turglem::{EnglishUtf8, LemmaScratch, Lemmatizer};
use support::english_fixture;

thread_local! {
    static ALLOCATION_COUNT: Cell<usize> = const { Cell::new(0) };
}

fn record_allocation() {
    let _ = ALLOCATION_COUNT.try_with(|count| count.set(count.get() + 1));
}

struct CountingAllocator;

unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record_allocation();
        // SAFETY: delegates to the system allocator with the same layout.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        record_allocation();
        // SAFETY: delegates to the system allocator with the same layout.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        record_allocation();
        // SAFETY: delegates to the system allocator with the same arguments.
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: delegates to the system allocator with the same arguments.
        unsafe { System.dealloc(ptr, layout) };
    }
}

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

fn allocations() -> usize {
    ALLOCATION_COUNT.with(Cell::get)
}

fn reset_allocations() {
    ALLOCATION_COUNT.with(|count| count.set(0));
}

fn exercise(lemmatizer: &Lemmatizer, scratch: &mut LemmaScratch, words: &[&str]) {
    for &word in words {
        for lemma in lemmatizer.lemmatize_into::<EnglishUtf8>(word, scratch) {
            std::hint::black_box((lemma.normal_form.len(), lemma.grammem));
        }
        for lemma in lemmatizer.lemmatize_with_prediction_into::<EnglishUtf8>(word, false, scratch)
        {
            std::hint::black_box((lemma.normal_form.len(), lemma.paradigm));
        }
        if let Some(lemma) = lemmatizer.lemmatize_first_into::<EnglishUtf8>(word, scratch) {
            std::hint::black_box((lemma.normal_form.len(), lemma.form));
        }
        std::hint::black_box(lemmatizer.is_known_into::<EnglishUtf8>(word, scratch));
        if let Some(form) = lemmatizer.build_form_into::<EnglishUtf8>("cat", 0, 0, 1, scratch) {
            std::hint::black_box(form.len());
        }
    }
}

#[test]
fn scratch_api_does_not_allocate_after_warmup() {
    let fixture = english_fixture();
    let lemmatizer =
        Lemmatizer::from_bytes(&fixture.words, &fixture.prediction, &fixture.paradigms).unwrap();
    let words = [
        "cat", "Cats", "uncats", "bats", "scats", "dogs", "xyz", "cat1", "", "don't",
    ];
    let mut scratch = LemmaScratch::new();

    for _ in 0..3 {
        exercise(&lemmatizer, &mut scratch, &words);
    }

    reset_allocations();
    for _ in 0..1_000 {
        exercise(&lemmatizer, &mut scratch, &words);
    }
    let scratch_allocations = allocations();
    assert_eq!(
        scratch_allocations, 0,
        "scratch API performed {scratch_allocations} heap allocations after warm-up"
    );

    reset_allocations();
    let _ = std::hint::black_box(lemmatizer.lemmatize_first::<EnglishUtf8>("bats"));
    assert!(
        allocations() > 0,
        "allocation counter did not observe the allocating API"
    );
}
