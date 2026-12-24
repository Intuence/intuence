//! Fuzz target `outline` (TASKS item 442): any lines and curves, on any mask, with any room and any
//! count of steps (`harness/src/font.rs`).
#![no_main]

libfuzzer_sys::fuzz_target!(init: intuence_fuzz_harness::require_overflow_checks(), |data: &[u8]| {
    intuence_fuzz_harness::font::outline(data);
});
