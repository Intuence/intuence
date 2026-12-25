# TASKS item 452: the list of the kernel's stops has one row less

- **Files:** `src/kernel_stops.tsv`: one row is gone, the overflow of `ms * 1_000_000` in `framekernel::storage::cpu_command`
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-24, by TASKS item 413's tool
- **Applicable specifications:** none
- **Architecture decision:** TASKS items 350 and 367, the closed list
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, compared the tool's three tables with the ones before on 2026-12-24. No
  person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** `cargo xtask kernel-stops --propose`, on both kernels with TASKS item 452's two changes: one row goes, and no other
  row, indirect call or digest changes. The table is that proposal, byte for byte. The tool ran again on a trial join with TASKS items
  421 and 423 (2026-12-24), and on the join with `main` that lands (`1deeb942`, 2026-12-25). Both times it proposed the join's own three
  tables, byte for byte.
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The disk proof's command asks for its deadline before it is submitted, and the answer is one of two fixed numbers. So the compiler
rules out that the product overflows, and neither kernel holds that stop any more.
