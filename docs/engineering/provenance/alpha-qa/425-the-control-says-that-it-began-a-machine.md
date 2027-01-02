# TASKS items 425 and 454: row S19's control says that it began a machine

- **Files:** `src/start.rs`
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2027-01-02
- **Applicable specifications:** none
- **Architecture decision:** none
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, by reading. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** what ran on the commit itself, here and on GitHub, stands in its pull request: the tests, the planted fault, and row
  S19 on a package. Before the change, on GitHub's Ubuntu 26.04 with QEMU 10.2.1 on 2027-01-02, S19 was "not run", with the software
  processor and through KVM. The made-up start file's own lines were tried by hand in macOS's `sh` and in `dash`
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**What was wrong.** S19 starts Alpha 1's own start file beside a record that can't be renamed. That control has to go on: it begins a
machine, or it tells some result. Whether it asked for a machine is known by a file in the start's temporary folder. The tool looked for
that file only after the start's note had ended, and the note takes the folder away as soon as the start's processes are gone. So the
answer was "no machine", whatever the control had done.

**Since when the row couldn't pass: pull request 716,** merged on 2027-01-01. Until then Alpha 1's file found its own closing line in the
old record and told the old result. That counts first, so the answer on the machine was never needed. With pull request 716 the record
ends the checks with another line (TASKS item 444), and the answer is needed.

**No result was wrong by it.** A machine that isn't seen makes S19 "not run", and it can't make it pass. Where the row passed before, the
old result had been told. The first runs on a package since pull request 716 were the two on Ubuntu, and both said "not run".

**How it was found.** By reading this file, after those two runs.

**The mend** takes the answer before the note ends. The ordinary starts always did so, and nothing else in the tool reads the folder
behind the note's end.

**The test** makes three starts of made-up start files, through the same function that S19 uses. One asks for a machine and runs on until
the tool ends it, one asks and ends by itself, and one never asks. No test made such a start before.

**What it doesn't show:** that Alpha 1's own file asks for a machine beside today's record. Row S19 shows that, on a real package.
