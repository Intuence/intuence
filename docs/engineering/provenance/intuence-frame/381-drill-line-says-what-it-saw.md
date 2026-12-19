# TASKS item 381: the park drill's line says what it saw

- **Files:** `framekernel/frame/src/smp.rs`: `drill_and_report`'s line in normal builds (`cfg(not(intuence_late_ap))`)
- **Authoring agent or contributor:** lane A (Claude Opus 5.5), 2026-12-17
- **Applicable specifications:** none new; the MP initialization protocol (Intel SDM Vol. 3A), as TASKS item 250's entry cites it
- **Architecture decision:** ADR-0008 C7 and its dated note of 2026-12-17; TASKS items 250, 380 and 381, the plan accepted under owner item 440 on 2026-12-17
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session and the Founder session read the plan and the evidence (owner item 441); no person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** on the development Mac under `cargo xtask exclusive`, Rust 1.100.0, 2026-12-17 and 2026-12-18: C1 (the old words planted back) and C2 (the drill's INIT not sent) each refused by `cargo xtask boot-test` by name; `boot-test`, two `boot-matrix` runs and `boot-late-ap` passed at `619e255d`; `check`, `boot-test`, `package-test` and the quick gates passed at `3816e781`. The comparison with `main`'s boot matrices clears it on a reading, after seeing the data; the blind test is pending in the next kernel batch's matrices under v3. TASKS item 381's entry has the figures and the images' hashes. On Rust 1.100.1, after merging piece 2 at `8a9d4b8a` (which holds `main` at `34651c33`): `cargo xtask check` passed with the regenerated tables (TASKS item 381's entry).
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The park drill sends one processor INIT while it counts, and watches its count for 1000 us. The normal image's line called a count that stood still "parked true". A millisecond of stillness does not show that the INIT stopped the processor: under TCG a processor with no host time stands still too (TASKS item 380's reading). The line now says what was seen, "it stood still for 1000 us", or "it did not stand still; …" when the count moved.

Only the words change. What `drill_and_report` returns, and every decision, are the same, and no line of the file is added or removed, so no panic location moves. The late build's line (TASKS item 380) is unchanged.
