//! The control of `text_lines` (TASKS item 482): the same target with a planted failure behind two ends
//! of lines and all three things that a line can hand over, which the fuzzer must reach within
//! `cargo xtask fuzz`'s limit (`harness/src/lines.rs`, `raw_planted`).
#![no_main]

libfuzzer_sys::fuzz_target!(init: intuence_fuzz_harness::require_overflow_checks(), |data: &[u8]| {
    intuence_fuzz_harness::lines::raw_planted(data);
});
