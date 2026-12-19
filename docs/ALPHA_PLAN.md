# The alphas: what each build holds

Each alpha is one package of Intuence Operating System that a tester starts in QEMU. **Alpha N is the build that its own first page calls "build N"**, so the number a tester sees is the number on this page. For each alpha, this page says what it holds, how it was tested, and what it cannot do. Only the next alpha is planned in detail. The ones after it have a goal each, and no dates.

Rewritten on 2026-12-18 by an AI session, the Founder session, at the owner's request: "Can we have ALPHA_PLAN.md like Alpha 0, Alpha 1, Alpha 2 ...etc. each have what are part of each Alpha build". No person has reviewed it. The plan as first written on 2026-12-03 (TASKS item 252) is in this file's history, at `aff46a3e`. All evidence is QEMU's, on its software processor or on real processors through KVM. The kernel has run on no physical machine.

## At a glance

| Alpha | Goal | State |
|---|---|---|
| [Alpha 0](#alpha-0-it-starts-checks-itself-and-stops) | It starts, checks itself and stops | **Reached** on 2026-12-18. Not published |
| [Alpha 1](#alpha-1-alpha-0-made-sturdier) | Alpha 0, made sturdier | Under way |
| [Alpha 2](#alpha-2-you-type-and-a-program-shows-it) | You type, and a program shows it | Planned |
| [Alpha 3](#alpha-3-hindi-telugu-and-the-first-controls) | Hindi, Telugu and the first controls | Planned |
| [Alpha 4](#alpha-4-it-installs-onto-a-virtual-disk) | It installs onto a virtual disk | Planned |

Alphas 2 to 4 follow [`AFTER_THE_ALPHA.md`](AFTER_THE_ALPHA.md), which says what each needs decided first and how large its tasks are, as estimates and not promises.

## How an alpha is reached

**We test each alpha ourselves first** (item 456), in this order, on one finished package:

1. **QA passes the finished package** in writing, and names the file by its SHA-256 (TASKS item 258). QA runs its whole list on a Mac. On Linux and on Windows, CI's package jobs count: each starts the file as a tester would and comes to the verdict, and QA keeps its record. Linux's jobs count for the file under test only where their SHA-256 is its own; Windows's job builds a file of other bytes (owner item 517) and counts for that system and its start file. QA's report and the tester's page say plainly that no person has run it on Linux or on Windows. No rental and no VirtualBox (`docs/engineering/QA.md`, rule 3).
2. **The Founder session starts it** from the tester's page alone.
3. **The owner starts it,** in under ten minutes, and can then say what it did and cannot do.

A changed package begins again at step 1. CI shows that a package starts and what it concludes, never what a person sees.

When an alpha is reached, its entry below gives its file's name and SHA-256, its commit, its QA report and its limits. If its pages changed, README's screens are taken again (owner item 556): QEMU's screen dumps from that exact file, unedited, and named by the file's SHA-256 and its commit.

**Reaching an alpha is not publishing it.** Whether an alpha goes to anyone outside the project is the owner's decision, alpha by alpha. See [Before publishing](#before-publishing).

## Alpha 0: it starts, checks itself and stops

**Reached on 2026-12-18,** decided by the Founder session under item 440. Not published: there is nothing to download.

| | |
|---|---|
| **File** | `intuence-operating-system-0.1.0-dev-abaacae9c54d-not-for-publication.zip`, SHA-256 `d49cd4d2ff8e89a3403457b5c9dfe1359de23589401b307bc315248400cc8593` |
| **Commit** | `abaacae9c54d8ecd7456a7d313c89590bca3199e`, `main`'s merge of pull request 511 |
| **Its first page** | "Intuence Operating System 0.1.0-dev, build 0" |

**What it does.** One file starts it in QEMU, on a Mac, on Linux or on Windows, with no Rust installed. Its first page gives its limits. It then runs 87 checks, with a row of marks for each part of the system, and a test program draws a picture for about 8 seconds. It ends on a result page, which stays until the window is closed, and the whole record goes to `intuence-log.txt`. Among its checks:

- a program that breaks a memory rule on purpose is ended, and the others go on;
- one example program cannot change another's memory;
- two example programs exchange messages, and every answer is right;
- test data is written to a virtual NVMe disk and read back;
- a small file comes from QEMU's own network, not from the internet.

**How it was tested:**

1. **QA report 9** ([`QA_REPORT_ALPHA_9.md`](engineering/QA_REPORT_ALPHA_9.md)), on 2026-12-17: no test of the package failed in 72 starts on macOS. By QA's rule 3 that is not a pass. Three tests were not run in full, D7 was not run because the screen was locked, and nine tests need a person. The Founder session ruled, under item 440, that it was enough to go on to steps 2 and 3, with each of those named.
2. **The Founder session's start,** on 2026-12-17.
3. **The owner's start,** on 2026-12-18, in a window and in full screen: 86 of 87 checks passed both times, and the one failure was the expected one.

**What it cannot do, or what was not checked:**

- It runs only in QEMU. It has never fully started on a physical machine.
- No person has started it on Linux or on Windows. CI's jobs did.
- Nothing typed or clicked does anything. The kernel already hands typed keys to a program that holds the keyboard's right (TASKS item 289), but no program shows them yet.
- On QEMU's software processor the speculation controls check always fails, so programs are not fully protected from each other, and the record calls the result "degraded".
- Its signature uses a test key that anyone can use (SF-3).
- AI tools wrote almost all of it, and no person has reviewed it line by line.
- In full screen on a 16:9 display it leaves black bands at the sides, because its picture is 16:10.
- D7 was not measured, and no person tried the pointer or the window's close button.

## Alpha 1: Alpha 0, made sturdier

**Under way.** It adds no new feature. It is Alpha 0, with what Alpha 0's tests and reviews found, and a newer compiler:

- **Rust 1.100.1** builds it (TASKS item 372; owner items 562 and 563; `CLAUDE.md` revision 7.13).
- **The kernel's overflow checks:** where a program can reach one, the kernel refuses the call instead of halting the machine (TASKS item 350; SF-42). The other places where a program can make the kernel stop are listed (TASKS item 367; SF-46).
- **The frame allocator's first proofs in Verus** (TASKS item 149; owner item 571). They check the source, and change no byte of the build.
- **Full screen on a 16:9 display:** the tester's guide says plainly what it looks like (TASKS item 387, numbered on 2026-12-18).
- **Clearer stops:**
  - the loader's refusal screen breaks its lines between words (TASKS item 386);
  - on a real computer, a refused start waits for a key and then returns to the firmware (TASKS item 384);
  - two of the kernel's halts get a stop line that a start without a window knows (TASKS item 378);
  - `start.cmd` filters its last line as `start.sh` does (TASKS item 385);
  - in a normal image, the park drill's line says what it saw (TASKS item 381).
- **QEMU 11.2** becomes the version CI builds and the checks are written against (TASKS item 379; owner item 566).

**Its tests, beyond the three steps:** QA's whole list again, on the new file, with D7 measured and a person trying the pointer and the window's close button.

**When:** no date. The first batch, with TASKS items 149 and 372, is being tested now. TASKS items 350, 367 and 381 follow in the next one.

## Alpha 2: you type, and a program shows it

**Planned.** A tester types, and a program shows the text, in English.

- **Built already:** the kernel hands typed keys to the one program that holds the keyboard's right ([ADR-0022](adr/ADR-0022-typed-input.md); TASKS item 289).
- **To build:** Unicode's rules, which are normalization, letters and words as a reader sees them, and line breaking; then a font, with a reader and a rasterizer, so that a program draws Latin text. These are tasks 2 and 3 of [`AFTER_THE_ALPHA.md`](AFTER_THE_ALPHA.md). The font and the Unicode data, with their licences, are decided first, in one ADR.
- **Owed from TASKS item 289:** the keyboard decoder's fuzz target and its control (TASKS item 307), and the tester's page's words on how to send Control, Alt and Delete into QEMU's window on each host.

## Alpha 3: Hindi, Telugu and the first controls

**Planned.** Text in Hindi and in Telugu, shaped from the font's own tables and checked by a person who reads each language. And the first controls: a label, a button, and a text field with its cursor and a selection, moved between by the keyboard. These are tasks 4 and 5 of [`AFTER_THE_ALPHA.md`](AFTER_THE_ALPHA.md). The controls' first form is decided first, since programs will depend on it.

## Alpha 4: it installs onto a virtual disk

**Planned.** A program shows an empty virtual disk, warns that everything on it will be lost, and waits for a confirmation typed on the keyboard. It then writes the partition table and the system partition, with the loader and the kernel, and reads it all back. QEMU then starts from that disk alone. If the install is cut off halfway, the next start says that the disk is unfinished, and a second install finishes it.

These are tasks 6 and 7 of [`AFTER_THE_ALPHA.md`](AFTER_THE_ALPHA.md). The system partition is FAT16, from ECMA-107, as decided on 2026-12-07. If the storage interface is a service, Diagnostics (`intuence.diagnostics` 0.1) is built before it (ADR-0011 N14 step 4).

## After Alpha 4

These have no alpha number yet. Each comes with its milestone in [`ROADMAP.md`](ROADMAP.md):

- windows and the compositor (M8);
- the guided installer, a filesystem that can ship, accounts, encryption and recovery (M9);
- files, storage and networking for a program (rows S49-06 to S49-08);
- sound and speech, which must come before the first public release with an installer, so that a person who cannot see can install alone (owner item 457);
- Secure Boot with the project's own keys;
- a first start on a physical machine in the declared scope, once one exists to test on ([ADR-0009](adr/ADR-0009-hardware-targets.md)).

## Before publishing

These hold before any alpha goes to anyone outside the project:

- **The owner's word, and the name** (item 432; `CLAUDE.md` §76's trademark search).
- **The key: the owner's decision, still open.** The loader trusts a test key whose seed is in this repository and says that it "must never ship". Item 268 wants the project's own key before the first public release. Until then the first page says that anyone can make that signature, and the file's SHA-256 is published.
- **The licences:** ours, and those of anything else in the package. Testers install QEMU themselves.
- **Fuzz findings stay private** (TASKS item 290's FZ5). TASKS item 290 is on `main` (pull request 305). Before an alpha goes to anyone, a tester, another machine or a release, the coordinating session checks that no finding of any fuzz target is open.
- **Three people outside, who have never seen the project,** are asked only before a public release.
