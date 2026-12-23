# TASKS item 393: the package's folder has a name of its own, without the version

- **Files:** `src/contents.rs`: `name`, which is now the ZIP file's alone, `folder`, `named`, and the test
  `the_folder_s_name_says_the_same_with_a_word_for_the_version`. `src/zip.rs`: a comment. `tests/start_script.rs`:
  `unpack`, `command_in`, `parts_of_another_build`, and the tests
  `two_builds_unpacked_in_one_place_are_two_folders_and_each_starts` and
  `one_file_left_from_another_build_is_not_started`
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-22, from lane C2's plan of the same day
- **Applicable specifications:** none new
- **Architecture decision:** the Founder session's rulings on the plan, 2026-12-22 (owner item 440). TASKS item 393's entry
  has them
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the whole change on 2026-12-22 before it was compiled. No
  person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests, 112 passed, the three new ones by name. Controls: with the commit left out of
  the folder's name, and with the start file's check made to pass always, the test meant for each failed
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

One text named both the ZIP file and the folder in it. Every file's name in the ZIP stands under the folder's, and the ZIP
takes none over 100 bytes, so a version a few bytes longer would have stopped the package. The folder's name now has a word
in the version's place, and the caller gives that word: this crate does not read the version.

**The 100 bytes.** Nobody recorded why the limit is 100. The comment beside the check now says that, with the commit it came
from and what the code itself needs.

**The start file's tests.** Two builds of one alpha, unpacked in one place, are two folders, and each starts. A build
unpacked over another's folder, with one of the old files left there, is not started, and the refusal names exactly the files
that do not fit the list. `start.sh` itself is unchanged: it compares the files with `MANIFEST.txt` and never the list
itself, so a list left over from another build shows as six other files that do not fit it. These tests run `start.sh` in
each shell that the host has, with a small program in QEMU's place. `start.cmd` is not in them.
