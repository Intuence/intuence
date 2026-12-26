# TASKS item 462: the kernel's own copy of the types keeps its closed fields

- **Files:** `src/system_kernel/types.rs` and `src/vidl_rt.rs`, both written by `vidl`
- **Authoring agent or contributor:** the coordinating session (Claude Opus 5.6), 2026-12-26, by `cargo xtask regenerate`
- **Applicable specifications:** `docs/spec/VIDL.md` §4.2 and §11, changed with it
- **Architecture decision:** owner item 583; the Founder session's rulings of 2026-12-26 under owner items 440 and 615
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** unchanged for the generated files; the generator's change is in `vidl`'s entry. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** `the_server_side_is_the_same_code_without_the_client_or_the_shims` and
  `what_the_kernels_types_write_a_programs_types_read_as_known`, both in `vidl`; `the_object_types_are_the_same` here
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The generator now gives a program's client a type for a value that the definition doesn't name. This crate is the kernel's side, and
its structs keep the closed types: the kernel writes only values with a name, and reads none of these structs.

So nothing here changes but comments. The types of a value without a name, `Reported` and `ReportedBits`, are in a program's crate
alone.
