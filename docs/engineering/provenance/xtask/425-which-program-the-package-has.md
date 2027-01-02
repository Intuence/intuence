# TASKS item 425: `package-test` says by three SHA-256 which program the package has

- **Files:** `developer-tools/xtask/src/package_test/its_program.rs`: new, the three numbers and what they have to be, with its host
  tests; `developer-tools/xtask/src/package_test.rs`: the call, before any start; `developer-tools/xtask/src/first_program.rs`:
  `signed_for`, which gives the signed program of any medium
- **Authoring agent or contributor:** the coordinating session (an AI session, Claude Opus 5.6), 2027-01-01
- **Applicable specifications:** none new
- **Architecture decision:** none new. It is the row U1 of QA's list
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** on the development Mac, inside `cargo xtask exclusive`, 2027-01-01, 23:40Z to 23:50Z: the formatter and Clippy named
  nothing, all tests of xtask passed, and `cargo xtask package-test` passed in 524 seconds and told the three numbers. Two planted faults on
  2027-01-02, each caught in the words that were written down before: a package that is the one of our own typing tests in every file, which
  this comparison refuses before any start; and the twin in the place of the ordinary program, for which the build makes no package at all
- **Known external firmware/data dependencies:** unchanged
- **Open-source references consulted (§3):** none

## Narrative

**What it is for.** The program that a person types into has a twin for our own tests, which shows on the screen what was typed. A
tester must never get the twin. The package's build searches each file for a text that only the twin has (TASKS item 479). That is
one way to see it, and it rests on that text.

**What is new** is a second way that rests on no text: the SHA-256 of whole files. `package-test` unpacks the package as a tester
does, and then compares three numbers:

- the program's file in the unpacked package;
- the program that this very run built and signed for the package;
- the twin that this run built and signed for the package of our own typing tests.

The first two have to be the same, and the third another one. The result gives all three. If the twin and the ordinary program were
ever one file, the numbers could tell nothing, so that is refused as well.

**What it costs:** the twin's own build in each run of `package-test`.

**What it doesn't compare:** the two kernels. Each starts the one program that it was built with. So a package with the twin's kernel
and the ordinary program doesn't start its program, and the typed start tells of that.
