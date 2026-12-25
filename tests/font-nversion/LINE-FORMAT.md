# The lines that both font readers print

For the comparison of two readers of one font file (TASKS items 442 and 447). By two AI sessions, 2026-12-24 (UTC): the R&D Lead session wrote it, and the coordinating session the parts on whole texts. No person has reviewed it.

**It says what is printed.** Beside the kinds of rules that both use, it says nothing about where in the file a figure is found, or how a reader gets there.

## The output as a whole

- Plain ASCII. One space between two fields, and none at the end of a line. Each line ends with one line feed (`0A`).
- Six kinds of line, in this order: the one `font` line, then all `width` lines, all `points` lines, all `pair` lines, all `accent` lines and all `text` lines.
- A character is written `U+` and its code point in upper-case hexadecimal, with at least 4 digits: `U+0041`, `U+1F600`.
- Every other figure is a whole decimal number in font units, with `-` before a negative one and nothing before a positive one.
- **Which characters:** every character for which the font has a drawing, in the order of their code points, from the lowest up. A character that would only get the font's drawing for "missing" has none, and gets no line at all.
- **To the standard output go these lines alone.** The status is 0. If the file can't be read as a font, nothing goes there, one line goes to the standard error, and the status is 1.

## `font`

`font 1000 900 250 40`

| Place | What |
|---|---|
| 1 | the word `font` |
| 2 | how many font units make the side of the em square, which is the font's size |
| 3 | how far a line of text reaches above the line that the letters stand on |
| 4 | how far it reaches below, as a positive number |
| 5 | the gap between two lines of text, beside the two heights |

The heights and the gap are those that the font asks a program to use for the distance between two lines of text. There is one such line for the whole font.

## `width`

`width U+0041 640`

| Place | What |
|---|---|
| 1 | the word `width` |
| 2 | the character |
| 3 | the character's own width: how far the line moves on after it if no other character stands beside it |

One line for each character, also for those without anything to draw.

## `points`

`points U+0041 0,0 20,700 (300,720) 640,0 / 100,100 (-5,200) 300,100`

| Place | What |
|---|---|
| 1 | the word `points` |
| 2 | the character |
| 3 and on | the points of its drawing, or one of the two words below |

- `x,y` is a point that the outline goes through. `(x,y)` is a control point of a curve. There is no space inside either.
- `x` grows to the right, and 0 is the character's place in the line. `y` grows upwards, and 0 is the line that the letters stand on.
- The points are those of the finished drawing, each in its final place.
- Only points that the file has are printed. None is added, and none is left out.
- They stand in the file's own order, and each closed line of the outline begins with the point that comes first in the file. The first point isn't repeated at the end.
- Between two closed lines of one drawing stands ` / `.
- A place between two whole units is rounded to the nearest one, and from exactly halfway to the larger number: 12.5 becomes 13, and -12.5 becomes -12. A reader may also round on the way, to no less than 1/64 of a unit. So two readers can differ by 1 at such a place. The comparison names each of these, and they are looked at one by one.
- **A character with nothing to draw,** such as a space: `points U+0020 none`.
- **A character whose drawing can't be read:** `points U+0041 wrong` and one more word. The word after `wrong` is each reader's own, and isn't compared.

## `pair`

`pair U+0041 U+0056 -80 0`

| Place | What |
|---|---|
| 1 | the word `pair` |
| 2 | the character on the left |
| 3 | the character on the right |
| 4 | by how much the font changes the distance after the left one, when just these two stand in a line |
| 5 | the same for the distance after the right one |

- The text runs from left to right and is Latin, and the font's kerning is on.
- Both characters are from U+0000 to U+017F, and each has a drawing. Every two are tried, in both orders, and each character also with itself.
- A line is printed only if one of the two changes isn't 0.
- The lines are in the order of the left character, and then of the right one.
- Shifts of a drawing that leave the distance alone aren't printed.
- **One rule here is the project's own, and not the font's:** each character keeps at least half of its own width, rounded up. The changes are printed after it. So if the font takes more than that away, the line shows less than the font asks for.

## `accent`

`accent U+0065 U+0301 -290 -50`

| Place | What |
|---|---|
| 1 | the word `accent` |
| 2 | the character on the left |
| 3 | the accent that follows it |
| 4 | how far to the right of its own place in the line the accent is drawn |
| 5 | how far above it, so a negative number is below |

- Just these two stand in a line, which runs from left to right and is Latin. The accent's own place is where the line has got to after the character on the left, with its distance as under `pair`.
- The character on the left is from U+0000 to U+017F, and the accent from U+0300 to U+036F. Each has a drawing. Every two are tried.
- A line is printed only if one of the two figures isn't 0. An accent to which the font gives no place on that character stays at its own place in the line, and so has none.
- The lines are in the order of the character on the left, and then of the accent.

## `text`

`text U+0041 U+0301 U+0056 / 0,0 310,-50 560,0 / 1170`

| Part | What |
|---|---|
| 1 | the word `text`, and the characters as they stand in the list of texts |
| 2 | one place `x,y` for each character, in the same order: where its drawing's own zero point goes, counted from the beginning of the text. `x` grows to the right, `y` upwards |
| 3 | the width of the whole text: where a character after it would begin, without any kerning between the two |

- Between two parts stands ` / `. Everything else is written as above: whole decimal numbers in font units, one space between two fields, one line feed at the end.
- One line for each text, in the order of the list.
- The text runs from left to right and is Latin, and the font's kerning is on. The kinds of rules are those of the table below.
- The characters from U+0300 to U+036F are accents. All others in the list are not.
- A character without a drawing in the font: `text`, the characters, ` / wrong`, and no more. No text of `texts.txt` has one.

### The list of texts

A second file beside the font, plain ASCII, one text on each line: its characters as `U+` and the code point, written as above, with one space between two. Each line ends with one line feed. The list here is `texts.txt`. Each reader takes a list as a second, optional argument. Without it no `text` line is printed.

- **A list that can't be read, or that has any other line, an empty one included:** nothing goes to the standard output, one line goes to the standard error, and the status is 1.
- A list without a single line is no error, and gives no `text` line.

### Four choices that are the project's own, and not the font's

They follow ADR-0024's T9 and its notes of 2026-12-23 and 2026-12-24.

1. **Each character, an accent too, keeps at least half of its own width,** rounded up. This holds for the finished line, after all rules. So the line never moves back.
2. **Only an accent is drawn away from its place in the line,** and only by a rule of kind 4 or 6. For every other character `y` is 0. The shifts to the side and up in a rule for pairs are left out, for an accent too.
3. **Each character has the drawing that it has alone.** No rule that replaces or joins drawings is used.
4. **The rules left out are those of the table below,** and no others.

**Everything else about how rules work on a line comes from the published specification,** and from nobody's notes. If something there can be read in two ways, the question goes to the coordinating session, and not to the other reader's session.

## Which kinds of rules both readers use

For `pair`, `accent` and `text` a font gives rules, and the format of font files numbers their kinds from 1 to 9 (the types of positioning lookups in OpenType 1.9.1). Two readers can only agree if they use the same kinds.

| Kind | Its name in the format | Both readers |
|--:|---|---|
| 1 | single adjustment | leave it out |
| 2 | pair adjustment | use it |
| 3 | cursive attachment | leave it out |
| 4 | mark-to-base attachment | use it |
| 5 | mark-to-ligature attachment | leave it out |
| 6 | mark-to-mark attachment | use it |
| 7 | contextual positioning | leave it out |
| 8 | chained contexts positioning | leave it out |
| 9 | positioning extension | treat it as the kind that it leads to |

- **To leave a rule out** means that it changes nothing in any line, and that no message is printed about it.
- **A rule of kind 1 can also be reached from one of kind 7 or 8.** It is left out there too.
- **This table is the project's choice for Alpha 2.** It holds for every font, and says nothing about which kinds this one has.

The figures in the examples are made up.
