# TASKS item 247: a header is read only if its digest is the known one

- **Files:** `src/header.rs`, `src/lib.rs` and `src/tests.rs`.
- **Authoring agent or contributor:** a Claude Code session (Claude Opus 5.6), 2026-12-26.
- **Applicable specifications:** `docs/spec/VNBF.md` §4.1, §4.2 and §4.5.
- **Architecture decision:** ADR-0005 Amendment 13, K1's note on which program the first Loader Service starts.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** the coordinating session's, one AI review, by reading: the change, its tests and its planted faults. No person has reviewed it.
- **Licensing status:** unchanged.
- **Test evidence:** one turn on a Mac, 2026-12-27, 01:29Z to 01:33Z: the crate's 80 host tests passed, four new ones among them, and the 2 planted faults were caught.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

`Header::parse_known` takes the first 128 bytes of a file and a content digest. It compares the digest field before it reads any other field, and only then parses the header as `Header::parse` does. K1's note asks for that order, and with one function for both no caller can turn it round. It works no digest out: that the content is what the field says is for whoever verified the file.

`Header::signed_file_len` says how long a signed file is by its header. The digest doesn't cover the two fields that it adds, so this is a claim until `Image::parse` has taken a file of that length. An unsigned header gives nothing.

Nothing that was there before changed.

**On 2026-12-26,** while this part was being written, a search that was started with a wrong place ran outside this part's own folders until it was stopped. It showed names of compiled files, and nothing of a file that is closed to this part's author. The rest of its output was never opened.

**What ran** in that turn, with Rust 1.100.1:

- The crate's 80 tests passed. One more writes a corpus of files and runs only when it is asked for. Clippy passed for the host and for both freestanding targets.
- The crate's object file asks for no function from outside that could panic.
- Two faults, each planted alone, each turned the test red that was named for it beforehand: a digest that isn't compared, and the rest of the header read before the digest is.
