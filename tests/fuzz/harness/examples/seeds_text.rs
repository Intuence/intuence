//! Writes the committed seeds of the target `text_engine` (TASKS item 441), from fixed texts, into
//! `<seeds>/text_engine/seed-NN`. Run by hand, from the repository's root:
//!
//! ```text
//! cargo run --locked --manifest-path tests/fuzz/Cargo.toml -p intuence-fuzz-harness --example seeds_text -- tests/fuzz/seeds
//! ```
//!
//! The harness's test `the_committed_seeds_are_current` (in `text.rs`) checks that what is
//! committed is what this writes.

use std::path::PathBuf;

fn main() -> std::io::Result<()> {
    let Some(root) = std::env::args_os().nth(1).map(PathBuf::from) else {
        eprintln!("usage: seeds_text <seeds directory>");
        std::process::exit(2);
    };
    let dir = root.join("text_engine");
    if dir.exists() {
        std::fs::remove_dir_all(&dir)?;
    }
    std::fs::create_dir_all(&dir)?;
    let seeds = intuence_fuzz_harness::text::seeds();
    for (n, seed) in seeds.iter().enumerate() {
        std::fs::write(dir.join(format!("seed-{n:02}")), seed)?;
    }
    println!("text_engine: {} seeds", seeds.len());
    Ok(())
}
