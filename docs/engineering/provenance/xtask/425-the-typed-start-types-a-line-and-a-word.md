# TASKS item 425: the typed start types a line and a word, and borrows QA's search for it

- **Files:** `developer-tools/xtask/src/typed_start.rs`, `typed_start/page.rs` and `typed_start/tests.rs`: what is typed, the four
  pages that are waited for, and how the record is searched; `developer-tools/xtask/src/package_test.rs`: that the one who types
  there is a tester; `developer-tools/xtask/Cargo.toml` and `Cargo.lock`: the one dependency more
- **Authoring agent or contributor:** the coordinating session (an AI session, Claude Opus 5.6), 2027-01-01. The search that is
  borrowed is lane D's, parted from the rest of its tool for this, with an entry of its own under `alpha-qa`
- **Applicable specifications:** none new
- **Architecture decision:** none new. ADR-0024's T12 has the words of the program's page. The Founder session decided that
  `package-test` types on all three systems, and may borrow the search and nothing else of QA's tool (2027-01-01, owner items 440,
  615 and 622)
- **Source dependencies:** one first-party library more, `alpha-qa`, of which its `typed_search` alone is called. That crate
  depends on no other, and a test of its own holds that. xtask never runs the tool
- **Toolchain requirements:** unchanged
- **Code review:** each of the four pages is held against a picture that two AI sessions read, each alone, word for word. No person
  has read them, and no person has reviewed the change
- **Licensing status:** unchanged
- **Test evidence:** on the development Mac, inside `cargo xtask exclusive`, with QEMU 11.2.0 and its software processor. On 2027-01-01 and
  2027-01-02, 23:40Z to 00:00Z: `cargo xtask package-test` in 524 seconds, `boot-alpha` in 423 and `boot-open-record` in 186, each passed.
  They ran on a draft with the same change, but for the host test on all four pages. With that test, on 2027-01-02, 01:37Z to 01:45Z: the
  formatter and Clippy named nothing, and 1,710 tests of xtask and 393 of `alpha-qa` passed. Three planted faults were caught, and one that
  a start can't see led to that test (Narrative). Windows and GitHub's machines: in the pull request
- **Known external firmware/data dependencies:** unchanged: the release's font, by which the pages are drawn
- **Open-source references consulted (§3):** none

## Narrative

**What was missing.** `package-test` typed one word of six letters into the program, and then Esc. QA's row T1 asks for more: a line
with a capital, a comma and figures, Enter, a word of QA's own list, and Backspace. And it asks that the word is nowhere, by QA's
own search.

**What it does now,** in each typed start of `package-test`, `boot-alpha` and `boot-open-record`:

- It types a line of 15 signs, Enter, one of the 24 words of QA's list, and one Backspace. The word is always the same one.
- It waits for four pages in turn, each drawn by our own library and compared to the last pixel: the empty one, the one with the
  line and the whole word, the one without the word's last letter, and the one with the question behind the first Esc.
- It searches the record for four letters of the word in a row, by QA's own search and in each form that QA's list names, and
  beside it by the older search of this tool, which stays as it was. A find that QA calls open, since it could be chance, needs a
  second start with another word. That is QA's own part, and isn't asked for here.

**Which test sees which fault.** The pages that a start waits for are drawn with the library that the program draws with. So a fault
in that library, in the controls or in the font is in both pictures, and no start sees it. A planted fault showed that: with a
library that drops the third letter typed, `package-test` passed.

- **A fault in the library** is seen by the host test `the_four_pages_are_the_pictures_that_were_read`. It holds each of the four
  pages by the hash of a picture that was read. It needs no start, and it says nothing of one.
- **A fault on the way to the screen,** in the keys, the program's own calls, the loan or the copy, is seen by a start: the page that
  is drawn is right, and the screen has another one.

| Planted fault | Caught by |
|---|---|
| The library drops the third letter typed, in silence | `the_four_pages_are_the_pictures_that_were_read` alone, on the page with the word. `package-test` passes |
| The program itself loses the third letter on its way to the page | `package-test`: the page with what was typed was not on the screen within 60 seconds, by 700 of its 1,024,000 pixels |
| The first Esc ends the program though words stand on the page | `package-test`: the program had ended when its question was due |

**How long the question stands before the second Esc** depends on who types: 400 ms in the boots of our own tests, and a second in
`package-test`, which starts the package as a tester does. The program lets that key count after 300 ms.

**A find on the way:** on `main` QA's tool couldn't be compiled on Windows at all. One of its files used another one that isn't
built there, and no job compiled the tool there, so nobody had seen it. It can be now, and since xtask links the library, GitHub's
Windows job compiles it in every run.
