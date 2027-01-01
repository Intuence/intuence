//! The control of `ps2` (TASKS item 307; ADR-0022 KB11, C289-3): the same target with a planted fault in
//! its second reading of the bytes, behind two right bytes of Pause, which the fuzzer must reach within
//! `cargo xtask fuzz`'s limit (`harness/src/ps2.rs`, `exercise_planted`).
#![no_main]

libfuzzer_sys::fuzz_target!(init: intuence_fuzz_harness::require_overflow_checks(), |data: &[u8]| {
    intuence_fuzz_harness::ps2::exercise_planted(data);
});
