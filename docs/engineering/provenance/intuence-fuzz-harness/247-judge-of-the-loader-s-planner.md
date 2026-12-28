# TASKS item 247: the harness for the Loader Service's planner

- **Files:** `src/vnbf/program.rs` and `examples/seeds_programs.rs`, new; `src/vnbf.rs` (the module), `src/lib.rs` (its lines in the head), `src/devices.rs` (the example's name in two messages) and `Cargo.toml`.
- **Authoring agent or contributor:** a Claude Code session (Claude Opus 5.6), 2026-12-26.
- **Applicable specifications:** those that `intuence-loader-plan`'s entry of TASKS item 247 lists.
- **Architecture decision:** ADR-0005 Amendment 13; coverage-guided fuzzing is TASKS item 144's (owner item 359).
- **Source dependencies:** `intuence-loader-outcome` and `intuence-loader-plan` are added.
- **Toolchain requirements:** unchanged.
- **Code review:** the coordinating session's, one AI review, by reading: the judge, the writer of programs, the example and the planted faults. No person has reviewed it.
- **Licensing status:** unchanged.
- **Test evidence:** one turn on a Mac, 2026-12-27, 01:29Z to 01:33Z: the harness's 153 host tests passed, five new ones among them, and the 7 planted faults were caught.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

An input is one of two things: choices for the harness's own writer of programs, or import slots with any bytes as the file. The planner always gets the file's own digest, since any other is refused before anything is read.

**The judge** parses the file a second time and works out every page of the program from the segments, the relocations and the import slots, and holds the planner's parts and places against that. It reads the relocations with the same reader as the planner, `vnbf_format::read_relocs`, which the target `vnbf_image` judges.

**The writer** makes whole programs, many of which the planner takes, and breaks a rule now and then. Its choices can run out, and then `arbitrary` answers a question about odds with yes. So each break is asked for as the rare no.

**The seeds** are written by the example `seeds_programs`: four programs, each once as its file and once as the choices that wrote it. A harness that makes no seeds turns its own test red, so that a later change can't bring back an empty one unseen: `every_seed_is_a_program_that_is_taken` asks for eight.

**What ran** in that turn, with Rust 1.100.1:

- All 153 of the harness's tests passed.
- **The judge** caught three faults of the planner by its own words: the rest of the last page keeps what it held, an import gets the program's base, and a round of the service's own costs one unit.
- **The harness itself** had four faults planted, and each turned the test red that was named for it beforehand: three breaks asked for as the rare yes, and an example that makes no seeds.
- **The writer:** of 300 programs that it wrote, from the same choices in each run, the planner took 104.
