//! The control of `keys_layout` (TASKS item 482): the same target with a planted failure behind a key
//! that waits, one that doesn't fit it, and a field without room for the two, which the fuzzer must
//! reach within `cargo xtask fuzz`'s limit (`harness/src/keys.rs`, `raw_planted`).
#![no_main]

libfuzzer_sys::fuzz_target!(init: intuence_fuzz_harness::require_overflow_checks(), |data: &[u8]| {
    intuence_fuzz_harness::keys::raw_planted(data);
});
