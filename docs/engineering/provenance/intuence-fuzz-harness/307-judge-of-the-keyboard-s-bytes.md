# TASKS item 307: the judges of the keyboard's bytes

- **Files:** `src/ps2.rs`, new. The line for it in `src/lib.rs` and the one in `examples/seeds_devices.rs` are the coordinating session's.
- **Authoring agent or contributor:** lane D, a Claude Code session (Claude Opus 5.6), 2026-12-31 and 2027-01-01.
- **Applicable specifications:** none read anew. Which bytes make one key is taken from ADR-0022's words.
- **Architecture decision:** ADR-0022 KB11, with I4, I5, KB5 and KB9 as its Amendment 2 has them; TASKS item 289's control C289-3.
- **Source dependencies:** unchanged. The kernel's library was the harness's already.
- **Toolchain requirements:** unchanged.
- **Code review:** the coordinating session, an AI session, read the whole of it, by reading alone, and ran none of it. The Chief Security Architect's session, an AI session, read the judges, both targets and the turn's log against ADR-0022 (I4 to I7, KB5, KB11 and Amendment 2) and against the kernel's decoder, step and core, on 2027-01-01. It read only, and ran none of it. It found that the first judge asks all that the ADR says of the decoder, but for which key a code names, and that the control is what KB11 asks for. It named four small points. All four were taken the same day, and it read the changed lines and the new turn's log as well. No person has reviewed it.
- **Licensing status:** unchanged.
- **Test evidence:** one turn on one Mac (macOS 27.3.1, Apple M1 Max, Rust 1.100.1), 2027-01-01, 03:00Z to 03:04Z, on this code, with the shared files' lines added to the copy
  - **The module's 8 tests passed,** and Clippy with `-D warnings` is clean for the harness and for both targets.
  - **Seven faults planted in the kernel's own files, one at a time, were each caught** within about a second, by the promise that was named
    beforehand.
  - **Three were caught by a committed seed itself:** a byte that breaks Pause off is swallowed (seed-03); the decoder stays behind `E0`
    after a byte that no table has (seed-02); Pause's three bytes give Num Lock (seed-02).
  - **Four needed a new input:** a lost byte clears the record of Control and Alt; a second release of a key that is no modifier reaches
    the program; an event's modifiers are those of every key down, and not of its own loan; a press keeps no place free for the releases.
  - **The fuzz run and its control** are in the entry of the targets.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

An input is what an i8042 controller gives, byte for byte. Only its first byte is the harness's: how many bytes come between two reads of
the program.

**The first judge** holds the kernel's decoder against a second reading of the same bytes, which knows where a key begins and ends and has no
table of keys. Whatever came before, a key must be read as a new decoder reads it alone. So "the next whole key is right after any broken
one" is asked after every byte. One key is known by its name: what `E1` begins is Pause.

**The second judge** takes the interrupt's own step into the keyboard's core, with the screen and the keyboard lent to a program. It keeps
its own record of the keys that are down, and asks that the secure attention key ends the loan when it has to, and for no other byte. In what
the program reads, one press has one release at most, an event's modifiers are those of its own loan's keys, and no key stays down once all
is read. That is the core's work and not the decoder's, which has no memory of keys.

**One case is left out by name,** as Amendment 2 accepts it: after a lone `E1`, Left Control's byte belongs to Pause, so Control, Alt and
Delete aren't seen the first time. They are the second time, and the judge asks for that.

**A failure's words hold nothing of the input.** Each of the 25 promises has a name, and a broken one ends the run with that name and the
number of the byte. One function says it, and takes nothing else. A test breaks each promise once and compares the whole words. In the
control's run the words of a planted fault stand before one promise alone, the one that it can break. So a fault of the kernel's own that
comes up there isn't taken for it, unless it breaks that promise too.

**What it doesn't show:** whether a code is given the right key. Both judges go by the kernel's own table, which the kernel's host tests hold
against Microsoft's page. Nor the lenders, the thread and the system call around the core: the boot proofs run those. Nor is the mark judged
that tells a program of events dropped before one (`dropped_before`): the core's own host tests ask for it, and no judge here looks at it.

Nor does the second judge come to every state: in it a program always has the screen and the keyboard. It doesn't ask what the keys do while
a program has the screen alone, while it is only being given it, or while nothing is lent; nor that the process they were taken from gets
neither back. The core's host tests hold those.
