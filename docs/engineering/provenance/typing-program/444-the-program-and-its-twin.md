# TASKS item 444: the first typing program, and its twin for tests

- **Files:** new: `Cargo.toml`, `src/main.rs`, `src/program.rs`, `src/shape.rs`, `src/calls.rs`,
  `src/mapped.rs`, `src/twin.rs` and `src/strip.rs`
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6,
  2026-12-26
- **Applicable specifications:** none from outside. The check sum of the twin's strip is a CRC with
  16 bits and the polynomial 0x1021, written from its definition
- **Architecture decision:** ADR-0024 T10 and T12; ADR-0021 G1 to G3 and Amendment 1; ADR-0022 I1
  to I3; ADR-0005 A5 (a program ends with its last thread)
- **Source dependencies:** `intuence-abi`, `intuence-controls`, `intuence-font`,
  `intuence-kernel-client`, `intuence-keys`, `intuence-lent-screen`, `intuence-rendering`,
  `intuence-rt`, `intuence-typing-rules` and `intuence-typography`. The mapping follows the
  project's own `tests/kernel/first-frame/src/mapped.rs`, which was read
- **Toolchain requirements:** the userspace triple only, with `.cargo/userspace.toml`. `program.rs`,
  `shape.rs` and `strip.rs` are compiled for the host too, by the tests of `intuence-typing-rules`
- **Code review:** no person has reviewed it. The coordinating session, an AI session: read the
  whole draft before its first build, and the test script with each of its changes, 2026-12-26.
  The Chief Security Architect's session, an AI session: read the whole folder on 2026-12-31, and
  the one comment that has changed since on 2027-01-01, by reading alone
- **Licensing status:** MIT OR Apache-2.0
- **Test evidence:** three runs on a Mac, 2026-12-26, the first two on the same files. The second,
  04:52:04Z to 04:54:01Z, passed. Clippy passed on the program and on the twin for the userspace
  triple, with warnings as errors. All 14 tests of `intuence-typing-rules/tests/program.rs` passed,
  and 14 planted faults were caught there, each by the tests named for it beforehand. Both files
  were built as a release. The twin's text is in the twin's file and not in the program's. **No
  routine of the compiler that ends a program is in either file.** That was read from the files'
  lists of names, in a second build in which the compiler couldn't know that there is no font. Two
  planted calls each put such a routine there, and the script named the function that goes to it.
  The first run, 04:44:44Z to 04:47:09Z, had the same results up to there and stopped, because the
  script didn't name those two functions. The script was mended, and the program was not changed.
  These two runs came before the program met TASKS item 462 on `main` and before `shape.rs`. The
  third came after both and is told in the narrative; it passed. **Nothing was booted.**
  `cargo xtask unsafe-gate` gets its rows for this crate when it lands
- **Known external firmware/data dependencies:** none yet. The program has no font. The release's
  font comes with a change of its own
- **Open-source references consulted (§3):** none

## Narrative

The program finds its screen, its keyboard and itself in its start record. It takes its memory from
its own data, opens its font, asks what the screen is, maps it, and builds the page. Then the rules
of the page run on the lent screen until the end. What the page says and does is in
`intuence-typing-rules`, and how it gets onto the screen in `intuence-lent-screen`.

**It has no font yet, so for now it ends at once** with the code for a page that it can't build.
*(Since 2026-12-31 it has one: [its entry](444-the-font-in-the-program.md).)*

**It asks the kernel for no memory.** All of it lies in the program's own data and is zero at the
start, so its file carries none of it.

**The exit code comes from the lent screen's own answer.** To the rules, a call that failed looks
like an end that somebody asked for. The codes are five fixed numbers, so none of them can tell
anything of what was typed.

**A value of the kernel's that the program doesn't know never ends it by a panic.** What it does
with each one:

- **The screen's format:** any but the two that it knows is a screen that it can't draw on, and it
  ends with the code for that. `shape.rs` reads it, and a test goes through it with five such
  numbers.
- **The screen's width, height, line and length:** any number is taken. If they don't fit together,
  it is the same end.
- **What woke the program:** it doesn't look at that. It reads the keyboard and goes by what the
  read says.
- **A key:** one from another usage page than 0x07, such as a key for the volume, is left out. One
  of an unknown kind, with an unknown flag or with something in its free byte counts as a key that
  was lost, and the program says so. A key that the layout doesn't have types nothing.
- **An error of a call:** a read of the keyboard has two that are no failure, that nothing waits and
  that the loan is over. The twin's wait has one, that its time is up. Every other error is a call
  that failed, whether it has a name or not.
- **An entry of the start record** for a role that the program doesn't know: it is passed over.

**`unsafe` stands in one file,** `src/mapped.rs`, in one block: the mapped screen is given to
`intuence-lent-screen` there. What makes the mapping gives up all that it would need for another
one, so nothing is mapped after it.

**The twin is for tests alone.** It is the same program with a strip of small squares below the
page, which says which keys arrived and when. A test's tool reads it from a picture. It has a file
of its own, and a text in it that the program doesn't have, so a test can tell the two apart.

**That text changed on 2026-12-31,** from "typing-twin: for tests alone, and in no package" to
"typing-twin: for tests alone, and in no package for testers". A package around the twin is built
since then, for the project's own tests of typing, and it is handed to nobody else. The check sum of
the strip counts the text, so whatever reads the strip has to know the new one. The runs below were
with the old one.

**The third run,** 2026-12-26, 18:41:05Z to 18:50:16Z, tried four commits one by one: 33d960ae (a
type of `intuence-lent-screen` has another name), 444cfb6d (the join with `main` at ec5cc2bf),
e863172b (`shape.rs`, its test and the records) and 7ff916bf (`first-frame` draws by the shared
layer).

- **At each of the four,** formatting, Clippy with warnings as errors, and `cargo xtask build`
  passed. So did the tests of `intuence-typography`, `intuence-controls`, `intuence-lent-screen` and
  `intuence-typing-rules`, but for the four that need the release's font and were left out.
  `tests/program.rs` has 16 tests at the last one.
- **The kernel's own tests** passed at 444cfb6d and at 7ff916bf, as many as on `main`: 916 and 3.
- **Of xtask's 1,508 tests,** 1 failed at 444cfb6d and 5 at 7ff916bf. All five wait for lines that
  come with the landing: one for two examples of `intuence-lent-screen` that must not compile, three
  for the paths in `package.yml`, and one for a file of `typed-keys` with `unsafe`.
- **All 21 planted faults were caught** at 7ff916bf, each by the tests named for it beforehand: 19
  by `tests/program.rs`, one by the rules' own tests and one by those of `intuence-typography`.
- **The look at the four built programs:** no routine of the compiler that ends a program is in this
  program, in its twin or in `first-frame`. `typed-keys` has three, and its entry says why. The two
  planted calls came out as in the second run.

**What the tests on the development computer can't show:** the kernel's own calls (`calls.rs`,
`mapped.rs` and the twin's wait with an end). They compile for Intuence Operating System, and they
were read. The first boot of the program tests them.
