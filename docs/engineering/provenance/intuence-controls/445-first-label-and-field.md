# TASKS item 445: the first label and text field, and the thin layer under them

- **Files:** new: `Cargo.toml`, `src/lib.rs`, `src/canvas.rs`, `src/engine.rs`, `src/events.rs`, `src/field.rs`,
  `src/layer.rs`, `src/look.rs`, `src/node.rs`, `src/own.rs`, `src/probe.rs`, `src/units.rs`, `src/window.rs`,
  `src/tests.rs` and `src/tests/engines.rs`
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6, 2026-12-23
- **Applicable specifications:** none from outside
- **Architecture decision:** ADR-0024 T5 to T10
- **Source dependencies:** `intuence-keys` and `intuence-rendering`
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it. The coordinating session, an AI session: read every file of the change before its
  first run, and each later difference before the run that tested it, 2026-12-23
- **Licensing status:** MIT OR Apache-2.0
- **Test evidence:** one turn on a Mac, 2026-12-23, 21:12Z to 21:21Z. 35 host tests passed, and so did the 3 examples in
  the documentation, 2 of which must not compile. All 41 planted faults were caught, each by the tests named for it
  beforehand. Clippy passed on the host and for `x86_64-unknown-none`, with warnings as errors. The same turn read the
  compiled library. Outside of itself and the two crates above it calls `memcpy`, `memset`, `memcmp`,
  `Formatter::write_str` and `from_utf8`, and nothing that can stop a program. `cargo xtask check`'s no-panic check covers
  the crate from the commit that puts it on `xtask`'s list, together with the names that its probe must bring into the
  library
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The controls were written from ADR-0024 and from the plan for this item. No other system's controls or text fields were
read, and no screen, wording or measure of one was copied.

The colours, sizes and spaces in `src/look.rs` are first choices of the authoring session. Nobody has tried them with
people. The contrasts it names were worked out with the formula of WCAG 2.2.

The tests run on two made-up text engines, because the real one is TASKS item 441. So they say nothing yet about real
letters.

**What the no-panic check could not see, and why `src/probe.rs` is there.** `Window` and the field, which hold what was
typed, are generic over the text engine. The compiler makes their code only once a program brings an engine, so the
library's object file held none of it. The third turn of 2026-12-23 showed this: an index that can fail, planted in
`src/field.rs`, was invisible in the library's own object file, and a small crate that brought an engine named it. The
probe now brings such an engine inside the library, and in the fourth turn the library's own object file named the index.
The probe follows the one of `intuence-aml`, which has the same problem.

That the linker leaves the probe out of a program is expected and not shown yet. TASKS item 444 shows it on the typing
program's image.

**Two earlier turns' lessons.** In the first turn, one of the planted faults left a line undrawn after a word moved back into
it. The test named for it removed two letters and drew once, which hid the fault, and only a random test caught it. The test
now draws after each letter, and since then it has named the fault for both engines. After the second turn, `cargo xtask
check` refused the library, because the text for debugging was printed piece by piece. It is fixed words now. By reading,
five counts with a check for an overflow and one search were then found in the generic code, and replaced as well.

The random numbers of the tests come from Marsaglia's xorshift generator, written from general knowledge, with fixed
starts.
