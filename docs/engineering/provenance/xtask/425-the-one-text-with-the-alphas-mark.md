# TASKS item 425: the package's check knows the one text with the alpha's mark that each start file needs

- **Files:** `src/package.rs`: the line on an ended picture, the check and its tests; `src/package_test.rs`: the judge of the rows that say
  that nothing is wrong, and its controls
- **Authoring agent or contributor:** a Claude Code session (Claude Opus 5.6), 2027-01-01
- **Applicable specifications:** none
- **Architecture decision:** the Founder session's, 2027-01-01 (owner items 440 and 615): a less for two files, with the exact text and count
  for each
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** No person has reviewed this change
- **Licensing status:** unchanged
- **Test evidence:** on the development Mac, 2027-01-02, 01:25Z to 01:36Z: the formatter and Clippy named nothing, and none of xtask's 1,708
  tests was red. Nine planted faults were each caught by exactly the tests named beforehand (Narrative). `cargo xtask package-test` passed in 520
  seconds with QEMU 11.2.0, so the package is built again
- **Known external firmware/data dependencies:** unchanged
- **Open-source references consulted (§3):** none

## Narrative

**The line.** Both start files look for the kernel's line on a picture that somebody ended (this item's entry in `alpha-package`'s folder).
Its last word comes from the kernel itself. Its beginning stands in `package.rs`, and a test holds it to the line that every boot of the
package's kernel has to show. So a kernel that writes it in another way turns those boots red.

**The judge.** `calm_only_behind_the_result` holds which lines of a start file may say that nothing is wrong, and where. It knew three of them
in their order. It asks for four now, the picture's row last and by its own words.

**What the first real package showed.** The check on special builds (F2) looks for the alpha's mark, "alpha: the picture", in every file of the
package but the kernel. That mark stands in the line that both start files look for. So the package was refused, at the end of a turn whose
host tests had all passed. The check had been tested with made-up files only, and nobody had put the real start files through it.

**What the check does now.** It knows one text for each start file, with what stands around it there, and how often it has to be there:
`each_before 'intuence-kernel: alpha: the picture: '` once in `start.sh`, and the whole line in its quotation marks twice in `start.cmd`. It
takes that text out and searches the rest as before. **This asks less of two files than before,** and the Founder session decided it. A start
file is a text, and can't carry the alpha's code. Everything else with the mark is refused there as in every other file. One more of the text
is refused, and one fewer too, since the file would have stopped asking then.

**The ZIP file is asked for more than before.** The check also asks whether the kernel's mark and the loader's text can be seen in the ZIP file at
all, and "at least once" was enough. Now it has to hold each as often as the package's files together do. A draft of some hours, never on `main`,
had left the question as it was, and an older test, `the_zip_file_itself_is_asked`, found it, since the start files have the mark too now and would
have answered for a kernel without it. A test has that very case by its name now.

**The tests and their planted faults.** A new test puts both start files through the check as the build fills them in, for the package that
testers get and for the one of our own typing tests. A second has the ZIP file whose kernel lacks the mark while both start files have theirs. Each
of the first three rows stands for two faults, one for each start file. So there are nine.

| Planted fault | Caught by |
|---|---|
| The mark is right anywhere in a start file, for each of the two | the new test, and both older ones that ask for the refusal of the bare mark |
| The text may be there once too often, for each | the new test |
| The text may be there once too few, for each | the new test |
| The text is right in every other file | the new test |
| The ZIP file is asked only whether the mark is there | the older test on the ZIP file, and the one with the case by its name |
| The package looks for a line that the kernel doesn't write | the test that holds the line to the boots, and both new ones |

**What was not done, on purpose.** The start files could have had the line in pieces, so that the search wouldn't find it. That would have gone
around the check, and nobody would have seen it later.

**Limits, by name.**

- **The check looks for texts.** It finds the alpha's code by a text that is in it, as before, and not by what the code does.
- **A ZIP file whose kernel lacks the mark** still passes if another file in it has one more, as it did before. The files themselves are asked
  first, and `package-test` unpacks the ZIP file and starts what is in it.
- **The judge reads `start.cmd` as text.** It isn't run here.
