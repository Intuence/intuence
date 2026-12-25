#!/usr/bin/env python3
"""Tests of the readers' lines and of their comparison (TASKS item 447).

Every expected answer was worked out on paper from READINGS.md and from the
line format, and none was taken from a run. No font is needed.

    python3 -I test_font_lines.py

They are started by hand alone: by no CI job, no gate and no cargo step. Nothing
ships them. Whoever changes one of the two readers doesn't open the other one:
see the beginning of READINGS.md.
"""

import contextlib
import hashlib
import io
import struct
import sys
import tempfile
import unittest
from fractions import Fraction
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parent))
import compare_lines as comparing  # noqa: E402
import font_lines as printing  # noqa: E402
import font_reader as reader  # noqa: E402
from test_font_reader import lookup_bytes, small_font, view, words, longs  # noqa: E402


# ------------------------------------------------------- a font made by hand


def pair_table(pairs, two=False):
    """{first: {second: its values}}, with one value or with one for each."""
    sets = [
        words(len(found), *(one for second, values in found.items() for one in (second, *values)))
        for found in pairs.values()
    ]
    at, offsets = 10 + 2 * len(sets), []
    for one in sets:
        offsets.append(at)
        at += len(one)
    head = words(1, at, 4, 4 if two else 0, len(sets), *offsets)
    return head + b"".join(sets) + words(1, len(pairs), *pairs)


def accent_table(count, marks, bases):
    """{accent: (class, x, y)} and {carrier: a place or None for each class}."""
    first, second = words(1, len(marks), *marks), words(1, len(bases), *bases)
    at, records, places = 2 + 4 * len(marks), words(len(marks)), b""
    for group, x, y in marks.values():
        records += words(group, at)
        places += words(1, x, y)
        at += 6
    third = records + places
    at, records, places = 2 + 2 * count * len(bases), words(len(bases)), b""
    for one in bases.values():
        for place in one:
            records += words(0 if place is None else at)
            if place is not None:
                places += words(1, *place)
                at += 6
    here = [12]
    for part in (first, second, third):
        here.append(here[-1] + len(part))
    head = words(1, here[0], here[1], count, here[2], here[3])
    return head + first + second + third + records + places


# Drawings: A is 1, V is 2, a is 3. The accents: acute 4, two dots 5, and a dot
# below 6, which has a width of its own.
CHARACTERS = {0x41: 1, 0x56: 2, 0x61: 3, 0x301: 4, 0x308: 5, 0x323: 6}
WIDTHS = [0, 601, 500, 400, 0, 0, 20]

# Kinds: 1 to 3 are letters, 4 to 6 accents. One set of accents: 4 and 5.
KINDS = (
    words(1, 2, 14, 0, 0, 0, 30)
    + words(2, 2, 1, 3, 1, 4, 6, 3)
    + words(1, 1)
    + longs(8)
    + words(1, 2, 4, 5)
)

KERN = pair_table({1: {2: (-80,), 3: (-400,)}, 2: {1: (-70,), 2: (-400,), 3: (-30,)}, 6: {1: (-30,)}})

# A table of classes for A alone: 0 before V, and -5 before everything else.
ZERO = (
    words(2, 20, 4, 0, 26, 30, 1, 2, -5, 0) + words(1, 1, 1) + words(2, 0) + words(2, 1, 2, 2, 1)
)

ON_LETTERS = accent_table(
    2,
    {4: (0, 10, 490), 5: (0, 20, 480), 6: (1, 5, -10)},
    {1: [(300, 700), (300, 0)], 3: [(200, 500), (200, 0)]},
)

ON_ACCENTS = accent_table(
    1,
    {4: (0, 10, 490), 5: (0, 20, 480)},
    {4: [(15, 700)], 5: [(30, 690)]},
)


def with_set(table):
    """A lookup for accents on accents that sees only the accents of set 0."""
    return words(6, 0x0010, 1, 10, 0) + table


def positions(kern, *accents):
    """Rules for latn: "kern", "mark" for the first of the accents, "mkmk"."""
    tables = kern if isinstance(kern, tuple) else (kern,)
    lookups = [lookup_bytes(2, 0x0008, *tables), lookup_bytes(4, 0, ON_LETTERS)]
    lookups += [with_set(table) for table in accents]
    scripts = words(1) + b"latn" + words(8) + words(4, 0) + words(0, 0xFFFF, 3, 0, 1, 2)
    features = words(3) + b"kern" + words(20) + b"mark" + words(26) + b"mkmk" + words(32)
    features += words(0, 1, 0) + words(0, 1, 1)
    features += words(0, len(accents), *range(2, 2 + len(accents)))
    at, offsets = 2 + 2 * len(lookups), []
    for one in lookups:
        offsets.append(at)
        at += len(one)
    rules = words(len(lookups), *offsets) + b"".join(lookups)
    second = 10 + len(scripts)
    return words(1, 0, 10, second, second + len(features)) + scripts + features + rules


def made_font(kern=KERN, accents=(ON_ACCENTS,)):
    font = reader.Font.__new__(reader.Font)
    font.tables = {"GPOS": view(positions(kern, *accents), "GPOS")}
    font.skipping = reader.Skipping(view(KINDS, "GDEF"))
    font.positions = reader.Positions(font.tables["GPOS"], font.skipping)
    font.characters, font.widths = CHARACTERS, WIDTHS
    return font


# ------------------------------------------------------------- whole texts


class Placed(unittest.TestCase):
    def placed(self, *characters, **changes):
        return printing.Placing(made_font(**changes)).place(characters)

    def test_an_accent_between_two_letters(self):
        # A keeps 601 - 80. The acute: 300 - 10 and 700 - 490, from A's beginning.
        self.assertEqual(self.placed(0x41, 0x301, 0x56), ([(0, 0), (290, 210), (521, 0)], 1021))

    def test_two_accents_between_two_letters(self):
        # The dot below has a width of 20.
        found = self.placed(0x41, 0x301, 0x323, 0x56)
        self.assertEqual(found, ([(0, 0), (290, 210), (295, 10), (541, 0)], 1041))

    def test_the_next_pair_begins_with_the_second_letter(self):
        self.assertEqual(self.placed(0x56, 0x41, 0x56), ([(0, 0), (430, 0), (951, 0)], 1451))

    def test_a_class_with_the_distance_0_ends_the_search(self):
        # The next table has -80 for A and V. It isn't asked for them.
        placing = printing.Placing(made_font(kern=(ZERO, KERN)))
        self.assertEqual(placing.changes([1, 2, 1]), [0, -70, 0])
        self.assertEqual(placing.changes([1, 1]), [-5, 0])

    def test_an_accent_on_an_accent(self):
        # The two dots are at 180, 20. The acute: 30 - 10 and 690 - 490 from there.
        self.assertEqual(self.placed(0x61, 0x308, 0x301), ([(0, 0), (180, 20), (200, 220)], 400))

    def test_an_accent_over_another_on_the_letter(self):
        self.assertEqual(self.placed(0x61, 0x323, 0x301), ([(0, 0), (195, 10), (190, 10)], 420))

    def test_an_accent_over_another_on_a_third(self):
        found = self.placed(0x61, 0x308, 0x323, 0x301)
        self.assertEqual(found, ([(0, 0), (180, 20), (195, 10), (200, 220)], 420))

    def test_an_accent_without_a_letter_stays(self):
        self.assertEqual(self.placed(0x301, 0x41), ([(0, 0), (0, 0)], 601))

    def test_half_of_the_width_stays(self):
        # 500 - 400 is less than 250, and 601 - 400 less than 301.
        self.assertEqual(self.placed(0x56, 0x56), ([(0, 0), (250, 0)], 750))
        self.assertEqual(self.placed(0x41, 0x61), ([(0, 0), (301, 0)], 701))

    def test_an_accent_too_keeps_half(self):
        # 20 - 30 is less than 10.
        self.assertEqual(self.placed(0x323, 0x41), ([(0, 0), (10, 0)], 611))

    def test_a_table_that_moves_the_second_too(self):
        both = pair_table({1: {2: (-80, 10)}, 2: {1: (-70, 0)}}, two=True)
        placing = printing.Placing(made_font(kern=both))
        self.assertEqual(placing.changes([1, 2, 1]), [-80, 10, 0])
        self.assertEqual(placing.changes([2, 1]), [-70, 0])

    def test_an_accent_goes_with_a_carrier_that_moves_later(self):
        # First the acutes hang on two dots, then the two dots on an acute.
        one = accent_table(1, {4: (0, 10, 490)}, {5: [(30, 690)]})
        two = accent_table(1, {5: (0, 20, 480)}, {4: [(15, 700)]})
        font = made_font(accents=(one, two))
        text = (0x61, 0x301, 0x308, 0x301)
        found = printing.Placing(font).place(text)
        self.assertEqual(found, ([(0, 0), (190, 10), (185, 230), (205, 430)], 400))
        note = next(printing.notes_on_texts(font, printing.Placing(font), [text]))
        self.assertIn("hangs on - 1 2 3,", note)
        self.assertIn("carrier moved later at [4]", note)

    def test_without_rules_for_latin_it_stops(self):
        font = made_font()
        font.positions.systems = {("cyrl", "default"): []}
        with self.assertRaises(reader.FontError):
            printing.Placing(font)


# --------------------------------------------------------------- the lines


class Lines(unittest.TestCase):
    def test_pairs(self):
        font = made_font()
        placing, letters = printing.Placing(font), printing.asked(font, printing.LETTERS)
        found = [printing.pair_line(font, placing, a, b) for a in letters for b in letters]
        self.assertEqual(
            [line for line in found if line],
            [
                "pair U+0041 U+0056 -80 0",
                "pair U+0041 U+0061 -300 0",
                "pair U+0056 U+0041 -70 0",
                "pair U+0056 U+0056 -250 0",
                "pair U+0056 U+0061 -30 0",
            ],
        )

    def test_a_pair_that_moves_the_second_too(self):
        font = made_font(kern=pair_table({1: {2: (0, 10)}}, two=True))
        line = printing.pair_line(font, printing.Placing(font), (0x41, 1), (0x56, 2))
        self.assertEqual(line, "pair U+0041 U+0056 0 10")

    def test_accents(self):
        font = made_font()
        placing, letters = printing.Placing(font), printing.asked(font, printing.LETTERS)
        accents = printing.asked(font, printing.ACCENTS)
        found = [printing.accent_line(font, placing, a, b) for a in letters for b in accents]
        # A place counts from where the line has got to, so A's 601 or a's 400
        # goes off.
        self.assertEqual(
            [line for line in found if line],
            [
                "accent U+0041 U+0301 -311 210",
                "accent U+0041 U+0308 -321 220",
                "accent U+0041 U+0323 -306 10",
                "accent U+0061 U+0301 -210 10",
                "accent U+0061 U+0308 -220 20",
                "accent U+0061 U+0323 -205 10",
            ],
        )

    def test_texts(self):
        placing = printing.Placing(made_font())
        self.assertEqual(
            printing.text_line(placing, (0x41, 0x301, 0x56)),
            "text U+0041 U+0301 U+0056 / 0,0 290,210 521,0 / 1021",
        )
        self.assertEqual(
            printing.text_line(placing, (0x41, 0x42)), "text U+0041 U+0042 / wrong"
        )

    def test_rounding(self):
        halves = [Fraction(25, 2), Fraction(-25, 2), Fraction(-63, 5), 7]
        self.assertEqual([printing.whole(one) for one in halves], [13, -12, -13, 7])

    def test_points(self):
        # The left edge is 5 and the outline begins at 3, so it moves by 2.
        first = [(Fraction(25, 2), Fraction(-25, 2), True), (30, 40, False)]
        outlines = SimpleNamespace(lines=[[], [first, [(1, 2, True)]]], box=lambda glyph: (3, 0, 9, 9))
        font = SimpleNamespace(outlines=outlines, edges=[0, 5])
        self.assertEqual(printing.points_of(font, 0), "none")
        self.assertEqual(printing.points_of(font, 1), "15,-12 (32,40) / 3,2")

    def test_the_list_of_texts(self):
        self.assertEqual(printing.texts_of(b""), [])
        found = printing.texts_of(b"U+0041 U+0301\nU+1F600\n")
        self.assertEqual(found, [(0x41, 0x301), (0x1F600,)])
        for broken in (
            b"U+0041",
            b"\n",
            b"U+0041\n\n",
            b"U+41\n",
            b"U+00e9\n",
            b"U+00041\n",
            b"U+0041  U+0042\n",
            b" U+0041\n",
            b"U+0041 \n",
            b"U+0041\r\n",
            b"U+110000\n",
            b"\xc3\xa9\n",
        ):
            with self.assertRaises(reader.FontError, msg=broken):
                printing.texts_of(broken)

    def test_notes(self):
        font = made_font()
        placing = printing.Placing(font)
        found = list(printing.notes_on_characters(font, placing))
        self.assertIn("characters asked: 3 on the left, 3 accents", found)
        self.assertIn("[45] accents that the font calls something else: 0 []", found)
        self.assertIn("[50] accents with a width of their own: 1 ['U+0323']", found)
        self.assertIn("[46] accents that a lookup moves and passes over as well: 0 []", found)
        self.assertIn("accents where this reader's two ways differ: 0 of 9", found)
        found = list(printing.notes_on_half(font, placing))
        self.assertIn("pairs where this reader's two ways differ: 0 of 9", found)
        self.assertIn(
            "[51] pairs that the half rule changes: 2 of 9 ['U+0041 U+0061', 'U+0056 U+0056']", found
        )
        self.assertIn("[51] in the whole font: 3 of 6 pairs with a distance", found)
        found = list(printing.notes_on_texts(font, placing, [(0x41, 0x301, 0x56), (0x42,)]))
        self.assertIn("changes [-80, 0, 0], hangs on - 1 -, [51] half rule at []", found[0])
        self.assertEqual(found[1], "text 2, U+0042: a character has no drawing")


# ------------------------------------------------------------- a whole file

# The flag, the first and the last character, then 900, -250, 40 and 900, 250.
HEIGHTS = bytes(62) + words(0x0080, 65, 66, 900, -250, 40, 900, 250)


def with_heights(data):
    """The small font with one more table, and its checksums made anew."""
    tables = {name: one.take(0, len(one)) for name, one in reader.tables_of(data)[0].items()}
    tables["head"] = tables["head"][:8] + bytes(4) + tables["head"][12:]
    tables["OS/2"] = HEIGHTS
    at = 12 + 16 * len(tables)
    whole, body = longs(0x00010000) + words(len(tables), 0, 0, 0), b""
    for name, one in tables.items():
        filled = one + bytes(-len(one) % 4)
        whole += name.encode() + longs(reader.checksum(one), at + len(body), len(one))
        body += filled
    whole += body
    place = whole.index(longs(0, 0x5F0F3CF5))
    total = (0xB1B0AFBA - reader.checksum(whole)) % (1 << 32)
    return whole[:place] + struct.pack(">I", total) + whole[place + 4 :]


SMALL_LINES = """\
font 1000 900 250 40
width U+0041 120
width U+0042 400
points U+0041 0,0 0,100 100,100 100,0
points U+0042 10,-5 10,95 110,95 110,-5 / 210,0 210,100 310,100 310,0
"""


class WholeFile(unittest.TestCase):
    def run_main(self, data, texts=None, digest=None):
        said, noted = io.StringIO(), io.StringIO()
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "small.bin"
            path.write_bytes(data)
            arguments = [str(path), digest or hashlib.sha256(data).hexdigest()]
            if texts is not None:
                (Path(folder) / "texts.txt").write_bytes(texts)
                arguments.append(str(Path(folder) / "texts.txt"))
            with contextlib.redirect_stdout(said), contextlib.redirect_stderr(noted):
                status = printing.main(arguments)
        return status, said.getvalue(), noted.getvalue().splitlines()

    def test_the_lines_of_a_small_font(self):
        status, said, noted = self.run_main(with_heights(small_font()))
        self.assertEqual((status, said), (0, SMALL_LINES))
        for note in (
            # 9 tables, 2 for the file, 3 boxes, 4 in hhea and 6 in maxp.
            "the file's own numbers: 24 compared, 0 differ []",
            "[52] the font asks for these heights by its flag: True",
            "[52] the same in hhea: False",
            "[52] the same in usWin: False",
            "[52] first and last character as in cmap: True",
        ):
            self.assertIn(note, noted)

    def test_with_a_list_of_texts(self):
        texts = b"U+0041 U+0042\nU+0043\n"
        status, said, _ = self.run_main(with_heights(small_font()), texts)
        more = "text U+0041 U+0042 / 0,0 120,0 / 520\ntext U+0043 / wrong\n"
        self.assertEqual((status, said), (0, SMALL_LINES + more))

    def test_a_stop_prints_no_line(self):
        whole = with_heights(small_font())
        for data, texts, digest in (
            (whole, b"U+0041\n\n", None),
            (whole, None, "0" * 64),
            (small_font(), None, None),  # no heights
            (bytes(20), None, None),
        ):
            status, said, noted = self.run_main(data, texts, digest)
            self.assertEqual((status, said, len(noted)), (1, "", 1))
            self.assertTrue(noted[0].startswith("STOP: "))


# ---------------------------------------------------------- the comparison

SAMPLE = """\
font 1000 900 250 40
width U+0041 640
width U+0056 600
points U+0041 0,0 20,700 (300,720) 640,0 / 100,100 (-5,200) 300,100
points U+0056 none
pair U+0041 U+0056 -80 0
accent U+0041 U+0301 -290 -50
text U+0041 U+0301 U+0056 / 0,0 310,-50 560,0 / 1170
text U+0056 / 0,0 / 600
"""

LIST = "U+0041 U+0301 U+0056\nU+0056\n"


class Compared(unittest.TestCase):
    def found(self, second, first=SAMPLE):
        one, two = (comparing.read_output(text.encode()) for text in (first, second))
        return [tuple(finding) for finding in comparing.compare(one, two)]

    def test_the_same_twice(self):
        self.assertEqual(self.found(SAMPLE), [])
        sample = comparing.read_output(SAMPLE.encode())
        listed = comparing.read_list(LIST.encode())
        self.assertEqual(list(comparing.refusals(sample, sample, listed)), [])

    def test_one_change_in_each_kind_of_line(self):
        for old, new, expected in (
            ("font 1000", "font 1001", ("font", "font", "size: 1000 and 1001")),
            (" 250 40", " 251 40", ("font", "font", "height below: 250 and 251")),
            ("U+0041 640", "U+0041 641", ("width", "width U+0041", "width: 640 and 641")),
            (
                "(-5,200)",
                "(-5,201)",
                ("points", "points U+0041", "line 2, point 2: -5,200 and -5,201 (by 1)"),
            ),
            (
                "(-5,200)",
                "(-5,202)",
                ("points", "points U+0041", "line 2, point 2: -5,200 and -5,202"),
            ),
            (
                "(300,720)",
                "300,720",
                ("points", "points U+0041", "line 1, point 3: on the line in one alone"),
            ),
            (" 300,100\n", "\n", ("points", "points U+0041", "line 2: 3 and 2 points")),
            ("U+0056 none", "U+0056 wrong size", ("points", "points U+0056", "none and wrong")),
            (
                "U+0056 -80 0",
                "U+0056 80 0",
                ("pair", "pair U+0041 U+0056", "after the left one: -80 and 80"),
            ),
            (
                "U+0056 -80 0",
                "U+0056 -80 3",
                ("pair", "pair U+0041 U+0056", "after the right one: 0 and 3"),
            ),
            ("-290 -50", "-290 50", ("accent", "accent U+0041 U+0301", "above: -50 and 50")),
            (
                "310,-50",
                "311,-50",
                ("text", "text U+0041 U+0301 U+0056", "place 2: 310,-50 and 311,-50"),
            ),
            (
                "/ 1170",
                "/ 1171",
                ("text", "text U+0041 U+0301 U+0056", "width of the text: 1170 and 1171"),
            ),
            ("0,0 / 600", "wrong", ("text", "text U+0056", "'wrong' in one alone")),
        ):
            self.assertEqual(SAMPLE.count(old), 1, old)
            self.assertEqual(self.found(SAMPLE.replace(old, new)), [expected])

    def test_two_lines_of_an_outline_joined(self):
        found = self.found(SAMPLE.replace("640,0 / 100,100", "640,0 100,100"))
        whats = [what for _, _, what in found]
        self.assertEqual(whats, ["2 and 1 closed lines", "line 1: 4 and 7 points"])

    def test_a_line_that_only_one_has(self):
        for line in SAMPLE.splitlines(keepends=True)[1:]:
            left = self.found(SAMPLE.replace(line, ""))
            self.assertEqual([what for _, _, what in left], ["in the first alone"], line)
            added = self.found(SAMPLE, first=SAMPLE.replace(line, ""))
            self.assertEqual([what for _, _, what in added], ["in the second alone"], line)
            self.assertTrue(line.startswith(added[0][1]))

    def test_the_word_behind_wrong_is_not_compared(self):
        first, second = (SAMPLE.replace("U+0056 none", f"U+0056 wrong {word}") for word in "ab")
        self.assertEqual(self.found(second, first=first), [])

    def test_texts_in_another_order_and_a_text_that_is_there_twice(self):
        *before, one, two = SAMPLE.splitlines(keepends=True)
        turned = "".join([*before, two, one])
        self.assertEqual(self.found(turned), [("text", "text", "another order of the texts")])
        twice = SAMPLE + two
        self.assertEqual(self.found(twice), [("text", "text U+0056", "in the second alone")])

    def test_what_isnt_in_the_form_stops(self):
        for old, new in (
            (SAMPLE, ""),
            ("/ 0,0 / 600\n", "/ 0,0 / 600"),
            ("width U+0041 640\n", "width U+0041 640 \n"),
            ("width U+0041 640", "width  U+0041 640"),
            ("width U+0041 640", "width U+0041 0640"),
            ("width U+0041 640", "width U+0041 +640"),
            ("width U+0041 640", "width U+0041 -0"),
            ("width U+0041 640", "width U+0041 640.0"),
            ("width U+0041 640", "width U+41 640"),
            ("width U+0041 640", "width U+004a 640"),
            ("width U+0041 640", "width U+0041"),
            ("width U+0041 640", "wide U+0041 640"),
            ("width U+0041 640", "width U+0041 640\n"),
            ("width U+0041 640", "width U+0041 640\r"),
            ("width U+0041 640", "width U+0057 640"),  # not in order
            ("width U+0041 640", "width U+0056 600"),  # there twice
            ("font 1000 900 250 40\n", ""),
            ("font 1000 900 250 40", "font 1000 900 250"),
            ("640,0 / 100,100", "640,0 / / 100,100"),
            ("640,0 / 100,100", "640 / 100,100"),
            ("U+0056 none", "U+0056 wrong"),
            ("U+0056 none", "U+0056"),
            ("U+0056 -80 0", "U+0056 0 0"),
            ("pair U+0041 U+0056", "pair U+0041 U+0301"),
            ("accent U+0041 U+0301", "accent U+0041 U+0056"),
            ("pair U+0041 U+0056 -80 0", "pair U+0041"),
            ("0,0 310,-50 560,0", "0,0 310,-50"),
            ("560,0 / 1170", "560,0"),
        ):
            self.assertEqual(SAMPLE.count(old), 1, old)
            with self.assertRaises(comparing.FormError, msg=new):
                comparing.read_output(SAMPLE.replace(old, new).encode())

    def test_a_character_of_five_or_six_digits(self):
        more = "width U+0056 600\nwidth U+1F600 7\nwidth U+10FFFF 8"
        found = comparing.read_output(SAMPLE.replace("width U+0056 600", more).encode())
        self.assertEqual(found["width"][0x1F600,], (7,))
        self.assertEqual(found["width"][0x10FFFF,], (8,))

    def run_main(self, first, second, listed=LIST):
        said = io.StringIO()
        with tempfile.TemporaryDirectory() as folder:
            paths = [Path(folder) / name for name in ("first", "second", "list")]
            for path, text in zip(paths, (first, second, listed)):
                path.write_text(text, encoding="ascii")
            with contextlib.redirect_stdout(said):
                status = comparing.main([str(path) for path in paths])
        return status, said.getvalue().splitlines()

    def test_the_status(self):
        status, said = self.run_main(SAMPLE, SAMPLE)
        self.assertEqual((status, said[-1]), (0, "no difference"))
        self.assertIn(
            "width: 2 and 2 lines, 2 compared, 2 and 2 different answers, "
            "0 lines differ, in 0 places",
            said,
        )
        status, said = self.run_main(SAMPLE, SAMPLE.replace("1170", "1171"))
        self.assertEqual((status, said[-1]), (1, "1 differences"))
        self.assertIn("  text U+0041 U+0301 U+0056: width of the text: 1170 and 1171", said)
        status, said = self.run_main(SAMPLE, SAMPLE[:-1])
        self.assertEqual(status, 2)
        self.assertIn("the second output isn't in the format: the last line has no end", said[-1])

    def test_a_kind_without_a_line_is_not_run(self):
        short = SAMPLE.replace("pair U+0041 U+0056 -80 0\n", "")
        status, said = self.run_main(short, short)
        self.assertEqual(status, 2)
        self.assertIn("NOT RUN: nothing to compare for pair", said)
        self.assertEqual(said[-1], "no difference, but this isn't a whole comparison")

    def test_the_texts_are_held_against_the_list(self):
        def refused(first, second, listed):
            status, said = self.run_main(first, second, listed)
            self.assertEqual(status, 2)
            return [line for line in said if line.startswith("NOT RUN: ")], said

        found, _ = refused(SAMPLE, SAMPLE, LIST + "U+0041\n")
        self.assertEqual(
            found, ["NOT RUN: 2 of the list's 3 texts compared, and 0 that it doesn't have"]
        )
        found, _ = refused(SAMPLE, SAMPLE, "")
        self.assertEqual(
            found, ["NOT RUN: 0 of the list's 0 texts compared, and 2 that it doesn't have"]
        )
        short = SAMPLE.replace("text U+0056 / 0,0 / 600\n", "")
        found, said = refused(SAMPLE, short, LIST)
        self.assertEqual(
            found, ["NOT RUN: 1 of the list's 2 texts compared, and 0 that it doesn't have"]
        )
        self.assertIn("  text U+0056: in the first alone", said)
        none = "".join(f"{line}\n" for line in SAMPLE.splitlines() if not line.startswith("text"))
        found, _ = refused(none, none, "")
        self.assertEqual(
            found,
            [
                "NOT RUN: nothing to compare for text",
                "NOT RUN: 0 of the list's 0 texts compared, and 0 that it doesn't have",
            ],
        )
        _, said = refused(SAMPLE, SAMPLE, "U+41\n")
        self.assertIn("STOP: the list of texts isn't in the format:", said[-1])


if __name__ == "__main__":
    unittest.main()
