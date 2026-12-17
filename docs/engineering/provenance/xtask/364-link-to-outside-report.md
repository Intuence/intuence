# TASKS item 364: a generated issue links back to the outside report its item came from

- **Files:**
  - `developer-tools/xtask/src/issues.rs` (`THIS_REPOSITORY`, `REPORT_BULLET`, `outside_report`, `outside_reports`, `private_text`'s one exception, `report_problem`, `check_reports`, `live_with`'s first step, and the gate's line);
  - its tests (`issues/tests.rs`), whose fake GitHub can now serve another repository.
- **Authoring agent or contributor:** lane C (Claude Opus 5.5), 2026-12-16.
- **Applicable specifications:** GitHub's REST API for an issue's fields (`html_url`, `repository_url`, `user.type`, `locked`, `pull_request`), and its 404 and 410 answers, as the tool already read them.
- **Architecture decision:** none. TASKS item 364's plan (`t364-plan.md`, SHA-256 `2f9e2477…b9fe`) was accepted with Q1 to Q3 and the coordinating session's two additions. The Founder session let that stand and added a third (owner item 440).
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:**
  - the tests `an_outside_reports_bullet_is_the_one_issue_reference_allowed`, `every_other_issue_reference_stays_refused`, `the_backlogs_outside_reports_are_read_in_order_and_plan_once`, `a_persons_report_is_linked_and_the_plan_goes_on`, `a_report_that_is_not_a_persons_open_issue_here_refuses_with_nothing_sent` and `a_link_from_a_run_in_another_repository_refuses_before_any_read`, with the rest of `issues`' tests and `xtask`'s;
  - the issues gate;
  - the 31 quick gates and `cargo xtask check`.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**Why.** An outside report arrives as an issue through owner item 371's forms. The coordinating session sorts it into `TASKS.md`, and the generated issue was to link back to it (TASKS item 150's entry). The scan that keeps every issue reference out of a public issue refused that link, so it is now an item of its own.

**The form.** One bullet under the item's numbered line, indented four spaces, reading `- **From an outside report:** ` and then this repository's full address for the report's issue: a number from 1, with no leading zero and nothing after it. That whole line alone is spared the reference kind. Every other kind still applies to it, and every other issue reference stays refused, the same address included anywhere else.

**What the reader sees.** The body carries the line as written, so GitHub links the report and puts a cross-reference on it. That may notify the report's participants, as the item intends.

**The repository** is a constant, `THIS_REPOSITORY`, so the gate holds a link to it at pull-request time, before `main`. Its address is public already. A live run in another repository refuses at once when the backlog holds such a link.

**The live check.** Before reading the list or writing anything, the live modes read each linked report and refuse, sending nothing, unless it:
- exists and was not deleted;
- answers as that issue of this repository at exactly the bullet's address, which a moved issue does not, though its old address leads to it;
- is no pull request;
- was opened by a person (`user.type` is `User`, so no bot's issue counts);
- is not locked. One that does not say counts as locked.

A link to a gone, locked or moved report would mislead its reader.

**The limit.** The tool checks that a linked number is a person's live issue here, not that it is the report this item came from. That stays with whoever sorts the report into `TASKS.md`. No session runs the live modes, so the live checks are tested over the fake only, until the first report arrives.
