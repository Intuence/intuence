# TASKS item 390: seven more starts, so that each row of the record's text shows the start file's filter

- **Files:** `src/package_test.rs`: the characters in front, the table of planted records for either start file, one control, one host test
- **Authoring agent or contributor:** a Claude Code session (Claude Opus 5.6), 2026-12-30 to 2027-01-02
- **Applicable specifications:** none
- **Architecture decision:** the Founder session's, 2026-12-24 and 2026-12-31 (owner items 440 and 615): each row that says text of the record's
  has to show the filter, and no start is tested less for it
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** No person has reviewed this change
- **Licensing status:** unchanged
- **Test evidence:** on the development Mac, 2027-01-02, 03:44Z to 04:12Z: the formatter and Clippy named nothing, and none of xtask's 1,725
  tests was red. Six planted faults were each caught by the new host test alone, in the words named beforehand. `cargo xtask package-test` passed in
  567 seconds with QEMU 11.2.0, and failed as forecast with each of two more planted faults (Narrative)
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**Why.** Both start files say the record's text in printable characters alone (SF-47). The package's test plants other characters in the record,
ESC among them, and looks at what reaches the terminal. They stood at the end of each planted text. But a stop's row says only its first 73
characters, and `start.cmd` ends some rows at the first backquote. So in many starts the characters never reached the row, and the test passed
whether the filter worked or not. The Chief Security Architect session and the coordinating session found that on 2026-12-24.

**What it does.**

- **The characters stand in front now too,** right behind each row's own words, where no row is cut: an escape with CSI, one with OSC and its BEL, U+009B
  and a section sign.
- **Seven starts stay exactly as they were:** 8, 9, 10, 11, 19, 20 and 26. Their rows are cut, so characters in front would push special ones of the
  shell's out of the row. Each is made once more beside itself, with the characters in front: 8a, 9a, 10a, 11a, 19a, 20a and 26a. So the table has
  36 starts where it had 29.
- **A host test judges the rows themselves,** for `start.sh`, for `start.cmd`, and for `start.cmd` on code page 65001. It makes the table twice, once
  with a filter and once without, and compares the rows. 16 starts are on the list of those that show the filter, each with its number of rows, and
  20 on the list of those that don't, each with its reason. A start on neither list is refused.
- **One control more runs in every package test.** It takes the filter out of the start file and starts it with a panic's record. ESC has to come
  through in the panic's row. Until now that was shown for the record's last line alone.

**No older test asks for less.** The seven starts are what they were. The other starts that got characters in front have rows that are not cut, so
nothing leaves them.

**The planted faults.**

| Planted fault | Where | Caught by |
|---|---|---|
| The characters stand behind the cut | host test | the rows that differ are too few |
| They stand right behind the first backquote | host test | the same, and in start 10a they are not whole |
| Start 28 has none, in its record and its row | host test | too few rows, in 28 alone |
| Start 26a is on neither list | host test | the lists |
| One of start 1's seven rows has none | host test | six rows, not seven |
| Start 20 is made with them in front only | host test | one row too many |
| The characters stand behind the cut | `package-test` | the new control: no ESC in the panic's row |
| `start.sh`'s filter does nothing | `package-test` | 16 of 36 starts, those of the list and no other |

With the last one, the seven old starts pass: they are the ones that couldn't show it.

**Limits, by name.**

- **`start.cmd` has not been run with a broken filter** since this change. The host test judges the rows that the table gives for it, and not what
  `cmd.exe` does with them. That needs a run on Windows with the fault planted there.
- **Linux and Windows:** nothing of this has run there yet.
- **What a real terminal does with such characters** is not shown. The test judges the bytes that reach it.
- **A record's line that begins with ";"** can still leave a stop's row of `start.cmd` empty, and a backquote of the record's own still ends the row
  there.
