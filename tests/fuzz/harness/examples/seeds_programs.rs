//! Writes the committed seeds of the target `loader_plan` (TASKS item 247), from fixed programs, into
//! `<seeds>/loader_plan/seed-NN`. Run by hand, from the repository's root:
//!
//! ```text
//! cargo run --locked --manifest-path tests/fuzz/Cargo.toml -p intuence-fuzz-harness --example seeds_programs -- tests/fuzz/seeds
//! ```
//!
//! The harness's test `the_committed_seeds_are_current` (in `vnbf/program.rs`) checks that what is
//! committed is what this writes.

use std::path::PathBuf;

fn main() -> std::io::Result<()> {
    let Some(root) = std::env::args_os().nth(1).map(PathBuf::from) else {
        eprintln!("usage: seeds_programs <seeds directory>");
        std::process::exit(2);
    };
    let dir = root.join("loader_plan");
    if dir.exists() {
        std::fs::remove_dir_all(&dir)?;
    }
    std::fs::create_dir_all(&dir)?;
    let seeds = intuence_fuzz_harness::vnbf::program::seeds();
    for (n, seed) in seeds.iter().enumerate() {
        std::fs::write(dir.join(format!("seed-{n:02}")), seed)?;
    }
    println!("loader_plan: {} seeds", seeds.len());
    Ok(())
}
