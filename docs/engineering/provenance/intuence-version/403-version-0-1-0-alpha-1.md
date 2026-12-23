# TASKS item 403: the version is `0.1.0-alpha.1`, and the title takes its words from this crate

- **Files:** the repository's `intuence-version.toml`: the version. `src/generated.rs`: the version and its pre-release text,
  both written by `cargo xtask version`. `src/lib.rs`: one sentence of a comment is gone
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-22, from its own plan of the same day; for the
  version `0.1.0-alpha.1.dev`, lane A (Claude Opus 5.6), 2026-12-23
- **Applicable specifications:** Semantic Versioning 2.0.0, for the order of two versions
- **Architecture decision:** the Founder session's rulings on the plan, 2026-12-22 (owner item 440). TASKS item 403's entry
  has them
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the change on 2026-12-22 before it was compiled. No person
  has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests, 10, passed at both versions. The three steps that write the
  format's corpus and the fuzz seeds changed no byte
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The comment said that nothing but the crate's test used the title's words until TASKS item 403. The alpha's pages, the
package's start files and START-HERE.txt use them now.

**The order of the two versions.** By Semantic Versioning, `0.1.0-alpha.1` comes before `0.1.0-dev`, because the two words
are compared by their letters. So the new version is the lower one. Nothing that was read for this change compares two
versions, and no build was published under the old one.

**After Alpha 1, 2026-12-23.** The version is `0.1.0-alpha.1.dev`, so that no build after Alpha 1 calls itself Alpha 1. It is
one line in `intuence-version.toml`, and the two lines in `src/generated.rs` that `cargo xtask version` writes from it. By
Semantic Versioning it comes after `0.1.0-alpha.1` and before `0.1.0-alpha.2`. The crate's 10 host tests passed at it. With
the new version in `intuence-version.toml` alone, `generated_constants_match_the_repository_file` failed. The three steps that
write the format's corpus and the fuzz seeds changed no byte. The coordinating session, an AI session, read this change before
it was compiled, and no person has reviewed it.
