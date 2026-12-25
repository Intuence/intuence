# TASKS item 423: the direct map ends inside its window

- **Files:** `framekernel/paging/src/layout.rs`: `build`, `DIRECT_MAP_WINDOW_END` and one test
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-23, from its plan of the same day
- **Applicable specifications:** none
- **Architecture decision:** ADR-0004, H2; TASKS item 423
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** The coordinating session and the Chief Security Architect session, both AI sessions, read the change on
  2026-12-23. On 2026-12-24 the second one compared the final files with what it had read. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's 59 host tests passed on a trial commit with the same code, 2026-12-24. New:
  `the_direct_map_ends_inside_its_window`. The controls are in TASKS item 423's entry, planted in copies of `5067f416` with TASKS
  items 421 and 423, where this crate's changed files are the same
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The kernel stacks' window begins where the direct map's ends. `build` works out each region's end with a check, and returns
`MapError::Overflow` if it is past the window.
