# TASKS item 423: the boot data's bases and stack are checked, a deadline is reached, and each distance is read once

- **Files:** `framekernel/frame/src/boot.rs`: `validate`, `check_stack_region`, two reasons and the tests;
  `framekernel/frame/src/early.rs`: the call in `read_boot_info`; `framekernel/frame/src/clock.rs`: `reached` and its test;
  `framekernel/frame/src/iommu.rs`: `poll`; `framekernel/frame/src/domains.rs`: `node_order` and two tests
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-23, from its plan of the same day
- **Applicable specifications:** none new. The end of physical memory, 2^52, is the limit that `intuence-paging` has already
  (`PHYSICAL_LIMIT`)
- **Architecture decision:** ADR-0004, H2 and H3; TASKS item 423
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** The coordinating session and the Chief Security Architect session, both AI sessions, read the change on
  2026-12-23. On 2026-12-24 the second one compared the final files with what it had read. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's 524 host tests passed on a trial commit with the same code, 2026-12-24. New:
  `validate_keeps_the_direct_map_s_base_in_its_window_and_on_1_gib`,
  `validate_keeps_the_image_s_base_in_its_window_and_on_2_mib`, `validate_keeps_the_image_inside_physical_memory`,
  `validate_keeps_the_boot_stack_whole_with_room_for_its_guard`,
  `the_stack_s_region_is_the_stack_and_its_guard_page_and_nothing_else`,
  `a_deadline_is_reached_at_its_own_count_and_not_before`, `each_distance_between_two_nodes_is_asked_for_once` and
  `every_node_is_in_the_order_once_whatever_the_distances_are`. The controls are in TASKS item 423's entry, planted in copies of
  `5067f416` with TASKS items 421 and 423, where this crate's changed files are the same
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The loader's own rules for the two bases (`intuence_paging::layout`) are what `validate` checks, with the same constants. The
tests write the numbers out themselves, so that a wrong constant would show.

`check_stack_region` is needed beside `validate`: the page tables leave the first page of a stack's region out only if it is
the guard page. With a region that begins elsewhere, the guard page could be mapped.

`reached` is one line. It has a function of its own because the four waits that use it are built for the kernel's target only,
where no host test runs.
