# TASKS item 375: the QA tool's three faults from report 8

- **Files:**
  - `developer-tools/alpha-qa/src/groups.rs`: `Examples`, `d5` and the words of a failed and a worked example, with `pages`' new `want`; `page_time` at the five places that print a last page's time; `E4_LIMIT` and E4's words; E3's comment; their tests;
  - `developer-tools/alpha-qa/src/start.rs`: `GRACE` and `not_ended`, with its test;
  - `developer-tools/alpha-qa/README.md`: the plants section, the paragraph on readings, and the `machine` row.
- **Authoring agent or contributor:** lane D (Claude Opus 5.5), 2026-12-17.
- **Applicable specifications:** `docs/engineering/QA.md` (D5, B7, E4) and `docs/design/ALPHA_SCREENS.md` (a failed example's words), as for the crate; no other.
- **Architecture decision:** none. TASKS item 375's plan (`t375-plan.md`, SHA-256 `75780f83ef8f093a1b55d5a8f8b9ab45eedec27996fa5fa88d625ba8168e20ee`), accepted by the coordinating session with choice 1 (b), choice 2 and choice 3; the Founder session numbered the item (owner item 440).
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it. The coordinating session read the diff, D5 against a wrong pass.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:**
  - the tests `d5_holds_each_example_to_what_the_file_was_built_to_show`, `a_last_page_no_reading_fell_on_is_not_measured_not_never`, `a_start_ended_at_its_limit_without_being_asked_says_so` and `e4_is_given_longer_than_the_start_files_own_two_minutes`, each failing on its commit's tree with the old behaviour put back, and passing after it;
  - `cargo test -p alpha-qa` (98 passed), Clippy with `-D warnings`, `cargo fmt --check`, the 31 quick gates and the product-name gate, on the committed tree;
  - a real run on the package of `f9349fd1`: `faults` on `fail-isolation`, `fail-messages` and `fail-seven`, and the `machine` group.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**What was wrong.** QA report 8 ran the whole list with the tool, and the tool counted three faults of its own (`QA_REPORT_ALPHA_8.md`, "The tool's own faults"):

- **D5 on the files built to make an example fail.** D5 held both examples' rows against "Worked" in every start. On `fail-seven`, `fail-isolation` and `fail-messages` it said FAILED, where E6, the test for those files, passed. In report 6 those pages did not read, so the fault did not show.
- **B7's "after never".** A reading of the screen found QEMU's monitor closed, and none fell on the last page. `secs(None)` then printed "never" where the record had its result.
- **E4's "did not end when asked".** E4's start reached its limit of 90 s, where nothing is asked, and the words said it had been asked. The limit was also shorter than the start file's own 2 minutes without a new record line (TASKS item 338), so the tool, not the start file, ended it.

**What changed.** One commit for each fault:

- **D5** (`f51be40e`): D5 holds each example to what its file was built to show. A plant changes only the tally, not the programs, so the record must still say "works" for both, whole and once, as report 8's records showed. The planted example's row must read the screens' page's "FAILED. It did not show what it should. The system went on.", and the other its "Worked" sentence. The package as it is never passes with a FAILED row, and a plant that did not take fails: the test holds both controls.
- **The last page's time** (`cadb850c`):
  - "after 36.1 s" with a time;
  - "came, with its time not measured: no reading of the screen fell on it" where the record has its last line;
  - "never came" only where the record never finished.

  No outcome changes.
- **E4** (`ef887f24`):
  - A start that is still running 20 s after its time limit, with nothing asked of it, is said to have been so.
  - E4 has 180 s, so the start file's own ending comes first. Its words say how it ended, and quote the terminal's last words without judging them, since TASKS item 374 changes them.
  - The README no longer says that E3 and E5 never end by themselves, which has been untrue since TASKS items 22 and 338, and neither does E3's code comment.

**Evidence.** In one turn of the lock, 2026-12-17 04:21 to 04:46 UTC:
- **Before:** each test failed on its commit's tree, with the old behaviour put back and nothing else.
- **After:** everything passed.
- **The real run:**
  - D5 passed on all three files built to make an example fail, and E6 passed;
  - the `machine` group gave 27 passed and 0 FAILED, and E4's start ended by itself;
  - B7 measured its time in that run, 37.4 s, so the words for a time that was not measured are shown by their test alone;
  - no QEMU was left.

The hand-over is `t375-handover.md`, SHA-256 `2e3d51a1206bf12e9c266d4bc41f688261ef316780b09056d5d7e075fb20aeb6`.
