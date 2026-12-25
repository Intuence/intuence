//! Fuzz target `text_engine` (TASKS item 441): `intuence-typography`'s six calls on any bytes, at any place (`harness/src/text.rs`).
#![no_main]

libfuzzer_sys::fuzz_target!(init: intuence_fuzz_harness::require_overflow_checks(), |data: &[u8]| {
    intuence_fuzz_harness::text::exercise(data);
});
