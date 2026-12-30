//! Fuzz target `loader_plan` (TASKS item 247): which pages of a program go where, on written programs and on any bytes (`harness/src/vnbf/program.rs`).
#![no_main]

libfuzzer_sys::fuzz_target!(init: intuence_fuzz_harness::require_overflow_checks(), |data: &[u8]| {
    intuence_fuzz_harness::vnbf::program::exercise(data);
});
