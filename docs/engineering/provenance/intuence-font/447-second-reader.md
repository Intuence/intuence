# TASKS item 447: a second reader of the release's font, and the comparison of the two

- **Files:** all new, in `tests/font-nversion/`. The reader: `font_reader.py`, `test_font_reader.py`, `reader_controls.py`. Its
  lines and the comparison: `font_lines.py`, `compare_lines.py`, `test_font_lines.py`, `line_controls.py`, `font_controls.py`.
  The comparison with the development Mac's font engine, apart from these: `engine_calls.py`, `engine_compare.py` and their tests.
  `READINGS.md`; `LINE-FORMAT.md`, by the R&D Lead session, and its part on whole texts by the coordinating session; `texts.txt`, the
  list of ten short texts. And in `docs/adr/ADR-0024-text-and-first-controls.md` a dated note under "Tests" and a pointer in T4
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2026-12-23 and 2026-12-24, in a clean room: it never opened
  `intuence-font`, `intuence-outline`, the made-up fonts, their fuzz targets and seeds, their entries here, or TASKS item 442's
  text, commits and pull requests. One exception, on 2026-12-24 between 14:19Z and 14:49Z, when the reader had been finished since
  06:57Z that day: searches and listings that were too wide showed it one line of that item's text in `TASKS.md`, which says what
  comes next and that ADR-0024's T9 decides the font's measures, and the number of the line where that text begins; the title of pull
  request 631; a row of the requirements matrix with the paths of that item's files (`src/lib.rs` and `src/tests.rs` of both
  `ui/typography/font` and `ui/rendering/outline`, and `ui/rendering/src/shades.rs`); three lines of other sessions' notes, on that
  item's push, on its table of planted faults, and on two calls that a check had found in its code, `.count()` and `.enumerate()`; and
  file names in the coordinating session's notes. None of it says how the first reader reads the font. The coordinating session gave
  lane D the format of the lines, and that only after the reader had read the font
- **Applicable specifications:** OpenType 1.9.1 (Microsoft, `learn.microsoft.com/en-us/typography/opentype/spec/`), 18 pages:
  `otff`, `head`, `hhea`, `hmtx`, `maxp`, `cmap`, `loca`, `glyf`, `chapter2`, `gpos`, `gdef`, `kern`, `recom`, `features_ko`,
  `ttch01`, the index and `errata`, read on 2026-12-23, and `os2`, read on 2026-12-24. Each page's own date and SHA-256 stand in
  `READINGS.md`
- **Architecture decision:** ADR-0024, T9, with its notes of 2026-12-24: which kinds of rules Alpha 2 uses, and that a character keeps
  at least half of its own width
- **Source dependencies:** none. Python 3 with its standard library alone
- **Toolchain requirements:** Python 3 on the development Mac (3.14.7 here). Nothing of it is built, shipped or run by CI
- **Code review:** the coordinating session, an AI session, read each file whole before it ran. The Chief Security Architect session, an
  AI session too, read `engine_calls.py` and `engine_compare.py` before they ran. No person has reviewed any of it
- **Licensing status:** the scripts are the project's own (MIT OR Apache-2.0). The font isn't among them
- **Test evidence:** on 2026-12-23 and 2026-12-24 (macOS 27.0.1, Apple M1 Max, Python 3.14.7), each run once
  - **The reader:** 46 tests on bytes made by hand, with the answers worked out on paper; 19 faults planted in a copy, each caught by the
    test that was named for it
  - **Its lines and the comparison:** 35 tests of the same kind; 32 planted faults, each caught by the test that was named for it
  - **The reader on the release's font,** `NotoSans-Regular.ttf`, SHA-256
    `f3961a9cde016d41a4879aecda1474d3a36d6bf54fa0e4643de029cc2248b0e8`: every number that the file gives about itself agrees with what
    was read
  - **The comparison on the font, held against the reader's own lines:** 27 faults in a copy of the output, in every kind of line, each
    named or refused as planned; 19 misreadings in a copy of the reader, each as planned. 10 were named, 1 stopped the reader, and 8
    change nothing in this file. A test on bytes made by hand shows each of the 8
  - **The comparison with `intuence-font`'s lines,** which the coordinating session had made on the same file: 36,702 lines on each side,
    all of them compared, and no difference. The two outputs are the same byte for byte, SHA-256
    `eb9ced1a91bc13649b7703fdebb8227c142ce355d1aa74c6fce7fece8a591bde`. The same 27 faults and 19 misreadings, now held against that
    output, came as planned again. The lines by kind, and how many different answers each kind had:
    - the font's size and heights: 1 line
    - widths: 2,965 lines, 597 different answers
    - outlines: 2,965 lines, 2,802 different answers
    - distances of two letters, where the font changes one: 4,002 lines, 23 different answers
    - places of accents, where the font moves one: 26,759 lines, 4,159 different answers
    - whole texts: 10 lines, 10 different answers
  - **The comparison with the development Mac's own font engine** (macOS 27.0.1, through its public functions alone), in two runs. 37 tests
    with a made-up engine passed before the second one. No figure of the engine stands here or in any file of the repository
    - **The first run ended with the status 2, so it doesn't count.** It compared the line's heights, 1,112,064 characters, of which 2
      differed, 2,965 widths and 2,965 outlines. It couldn't compare the 101,124 pairs, the 35,616 accents and the 10 texts. The engine
      can name a copy of the font for a piece of text, and the script took each copy for another font. Since then it goes by the font's own
      table `head` and by the size
    - **The second run compared these too.** It ended with the status 1, since something differs. 16 faults planted on our side came as
      planned. By kind:
      - the heights of a line: 1 compared, equal within 1/100 of a unit
      - characters and their drawings: 1,112,064 compared, all of Unicode, and 2 differ
      - widths: 2,965 compared, all exactly equal
      - outlines: 2,965 compared, all exactly equal
      - distances of two letters: 101,124 compared, 4,002 of them changed by the font, all exactly equal
      - places of accents: 34,583 compared. 26,053 are exactly equal, among them all 26,049 that the font moves. 8,530 differ
      - whole texts: 5 compared, 3 of them changed by the font. 4 are exactly equal, and 1 differs
    - **Not compared: 1,033 accents and 5 of the 10 texts.** The engine takes other drawings there than the characters' own, which Alpha 2
      doesn't do. The font moves 710 of these accents. For all of them only our two readers agree
    - **Not asked:** U+0000, U+000D and U+00AD in a line of text, where they have a meaning of their own. Their widths and outlines were
      compared
  - **The reason for each difference,** by the file's bytes and a page. None changed a reader
    - **U+0009 and U+000A:** the file maps neither to a drawing, and by the page on `cmap` such a character is missing. Both readers say so.
      The engine chooses otherwise
    - **The 8,530 accents:** the file has no rule for any of them, so the pages say nothing on where they go. Every one was asked against
      the rules of the kinds 2, 4 and 6, which our readers use, and none was passed over. The kinds 5 and 8, which ADR-0024 leaves out, have
      nothing for them either. In 7,801 of the 8,530 only the character stands in no list of the rules for accents, in 247 only the accent,
      in 71 neither. In 411 both do, and have no point together. Our readers leave the accent where the line stands. What to do there is
      decided with the first layout that types accents. ADR-0024 has that point in T4, where it is marked (C)
    - **Kind 2 was asked for these 8,530 alone,** and not for all accents. For the 26,053 that are exactly equal, that speaks for itself.
      For the 1,033 that weren't compared, nobody asked it
    - **The text U+0301 U+0041:** a rule of kind 4 or 6 places an accent on a drawing that stands before it (page `gpos`), and here nothing
      does. So no such rule can apply, and the accent stays where it is. No rule of kind 2 lists this accent as the first of a pair. That
      settles it. And by ADR-0024's T3 (d) an accent with no letter before it is shown with a sign, so the case can't reach a screen. That
      rule is still to be built, with the layout
    - **How the reasons were counted:** by a script of its own, on 2026-12-24, after its 21 tests with made-up fonts had passed. An
      earlier version had stopped the same day, since one of its own sums didn't fit: it had counted the three characters that weren't
      asked. The script isn't in the repository, since it reads the comparison's output, and that stays out
  - **The files as they stand here** differ from the ones that ran on the font in their heads alone. From the head's end on, each is the
    same byte for byte. With the new heads their tests ran once more on 2026-12-24, as planned: 46, 35 and 37 tests passed, and 19 and 32
    planted faults were caught. After that the heads of `engine_calls.py` and `engine_compare.py` changed once more, and no line of code
- **Known external firmware/data dependencies:** the font file, which its reader's own entry records. The scripts name it by its SHA-256,
  and stop at any other file
- **Open-source references consulted (§3):** none

## Narrative

**Why a second reader.** `intuence-font` and the made-up fonts of its tests come from one session and one reading of the pages. A page
that was misread would be wrong in both, and no test there could show it. So another session wrote a small reader from the same pages
without seeing the first, and the two answers about one file are compared.

**What is compared,** for every character that the font has a drawing for: its width and its outline, point by point. For the characters
up to U+017F: the distance of each two, and the place of each accent on each letter. Then ten short texts as a whole, since some rules
show only with three characters or more. And the heights of a line.

**The order kept the two apart.** The reader was written, tested and run on the font before its author saw the format in which the first
one prints. Its lines were fixed, by their SHA-256, before the first reader's lines came.

**`READINGS.md` says how each part is read,** and by which page. Eight places can be read in two ways. For each, the scripts say whether
this file is touched by it. None is, so none had to be decided for Alpha 2, and each stays open for the next font. One accent is of
another kind in the font than in Unicode. Both readers go by Unicode's category, as ADR-0024 says.

**A difference is a question, and never by itself a reason to change a reader.** That holds between the two readers, and also for the
development computer's own font engine. The format's published pages and the file's bytes settle it. If the pages allow both answers,
it goes to the Founder session.

**The two parts stay apart.** The second reader, its lines and the comparison of the two run whole without the lines that call the Mac's
functions, and name none of them. If the note under ADR-0024 is ever taken back, `engine_calls.py`, `engine_compare.py` and their tests go
with it, and the rest stays. All of it is started by hand alone.

**Whoever changes one of the two readers doesn't open the other.** A later comparison would show less than this one did. As of 2026-12-24,
the R&D Lead session changes the first, and opens neither `tests/font-nversion/` nor this entry. Lane D changes the second, and doesn't
open the first. `READINGS.md` says the same at its beginning, and the head of each script points there.

**The comparison can refuse a run.** An output that isn't in the format, a kind of line with nothing to compare, and a text of the list
that wasn't compared each give the status 2. An empty list does as well. So nothing can pass because it wasn't there.

**What this does not show:**
- **A misreading that both readers share.** Claude wrote both, from the same pages, so equal answers aren't proof that a page was read
  rightly. The comparison with the Mac's engine is for that, and only for what it compared.
- **1,033 accents and 5 of the 10 texts against the engine,** 710 of these accents moved by the font. Among the 5 are all that have two
  accents or more. An accent between two letters whose distance the font changes, where the rule passes over the accent, was compared once:
  U+0054 U+0308 U+006F, one of the four texts that are exactly equal. The two others of that shape, U+0041 U+0301 U+0056 and
  U+0041 U+0301 U+0323 U+0056, weren't compared.
- Eight of the planted misreadings, since they change nothing in this file. They could matter for another font.
- That the letters look right. It compares numbers. The typing tests take the pictures, and a person looks at them.
- What the rules that ADR-0024 leaves out would change. That list is owed before the first release that isn't an alpha.
- Any other font, and any rule for Hindi, Telugu or Arabic.
- How a reader stands up to a broken or hostile file. The scripts read one known file.
