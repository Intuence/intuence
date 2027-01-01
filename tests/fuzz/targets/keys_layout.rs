//! Fuzz target `keys_layout` (ADR-0024 X4; TASKS item 482): any keys into a keyboard layout, and what
//! they type into a text field (`harness/src/keys.rs`).
#![no_main]

libfuzzer_sys::fuzz_target!(init: intuence_fuzz_harness::require_overflow_checks(), |data: &[u8]| {
    intuence_fuzz_harness::keys::raw(data);
});
