//! The control of `font` (TASKS item 442): the same target with a planted failure behind a kerning
//! rule, which the fuzzer must reach within `cargo xtask fuzz`'s limit (`harness/src/font.rs`,
//! `raw_planted`).
#![no_main]

libfuzzer_sys::fuzz_target!(init: intuence_fuzz_harness::require_overflow_checks(), |data: &[u8]| {
    intuence_fuzz_harness::font::raw_planted(data);
});
