# TASKS item 403: the package's texts say which alpha it is, or that it is none

- **Files:** `src/launcher.rs`: `Texts::snapshot` and `Texts::label`, their places in `write`, the test
  `both_start_files_say_first_which_build_it_is` and the test of START-HERE.txt's heading. `src/contents.rs`: the type
  `Label`, `name`, `folder` and `named`, and their tests. `src/START-HERE.txt`: its title and its second line.
  `src/start.sh` and `src/start.cmd`: the first row that each prints. The tests' examples in `src/launcher.rs`,
  `src/contents.rs`, `tests/download_lines.rs` and `tests/start_script.rs`
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-22, from its own plan of the same day
- **Applicable specifications:** none new
- **Architecture decision:** the Founder session's rulings on the plan, 2026-12-22 (owner item 440), and for the label the
  owner's answer (owner item 614). TASKS item 403's entry has them
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the change of the first row whole on 2026-12-22 before it
  was compiled, and the label's part whole the same day, after its tests had passed on a scratch copy and before it was
  committed. Lane D, an AI session too, read the first row of both start files. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests, 116, passed at `0.1.0-dev` and at `0.1.0-alpha.1`, the new one
  by its name, and again with the label's part. `start.cmd` on Windows: eleven starts in one run on CI's `windows-2025`
  (51112325585), on a control branch that is never merged, with the QEMU that this job installed: 11.2.0, the Windows build
  of 2026-12-18. All 54 predictions held. The finished file is the same, byte for byte, with the label's part. That run
  shows no visible window, no question in another language than English, and no other QEMU for Windows
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

START-HERE.txt and both start files began with the product's name, the version and the build. They now begin with the name, a
comma, and which build it is: `Alpha 1 (0.1.0-alpha.1)`, or `not an alpha` with its version. The caller gives those words:
this crate does not read the version. `MANIFEST.txt` keeps the version and the build, as before.

A start's first row ended with "a development snapshot" for every build. That is now a text of its own, `snapshot`, which
only an alpha has, because the words of a build that is no alpha already say it. The rule in START-HERE.txt is
as long as the longer of the two lines above it, as before.

**The label.** Every package said in four places that it is not for publication: in the ZIP file's name, in its folder's, in
START-HERE.txt's second line and in the first line of `MANIFEST.txt`. By the owner's answer an alpha's says it in none of
them. The words for all four stand in one type, `Label`, with two values, so the places cannot disagree. The caller says
which value it is: this crate does not know the kind of build.
