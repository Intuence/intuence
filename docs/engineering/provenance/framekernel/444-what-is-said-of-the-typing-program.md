# TASKS item 444: what the record and the last page say of the program that a person types into

- **Files:** `framekernel/src/alpha_page/typing_program.rs`: new, with `Became`, `End`, `Kind`, `Exception`, `Memory`, `Row` and
  `page_is_due`; `framekernel/src/freed.rs`: new, with `Counts`, `Held`, `Screen`, `Seen` and `judge`; `framekernel/src/settled.rs`:
  `is_beyond_waiting`; `framekernel/src/alpha_page.rs`: `write_last_with` and `write_late`, new, and `write_last`, `write_last_within`
  and `write_last_as`; `framekernel/src/lib.rs`: the module `freed`; `framekernel/src/alpha_page/tests.rs`
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-31, from its plan of 2026-12-30
- **Applicable specifications:** none
- **Architecture decision:** ADR-0021 Amendment 2, P5; TASKS item 444
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session (an AI session) read the change on 2026-12-31. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** 24 new host tests, and one older test that asks for more pages than before; 31 planted faults, each alone, each
  caught by the test that was named for it beforehand (2026-12-31); the whole `cargo xtask check` on the commit that lands, named in its
  pull request
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

This is the first part of TASKS item 444 in the kernel: types and texts. The place that starts the program, and uses them, has an entry of
its own (`444-the-package-starts-the-typing-program.md`).

**What became of the program** is one of nine lines, chosen by the cause that came first. None of them can hold an address, a register,
a fault's error code, the number of a refused call or the exit code, since the program chooses those and could put typed letters into
them. The type that writes the line has no place for one. The type that carries the exit code and the vector until they are judged
prints neither.

**Whether its memory is free again** has three answers. The kernel compares four counts: what the ready program held, and what came free
from right before its loans to after its end. "Not in time" is said only where more time could still settle it. Where something else is
wrong too, that wins, so a fault of the kernel's own never reads as a slow computer.

**The last page** has a row on the program only where there is something to report. Nobody draws the page before the
screen is back, and it waits a second at the most to hear how the program ended. It never waits for the count of the memory. A row that
comes later goes into the first empty row below the picture's, once, and moves no other row. `write_last` draws the same page as before
for its callers.

**What this does not show.** The host tests ask the functions alone. That the kernel gathers the right counts, at the right moments, and
writes the right line of these, is shown by starts, in [the entry of the part that starts the
program](444-the-package-starts-the-typing-program.md). For most lines the kernel or the program was changed for one start, on 2027-01-01.
Those were throwaway ones that never left the tests' folder, and the small program that would make such starts stay as tests is still owed.
All nine lines have come out of a kernel by now, but not each kind of fault and not each text on the memory. The same entry names the three
that haven't.
