# TASKS item 386: `package-test` looks at the picture of a refused start

- **Files:** `developer-tools/xtask/src/package_test/refusal_picture.rs`: new, what judges the picture, with its host tests;
  `developer-tools/xtask/src/package_test.rs`: the call in the case of the refused start
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2027-01-01: `refusal_picture.rs`, written and tested in a small
  crate of its own outside the repository. The coordinating session (an AI session): the call
- **Applicable specifications:** none new. The pictures are binary PPMs, as QEMU writes them
- **Architecture decision:** ADR-0002, its section on TASKS item 386. The Founder session decided who writes which part (owner
  items 440 and 615)
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session (an AI session) read `refusal_picture.rs` on 2027-01-01. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** on 2027-01-01, in the file's own crate: its eight host tests; the three pictures of the look below, judged
  right, and the firmware's own picture, refused for a third colour; and six planted faults, each caught by the tests meant for
  it. With the call, on the development Mac: all 1,705 host tests of xtask, and the whole `package-test`. Two planted loaders were
  each caught by the question meant for them: one that doesn't clear the screens, by a third colour, and one whose rows aren't
  broken at 79 letters, by a letter's point in column 82. Linux's run is the pull request's. On Windows the case doesn't run,
  since its stand-in for the window is a POSIX shell script
- **Known external firmware/data dependencies:** QEMU's EDK2 firmware (OVMF) in the tests. That it draws a picture before the
  loader, and that its letters are 8 points wide, was seen in its starts, and not read in its source
- **Open-source references consulted (§3):** none

## Narrative

**What was missing.** `package-test` had a start that the loader refuses. It held the words of the record, and that the screen
stays as it is. It didn't ask whether a row was cut on that screen, nor whether the firmware's own picture still stood under
the text.

**What it asks now,** of the picture that it took before as well, so no start is added:

- **Two colours alone on the whole screen,** the ground's and the letters'. A firmware's picture that stayed would have brought
  more. One colour alone is refused too, since then nothing is written there. That was the older question of this case, and the
  new one takes its place.
- **Nothing right of the band that a row may take:** 79 letters of 8 points, from the first letter on. A line that the loader
  didn't break would go on to the right.

If one of them isn't so, its words name the colour or the column, and the place.

**What was known:** QA's report 10 had looked at five refused starts on a Mac. No word was cut, and nothing of the firmware was
left. It had no picture from before the loader.

**The look before it** (2027-01-01, one Mac, QEMU 11.2.0's software processor): three refused starts of the package built from
`main` `33e3a408`, each with pictures from before the loader and from behind its last line.

- At 1280 by 800, the package's own size, the firmware's picture was there before the loader, in 65 colours, and two colours
  were left behind the loader's last line.
- At 640 by 480 and at 1920 by 1080 no picture of the firmware's was caught beforehand, so that it goes isn't shown there. The
  look counted both starts as not run for that reason.
- No row was cut in any of the three. The longest ended at point 614, where a row may reach 632.

**What it doesn't tell:**

- **Other words on the screen.** The record's are held, and the loader makes both from the same text.
- **A row that ends a word too early.** It cuts nothing.
- **That the firmware's picture was there before.** The planted fault, a loader that doesn't clear the screens, shows that the
  question sees it.
- **A physical computer, or another firmware.** That a letter is 8 points wide was measured with the firmware of QEMU 11.2.0
  alone. If another one draws wider letters, the band is too narrow there, and a good picture is refused.
