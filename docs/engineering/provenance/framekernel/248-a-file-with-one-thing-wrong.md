# TASKS item 248: the same program's file with one thing wrong, three times

- **Files:** `src/first_file/run/refused.rs`, new; `src/first_file.rs`, `src/first_file/run.rs`, `src/ipc_proof.rs` and `src/ipc_proof/sealed_image.rs`.
- **Authoring agent or contributor:** lane A, a Claude Code session (Claude Opus 5.6), 2026-12-30.
- **Applicable specifications:** `docs/spec/VNBF.md` §8.2 and §8.3.
- **Architecture decision:** ADR-0005 Amendment 13, K5 with its note of 2026-12-30, K6, and K9 (2) and (3); ADR-0013, the rows "Sealed image" and "Program from its file".
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** the coordinating session, an AI session, read the change, 2026-12-30. The Chief Security Architect's session, also an AI session, read all of it but `src/ipc_proof/sealed_image.rs`. No person has reviewed it.
- **Licensing status:** unchanged, new code.
- **Test evidence:** 2026-12-30, on a Mac: three new host tests passed with the crate's others, and six planted faults were caught there. In QEMU, with an emulated processor, the three runs ended as they have to on 1, 2 and 4 processors, `boot-test` passed its 29 scenarios, and five more planted faults were caught in a start.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**What the check does now.** In our own boots one signed program runs from its file. Three more runs have the same file with one thing wrong each, and the kernel stopped or refused each of them: another hash for every page, another hash for the page where the program starts, and a root that isn't listed. No byte of the file is changed for this. What differs is what the kernel holds it against.

| The file | Where it ends | Pages found right, and wrong |
|---|---|---|
| Other hashes for its pages | The kernel stops the Loader Service at page 0. No program is made | 0, and 1 or more |
| Another hash for the one page where the program starts | The service makes the program ready, and the kernel stops the program at its first instruction | 1 or more, and exactly 1 |
| A root that isn't listed | The service may not map the code: the kernel's answer is ACCESS_DENIED. No program is made | 1 or more, and 0 |

**Each file has one right end,** and every other end is a failure, a refusal for another reason among them. `has_to_come_to` gives that end, and `is_met_by` holds a run to it and to both counts. Both are plain functions, so the host tests ask them for everything that can come of a file.

**The limit of the runs,** in the words of the comment at `is_met_by`:

> Both are counted since the file's image was made. The proof "sealed image" has touched pages of the first and the third by then. So there may be more than one wrong page of the first before its run, and right ones of the third.
>
> Once the kernel has found a page of an image right or wrong, a later touch doesn't compare it again. In a boot that proof has compared the first page of the first file already, so its run shows that the service is stopped at a page that the kernel knows to be wrong, and compares none itself. The second file has an image of its own, and its page is compared in its run.

**The unlisted root belongs to no list of hashes.** It is the listed one with one bit changed. The kernel never compares a root with the hashes, so this is no test of a well-formed file from elsewhere. What refuses it is the kernel's table alone.

**Where the three images come from.** The first and the third are images of the proof "sealed image", which has run by then. That proof made four images and now makes three. One of the four had wrong hashes and an unlisted root, and no program ever touched it. One with right hashes and an unlisted root now takes its part, and the part of the one that was used for the races. So what is refused there is refused for its root alone. The second is made in `refused.rs`, because only a program that lies ready tells the kernel where it starts. The room for such images is still four.

**The file with another hash for one page has a list of hashes of its own,** in our own boots alone. It is made once in a start and stays for as long as the machine runs: 32 bytes for each page of the file. For this file's 12 pages that is 384 bytes, and they take 512 in the kernel's heap, which rounds such a size up to a power of two. It is made before the counts that heap, frames and stacks are compared with.

**The places for a program.** There is at most one for each run of the service: five in our own boots, and one in the package's kernel from TASKS item 275 on. None is left when the heap is compared. The kernel's boot flow alone makes the runs, one after the other, and their number is fixed.

**A tester's kernel has no code for these three runs** (`#[cfg(not(intuence_alpha))]`). What they show is how the kernel refuses. A kernel without them refuses the same.

**What ran** on 2026-12-30, with Rust 1.100.1. The starts were in QEMU 11.2.0 on a Mac with an emulated processor.

- **The host tests:** the crate's 1,005 passed, and two more run only when they are asked for. Six planted faults were each caught by the one test that was forecast: two in what each file has to come to, and four in how the counts are judged.
- **`boot-test`:** 29 of 29 scenarios. The kernel's own boot ran on 1 and on 4 processors too. On all three machines the first file ended at page 0, with 0 pages right and 3 wrong; the second at page 4, with 6 right and 1 wrong; and the third with ACCESS_DENIED, with 9 right and 0 wrong. Heap, frames, stacks and the money for processes were back each time.
- **Five planted faults in a start,** each caught by its own line:
  - the one hash isn't changed: the program ran to its end, and the line failed;
  - the hash of the page behind it is changed: the program was stopped at page 5 and not at page 4;
  - the first run gets the good file, and in another kernel the third run does: the program ran to its end;
  - the changed hashes are made inside the count: 60,848 bytes of heap where 60,336 had been.

**What is not shown.** No physical computer has run any of this (§74). Five of the ways in which the wait for the service ends still had no run. The sixth, that the kernel stops the service, has one now, by the first file.
