//! Fuzz target `font` (ADR-0024 X4; TASKS item 442): any bytes as a font, opened, set and drawn
//! (`harness/src/font.rs`).
#![no_main]

libfuzzer_sys::fuzz_target!(init: intuence_fuzz_harness::require_overflow_checks(), |data: &[u8]| {
    intuence_fuzz_harness::font::raw(data);
});
