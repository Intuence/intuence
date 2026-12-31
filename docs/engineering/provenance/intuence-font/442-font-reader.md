# TASKS item 442: the font's reader

- **Files:** `Cargo.toml`, and in `src/`: `lib.rs`, `bytes.rs`, `characters.rs`, `drawing.rs`, `placing.rs`, `placing/slowly.rs` and `placing/release.rs` (both built for the tests alone), `proofs.rs` and `tests.rs`; `tests/printed.rs` and `tests/release.rs`; and `examples/font_lines.rs`, which prints what the crate reads and never ships. The crate is new. At the root, `deny.toml`: the exception for Unicode's licence in this crate; and `Cargo.toml`: how this crate and `intuence-outline` are built for tests.
- **Authoring agent or contributor:** the R&D Lead session (Claude Opus 5.6), 2026-12-23, 2026-12-24, 2026-12-30 and 2026-12-31.
- **Applicable specifications:** OpenType 1.9.1, as Microsoft publishes it, read on 2026-12-23 page by page, in memory, and paraphrased. For one named gap, Apple's TrueType Reference Manual, read the same day. The narrative lists every page.
- **Architecture decision:** ADR-0024 T1, T2, T4 steps 6 and 7, and T9 with its note of 2026-12-23; owner item 628. The plan is `font-reader-and-drawing-plan-v1.md` (SHA-256 `4ad91aad…`), accepted by the Founder session, with the Chief Security Architect's ten points (SHA-256 `3c4e5d16…`) and its reading of draft 1 (SHA-256 `5f41672b…`). T9's note is version 4 (SHA-256 `b2db7008…`).
- **Source dependencies:** none that ships; for its tests alone, `made-fonts`, `intuence-outline` and `intuence-crypto`.
- **Toolchain requirements:** Rust 1.100.1, edition 2024; the host and `x86_64-unknown-none`; `no_std` outside its tests.
- **Code review:** the Chief Security Architect session's, one AI review, by reading: draft 1's `src` files whole, their tests in part, and then each difference up to draft 9, with the three controls that draft 9 added. For draft 7 it also built both ways of setting accents in a small model of its own, and found no difference in 60,000 made-up lines; that is no test of this code. The coordinating session's, another AI review by reading: draft 1's difference, drafts 3 to 5 with their tests, made-up fonts, harness and controls, draft 6's difference, draft 7's difference whole, the code, its tests and the controls, and every difference from draft 7 to draft 9. Both sessions also read the later change of what is printed, with its tests and its list of types. The change for the text layout: the Chief Security Architect session read the whole of it, with the code around it, ran none of it, and held the ordering of the rules against sorting in a small model of its own; the coordinating session read it whole, with the script of its turn and what changed in the controls. The Founder session's, also an AI session: this change whole, by reading. The change for comparing two places and for the longest line: the Chief Security Architect session read the whole of it, with the two entries, and ran none of it; the coordinating session read it whole, with the entries, the script of its turn and what changed in the tools. The change that brings the release's font: the coordinating session read it; the Chief Security Architect session read it but for the two files of tests on the font, and ran none of it. Both read it as a draft of 2026-12-30, and the code is the same since. No person has reviewed it.
- **Licensing status:** (MIT OR Apache-2.0) AND Unicode-3.0. All code is new. Unicode's licence is for two short lists in `tests/release.rs`, and the library holds none of that data.
- **Test evidence:** 56 host tests, three of them in the example and four in `tests/printed.rs`, with 292 controls, one Kani proof, and the fuzz target `font` with its control `font_finds`. The change that brings the release's font adds 9 tests with 50 controls. What ran for it is in TASKS item 442's own entry, for the reason at this narrative's end.
- **Known external firmware/data dependencies:** none in the library. The font it is for, Noto Sans Regular 2.015 without instructions, lies in `assets/fonts/noto-sans/` with its licence, and the tests read it there.
- **Open-source references consulted (§3):** none. No font code of any project was opened, for reading or for comparing.

## Narrative

The crate reads one font file with TrueType outlines: which drawing a character has, how wide each drawing is, kerning, accents, and the outline of a drawing. It is the only code that ships and knows the format's bytes, so that it can be replaced as a whole (owner item 628). It has no `unsafe`, no dependency, no allocator and no global state, and the caller gives its memory.

**How it was written.** The pages were read first, and what they ask was put into the plan in the project's own words. The code was then written from the plan and the pages, in the project's own structure and names. No sentence, table layout or example of the pages is in the tree. The model that wrote it was trained on public code, and so this entry claims no more than what was opened and what was not. A similarity check proves no independence either (CLAUDE.md §6).

**Microsoft's pages, all under `learn.microsoft.com/en-us/typography/opentype/spec/`,** read on 2026-12-23 between 13:45 and 14:21 UTC. The digits are the first 16 of the SHA-256 of the page as it was served.

| Page | What it is about | Its own date | SHA-256 |
|---|---|---|---|
| `otff` | the file, its directory and its data types | 2024-05-29 | `8f3631c2c966ca9f` |
| `head` | the font as a whole | 2024-05-29 | `bff16ccacd85fd17` |
| `maxp` | how many drawings there are | 2021-10-26 | `ddcd7975fe9534d9` |
| `hhea` | heights, and the number of widths | 2023-01-10 | `0e13e79cad986644` |
| `hmtx` | widths and left edges | 2023-01-10 | `823e395af473747c` |
| `os2` | the heights a designer chose | 2024-05-29 | `f0930338dbf463a1` |
| `cmap` | characters to drawings | 2024-05-29 | `37a0af6d002c37c4` |
| `loca` | where each drawing begins | 2024-03-15 | `398d8722c418b4f5` |
| `glyf` | outlines, and drawings made of parts | 2024-05-29 | `f3d0491fdc3c8404` |
| `ttch01` | what an outline means | 2024-05-30 | `a1b690e40318421e` |
| `chapter2` | what the layout tables share | 2024-07-06 | `23528cbc9f709b4c` |
| `gpos` | placing | 2024-05-29 | `46fff73a138ebd15` |
| `gdef` | the kinds of drawings | 2024-05-29 | `8f41bd25b1b89db9` |
| `kern` | the old kerning table, which is not read | 2024-05-29 | `62dc4fa49ce1203f` |
| `features_ko` | the names of features | 2024-04-15 | `d7a54bdc12735c9a` |
| `scripttags` | the names of scripts | 2026-09-17 | `79300f0fb33e9b4f` |
| `errata` | corrections since 1.9.1 | 2025-03-19 | `6773298241feadec` |

The errata page has three entries. The Chief Researcher session read them and says that none is about a table that this crate reads. This session fetched the page and did not read the entries itself.

**Apple's manual, for one named gap.** Microsoft's pages do not say where a curve passes between two control points in a row: halfway. That is in chapter 1, `developer.apple.com/fonts/TrueType-Reference-Manual/RM01/Chap1.html`, read on 2026-12-23 at 13:47 UTC (`0d1fae5ee4eeffee`). Chapter 6's page on `glyf`, `RM06/Chap6glyf.html`, was read at the same time for contours that begin with a control point (`d8418658fd66ad42`). It says nothing on them, and nothing was taken from it. Such a contour begins at its last point if that one is on the curve, and halfway between the two otherwise, which follows from the rule for two control points in a row.

**The limits,** each with a test on both of its sides: a file of 4 MiB, 64 tables, 64 lists of characters, 256 scripts or features looked at, 32 placing rules, 10,000 points, 256 parts in one drawing, and 8 parts one inside the other. Every loop over what a font names for a line or a drawing takes its steps from a counter of the caller's.

**What a font may do to a letter** (T9's note). Kerning changes the distance to the next letter alone, and leaves each drawing at least half of its own width. The caller says which characters are accents, and only those are moved, whatever the font calls an accent. An accent never goes past a letter to one further back. These rules hold a letter's place, and not what its drawing covers.

**Which of the font's rules for placing are used.** Three of OpenType's kinds: pairs (2), an accent on a letter (4) and an accent on an accent (6), also where a rule of kind 9 leads to one of them. Rules of the other five kinds are left out, and `Placing` counts them. Two of those look at the drawings around them (7 and 8). The Founder session decided on 2026-12-24 that this stays so for Alpha 2, and T9's note of that day says it. What it changes in the release's font is listed before the first release that is not an alpha.

**Accents in one walk.** Up to draft 6 the reader walked back from each accent to its letter, and then added up what lay between the two. That took steps by the square of the accents on one letter: about 500,000 for 1,000 of them. The caller's counter stopped it, but one long pile of accents could use up the steps of all the text that is placed with it. It stands in this change's first two commits, `cac7fc80` and `e1ddf655`, and the third, `014e65f5`, replaced it before any of them was pushed. No program and no image ever used it. The author found it by reading, after every test, control and review of draft 6 had passed over it: the test that counts the steps had two accents. Since draft 7 the line is walked once for each rule and once to put the drawings in their places. What a text can make grow is now tested by its growth:
- **The count:** 2,000 accents may take at most twice the steps of 1,000, over the whole of `place`. Since draft 9 the test also holds the steps themselves, six figures that were worked out by hand. The lines have all accents on the letter, each on the one before, or a rule that passes over nine of ten. The two old functions, each put back by itself, are controls of this test.
- **The judge:** the old way stands in `placing/slowly.rs` for the tests, its two functions word for word. Every line of one to four drawings and 100 long ones have to come out the same, in 7 made-up fonts. The two ways read the rules and place the pairs with the same code, so this says nothing about those.
- **Where they differ:** the new way keeps how far each drawing stands from the last letter, in 32 bits. If one letter's accents go further than that, which takes nearly 2,000 of them in a font built for it, the two put an accent in different places. A test says so.

The same look went over the whole crate for other loops of that shape. For each pair or accent the reader asks each table of a rule until one answers, so the font decides how much that costs. Nothing else grows faster than the text.

**Places that nobody has filled.** A program keeps its places and points in statics, and one byte that isn't 0 puts a whole static into the program's file. So `Placed` and `Spot` have a constant `EMPTY`, all zeros, and a test holds each field to it by its name. The HCI Architect session asked for it.
- **An empty place names drawing 0,** the font's own "missing" one. No character gives that one, which a test asks of every character in three made-up lists. But a program that hands on a place it never filled would have had the font's drawing there, and a font can make it look like a letter. The Chief Security Architect session found that in draft 8, which never ran. Since draft 9 `Font::outline` refuses drawing 0 before anything is read or paid for, and the caller draws a box.
- **What is left as it was:** drawing 0 as a part of another drawing is read, and `Font::place` gives an empty place the width of drawing 0.
- **Where such statics lie** was looked at in the library's own object file, built for `x86_64-unknown-none` with a few statics more. Those of empty places and points had no byte in it, and one beside a number that isn't 0 had every byte. The control changed one field of each constant, and was seen each time. That shows the library's object file and not a finished program: TASKS item 444 looks at that later, in its test 14.

**For the text layout** (TASKS item 445) three things changed after pull request 621. The coordinating session asked for them when it read the layout's plan.
- **`Font::draws_nothing` tells a drawing with no bytes or no contour of its own,** so that a layout can keep a box's room before anything is drawn. A yes means that the outline is empty. Drawing 0 is a yes as well, whatever the font has there, since `Font::outline` refuses it. A no promises nothing: a drawing whose parts are all empty, and a flawed one, show only when the outline is read. The comment on the call says so, and the drawing step needs its box for both.
- **The rules for placing are put in the order of the font's list when the font is opened.** Before, `Font::place` looked for the next one again for each rule, and no step counted that. The results are the same. The font's list decides the order, and not the features that name the rules, and no test had held that. One does now, with three rules in all six orders.
- **Each call of `Font::place` takes at least one step,** so that no text can cause calls that the limit doesn't see. Only an empty line costs more than before. With a counter of 0 the drawings still get their plain widths before the call refuses, also in a line that was placed before. The layout rests on that, so a test holds it now. The HCI Architect session asked for that test, and named its planted fault.

**Whether a place is empty can be asked.** The text engine of TASKS item 445 is to empty its drawing memory after each line. No test outside the two crates could have seen that, since the fields are private and the types print their name alone. So two values of `Spot` here, and of `Crossing` in `intuence-outline`, can now be compared. A place that is the same as `EMPTY` holds only zeros. That doesn't say that it was never used: a control point at 0,0 can have no flag set. The types print as before. The Chief Security Architect session asked for the comparing.

**How long a line can get.** One `advance` is at most 1,114,079 units: a width of 65,535, and 32,767 more from each of 32 rules. So the sum for 1,927 drawings always fits in an `i32`, and for 1,928 it may not. This session had first named 32,769 letters, which counted the widths alone. A test holds both sides of the limit in a font made for it. That no font can do more was worked out by reading the code, and no test shows that.

**A place of 0.** In the tables for placing, a place of 0 names nothing, whether it has 16 or 32 bits. Up to draft 3 the reader followed a 32-bit one to the table that held it. No read could leave the font's bytes by that, and the steps were counted, but a table could have been read as something that it isn't. The author found it while writing a test, after two readings had passed over it. Three other 32-bit places are followed as they stand, and 0 is right in each:
- **A list of characters:** 0 names the table itself. Its first number has been checked to be 0, and only forms 4 and 12 are taken, so that list is passed over.
- **A table in the font's directory:** 0 is the file's start. Tables may overlap anywhere, so this is no special case.
- **Where a drawing begins:** 0 is the first drawing's real place.

**What is printed of a font.** A refusal can carry a table's name out of the font's own list, and there a font can put any four bytes, a command to a terminal among them. So a name is printed only if all four are printable ASCII, and "????" otherwise. No committed version ever printed a table's name as it stood in the font.

**What is printed of a letter.** Whoever has the font can read typed words back from the numbers of its drawings and from their shapes, and widths leave fewer words to choose from. ADR-0024's table of threats says that no type that holds typed words can be printed for debugging. But up to pull request 621 eleven public types of this crate and of `intuence-outline` printed all that they hold, by the `Debug` that the compiler derives. No image linked either crate. The Founder session found two of them, `Glyph` and `Placed`. This session then went through all 19 public types of the two crates and found the other nine. Each of the eleven now prints its name alone. Here those are `Glyph`, `Placed`, `Outline`, `Extent`, `Point`, `Piece` and `Spot`.
- **Seven types here print as before,** because they don't tell which letter it was: `Tag`, `Refusal`, `Measures`, `Placing`, `Font`, `TooMuchWork` and `Flaw`. A flaw says at most that some letter has it.
- **The tests stand outside the crate,** in `tests/printed.rs`. The crate's own tests keep the derived `Debug`, so that a failed one shows its numbers.
- **A new public type fails a test** until somebody has judged it. The test finds the types in the crate's source files and splits them by whether they print their name alone. A test of the HCI Architect session's was the model for it. It doesn't see a type that a macro makes.
- **`Flaw` and `TooMuchWork` have no room for a number.** They come out of calls that work on a letter, so the number of a drawing in one of them would tell the letter. A test holds their sizes, 1 byte and 0. The Chief Security Architect session asked for it.
- **What this can't do:** public fields can still be read, and printed as plain numbers. A list prints one name for each entry, and so its length. What one letter takes from the caller's counter of steps depends on its shape. The text engine has to keep such things in types of its own.

**What the crate asks for outside itself.** Only six named functions may be asked for by a library that programs link. Up to draft 5 this crate also asked for Rust's own stop on an overflow and for its printing of numbers. The coordinating session found that, and draft 5's finished library showed the same. The look of 2026-12-24 found no other in the library's own object file: the crate asks for `memcpy`, `Formatter::write_str` and `from_utf8`. `cargo xtask check` reads the same kind of file, so it can say the same and no more. A generic function, such as `Outline::pieces`, or a very small one is only built where it is used, and is not in that file. So the look builds the library a second time, with a few lines more that use each public one of those once, and it found no other there either. Its control puts back the four old pieces and then plants a fault in a generic function, one at a time. All five were seen, and the fifth only in that second build. Since the change of what is printed, the second build also prints each type that tells a letter, and the look found no other name. Three more controls each put a derived `Debug` back, one here and two in `intuence-outline`, and all three were seen. Neither look sees the `Debug` code that the compiler still derives for the other types, or what a caller's own closure does. TASKS item 448 is to look at both in the finished program.

**How the controls were made complete.** The first list of controls was made by eye, and its header said that each condition had one. The coordinating session found 12 that had none. A small tool, `t442-untouched`, then listed every line with a condition that no control changes, and each such line got a control or a written reason. The Chief Security Architect session read the reasons and found two that were wrong; both lines have a control now. By its version 8, of 210 lines with a condition in the reader, the filler and `blend_shades`, 153 have a control and 57 a reason. Version 7 could not read the script of the controls any more once that had changed, and nobody noticed: so the change of what is printed ran without this look. Version 8 can, and it found nothing missing there afterwards. The tool doesn't see:
- whether a control takes out the whole of a line's condition or a part of it;
- a `continue`, `break` or `return` on a line of its own;
- two lines with the same text in one file as two: one reason holds for both, also for one that is added later. Today that is `_ => None,`, twice in `placing.rs`;
- a read that has to be there: it cannot be taken out, and the controls that shorten what is read stand for those.

**A second reader.** The example `font_lines` prints the font's own measures, widths, points, pair distances and the places of accents. Another session writes a second reader of the same file from the published pages, without reading this crate (TASKS item 447), and the two outputs are compared. Since 2026-12-31 the example can also place whole texts from a list. An error that only shows with more than two characters in a line can be found that way.

**The release's font.** `assets/fonts/noto-sans/NotoSans-Regular.ttf` is Noto Sans Regular 2.015 without instructions, under the SIL Open Font License 1.1, whose text lies beside it. The Founder session fetched both on 2026-12-23. The addresses are in `docs/engineering/DATA_AND_FONT_INVENTORY.md`, the hashes too. This session copied them into the tree on 2026-12-30 and compared the hashes. No byte of the font was changed, also not for a planted fault. No program carries it yet.

**What the text engine relies on in that font** stands in tests, so that a newer version of the font that changes any of it fails:
- `the_font_and_its_licence_are_as_they_were_fetched`: the length and the SHA-256 of both files.
- `each_character_is_drawn`: each character by itself, at 16, 28 and 64 pixels, at each quarter of a pixel, within T9's room and steps.
- `a_text_stays_within_its_steps`: T9's 32 steps for each byte, for the most costly text that was found and for every two characters of a US keyboard. That is a search and no proof.
- `how_far_the_drawings_reach`: what T9's note of 2026-12-23 asks for. The figures stand in that test and in no document.
- `the_characters_lie_in_the_ranges_on_the_list`: a font that brings one more writing fails (T4's note of 2026-12-24).
- `no_place_is_gone_around_the_other_way`: a letter and its accents, filled together, leave no hole.
- `no_pair_moves_its_second_drawing`, inside the crate, in `placing/release.rs`: a condition of the text layout (TASKS item 445).

Two tests that ADR-0024 names are not among them, and need the drawing step: that no typed letter loses anything at the four sides of its line, and that none becomes a box at any size, scale or width.

**Two short lists from Unicode's data,** version 18.0.0, under the licence `Unicode-3.0`, stand in `tests/release.rs`: the font's hidden characters and its accents. They were written from `UnicodeData.txt` (SHA-256 `0736451de439ae7baf1425136617da495e09ee5afbe6e394374db7009ea08950`) and `DerivedCoreProperties.txt` (`09c928886a178fcafd93c29e4bd59073a058e5a100b716d425cb563ab50f68c9`). A script outside the tree found them the same as those files say. The text engine has such tables, but it depends on this crate, so the tests can't ask it.

**What ran** for draft 9, on 2026-12-24 from 00:02 to 00:17 UTC, on an Apple M1 Max, in a copy of `4241a571` with this item's files as pull request 621 has them:
- **The tests:** all 47 passed. Each of those that a control uses also passed alone on the unchanged copy.
- **The controls:** each of the 266 was caught by the test named for it, with the words named for it.
- **The proof:** `a_part_is_all_there_or_nothing` passed in 2.3 s with its build, and with its function changed it failed at the line named for it. Since that turn `proofs.rs` has covers, a line that forbids unsafe code, and one line without a warning. The proof and its control ran again on it through `cargo xtask kani`.
- **The fuzzer:** `font_finds` found its planted failure within 16 s, its build included. `font` then ran 358,088 inputs in 61 s from 4 seeds, and found nothing. That is a first run of this version and no more. The runs of earlier drafts don't count for it.
- **For `x86_64-unknown-none`:** the library was built and its object file read. No test has run on that target.

**What ran for the change of what is printed,** on 2026-12-24 from 04:35 to 04:41 UTC, on the same machine, in a copy of `ea5a50c9`, whose tree is that of `93e2f4d7`, with the changed files as `3c11f836` has them:
- **The tests:** all 51 passed, the 4 new ones by name. Each also passed alone on the unchanged copy.
- **The controls:** each of the 278 was caught by the test named for it, with the words named for it. 12 are new: 7 put a derived `Debug` back, one hides what is still printed, 2 add a public type, and 2 put a number into `Flaw` and `TooMuchWork`.
- **The example** printed the same lines for the good made-up font before and after the change. So nothing changed that the second reader is compared with.
- **For `x86_64-unknown-none`:** the library was built and its object file read, as above.
- **Not in this turn:** the proof, and the fuzz target with its control. Their runs above are from before this change.

An earlier start of the same turn stopped before its first control, because the script of the controls asked for a test that isn't there. Between the two only that script and its pins changed.

**What ran for the change for the text layout,** on 2026-12-24 from 05:24 to 05:29 UTC, on the same machine, in a copy of `a2236551` with the four changed files of `src/` as `e1564da3` has them:
- **The tests:** all 55 passed, the 4 new ones by name.
- **The controls:** each of the 290 was caught by the test named for it, with the words named for it. 13 are new: 6 on `draws_nothing`, 4 on the order of the rules and 3 on the first steps. One older control went with the loop that it was about.
- **The example** printed the same lines for the good made-up font before and after the change.
- **For `x86_64-unknown-none`:** the library was built and its object file read, as above.
- **Not in this turn:** the proof, and the fuzz target with its control. They ran on the same crate later that day, on GitHub for pull request 631 (run 51576458457, second attempt). The proof passed, and its control was caught. `font_finds` found its planted failure, and then `font` ran 1,089,995 inputs in 180 s and found nothing. The coordinating session gave these figures. This session hasn't read the jobs' logs itself.

**What ran for the change that lets two places be compared,** on 2026-12-24 from 17:05 to 17:11 UTC, on the same machine, in a copy of `f66c33bf` with the five changed files of this crate and `intuence-outline` as `526fa624` has them:
- **The tests:** all 56 passed, the new one by name. Each also passed alone on the unchanged copy.
- **The controls:** each of the 292 was caught by the test named for it, with the words named for it. 2 are new: a point at the origin that counts as empty, and a distance that stops at 2²⁰ units.
- **The example** printed the same lines for the good made-up font before and after the change.
- **For `x86_64-unknown-none`:** the library was built and its object file read, as above. The second build also asks whether a point is empty, and the look found no other name.
- **Not in this turn:** the proof, and the fuzz target with its control.

**What ran for the change that brings the release's font** isn't written here. A commit can't hold the result of a turn that tests that same commit, and this text was written before its tests ran. The result is in TASKS item 442's own entry. The change brings 9 tests, and 50 controls of them. 15 older controls of the example belong to it as well, since the example changed. The workspace's `Cargo.toml` builds this crate and `intuence-outline` optimized for tests, since the slowest test took 153.7 s without that on the development Mac, and 2.3 s with it (2026-12-31). The planted faults ran in the plain build, and the tests in both.
