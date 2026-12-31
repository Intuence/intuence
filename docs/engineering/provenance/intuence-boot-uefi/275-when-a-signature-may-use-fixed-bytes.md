# TASKS items 275 and 248: the page beside the trusted keys says when a signature may use fixed bytes

- **Files:** `trust/README.md` alone, one new paragraph. No code of the crate changes.
- **Authoring agent or contributor:** lane A, a Claude Code session (Claude Opus 5.6), 2026-12-30.
- **Applicable specifications:** FIPS 204, for the 32 bytes that an ML-DSA signature takes from whoever asks for it.
- **Architecture decision:** ADR-0002 Amendment 8, F2, unchanged; the plan of TASKS items 275 and 248, accepted by the Founder session on 2026-12-30 (owner items 440 and 615), with the Chief Security Architect's conditions.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** the coordinating session, an AI session, read the paragraph, 2026-12-30. No person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** none of its own, since it is a text. The entry of `vnbf-pack` for the same items has the tests of what it says.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**What it says.** The two test keys beside this page may sign with fixed bytes, so that the same content gets the same signature each time. For every other key the signing step refuses them. That takes nothing from the two keys, because anyone can work out their private halves.

**TASKS item 248** landed in the same commit. It changes nothing of its own in this crate, so this entry answers for both items.

**Written on 2026-12-31,** after the change had landed. The provenance gate asked for it once TASKS item 248 was closed.
