# TASKS item 441: a sign for each hidden character, the second step

- **Files:** new: `src/words.rs`, `src/words/tests.rs`, `src/tests/public_types.rs`; and written by
  `text-tables`, `src/tables/hidden.rs`. Changed: `src/chars.rs`, `src/letters.rs`,
  `src/letters/tests.rs`, `src/lib.rs`, `src/lines.rs`, `src/lines/rules.rs`, `src/lines/tests.rs`,
  `src/second_reading.rs`, `src/tables.rs`, `src/tests.rs`; and written by `text-tables`,
  `src/tables/letters.rs`
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6,
  2026-12-24
- **Applicable specifications:** UAX #29 revision 49 and UAX #14 revision 57 (Unicode 18.0.0), as in
  the first step; the general categories and the property Default_Ignorable_Code_Point, as Unicode's
  data files state them
- **Architecture decision:** ADR-0024 T3 (d) with its notes of 2026-12-24, T4, T5 and T9
- **Source dependencies:** `core` alone
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session's, one AI review, by reading: the first draft whole. It
  found one fault in a test's made-up data, which was mended before the first run. The Chief
  Security Architect's, also an AI session: it set three conditions on the plan, and then read this
  step's code and tests, and the first step's change to what the types print. With a program of its
  own it worked out the list of hidden characters and the accents from Unicode's files, and both
  came out the same. It ran none of this code. While it answered the plan, it had also read
  `lib.rs`, `chars.rs`, `letters.rs` and `lines.rs` of the first step. The Founder session's, also
  an AI session: the whole change, by reading, but for the data lines of `tables/letters.rs`. With a
  small program of its own it worked the list out from the commit's copies of Unicode's files, and
  got the same 22 ranges and 4,276 code points. No person has reviewed it
- **Licensing status:** (MIT OR Apache-2.0) AND Unicode-3.0, for the data in the written tables
- **Test evidence:** two runs on a Mac, 2026-12-24, both on the files as they land, to the byte.
  Together they make up the 152 planted faults of this step in its three crates. The first,
  04:08:18Z to 04:35:56Z, had every test, and 125 planted faults in this crate. All 46 host tests
  passed, Unicode's two test files among them, read with no signs. One test holds all six calls
  against the rules on the text as it is shown: for every text of up to three characters out of 18,
  and for 5,000 longer ones. A second reading of Unicode's files finds the list of hidden characters
  and the accents again, by code of its own. The look at the compiled library found the same three
  calls as before and no other, and named what was planted for it in three controls. 121 of the 125
  were caught there. The script had planted the other four wrongly: they called what only the tests
  have, and did not compile. The second run, 04:43:13Z to 04:44:14Z, planted these four rightly, and
  they were caught. A run before these two stopped at Clippy, with no test of this crate begun.
  Nothing was shown on a screen, and no speed was measured
- **Known external firmware/data dependencies:** Unicode 18.0.0's data, through the written tables
- **Open-source references consulted (§3):** none

## Narrative

A text now comes to the engine as `Words`, and every call treats it as words from outside. A sign
stands for each character that nobody sees, and the rules get U+FFFD in its place. The bytes stay as
they are. A line feed ends a line in a field of many lines only, and no other character does. The
calls without signs exist for the crate's own tests alone. The plain library doesn't have them, and
the compiler says so itself: it refused the four planted faults that used one.

**A longer letter keeps the sign.** Two things make one of it: an accent after the hidden character,
and before it a character that reaches over the next one (rule GB9b), such as an Arabic number sign.
One Backspace takes the whole letter. The plan's second version said that no letter before a sign
joins with it. That was wrong for the second case, and the plan was mended before the code was run.

The list of hidden characters is asked whole for every character. So no character costs more than
another, and a test counts it.

No fuzz target reads this crate yet. It comes next, on these calls and with both kinds of words
(ADR-0024 X4), and before a control uses the engine.
