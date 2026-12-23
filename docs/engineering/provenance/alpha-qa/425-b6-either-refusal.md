# TASKS item 425: B6 takes either refusal of a second start, and checks the process in it

- **Files:** `src/groups.rs`: `b6_row`, `ALREADY_RUNNING` and `EARLIER_START`, with their use in `b6`; `src/start.rs`:
  `number_after` and `Seen::start_sh`; `README.md`
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2026-12-23
- **Applicable specifications:** none
- **Architecture decision:** none. The coordinating session ruled on the row (owner item 440)
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** on 2026-12-23, `cargo test -p alpha-qa`: 116 tests pass, 6 of them new here. Each of the change's 16 conditions
  taken out once: a test catches 16 of 16. Real starts on macOS with QEMU 11.2.0: on the package that QA report 10 tested, B6
  passes with `start.sh`'s own process; on a trial build with the start file of TASKS items 390, 391 and 424, it passes with
  QEMU's. The trial build counts for nothing in Alpha 2's report. Not shown by a real start: a refusal with a wrong number, the
  new start file's row with its own process, and B6 on Linux
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**What was wrong.** B6 starts the package a second time from a folder in which it already runs. It looked for the words "already
running". Since TASKS item 424, `start.sh` looks for a QEMU that is left from an earlier start first, so the same refusal can come
in another row: "An earlier start still runs from this folder: QEMU, as process …". The test would have failed on a start file
that does what it should.

**The rule.** Either row is taken, and the result says which one came. The number in it must be the process that the first start
really has: `start.sh`'s own in the one row, QEMU's in the other. The tool knows both without the start file's word: it started
`start.sh` itself, and the stand-in that becomes QEMU writes its number down. Another number is a failure, and the result says both
numbers. If the tool never saw the number, the test is not run, which is no pass. A second start that ran QEMU, or a first one that did
not finish, fails as before.

**What stays as it was.** `start.sh`'s third refusal, for a process that it cannot name, is a failure here: the first start of
this test is always one that it can name. On Windows the start file has one row without a number, and a person does that test.
