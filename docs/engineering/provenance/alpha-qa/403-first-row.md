# TASKS item 403: QA's tool wants the first row that belongs to the package's own version

- **Files:** `src/screens.rs`: `Screens::expect_version`, `title` and `title_problem`, what `parse` reads for them, the two
  checks that use them, and the test `the_first_row_is_the_one_of_the_packages_version`. `src/groups.rs`:
  `manifest_version`, `version_words`, their use at the start of a run, and two tests. `src/start.rs`, `src/letters.rs` and
  `tests/real_run.rs`: samples and comments. `tests/fixtures/page1.txt`, `page2.txt` and `page2-one-letter.txt`: the first
  row. `README.md`
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-22, from its own plan of the same day
- **Applicable specifications:** none; the rows are those of `docs/design/ALPHA_SCREENS.md`
- **Architecture decision:** the Founder session's rulings on the plan, 2026-12-22 (owner item 440), and for the label the
  owner's answer (owner item 614). TASKS item 403's entry has them
- **Source dependencies:** unchanged. The tool does not use the version crate, so that it stays a check of its own
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the change of the first row whole on 2026-12-22 before it
  was compiled, and the label's part whole the same day, after its tests had passed on a scratch copy and before it was
  committed. Lane D, an AI session too, read the change of the first row twice that day, by reading only, and found both
  faults that the narrative names. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests, 102, passed at `0.1.0-dev` and at `0.1.0-alpha.1`, the three new
  ones by name, and again with the label's part. Control: with the rule for another alpha and for a release taken out, the
  first of them failed, at `0.1.0-alpha.2`. No run of the tool on the finished package belongs to this evidence
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The tool let every number in the pages' first row differ, so it would have passed a page with another version. It now reads
the version in the first line of the package's `MANIFEST.txt`, and wants the one row that belongs to it, letter for letter:
the blocks' row for the alpha that the screens' page shows, or the page's row for a build that is no alpha, with that
version at its end.

**A wrong pass, found before the commit.** The first draft gave every other version the row of a build that is no alpha. So
a page that calls Alpha 2, or a release, "not an alpha" would have passed. Lane D found it by reading. Now no row is right
for such a package, or for one that names no version: each page fails, and the problem says that the screens' page shows no
first row for it. Whoever makes the next alpha has to change the screens' page first.

**The results** have a line with the version and the row that is right for it, before any page is judged. So a package of the
wrong version is seen there, even where every page is right for it.

**Hand-made rows.** The first row of the three samples was changed by hand to Alpha 1's. They were read from real pages
before, and stay hand-made until a later run replaces them.

**The README** said that a package with a planted fault goes when its copy is deleted. QA's script takes the package out of
the copy first, and the tool unpacks it into its results, so both stay until someone deletes them. Lane D found this by
reading, and the README says so now. It also says that only a build that is no alpha has "not for publication" in its names,
so a package planted at an alpha's version has no such words of its own. QA's script puts them in the name of each package
that it takes out.
