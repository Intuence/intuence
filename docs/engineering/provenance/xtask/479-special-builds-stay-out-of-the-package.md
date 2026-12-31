# TASKS item 479: a package is refused if a special build's code is in it

- **Files:** `src/package.rs`: `check_no_special_build`, `KERNEL_FILE`, `SEEN_IN`, the call in `build`, and three tests.
  `src/reproducible.rs`: `SpecialBuild`, `SPECIAL_BUILDS`, `special_build_in`, `DEVELOPER_LOADER`, `not_for_testers_in`,
  `check_developer_text`, their calls in `gate` and `check_pair`, three tests and one more case. `src/toolchain.rs`: three
  assertions in the test over all flags
- **Authoring agent or contributor:** the coordinating session (Claude Opus 5.6), 2026-12-31
- **Applicable specifications:** none
- **Architecture decision:** none of its own. The rule is F2 of TASKS item 112, and the Founder session numbered the item
  (owner items 440 and 615)
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** No person has reviewed this change. Two AI sessions have read it. Lane A read `package.rs`, and lane C2 the
  two other files. What they found is mended, and stands below
- **Licensing status:** unchanged
- **Test evidence:** all on 2026-12-31 (macOS, Apple M1 Max, Rust 1.100.1), inside `cargo xtask exclusive`, on a draft with
  the same code. What ran on the commit itself, here and on GitHub, stands in its pull request.
  - **Tests:** all of `xtask`'s tests passed, 1,619, with 4 not run by default, and Clippy had no complaint. Six tests are new
  - **Planted faults on the host:** 16, each caught by exactly the tests that were named for it beforehand
  - **Planted faults with real files:** 6, each refused in the planned words, and without a ZIP file. The package took the
    panic boot's kernel, then the loader in developer mode; a text was put into the loader's file, into the program's, and
    into the ZIP file alone; and the gate looked for a text that the developer loader doesn't have
  - **The package is the same as before,** byte for byte in each of its 13 files, but for the manifest's line with the
    commit. The reproducible gate gave its 57 files as before
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**What was wrong.** Some builds of the kernel and the loader are for tests alone, such as one that panics on purpose. Each has
a text that no other image may hold, and the reproducible gate looks for these texts in the images of a normal build (F2). It
builds the ordinary kernel alone. So nothing looked for them in the files that a tester gets. Lane A found that by reading,
while it planned TASKS item 444. No package had a wrong file: today's has none of these texts, and Alpha 1's published ZIP file
has none either.

**What holds now.** The nine texts are one list. The gate looks for them as before, and says the same words. `xtask package`
looks for them in each file of the package, right before the package is written, and in the ZIP file's own bytes, which hold
every file as it is. The kernel is the one exception: it is a special build itself, the alpha's, and has that one text.

**The loader in developer mode** starts a kernel that nobody signed. It is made by a Cargo feature and not by a flag, and the
gate builds it as one of its images, so none of the nine texts is its. Nothing would have told of it in a package either: it
starts a signed kernel in the same way and says one line more. That was lane A's second find. The package refuses it by a text
of its own. The gate shows that this text is in that loader and in no other image.

**A search that finds nothing has to mean something.** The kernel has to hold the alpha's text, and the loader the line that it
begins with. If either couldn't be seen one day, because a file is packed in another form, the package is refused.

**A special build that comes later** can't be forgotten. Lane C2 found three ways in which it could have been, and each has a
test now: a new flag needs a text, and one of its own; a new Cargo feature of the loader or the kernel needs a text, or a reason
why it needs none; and the gate has to build the loader in developer mode, or it would show nothing of its text.

**What it can't see:** a special build whose text is in no list and which no flag or feature of these three `Cargo.toml` files
makes. A kernel that is built for another program has no text of its own. It is refused when the package is started, since its
check "program from its file" fails.
