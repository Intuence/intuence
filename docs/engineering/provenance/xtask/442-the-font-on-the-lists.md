# TASKS item 442: the font's reader and the filler join xtask's lists

- **Files:** `src/main.rs`: `intuence-font` and `intuence-outline` in `FREESTANDING_LIBS`. `src/kani.rs`: their two proof
  files, each with a job of its own, three controls, and the jobs' list in one test. `src/fuzz.rs`: the targets `font`, with
  its control `font_finds`, and `outline`; one line of its head. `src/fuzz/audit.rs`: one line of its head. Since
  2026-12-31, `src/signer_profiles/tests.rs`: two names in one test's list
- **Authoring agent or contributor:** the coordinating session (Claude Opus 5.6), 2026-12-24. The R&D Lead session sent the
  proofs, their controls with the words that each must fail with, and the largest inputs of the fuzz targets
- **Applicable specifications:** none
- **Architecture decision:** ADR-0024 T4 and T9; one CI job for each crate with proofs is the rule since TASKS item 143
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** on the development Mac, 2026-12-24, through the project's own commands: `cargo xtask kani` for each of
  the two jobs verified the three proofs with their 12 covers and caught the three controls. `cargo xtask fuzz` ran `font`
  and `outline` for 30 s each, 193,189 and 89,441 inputs, and found nothing; `font_finds` was found, and `font` passed the
  input that it was found by. `cargo xtask kani-gate` and the host tests of `kani.rs` and `fuzz.rs` passed
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**Two libraries.** A program will link both, so `cargo xtask check` treats them as it treats `intuence-keys`: their tests on
the host, Clippy for the host and for both freestanding targets, and the no-panic check on each library's own object file.
That check doesn't see a short function that the compiler hands on to whoever calls it (TASKS item 448).

**Three proofs.** They are small: each took under 4 seconds on the development Mac, its build included. They still get two jobs
in CI, since a job lies within one package. Each proof has one control, a change of one line that makes it fail with the
words named for it.

**What the first run through that command found.** The proofs passed, and it refused them all the same: none showed by a
cover that its cases can happen, one line had a warning, and both files lacked the line that forbids unsafe code. The R&D
Lead session mended all three in the two files. Its own turns had run `cargo kani` directly, which asks for none of them.

**One name in `intuence-outline`** changed as well. The gate on product names took the private field `origin` of `Scale`,
where the code reads its `x` and `y`, for an old module's name. It is `zero` now, and no behaviour changed.

**Two fuzz targets.** `font` takes any bytes as a font, opens it, and sets and draws letters from it. Its control has a failure
planted behind a kerning rule, which the fuzzer has to reach from the same seeds. `outline` takes any lines and curves and has no
control of its own. As in every job of that kind, `smoke_finds` runs first.

**One line of the coverage measurement's own file** counts `made-fonts`, the crate that writes the made-up fonts. The owner
added it by running a small program (owner item 631). It stands in a commit of its own, directly before this item's first.
Between those two commits the gate on that list is red, since the crate isn't there yet.

**Two steps in `cargo xtask check` for `made-fonts`,** its Clippy and its tests. The gate on that list also asks that `check`
itself tests each crate that is counted. That function is closed to every session, so the owner added the two steps by
running a second small program on 2026-12-24 (owner item 633). The commit is `5834fbdb`, twelve new lines, and it's merged
here as it is. Its message says "packages", and it covers `made-fonts` alone. A loop over an open list was tried first, and
the gate on the coverage list refused it. So the next host tool needs two steps of its own.

**Two names more in the list of build settings** (2026-12-31, with the release's font). The workspace's manifest builds the
two libraries with `opt-level = 2` for tests. The gate that holds how the host signer is compiled reads every such table, and
its test `the_repositorys_files_pass` names them all, letter for letter. So it went red in the whole check, and it names the
two now. Nothing that the gate asks for has changed. Neither library is one that the signer uses, and in the red run the same
test had asked the gate about this manifest first, which found nothing wrong.
