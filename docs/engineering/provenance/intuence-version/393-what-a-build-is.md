# TASKS item 393: the version crate says whether a build is an alpha, and which

- **Files:** `src/lib.rs`: `STAGE`, `Stage`, `Words`, and the test `the_folder_and_the_title_agree`. The repository's
  `intuence-version.toml`: a comment beside the version. `src/generated.rs` does not change with a comment
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-22, from lane C2's plan of the same day
- **Applicable specifications:** none
- **Architecture decision:** the Founder session's rulings on the plan, 2026-12-22 (owner item 440). TASKS item 393's entry
  has them
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the whole change on 2026-12-22 before it was compiled. It
  adds no `unsafe`. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests, 10 passed, the new one by its name. Control: with `alpha.1.dev` taken for
  Alpha 1, that test failed. The kernel is built with this crate, and both kernels came out byte for byte as before
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The name of the package's folder and the title that a tester sees both have to say whether a build is an alpha, and which.
If each read the version for itself, they could disagree. So the crate reads the version's pre-release text once, when it is
compiled, and gives one of three answers: an alpha with its number, not an alpha, or a release.

Only `alpha.` and a number from 1 is an alpha. Every other text is not, so a text that nobody planned for never passes for
one. A number that starts with 0 or does not fit 32 bits is no alpha's, and none of the texts makes the rule panic.

`Stage::folder` gives the folder's word and `Stage::title` the title's. A release has neither yet, because nobody has
decided them. In this change the title's words had no user but the crate's own test. The title takes them from here since
TASKS item 403.
