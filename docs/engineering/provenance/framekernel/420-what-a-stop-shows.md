# TASKS item 420: what a stop's report shows once a person may have typed

- **Files:** `framekernel/src/typed_text.rs`, new: the mark, and how a register and an address are printed from it on, with its host tests;
  `framekernel/src/console.rs`: `report_exception`; `framekernel/src/kernel.rs`: the backtrace in `report_panic`;
  `framekernel/src/keyboard_proof.rs`: `cases`, which asks the typed build first; `framekernel/src/keyboard_proof/typed.rs`: the choice
  before the cases and the three planted stops; `framekernel/src/keyboard/tests.rs`: two host tests of a full queue;
  `framekernel/src/lib.rs`: the new module
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-26
- **Applicable specifications:** none beyond those of the code that it changes
- **Architecture decision:** ADR-0021's Amendment 2, P6, and ADR-0004's Amendment 2, A6.2, for the windows and their offsets
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the change, 2026-12-26. The Chief Security Architect's
  session read both parts and the kernel source behind them (one AI review), 2026-12-26. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests, among them those of `typed_text.rs`, and `cargo xtask boot-typed-keys` with five boots, three
  of which stop as planted. The narrative says what each shows
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**The rule** is P6's. When the kernel stops for good, its report goes to the screen and to the serial line. Once a person may have typed
text into a program, that text must not go there with it. From then on the report leaves out RAX, RBX, RCX and RDX, whatever they hold.
It gives RIP, RSP and each address of a backtrace only where they lie in one of the kernel's three windows, as an offset, and says "not
shown" in place of any other number. The exception, its error code, RFLAGS, CS and a panic's own words stay.

**The mark** says that a person may have typed. It is set just before the loans of the screen and the keyboard, once in a boot, and
nothing clears it, since what was typed can still lie in memory after the loans.

**It takes effect in no shipped image yet.** Only the typed build sets the mark. The place in the kernel that starts a program for a
person to type into will set it, and that comes with the typing program (TASKS item 444). In the kernels that this change's turn `try-4`
built on 2026-12-26, the mark's name stands once in the typed kernel's symbols, and in neither the release image's nor the alpha's. The
instructions of those two were read in their listings that day and say the same: neither of the two functions that report a stop asks
about the mark. So P6 is built, and shown in the typed build, and no text calls it working until the typing program's place sets the mark
(TASKS item 444).

**Three boots stop as planted.** One kernel serves all the typed boots. Before every case, a program has the screen and the keyboard, and
the key that it reads chooses how the boot goes on. In three boots the kernel then runs into an undefined instruction of its own, with
eight letters in each of RAX, RBX and RCX and an address of the kernel's image in RDX:

- before any mark, while the program has both loans. The report shows all four values. This is the control: the search for them finds
  them where they are;
- with the mark set, while a second program has both loans;
- with the mark set, once the secure attention key has ended both loans, the console has the screen again and the keyboard's thread has
  written its line.

In the last two the report says "not shown" four times, and none of the four values stands in it in any form that the search knows. The
end of a report after the mark, from a real boot:

```
intuence-kernel: exception 6 (#UD invalid opcode) at rip image +0xe7a8b, error code 0x0
intuence-kernel: rsp direct map +0x1daf0830 rflags 0x10086 cs 0x8 rax not shown rbx not shown rcx not shown rdx not shown
```

The host tests of `cargo xtask` hold the real record of each of the three stops. All three come from one run of `boot-typed-keys` on
2026-12-26, in turn `try-4`, on the development Mac, in QEMU 11.2.0 with its software processor. The version is the one that QEMU's own
storage controller gives in the same command's log.

**A planted stop comes only once a line has said that its situation is there.** If a launch fails or a wait runs out, a line of its own
says so as a failure. No stop follows, and none of the ordinary cases either, since the mark may be set by then.

**Keys around a full queue.** Two host tests hold what TASKS item 429's rules say of a program's own keys when the queue has been full:
every sequence of seven steps on a queue of 4, and long bursts on a queue of 8 and on the kernel's own of 64. Every key that the program
got is its own, and the first one after a dropped key says that one was dropped.

**What no boot has shown.** Three of the registers held letters and one an address of the kernel's. That each of the four is left out for
either kind of number is held by the host tests and by reading. The planted stops are all one exception. That a panic's backtrace leaves
out a number that is no address of the kernel's is held by the host tests of `typed_text.rs` alone. No machine check was sent, so no
report with a machine check's text was seen with the mark set. RIP and RSP were the kernel's own in all three stops, so that any other
number in them isn't shown is held by the host tests as well.

**Planted faults,** on 2026-12-26, in turn `faults-1`, on the development Mac, with the change on `main`'s commit a85b8b04. Each of the
twelve was planted alone, and each was caught by what was named for it before. Seven of them were caught in boots, in QEMU's software
processor. Six were caught in host tests and one at the names gate, and two of those six are among the seven. No start was made once
more. With nothing planted, the host tests and the names gate passed before the first fault, and again after the last one that was
planted for them. The five boots of `boot-typed-keys` passed after the last fault of all.

- **The report without P6:** both boots that stop with the mark set failed, with "of a planted stop's registers RAX is there as a
  number, RBX is there as a number, RCX is there as a number, RDX is there as an offset".
- **The mark cleared at the loan's end:** the boot that stops after the keys that take the screen back failed, with the same words. The
  boot that stops while the program still has the keyboard passed.
