//! Fuzz target `ps2` (TASKS item 307; ADR-0022 KB11): a keyboard's bytes through the kernel's scan code decoder, and through the interrupt's step into the keyboard's core with the secure attention key (`harness/src/ps2.rs`).
#![no_main]

libfuzzer_sys::fuzz_target!(init: intuence_fuzz_harness::require_overflow_checks(), |data: &[u8]| {
    intuence_fuzz_harness::ps2::exercise(data);
});
