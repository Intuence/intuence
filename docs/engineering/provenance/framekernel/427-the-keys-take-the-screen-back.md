# TASKS item 427: the three keys take the screen back whoever has the keyboard

- **Files:** `framekernel/src/keyboard/screen.rs`, new: the record of the screen's loan; `framekernel/src/handover.rs`, new: the
  order of the hand-over; `framekernel/src/picture.rs`, new: what the alpha's picture came to; `framekernel/src/keyboard.rs`:
  `escape`, `filter_delete`, `begin_loan`, `is_escaped`, `begin_screen`, `give_screen`, `end_screen`, `program_ended` and
  `cause_of`; `framekernel/src/display.rs`: `lend_display`, `HandOver`, `bring_back` and `NotLent`; `framekernel/src/kbd.rs`:
  `serve`, `lend_keyboard`, `begin_screen`, `give_screen`, `end_screen`, `is_escaped`, `tell_of_end`, `what_ended`,
  `wait_for_lines`, `withhold` and `quiet`; `framekernel/src/process.rs`: `thread_ended`, `start_failed`, `close_out` and
  `tell_of_end`; `framekernel/src/keyboard_proof.rs` and `framekernel/src/keyboard_proof/typed.rs`: the boot's three new steps;
  `framekernel/src/frame_proof.rs` and `framekernel/src/alpha_page.rs`: the picture that was taken back;
  `framekernel/src/lib.rs`: the modules' declarations; `framekernel/src/bootproof.rs`: one test's assertion; and the host tests
  of all of them
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-25, from ADR-0022's Amendment 2 and its own plan of
  2026-12-23
- **Applicable specifications:** none beyond those of the code that it changes
- **Architecture decision:** ADR-0022's Amendment 2 (I2, I4, KB1, KB2 and KB13), and its dated note of this item
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the Chief Security Architect session, an AI session, answered the design before it was built, 2026-12-23. The
  coordinating session, an AI session, read the whole draft, the planted faults and the turn's script before the run, 2026-12-25. No
  person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests, twelve of them new, one of which runs only by its name; thirty-two planted faults that
  they refuse; the Loom model in `intuence-sync`'s entry; and `cargo xtask boot-typed-keys` with three new steps. The narrative says
  what each shows
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**The record.** The keyboard's core knows each loan of the screen, from the moment the screen leaves the console until the loan is
over: its number, its process, whether the process has been given the screen yet, and what ended it first. That is one of four: the
three keys, the program's own end, the program's closing of its handle, or the kernel. The first one stays. So the keys end a loan of
the screen whoever has the keyboard, also while the screen is still being handed over.

**One hold of the lock** takes the record out, ends the keyboard's loan and sets the process's flag if the keys came first. At every
moment either the record or the flag says that the keys ended a loan of this process. The screen's lender asks both in one hold.

**The hand-over** has nine steps in an order of its own file, without anything of the machine in it. The kernel, the host tests and
the Loom model give it their own steps and run the same order. Its last question comes after the loan can be taken back: keys that
come before the answer end the loan through the lender, and keys that come after it through the keyboard's thread.

**The keyboard's lender** asks for the screen in the section in which its loan begins. Before, it asked earlier, and the screen could
have been taken back in between. No caller reached that moment. This is the part of TASKS item 316 that the security register has as
SF-26.

**A program's end** is told to the core where its last thread is counted out, with interrupts off. `Process::close_out` takes a token
for it, so no way to end a program can leave it out.

**The alpha's picture** has an answer more, "taken back", and it is no fault. `picture.rs` gives it only if everything beside the
keys is what they make of a correct program.

**The host tests.**
- **Of the record:** two tests, each in every order. In one, the keys come with a program that reads, may give the screen back, ends and
  is reaped. In the other, they come with the keyboard's lender and a program that closes both handles.
- **Of the hand-over:** every order of its nine steps with the keys and each other way that a loan can end, one at a time, on the real
  core and the real word of `lending.rs`. A longer run puts the keys, the kernel's taking back and the program's end together. It is not
  part of the ordinary run; it was run once, by its name.
- **Of the picture:** every combination of what can be seen. And the page changes only in the picture's own row.

**The planted faults:** sixteen in the record and in what the core does with it, three in the questions of the keyboard's lender,
eight in the hand-over, three in the picture's judge, one in the page and one in the order of the boot's checks.

**The boot** types the three keys at three more moments: when a program has closed its keyboard, kept the screen and drawn on it once
more, when a program has been lent the screen and not yet the keyboard, and after a program ended by a fault of its own. The last one
must stay a failure. The launch whose program draws has a limit of its own, with one mapping, in the typed build alone; every other
launch may map nothing. A key that comes between two steps of a lender isn't typed there: QEMU can't be told to do that.
