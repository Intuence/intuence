# TASKS item 444: five changes for the first typing program

- **Files:** `src/field.rs`, `src/layer.rs`, `src/lib.rs`, `src/look.rs`, `src/probe.rs`, `src/window.rs`, `src/tests.rs`
  and `src/tests/engines.rs`
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6, 2026-12-23
- **Applicable specifications:** none from outside
- **Architecture decision:** ADR-0024 T10, and T12 with its two additions of 2026-12-23
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it. The coordinating session, an AI session: read the changes before their
  first run, 2026-12-23, and the join with `main` before its run, 2026-12-24
- **Licensing status:** unchanged
- **Test evidence:** two turns on a Mac. The first, 2026-12-23, 23:36Z to 23:47Z, was on the changes alone. 38 host tests
  passed, three of them new, and so did the 3 examples in the documentation. All 50 planted faults were caught, each by the
  tests named for it beforehand: the 41 of the first entry, and 9 for these changes. Clippy passed on the host and for
  `x86_64-unknown-none`, with warnings as errors. The same turn read the compiled library. It holds the 15 names of
  TASKS item 445 and `Window::bytes`, and outside it calls only what the first entry names. The second turn, 2026-12-24,
  15:50Z to 16:02Z, was on the code as it lands, joined with the text engine's signs for hidden characters. All 40 host tests, the
  5 examples and Clippy, twice as before, passed. All 51 planted faults for this crate were caught, each by the tests named
  for it beforehand. The compiled library held all 16 names, and called nothing outside that it hadn't called before
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

1. **A status label chooses from five texts,** and not from four: the program needs five.
2. **A layer says whether more came together with the last event** (`Layer::more`). A program draws once it is false, so
   many keys give one picture. Someone who types faster than the program draws doesn't wait longer and longer.
3. **A layer has a clock** (`Layer::now`), on which the times of the events are. The program needs to know when a line was
   first on the screen.
4. **A low picture, below 480 units, has half the space** at its edges and between the rows.
5. **A window says how many bytes a field's words have** (`Window::bytes`). The program needs to know whether the page is
   empty or full.

The probe calls `Window::bytes` as well, and its small text engine is public now, under a name that the documentation
doesn't show. The rules' own probe borrows it.

**One change that no test can see:** a field that draws several lines now checks once, and not once for each line, that its
bytes are characters. The picture is the same.

One test more counts how often a field asks the text engine about a place. With twice as many accents, one key may cost
twice the work, and not four times.

**The join with `main` on 2026-12-24.** Both sides had changed how a field asks for its words. It asks once, as here, and
says that they are typed in lines, as `main` does. The test that names every public type knows two more now: the space
around the controls, and the probe's small text engine. Neither can tell anything of what somebody typed.
