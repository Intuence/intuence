# TASKS item 448: first-frame numbers its lines by a range that ends

- **Files:** `src/main.rs`: `draw`, `zip(0..lines)` in place of `zip(0..)`
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-23
- **Applicable specifications:** none
- **Architecture decision:** TASKS item 448, on the Founder session's word (owner items 440 and 615): a place where a
  program can panic is mended in the code, before anybody thinks of a list of allowed ones
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the Founder session and the coordinating session, both AI sessions, each read the change beside `draw`.
  No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the program was built before and after the change, with Rust 1.100.1 on one Mac, and its panic
  locations were read from the ELF. Before it had two, and after it has none. The five other programs that the kernels
  carry are the same files, byte for byte, and both kernels hold the list of their stops as it stood
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The program copies its frame to the screen line by line, and numbered the lines with `0..`, a count that has no end. `core`
checks that such a count doesn't overflow, and the check stood in the finished program. No screen could reach it: the count
is at most the number of lines, which is below 2^31.

With `0..lines` the count ends with the frame, so there is nothing left to check. The same lines are written.

The compiler then also dropped the overflow check of `y * screen.line` in the same loop. The reason, by reasoning alone: `y`
is now known to be below 2^31 and `screen.line` below 2^30, so the product fits. That is how Rust 1.100.1 sees it. If a later
compiler sees it otherwise, `cargo xtask check` says so.
