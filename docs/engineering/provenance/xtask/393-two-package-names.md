# TASKS item 393: `cargo xtask package` gives the ZIP file and its folder each a name, and holds the folder's to `alpha-999`

- **Files:** `src/package.rs`: `Names`, `packed`, `Package`'s fields and `build`; the tests
  `the_line_that_starts_the_package_opens_the_folder_in_the_zip`, `a_release_has_no_package_yet` and
  `the_floor_refuses_what_the_zip_would_still_write`, new;
  `every_name_in_the_package_fits_the_zip_under_its_folder` and `today_s_store_names_are_refused`, changed
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-22, from lane C2's plan of the same day
- **Applicable specifications:** PKWARE's APPNOTE, §4.3.12 and §4.3.16, as for `alpha-package`'s writer: a test reads the
  names back from the ZIP file's central directory
- **Architecture decision:** the Founder session's rulings on the plan, 2026-12-22 (owner item 440). TASKS item 393's entry
  has them
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the whole change on 2026-12-22 before it was compiled, and
  corrected the owner item that two comments cite. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests, 1348 passed and 3 ignored, the five new or changed ones by name. Control: with
  the ZIP file's name given to the page's lines, the first of them failed. The list of the kernel's stops, judged by its own
  test on both kernels, refused nothing
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

`build` makes both names before it builds anything, from the version crate's one answer. A release is refused there, in
words, because the folder in its package has no name yet. `Package.name` is the folder's, which the page's lines open, and
the ZIP file's name stands in `Package.path` alone.

While one text served for both, a mix-up could not show. Now it can, so a test reads the folder back from the ZIP file and
compares it with the one that each system's start line opens.

**The floor.** TASKS item 389's test held the names to the ZIP's limit under the folder of the day. It now holds them under
the folder of an `alpha-999` too, and prints the room under both: 8 and 2 bytes on 2026-12-22. Two controls run with it
every time. The folder's name in its old form is refused at the version after Alpha 1. And a path one byte over the room is
refused, though Alpha 1's own package would still be written with it, which the ZIP's own check would not have shown.
