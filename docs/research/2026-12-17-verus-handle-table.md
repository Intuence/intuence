# Research ledger: Verus on the per-process handle table

| | |
|---|---|
| Date | 2026-12-17: the survey, the specification, the proofs and their CI runs. 2026-12-18: the Kani half on the real file. Written up on 2026-12-19 |
| Question | Can Verus prove the handle table's capability checks for every table size and batch length, where Kani's harnesses stop at 2, and what must be trusted to do so? TASKS item 382; CLAUDE.md §73, row S73-07 |
| Method | Proofs on a copy of `framekernel/src/handles.rs`, at `tests/verus/handles/handles.rs`, checked by Verus on CI's runners only, never on the development Mac (owner item 366). The drift tests in `framekernel/src/verus_drift` hold the copy to the real file, and its stubs to the items they stand for, on every change |
| Rulings | Owner item 571 adopted Verus. The coordinating session and the Founder session accepted the plan with four conditions, the specification and the report, under owner item 440 (TASKS item 382) |
| Reviewed by | **No person has reviewed this ledger.** |
| Other sources | Verus's guide and vstd's API documentation only. No project's proofs or source were read (CLAUDE.md §3) |

*2026-12-27, TASKS item 246:* the table's form has changed. Its proofs stand in `tests/verus/handles`, and passed on GitHub in run 52118620264.

## 1. The survey

The survey added 22 probes under `tests/verus/probes/` (45 to 63) to TASKS item 149's, and ran all 72 in CI before any proof was written.
- **vstd specifies** `Vec::try_reserve` and `try_reserve_exact` (probes 48 and 49) and `usize::saturating_add` (probe 63). None of them needs a trusted entry of the project's.
- **Three constructs needed rewrites, not trust:** the `map_err` closures, the two constants written as right shifts, and `check_all` as two plain loops. `take_all` walks its list with a loop over indexes too. Each rewrite keeps the behaviour, and Kani showed it (§4).

## 2. What is proved, and what that adds to Kani

Kani's handle harnesses (TASKS item 143) cover tables of at most 2 slots before each operation, free lists of 2, batches of 2 and reservations of 2. Their own list of what is not proved names the `MAX_HANDLES` guards, which need 2^24 − 1 slots, and a failed allocation, since Kani's allocator never fails.

Verus proves, on the copy, for every table size, list length and reservation:
- the invariant: the slots' bounds, their generations, the count of full slots, and the free list;
- the handle encoding: a handle is never 0, splits back into what made it, and its low 32 bits name nothing;
- `get`'s exact answer, in its error order: BadHandle, then WrongType, then AccessDenied;
- `insert`'s cases, and `reserve`'s Limit;
- `remove`'s step: the generation goes on by exactly one, or the slot retires, so a removed handle never names anything again, for any sequence of calls;
- `duplicate`'s rights, a subset of the original's;
- `check_all`: `Ok` exactly when every handle is valid, meets what is asked and is distinct, else the first failing position's error;
- `take_all`'s all-or-nothing;
- the `MAX_HANDLES` guards, and the out-of-memory paths, from vstd's own specification of `try_reserve`;
- for every step, every slot the operation does not name kept as it was.

The copy holds 48 units, by name: 22 exec, 12 proof, 5 const, 1 spec and 8 queries. Verus takes about 4 s on it.

## 3. Four faults that Kani passes and Verus refuses

Each was planted in the real `handles.rs` and passed all 29 of Kani's handle harnesses (2026-12-18), and each was refused by Verus on the copy (run 50036450021):
- **HB1:** `remove` moves the generation on only for slots 0 and 1, so from slot 2 on a freed slot is reused at the same generation;
- **HB2:** `check_all` compares each handle only with the next, so a batch of 3 with a handle twice, two apart, passes;
- **HB3:** `take_all` checks a batch only when it holds at most two handles;
- **HB4:** `reserve` counts at most two of the slots it must make room for.

## 4. What keeps the result honest

- **28 controls** (run 50036450021) were judged on a passing copy: one fault per method within Kani's bounds (9), HB1 to HB4 (4), the trust scan's (6), two cheats that Verus refuses with `--no-cheating` (2), the count's (3), the computed constants' (3) and the judge's own (1).
- **One control was not caught:** without its computed assertion of `GENERATION_BITS`, the copy still verified, since the value needs no computation. By the controls' rule that assertion came out of the copy, and run 50037449058 confirmed it.
- **The count is by name:** Verus's verified units must be exactly the 48 that `units.txt` lists.
- **The drift tests** hold the copy to `handles.rs`, its stubs of `Handle` and `Error` to the ABI's, and its stub of `nospec::index` to that function's types and its pinned promise, on every change, through `cargo xtask check`.
- **The rewrites under Kani** (2026-12-18): 56 harnesses verified and 64 controls caught before and after, each control by the same harnesses.
- **The merge rule** runs Verus's job when the copy, its checks or the real files it rests on change (`VERUS_PATHS`).

## 5. The trusted base

- **`nospec::index`:** its body is trusted under the closed list's mark, and its promise, `i < len ==> r == Some(i)` and `i >= len ==> r is None`, is pinned as reviewed.
- **Assumption 2(a):** an object's `object_type` answers a function of the object alone. The `Typed` trait's promise is pinned as reviewed.
- **Verus's own:** Verus, Z3, and vstd's specifications of what the code calls.

The guards of the first two, a check of every kernel implementation of `Typed` and a host test of `nospec::index` in both its forms, are TASKS item 397's.

## 6. The effort, and the cost in CI

- **One session** from the first probe to the full control set, about 2 h 35 min, with every proof run in CI.
- **The copy,** at the report: 1,117 lines, 892 of them neither blank nor comment, about 225 of code and declarations, 329 of specification and 338 of proof. That is about 1.5 lines of specification and 1.5 of proof for each line of code; TASKS item 149's bitmap took 1.4 and 3.2.
- **CI:** the control branch's Verus job took 3 min 18 s with the survey. About 2.5 minutes is expected on the real job, without it.
- **The required paths' upkeep:** 5 of the 206 pull requests merged in the month before 2026-12-17 touched the three real files, and 1 of those 5 did not already run Verus.

## 7. Not proved

- **Capacity:** that `reserve(count)`'s `Ok` means the next `count` inserts cannot fail for memory, that `remove`'s push never allocates, and that `insert`'s reservation covers the free list. They rest on `try_reserve`'s documented promise, as Kani's proof does. Verus proves the Limit half.
- **`nospec`'s speculative guarantee:** that a wrongly guessed path stays in range. It rests on the vendors' documents (ADR-0017 Z9).
- **`into_objects`,** the table's teardown, which is not in the copy.
- **Concurrency:** each table is one process's, behind its lock.
- **The kernel's callers:** IPC's transfer, the process's grant and the decoder's `Need`.
- **`T::clone`'s result,** which the duplicate holds unproved.
- **The real code:** only the copy is proved. The drift tests tie it to `handles.rs`; they are tests, not proofs.
- **The compiler:** Verus checks with its own Rust 1.100.1 front end.
- **The drift tests' limit:** `stripped_fn` takes a copy function's first `(` as its parameter list, so a compared function whose generics held parentheses would show a spurious difference. That fails strict, never as a wrong pass, and no compared function has such generics.
