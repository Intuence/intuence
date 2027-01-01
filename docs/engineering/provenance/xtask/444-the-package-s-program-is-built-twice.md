# TASKS item 444: the gate on reproducible builds compares the program that a person types into

- **Files:** `src/reproducible.rs`: the two files of that program, `has_both_mediums` and its test, new; `src/ring3.rs`:
  `link_programs`, `medium_files_in` and `MEDIUM_PROGRAMS`; `src/ring3/loader.rs`: the medium as an argument, and `files_of`,
  new. `src/package.rs`: `Cargo.lock` goes to the package's library, and the refusal of a list with a name too many
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), and the coordinating session (Claude Opus 5.6) for
  `src/package.rs`, 2026-12-31
- **Applicable specifications:** none
- **Architecture decision:** ADR-0024 T12; ADR-0013 Amendment 6, N4 with its notes; TASKS item 444
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session's of lane A's part (an AI session), on 2026-12-31. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** on a Mac, 2027-01-01: xtask's 1,697 host tests passed. Three faults were planted in the gate's look at its own list,
  one at a time: it takes any program for a medium's, it takes any kind of file for the one that it wants, and it asks for our own
  medium's program alone. `the_gate_wants_the_program_of_each_medium` caught each, as forecast. A fourth, in `src/package.rs`, let a
  package for testers lack more than every build's kernel expects, and was caught too. The gate itself ran in the whole `cargo xtask check` on the commit
  that lands, named in its pull request
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The gate builds what a boot is made of in two folders and compares the two, byte for byte. A Loader Service knows one program, so
each folder has the program of one boot medium. In both of the gate's folders that was the program of our own boots. The one that a
person types into was in neither, and nothing compared it.

**Now each folder has its two files too:** what the linker wrote, and the image before it is signed. They stand with the other
programs' files, so the gate's list of images has no row more.

**The gate looks at its own list first.** Both files of both programs have to be there. Otherwise it could compare one program and
say that all is the same.

**The package's notices:** `package` gives the lock file of its build to the package's library, which finds out by it what notices
the program owes, and refuses a package that lacks one.

**No check is on the alpha's list for a time any more.** So `package` refuses a package for testers by names alone: the list of the
package's kernel has to be every build's list.

**What this does not show.** The gate doesn't build the package's own kernel, with the Loader Service that knows this program. Two of
GitHub's jobs build the whole package, on two systems, and compare the finished files. Both have the same folder's name, so a folder's
name that got into that one kernel would not be seen.
