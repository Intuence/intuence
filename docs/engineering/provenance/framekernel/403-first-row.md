# TASKS item 403: the first row of the alpha's pages says which alpha it is, or that it is none

- **Files:** `src/alpha_page.rs`: `title` and `LONGEST_VERSION`. `src/alpha.rs`: two refusals when it is compiled.
  `src/alpha_page/first.txt`, `last.txt` and `last-kvm.txt`: their first row. `src/alpha_page/tests.rs`: `shown`,
  `title_row` and the test `the_first_row_says_which_alpha_it_is_or_that_it_is_none`
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-22, from its own plan of the same day
- **Applicable specifications:** none
- **Architecture decision:** the Founder session's rulings on the plan, 2026-12-22 (owner item 440). TASKS item 403's entry
  has them
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the whole change on 2026-12-22 before it was compiled. It
  adds no `unsafe`. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests, 850 and 3 in its documentation, passed at `0.1.0-dev` and at `0.1.0-alpha.1`, the
  new one by its name. Controls: with one letter of either row changed in the code, that test failed. At version `0.1.0`, and at
  one of 34 characters, the alpha's kernel was refused with this change's words, while the other kernel was built. The list
  of the kernel's stops: two rows went and one came, at each of three versions, and none of the other kernel. The alpha's
  seven boots at `0.1.0-alpha.1` passed on a Mac, with the project's own build of QEMU 11.2.0
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

Both pages begin with the product's name, and then with what the version crate says of the build: `Alpha 1`, or
`not an alpha`. An alpha's row ends with "A development snapshot", and its version is not on the page. The row of a build
that is no alpha ends with its own version, in the same column.

**Two builds are refused when the alpha's kernel is compiled.** A release has no words for the row, because the owner has
not decided them. A version of more than 33 characters would leave less than two blanks before it. Every other kernel is
compiled as before, since it has no such page.

**The list of the kernel's stops.** `title` adds the row's column and a text's length, with overflow checks on. The compiler
used to put `title` into both its callers, and with this change it stays a function of its own. So the list lost the row
under each caller and got one under `title`. The sum there is at most 78: the row's words end at column 45 at most, and the
text after them has at most 33 characters.

**The three sample pages** hold Alpha 1's row, as the screens' page does. The tests put the row of the day's version in its
place, so they pass for every version. The new test holds the rows themselves: Alpha 1's against the samples, and the other
against a text written out in the test.
