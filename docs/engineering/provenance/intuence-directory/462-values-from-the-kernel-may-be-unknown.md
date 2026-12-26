# TASKS item 462: the directory's copy of the kernel's structs can hold a value without a name

- **Files:** `src/system_kernel/types.rs` and `src/vidl_rt.rs`, both written by `vidl`
- **Authoring agent or contributor:** the coordinating session (Claude Opus 5.6), 2026-12-26, by `cargo xtask regenerate`
- **Applicable specifications:** `docs/spec/VIDL.md` §4.2 and §11, changed with it
- **Architecture decision:** owner item 583; the Founder session's rulings of 2026-12-26 under owner items 440 and 615
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** unchanged for the generated files; the generator's change is in `vidl`'s entry. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** `vidl`'s host tests; this crate's own tests as before
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

This crate has a program's copy of `system.kernel`'s types. In the structs that the kernel writes, an enum is now `Reported` and a bits
is `ReportedBits`, as `vidl`'s entry says. The directory service itself reads none of these fields, so nothing in it changed.
