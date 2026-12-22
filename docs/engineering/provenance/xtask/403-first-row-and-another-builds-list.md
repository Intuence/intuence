# TASKS item 403: the package's words for a build, and a start with another build's list of files

- **Files:** `src/package.rs`: `texts`, `texts_of`, `label`, `release_of` and the package's two names, the tests
  `the_first_rows_say_which_alpha_it_is_or_that_it_is_none` and
  `only_an_alpha_s_package_leaves_out_that_it_is_not_for_publication`, and changed tests of the names, of their length and
  of START-HERE.txt's heading. `src/package_test.rs`: the step `refuses_another_build_s_list`, its parts `another_build_s`,
  `named_as_damaged` and `without_its_check`, the test
  `another_build_s_list_has_other_numbers_for_what_a_build_makes`, and the texts of two tests.
  `src/product_name/table.rs`: one entry is gone. `src/kernel_stops.tsv`: two rows are gone and one is new (TASKS item 403's
  entry says why)
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-22, from its own plan of the same day
- **Applicable specifications:** none
- **Architecture decision:** the Founder session's rulings on the plan, 2026-12-22 (owner item 440), and for the label the
  owner's answer (owner item 614). TASKS item 403's entry has them
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the change of the first row whole on 2026-12-22 before it
  was compiled, and the label's part whole the same day, after its tests had passed on a scratch copy and before it was
  committed. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests, 1,354, passed at `0.1.0-dev` and at `0.1.0-alpha.1`, the two new
  ones by name. With the label's part they are 1,355, and they passed at both versions too. Controls: with the table's old
  entry kept, the product-name gate refused and named a file with the row. With an alpha that keeps the label, another build
  that loses it, or a START-HERE.txt that says it in its own way, the label's test failed. `package-test` with the new step
  passed at 9e4df9c2 and with the label's part, on a Mac with QEMU 11.2.0. Neither run shows it on Linux or on Windows
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

`texts` gives the package's start files their words. It takes them from the version crate's one answer, as the kernel's page
does, so the two cannot disagree. The test holds the accepted rows word for word, for Alpha 1 and for the build after it.

**Another build's list.** `package-test` now also starts the package with a `MANIFEST.txt` in which every file that a build
makes has another build's number, as where two packages are unpacked into one folder. The start file must name exactly those
files, start nothing and leave the records as they were. The step has its control in every run: with its check of the files
taken out, the start file names none and goes on past that place. It runs `start.cmd` on Windows, where no test had this
case before.

**The table of the product-name gate** had an entry for the old first row and its gap. The row has another form now, so the
entry had nothing left to change, and the gate refuses such an entry.

**The label.** `label` alone decides, from the kind of build, whether a package says that it is not for publication. An
alpha's does not, by the owner's answer. A build that is no alpha does, and so would a release, of which no package is made
today. The new test builds the package of `0.1.0-alpha.1`, `0.1.0-dev` and `0.1.0-alpha.1.dev`, and compares both names and
both lines with texts written out in it.

**The limit for the names' length** stays where it was. Each file's name must fit under a folder's name that no build has:
that of an alpha with a number of three digits, with the label. An alpha's own folder is 20 bytes shorter now, so without
this a longer file name could have slipped in. The test tries the longest real folder too, which is a `dev` build's.
