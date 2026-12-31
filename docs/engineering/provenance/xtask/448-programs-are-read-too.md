# TASKS item 448: the no-panic check reads the programs that the kernels carry

- **Files:** `src/program_panics.rs` (new): the check, its rules and its tests; `src/instances.rs`: the call, and `folders`,
  which `libraries` was split into
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-23, from its own plan of the same day
- **Applicable specifications:** none. The readers of ELF and of the listing are TASKS item 337's
- **Architecture decision:** the Founder session accepted the plan on 2026-12-23 (owner items 440 and 615). It set that a
  program's own places are refused unless the program is on a closed list, that a name comes on that list only by its word,
  and that a name which is there for nothing is refused
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read both files as lane A wrote them. What that session added on
  2026-12-30, by the narrative's last part, has had no review by another one yet. No person has reviewed any of it
- **Licensing status:** unchanged
- **Test evidence:** ten host tests, nine of them on fixed bytes and lines. On the six programs of 2026-12-23 the check found
  just the 18 places that had been read by hand from the ELF files before it existed. TASKS item 448's entry lists the runs
  and the controls
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**The gap.** The check of each library's own object can't see code that is compiled only where it is used: generic code,
`Debug` code that the compiler derives, small functions that the compiler hands on, and what a caller's closure does inside a
library's function. TASKS item 337 closed that for the kernel and the loader, whose finished images it reads. Nobody read a
program's.

**The rule is turned round.** In a kernel a place in `core` counts for the crate whose function holds the call. In a program
that says little, since the compiler folds most of it into `main`. So here only a place in the program's own source folder is
its own, and every other one is refused. No list of libraries is needed, and the runtime is covered with them.

**It fails closed.** A call whose place can't be read is refused. So is a place in the image that no call was found for, and a
function of `core`'s panic code that nothing was found to call. Without the last one, an image whose relocations are written
in another form would show no place, and would pass.

**The counted programs.** Five programs have places of their own, which are counted and printed: three boot proofs and the
SDK's two examples. Every other program may have none.

**Two programs more, on 2026-12-30.** Since TASKS item 247 the kernels carry the Loader Service, and the boot medium has
`file-program`, which that service starts. The service is one of the programs that a kernel's build names, so the check read it
at once. It has no place of its own that can panic. `file-program` stands apart in the build, so `images` names it beside the
others now, and a host test asks that both are read for each kernel. The check found two places in it, and both are mended in
its source. The list of counted programs has the same five names as before.
