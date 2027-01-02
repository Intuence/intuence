# The requirements matrix

CLAUDE.md §1 makes 100% coverage of approved requirements the completion target, "measured against a versioned requirements matrix". This directory is that matrix. The owner decided its shape on 2026-11-12 (decision items 191 to 196, and items 221 to 223 for three things that building it added), and `cargo xtask requirements-gate`, which is part of `cargo xtask check`, holds it to the rules on this page.

| | |
|---|---|
| Directive revision | 7.14 |
| Version | The matrix is versioned with the repository: a commit's matrix is checked against that commit's directive, ADRs and tree. |
| The figure | Printed by `cargo xtask requirements-gate`, and not written here, so it cannot go stale. |
| Evidence so far | Host tests, QEMU, and guests under KVM in CI. On a physical machine only the system's loader has run: three boots of a rented bench server on 2026-11-20, outside the declared scope (`docs/hardware/records/2026-11-20-latitude-m4-metal-small.md`). The kernel is not shown to have run there, and no row's evidence is that record (CLAUDE.md §74; decision item 233). |
| Review so far | The fields of every row are Claude's judgement. No person has reviewed the matrix, or anything it describes. |

## What a row is

One row for each statement of CLAUDE.md, and one for each decision of an accepted ADR (item 191). The tables here are the only copy (item 192): nothing generates them, and they are changed by hand.

**A statement of the directive** is found by rule, outside fenced code:

- a line of the header that starts with a bold label;
- a body row of a table;
- a list item, bulleted or numbered (a numbered item keeps its number);
- a paragraph that is not a lead-in.

A lead-in is a paragraph that ends with a colon. It is joined in front of each item of the list after it, or of the one paragraph after it: "Implement:" and "- Controller discovery." are the statement "Implement: Controller discovery." A paragraph that is only a bold label joins the paragraph after it. A lead-in with a code block after it is a statement by itself.

**The 67 roles** are statements of §1 too. Since revision 7.14 they are in `docs/engineering/ROLES.md`, which §1 names: each numbered line there is one statement, and its row stands behind the row of the statement that names the file (item 606). Each line of a paragraph before the roles is a statement too. Beside its headings nothing else may stand in that file, and nothing at all but roles behind the first one.

**A decision of an ADR** is a heading `### X1. Title` or `## Decision N: title`, a paragraph `**X1. Title.**` under "Decisions", a row `| X1 | … |` of a table with a `#` column and a "Decision" column, a numbered item under "Approved defaults", or an amendment that holds none of these. Only an ADR whose status is Accepted is read.

A row quotes what it stands for. A statement is quoted whole, so a change to it anywhere is seen. A decision is quoted by its title (item 223): its heading, its question, its leading bold phrase or its first sentence. The gate fails when a statement or a decision has no row, and when a row quotes what its source no longer says.

The specifications, the threat models and ADR-0013's list of boot proofs are cited by rows and are not split into rows. Neither are the decision sheet's items: rows name them (see "Decision items").

## The files

| File | Holds |
|---|---|
| `directive-NN-<name>.md` | The statements of one PART of the directive, in the directive's order. `00` is the header and `21` the final rules. |
| `adr-NNNN.md` | The decisions of one ADR, in the ADR's order. |
| `README.md` | These rules, the directive's revision, the scope changes and the decision items without rows. |
| `specifications.md` | The specifications, standards and protocols the project relies on, each with the rows that rest on it. It holds no rows of the matrix: the progress page reads it (owner item 374). |
| `history.md` | What the progress page said on a few days, one line each. It holds no rows of the matrix: the progress page reads it (owner item 654; TASKS item 477). |

## The columns

| Column | What it holds |
|---|---|
| ID | `H-01` (header), `S33-07` (§33), `P9-01` (the opening of PART IX), `F-12` (final rules), `A05-C4` (ADR-0005's C4; `def4` is an approved default and `Am1` an amendment that is one decision). An ID is never used again: a new row of a section takes the number after the highest that section has had. |
| Requirement | The statement, whole, or the decision's title. A `\|` in it is written `\\|`. |
| Kind | `build`: something to build or deliver. `rule`: a standing rule on how the work is done. `info`: the statement asks for nothing; its row is kept and not counted. |
| Scope | The edition, then the environment its acceptance must be shown in: `both`, `desktop`, `server` or `eng` (the project's own process, tools and records), then `/`, then `host`, `emu`, `virt` or `hw`. `-` for an `info` row. |
| Owner | The number of the one accountable role in `docs/engineering/ROLES.md`. |
| State | See "The states". `-` for an `info` row. |
| Implementation | Paths from the repository's root, separated by `, `. Each must exist. |
| Acceptance | What must pass for the row to be done. A row that is not started may have none (item 195). Many rows share one criterion today: see "Acceptance criteria". |
| Evidence | References the gate can find in the tree, separated by `, ` (item 194). See "Evidence". |
| Env | Where the row's evidence ran: the strongest environment that all of it has run in, of `host` (tests and tools on the development host), `emu` (QEMU's software processor), `virt` (a guest on a real processor under KVM, with QEMU's devices and firmware), `hw` (a physical machine). |
| Review | Who reviewed the implementation: `none`, `agent` (an AI reviewer, recorded in the tree) or `person:<name>`. |
| Limitations | What is missing, or what the evidence does not show. |
| Decided by | The decision items that approved or changed the row. For a decision of an ADR these may be the items that accepted its whole ADR. `-` where the text is older than the decision sheet or no item touched it. |

## The states

| State | Means | The row must have |
|---|---|---|
| `not-started` | Nothing is in the tree for it. For a `rule`: nothing in the tree checks it, though the rule binds. | No implementation, evidence, environment or review. |
| `not-verified` | Something is in the tree, and no evidence for it that the gate can find. | An implementation and acceptance criteria. No evidence. |
| `partial` | Part of it is implemented, with evidence. | An implementation, acceptance criteria, evidence, an environment, and limitations that say what is missing. |
| `built` | Implemented, with evidence, but short of the row's scope or of its acceptance criteria. Evidence from QEMU, for a row whose scope is hardware, is this. | The same as `partial`. |
| `done` | Its acceptance criteria pass within its declared scope (item 193). | An implementation, acceptance criteria, evidence, and an environment at least as strong as its scope's. |
| `removed` | A decision took it out of scope. The row stays (item 196). | The decision item, and a line under "Scope changes" that names the row. |

The coverage figure is the `done` rows over the counted rows, with `built`, `partial`, `not-verified` and `not-started` printed beside it. `info` and `removed` rows are not counted. `partial` and `not-verified` are not in the owner's first six answers. They were added while the matrix was built, from the task's brief ("a requirement with no evidence in the tree is 'not started' or 'not verified'"), and the owner accepted them as decision item 221. Neither counts as coverage.

No kernel, loader or driver row can be `done` today: their scope is hardware, and their evidence is QEMU's and CI's virtual machines.

## Evidence

| Reference | Found when |
|---|---|
| `file:<path>` | The path exists. |
| `test:<file>::<name>` | The file holds `fn <name>(`. |
| `proof:<name>` | `framekernel/src/bootproof.rs` names a boot proof `"<name>"`. |
| `xtask:<command>` | `developer-tools/xtask/src/main.rs` has the command `cargo xtask <command>`. |

- The gate checks that evidence exists. Whether it passes is `cargo xtask check` and the boots.
- `virt` rests on CI's jobs that run `cargo xtask boot-matrix` under KVM (`.github/workflows/ci.yml`). Their results are in CI and in `docs/STATUS.md`, not in the tree's files.
- Under KVM the boot tests forgive three things that QEMU cannot show there, or that assume a software processor's timing: the last two steps of the VT-d pin proof and steps 3 and 4 of the AMD-Vi one (TASKS item 296), a small step of the TSC, and uneven fair shares (`kvm_forgives` in `developer-tools/xtask/src/main.rs`). They also do not ask there that a sender waited for a full virtio-net ring (ADR-0013 Amendment 4). QEMU's software processor proves those. A row whose proofs run in both says `virt`.
- A row whose evidence ran on hardware names its record: a file under `docs/hardware/records/` that holds a table with a row for each of Machine, Firmware, Source revision, Date and Result. The gate reads it. No other file under `docs/hardware/` is a record, the shortlist of machines to buy among them. The first record, `2026-11-20-latitude-m4-metal-small.md` (rental B, a bench server outside the declared scope), is named by no row, and no row is `done` on it (decision item 233).
- `agent` in the Review column means a record of a review covers the row's implementation: `docs/engineering/PRE_MERGE_REVIEW_2026-11-09.md`, `REVIEW_S3-5A_2026-11-10.md`, `REVIEW_S3-5B_2026-11-10.md`, `REVIEW_H2-STACKS_2026-11-10.md`, `REVIEW_T58_2026-11-14.md` (ADR-0008 Amendment 1's rows, D1 to D8, as built by TASKS item 58, and ADR-0013 Amendment 2's row, F9's fix), `REVIEW_T59_2026-11-14.md` (the S33 rows of the NVMe driver as TASKS item 59 left it at `97250ed`), `REVIEW_T63_B1_2026-11-14.md` and `REVIEW_T63_B2_2026-11-14.md` (ADR-0019's rows A3, A5 and Amendment 1, as built by TASKS item 63), `REVIEW_T171_2026-11-27.md` (rows S33-01, S33-10, S39-02, S39-04 and S61-07 as TASKS item 171 changed them), `REVIEW_T92_2026-11-20.md` (row A20-S1, the thread records, as TASKS item 92 built them), `REVIEW_T93_2026-11-21.md` (rows A20-S2 and A20-S3, the pin and the witness, as TASKS item 93 built them), `REVIEW_T94_2026-11-21.md` (rows A20-S6 and A20-S23, the FPU format and its proof, TASKS item 94), `REVIEW_T95_2026-11-21.md` (rows A20-S4 and A20-S5, the moves between the tables of contexts, TASKS item 95), `REVIEW_T96_2026-11-22.md` (rows A20-S1, A20-S2, A20-S4 to A20-S6, A20-S20, A20-S23 and S26-15, the move, its proofs and pinned mode as TASKS item 96 built them, though not its later floor fix), `REVIEW_T97_2026-11-21.md` (rows A20-S8, A20-S9, A20-S23, S27-03 to S27-05 and S27-10, the domains and equal capacity, TASKS item 97), `REVIEW_T98_2026-11-23.md` (rows A20-S5, A20-S7, A20-S10, A20-S23, A20-Am1, S26-07, S27-03 and S27-06, the idle pull, the kick and the ask, TASKS item 98), `REVIEW_T106_2026-11-22.md` (rows A20-S9, A20-S17, A20-S23, S27-04 and S27-10, the hardware's capacity and heat and its proof, TASKS item 106), `REVIEW_T100_2026-11-28.md` (rows A20-S2, A20-S11, A20-S23, S25-09 and S26-08 as TASKS item 100 built them; the eight before it were added to this list by TASKS item 101) and `REVIEW_T99_2026-11-29.md` (rows A20-S7, A20-S10, A20-S23, S26-07, S27-05 and S27-06 as TASKS item 99 built them, two reviews: the change and its answers), `REVIEW_T148_2026-11-29.md` (rows A20-S7 and A20-Am1's two-alone case as TASKS item 148 rebuilt it), `REVIEW_T194_2026-11-29.md` (row A20-S7's kick case as TASKS item 194 rebuilt it), `REVIEW_T203_2026-11-30.md` (row A20-S7's periodic pull, with the processors' ticks spread and the pass-over, as TASKS item 203 built them; two reviews and their answers), `REVIEW_T207_2026-11-30.md` (row A20-S7's kick case as TASKS item 207 placed its wake-ups), `REVIEW_T208_2026-11-30.md` (row A20-S7's count of the looks a stale published word drew, as TASKS item 208's part 1 built it), `REVIEW_T213_2026-11-30.md` (row A20-S7's kick case as TASKS item 213 made its verdict see the placement), `REVIEW_T239_2026-12-03.md` (rows A21-G1, A21-G2, A21-G3 and A05-Am12, the lent display and the stop before the last report, as TASKS items 239 and 242 built them; two reviews and their answers), `REVIEW_T240_2026-12-03.md` (rows A21-G2, A21-G4, A21-G5 and A05-Am12, the first frame a program draws, as TASKS item 240 built it; one review and its answers), `REVIEW_T255_2026-12-03.md` (row A13-Am4, the network card's proof in the verdict, as TASKS item 255 built it; two reviews and their answers), `REVIEW_T244_2026-12-04.md` (rows A05-K5, A05-K6 and A05-K9, the sealed images, as TASKS items 244 and 245, part 2, built them; one review and its answers), `REVIEW_T250_2026-12-05.md` (rows A08-C7, A03-K6, S24-06 and S24-07, the start-up slots and the processor that comes late, as TASKS item 250 built them; one review and its answers), `REVIEW_T274_2026-12-06.md` (row A21-Am1, the framebuffer mapped write-combining, as TASKS item 274 built it at `a016d4f0`; one review and its answers, whose fixes at `3efd6db3` were not reviewed again) in the same directory, or the two reviews of task 18b that `docs/engineering/TASKS.md` records. All are AI reviewers' work. The first read the code as it stood on 2026-11-09 and lists the files no reviewer opened: rows built from those files, and rows for work that came later with no review of its own, say `none`. Code the first review read and that has changed since, the move of the privileged code into the framework crate among the changes, has had no second reading.
- The second step-3 batch's work (memory objects, the kernel stacks' region and its slide, the kernel's random-number generator, events, ports and `clock_read`) is recorded in `docs/STATUS.md` under QEMU's software processor only. Its rows say `emu`, and so does a row that names one of its proofs beside older ones.

## Acceptance criteria

A row past `not-started` has acceptance criteria (item 195), and today most rows share theirs. The gate prints how many different criteria the rows have between them and how many rows the commonest one serves. When the matrix was brought up to the second step-3 batch, the 594 rows past `not-started` had 111 different criteria, and one sentence served 276 of them: "Its boot proofs pass on each declared machine (§74), and each of its negative controls fails the boot." That sentence says where a kernel row must be shown, and not what must be shown for that row. "Implement: Flushes." cannot be judged done by it.

A row gets a criterion of its own when the task that will finish it writes its contract (CLAUDE.md §78). The contract's acceptance conditions name the rows they complete, and each of those rows takes the condition that is its own, in place of the shared sentence. A row whose scope is hardware is not to be marked `done` on the shared sentence alone.

## What the rows do not quote

A row quotes a statement. The directive's headings, its code block (§8's `rust-toolchain.toml`) and its tables' header rows are not statements, and no row quotes them. They are held another way, so that what a row is stays as item 191 decided it: for each PART the gate takes those lines in order, with the fences and the rules between sections, and compares their SHA-256 with the one recorded here. A change to a heading or a code block fails the gate until someone has read it against that PART's rows and recorded the new digest. `00` is the header and `21` the final rules. With the rows' quotes, this holds every line of the directive that is not blank. `roles` is `docs/engineering/ROLES.md`: its headings, which are the only lines there that no row quotes, and then each role's number with its name. A row names its owner by that number alone, so whoever records a new digest there first reads each row whose owner is a number that has another role now.

| Part | Headings and code blocks |
|---|---|
| 00 | df89a344f9e241b8d9aa001f08310f1922240e25a97bb1a73d694d66cc823043 |
| 01 | 9574396467ce88db554ffc3f9463d575fadd2d4a78e739c7e2f9c8ab2f8e252f |
| 02 | 0fc357074d398a6a92b6df22615f45314c45c5218725249180c24150b0e8bf5f |
| 03 | d7c7f44d2d90f2018eed6385aa39505b8a6cea9e4e9a2084e8d8b1144f3695b5 |
| 04 | 0c31aadbb4e67324b30a914452e8fb910f3ae2910c0c95da512ec18a0d316935 |
| 05 | 2140b77afe72fa01aa4932cdadae16700e20cbf334c88a583414f21558acbbc6 |
| 06 | 0727dd4c05d1e5b9d06349d50ea10275424260949f1e0e5ede3f1f11c53db918 |
| 07 | 76eafee36394c6391c5b2645005aa7d409b69ec228a71df1539c7ae7aaf8489d |
| 08 | c1fae620c99305460bdca8acb6ba87ed048b5010af7be38c6bd656d6368a0268 |
| 09 | 82b0285f9a3046002a19fc5f06bd1386050dd1ee2bc01f557c5defb219c84f9e |
| 10 | 0332334d8453b7c9744f2b6d02989dba8eac20c6880b621b3005de136bfba630 |
| 11 | 7e08edbdda7b69aa4fe9f29df35881cd940900621b344903f2a5d54f167b6062 |
| 12 | ba9a64354cfa536144fc4db510b3bafa08f7214027919fc7b174ecd84806fa13 |
| 13 | 7672b9b030938006495901222993d738724455d8bfb74ebb62e86ad386edc551 |
| 14 | 224a445a3fd7c0c441625ad45f722e4665a5fdecdb5bd03c01365a3278345c99 |
| 15 | 37f071277ab5a139f0bd8a81c41771dbf2e55211ea5c3ffab97d0e970ad295c8 |
| 16 | ff95730353156b1a0c4288535e73052866023a6a4e6429980358a1cd61e75fc2 |
| 17 | 3f01f61de978143238058df16eb60f850d0cb390330e486d2b0ddb154051c193 |
| 18 | d895a7c96a72d1ad68833da261c3c2806b6ee843bdffd477b5a49708b7ee694f |
| 19 | 4bc703e94e3122c59df2beb2c93b9a2f0d02109d4d6874472255dcb036f5e5f4 |
| 20 | 85e1453a710b02df34d8760c6d774d407ec4b617b87af3f798d0a69e5e685388 |
| 21 | 6670da65798f7994914b091f524374f1eb2308d2fd8e26efadd7074ffe3caf45 |
| roles | 8cc6a5f840e746332e3472c33f95fa0f2f0f4a4441145144c4b2a298160feee3 |

## The rows that move the figure

Two cells move the figure by themselves. A row marked `info` leaves the count, and a row marked `done` joins the rows that are covered. The gate does not judge either cell, so each takes two edits: the row's own, and its ID in the lists here. A row that is `done` or `info` and is not listed fails the gate, and so does a listed row that is not.

| List | Rows |
|---|---|
| done | H-05 |
| done | S1-03, S5-01, S5-10, S6-01, S6-02, S6-03, S6-04, S6-05, S6-06, S6-07, S6-08, S6-09, S6-10, S6-11, S6-13, S6-17, S6-18, S6-19, S8-01, S8-02, S8-04, S8-06, S8-08, S9-11, S10-04, S10-06, S11-01, S11-02, S12-01, S13-01, S13-12, S13-14, S13-15, S17-03, S17-26, S18-16, S18-17, S59-03, S59-13, S62-01, S62-16, S62-17, S72-08, S73-03, S79-04, S82-19 |
| done | F-01 |
| done | A08-D5, A15-D8, A18-V2, A18-V3, A18-V5, A18-V8 |
| info | H-01, H-02, H-03, H-04, H-09, H-10 |
| info | S1-01, S1-02, S1-75, S1-102, S4-01, S4-02, S4-03, S4-04, S4-05, S4-06, S4-07, S4-08, S4-09, S4-10, S4-11, S4-12, S4-13, S4-14, S4-15, S5-02, S7-01, S12-03, S14-12, S17-24, S49-30, S63-07, S71-12, S77-01, S79-01, S80-02, S81-03, S82-18 |
| info | P9-01 |
| info | F-42 |
| info | A03-K2, A05-F19, A05-G10, A06-F6, A09-H8, A11-N11, A12-C5, A12-C7, A13-R8, A16-Am2, A17-Z11 |

## Decision items

Every answered item of `docs/engineering/OWNER_DECISIONS.md` is named in the "Decided by" cell of at least one row, or is listed here (item 191). `none` means the item asks for nothing that a row could carry. `owed` means its rows are owed: the text that holds its decision is not in this tree yet (the owner accepted this kind of entry as decision item 222).

| Item | Rows | Why |
|---|---|---|
| 18, 145 | none | Each is a permission to download named specifications and test vectors once. |
| 292 | none | The acceptance of an independent similarity check in place of CLAUDE.md §3's read-and-write split, for one test-only fixture (TASKS item 40). A record of a deviation. |
| 22 | none | A permission to push one branch and open one pull request. |
| 23 | none | A comparison of two AMD manuals with AMD's own copies, done once. |
| 70, 161 | none | How pull requests are offered: at 100 commits, and pull request 15 at 76. A rule of process that no statement of the directive or decision of an ADR carries. |
| 350 | none | The rental policy after rental F: one more bench rental (rental G), then a pause until two questions free testing cannot answer can share one rental, or a machine in the declared scope is available. A rule of spending that no statement of the directive or decision of an ADR carries. |
| 351 | none | A confirmation that CLAUDE.md §3 and items 91 to 97 stand: vendor-contributed Linux driver code is read only as a reference, never used directly. It changes no statement. |
| 354 | none | The owner's instruction of 2026-11-22: no more bench rentals, which replaces item 350's pause. Rental I was stopped before anything was bought, and the ledger stays at eight rentals, $6.48. A rule of spending that no statement of the directive or decision of an ADR carries. |
| 356 | none | Where the progress page lives and how it is found: linked from `README.md`, and moved to the repository root by TASKS item 137. A rule of where a generated page is kept, which no statement of the directive or decision of an ADR carries. |
| 357 | none | How the progress page is laid out: clean and clear, with the four states as separate percentages, built by TASKS item 137. A rule of how a generated page reads, which no statement of the directive or decision of an ADR carries. |
| 369 | none | GitHub milestones M0 to M13 and "Server edition", with no due dates, each linking to its exit tests in `docs/ROADMAP.md`. A view of the roadmap, which no statement of the directive or decision of an ADR carries. |
| 370 | none | One GitHub Projects board, created by the owner, that shows the generated issues by state. A view of the backlog, which no statement of the directive or decision of an ADR carries. |
| 371 | none | Issue forms, a pull request template and labels by type and area. A rule of how outside contributions arrive, which no statement of the directive or decision of an ADR carries. |
| 372 | none | A code of conduct, the Contributor Covenant 2.1, with the contact address the owner chose for reports (its note of 2026-11-26). A rule of the project's community, which no statement of the directive or decision of an ADR carries. |
| 373 | none | GitHub Discussions switched on, for questions. A repository setting, which no statement of the directive or decision of an ADR carries. |
| 374 | none | The progress page shows each specification, standard and protocol the project relies on, with its requirement rows by state, built by TASKS item 151. A rule of what a generated page shows, which no statement of the directive or decision of an ADR carries. |
| 380 | none | A decision not to adopt nine proposed test tools and practices (cargo-nextest, static_assertions, trybuild, rstest, mockall, insta, Criterion, cargo-mutants for now, `custom_test_frameworks`) and bolero beyond item 375. No statement of the directive or decision of an ADR carries a tool that is declined. |
| 167, 190 | none | How task 18b and the randomized model of its policy land: through pull request 16. Rules of process. |
| 224–228, 231–236, 343 | none | How rented bench machines are used: the provider, the budget cap, who signs up and holds the credentials, the order of the rentals, how Intuence Operating System boots there (items 231 and 236), what is kept and where, what a bench record may claim, no self-hosted runner, and rentals through Latitude's API (`docs/research/2026-11-12-first-bare-metal-boot.md`); item 343, a second bench board, was accepted and then withdrawn the same day. Rules of process for bench equipment, which ADR-0009 A1 keeps outside the declared scope. |
| 409–413, 416 | none | `AGENTS.md`, the working instructions for every AI tool: the file and its pull request, its code owners, a gate on it (TASKS item 210), a folder's own file, and its first section, "Ethics come first" (item 416, its text accepted by pull request 94's merge). Rules of how agents work in the repository, which no statement of the directive or decision of an ADR carries. |
| 417, 418, 425 | none | When and how the owner switches on TASKS item 150's issue mirror: once TASKS item 215's rename is on `main` (item 425, in place of item 417's "once batch 12 is on `main`"), through the repository variable `INTUENCE_ISSUES_APPLY`, after the first read-only plan is read, with a second run that plans nothing. A repository setting and its steps, which no statement of the directive or decision of an ADR carries. |
| 419, 420 | none | What the public index publishes and when: each records pull request proposes the additions to `files.json`, source and documents only, and one catch-up pull request after batch 12. A rule of publication, which no statement of the directive or decision of an ADR carries. |
| 431–436 | none | The product's name changes again after a trademark search: a chosen name subject to a lawyer's check, kept out of the repository until it is filed; the rename after the lawyer, with pull request 99 closed; `main` unfrozen for batch 13; how the name is written. Decisions of naming and process. CLAUDE.md's header carries the name, and changes with the rename's revision (item 432). |
| 437 | none | Under KVM, a boot may pass when delivery's pulled phase saw no crossing, while each `boot-matrix` run still needs one (TASKS item 221). A rule of a test runner, which ADR-0013's delivery row and ADR-0020's note of 2026-11-25 describe and no requirement row carries. |
| 438, 439, 441 | none | How the sessions work together, with a Founder session deciding on the owner's behalf within limits the owner confirmed (440, the owner's instruction; 438 and 439 decided by the Founder session under it); branch protection on `main`, the owner's setting, with `check` the one required check. The Founder session gives the word for merges to `main` (441, the owner's answer). Rules of process and a repository setting, which no statement of the directive or decision of an ADR carries. |
| 443, 444, 445 | none | Four funding decisions (443), decided by the Founder session under item 440; the authorship facts published (444) and the framekernel credit with VNBF §8's editorial fix (445), the owner's answers. Rules of process and publication, which no statement of the directive or decision of an ADR carries. |
| 448 | none | What an EXE's manifest and sections hold, for the first program (VNBF erratum EX3), decided by the Founder session under item 440. An erratum to the format's specification, which rows S43-01 to S43-13 follow and no statement of the directive or decision of an ADR carries. |
| 449 | none | The new name published in the README, which ends item 436's privacy, before the rename (item 432). A decision of publication, which no statement of the directive or decision of an ADR carries. |
| 451 | none | The downloads for the similarity checks of TASKS item 224, allowed by the owner; no new report for the reserved-memory test crate, decided by the Founder session; and Asterinas's source not asked about until checks 1 to 5 are done. Rules of process, which rows S6-12 and S6-16 rest on and no new requirement carries. |
| 453 | none | The owner's signed statement of how the project was written, published as `docs/AUTHORSHIP.md`. A decision of publication, which no statement of the directive or decision of an ADR carries. |
| 455 | none | The order of work, with a developer alpha first, and which documents-only pull requests need no word of their own (item 430 made more exact). A direction of the work, which no row carries. |
| 457 | none | Six answers on how people use the system: disk sharing, no start without installing, installing without sight, WCAG 2.2 AA as the aim, three languages, and a trial on paper. Aims for rows that exist (§21, §23, §50, §51, §72), which the roadmap's notes to M8 and M9 name. |
| 458 | none | The reference files that the records missed, and Asterinas's framework directory, compared by the CTO session alone: the owner's answer, and an exception to item 94 for this check. A rule of process, as item 451's. |
| 459 | none | The corrected statement of authorship and the seventh comparison report, signed by the owner. A decision of publication, as item 453's. |
| 466 | none | The repository's "Sponsorships" setting switched on, and two lines of the public Sponsors profile corrected to what the alpha will do: the owner's answer. A decision of publication, as item 453's. |
| 467 | none | Pull request 128 merged before its last checks had ended, on the owner's word, and item 430's rule for a file that no build, test or workflow reads. A rule of process, as item 430's. |
| 469 | none | The public site brought up to date under the name Intuence Operating System, and three more monthly tiers on the Sponsors page: the owner's words. A decision of publication, as item 453's. |
| 470 | none | The repository's new address, once the attorney says that the name is fine: the owner's answer. A decision of naming, as item 435's. |
| 472 | none | What the alpha's package changes before it is published: the Founder session's answer. Texts and files of a development snapshot, and no requirement of the matrix changes. |
| 473 | none | A start of the alpha's package that fills a Mac's screen: the Founder session's answer. An option of a start file of a development snapshot, as item 472's. |
| 474 | none | AMD's IOMMU specification kept under its agreement, with stricter rules for reading and quoting it: the owner's answer. A rule of process, as item 458's. |
| 475 | none | The owner's application to register the name Intuence Operating System in class 42, reviewed, confirmed and paid, with the attorney's report on availability still to come, and the owner's go for the repository's rename: the owner's words. A decision of naming, as item 470's. |
| 477, 478 | none | A host finding on GitHub's Mac waived for one merge (477), and wait timing on a slow host ending "not measured", never a pass, with the tester's words for it (478): the Founder session's answers. Rules of merging and of a test runner, as item 437's, which TASKS item 278 and ADR-0013 describe and no requirement row carries. |
| 481 | none | An IPI sent only after the stores it announces are visible, with a gate on the one place that sends it: the Founder session's answer. A rule of the code that ADR-0008's note of 2026-12-06 carries with TASKS item 281, under ADR-0008 C7, whose row does not change. |
| 483 | none | The repository's rename waits for the trademark attorney's result on the name, and still needs the owner's go on the day: the owner's answer. A decision of naming, as items 470 and 475. |
| 484 | none | No task or session is stopped in the middle by the usage limit, and pace does not matter: the owner's words, made a rule by the Founder session under item 440. A rule of working, which no row carries. |
| 485 | none | Ultrareview, an AI review in Anthropic's cloud that only the owner starts, is the deeper review for sensitive batches; a person still signs §3's similarity check, and it is never called a human review: the owner's answer. A rule of review, which no row carries. |
| 486 | none | Ultrareview runs on its free runs only, never on usage credits: the owner's answer, which narrows item 485. A rule of review and of spending, which no row carries. |
| 487 | none | One ultrareview run goes on the root of trust, through draft PR 287, which is never merged; two are kept; and the project's own AI sessions read the rest of the repository in TASKS item 287: the owner's answer, which narrows items 485 and 486. A rule of review, which no row carries. |
| 488 | none | `docs/AFTER_THE_ALPHA.md` is the plan after the alpha, with the changes of items 489 to 492: the Founder session's decision under item 440. A decision of plan, which no row carries until its tasks have ADRs. |
| 489 | none | The interfaces after the alpha are decided by the owner or by the Founder session under item 440, each as a numbered ADR: the Founder session's decision. A rule of process, as item 440's. |
| 490 | none | Typed input does not wait for the SDK's diagnostics interface; ADR-0011 N14's order stands: the Founder session's decision under item 440. It changes no accepted text, so no row moves. |
| 491 | none | What the key-input ADR must say: the Founder session's decision under item 440. Its rows come with ADR-0022. |
| 492 | none | One ADR for text and the first controls, with Arabic designed in from the start: the Founder session's decision under item 440. Its rows come with that ADR. |
| 493 | none | FAT16 from ECMA-107 for the first system partition on QEMU's disk: the Founder session's decision under item 440. Accepting Microsoft's FAT32 agreement stays the owner's, after an attorney. Its rows come with the storage ADR. |
| 494 | none | The installer onto a virtual disk under QEMU, and its name: the Founder session's decision under item 440. Its rows come with the storage ADR. |
| 495 | none | The key-input ADR draft is the one piece that starts now: the Founder session's decision under item 440. A decision of order, which no row carries. |
| 497 | none | How the tester's pages hold TASKS items 269, 282 and 288 in their rows: the Founder session's decision under item 440. Words and layout of a development snapshot's pages, which no row carries. |
| 498 | none | TASKS item 270's roadmap links the page after the alpha and drops "the diagnostics interface first": the Founder session's decision under item 440. It changes no accepted text, so no row moves. |
| 499 | none | Three exact lines of TASKS item 269's start files may hold "wrong", with a control: the Founder session's decision under item 440. An exception to a test of a development snapshot's words, which no row carries. |
| 500 | none | Two exact mark forms, "(expected here)" and "(N of them expected here)", in TASKS item 282's results, with a control: the Founder session's decision under item 440. An exception to the same test, which no row carries. |
| 512 | none | The private key that CI's fuzz findings are sealed to is the owner's alone, with three conditions on making it, keeping a decrypted input and replacing a lost key: the Founder session's decision under item 440. A rule of keys and of process, which TASKS item 290 carries and no row does. |
| 513 | none | Page 1's note "One X is expected in this row." goes from every row once a check has ended not checked: the Founder session's decision under item 440. Words of a development snapshot's page, as item 497's. |
| 514 | none | `supply-chain/*/imports.lock` keeps the imported audit sets' reviewer and publisher fields as cargo-vet writes them, under seven conditions: the Founder session's decision under item 440. A rule of records, which CONTEXT_PROTOCOL §4 and TASKS item 214 carry and no row does. |
| 515 | none | The name's application has not moved forward with the attorney, who was asked to wait, and a second name, kept out of the repository, goes to the attorney's search in classes 9 and 42: the owner's words. A decision of naming, as items 470, 475 and 483. |
| 518 | none | The CPU accounting proof's 10% clause may end "not measured" in the package's test alone, where its 1% clause and busy time held and a sign of a slow host came before it, never a pass: the Founder session's answer. A rule of a test runner, as items 477 and 478's, which TASKS item 295 describes and no requirement row carries. |
| 519 | none | Intuence is the product's name, adopted after the attorney's search of the Trademark Registry: the owner's words. A decision of naming, as item 515. |
| 520 | none | An application for Intuence has been submitted to the registry: the owner's report. A record of a legal step, which no row carries. |
| 521 | none | The name is public, and the rename runs as TASKS item 263 under item 432's contract: the owner's words. A decision of naming and of order, which no row carries. |
| 524 | none | The repository's address becomes `vighnesha-os/intuence`, renamed by the owner on 2026-12-10, in two steps: the owner's words. A decision of naming, which no row carries. |
| 531 | none | The public site says Intuence Operating System now, before the rename runs: the owner's words. Carried out by pull request 328. A decision about the public site, which no row carries. |
| 532 | none | Until the weekly reset on 2026-12-16, no session checks usage before a step: the owner's words. A rule of working for one week, which no row carries. |
| 536 | none | The MIT licence's copyright line becomes "Copyright (c) 2026 Intuence Operating System contributors": the owner's words. A decision on a licence notice, which no row carries. |
| 537 | none | The owner sets `INTUENCE_ISSUES_APPLY`, the issue mirror's switch, after the rename: the owner's words. Carried out by the owner. A repository setting, which no row carries. |
| 538 | none | The coordinating session renames the repository's description, its topic and the project board to Intuence Operating System: the owner's words. Carried out on 2026-12-11. Settings of names, which no row carries. |
| 539 | none | The cloud threads read the units their first passes of TASKS item 287 left unread in areas A, C and E: the owner's words, given in the Founder session. Done the same day. A review's reading, which no row carries. |
| 540 | none | TASKS item 287's review goes to threads in the owner's Claude Project: the owner's words, given in the Founder session. Done on 2026-12-11. How a review is staffed, which no row carries. |
| 541 | none | The owner allows `download.qemu.org` in the cloud Project, so its threads may boot QEMU: the owner's words, given in the Founder session, which set it at the owner's request on 2026-12-11. An account's setting, which no row carries; the boots are evidence under emulation only. |
| 542 | none | The Intel manuals and the NVMe specifications the owner downloaded are used freely by every session: the owner's words, given in the Founder session, read under item 440 as use only, paraphrased and cited by section, kept out of the repository. A decision on documents' terms, which no row carries. |
| 543 | none | Every session reads and works with the 1M context window, and only with it: the owner's words, given in the Founder session, read under item 440 as whole chapters in one pass, no cheaper model for sessions or subagents, and, to carry out that instruction, Opus 5.5's compaction window set to 1M by the Founder session (item 440) and confirmed by the owner. A rule of working, which no row carries. |
| 544 | none | The coordinating session writes a short section in the README on why the system exists, the problems it is built for: the owner's words, given in the Founder session. Carried out by the records change that adds the section. A decision on how the product is explained, which no row carries. |
| 545 | none | No POSIX library and no POSIX ADR is started or proposed until the owner raises it; Rust `std` stays the route: the owner's words, typed in a side chat of the Founder session. A decision of scope on hold, which no row carries; ADR-0014 S6 and row A14-S6 point to it. |
| 546 | none | A fast CI check for documentation-only pull requests: the owner's words, given in the Founder session, then withdrawn by the owner the same day ("Full check, as today"). Item 430 is unchanged, and TASKS item 342 is closed, not started. A decision on CI, withdrawn, which no row carries. |
| 547 | none | The project's main domain is intuence.systems, registered by the owner in their own account: the owner's words, given in the Founder session. A decision of naming, which no row carries; TASKS item 344 moves the public index to it. |
| 548 | none | TASKS item 268, the requirements done as a number, lands at last: the owner's words, typed in lane A's session. A decision of order, which no row carries. |
| 549 | none | The public Sponsors page carries the product's current name: the owner's words, given in the Founder session, which made the change. A public text, which no row carries. |
| 550 | none | The Sponsors page offers no tiers; a sponsor enters any amount, monthly or once, with no default: the owner's words, given in the Founder session. A decision on sponsorship, which no row carries. |
| 551 | none | A change that touches only the public site's tool skips the tests it cannot affect: the owner's words, given in the Founder session, read under item 440 as covering `developer-tools/public-index/` alone, not documents or records, for which item 546's "Full check, as today" stands. A decision on CI, which no row carries; TASKS item 358 makes it lasting. |
| 553 | none | intuence.systems keeps forwarding to the public site at its github.io address, and pull request 422 stays an open draft: the owner's words, given in the Founder session. A decision on the public site's address, which no row carries. Replaced by owner item 641 on 2026-12-26. |
| 554 | none | "Yes, extend it", the owner's answer in the Founder session on 2026-12-16 to "May the hook in your user settings also refuse searches and reads of coverage.rs and coverage/?". The hook refuses them since then (TASKS item 354's entry). A decision on a safety hook, which no row carries. |
| 555 | none | "Yes, install it", the owner's answer in the Founder session on 2026-12-16 to "May I install the tested fix to the hook in your user settings?", after auto mode blocked the Founder session's first attempt (TASKS item 354's entry). A decision on a safety hook, which no row carries. |
| 556 | none | "Wait for the alpha", the owner's answer in the Founder session on 2026-12-16 to "Can we update boot screens in README, or do we wait until our Alpha is reached?". README's screens follow the owner's own start of the alpha's package (`docs/ALPHA_PLAN.md`). |
| 557 | none | "Okay, go ahead", the owner's answer in the Founder session on 2026-12-17 to its account of TASKS item 366's first means: a check on every signing run, before any key is touched, that the signing executable's secret-handling code is the code the checks read, refusing otherwise, and the rule that keeps that code in its own crates. The Founder session had decided that this does not change how a release is signed; the second means, which would, comes to the owner if it is ever needed. |
| 558 | none | "Yes, start it", the owner's answer in the Founder session on 2026-12-17 to "Start QA's full run on today's package once the three open PRs land?". QA's report 8 (TASKS item 258). |
| 559 | none | "Keep MIT/Apache", the owner's answer in the Founder session on 2026-12-17, after a prospective sponsor (not named here) wrote that a permissive licence does not oblige sponsored work to stay public, to "Keep MIT OR Apache-2.0 for now, and take the copyright questions to your attorney?". Item 21's choice stands, reaffirmed. Copyright in AI-written code is uncertain and differs by country; the licence and the registration are reviewed with the attorney around the first public release, together with the trademark and the signing key. The owner replies to the sponsor personally. |
| 560 | none | "Yes, add them", the owner's answer in the Founder session on 2026-12-17 to "Add the two architecture diagrams to ARCHITECTURE.md, with a link from the README?". TASKS item 371. |
| 561 | none | "Yes, start it", the owner's answer in the Founder session on 2026-12-17 to "Start the Verus evaluation (task 149) now with lane B?". TASKS item 149, on item 366's terms. |
| 562 | none | "Yes, after QA", the owner's answer in the Founder session on 2026-12-17 to "Move to Rust 1.100.1 after QA's alpha run, through the usual upgrade task?". TASKS item 372; CLAUDE.md names the compiler in a revision of its own, which the owner sees before it lands. |
| 563 | none | "The keeper", the owner's answer in the Founder session on 2026-12-17 to "Who should change the version pin in QA's restricted file?", after auto mode blocked lane C's search of the second side's closed files. In TASKS item 372's pin commit, the keeper changes the version strings that failing tests name and regenerates the corpus; no session searches those files. |
| 564 | none | "Yes, build this", the owner's answer in the Founder session on 2026-12-17 to "Is this improved diagram the one to build?": TASKS item 371's diagrams as stacked cards with their relationships. |
| 565 | none | "put the architecture diagrams in github pages also", the owner's words in the Founder session on 2026-12-17. TASKS item 377. |
| 566 | none | "Yes, that plan", the owner's answer in the Founder session on 2026-12-17 to "Test the alpha on QEMU 11.2 in report 9, and move our pin after the alpha?". QA's report 9 runs the whole list on QEMU 11.2 as well, as information only; the pin moves after the alpha, in TASKS item 379. |
| 567 | none | "only light", the owner's answer in the Founder session on 2026-12-17 to "Publish the diagrams and the website's Architecture section?": the diagrams in their light colours only. TASKS items 371 and 377. |
| 568 | none | "Pure black", the owner's answer in the Founder session on 2026-12-17 to "Which dark should the band under the blue wave be?", after the owner's request that the light site be pure dark between the hero's blue and the white page. TASKS item 377. |
| 569 | none | "Yes, download it", the owner's answer in the Founder session on 2026-12-17 to "May lane C download Rust 1.100.1's Windows standard library (23 MB, official)?": that one file, through rustup from the official manifest. TASKS item 372. |
| 570 | none | "Yes, publish", the owner's answer in the Founder session on 2026-12-17 to "Publish the website with the black band and the Architecture section?", after the owner saw the screenshots. TASKS items 371 and 377. |
| 573 | none | "Yes, write it", the owner's answer in the Founder session on 2026-12-18 to the Founder session's recommendation on the owner's own question, "Can we have ALPHA_PLAN.md like Alpha 0, Alpha 1, Alpha 2 ...etc. each have what are part of each Alpha build, what do you think?"; then "Yes, push and merge" after the preview. `docs/ALPHA_PLAN.md`, PR 521. |
| 574 | none | "Keep them off", the owner's answer in the Founder session on 2026-12-22 to "Keep usage credits switched off, or turn them back on?". A rule of working, which no row carries. |
| 575 | none | "Yes, start it", the owner's answer in the Founder session on 2026-12-22 to "Should I start the design review now, or wait until after Alpha 1?". What came of it is in items 578 to 603 and in `docs/engineering/DESIGN_REVIEW_2026-12-22.md`. |
| 577 | none | "Yes, change it", the owner's answer in the Founder session on 2026-12-22 to "Should I change it, yes or not yet?": from Alpha 1 on, an alpha's first page says its number. `docs/ALPHA_PLAN.md`; TASKS item 403. |
| 580 | none | Accepted with "Accept all 18" (decision 3): the project's signing keys. Design record before M9; it changes a passage of ADR-0002 and M9-8 in `docs/ROADMAP.md`. |
| 581 | none | Accepted with "Accept all 18" (decision 4): memory beyond the first small version. Its first step comes right after Alpha 1, and its design record before M6. |
| 582 | none | Accepted with "Accept all 18" (decision 5): how programs and services deal with each other. Before ADR-0005's step S4-4. |
| 583 | none | Accepted with "Accept all 18" (decision 6): what is settled before the first public SDK. It changes the interface name in ADR-0011's L10. The rule on unknown values was built on 2026-12-26 (TASKS item 462). |
| 584 | none | Accepted with "Accept all 18" (decision 7): the file format's open ends. Before the first public release. |
| 587 | none | Accepted with "Accept all 18" (decision 10): setting up many machines at once. Design record before M9's screens. |
| 589 | none | Accepted with "Accept all 18" (decision 12): the desktop, in steps that can be finished. The rows that need a graphics driver move to M11; none has moved yet. Changed the same day by item 604. |
| 590 | none | Accepted with "Accept all 18" (decision 13): one page, accepted by the owner, says what the first installable release promises about a person's files. Before M9. |
| 591 | none | Accepted with "Accept all 18" (decision 14): guarding the project itself. A repository's settings and a way of working, which no row carries. |
| 592 | none | Accepted with "Accept all 18" (decision 15): one exact QEMU and KVM machine declared as a scope of its own. Not declared yet; its declaration is a scope change and names its rows. |
| 593 | none | Accepted with "Accept all 18" (decision 16): the order of the alphas. `docs/ALPHA_PLAN.md`; items 604 and 605. |
| 594 | none | Accepted with "Accept all 18" (decision 17): revision 7.14 of `CLAUDE.md`. Item 606, which the rows name; TASKS item 408. |
| 595 | none | Accepted with "Accept all 18" (decision 18): item 70, on the size of pull requests, is retired. A rule of working, which no row carries. |
| 596 | none | The Founder session's F1 (item 440): the run queue holds ready threads only. ADR-0020's S15 and B26 change with the code, after Alpha 1. |
| 597 | none | The Founder session's F2 (item 440): rules for the design of text and controls, from their first line. `docs/AFTER_THE_ALPHA.md`. |
| 598 | none | The Founder session's F3 (item 440): what happens at a start. After Alpha 1, and its full-screen step before Alpha 2. |
| 599 | none | The Founder session's F4 (item 440): seeing a slowdown, and tests that keep testing. How the project tests, which no row carries. |
| 600 | none | The Founder session's F5 (item 440): one design record on locking. Before TASKS item 105. |
| 601 | none | The Founder session's F6 (item 440): records that a newcomer can use. After Alpha 1. How the records are kept, which no row carries. |
| 602 | none | The Founder session's F7 (item 440): three hardware corrections, one of which amends item 247. The rows of ADR-0007 follow with its amendment. |
| 603 | none | The Founder session's F8 (item 440): the owner's words recorded properly. How decisions are recorded, which no row carries. |
| 604 | none | "Yes, move them", the owner's answer in the Founder session on 2026-12-22 to "Should I move Hindi and Telugu out of Alpha 3, or keep them there?". A decision of order: the alphas and the smallest desktop are in English only, and item 457's three languages at the first public release stand. `docs/ALPHA_PLAN.md`. |
| 605 | none | "Yes, approve it", the owner's answer in the Founder session on 2026-12-22 to "Do you approve the new alpha plan, or would you like to change something?". `docs/ALPHA_PLAN.md`, PR 554. |
| 607 | none | "Yes, add TLA+", the owner's answer in the Founder session on 2026-12-22 to "Should I add TLA+ now and leave Isabelle for later, or add both?". TASKS item 409. How designs are checked, which no row carries. |
| 608 | none | "Yes, after Alpha 1", the owner's answer in the Founder session on 2026-12-22 to "Should we start signing right after Alpha 1, […] or would you rather start now?". TASKS item 410. A way of working, which no row carries. |
| 609 | none | "Yes, documents only", the owner's answer in the Founder session on 2026-12-22 to "Should I turn on auto-merge for documents-only pull requests, starting with 554, or keep it off?". A repository's setting and a way of working, which no row carries. |
| 610 | none | "Yes, add the tag", the owner's answer in the Founder session on 2026-12-22 to "Should we keep the history as it is and add one signed tag for Alpha 1, or do you want no tag?". A way of working, which no row carries. |
| 611 | none | "With Alpha 1", the owner's answer in the Founder session on 2026-12-22 to "When should the slideshow go into the README?". It covers `README.md` alone, and item 556 still holds. |
| 612 | none | "You test behalf of me", the owner's word in the Founder session on 2026-12-22, when it had listed the steps to Alpha 1 and the last was "You start it and decide". Claude starts Alpha 1 on the owner's behalf. How an alpha is reached, which no row carries. `docs/ALPHA_PLAN.md`. |
| 613 | none | "Publish without them", the owner's answer in the Founder session on 2026-12-22 to "Should three people outside the project try Alpha 1 before you publish it: yes, three first, or publish without them?". For Alpha 1 alone. `docs/ALPHA_PLAN.md`. |
| 614 | none | "Yes, prepare it", the owner's answer in the Founder session on 2026-12-22, and "Yes, take it out" in the session that built it: an alpha's package no longer says "not for publication". TASKS item 403. |
| 615 | none | The owner's own words in the Founder session on 2026-12-22: "You can take decisions behalf of me, sometimes other roles/subagents/agents waiting for decisions/confirmation/acceptance." Who decides what, which no row carries. |
| 617 | none | "Yes, change it", the owner's answer in the Founder session on 2026-12-22: two sentences of `AGENTS.md`. How the project works, which no row carries. |
| 618 | none | "Yes, merge now", the owner's answer in the Founder session on 2026-12-23: PR 566 merged before its macOS package test had run, and `main`'s own runs at `5067f416` have to be green before Alpha 1 is published. For that pull request alone. |
| 619 | none | "The lock is on" and "Not outside, can we start blog posts on HN Show and in reddut?", the owner's answers in the Founder session on 2026-12-23: Alpha 1's release is locked, and its SHA-256 stands on GitHub alone. A repository's setting and a way of working, which no row carries. `docs/ALPHA_PLAN.md`. |
| 620 | none | "Yes, plan it", the owner's answer in the testing session on 2026-12-23 to "Should Alpha 1's announcement go in GitHub Discussions?". A plan, and not the word to post. |
| 621 | none | "Yes, publish it" and "Yes, it stands", the owner's answers in the Founder session on 2026-12-23: Alpha 1 is published on GitHub once three conditions are met. A release for testing; no row of §76 changes with it. |
| 622 | none | The owner's own words in the Founder session on 2026-12-23: "Now start Alpha 2 and fix these issues and tests must pass". `docs/ALPHA_PLAN.md`; TASKS items 424 and 425. |
| 623 | none | "Yes, add the paragraph", the owner's answer in the Founder session on 2026-12-23 to whether the signed tag may be pushed and Alpha 1's page published: public since 08:09 UTC that day, with one more paragraph. A release for testing; no row of §76 changes with it. |
| 624 | none | "Yes, post it", the owner's answer in the Founder session on 2026-12-23: Alpha 1's announcement goes into the project's Discussions and is pinned there. How the project speaks outside, which no row carries. |
| 626 | none | "Yes, add it", the owner's answer in the Founder session on 2026-12-23: one named tool isn't counted in the coverage measurement. How the project tests, which no row carries. TASKS item 416. |
| 627 | none | "Yes, count it", the owner's answer in the Founder session on 2026-12-23: for Alpha 2 alone, the small-screen half of test D9 counts as passed on a file built for it. TASKS item 425. |
| 629 | none | "Keep the plan", the owner's answer in the Founder session on 2026-12-23 to whether Alpha 2 keeps typing or becomes a smaller one with only the fixes. A decision on the order of work, which no row carries. |
| 631 | none | "Yes, prepare it", the owner's answer in the Founder session on 2026-12-24: a small program is prepared that adds five entries to the coverage measurement's own file. The owner ran it the same day and approved the five with a `yes`. How the project tests, which no row carries. |
| 633 | none | The owner's `yes` under the lines that a small program showed, run by the owner on 2026-12-24: the project's main test command also checks `made-fonts`, the tool that makes the test fonts. How the project tests, which no row carries. TASKS item 442. |
| 634 | none | The owner's `yes` under the lines that a second such program showed, run by the owner on 2026-12-24: the project's main test command also checks `text-tables`, the tool that writes the letter tables. How the project tests, which no row carries. TASKS item 441. |
| 635 | none | "Yes, that was me", the owner's answer on 2026-12-24: the repository's move to the GitHub organization `Intuence` was the owner's own step, so its address is `Intuence/intuence`. A decision of naming, which no row carries. TASKS item 453. |
| 636 | none | "Yes, let it merge", the owner's answer in the Founder session on 2026-12-24: GitHub merges pull request 624, the website's repair, by itself once all its tests are green. How one change lands, which no row carries. TASKS item 453. |
| 637 | none | "Yes, allow it", the owner's answer in the Founder session on 2026-12-24: sessions may delete the compiled files in their own finished test copies, under five conditions. A rule for the development computer, which no row carries. |
| 638 | none | "Wait for Alpha 2", the owner's answer in the Founder session on 2026-12-25: no post on Hacker News or Reddit before Alpha 2 is published, and then the owner is asked again. How the project speaks outside, which no row carries. |
| 639 | none | "Yes, add it", the owner's answer in the Founder session on 2026-12-25 to a preview of the README's slideshow with Alpha 1's screens. It carries out item 611. `README.md`; `docs/ALPHA_PLAN.md`. |
| 641 | none | "Yes, before Alpha 2", the owner's answer in the Founder session on 2026-12-26: the website moves to intuence.systems before Alpha 2 comes out. It replaces item 553. Where the public site is served, which no row carries; TASKS item 344. |
| 642 | none | "Yes, download it", the owner's answer in the Founder session on 2026-12-26: `pin-project-lite` 0.2.19, this one file alone, for Loom's lock. A test tool's dependency, which no row carries; TASKS item 254. |
| 643 | none | "Yes, draft it", the owner's answer in the Founder session on 2026-12-26 on a report to QEMU, which the owner would have posted. Nothing was posted: QEMU's own list has the fault already. No requirement of the system; TASKS item 389. |
| 644 | none | The owner's request in the Founder session on 2026-12-26 to bring the repository's public pages up to date. Documents alone; pull request 663. |
| 645 | none | "Yes, change it", the owner's answer in the Founder session on 2026-12-26 on `AGENTS.md`. How the sessions work, which no row carries; pull request 663. |
| 646 | none | "Yes, merge it then", the owner's answer in the Founder session on 2026-12-27: revision 7.14 of `CLAUDE.md` is merged exactly as accepted with item 606, once all its tests pass. The rows change with the merge itself; TASKS item 408. |
| 647 | none | "Yes, download it", the owner's answer in the Founder session on 2026-12-27: one report of a proof that stopped in pull request 670. A test's report, which no row carries; TASKS item 388. |
| 648 | none | The owner's words to the Founder session and the coordinating session on 2026-12-27: these two may approve or make the downloads that the project needs. How the sessions work, which no row carries. |
| 649 | none | "Yes, draft it" and "Yes, publish it", the owner's answers in the Founder session on 2026-12-30 on a new text for the public Sponsors page. A decision of publication, as item 466's. |
| 650 | none | "After Alpha 2", the owner's answer in the Founder session on 2026-12-30 to "Shall I guide you through […] now?". Signed commits (TASKS item 410) wait until Alpha 2 is published. A way of working, which no row carries. |
| 651 | none | "Yes, both", the owner's answer in the Founder session on 2026-12-30. `AGENTS.md` is changed as shown, and its list of folders may follow the repository's top folders without a new question. A way of working, which no row carries. |
| 652 | none | "Yes, one day", the owner's answer in the Founder session on 2026-12-31. GitHub may keep three unsigned parts of an Alpha 2 candidate for one day, so that Windows tests the exact file before it is published. A step of the release's checks, which no row carries; TASKS items 253 and 275. |
| 653 | none | "everyone must always use Opus latest model with 1M context window", the owner's words in the Founder session on 2026-12-31. It goes further than item 543. How the sessions work, which no row carries. |
| 654 | none | "Yes, before Alpha 2", the owner's answer in the Founder session on 2026-12-31: `PROGRESS.md` becomes a page that a visitor understands. A page of the repository, which no row carries; TASKS item 477. |
| 655 | none | "Yes, with Alpha 2", the owner's answer in the Founder session on 2026-12-31: a better `README.md` is written now and published with Alpha 2. A page of the repository, which no row carries; TASKS item 478. |
| 656 | none | "Yes, it's good", the owner's answer in the Founder session on 2026-12-31 to a preview of the new progress page's top. A page of the repository, which no row carries; TASKS item 477. |
| 657 | none | "Yes, it's good", the owner's answer in the Founder session on 2026-12-31 to the third draft of the new README. A page of the repository, which no row carries; TASKS item 478. |
| 658, 659 | none | "Yes, command line" and "Yes, "Not yet"", the owner's answers in the Founder session on 2026-12-31 on two words of the new README. A page of the repository, which no row carries; TASKS item 478. |
| 660 | none | "Yes, publish it", the owner's answer in the Founder session on 2026-12-31 to a shorter bar on the new progress page, which a phone shows whole. A page of the repository, which no row carries; TASKS item 477. |
| 661 | none | "Yes, switch it off", the owner's answer in the Founder session on 2027-01-01 about GitHub's wiki. A setting of the repository on GitHub, which no row carries. |
| 662 | none | "No, without them", the owner's answer in the Founder session on 2027-01-01 to "Do you know people who could try Alpha 2 before it goes public?". For Alpha 2 alone. `docs/ALPHA_PLAN.md` names it. |
| 663 | none | "Yes, count it", the owner's answer in the Founder session on 2027-01-01 to "May the small-screen test count as passed for Alpha 2 if a specially built copy passes it: "Yes, count it" (my recommendation) or "No, keep it open"?". For Alpha 2 alone. TASKS item 425 names it. |
| 664 | none | "Yes, keep it", the owner's answer in the Founder session on 2027-01-01 to "May Alpha 2 keep the test key for its signature, as Alpha 1 did?". For Alpha 2 alone, and no word to publish. `docs/ALPHA_PLAN.md` names it. |
| 665 | none | "Yes, merge it", the owner's answer in the Founder session on 2027-01-01 to "May I merge pull request 719, the test tool for Alpha 2, into the main version of the project on GitHub?", and then "I've merged it". The app had refused the Founder session's command. How the sessions work, which no row carries. |
| 666 | none | "Yes, count it", the owner's answer in the Founder session on 2027-01-02 to "May the test for too little memory at the kernel's first step count as passed for Alpha 2 if a specially built copy passes it?". For Alpha 2 alone. TASKS item 425 names it. |
| 667 | none | "Yes, register it", the owner's answer in the Founder session on 2027-01-02 to whether the website's new address may be registered for Google's search. TASKS item 344 names it. |
| 668 | none | "Fine as they are", the owner's answer in the Founder session on 2027-01-02 to "Are these sentences fine for testers, or do you want any other words?". For Alpha 2's start file and START-HERE.txt, as far as the sheet names them. TASKS item 425 names it. |

## Scope changes

One line for each approved change to what the product covers (item 196): the decision items, the date, what changed and the rows it touched. A row that a change took out of scope is `removed` and is named here. `A14-*` means every row whose ID starts with `A14-`.

| Item | Date | What changed | Rows |
|---|---|---|---|
| 1–4 | 2026-11-08 | IntuenceFS v0 is a read-only bring-up format that never ships in an approved release. Writing, crash consistency and integrity belong to a successor format with its own ADR (ADR-0006). | A06-* |
| 33–39 | 2026-11-09 | The SDK-only rule reaches every first-party client, not only the GUI: command-line tools, the shell, the terminal, the recovery console and system services (ADR-0011; CLAUDE.md 7.2, §48 and §70). | A11-N*, S48-*, S70-15 |
| 71–76, 81 | 2026-11-10 | Intuence Server is added: an edition of the same release with the full native desktop, a KVM guest as its first platform, administration through the native GUI, and four SDK areas of its own (ADR-0014; CLAUDE.md 7.3). | A14-S*, H-01, S49-26, S49-27, S49-28, S49-29, S74-17, S82-15, S82-16, F-12 |
| 78 | 2026-11-10 | Secure Boot defaults to the project's own keys, enrolled by users and OEMs. The first stage signed by Microsoft waits for an organisation that can hold that signature (ADR-0002 Amendment 1). | A02-B7, A02-Am1, S19-15 |
| 80 | 2026-11-10 | DisplayPort first. HDMI 2.1's high-rate modes wait until their licensing allows an open implementation (ADR-0015 D7). | A15-D7, S36-14 |
| 82–87 | 2026-11-10 | Every device standard is reached through the SDK in three layers, with dangerous operations behind rights of their own. Thunderbolt is part of the USB4 interface, radio drivers wait for a legitimate source, and USB4, Thunderbolt, Wi-Fi and Bluetooth come at M10 on physical hardware (ADR-0015). | A15-*, S31-17, S31-18, S31-19, S35-14, S54-19, S54-20, S82-17 |
| 88–90 | 2026-11-10 | The hardware scope narrows to Intel platforms of 2026 or later and AMD platforms of 2026 or later with Zen 5 or newer cores. Older machines are bench equipment. The kernel names the core generation and never refuses on it, which replaces ADR-0009 H2, and the installer's answer is decided at M9 (ADR-0009 Amendment 1). | A09-*, H-08, S24-18, S24-19, S24-20 |
| 117 | 2026-11-10 | "Administration only through the GUI" becomes "the GUI is always enough, and nothing needs a terminal". Remote desktop must exist before the Server edition ships, and unattended installs apply a signed provisioning document (ADR-0014 Amendment 1). | A14-A*, S48-14, S48-15, S48-16, S48-18 |
| 283–290 | 2026-11-13 | The kernel uses every processor the MADT enables, whatever the count: per-processor state is sized at discovery and no processor count is compiled in, which replaces C6's 64 indexes (ADR-0008 Amendment 1). | A08-C6, A08-D1, A08-D2, A08-D3, A08-D4, A08-D5, A08-D6, A08-D7, A08-D8 |
| 295–299 | 2026-11-14 | The whole operating system as SDK reaches the host tools and the layers above the kernel. The host tools become libraries that `xtask` calls, and the Developer SDK once Intuence Operating System hosts its own builds; §49 gains Intuence UI, Windows and display, Desktop shell, Settings, Time and Developer tools; the shell has no private interface; and a module shared between SDK domains gets a first-party interface (ADR-0011 Amendment 4; CLAUDE.md 7.9). | A11-T1, A11-T2, A11-T3, A11-T4, A11-T5, S49-32, S49-33, S49-34, S49-35, S49-36, S49-37, S49-38, S70-17 |
| 301–307 | 2026-11-14 | ACPI 6.6 is implemented as everything it asks of the operating system on x86-64. Its content for Arm, RISC-V and LoongArch processors and the compilers for ASL and the data tables' language are out of scope; the firmware's AML runs in a user-mode service; and no ACPI row is done until a machine in the declared scope runs it (ADR-0019). | A19-* |
| 316 | 2026-11-20 | ADR-0013 Amendment 3 ends. TASKS item 73 makes a reclaim whose shootdown stalls ask again instead of losing the stack, and the change that lands it (`c548658d`) removes `cargo xtask`'s report of lost stacks and its second run on the oversubscribed software-processor machines: a lost stack fails the boot on every machine (R8). | A13-Am3 |
| 517 | 2026-12-09 | The images are the same bytes whatever Linux or macOS host builds them. Windows hosts are outside that, because Cargo 0.101.0 hashes each path package's folder as text with the host's separator into `-C metadata`, until a §15 toolchain upgrade shows that Cargo has changed (TASKS item 294). Release and tester images are built on Linux. | S75-05, S75-06, S75-07 |
| 606 | 2026-12-22 | Revision 7.14 of the directive takes out two lists: §84's sixteen first steps, whose work other rows hold, and §85's fifteen fields of a report, in whose place stands one short form (row S85-17). No part of the system leaves the scope. | S84-01, S84-02, S84-03, S84-04, S84-05, S84-06, S84-07, S84-08, S84-09, S84-10, S84-11, S84-12, S84-13, S84-14, S84-15, S84-16, S85-01, S85-02, S85-03, S85-04, S85-05, S85-06, S85-07, S85-08, S85-09, S85-10, S85-11, S85-12, S85-13, S85-14, S85-15 |

## What the gate checks, and what it does not

`cargo xtask requirements-gate` fails when:

- a file here is not a table with the columns above, or a cell holds a value the column does not allow;
- a row has no owner, or an owner that is not one of the roles in `docs/engineering/ROLES.md`;
- §1 does not name that file or holds a role itself, a role's number there is not the next one, or its headings, or its roles' numbers and names, are not as the digest `roles` records them;
- that file holds a line that is no role, no heading and no plain paragraph before the roles;
- §1 gives a role's number with another name than that file does, or §1 or the file's title says another count of roles than the file has;
- an ID is used twice, or a row is in the wrong file or out of its source's order;
- a statement or a decision has no row, or a row quotes what its source does not say;
- a row's state lacks what the table of states asks for, or names an implementation or evidence that is not in the tree;
- a row is `done` on evidence from a weaker environment than its scope, or says its evidence ran on hardware and names no record the gate can read;
- a row is `done` or `info` and the lists above do not name it, or they name a row that is not;
- a heading, a code block or a table's header in the directive is not as its PART's digest records it;
- an answered decision item is neither named by a row nor listed above, or a row names an item the sheet does not hold as answered;
- a `removed` row is not named by a scope change with its item;
- the revision at the top of this page is not the directive's;
- it read no row at all.

It does not check:

- whether an owner, a scope, a kind, acceptance criteria or a state is the right judgement. The figure moves with the kind and the state, and there it rests on review that has not happened: the lists above make such a change a second, visible edit, and no more;
- whether a row's criterion is its own: most are shared (see "Acceptance criteria");
- whether evidence passes, where it ran, beyond a hardware record's form, and who reviewed a row;
- whether the rows were read again when a role got another number. A role that is taken out, put in between or given another place turns the digest `roles` red, and the gate asks for that reading. It cannot see whether somebody did it before they recorded the new digest;
- whether the body of an ADR's decision changed under an unchanged title. The owner accepted this limit as decision item 223: whoever changes an ADR's decision brings its row up to date by hand.

## Changing the matrix

- **The directive changes.** The gate names each new statement, with the first cells of its row, and each row whose statement is gone. Change the quote of a statement that was reworded. Delete the row of a statement that was deleted, unless a decision took it out of scope: then mark it `removed`. Then change the revision at the top of this page.
- **An ADR is accepted or amended.** Add a row for each new decision to its `adr-NNNN.md`, or add the file.
- **The owner answers a decision item.** Name it in the row it decided, or list it above.
- **Work lands.** Change the row's state with the cells that state needs, and give the row the criterion its task's contract writes for it (CLAUDE.md §78). A row that becomes `done` is added to the list of done rows above.
- **A row's state changes, or the roadmap places a row or gives a milestone's state.** Run `cargo xtask progress` and commit `PROGRESS.md`, at the repository root, with the change: `cargo xtask check` refuses a page that is not the one the tree generates.
- **An alpha's state changes in `docs/ALPHA_PLAN.md`'s table.** The page names the newest published alpha and the one being built, so do the same. When an alpha is reached or published, also add a line to `history.md`, which says how.
- **Fewer rows are `done` than `history.md`'s newest line says.** Add a line there that says what happened: the page is not generated without one.
- **A heading or a code block of the directive changes.** Read the change against that PART's rows, then record the digest the gate prints.
- **Something runs on a machine.** Write its record under `docs/hardware/records/`, with the machine, its firmware, the source revision, the date and the result, and name it in the rows it is evidence for.
- **A state never goes up on memory.** It follows what the tree shows: `docs/STATUS.md`, the boot proofs, the tests and the gates.
