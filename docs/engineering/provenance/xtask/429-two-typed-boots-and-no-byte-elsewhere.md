# TASKS item 429: two typed boots, no byte in any other, and a check not checked in the package's record

- **Files:** `developer-tools/xtask/src/typed_keys.rs`: the second typed boot, four more lines at which xtask types, and what each boot
  demands; `developer-tools/xtask/src/listed_names.rs`: two names, one more file each for two others, and a reason;
  `developer-tools/xtask/src/alpha.rs`: one more file of the kernel's with the alpha's part, and the test
  `a_keyboard_not_checked_alone_asks_for_a_new_start`; `developer-tools/xtask/src/package_test.rs`: the checks not checked in a
  record, what the start files say of them, and one more planted record; `developer-tools/xtask/src/package.rs`: the kernel's words that
  the start files are filled with, and the tests of them; `developer-tools/xtask/src/loom.rs`: one more negative control of the screen's
  hand-over, and the text of another. In a commit of their own before these: `let_unchecked`, `check_unchecked_boot` and
  `every_proof_checked` in the crate's main file; `LABELS`, `scenarios` and `NOTHING_TYPED` in `typed_keys.rs`; and
  `developer-tools/xtask/src/boot_scenarios.rs` and `developer-tools/xtask/src/merge_rule/boots.rs`, which ask `LABELS`
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-26. The commit before it: the coordinating session (Claude
  Opus 5.6), 2026-12-25
- **Applicable specifications:** unchanged
- **Architecture decision:** ADR-0013's Amendment 7, F4, F5 and N1
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests, `cargo xtask names-gate`, `cargo xtask boot-typed-keys`, `cargo xtask loom` and
  `cargo xtask package-test`
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**The two typed boots** run one kernel. The first types during the keyboard's ordinary cases as a person would: a key before a program's
first read, a key after it, and the three keys that take the screen back. Each of those tries must be run again, and the last one must
pass. The typed steps follow, one more than before. The second types a key in every try, and the check must end as "not checked", with
no step after it.

**A line at which xtask types is also one that the boot demands,** in the same order, and no line before it has its text. A test holds
both, so that no key is typed too early and none is left out unseen.

**Every other boot** demands that the check ended with 0 bytes from the controller and no new try (N1). The typed boots replace that
demand with their own number. A test holds that they leave out nothing else of what an ordinary boot demands of the keyboard's check. If
an ordinary boot's list had the beginning of the keyboard's lines and not their end, a typed boot would demand a line that no kernel
writes, and fail.

**"Not checked" is let through in the second boot alone.** That boot's verdict must name the keyboard so, and nothing else. In the first
typed boot the words are a failure, as in every other. A test holds both lists of failures.

**One rule for both boots that may end so,** this one and `boot-other-network`, whose network card is not checked. The words are let
through by the same call that sets the boot's check, so neither can be there without the other. Before, the words passed wherever the
settings moved QEMU's network. That part is the coordinating session's. It has four host tests, and four planted faults were each caught
by the planned test alone, one of them also with a clean control.

**`LABELS` names the typed boots** for `boot-test`'s list of scenarios and for the merge rule's test, so a typed boot that is made and
not named fails a host test.

**Loom's new control** gives the end of the screen's loan the clock's time where the record goes out, in place of the keys' own. The
hand-over's model must say so, in words that no other control brings out.

**The names gate** holds two more names to the keyboard's own files: when the last loan of the screen ended, and how many keys an end had
left behind. Both say something of when somebody typed.

**`package-test`** reads the record's lines on checks that were not checked, holds them to the verdict, and compares what the start files
say of each. Its machine has no keyboard until the typing program (TASKS item 444), so the keyboard's line stands only in records that
it plants. One of them has a check of each kind and a result that asks for a new start, which a start without a window must change into
a report.
