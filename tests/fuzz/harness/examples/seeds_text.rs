//! Writes the committed seeds of the targets `text_engine` (TASKS item 441), `text_lines` and
//! `keys_layout` (TASKS item 482), from fixed texts and keys, into `<seeds>/<target>/seed-NN`. Run
//! by hand, from the repository's root:
//!
//! ```text
//! cargo run --locked --manifest-path tests/fuzz/Cargo.toml -p intuence-fuzz-harness --example seeds_text -- tests/fuzz/seeds
//! ```
//!
//! The harness's tests `the_committed_seeds_are_current` (in `text.rs`, `lines.rs` and `keys.rs`)
//! check that what is committed is what this writes.

use intuence_fuzz_harness::{keys, lines, text};
use std::path::PathBuf;

fn main() -> std::io::Result<()> {
    let Some(root) = std::env::args_os().nth(1).map(PathBuf::from) else {
        eprintln!("usage: seeds_text <seeds directory>");
        std::process::exit(2);
    };
    for (target, seeds) in [
        ("text_engine", text::seeds()),
        ("text_lines", lines::seeds()),
        ("keys_layout", keys::seeds()),
    ] {
        let dir = root.join(target);
        if dir.exists() {
            std::fs::remove_dir_all(&dir)?;
        }
        std::fs::create_dir_all(&dir)?;
        for (n, seed) in seeds.iter().enumerate() {
            std::fs::write(dir.join(format!("seed-{n:02}")), seed)?;
        }
        println!("{target}: {} seeds", seeds.len());
    }
    Ok(())
}
