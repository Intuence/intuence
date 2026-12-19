# TASKS item 381: the boot tests require the park drill's new words

- **Files:** `developer-tools/xtask/src/main.rs`: one marker line in the boot scenarios' expected kernel lines (line 1893 at `dc742d56`; lines 1893 and 1894 since `3816e781`, rustfmt's split)
- **Authoring agent or contributor:** lane A (Claude Opus 5.5), 2026-12-17
- **Applicable specifications:** none
- **Architecture decision:** ADR-0008 C7 and its dated note of 2026-12-17; TASKS item 381, the plan accepted under owner item 440 on 2026-12-17
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session and the Founder session read the plan and the evidence (owner item 441); no person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** C1, the old words planted back in the kernel, was refused by this marker in `cargo xtask boot-test` (2026-12-18); `boot-test` and two `boot-matrix` runs passed with it at `619e255d`, and `check`, `boot-test`, `package-test` and the quick gates at `3816e781`. TASKS item 381's entry has them. On Rust 1.100.1, after merging piece 2 at `8a9d4b8a`: the tables were regenerated from both kernels built by Rust 1.100.1, the comparison found only what the Founder session's rulings allow, and `cargo xtask check` passed (TASKS item 381's entry).
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

Every boot scenario with more than one processor requires the park drill's line. The marker now requires "; 10 ms after INIT, its count moved 0 in 1000 us: it stood still for 1000 us" in place of "… parked true". The line was read through the guard (1881 to 1895, its hash checked) and changed with the Edit tool on that line alone, with the coordinating session's leave. No other line of the file changed. `3816e781` then moved that line's `.into()` to a line of its own, as `cargo fmt --check` asked; the marker's text is the same. The Edit tool's check that its old text occurs once in the file was disclosed and accepted by the Founder session (TASKS item 354's list).
