# TASKS item 408: the directive's roles are read from a file of their own

- **Files:** `src/requirements.rs`: the reader of `docs/engineering/ROLES.md` and its tests; `src/product_name/table.rs` and `src/product_name/tests.rs`: two entries for one sentence and their test
- **Authoring agent or contributor:** the coordinating session (Claude Opus 5.6), 2026-12-30, from its plan of that day
- **Applicable specifications:** none
- **Architecture decision:** revision 7.14 of the directive (owner items 606 and 646); the item itself (owner items 440 and 615)
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** lane C2 (an AI session) read the change on 2026-12-30 and found eight things. Seven were mended, and at a second reading that day it found five smaller ones, which are mended too. The eighth, a name of another company's product that passes in every file, is older than this change and is owed. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** eleven new host tests. Planted faults in the code and in the directive's texts, and the whole `cargo xtask check` on the code that landed: their results are named in its pull request
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

Revision 7.14 moves the 67 roles out of §1 into `ROLES.md`. The requirements gate reads each of them, and the paragraph before them, as a statement of §1 with a row of its own, in the place where §1 names the file. Its headings go into a digest, and every other line there is refused. So nothing can be said beside the roles without a row, or in a heading without a new digest.

A row names its owner by the role's number alone. So each role's number and name go into that digest too, and a role that is taken out, put in between or given another place is told. The gate also holds the numbers that §1 gives to the names in the file, and the count that §1 and the file's title give to the roles that are there. It can't see whether somebody read the rows again before they recorded a new digest; the matrix's README says so.

A line of the directive or of `ROLES.md` is a heading only if a space follows its one to six `#`, as Markdown shows it. Before, `#40 to #67 are advice.` would have needed a new digest and no row.

The product-name gate keeps the one sentence of the directive's history that has two earlier names, whole and in that file alone.
