# TASKS item 248: the comment on images with other hashes names both boot proofs

- **Files:** `src/sealed.rs`: the comment at `with_page_hashes`, and no code.
- **Authoring agent or contributor:** lane A, a Claude Code session (Claude Opus 5.6), 2026-12-30.
- **Applicable specifications:** none.
- **Architecture decision:** ADR-0005 Amendment 13, K5 with its note of 2026-12-30, and K6.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** the coordinating session, an AI session, read the change, 2026-12-30. No person has reviewed it.
- **Licensing status:** unchanged.
- **Test evidence:** the crate was compiled with the kernel, 2026-12-30. A comment has no test.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

The function makes an image whose pages are held against a list of hashes that its caller names. The comment said that it was for the one boot proof. Since this item two files call it, and the comment says so: it is for boot proofs alone, in the files that the names gate lists. The kernel's entry for this item says what the second one needs it for.

The room for such images stays four, `PROOF_IMAGES`: three for the proof "sealed image", and one for the check "program from its file".
