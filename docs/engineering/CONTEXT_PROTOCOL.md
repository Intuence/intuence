# How the sessions work, and what they have learned

Read this at the start of a session, after [`AGENTS.md`](../../AGENTS.md). Intuence Operating System is built by several AI sessions at once, and no session remembers another's work. What one learns must be here or in another record, or it is lost (CLAUDE.md §79).

- **Which text decides:** [`CLAUDE.md`](../../CLAUDE.md), then `AGENTS.md`, then this file. Where they differ, the lower one has a defect: say so.
- **Where the rules come from:** items 438 and 442 of [`OWNER_DECISIONS.md`](OWNER_DECISIONS.md) for §1 and §2, and the record named beside each lesson of §5. Sessions are named here by their duties only.

## 1. Who does what (item 438)

The 67 roles are in [`ROLES.md`](ROLES.md), which `CLAUDE.md` §1 names and which is part of it. A contract names the roles it uses, and a session reads those before it starts.

| Session | Its duty | Its roles, by their numbers in `ROLES.md` (TASKS item 284) |
|---|---|---|
| The owner, a person | Everything item 440 keeps with them: spending, legal acts, a person's sign-off, what is said in their name, account settings, decisions they made in person, and acts that cannot be undone | None of the 67, which §1 gives to Claude. It holds the decisions §1 reserves to the owner |
| Founder | Decides for the owner within item 440's limits, the word for a merge to `main` among them (item 441). Its decisions are recorded as its own, never as the owner's | None of the 67. It decides what §1 reserves to the owner, within item 440's limits |
| CEO | Funding, the market, the name, and what is said outside | None: its duties are outside the 67 |
| CTO | The technical picture, risk and estimates. It says when a record reads stronger than its evidence, and holds the brief for an outside human reviewer | None named in its records |
| Coordinating (Architects) | Gives out owner-item and TASKS numbers, rules on contracts, clears pieces, and asks for merges | 1, 2, 3, 19, 23, 28 and 51: the roles §1's first sentence names, but for 16, among them five of the six that §1 routes decisions through |
| Chief Security Architect | Rulings on every contract that touches a security boundary, in both editions, before it is cleared; the system threat model and the security findings register (§58). Documents only. Started by the Founder session on 2026-12-07 | 16 |
| Keeper, one for each batch | The only session that merges into a batch branch (`land/*`) and pushes it | None named in its records |
| Lanes and task sessions | One piece at a time, from its contract to its hand-over | Those of the piece in flight. Lane D also holds QA, a duty of its own beside the 67, which item 456 added and §1 names |
| R&D Lead | Prototypes and measurements for the Founder session, on branches of its own that are never merged. It never reads another system's source | None named in its records |
| Chief Researcher | Reads specifications and vendors' documents, and keeps the research ledger and the standards baseline's weekly sweep. It writes no Intuence Operating System code (§3) | 27, under role 67's rules |
| HCI Architect | How people and Intuence Operating System work together: the screens' words and the interaction paper, in documents only (item 456; TASKS item 259) | 20, as the Founder session reads it (2026-12-07). Item 456 made it a role of its own beside the 67, which §1 names. For the draft of ADR-0022 (owner item 495), also 14 and 61 |

- **The lanes' pieces in flight** (2026-12-07): lane A has TASKS item 103, roles 5 and 53; lane B item 269, role 48; lane C item 283, roles 25 and 45; lane D item 258, roles 24 and 32, with QA. No contract named its roles then, so these are the coordinating session's reading of each piece's subject, and they change with the pieces. From revision 7.14 of the directive on, each new contract names them, in the field "Source ownership" of [the template](TASK_CONTRACT_TEMPLATE.md).
- **Roles no session holds** (2026-12-07): 4, 6 to 13, 15, 17, 18, 21, 22, 26, 29 to 31, 33 to 44, 46, 47, 49, 50, 52, 54 to 60, and 62 to 67.
- **Anyone may ask anyone.** Only the role that owns a decision or a record makes it or writes it.
- **Decisions are asked from one place.** A lane asks the coordinating session, which puts them to the Founder session as a numbered list.
- **A report of someone's word is not that word.** Whoever acts on it first reads it where it was given.
- **Anything said to a funder, a lawyer or the public** goes through the CEO session and the owner in person. Legal research drafts questions for a real lawyer, and is never called a legal review.

## 2. The rules of working together (item 442)

1. **One task, one number, one owner.** No work starts without a TASKS number and a contract, and a lane holds one piece in flight.
2. **One way up:** a lane to the coordinating session, to the Founder session, to the owner. The CEO and CTO sessions report to the Founder session (items 438 and 440).
3. **Read before you write.** Read the repository and the other session's messages first. Then send one message that says whether a reply is needed, and wait for the reply before sending another.
4. **One report form,** of at most twelve lines: Done, In flight, Blocked on, Next, Not verified.
5. **Report at fixed points:** a cleared piece, a merged batch, and each weekly reset.
6. **The machine's turn is one at a time:** the keeper's gates first, then the lane on the critical path, then the rest.
7. **At most four lanes and one keeper,** and none is started for funding's sake.
8. **A task session ends when its task is on `main`.** The owner agrees to each list of sessions to archive.
9. **The repository is the record.**
10. **Be truthful, and stop when unsure.**

**The week** runs from one usage reset to the next (item 484). Pace does not matter, and the whole weekly limit may be used early. The one rule is that no task or session is stopped in the middle by the limit. Before each step, a session reads the weekly figure and the 5-hour figure:

- **Below 80%:** a new task may start.
- **From 80% to 88%:** no new task starts. A task in flight goes on only if it can finish; otherwise it stops at a clean point.
- **At 88% or more:** no new step starts. Steps in flight finish, and each session stops at a clean point.
- **In the 5-hour window,** the same figures mean a pause until that window resets, not a stop.
- **Above 80%,** at most three sessions run at once, so that the room left covers every step in flight.
- **Before every build, boot matrix or wait for CI,** a session makes a clean point: a local commit, or its hand-over file written. An unexpected stop then loses nothing.
- **Extra usage** is never used without the owner's word.

## 3. From a task to `main`

1. **The contract** comes first. A ruling is written into it when it is given, because a session can lose its context at any time. The contract enters `TASKS.md` with the hand-over.
2. **The hand-over** gives the branch and its tip, what changed, each gate with the commit and the place it ran on, who reviewed it, and what was not verified.
3. **After a piece is cleared,** its branch gets no more commits, and is kept until the piece is on `main`.
4. **The merge request** is made once for a pull request, when every check is green at its exact head. The one exception is a Mac's job that no machine took, with what waits for that job (point 9). Item 430 has a shorter rule for a pull request of documents only.
5. **A request names every changed file under `.github/`, and any change to the merge rule's own code, and says that the asking session read it.** GitHub takes a pull request's workflow files from the pull request itself, so a change there can change the check that judges it, and no gate here stops that (TASKS item 229).
6. **A sensitive batch is named so in its merge request:** one that touches a file allowed `unsafe`, any assembly, the system-call, IPC or capability paths, cryptography, the loader and the boot's chain of trust, speculation hardening, or the IOMMU and DMA. The Founder session chooses which of them the owner's free runs of ultrareview, the AI review in Anthropic's cloud, look at; the merge does not wait for one. Its record reads "AI review (ultrareview), started by the owner, <date>, <n> findings", and it is never called a human review (items 485 and 486).
7. **A turn that stops is reported to the Founder session, with its fix, before the next turn starts.** For two kinds of stop, the coordinating session's own reading is enough (the Founder session, 2026-12-22, item 440):
   - **Formatting alone,** shown by comparing the files without their white space.
   - **Clippy alone,** when all of this holds: Clippy names the lint, and the fix is its own suggestion, applied exactly; the coordinating session has read it in place, and no printed word and no behaviour changes; it adds no `allow`; and it touches no `unsafe` block, assembly, atomic ordering, lock, or arithmetic that can wrap or overflow. The turn runs again from its start, and the Founder session gets the stop and its fix in one line.
8. **A push that must wait for a result checks for it in its own script,** which stops unless the named result file is there (the Founder session, 2026-12-22, item 440). A branch once went out before the runs it was to wait for (TASKS item 394).
9. **Before a change of code is merged, a session runs both Mac tests on the development Mac,** and the Founder session checks what came out (owner item 640; TASKS item 457). They are `cargo xtask reproducible-gate` and the package's start, on the merge commit that GitHub made for the pull request and that its jobs built. No merge waits for GitHub's own Macs, and no mechanism on GitHub holds this run.
   - **One line says it,** in the pull request's text before the merge and in the merge commit's message: "Mac tests, run by a session on the development Mac (Apple M1 Max, macOS X, QEMU Y); no GitHub job shows this. GitHub's merge commit C, tree T. Images: N of N files the same as on Linux (run R). Package: started, SHA-256 S, the same as on Linux (run P); K parts not run: (the first), …, (the last). GitHub's own Mac jobs at the head: images green, package still waiting."
   - **What didn't run is said there too.** Every line of the package's log that begins with `xtask: package-test: not run:` goes into it, each in short, and K is their number. Where nothing ran, the line says "Mac tests: not run, documents alone", and where `package.yml` didn't run, "no number from Linux to compare with".
   - **T is the tree that the merge gives.** If only documents changed on `main` since the run, the run still counts, and the line says so. A document is what the merge rule calls one (`is_document`), asked of git over the whole difference and not by eye.
   - **Only changes that the project's own sessions wrote run there,** every commit of them. This is checked by the commits' hashes before the run. A change that takes over somebody else's patch, or a suggestion accepted on GitHub, counts as an outside one. An outside pull request waits for GitHub's Mac or for the owner's word.
     - **The commits:** the merge commit's parents are, in this order, `main`'s tip and the head that a session made on this Mac and pushed. The second is compared with the local branch. No author's name counts.
     - **The tree** is computed on this Mac from these two (`git merge-tree --write-tree`), so nothing that GitHub sends decides what runs. If the merge commit has another one, the run stops and somebody looks.
     - **A commit that a program made on GitHub** counts as an outside one too, whoever opened the pull request.
     - **The owner's word for an outside change** is asked for only after a session has read the whole change and has told the owner what would run on the Mac.
   - **A test that ran and failed stops everything,** there and on GitHub. The merge rule doesn't see GitHub's Mac jobs. So whoever asks for a merge looks at both at the exact head, and the line says how they stood: green, not run, or still waiting. A red one means no merge. One that was still waiting at a merge is looked at again before the next merge word is asked for. "Cancelled" with no step run is a Mac that never came, or a run that a newer one replaced; neither is green. Such a job isn't started again on a pull request; on `main` once a day at most, and if no commit of `main` has passed both jobs on GitHub for seven days, that goes to the Founder session. A release's commit is started again until both are green (`docs/ALPHA_PLAN.md`).

## 4. What is written where

| What | Where |
|---|---|
| A task's contract, rulings, results and limits | Its own `### N.` entry in [`TASKS.md`](TASKS.md) |
| A decision | `OWNER_DECISIONS.md`, and an ADR where CLAUDE.md §18 asks for one |
| A fact read in a specification, or learned about hardware or an emulator | The ledger in [`docs/research/`](../research) |
| A lesson about one folder's code | A comment beside the code, or that folder's own `AGENTS.md` (item 413) |
| A lesson about working here | §5 below |

**Private notes may hold a draft, never the only copy of something another session needs.** These stay out of the repository: personal data, contact details, another person's machine, money, account limits and session identifiers. Owner item 514 makes one exception: the reviewers' names and e-mail addresses, and the crates.io publisher entries, that cargo-vet writes into `supply-chain/*/imports.lock` for the audit sets it imports. They stay in those files exactly as cargo-vet writes them, and are copied nowhere else.

### Reading outside sites

The Founder session's rule of 2026-12-22 (item 440), for every session and every agent that one starts. `git` and `gh` keep their own rules.

1. **The site's robots rules come first, then one request at a time,** never several in one command or loop. The first refusal, notice or rate limit ends the reading of that site, and is reported in one line.
2. **Under an honest name:** a general one that says an automated reader is asking, never a browser's, with nothing in it about the owner, the project or an address. Where a site asks automated readers for a contact, it is not read until the owner has answered. Where a site refuses a reader that names itself honestly, that is a refusal.
3. **A refusal is never worked around:** no other network, proxy, cached copy or mirror, and no request to see whether it still stands. The IACR's ePrint archive refused on 2026-12-22, so no session contacts it.
4. **What cannot be read is written down as not read,** and nothing is claimed from it. A paper may come from the standard itself, from its publisher's open page or from an author's own page, where that site allows it.

### Signing commits

Until the plan of TASKS item 410 is accepted, nobody changes a Git setting for signing, in one worktree or for the whole computer (owner item 608; TASKS item 410). How and where a key is kept goes in no public record.

## 5. Lessons

Each one comes from a run, a merge or a record that went wrong, or nearly did. `AGENTS.md` §2, §5 and §6 already give the rules on the machine's turn, controls and Git. The lessons here give what those leave out, or why they exist. "The handoff" is [`handoffs/2026-11-07-local-handoff.md`](handoffs/2026-11-07-local-handoff.md).

### Git

| Lesson | Why | Learned in |
|---|---|---|
| Check which commit your branch was cut from before your first commit | Two worktrees started at `main`, not at the batch their task named | TASKS items 61 and 62 |
| After a merge, build and run the tests even if Git reports no conflict | One side had replaced a decoder that the other side's new test called. The files merged cleanly, and the tests would not have compiled | `SOURCE_PROVENANCE.md`, "Integration: parser hardening, the VNBF soak and CPU topology merged" |
| After an edit made to satisfy a lint, run that crate's tests again | Such an edit was committed without being compiled, and the host tests no longer built | TASKS item 78, finding T78-R1 |
| Commit before you plant a fault, and restore only the file you touched | A `git checkout` of two folders also threw away lines not yet committed. Four controls then ran on the wrong tree | TASKS item 17, in `SOURCE_PROVENANCE.md` |
| In the shared records, write only your own entry. In a conflict, keep both sides | Every branch appends to the same few files, and those are where merges conflict | TASKS items 66 and 97 |
| Before a push, scan every commit that will be published, not only the last one | A branch had real identifiers in its tests. It was never pushed, and was built again without them | Item 232; `docs/STATUS.md` |

### The shared machine

| Lesson | Why | Learned in |
|---|---|---|
| Nothing heavy runs outside the machine's turn | Timing proofs measure the host too. One 65-processor guest alone raised the load average from about 4 to 17, and correct boots failed beside another session's stress run | TASKS item 66, F3; the handoff |
| Give every run a time limit, and stop its whole process group at the limit | A control hung a test that had no limit, and held the machine for 95 minutes | TASKS item 117 |
| Do everything cheap before you queue: build each plant, and pass it through formatting and both Clippy runs | Two turns stopped on a plant that Clippy refused, one of them after an hour's wait for the machine | TASKS items 204 and 207 |
| Withdraw a queued turn when its code is about to change | It would measure code that no longer exists | TASKS items 207, 208 and 213 |
| Start a script with the shell it was written for | A script run by the wrong one stopped before its first measurement | TASKS item 168 |
| Record the power source, and check the power log after a long run. A run that spans a sleep does not count, even if it passed | The machine ran down its battery and slept for over two hours in the middle of a boot matrix | TASKS item 106 |

### Tests and controls

| Lesson | Why | Learned in |
|---|---|---|
| Run the good path first, then the controls | A control fails on its own line whatever the order of the others. Wrongly ordered lines, which failed every boot, passed all the controls | `SOURCE_PROVENANCE.md`, "PCI Express enumeration" |
| Show that a control was built and that its fault was reached | One control did not compile, and one called a command that macOS does not have. Neither proved anything | The handoff |
| A control sets the state it tests | One only left out a step that the firmware had already done, so it passed | `SOURCE_PROVENANCE.md`, "NVMe driver" |
| Give copied and restored files new modification times | Cargo took a restored file for an unchanged one, and used the planted build again | TASKS items 166 and 204 |
| A test of a wait, a retry or a race must show that it happened | Three mechanisms had passing checks and never ran, because the emulator's timing never needed them. Make the condition happen, and check that it did | The handoff, "A passing check can hide a path that never ran" |
| Try a new timing rule on the 65- and 67-processor machines before you build on it | Two rulings made without figures from them failed correct kernels | TASKS item 66; ADR-0020 S23 |
| Before the first compile, search every crate that uses a changed public struct or function, the build tool included | A field was added after a search of the kernel's crates alone, and the build tool's no longer compiled | TASKS item 394 |

### Records and decisions

| Lesson | Why | Learned in |
|---|---|---|
| Follow a finding to the code that guards it before you report it | A finding said that the boot proofs write to any disk. Every write had waited on a check of the disk for 18 days | TASKS item 171 |
| Before you ask for a decision on a specification, search its errata and the decision sheet | Nine readings found by comparing two parsers were already settled, so nothing was asked | Items 385 to 407 |
| Correct a wrong record where it stands, with the date and what was wrong | Others may have acted on the first text, and must be able to see that it changed | Items 381 and 415 |
| Check a sentence that others will repeat against the code, word by word, before you send it | "Loosens no bound" was sent to two sessions about a change that waives one on purpose. The first correction still missed a part | TASKS item 394 |
| Check a "done" line against what was built, not against its plan | The alpha plan said that the kernel refuses a request. The change had made two counters wider, and refuses nothing | TASKS items 350 and 367 |

## 6. Adding a lesson

- **When:** something cost a run, a wrong record or a wrong decision, and the next session would repeat it.
- **How:** one row: the rule, the reason, and the record it was learned in. Write that record first. A lesson with no record is an opinion.
- **Keep this file short.** When a gate enforces a lesson, or `AGENTS.md` states it in full, remove its row.
- **This repository is public.** Scan the text as you would scan code.
