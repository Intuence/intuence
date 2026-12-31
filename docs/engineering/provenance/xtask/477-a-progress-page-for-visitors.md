# TASKS item 477: a progress page that a visitor understands

- **Files:** `src/progress.rs`: the page's start, its bar, the alphas, the history, the closed table of specifications, and their tests; `src/requirements.rs`: a row's scope is readable by the page, and the matrix's reader leaves `history.md` out
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-31, from its plan of that day
- **Applicable specifications:** none
- **Architecture decision:** none; the item itself (owner items 654, 656 and 660, and 440 and 615 for the Founder session's two decisions on it)
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read each draft and the forecast of each planted fault before they ran, 2026-12-31. The Founder session, also an AI session, agreed to the page's one link out of the repository, to `history.md` as a file that the matrix's reader leaves out, and to the comment in `docs/ALPHA_PLAN.md`. The owner agreed to the page's top by pictures of it (owner item 660). No person has reviewed the change
- **Licensing status:** unchanged
- **Test evidence:** on one Mac, 2026-12-31, with `main` at 1a547b7e. The change went onto a later `main` afterwards, and of its files only this entry is another one there. All 38 tests of `progress.rs` passed, 29 of them there before, and so did all of xtask's: 1,622 passed and 4 were ignored. `cargo xtask progress` left the page and the badge as they are committed; the page had been written by hand. The website's own reader took the same four figures from the new page as from the old one, and the website's 25 tests passed. Twenty-one planted faults were each caught by exactly the tests named beforehand. Two of the nine new tests had no planted fault in that run: `what_a_real_computer_has_still_to_show_is_said_in_words` and `a_day_is_written_as_a_reader_writes_it`. The first run of the earlier version, whose bar had 32 signs, ended red at two places, both in the new tests: Clippy refused a `repeat(1)`, which is a plain character now, and the helper of `the_alphas_are_the_plans_own` replaced one state twice, so it now begins with the table's last line. How GitHub shows the page is not part of these tests. A local page with GitHub's measures cut the earlier bar off at the same character as GitHub did, and shows this one whole from 360 pixels
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The page's four percentages were shared out so that they add up to 100.0. The bar uses the same rule with 22 characters, and the names under it with a hundred percent, so the older tests of that rule hold for them too. The bar is made of characters in the page itself: a second picture file would have made each change of a requirement a change of code in the merge rule's eyes.

The bar's length comes from GitHub's own page, measured on 2026-12-31. An earlier version had 32 signs, by a guess of what a phone shows, and GitHub cut it off on a phone: the block shares its line with a copy button. On a screen 360 pixels wide, 26 characters fit beside that button. The bar with its lines is 25 wide, and each state's name has a line of its own. A test holds that width.

The days in the history's table have spaces that don't break, so that each stays on one line. In the list of specifications, two revisions repeated the end of the name before them, and the page showed those words twice (SP-14 and SP-19).

Two parts of the page come from other pages, and are read rather than written by hand. The alphas' states come from the table in `docs/ALPHA_PLAN.md`; a state in words that the page doesn't know is refused, with its line. The older counts come from `docs/requirements/history.md`; a line that does not add up, or that says nothing, is refused too. When fewer requirements are done than the history's newest line says, the page is not generated until a line says what happened.

The website reads the page's first table. A test holds that this table stays the first, in the form that the website looks for, and that no other line of the page has that form.
