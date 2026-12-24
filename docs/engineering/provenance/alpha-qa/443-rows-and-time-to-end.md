# TASKS item 443: alpha-qa knows the start file's new rows, and fails a start whose QEMU did not end when asked

- **Files:** `src/groups.rs`: `EARLIER_START`, `start_file_words`, `gone`, `left_words`, `ended_words`, the tests that ask for them, two
  result texts and the unit tests; `src/start.rs`: `GRACE`, `QEMU_STAYED`, `stayed` and the unit tests; `src/start_sh.rs`:
  `qemu_stayed`; `src/status.rs`: `QEMU_ERRORS`, `judge` and the unit tests
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2026-12-23
- **Applicable specifications:** none
- **Architecture decision:** none. That no test is loosened is the owner's word (owner item 622)
- **Source dependencies:** unchanged. The tests now read `developer-tools/alpha-package/src/launcher.rs` too, beside `start.sh`
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** one turn of `cargo xtask exclusive` on 2026-12-23 (macOS 27.0.1, Apple M1 Max, Rust 1.100.1), in a throwaway
  copy of this tree, on the code as it is here. It started no machine
  - **The crate:** format, Clippy with `-D warnings` and the provenance gate clean; 141 unit tests pass
  - **Its conditions:** 59 changes, one at a time, for the sentences, the time and a QEMU that stayed, 20 of them to the package's two
    files alone. Each makes the test fail that is for it, with the words that were written down before. So do the 67 changes for the
    rule on a start's status and the 18 for a second start
  - **Real starts:** none. No test on a real package has shown the new rows to this tool
  - **Not tried:** Linux; Windows; the start file for Windows, whose sentences nothing here holds
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**What TASKS item 443 changed for this tool.** The refusal beside an earlier start's QEMU has other words, and goes on in a second row
that has the number. Six tests failed on the joined code, as they were written to: the made-up terminals take their rows from
`start.sh`.

**The number is found wherever the sentence is broken.** The search joins the rows of one message first, so it needed no change. The
older test for this replaced a text that the new rows no longer have. It would have passed with nothing broken. A new one breaks
each of the two refusals once at every space, the one right before the number among them.

**An error of QEMU's has two sentences now.** Where QEMU ended without a word, the start file says that it did not say why. The rule on
a start's status knew only the sentence with QEMU's words under it. On the last page, with a whole result in the record, it would have
called a right start wrong. No test had shown that, since each asked only whether the start file still has the sentence it knew.

**A start has 40 s to end once it is told to, and not 20 s.** A QEMU that does not act on being asked has 15 s. Then the start file makes
it quit, and looks for 10 s more whether it is gone. With 20 s, this tool would have ended the start in between, and its last rows
and its status would have been lost. A test reads the two figures from the package's source, and asks for half as much again.

**A start whose QEMU did not end when asked has failed.** Such a start used to run into the 20 s, and its test failed. With 40 s alone
it would have passed, and the longer time would have loosened the test. So the start file's sentence counts as if this tool had had to
end the start, whether the file made QEMU quit or could not make sure that it ended:

- The rule on a start's status looks for the sentence first, in every start, whatever its test is for. No status is right beside it.
- Each test whose words say how its start ended fails too, and gives the sentence.

**Seven rows are stricter than before, and in this too:** A5, B1, B4, "B6, from two folders at once", "B6, twice from one folder", B7
and G3 now fail if QEMU is still there once the start has ended, for whatever reason. They did not look at that before. A red one
among them is no sign by itself that the start file has a new fault: the row's words say what was seen.

No test of this tool makes up such a QEMU in a real start, so there is no exception.

**What this does not show:**
- The lines in `src/groups.rs` where a single test asks for this. They need a package. The rule on the status fails such a start
  without them.
- That the start file prints these rows in the cases that they are for. Its own tests hold that, and only a real start shows it to
  this tool.
