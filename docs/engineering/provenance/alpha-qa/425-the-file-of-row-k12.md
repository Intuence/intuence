# TASKS item 425: alpha-qa makes and compares row K12's file

- **Files:** `src/same_files.rs` and `src/typed_field.rs` (new), `src/groups.rs`, `src/lib.rs`, `src/options.rs`, `src/plant.rs`,
  `src/program_lines.rs`, `src/typed_start.rs`, `README.md`
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2027-01-01. The loader's change is the coordinating session's
- **Applicable specifications:** none
- **Architecture decision:** none. Owner item 663 says that the small screen counts for Alpha 2 on a file built for it, and on what terms
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session: read the commit whole on 2027-01-01, by reading alone. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** on one Mac (macOS 27.3.1, Apple M1 Max, Rust 1.100.1, QEMU 11.2.0), inside `cargo xtask exclusive`, on drafts of
  the commit. The first four turns are on the file and its comparison, and the others on the page too
  - **2027-01-01, 13:47Z to 13:48Z:** format and Clippy with `-D warnings` clean; 345 tests of the library and 9 in `tests/` passed
  - **2027-01-01, 13:49Z to 13:51Z:** 23 planted faults, one at a time, each caught by the test named beforehand, with words that no other
    fault left: 11 in the comparison, 3 in the plants, 4 in what has to be given, and 5 in the two rows. The 345 tests passed before and
    after them
  - **2027-01-01, 14:03Z to 14:06Z, three real packages:** the tested one was the package of pull request 709. It was built
    on this Mac, and by the coordinating session's record three of GitHub's jobs printed the same SHA-256 for theirs. The copy with
    nothing planted gave its loader, byte for byte. 11 of the planted package's 13 files were the tested ones. It started once, without a
    window, with status 0 and 640 by 400 in its record. Two wrong sets of packages were refused, and nothing was started. **Row D1 failed
    in this run:** the tool held page 1 against the text of its own commit, and the package is older
  - **2027-01-01, 14:07Z to 14:08Z, the same packages again,** with the page text of the package's own commit (`--screens`): 10 rows
    passed, none failed, and K12 was not run, as forecast for every row
  - **2027-01-01, 15:57Z to 15:58Z,** with the reading of the page: format and Clippy clean; 368 tests of the library and 9 in `tests/`
    passed
  - **2027-01-01, 15:58Z to 16:00Z:** 14 planted faults in the reading of the page, one at a time, each caught by the test named beforehand,
    with words that no other fault left. The 368 tests passed before and after them
  - **2027-01-01, 16:00Z to 16:03Z, a real package with the typing program,** from a draft of TASKS item 444: 12 rows passed,
    none failed, and 10 are for a person, as forecast for every row. 11 of 13 files were the tested ones, and the copy with nothing
    planted was the tested package again. Six numbered lines stood in the field before the words on more above came
  - **The three pictures of that page** were read by two AI sessions, lane D's and the HCI Architect's, each alone and without seeing the
    other's reading. Both wrote down the same words, the same breaks of the lines and the same six lines, and found nothing cut off. Each
    then held its reading against ADR-0024's T12, with no difference. **The limit:** the HCI Architect session wrote those sentences
    itself, and both knew what the pictures were about. No person has read them. The coordinating session held the two against each other
  - **2027-01-01, 16:48Z to 16:58Z, in the last form, with the three hashes:** format and Clippy clean and 370 tests of the library; then
    the 14 faults once more, and 3 new ones in the hashes, all caught. Of the 23 older faults 20 weren't planted again: the functions that
    they go into are the same, letter for letter. The other 3 had the test of the row's first judgement, which the one on the page replaced
  - **2027-01-01, 17:00Z to 17:03Z, the package of pull request 716's head** (021217f5): 14 rows passed, none failed, and 9 are for a
    person. K12 passed by the three kept pictures, to the last pixel, on another package than the one that they were read from
  - **Not shown:** a package of Alpha 2 itself, since none exists yet
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**What it is for.** The smallest screen that QEMU 11.2.0's firmware gave the package on the development Mac is 640 by 480. The typing
program's page is made for 640 by 400 too. So Alpha 2's own file can't be tested there. The owner allowed a file that is built for this one
row, if only the two values of the screen differ and hashes show it. That is no pattern for another row.

**What is built.** The plant `loader-screen` cuts the size that the loader hands to the kernel to 640 by 400. The kernel and the program
stay as they are. D9's two files have their cut in the kernel, and don't show this.

**What is compared, byte for byte, before anything is started:**

- **The built package** may differ from the tested one in the loader, and in two lines of `MANIFEST.txt`: the commit's and the loader's.
  The loader and its line have to differ: a list that still has the tested loader's hash is refused.
- **The unchanged package** comes from a copy that was made the same way, with the plant `unchanged`, which edits nothing. It may differ in
  the commit's line alone. So its loader is the tested one's, and the way of building brings nothing of its own.
- **If anything else differs,** nothing is started, and both rows are "not run". That is no failure of the system.

**What it doesn't show.** The two loader files may differ in more than two places, since a compiler may place other code anew for the two
values. The planted lines show it for the source. The firmware's own small screen isn't tried either.

**How the page is read.** The tool types the lines "1" to "9", with a look at the page after each. It knows no letter of that page, so it
goes by the rows of pixels that change. As long as the field has room, each change begins lower than the one before. The words on more
above have a row of their own over the field, so they are the first change above the first line. The lines that stood until then are
counted, and three are the fewest. Whether the words are right and whole, a kept picture says that somebody has read once. Three are kept,
by their SHA-256. If the page or its font changes, the row fails until somebody has read the new ones. The page's rules are from ADR-0024,
T12, and not from the program's sources.
