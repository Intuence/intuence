# TASKS item 442: outlines filled in shades of grey

- **Files:** `Cargo.toml`, and in `src/`: `lib.rs`, `scale.rs`, `proofs.rs` and `tests.rs`; and `tests/printed.rs`. The crate is new.
- **Authoring agent or contributor:** the R&D Lead session (Claude Opus 5.6), 2026-12-23 and 2026-12-24.
- **Applicable specifications:** none for the method. That a place is inside if the outline goes around it, whichever way, is OpenType 1.9.1's rule for TrueType outlines (Microsoft's page `ttch01`, read on 2026-12-23).
- **Architecture decision:** ADR-0024 T1, T4 step 9, and T9 with its note of 2026-12-23.
- **Source dependencies:** none.
- **Toolchain requirements:** Rust 1.100.1, edition 2024; the host and `x86_64-unknown-none`; `no_std` outside its tests.
- **Code review:** the Chief Security Architect session's, one AI review, by reading: draft 1's `src` files whole, their tests in part, and then each difference up to draft 9; drafts 7 and 9 didn't change this crate. The coordinating session's, another AI review by reading: draft 1's difference, drafts 3 to 5 with their tests and controls, draft 6's difference, and every difference from draft 7 to draft 9. Both sessions also read the later change of what is printed, with its tests and its list of types. The change for comparing two places and for the longest line: the Chief Security Architect session read the whole of it, with the two entries, and ran none of it; the coordinating session read it whole, with the entries, the script of its turn and what changed in the tools. No person has reviewed it.
- **Licensing status:** MIT OR Apache-2.0, new code.
- **Test evidence:** 20 host tests, four of them in `tests/printed.rs`, with 65 controls, two Kani proofs, and the fuzz target `outline`.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none. No renderer's code was opened.

## Narrative

The crate fills lines and curves into a mask of 256 shades. It knows no font. Each row of pixels is crossed by 16 lines at fixed heights, the places where the outline crosses them are worked out in whole numbers, and what lies between them, inside the outline, adds up to the shade. The head of `src/lib.rs` works out how far a shade can be from the true one: at most 8 of 255 for each edge that passes the pixel, 1/2 for each edge and once more for rounding, and at most 4 for each pixel's width that a curve runs through the pixel.

One test compares it with a slow second way of filling that shares no code with it. A filler that has refused one line gives that refusal back at the end, so a caller that forgets to look gets no drawing that lacks a part.

**One cost that grows by the square.** For each new crossing on one of those lines, `Filler::cross` walks the crossings that are there already. So its cost grows by the square of the crossings on one line, within one letter. The font alone decides how many there are, and a text can't add to them. Every step is paid for from the caller's counter, and the caller's room limits the crossings. By reasoning, 10,000 crossings on one line would take about 50 million steps. A letter that uses up its count isn't drawn, and the caller puts a box in its place (ADR-0024 T9). The Founder session agreed to leave it so, on two conditions:
- **Measured with the release's font,** once it is here: the most crossings on one line that any of its letters has, at the sizes that are drawn.
- **Looked at again** on the day when another font than the release's can be opened.

What the crate asks for outside itself is looked at as `intuence-font`'s entry of TASKS item 442 says, also in the two public functions, `room` and `Scale::new`, that are only built where they are used. The look of 2026-12-24 found that it asks for `memset` alone, and since the change of what is printed also for `Formatter::write_str`.

**What is printed of a letter.** `intuence-font`'s entry of TASKS item 442 says why eleven public types of the two crates now print their name alone, and who found and asked for what. Four of them are here: `Point`, `Crossing`, `Filler` and `Scale`. `Stop`, the fifth public type, prints as before. It says that some letter has this fault, and not which one. The four tests in `tests/printed.rs` are of the same kind as the reader's: what prints its name alone, what is still printed, that a new public type fails until somebody has judged it, and that `Stop` has no room for a number (1 byte). The mask itself is a plain row of the caller's bytes, and prints as one.

**Room for a crossing, with nothing in it yet.** `Crossing::EMPTY` is all zeros, so that a program's static of crossings takes no room in its file. `intuence-font`'s entry of TASKS item 442 says how that was looked at, and what the look doesn't show. A static of empty crossings had no byte in this library's own object file either. Two values of `Crossing` can also be compared, so that a test outside the crate can see whether a place is empty. The same entry says what for.

**What ran** for draft 9, in the turn that `intuence-font`'s entry of TASKS item 442 names:
- **The tests:** all 16 passed, and each passed alone on the unchanged copy.
- **The controls:** each of the 57 was caught by the test named for it, with the words named for it.
- **The proofs:** `a_span_adds_its_own_length` passed in 3.2 s and `a_shade_follows_its_cover` in 0.6 s, each with its build. With its function changed, each failed at the line named for it. The first is about rows of 4 pixels, and no longer ones. Since that turn a private field in `scale.rs` has another name, and `proofs.rs` has covers and a line that forbids unsafe code. The 16 tests ran again, and so did both proofs with their controls, through `cargo xtask kani`. The 57 controls did not.
- **The fuzzer:** `outline` ran 202,041 inputs in 61 s from 12 seeds, and found nothing. That is a short run and no more.
- **For `x86_64-unknown-none`:** the library was built and its object file read. No test has run on that target.

**What ran for the change of what is printed,** in the later turn that the same entry names:
- **The tests:** all 20 passed, the 4 new ones by name. Each also passed alone on the unchanged copy.
- **The controls:** each of the 64 was caught by the test named for it, with the words named for it. 7 are new: 4 put a derived `Debug` back, one hides why a drawing stopped, one adds a public type, and one puts a number into `Stop`.
- **For `x86_64-unknown-none`:** the library was built and its object file read, as above.
- **Not in this turn:** the proofs and the fuzz target. Their runs above are from before this change.

**What ran for the change that lets two places be compared,** in the turn of 17:05 UTC that the same entry names:
- **The tests:** all 20 passed. Each also passed alone on the unchanged copy.
- **The controls:** each of the 65 was caught by the test named for it, with the words named for it. One is new: a line's last crossing that counts as empty.
- **For `x86_64-unknown-none`:** the library was built and its object file read, as above. The second build also asks whether a crossing is empty, and the look found no other name.
- **Not in this turn:** the proofs and the fuzz target.
