# TASKS item 429: a key that a person presses during the keyboard's check is no failure

- **Files:** `framekernel/src/keyboard_rules.rs`, new: what a try of the check comes to, and whether a key was a program's own;
  `framekernel/src/keyboard_proof.rs`: the check's cases as tries, and `Try`, `rest`, `cases` and `prove`;
  `framekernel/src/keyboard_proof/typed.rs`: the prompts in the ordinary cases, the first typed step and the ninth;
  `framekernel/src/keyboard.rs`: `begin_loan`, `end_screen`, `escape`, `filter_delete`, `keys_left_waiting` and `a_key_is_down`;
  `framekernel/src/keyboard/screen.rs`: the time of a loan's end; `framekernel/src/kbd.rs`: `lend_keyboard`, `end_screen`,
  `last_end`, `keys_left_waiting`, `nothing_is_left`, `a_key_is_down` and `lines_promised`; `framekernel/src/kernel.rs`: how the
  check's answer is recorded; `framekernel/src/alpha.rs` and `framekernel/src/alpha_page.rs`: the first page while the check
  waits, the result, the last page and the record's lines; `framekernel/src/bootproof.rs`: two comments;
  `framekernel/src/lib.rs`: the new module; and the host tests of all of them
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-26. The pages' and the record's words are the HCI
  Architect's
- **Applicable specifications:** none beyond those of the code that it changes
- **Architecture decision:** ADR-0013's Amendment 7 (F1 to F5, N1 to N5), and ADR-0022's I2 with its dated note of this item
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the Chief Security Architect session, an AI session, answered the design before it was built, 2026-12-23. No
  person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests, among them those of `keyboard_rules.rs`, and `cargo xtask boot-typed-keys` with two
  boots. The narrative says what each shows
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**What was wrong.** The keyboard's check expects to read nothing at its beginning, and it expects that some of its programs hear no
key. A person who pressed a key at one of these moments made it fail, and the alpha's page would have asked for a report of a fault
that was not there.

**The rule** is `keyboard_rules::judge`, which knows three things of a try: whether something is wrong that no key can cause, whether
something is wrong that a key can cause, and whether the controller gave a byte. The first fails at once. The second fails without a
byte. With a byte, a try is never a pass, also if it looked good, and is run again; after the third new try the check is "not checked".

**Every key that a program got is judged too,** also in a try that is run again, by `keyboard_rules::broken`: that it came before the
end of the program's own loan, that a repeat or a release belongs to a press that the program heard, that its modifiers are those that
the program heard, that it is no Delete with a Control and an Alt, and that every field holds only what ADR-0022's I3 allows. The rules
are written there from the ADR, with constants of their own. They ask the core for one thing, the time at which the loan ended.

**That time** is the clock where the record of the screen's loan goes out, read in the same hold of the lock, or the time of the Delete
with which the three keys asked for the end. The first of the two stays.

**A loan doesn't begin while a key is still queued.** A loan's end empties the queue in one hold of the lock, and nothing is queued
while nothing is lent. So a key that is there is the kernel's own fault. The core then refuses the loan, uses up no loan number, and
leaves the queue as it is, so every later lend is refused too. The check's last question, after everything that it launched is gone, is
whether anything is lent or queued.

**What an old key would do without that,** in a scratch copy with three faults together: the end of the check's last loan left a key
behind, the check's last question was left out, and the lender didn't refuse. The next program was lent the keyboard and read that
key, and the check's lines didn't say so:

```
intuence-kernel: keyboard: every launched process and all they held are gone: heap 58416 bytes (was 58416), 127897 free frames (was 127897); 1 bytes from the controller, tried again 0 times
intuence-kernel: keyboard: planted: the next program was lent the keyboard: true; the keys that it read: 1
```

With the refusal in place, that program isn't lent the keyboard. With the last question in place, the check itself fails.

**No line of a disturbed try says that the keyboard failed.** What no key can cause is written at once. The rest is written only once
the try is judged.

**The alpha's first page** is drawn again as soon as the check waits, since lending the screen had cleared it, and asks for the keys to
be let go after three seconds.

**The typed boot** disturbs the ordinary cases at three moments: before a program's first read, after it, and with the three keys while
the keyboard thread's rounds are to be held off. The kernel says each moment on a line of its own, at which `cargo xtask` types. The
ninth typed step holds that a program hands on every key while nobody reads what it says. After a check that has not passed, a process
that was granted the keyboard and has the screen asks for it, and must not be lent it.

**The planted faults.** For this item and TASKS item 459 together, 63 were planted, each alone, and what each would show was written down
before its first run. 56 came out as written. The other seven are one that wasn't caught at first, four that came out right although
what was written down was wrong, and two that had to run again.

**One planted fault wasn't caught at first.** With it, any check that alone was "not checked" asked for a new start, not just the
keyboard's. The host tests still passed. Only two checks can come to "not checked" today, the keyboard's and the network card's. When
the network card's does, the network counts as a part that didn't work, and that asks for a report by itself, with the fault too. So
the program was right, but no test held that a third such check would ask for a report. `a_result_asks_for_a_report_in_one_way` now
takes each check but the keyboard's as the only one that was not checked, with everything else passed, and holds that the result asks
for a report. The same fault now fails it.

**For four planted boots, what was written down was wrong.** Three were caught: one at an earlier loan than was written
down, and two by a line that reads otherwise than was written down. The fourth is a control with a correct kernel, for a key that is
held over a loan's beginning. It was expected to fail, and it passed, with the three new tries of every typed boot, and no line says
that a program got a key which isn't its own.

**Two of the planted boots had to run again** because the Mac was busy: each had ended at the check of CPU accounting, before the
keyboard's check began, and for one of the two it isn't known what kept the Mac busy. When they ran again, both came out as written.

**The first whole `cargo xtask check` was red,** on 2026-12-26, in ten tests of `alpha-qa`, since they hold the start file's rows and
the pieces of the kernel's result as they were, and this item changed both. The change in those tests has an entry of its own,
`docs/engineering/provenance/alpha-qa/429-the-words-after-a-key.md`.

**What the check can't see:** a key that was typed within a loan and read after it, a late key whose time was read just before the end,
and a key that is typed while the kernel sets the controller up, which is read before the check begins.
