# TASKS item 442: a color drawn through shades of grey

- **Files:** `src/shades.rs`, new, and in `src/lib.rs` the one line that names it, with its comment, below all code that the kernel uses. Later also what `Surface` prints, in `src/lib.rs`, and `tests/printed.rs`, new.
- **Authoring agent or contributor:** the R&D Lead session (Claude Opus 5.6), 2026-12-23 and 2026-12-24.
- **Applicable specifications:** none.
- **Architecture decision:** ADR-0024 T4 step 9, and its table of threats for what is printed.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** the coordinating session's, one AI review, by reading: `src/shades.rs` whole, with its two tests, on 2026-12-23; and on 2026-12-24 the whole change of what `Surface` prints, with its tests and planted faults. The Chief Security Architect session's, another AI review, by reading: the whole of that later change. It ran none of it. No person has reviewed it.
- **Licensing status:** unchanged.
- **Test evidence:** for `blend_shades`, two host tests with three controls, and the kernel's image before and after the change. For what `Surface` prints, two more host tests with three controls, and what the library asks for outside itself.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

`Surface::blend_shades` draws one color through a mask of shades, as letters are drawn. It uses the crate's own `blend` for each pixel. The kernel links this crate and does not call the new function.

The kernel's image is not the same file as before, and its code is. In the first compile (draft 2, against `4241a571`) all 2,314,743 bytes of the kernel's code were the same before and after. The carried program `first_frame`, which draws with this crate, kept its code too, but its read-only part became 4 bytes longer, so the kernel's read-only data behind it moved. The Chief Security Architect session compared the two saved images and reads it so: the 4 bytes are in the program's unwinding tables, whose records stand in a slightly different order; before them only two length fields of the program's header differ, so none of its constants or texts has changed; and what stands behind has only moved, up to the padding. That was its own reading, and no check of the turn. That the new module sets this off is an inference: nobody has built the kernel with the module left out.

**What is printed of a picture.** `Surface` had a derived `Debug`, which prints every pixel. A picture can hold words that somebody typed, and ADR-0024's table of threats says that no type that holds typed words can be printed for debugging. So it now prints its name alone, in the crate's own tests too, since none of them prints one. `Rect`, the only other public type, prints as before: it is a place and a size. `blend_shades` makes one around the mask that it draws, so around one letter, and drops it at once. Nothing in this crate keeps, hands out or prints one, and whoever keeps a letter's box in one hides it itself. The R&D Lead session found `Surface` while it did the same in `intuence-font` and `intuence-outline`. The coordinating session decided on `Rect`.

**What ran for `blend_shades`,** in the turn that `intuence-font`'s entry of TASKS item 442 names. Both tests passed, and the three controls were each caught by the test named for it, with the words named for it. The kernel's code was again the same before and after, all 2,314,743 bytes, and its image was not. The list of kernel stops fits both kernels: 2,611 lines for the release kernel and 2,652 for the alpha's, and none refused. As a control, one digest in a copy of the list was changed, and 2 lines were refused.

**What ran for what `Surface` prints,** on 2026-12-24 from 05:10:32Z to 05:10:52Z, under the turn lock, in a copy of `3c11f836` with the two files of this change:
- **The compiler:** formatting and Clippy gave no warning.
- **The tests:** all 14 of the crate passed, the 2 new ones by name.
- **The controls:** each of the 6 was caught by the test named for it, with the words named for it. 3 are new: the derived `Debug` put back, a public type that nobody judged, and `Rect` not printed any more. The other 3 are those of `blend_shades`.
- **For `x86_64-unknown-none`:** what the library asks for outside itself is looked at as `intuence-font`'s entry of TASKS item 442 says. It asks for `memset` and `Formatter::write_str`. For the first time the look also covered six small public functions that are only built where they are used, `Surface::new` among them, and found nothing more. With the derived `Debug` put back it found the names that this brings.
- **Not in this turn:** the crates that use this one, `ui/controls` and the kernel; the kernel's boot proof of the rasterizer; and `cargo xtask check`.
