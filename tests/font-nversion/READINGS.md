# How the second font reader reads the format

For TASKS item 447. Written by lane D (an AI session) on 2026-12-23 and 2026-12-24 (UTC). No person has reviewed it. "I" is that session.

**What this page is for.** Two readers of one font file are compared. If they differ, somebody has to find out which one is right. This page says how the second one, `font_reader.py`, reads each part, and which page of the specification it goes by. The numbers in brackets in its code are the readings here. It is in my own words. The specification itself isn't in the repository.

**The order kept the two readers apart.** Readings 1 to 42 were written before I had seen the format in which the first reader prints, and none has changed because of it. Readings 43 to 52, on whole texts and on the heights of a line, came with that format, `LINE-FORMAT.md`. No file of the first reader was opened for any of them.

**Whoever changes one of the two readers doesn't open the other.** The comparison is worth something only because each was written without the other. After a look at the other one, both could hold the same mistake, and a later comparison would show less than the first one did.

- **The first reader** is the crate `intuence-font`, with `intuence-outline` and the made-up fonts of its tests.
- **The second** is this folder, with TASKS item 447's entry in `docs/engineering/provenance/intuence-font/`.
- **As of 2026-12-24** the R&D Lead session changes the first, and opens neither this folder nor that entry. Lane D changes the second, and doesn't open the first. Two pages belong to both: `LINE-FORMAT.md` and `texts.txt`.

**Everything in this folder is started by hand alone.** No CI job, no gate and no `cargo` step runs it, and nothing of it ships.

## Sources

OpenType specification, version 1.9.1, by Microsoft: `https://learn.microsoft.com/en-us/typography/opentype/spec/` and one name after it. The first 17 were read on 2026-12-23 between 14:56Z and 15:01Z, and O on 2026-12-24 at 01:39Z, one request at a time. The site's robots rules don't close these pages. The pages' hashes stand at the end.

| Short | Name in the address | What for | The page's own date |
|---|---|---|---|
| F | `otff` | How the file is put together, checksums | 2024-05-29 |
| H | `head` | Units, and how places are stored | 2024-05-29 |
| HH | `hhea` | How many widths there are | 2023-01-10 |
| HM | `hmtx` | Widths | 2023-01-10 |
| M | `maxp` | How many drawings there are | 2021-10-26 |
| C | `cmap` | Characters | 2024-05-29 |
| L | `loca` | Where each drawing lies | 2024-03-15 |
| G | `glyf` | Outlines | 2024-05-29 |
| CL | `chapter2` | Scripts, features, lookups, coverage, classes | 2024-07-06 |
| P | `gpos` | Pairs' distances, places of accents | 2024-05-29 |
| D | `gdef` | Which drawings are accents | 2024-05-29 |
| K | `kern` | The older table for pairs | 2024-05-29 |
| R | `recom` | Which of the two tables for pairs holds | 2024-05-29, changed 2026-08-17 |
| FT | `features_ko` | What `kern`, `mark` and `mkmk` are for | 2024-04-15 |
| T | `ttch01` | What an outline's points mean | 2024-05-30, changed 2026-08-17 |
| I | (nothing) | The version's name | 2024-05-14 |
| E | `errata` | Errors found in 1.9.1: three, none in what is read here | 2025-03-19 |
| O | `os2` | The heights of a line | 2024-05-29, changed 2025-03-20 |

**Not read:** substitution of drawings (`gsub`). ADR-0024 gives Alpha 2 the font's plain drawings. So this reader doesn't know whether the font would join letters or exchange one for another.

## The file

1. **Numbers are stored with the highest byte first** (F). A signed one is in two's complement.
2. **The file begins with a list of its tables:** a version, the number of tables, three numbers for a quick search, then for each table a name, a checksum, a place and a length (F). The version has to be 0x00010000, for outlines of the kind in `glyf`. The three numbers for the search are not used, as the page advises.
3. **A place counts from the beginning of the file,** and the length has no filling bytes in it (F).
4. **A checksum** is the sum of the table's 32-bit numbers, with zeros added up to a multiple of four (F). For `head`, one field is taken as zero first.
5. **A place that points outside its table stops the reader.** It never returns a number for it.

## Widths

6. **The number of drawings** comes from `maxp` (M), the number of full entries from `hhea` (HH).
7. **A full entry is two numbers: first the width, unsigned, then the left edge, signed** (HM). Taking the second for the first is one of the planted misreadings.
8. **A drawing behind the last full entry has the width of the last one** (HM). Its left edge stands in a list of its own.
9. **Two sentences pull apart.** HM says that the width always comes from this table. G says that a drawing made of parts can carry a mark that gives it the width of one of its parts.
   - **I take the table's width.** Where a drawing has that mark, the reader checks whether the part's width is the same. If not, it names the drawing.
10. **The left edge matters for the picture** (H, HM, T). If it isn't the outline's smallest x, the outline moves sideways by the difference. A bit in `head` promises that they are equal.
    - The reader checks this for every drawing with an outline, whatever the bit says. If one differs, a reader that prints the outline alone would leave out a shift. The report says so.

## Characters

11. **The table holds one or more lists,** each marked with two numbers for its platform and encoding (C). The Unicode ones are platform 0, and platform 3 with encoding 1 or 10.
12. **If there is a list for all of Unicode, it holds,** and not the one for the first 65,536 characters (C).
13. **Between two platforms with lists of the same kind a program may choose,** but always in the same way (C). So the reader reads all Unicode lists, and compares them with each other. If they say the same, the choice doesn't matter. If not, it names the characters.
14. **Format 4** (C): segments, each with an end, a start, a delta and a distance.
    - The first segment whose end isn't below the character counts. If its start lies above the character, the character is missing.
    - Distance 0: the drawing is the character plus the delta, modulo 65,536.
    - Otherwise the drawing is read from a list. **Its place counts from where the distance itself stands,** and not from the beginning of the table. If the number there is 0, the character is missing. If not, the delta is added, modulo 65,536.
15. **Format 12** (C): groups with a first character, a last one, and the first one's drawing. The rest follow in step.
16. **Drawing 0 means "missing"** (C, L). A character that points to it counts as missing, also if the list names it.
17. **Another format in a list that is needed stops the reader,** and it names the format. Format 14 (a character with a sign for its variant) is only counted.

## Outlines

18. **The place of a drawing** (L): one entry for each drawing and one more. Its length is the difference to the next. In the short form the stored number is half the place. The form stands in `head`.
19. **Length 0 means no outline,** as for the space (L).
20. **The beginning** (G): the number of lines, signed, and a box of four numbers. A negative number means a drawing made of parts.
21. **A plain drawing** (G): the last point's number for each line; the length of the instructions, and these; then marks, all x steps, all y steps.
    - **A mark is one byte.** Bit 0: the point lies on the line. Bit 3: the next byte says how many **more** times the same mark holds.
    - **For x:** bit 1 set means one byte, and bit 4 then means plus, and without it minus. Bit 1 not set: with bit 4 there is no step and no byte; without it, a signed step of two bytes. For y the same with bits 2 and 5.
    - **Each step counts from the point before,** the first from (0, 0).
22. **Two points on the line, one after the other, make a straight piece. Points off the line bend it** (T). Any order of the two kinds is allowed (T).
    - **What two neighbours off the line mean isn't written on the pages I read,** neither in G nor in T. I know the usual rule from memory: a point halfway between them lies on the line. It has no source here.
    - **The comparison doesn't need it.** The reader adds no point. It prints the points that the file has, in the file's order. But the picture needs it, so whoever draws the outlines needs a source for it.
23. **A drawing made of parts** (G): for each part a mark, a drawing, two numbers, and perhaps a size.
    - Bit 0: the two numbers have two bytes each. Bit 1: they are a move, signed. Without bit 1 they are the numbers of two points that are laid on each other.
    - Bits 3, 6 and 7: one size, two sizes, or four numbers. At most one of the three. A size has 14 bits after the point.
    - x' = xscale · x + scale10 · y, and y' = scale01 · x + yscale · y. The four are stored in the order xscale, scale01, scale10, yscale.
    - **The move isn't scaled,** unless bit 11 asks for it. If both bit 11 and bit 12 are set, that is invalid, and the move isn't scaled.
    - Bit 2 (to the nearest grid line) is about the screen's grid. In the font's own units it changes nothing.
    - Points are numbered on from part to part, in the order of the parts.
24. **G doesn't say how a scaled point is rounded.** T says that points in the font's own units lie on whole numbers, from -16,384 to +16,383, but not how they get there after a size. The reader keeps the exact fraction. If a drawing has a size, the report counts it, and a difference below one unit there is a question and not an error.
25. **Parts within parts are allowed** (G). A drawing that contains itself stops the reader.

## Pairs' distances

26. **Which table holds** (R):
    - If there is a `GPOS` table, and the feature `kern` has at least one lookup for the chosen script and language, `GPOS` holds and `kern` is ignored.
    - If it has none, `kern` holds. The same if there is no `GPOS`.
    - **So it isn't enough that a `GPOS` table is there.**
27. **The way to the lookups** (CL): script, then language, then feature, then lookups. A script that isn't listed gets `DFLT`. A language that isn't listed gets the script's default.
    - A script may have no default. Then nothing holds for a language that isn't listed.
    - A language can name one feature as required. The reader says whether one is named, and which.
28. **The lookups are applied in the order of the list,** and not in the order in which the feature names them (CL). Their distances add up (P).
29. **Within one lookup the tables are asked in turn. The first that matches ends the lookup** (CL).
30. **Single pairs, format 1** (P): the first drawing is in the coverage, and the second in its list. If the second isn't there, **the pair doesn't match, and the next table is asked.**
31. **Classes, format 2** (P): the first drawing is in the coverage. Then its class and the second's give the place in a grid. Class 0 is every drawing that isn't listed (CL), and has its own row and column.
    - **The page can be read in two ways. A second drawing of class 0, or a distance of 0:** does it match?
    - **I say yes, and the lookup ends.** Every drawing has a class, class 0 included, so every second drawing completes the pair.
    - **The other reading:** a distance of 0 is no match, and the next table is asked. The reader can do both, and counts how many pairs would differ.
32. **The distance has up to eight fields,** and a mark says which are there (P). The missing ones take no space.
    - The third is what moves the next letter: the change of the first drawing's width. It is signed. **This is "the distance".**
    - If the file has others, they are printed by their names and never added up.
33. **If the second drawing has fields of its own,** the next pair begins behind it, otherwise with it (P). For two letters alone this changes nothing, for a whole word it does. The reader says whether the file has such a table.
34. **Accents can be skipped by a mark on the lookup** (CL, D). Here two sentences pull apart:
    - One says that a skipped drawing is treated as if it weren't there. The other says that the marks don't hold for the drawing that is being looked at, only for the others.
    - **I go by the second,** which is the more exact one: an accent as the first of a pair is asked, an accent as the second is not. The reader counts the pairs that would differ.
    - **An accent between two letters:** if a lookup skips accents, the two letters beside it are a pair for it, and get their distance. The reader names the mark of each lookup that is used, and how many drawings it skips.
35. **Lookup type 9** only points to another place, counted from where it stands itself (P).
36. **Which kinds of rules are used is ADR-0024's decision,** by its note of 2026-12-24 to T9: kind 2 for pairs, and kinds 4 and 6 for accents, also where kind 9 leads to them. Kinds 1, 3, 5, 7 and 8 are left out.
    - The pages allow kinds 7 and 8 in `kern` (P, FT). So a program that goes by the font whole can place some letters otherwise than Alpha 2 does. That's the ADR's choice, and no misreading.
    - **The reader never leaves a rule out in silence.** It names each one, and lists every lookup in the file with the features that name it. A lookup that no feature names is reached only through a rule of kind 7 or 8.
    - A used kind in a feature where the reader doesn't ask for it (pairs in `mark`, accents in `kern`) stops that part.
    - What the rules left out would change is a list for later. The ADR's note wants it before the first release that isn't an alpha.
37. **The older table** (K), if it holds: a sorted list of two drawings and a signed distance. Format 2 there stores its classes already multiplied. The reader reads format 0 alone, and stops at another.

## Places of accents

38. **Two features** (FT): `mark` for an accent on a letter, `mkmk` for an accent on another accent. The reader takes kinds 4 and 6 in either of the two.
39. **Each accent has a class and a point. Each letter has a point for each class.** The accent is moved until the two lie on each other (P).
    - **From the letter's own beginning,** the move is the letter's point less the accent's.
    - **From where the pen stands after the letter,** the letter's width goes off in addition. The line format prints this one.
40. **A letter may have no point for a class** (P). The page doesn't say whether the lookup then ends or goes on. **I go on to the next table.** The reader counts whether that changes anything.
41. **A later lookup replaces the place that an earlier one gave** (P). It doesn't add to it.
42. **The point has three formats** (P). The first two numbers are the same in all three. The rest is for small screens or for fonts with variable weight. The reader counts them.

## Whole texts

43. **A lookup goes over the whole text before the next one begins** (P).
44. **After a pair has matched, the same lookup goes on with its second letter,** if the second has no fields of its own, and otherwise behind it (P). If nothing matched, it goes on with the next drawing.
45. **An accent on a letter** (P): from the accent, back to the letter before it. Other accents may stand between the two.
    - **What counts as an accent is the line format's choice:** the characters from U+0300 to U+036F, which are accents by their category in Unicode, as in ADR-0024. The font's own word in `GDEF` doesn't count for this. The reader says for which characters `GDEF` says something else.
    - If that letter has no point, this lookup does nothing.
46. **An accent on an accent** (P): the drawing just before it, without those that the lookup passes over (CL). It applies only if that drawing is listed as a carrier. So a letter there means that nothing happens.
    - **By the second sentence in reading 34, an accent is moved even if the lookup's own mark passes over it.** The other sentence would leave it where it is. The reader counts the accents that this concerns.
47. **If both reach the same accent, the later lookup's place holds** (P; reading 41).
48. **A letter's distance to the next one doesn't move the accent on it.** P lays the two points on each other. So the accent's place counts from its letter's beginning, whatever the letter's width has become.
49. **An accent stays on its carrier, also if a later lookup moves that carrier.** P doesn't say this for accents. It only says that a later lookup's place holds.
    - **The other reading:** the accent stays where the carrier was at that moment. Then the two would come apart, and P's points wouldn't lie on each other any more.
    - The reader names each text of the list where the two readings differ.
50. **An accent's own width moves the line on, like a letter's.** P says that the widths of both aren't changed when an accent is placed. The reader names the accents with a width of their own.
51. **Each character keeps at least half of its own width, rounded up, an accent too.** This is the project's own rule (ADR-0024, T9) and stands in no page. It holds for the finished line, after all lookups. The reader counts the pairs that it changes.

## The heights of a line

52. **How far a line reaches above and below, and the gap,** stand in three fields of the table `OS/2`: sTypoAscender, sTypoDescender and sTypoLineGap (O, R). The one for below is usually negative, and is printed with its sign turned.
    - **By bit 7 of fsSelection the font asks for these three** (O). O recommends strongly to follow it.
    - **If the bit isn't set, the page can be read in two ways.** One sentence says that the bit chooses between these three and usWinAscent with usWinDescent. Another advises strongly against the two, and says that the three are for this purpose. **I take the three in any case.** The reader says whether the bit is set, and whether `hhea` and the other two give the same.
    - **The file can confirm the place:** the first and the last character stand just before the three fields, and have to be those of `cmap`.

## What the file itself can confirm

**The file holds numbers that follow from others. So it can catch a misreading of mine before there is anything to compare with:**

| What I read | What the file says about it | Catches |
|---|---|---|
| Every table's bytes | Its checksum (F) | A wrong place or length |
| All widths | The greatest one (HH) | A width taken from the wrong place |
| All left edges and outlines | The smallest left and right edge, the greatest extent (HH) | The same, and outlines that are read wrongly |
| Each outline | Its own box, and the font's (G, H) | A wrong sign, a lost step, a part without its place |
| All plain drawings, and all made of parts | The greatest numbers of points, lines, parts and levels (M) | A mark's repeat that is counted wrongly |

**A box that doesn't fit isn't always my mistake.** A tool that made the font can have rounded a scaled part. Such a drawing is named, and looked at by hand.

**The pairs' distances have no such number.** There the comparison is the only check.

## Where the pages can be read in two ways

**Eight readings: 9, 24, 31, 34, 40, 46, 49 and 52.** For each, the reader says how many values of the file would differ, or whether the question comes up at all.

**None of them touches the release's font,** by the run of 2026-12-24. So none had to be decided for Alpha 2, and each stays open for the next font.

## What a comparison of pairs can't show

**Two things need three letters, even with kind 2 alone:**

- **An accent between two letters** (reading 34). Two readers can agree on every pair, and one of them can still forget the distance between the letters on both sides of an accent.
- **Where the next pair begins** (reading 33), if a table moves the second letter too.

**Which accent carries another one can hang on a third too,** if a lookup passes over accents. So ten short texts are compared as well, in `texts.txt`. Two of them are there for the second point, which a reader can get wrong in any file.

## Questions that the pages leave to the project

1. **Which script and language are asked?** The line format says Latin, so the reader asks script `latn` and its default. For the release's font another choice makes no difference.
2. **Spaces and punctuation belong to no script.** CL lets a program treat them like the letters beside them, or by `DFLT`. For the release's font this makes no difference either.

## The pages' hashes

SHA-256 of each page as the site sent it. A page can carry changing parts, so another hash on another day doesn't mean that its text is new.

| Short | SHA-256 |
|---|---|
| F | `e3f363887e640749f65a16e2661969851baf6ebbef3e10cc5e0b9121c6cdc710` |
| H | `473e65d54d381c0cbf40be42f2057d9911299b7daa8f41134763515423267911` |
| HH | `e2e3e0f3813283865bfabb9cd6746e2a029f2cc15a3db9d28ec0b20ecfdf89de` |
| HM | `88395ee26dec7fd7db371df50e625fbc0d36f8b57e1f57e855d1a7aac1ec3e10` |
| M | `12d88da994eb1185e433143b978c24790667dee1f751163a585ddd5753228d99` |
| C | `b5a4477a919d001ce6c924231960b15c86a8d8b2204b2252a927c91051b995cd` |
| L | `fffbd0e557a8bbde306276789dbe7bbb1afbb7baadf6b3ff5c0ed69647de534c` |
| G | `f911e72c163fd037690cdb55a1534cf90cef8d90e8aa9f23db28f6d0e9d5ed8c` |
| CL | `fb055d28d3097355076812e9767ebb71cd4613ed193634baed352dbe97b924a0` |
| P | `2778e32ab2ae381eab76e666912876f740a7827c9814d7c62479e106079e4a55` |
| D | `e1ad36ca416e886991b4e07124a5802ab6898b6412e1166161031d0c3229e2df` |
| K | `dc69cbee329c9b5e4748f79da4d2325a0076155f1d51646dbc78db9eb8286bf2` |
| R | `c7307d3829b5d69945f50cfb8fb4bb811ba73f38a2f6e84ab57c8baf5eeb6172` |
| FT | `163af770b421a9c180068554dbc1000caa4f2a9cbd7245d2d1bee87bba0fad2e` |
| T | `a2b6b41f5041b5647ec26a55a67fd33e62d50b6270845ff9ddc372c795eba594` |
| I | `c4917dbcbcbbef121a2c266293b25c422499dff153920e4f5b0af5f592c5a36b` |
| E | `6773298241feadeca08d9cd81acc62ed942282d0f4f4d5ba42aa388f48028917` |
| O | `742e26faf911b1c9652c18c0ee6ee4a46da72179aab5d54acd1b0b0b09d95876` |
