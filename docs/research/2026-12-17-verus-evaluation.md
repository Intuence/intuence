# Research ledger: Verus on the frame allocator's bitmap

| | |
|---|---|
| Date | 2026-12-17: the evaluation, its CI runs, and the reading of Verus's documents. Written up on 2026-12-18 |
| Question | Can Verus prove the frame allocator's bitmap operations for every size, where Kani's harnesses are bounded, and at what cost? TASKS item 149; CLAUDE.md §73, row S73-03 |
| Method | Proofs on a copy of `framekernel/frame/src/frames.rs`, at `tests/verus/frames/frames.rs`, checked by Verus on CI's runners only, never on the development Mac (owner item 366). A drift test in the crate's host tests ties the copy to the real code. The proofs were iterated on the control branch `ci-control/t149`. The evidence is pull request 501's run 50027528173 at `ade1c837`, on 2026-12-17, and lane B's local Kani turns that day |
| Rulings | Owner item 561 started the evaluation, and owner item 571 adopted it (§6). The Founder session decided D1 to D3 and the plan's Q1 to Q3 under owner item 440 (§5) |
| Reviewed by | **No person has reviewed this ledger.** |
| Other sources | Asterinas's blog post of 2025-02-13, for the approach only. No project's proofs or source were read (CLAUDE.md §3) |

## 1. Sources, each with its date and version

- **Verus's release page, through GitHub's API, read 2026-12-17:**
  - `release/0.2026.12.13.c2ee748`, marked "Latest", published 2026-12-14T12:56:43Z;
  - its x86-64 Linux zip, 40,332,021 bytes, SHA-256 `89abcab3…e865`;
  - the rolling `0.2026.12.16.6e62e81`, a pre-release, which was not used.
- **Verus's files at that tag, read 2026-12-17:** `INSTALL.md`, `BUILD.md` and `rust-toolchain.toml`, each for a version fact only (§7).
- **Verus's guide, read 2026-12-17:**
  - getting started, and the features table (updated 2026-05-13);
  - `requires` and `ensures`, loops and invariants, and `decreases`;
  - integer overflow, bit-vector reasoning, slices, spec functions, quantifiers and triggers, and mutable references;
  - the command-line options for timing and output.
  - Also `verus --help`, as each run prints it, for `--no-cheating`, `--time-expanded` and `--output-json`.
- **vstd's documentation, read 2026-12-17:** `axiom_u64_trailing_zeros` in `vstd::std_specs::bits`, and the arithmetic lemmas the copy uses.
- **Asterinas's blog post of 2025-02-13,** "Towards Practical Formal Verification for a General-Purpose OS in Rust", for the approach only:
  - code imported into a separate verification repository;
  - four steps;
  - about 2K executable lines, 6K of specification and 2K of proof;
  - no check that keeps the copy in step, which it states as an open problem.
- **What Verus counts as verified:** measured in control run 49989518699. It is the ground of the units list (§4).
- **What Verus accepts and refuses:** found by probes on the control branch (`tests/verus/probes/`, 48 files), in runs 49973166177, 49976055482 and 49977193060.

## 2. What is proved beyond Kani

**Kani's frame harnesses** (TASKS items 143, 154, 177 and 245) are bounded:
- `allocate`, `free` and `claim`, at 64 and 128 frames;
- `allocate_run`, at 8 frames, with runs of at most 4;
- `free_run`, at 16 frames;
- `new`, over maps of at most 5 frames.

**Verus proves the same nine methods for every size**, under I1: every frame's address is within 64 bits, and the bitmap's length within a `usize`.
- **`allocate`:** None only when no frame is free. Otherwise a free frame, marked used, with the counter one less.
- **`allocate_run`:** None only when no aligned run of `count` free frames exists, for every alignment and count. Otherwise such a run, all marked used.
- **`free_run`:** the exact refusal, in order, naming the lowest faulty frame. Nothing is freed unless every frame passes.
- **`set_free`, `is_free`, `free_frames`, `frame_is_free`, `claim` and `free`:** their exact contracts, as the specification states them.
- **The invariant, I1 to I3,** is kept by every sequence of these calls from any state that meets it. I1 bounds the frames' addresses and the bitmap's length, I2 is the accounting and I3 is ownership.

## 3. Three faults that Kani passes and Verus refuses

- **On Kani's side:** each fault was planted in the real `frames.rs` and run under Kani 0.68.0 in lane B's fourth local turn, at `305152f0`. `frames.rs` was restored after each plant, and the turn checked that the tree was clean.
- **On Verus's side:** each was then planted in the copy, as control B1, B2 or B3. Run 50027528173 refused each one, while the clean copy verified.

| Control | The fault | Kani on `frames.rs` | Verus on the copy, run 50027528173 |
|---|---|---|---|
| B1 | `allocate` skips every word from index 2 on, so past 128 frames | passed: `allocate_hands_out_a_free_frame` (68 s) and `…_one_word` (46 s) | refused: "loop invariant not satisfied" |
| B2 | `allocate_run` marks at most 4 frames of a longer run | passed: `allocate_run_hands_out_a_free_aligned_run` (131 s) | refused: "postcondition not satisfied" |
| B3 | `free_run` checks `allocatable` only below frame 16 | passed: `free_run_is_all_or_nothing` (279 s) | refused: "invariant not satisfied before loop; precondition not satisfied" |

**What this means for `Image::parse`:** a bound like its 4 KiB is the kind Verus lifts. That bound is TASKS item 143 step 3's; TASKS item 159 is VNBF §13 item 5 for the whole image.

## 4. What keeps the result honest

- **`--no-cheating`** is on in every run. It refuses `assume`, `admit` and the `assume_*` attributes, and every check-off not marked trusted.
- **The trusted base is a closed list of five entries,** each with its reason. `check.py` refuses any other:
  - `allocatable` (external_body);
  - `owned` (an uninterpreted ghost);
  - `u64::div_ceil`, by `assume_specification`. It is backed by a host test against the real `div_ceil`: at its edges, and on 100,000 samples;
  - `kept` and `reserved_frames` (external), callable only from `allocatable`'s trusted body. Both the scan and Verus refuse a verified method that calls either.
- **The count is by name, closed both ways.**
  - `units.txt` names Verus's 45 units: 9 exec, 17 proof, 5 const, 3 spec and 11 nonlinear-arithmetic queries.
  - A total cannot see a removed proof: with `lemma_full` taken out and its use proved inline, Verus still verified 45. So a listed unit that is missing fails, and so does an unlisted unit that is present.
- **The controls are 22,** each planted and each required to fail:
  - 11 `verify`: one for each method but `free_frames`, plus B1 to B3;
  - 4 `cheat`: each caught on a copy Verus passed in the same run, by its own refusal pointing at the plant;
  - 3 `trust`: refused by the scan;
  - 3 `count`;
  - 1 `miss` (J1), the judge's own control, which must not count as caught.
- **The drift test** runs in the frame crate's host tests (`framekernel/frame/src/verus_drift.rs`), on every `cargo test`. With Verus's own text taken out, it compares:
  - the eleven compared methods;
  - the struct's fields and types, and the constants;
  - `allocatable`'s body, and the boot-info stubs.
  - It fails on a method neither compared nor listed as out of its scope.
  - It reruns the search for every writer of the fields `allocatable` reads, so a planted `self.kept_count += 1` fails it.
  - It reads the copy at run time, not with `include_str!`. The package's path gate counts any `include_str!` leaving an image crate as package input (owner item 440).
- **The Founder session's decisions on what Verus refused** (owner item 440):
  - **D1:** `div_ceil` takes a trusted specification in the copy, with the host test above. `is_some_and` and `Range::find` are rewritten in `frames.rs` as `matches!` and loops, at their five sites, with the same behaviour. The frame crate's tests and Kani's `allocate_run` and `free_run` harnesses pass before and after, and Kani's three controls of those searches were re-planted on the new text, each still caught.
  - **D2:** `allocatable` stays under `#[verus::trusted]`, with `--no-cheating` on.
  - **D3:** no layout line.

## 5. The effort, and the cost in CI

- **The time:** one session, 2 h 46 min of wall-clock from the plan (03:32Z) to the first green run (06:18Z) on 2026-12-17. That includes the survey, both specifications, their reviews, and 11 control-branch runs.
- **The copy:** 1,179 lines, of which 980 are neither blank nor comment.
  - A script's rough split by construct gives about 177 lines of code and declarations, 243 of specification and 560 of proof.
  - That is about 1.4 lines of specification and 3.2 of proof for each line of code. Asterinas's blog reports about 3 and 1 for its kernel code.
  - The bitmap's word-and-bit arithmetic is what costs the proof here: 17 lemmas, 4 of them by bit-vector reasoning, and 11 inline nonlinear-arithmetic queries.
  - The copy has not changed since `4de837e0`, so the split stands at `c132fa25`.
- **What keeps it honest,** in lines at `c132fa25`:
  - `tests/verus/check.py`, 711;
  - the drift test, 1,097;
  - `controls.txt`, 307;
  - `units.txt`, 65;
  - `.github/ci/verus.sh`, 25, and `.github/ci/install-verus.sh`, 93.
- **Verus's own time on the copy,** in run 50027528173:
  - 3,983 ms in all, of which SMT took 1,054 ms on 2 threads.
  - The slowest functions: `free_run` 356 ms, `allocate_run` 257 ms, `allocate` 170 ms and `set_free` 84 ms.
- **The job:** "Verus's proofs and controls", job 154217147384 of run 50027528173, took 1 min 8 s (10:27:35Z to 10:28:43Z) on a standard runner. That includes the install, the copy and the 22 controls.
- **When it runs:** only when a file the proofs rest on changed. Those are `tests/verus/`, `frames.rs`, the two scripts, and `ci.yml`. The merge rule refuses a skip when one of them changed.

## 6. Decided: the copy, required

The owner's "Yes, adopt it" (owner item 571) decided:
- **The copy with its drift test,** and no runtime dependency on Verus (CLAUDE.md §5).
- **`verus` is a required check,** as built.
- **Pull request 501 stays a draft** and is never merged. Its commits land through a kernel batch.
- **The next targets,** each its own item with its plan first (§9).

**The costs that choice weighed,** as recorded:
- **The copy:**
  - It is a second text of the code.
  - Every change to the compared methods of `frames.rs` fails the drift test until the copy and its proofs follow.
  - The real code must stay within what Verus accepts; D1 was that cost.
  - The copy is proved, not the code. The drift test ties them, and it is a test, not a proof.
- **The real code annotated** (not taken):
  - The kernel crate's ordinary build would depend on Verus's own crates: its macros, which erase the proofs in an ordinary build, and vstd. That is a CLAUDE.md §5 exception.
  - Each Verus release names its own Rust toolchain, so each Verus update would reach the kernel crate.
  - The kernel's readers would see about 800 lines of specification and proof beside about 180 of code.

## 7. Versions, as run 50027528173 printed them

- **Verus 0.2026.12.13.c2ee748,** Profile release, Platform linux_x86_64. Its zip is pinned by SHA-256 and checked in every run: "verus.zip: OK".
- **Verus's own Rust toolchain:** rustc 1.100.1 (20ddd0171 2026-11-25). It is the one its release's `rust-toolchain.toml` names, installed through rustup for Verus alone. It checks proofs and builds nothing; every build stays on the workspace's pinned toolchain (`rust-toolchain.toml`).
- **Z3:** "Z3 version 4.16.0 - 64 bit", the version Verus's `BUILD.md` asks for.
- **Kani:** 0.68.0, `.github/ci/install-kani.sh`'s pin, for §3's Kani runs.
- **The runner:** ubuntu-24.04, image 20261129.29.1.

## 8. Not proved

- **`allocatable` itself:**
  - It is a trusted body under `#[verus::trusted]`. `--no-cheating` refuses it without that mark.
  - Its walks over the regions, the reserved frames and the kept frames are stage 2's (TASKS item 383).
  - Until then the specification's assumptions stand: A is false at frame 0, and A does not change during a stage-1 call.
  - The drift test's search for writers guards the second assumption on every run.
- **`new`, `reclaim` and `reclaim_except`** are stage 2's.
  - `new` establishes I1 to I3.
  - Stage 2 must show that `new` establishes I1's `bitmap@.len() <= usize::MAX` from the slice's `len()`. The copy states it as part of I1, not as an assumption.
- **The trusted base:**
  - the five entries of §4;
  - Verus, Z3, and vstd's specifications of the standard functions the code calls. `trailing_zeros` is among them, through vstd's `axiom_u64_trailing_zeros`.
- **The real code:** only the copy is proved. The drift test ties the copy to `frames.rs`, and it is a test, not a proof.
- **The compiler:** Verus checks the copy with its own Rust front end. It says nothing of the machine code the workspace's toolchain builds.
- **Beyond this module:**
  - the kernel's use of the allocator: `memory.rs`'s lock, `GlobalAlloc`, `OwnedFrame`, and `early.rs`'s placement of the bitmap;
  - concurrency.
- **Choices not proved:**
  - which frame `allocate` picks (next-fit);
  - that `allocate_run`'s run is the lowest. It returns some aligned free run, and None only when none exists, but its first fit is not proved.
- **Outside the drift test's scope:** `new`, `reclaim`, `reclaim_except` and `keeps`. They are named in `OUT_OF_SCOPE`, and a new method that is neither compared nor listed fails the test.

## 9. The next targets, as decided

Each target is its own item, with its plan first (owner item 571):
1. **TASKS item 382:** the handle table's capability checks (row S73-07).
2. **TASKS item 383:** the frame allocator's stage 2.
3. **The page tables:** index and flag arithmetic, bit-vector work like the bitmap's.
4. **`Image::parse` at 4 KiB and over** (TASKS item 143 step 3; TASKS item 159).
5. **The scheduler's `lend`:** its sequential properties only. Its concurrency stays Loom's. `runqueue.rs` is also compiled inside the intuence-sync crate (`framekernel/frame/sync/src/lib.rs:58`, by `#[path]`), for Loom's tests, so a copy of it there needs that care.
