//! Fuzz target `text_lines` (ADR-0024 X4; TASKS item 482): any bytes as a text, laid out in lines and
//! drawn in the release's font (`harness/src/lines.rs`).
#![no_main]

libfuzzer_sys::fuzz_target!(init: intuence_fuzz_harness::require_overflow_checks(), |data: &[u8]| {
    intuence_fuzz_harness::lines::raw(data);
});
