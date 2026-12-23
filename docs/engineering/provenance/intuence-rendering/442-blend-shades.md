# TASKS item 442: a color drawn through shades of grey

- **Files:** `src/shades.rs`, new, and in `src/lib.rs` the one line that names it, with its comment, below all code that the kernel uses.
- **Authoring agent or contributor:** the R&D Lead session (Claude Opus 5.6), 2026-12-23.
- **Applicable specifications:** none.
- **Architecture decision:** ADR-0024 T4 step 9.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** the coordinating session's, one AI review, by reading: `src/shades.rs` whole, with its two tests, on 2026-12-23. No person has reviewed it.
- **Licensing status:** unchanged.
- **Test evidence:** two host tests, with three controls, and the kernel's image before and after the change.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

`Surface::blend_shades` draws one color through a mask of shades, as letters are drawn. It uses the crate's own `blend` for each pixel. The kernel links this crate and does not call the new function.

The kernel's image is not the same file as before, and its code is. In the first compile (draft 2, against `4241a571`) all 2,314,743 bytes of the kernel's code were the same before and after. The carried program `first_frame`, which draws with this crate, kept its code too, but its read-only part became 4 bytes longer, so the kernel's read-only data behind it moved. The Chief Security Architect session compared the two saved images and reads it so: the 4 bytes are in the program's unwinding tables, whose records stand in a slightly different order; before them only two length fields of the program's header differ, so none of its constants or texts has changed; and what stands behind has only moved, up to the padding. That was its own reading, and no check of the turn. That the new module sets this off is an inference: nobody has built the kernel with the module left out.

**What ran,** in the turn that `intuence-font`'s entry of TASKS item 442 names. Both tests passed, and the three controls were each caught by the test named for it, with the words named for it. The kernel's code was again the same before and after, all 2,314,743 bytes, and its image was not. The list of kernel stops fits both kernels: 2,611 lines for the release kernel and 2,652 for the alpha's, and none refused. As a control, one digest in a copy of the list was changed, and 2 lines were refused.
