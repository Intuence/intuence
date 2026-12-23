# TASKS item 425: alpha-qa searches for typed text in what a start wrote

- **Files:** `src/typed_search.rs`, `src/typed_numbers.rs` and `src/typed_settle.rs` (all new); `src/lib.rs`
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2026-12-23
- **Applicable specifications:** scan code set 1 and the USB HID Usage Tables' keyboard page, for the letters' numbers alone
- **Architecture decision:** ADR-0022, I3, for the form of the events that a program gets
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** one turn of `cargo xtask exclusive` on 2026-12-23 (macOS 27.0.1, Apple M1 Max, Rust 1.100.1), in a throwaway
  copy of this tree that had the two changes of TASKS item 425's next commit too, on the code as it is here. It started no machine
  - **The crate:** format, Clippy with `-D warnings` and the provenance gate clean; 191 unit tests pass, 38 of them for this part
  - **Its conditions:** 157 changes, one at a time: 89 to the search, 48 to the written numbers and 20 to the second start. Each makes
    the test fail that is for it, with the words that were written down before
  - **How often chance gives a find:** the finished search, in every form and with all 24 words, over 745 kept files of earlier
    starts, 282 of them different and 169 of those records, in 86.2 s. Nobody typed in any of them. None fails at once in 4,056 pairs
    of a different record and a word, which still allows about 1 in 1,350. Seven are open: two of word 1, and one each of the words
    4, 5, 10, 18 and 22
  - **The same by a second program,** which was written apart from this search and is not part of the repository, on the same files:
    none that fails at once either, and the same seven open ones. It had found seven more for the ninth word as it was then. That
    word was replaced, and the new one has none there. This is a check, and no estimate for the new word
  - **The longest kept record,** 184,503 bytes, with its 2,088 copies: the whole search took 10.2 s. The limit was 60 s
  - **Two whole kept starts, judged as this test would,** one of the published Alpha 1 (`22b4106f…`) and one of a trial package: no
    word of the 24 has a part in the package as it ships, nor in the 7 files that were searched. All 2,088 forms were found in copies
    of each start's own record. Both starts are "not run", as they must be, since nobody typed in them. 12 and 13 files were passed
    over and named, the 13th being the firmware. Nobody had taken the first look at the time of those starts. The package, unpacked
    again, stood for it
  - **Two parts in rows of decimal digits:** another program, which is not part of the repository, looked for them on 2026-12-23 in 571
    of those files, 253 of them different. It found none. Four files had one part by itself, each of five digits. The zero means
    something, because the records hold enough digits: about 9 such parts of five digits were to be expected in the different
    records, and 3 came
  - **Not tried:** a start in which somebody typed. No program that takes typed text exists yet. So no record of that kind has been
    searched, and the first one is measured in the same way before a result of this test counts
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**Why.** The testers' guide will say that what is typed into the program is not in the record. That needs more than a search for the
word as it stands. A leak could be the keys' numbers, each on a line of its own or many in one long number.

**The search and the forms are two pieces of code.** The search reads bytes and written numbers, and looks for four letters in a row
at any even distance. The list of forms writes the word as the test's plan names them, 2088 ways in all. For each start the word is
written once in each form into a copy of that start's own record, and every copy has to be caught. If one is not, the result is "not
run", and no pass.

**"Not run" hides nothing.** The files are searched first. A find is a failure, whatever else is not known about the start.

**A word that never arrived is in no file either.** So a pass needs what showed the whole word on the program's page, in the same
start. The word is private: no result names it, no file's name with it is told, and words about the arrival that have it in them are
refused. An open find, below, is told with its four numbers and their lines, since somebody may have to read them.

**Numbers that are written one by one have two kinds of finds.** The first try took any four numbers at one even distance for a failure.
In kept records that nobody had typed into it found 14 such fours, all of them small counters. So the search asks what stands around
the numbers:
- **It fails at once** if the numbers follow one another directly, if the text between them is alike, or if they stand at the same place
  in lines of one shape, one, two or four such lines apart. So do six letters in a row, and two parts of four that share no letter.
  For this each word, and each row of words, is read as one sign. The line was drawn from how this project's code writes a line.
- **Any other four letters are open.** The start is then "not settled", and that is no pass.

**The numbers are read in four ways:** in hexadecimal, in decimal, in hexadecimal beside letters that stand alone, and each as it is
written. Each way is used once more without the first number of each line, for a dump with addresses. An open find counts in the first
two ways alone, and a find that fails at once counts in all eight.

**A second start settles an open find,** with another word, in a freshly unpacked folder, with the same options and the same way out. If
the new word is found in the same kind of number and at the same distance, the test has failed. If only the first word is there again,
in the same rows, that was chance, since nobody typed it there. If neither is there, somebody has to read what the four numbers count.
The tool takes in no such reading, so that only a start can turn an open find into a pass. A second start whose own word nobody saw on
the page settles nothing. The Founder session decided all this on 2026-12-23.

**Decimal numbers with nothing between them** can't be parted, and four letters can be only five digits long there. Six letters in a
row are a find. So are two parts of four or five in one file, if the same kind of number stands for both, and they share no letter. The
kinds are nine, and each is searched for by itself. One part alone is counted, by its length and without its digits. The Founder
session decided it on 2026-12-23.

**A file that was there before the first key is not searched, if every byte of it is still the same.** Those bytes can't hold what came
later. The folder is read whole twice, and the names and the bytes are compared, never the size or the time. The Founder session
decided it on 2026-12-23, after a first try of this search had found words by chance in the firmware's file, which the start file
copies into the folder.
- The first look has to end before the first key, and the second to begin after QEMU has ended. If a look was taken at another time,
  no file is passed over, and there is no pass.
- The record and the terminal's words are always searched. So are links, and a file whose SHA-256 can't be told.
- A file that the first look could not read is searched. One that the second could not read makes the result "not run".
- The result names each file that was passed over, with its size and its SHA-256.

**The words are fixed,** 24 of them. A kept picture has to show that the word was on the page, and nobody can keep a picture of a word
that did not exist before. No four letters in a row stand in two of them.

**Letters that stand alone** come in a word's order by chance: "128 B", "I/O", "MSI-X" and "I/O" hold b, o, x and i. The first try found
the first word that way in two records. So no word has four neighbours that all stand alone in records. Thirteen letters do: a, b, c,
d, g, i, k, o, r, s, t, w and x. They were counted on 2026-12-23 in 571 kept records and terminals' words: of Alpha 1, of a trial
build, and of nine files with planted faults. The letter a came 83532 times, s 37218, i 6490, o 3925, b 2731, x 1383, r 532, d 355,
k 350, w 171, c 150, g 95 and t 4 times.
**They have to be counted again whenever a record of a new kind comes,** such as the first one with the typing program.

**A control showed a gap in a test.** "Only the first number of such lines is looked at" was caught on 2026-12-23, but not as planned: the
text whose key stands in the second place was still found, in the reading without each line's first number. So no text in the test had a
key in the third place, and nothing showed that a leak there would be lost. The test has such a text now. The run stopped at this, and
the Founder session decided the change, in place of new words for the control alone.

**What this does not show:**
- Three letters or fewer, a single key, letters in another order, and a form that nobody thought of.
- Written numbers with other words around each key and another count of numbers in each line. A unit test holds such a text, and no rule
  finds it.
- A leak of four or five letters, each among other words, that is in one start and not in the next, if whoever reads the numbers takes
  them for counters.
- In rows of decimal digits, one part of five letters or fewer that is alone in its file, and two parts of two kinds.
- What is said to have shown the word is searched with the whole search, its numbers too. So a harmless number there can look like the
  word by chance, and the start is then "not run", with that reason.
- A file that is made and taken away again between the two looks, and what a file system keeps beside a file's bytes and its name, such
  as macOS's extended attributes.
- The SHA-256 of a file that was passed over is taken from the file right after the second look, and not from the bytes that were
  compared.

**If a look was taken at the wrong time, the result can be a failure by chance.** The firmware is searched then, and a find comes first.
Whoever reads such a result should look at the times first.
