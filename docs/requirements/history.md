# How the counts have changed

What the progress page said on a few days, one line each, oldest first. `cargo xtask progress` puts these lines on [`PROGRESS.md`](../../PROGRESS.md), without the last column, and adds today's own counts as "Now". This file holds no rows of the matrix (TASKS item 477).

| Date | What happened | Done | Built | In progress | Not started | All | Counted at |
|---|---|--:|--:|--:|--:|--:|---|
| 2026-11-13 | This page's first day | 49 | 324 | 235 | 999 | 1,607 | c05797c9261d0378233e5236ceea7ec8537f9aa6 |
| 2026-11-23 | In a virtual machine, programs could send each other messages, and the system's own driver could read and write a disk | 58 | 372 | 248 | 1,008 | 1,686 | 5be0030a144515c8790030969774715d61ab52fc |
| 2026-12-18 | Alpha 0 was reached, and not published | 58 | 411 | 284 | 987 | 1,740 | abaacae9c54d8ecd7456a7d313c89590bca3199e |
| 2026-12-23 | Alpha 1 was published for testing | 59 | 411 | 284 | 986 | 1,740 | 5067f4165a294b61fb8901eca0ce244a900ef34b |
| 2026-12-25 | Two requirements went back from done to built: changes no longer wait for a test on GitHub's Macs | 57 | 413 | 297 | 996 | 1,763 | dd10acc59ed52eaf011c3383215b15107160c3e6 |
| 2026-12-31 | New project rules took the project's first steps off the list, three of them done and six built, and brought new requirements. No work was undone | 54 | 417 | 321 | 982 | 1,774 | 4566eb9e3b1ba9c04dfe683a8ad611849651aa78 |

## When a line is added

- **An alpha is reached or published.** Its counts are those of the commit that its file was built from.
- **Fewer requirements are done than the newest line has.** `cargo xtask check` refuses the tree until a line says what happened.
- **Something else moves the counts by much,** and a reader would ask why.

No other change needs a line: the newest one may be older than today's counts.

## What is checked, and what is not

`cargo xtask check` refuses a line whose four states do not add up to its last count, a day that comes before the one above it, a line that does not say what happened, and a count or a commit that is not written as the others are.

It does not look the counts up in the commit that a line names. Whoever adds a line copies them from `PROGRESS.md` at that commit. In November the page was `docs/PROGRESS.md`.
