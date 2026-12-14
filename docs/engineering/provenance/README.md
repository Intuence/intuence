# Provenance entry files (CLAUDE.md §6, revision 7.12; TASKS item 360)

Since TASKS item 360 (owner item 552), each task's own part of a crate's provenance is a file of its own, in the crate's folder here. The crate's row in `docs/engineering/SOURCE_PROVENANCE.md` is not edited for it.
- **The row** stays as it stood at the changeover: the crate's record up to TASKS item 360.
- **The files** are its record after that.
- **`cargo xtask provenance-gate`**, part of `cargo xtask check`, reads the row and the files together.

Two tasks that change one crate add two files, which never conflict. Two edits of the crate's one-line row always did.

## Where an entry goes

`docs/engineering/provenance/<crate>/<N>-<short name>.md`:
- **`<crate>`:** the crate's package name, as the first cell of its row names it, for example `xtask` or `intuence-frame`;
- **`<N>`:** the TASKS item, one that the entry's first line cites;
- **the short name:** lower-case letters and digits, in words joined by `-`.

A task that changed several crates writes one file in each crate's folder. This folder holds nothing else but this README.

## The form

```
# TASKS item 358: a short CI run for the public index's files alone

- **Files:** the files the task changed in the crate
- **Authoring agent or contributor:** who wrote it, and when
- **Applicable specifications:** with their revisions and the dates read
- **Architecture decision:** the ADR, or the item's ground
- **Source dependencies:** each crate added, in backticks; or "unchanged"
- **Toolchain requirements:** "unchanged", or what changed
- **Code review:** who reviewed it, or that no person has
- **Licensing status:** "unchanged", or what changed
- **Test evidence:** the tests and controls, and their results
- **Known external firmware/data dependencies:** "none", or each
- **Open-source references consulted (§3):** "none", or each file, its project, tag or commit, licence, date read, reason and the gap it filled

## Narrative

What was done, and its evidence.
```

- **The first line** names the item: `# TASKS item N: <title>`, or `# TASKS items …: <title>` for several.
  - The list before the colon is the entry's own items. It holds nothing but "TASKS item" or "TASKS items" and the numbers, each written out, joined by `, `, ` and ` or `, and `.
  - **No range.** Tasks that landed together write their numbers out, as in "TASKS items 75, 76 and 77", never "75 to 77". A number written out is a claim a reader sees; a range hides the claim at any width (the Founder session's ruling of 2026-12-14, under owner item 440).
  - A row of `SOURCE_PROVENANCE.md` keeps its ranges, as TASKS item 353 reads them.
- **The fields:** first the files the task changed in the crate, then §6's fields but the module's name, which the folder gives.
  - Each stands once, in this order, one to a line. A value may go on over lines indented by two spaces.
  - A field the task left as it was says "unchanged".
  - None is empty or a placeholder such as `-` or `TBD`. A field with nothing to record says so in words: "none", "not recorded".
- **"Source dependencies":** a crate the task added to the manifest is named here in backticks, and the gate takes it as named for the crate.
- **"Licensing status":** the gate reads the licence from the row alone. A task that changes a crate's licence changes its row too.
- **The narrative**, under `## Narrative`, holds what a narrative section of `SOURCE_PROVENANCE.md` holds: what was done, and its evidence. It is not empty.
- **No bare "item N".** Write "TASKS item", "decision item" or "owner item" before the number, or a listed specification's name and clause (TASKS item 353).

## What the gate reads, and what it does not
- **Every file here:** its folder (a crate with a row), its name, its first line, its fields and its narrative, as above. A link, a folder inside a crate's folder, or text that is not UTF-8 is refused. A name that starts with `.` is passed over.
- **What answers for a closed item:** a closed item whose commits changed the crate is answered by "TASKS item N" in the crate's row, or by an entry file of its folder whose first line names the item as its own, before the colon (TASKS items 353 and 360).
  - A mention anywhere else in an entry answers for nothing: in its title after the colon, its fields or its narrative.
  - Another item's work named in passing is not that item's record (the Founder session's ruling of 2026-12-14, under owner item 440).
- **A crate's dependencies:** each named in its row's "Source dependencies" or in an entry's.
- **It does not judge** whether an entry is true, or whether its files are the crate's.

## Who writes them
- **A lane's hand-over** gives each entry's text, with its path. The coordinating session's records pull requests add them.
- **A part of an open item that lands early** gets its entry file as it lands (the Founder session's rule of 2026-12-14, under owner item 440).
- **An item open at the changeover** keeps its narrative where it stands in `SOURCE_PROVENANCE.md`. What it adds later goes here.
