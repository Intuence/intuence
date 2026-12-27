# TASKS item 420: three typed boots that end with a planted stop, and who may set the mark

- **Files:** `developer-tools/xtask/src/typed_keys.rs`: the three boots, what each demands, the search for the four values, and the
  tests of all that; `developer-tools/xtask/src/listed_names.rs`: one name
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-26
- **Applicable specifications:** none
- **Architecture decision:** ADR-0021's Amendment 2, P6
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the change, 2026-12-26. The Chief Security Architect's
  session read both parts and the kernel source behind them (one AI review), 2026-12-26. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests, `cargo xtask names-gate` and `cargo xtask boot-typed-keys`
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**Five typed boots run one kernel.** xtask types one key before the check's first case, and that key says how the boot goes on. The two
boots of TASKS item 429 type "n" and are as they were after it. The three new ones type "s", "r" and "e", and each must end with the
stop that is planted there. They run in `cargo xtask boot-typed-keys` and in `cargo xtask boot-test`. On the development Mac each of
the three new ones took 30 to 32 seconds.

**What a planted stop's boot demands:** the kernel's line that says that the stop's situation is there, then the whole report, as the last
thing said, and then two quiet seconds in which nothing more comes. After the mark, the report itself must say "not shown" for each of the
four registers. That their values are missing isn't enough: a report that was cut off would be missing them too.

**The search for the four values** looks for each as letters, as a number, with its bytes in the other order, and for each half of both.
The boot before the mark must find all four, and the boots after it none.

**What such a boot lets through** is what its own report is meant to say, in these three boots alone. A page fault, a double fault and a
panic still fail them.

**Where RSP must lie.** The report must give RSP as an offset in the direct map, where the boot stack lies. This rule replaced another.
The first form had a guess about where the stack lies, and no real record to hold it against, and the first boot with a planted stop
showed that the guess was wrong. The kernel was right. Now the host tests run the check over the real record of each of the three stops,
and the texts with something wrong in them are made from those records.

**The kernel's lines are held to its source.** A test looks for each line that these boots wait for in the kernel's own source, with its
quotation marks, so that a word too many fails there and not in a boot.

**The names gate** holds the one function that sets the mark to the files that may name it: its own, its host tests, and the typed
build's planted stops.
