# TASKS item 416: package-ctrl-c types Ctrl+C into seven starts of the package on Windows

- **Files:**
  - `Cargo.toml`: the dependency, for Windows targets alone;
  - the program's main file: the command's name and its words in the help, three lines. The coordinating session put them in;
  - `src/package_test/ctrl_c.rs`: new. The seven starts, how each is judged, and 24 host tests. The last three starts are for TASKS item 415's file that the watching half holds;
  - `src/package_test.rs`:
    - `ctrl_c`, the command, which fails with its own words on every system but Windows;
    - `change_start_file`, taken out of `with_start_file`, so that a change can stay in a folder; and `image`, taken out of `images`. No start of `package-test` changes;
    - one line more at the end of `package-test`, which says that a typed Ctrl+C on Windows was not tried there;
    - two imports are now for Unix alone, since only that code uses them;
    - the test on the workflow's two lists of paths asks for the crate, for this folder, and for five files that `package-test` uses;
  - `src/unsafety.rs`: the gate on `unsafe` takes in one host crate. It lists every Rust file of it: two with an exact number of sites, 19 and 1, and five with none;
  - `src/documents.rs`: the test on jobs that need the whole history lists the Windows job of `package.yml`, since that job now runs a `cargo test`.
  - Outside the crate: `.github/workflows/package.yml`, whose Windows job has four steps more and fetches the whole history, and whose two lists of paths name the crate, this folder and the five files.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-22 to 2026-12-24. The three lines of the main file are the coordinating session's.
- **Applicable specifications:** none of its own. Microsoft's pages are in the entry of `pseudo-console`.
- **Architecture decision:** none. Lane C2's plans 2 and 3 (`d615e5cf…`, `2b5ed411…`), accepted by the Founder session under owner items 440 and 615, and the Chief Security Architect's rules LC1 to LC9 (`f48ecf64…`), with an addition to LC1 (`3f9b7265…`).
- **Source dependencies:** `pseudo-console`, a crate of this repository, for Windows targets alone. xtask itself still forbids unsafe code.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
  - Two AI sessions read `ctrl_c.rs` whole: the coordinating session and the Chief Security Architect, which found LC1 to LC9 kept, by reading alone. That was the form with four starts. For the form with seven, both read the edits that make it. The Chief Security Architect then compared the final file (`5bde2007…`) with the earlier one and those edits, and found nothing else changed but the layout in two places.
  - The Founder session read the final workflow line by line on 2026-12-24 and accepted it (`41d5d2d4…`), under owner items 440 and 615. The Chief Security Architect said yes to the same text, as the session that doesn't ask for the merge (owner item 591). On 2026-12-25 both read the same 31 lines again, on the file as TASKS item 457 left it, and both said yes (blob `4b25396d…`). Both are AI sessions, and both went by reading alone.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:**
  - On the development Mac, Rust 1.100.1:
    - With four starts (main log `5b6926f1…`): 1,393 of xtask's tests pass, and rustfmt and Clippy find nothing. The test of the provenance table was left out there, since these records were not in yet.
    - Clippy for `x86_64-pc-windows-msvc` finds nothing in xtask's program that it had not found before. It has two findings there, where it had four.
    - Twenty planted faults were each caught by the test that was named before the run: ten in `ctrl_c.rs`, two in `package_test.rs`, three about the crate's `unsafe`, and five in the workflow.
    - `package-ctrl-c` refuses to run on this Mac, and says why.
    - With the five files in the workflow's lists, the test on those lists passes. With each one taken out of both lists, it fails and names that file (main log `ab170663…`).
    - A run before these was red, for two reasons that the narrative names (main log `3fa32448…`).
    - With seven starts, the final form (main log `e940505c…`), before the records: 1,447 of xtask's tests, 149 of `alpha-qa` and 18 of `pseudo-console` pass. The test of the provenance table was left out by its name, since these records were not in yet. rustfmt has nothing to change and Clippy finds nothing. Clippy for Windows has its two findings, where it had four before the item. Five faults planted in `ctrl_c.rs` and two in `start.cmd` were each caught by the test and with the words that were named before the run. `package-ctrl-c` still refuses to run on this Mac. `package-test` passes with QEMU 11.2.0 in 28 starts of `start.sh`.
  - On Windows Server 2025, in the first control round (run 51552663409, on a branch that is never merged, 2026-12-24), with four starts: all four were as they must be. The figures and the seven controls are in the narrative.
  - On Windows Server 2025, in the second control round (run 51583750057, on a branch that is never merged, 2026-12-24), with seven starts: all seven were as they must be, in 121.0 s. The 31 other starts of that round each came as written down before the run. Their red lines were on its list, and none of the list was missing. The figures are in the narrative.
  - CI's own package job runs it for the first time in this item's pull request.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**What it does.** Each start has a folder and a pseudo console of its own. The command types Ctrl+C at a set moment and answers each question that Windows then asks:

| Start | Ctrl+C comes | The answer | It must |
|---|---|---|---|
| S1 | while the system starts | N | end within 30 s with status 130 and say that it had not finished |
| S2 | at the same moment | Y, as the start file recommends | end within 30 s and leave nothing running. Its status is printed and not judged |
| S3 | just after the start file asked QEMU to quit | N | end within 10 s with status 1 and the rows of a quiet ending |
| S4 | where the start file never saw QEMU's number file | N | end within 30 s with status 130 and say that there was no record yet |
| S5 | in a planted wait before QEMU's line | Y | end within 30 s, and start no QEMU. Its status is printed and not judged |
| S6 | in the same wait | N | end within 30 s with status 130, say that there was no record yet, and start no QEMU |
| S7 | after that wait, while the system starts | N | start QEMU although the wait came first, and then end as S1 does |

None of them may say that QEMU stopped with an error, or that it did not quit. S1 and S2 use the package's own start file. S3 to S7 use copies with planted changes, and the command first checks that the plants took effect. Where they did not, it types nothing and the start is red.

**S7 stands beside S5 and S6 for one reason.** A start file that never starts QEMU would be green in both of them.

**Why it is a command of its own.** Turning Ctrl+C on is for a whole process and can't be undone, so each later start of `package-test` would inherit it.

**How it finds a question.** By "(Y/N)?" and by the character after it, and never by the words before it, since a console can draw the question again without its first letter. The start file's own row about the question has the same characters in quotation marks, and gets no answer. A "(Y/N)?" with nothing behind it for a second is answered too. That second decides when a key is typed, and never whether a start is green: each place that got a key is judged again on the whole output. In S1 to S4 of the first round, and in every start of the second in which Windows asked, each answer went by the character after it, and none by that second.

**It ends no program by its name or its number.** It closes its own console, and Windows ends what still runs in that console when it closes. Then the command looks again for 5 seconds at most, and names what is left. If something is left, or the list of programs can't be made, it makes no other start.

**What the first round showed,** once each, on one machine:

| Start | The end, after the first N or Y | Status |
|---|---|---|
| S1 | 1.2 s | 130 |
| S2 | 1.0 s | 255, which Windows chose |
| S3 | 1.2 s | 1 |
| S4 | 1.1 s | 130 |

**What the second round showed,** on another machine:

| Start | The end, after the first N or Y | Status |
|---|---|---|
| S1 | 1.2 s | 130 |
| S2 | 1.0 s | 255, which Windows chose |
| S3 | 1.3 s | 1 |
| S4 | 1.2 s | 130 |
| S5, six times | 1.1 s each time | 255, which Windows chose |
| S6 | 8.6 s, after 10 looks | 130 |
| S7 | 1.2 s | 130 |

About 1 s of each time is the command's own, since it gives its second answer about 1 s after its first one. S6 took three answers, and the others two.

**The two times of the whole command can't be compared.** It took 137.4 s with four starts in the first round, and 121.0 s with seven in the second. The machines were different, and the first time has 55.9 s of building and unpacking the package in it, the second 5.6 s.

**Two signs `^C^C` stand in S5's and S6's output,** and one in the others. Why isn't known for certain. Nothing goes by it.

**The controls of the second round** are in the entries of TASKS items 415 and 454, since each of them changes `start.cmd`. For this command they show that S1, S3, S5, S6 and S7 can be red, each by the words that were written down before.

**The first round's seven controls were each red by words that had been written down before:**
- W1, W3 and W7, with a line of the start file left out or pointed at another file: "it had not ended 30 s after N";
- W2, S3 without the new look in the wait: the row that QEMU did not quit. It had 30 s in place of 10, and six more red lines, all on its list;
- W4, a watching half that leaves early: "one of its two halves had ended before Ctrl+C";
- W5, without the round's own call that turns Ctrl+C on: "no question in 30 s". This one changes no start file;
- W6, S3 without its plant: "the start ended before Ctrl+C".

**What the first round shows of the Chief Security Architect's rules on Windows, and what it doesn't:**

| Rule | Shown there, once | Not shown there |
|---|---|---|
| LC1, which question gets an answer | S1 to S4 | |
| LC6, its own console is closed first, on every path | after a start that was given up (W1, W3, W5, W7), and after an error before Ctrl+C (W6) | |
| LC7, then it looks again and names what is left, and ends nothing by a program's name | a second QEMU, not of this start, went on running (W1) | that what is left is named. Nothing was left, so host tests alone hold this |
| LC8, the start is red if the list of programs can't be made | | host tests alone |
| LC9, a start that still runs 30 s after N, on a real Windows: what runs, the console closed, and the second look, in this order | W1 | |

The second round showed LC6 again. Nine of its starts had to be ended by the closing of their console, and in six of them a QEMU was running then. Nothing was left of any of its 38 starts. So the naming of what is left still rests on host tests alone.

**A job that is red by "no question in 30 s" or "it ended without a question" is read first, and not simply run again.** In one of the 16 starts of the first round in which Windows asked, a sentence of Windows' own came where a question should stand: that it can't find the text of message 0x237b. In the second round it came in none of 30. Why it came is a guess. If it comes in place of the first question, the start is red by those words although nothing is wrong. So look for the sentence beside them, and write it down. It can't turn a wrong start green.

**Which files start the package job.** The workflow's two lists now name each of xtask's own modules that `package_test.rs`, `package_test/paths.rs` and `ctrl_c.rs` use themselves, and not what those use in turn. Five were missing:
- the Chief Security Architect asked for `process_tree.rs` and `serial.rs`;
- `second_monitor.rs` and `turns.rs` were found while those two were added;
- `first_program.rs` was found when the three files' uses were gone through one by one. The Chief Security Architect had asked whether that had been done, and it had not.

What the three files take from the crate's root stands in xtask's main file, which both lists named before. The coordinating session looked that up.

**The first turn on the development Mac was red,** on two steps:
- Clippy found one type in a test too complex. The type has a name now.
- The step for Windows asked for xtask's tests too, and they have never compiled for Windows, on the commit before this one either. TASKS item 401 has that. The step now looks at xtask's program alone, and its figures were written down before the second turn.

**Limits:**
- **The tests of `ctrl_c.rs` are not compiled for Windows,** for the same reason. They run on the other systems, where they judge made-up output.
- If a console draws Windows' own question a second time, it counts as a second question and gets a key. The two can't be told apart. The log says how many keys each start got, and at which places.
- A Windows that asks for other letters than Y and N is not understood, and the start is red there.
- It runs on a server Windows, as an administrator, in a console that a program holds. It is not a person's own window, and not a desktop Windows.
