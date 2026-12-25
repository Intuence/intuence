#!/usr/bin/env python3
"""Tests of the second font reader, on bytes made by hand (TASKS item 447).

Every expected answer was worked out on paper from READINGS.md, and none was
taken from a run. No font is needed.

    python3 -I test_font_reader.py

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
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import font_reader as reader  # noqa: E402


def words(*numbers):
    """16-bit numbers, highest byte first. A negative one is in two's complement."""
    return b"".join(struct.pack(">H", number & 0xFFFF) for number in numbers)


def longs(*numbers):
    return b"".join(struct.pack(">I", number) for number in numbers)


def view(data, name="test"):
    return reader.View(data, 0, len(data), name)


# ------------------------------------------------------- pieces for the tests

# First drawings 10 and 20. 10 before 30: -50, 10 before 31: 0 by name,
# 20 before 30: 7.
SINGLE = (
    words(1, 30, 4, 0, 2, 14, 24)
    + words(2, 30, -50, 31, 0)
    + words(1, 30, 7)
    + words(1, 2, 10, 20)
)

# First drawings 10 (class 1) and 11 (class 0). Second: 30 is class 1, 31 is
# class 2, all others are class 0.
CLASSES = (
    words(2, 28, 4, 0, 36, 44, 2, 3)
    + words(5, 6, 0)
    + words(0, -9, -11)
    + words(1, 2, 10, 11)
    + words(1, 10, 1, 1)
    + words(2, 2, 30, 30, 1, 31, 31, 2)
)

# 10 before 32: 44.
LATER = words(1, 18, 4, 0, 1, 12) + words(1, 32, 44) + words(1, 1, 10)

# Accents 50 (class 0) and 51 (class 1). 10 has no point for class 1.
ACCENTS = (
    words(1, 12, 20, 2, 28, 50)
    + words(1, 2, 50, 51)
    + words(1, 2, 10, 11)
    + words(2, 0, 10, 1, 16)
    + words(1, 10, 100, 1, 20, -5)
    + words(2, 10, 0, 16, 22)
    + words(1, 60, 500, 1, 70, 510, 1, 72, -20)
)

# Accent 51 (class 0) alone, on 10.
MORE_ACCENTS = (
    words(1, 12, 18, 1, 24, 36)
    + words(1, 1, 51)
    + words(1, 1, 10)
    + words(1, 0, 6)
    + words(1, 1, 2)
    + words(1, 4)
    + words(1, 101, 202)
)


def lookup_bytes(kind, mark, *tables):
    at = 6 + 2 * len(tables)
    offsets = []
    for table in tables:
        offsets.append(at)
        at += len(table)
    return words(kind, mark, len(tables), *offsets) + b"".join(tables)


# 31 is an accent.
KINDS = words(1, 0, 12, 0, 0, 0) + words(2, 1, 31, 31, 3)


def lookup(kind, mark, *tables, kinds=None):
    skipping = reader.Skipping(None if kinds is None else view(kinds))
    return reader.Lookup(view(lookup_bytes(kind, mark, *tables)), skipping)


# A square of 100 units, from (0, 0) upwards.
SQUARE = (
    words(1, 0, 0, 100, 100, 3, 0) + bytes([0x31, 0x35, 0x33, 0x15]) + bytes([100, 100, 100])
)
SQUARE_POINTS = [(0, 0, True), (0, 100, True), (100, 100, True), (100, 0, True)]


def moved(dx, dy):
    return [(x + dx, y + dy, on) for x, y, on in SQUARE_POINTS]


def outlines_of(*drawings):
    """Outlines from drawings, with the places in the long form."""
    places, data = [0], b""
    for drawing in drawings:
        data += drawing + bytes(-len(drawing) % 4)
        places.append(len(data))
    tables = {
        "head": view(bytes(50) + words(1, 0)),
        "loca": view(longs(*places)),
        "glyf": view(data),
    }
    return reader.Outlines(tables, len(drawings))


# --------------------------------------------------------------------- tests


class Bytes(unittest.TestCase):
    def test_numbers(self):
        one = view(bytes([0x80, 0x01, 0xFF, 0xFE]))
        self.assertEqual(one.u16(0), 32769)
        self.assertEqual(one.i16(0), -32767)
        self.assertEqual(one.i8(2), -1)
        self.assertEqual(one.u32(0), 0x8001FFFE)

    def test_outside_stops(self):
        one = view(bytes(4)).part(0, 3, "part")
        self.assertEqual(one.u8(2), 0)
        for at in (3, 2):
            with self.assertRaises(reader.FontError):
                one.u16(at)
        with self.assertRaises(reader.FontError):
            one.at(5, "behind")

    def test_checksum_fills_up_and_leaves_out(self):
        self.assertEqual(reader.checksum(bytes([0, 0, 0, 1, 2])), 0x02000001)
        self.assertEqual(reader.checksum(longs(0xFFFFFFFF, 3)), 2)
        self.assertEqual(reader.checksum(longs(5, 6, 7), zero_at=4), 12)


class Widths(unittest.TestCase):
    def widths(self, full, table, count):
        tables = {"hhea": view(bytes(34) + words(full)), "hmtx": view(table)}
        return reader.widths_of(tables, count)

    def test_the_last_width_holds_for_the_rest(self):
        found = self.widths(2, words(500, 10, 600, -20, 30), 3)
        self.assertEqual(found, ([500, 600, 600], [10, -20, 30]))

    def test_more_widths_than_drawings_stops(self):
        with self.assertRaises(reader.FontError):
            self.widths(4, words(*range(8)), 3)


class Characters(unittest.TestCase):
    # 65 to 67 by the delta; 97 and 98 by the list, where 97 is missing.
    FOUR = (
        words(4, 44, 0, 6, 0, 0, 0)
        + words(67, 98, 0xFFFF, 0)
        + words(65, 97, 0xFFFF)
        + words(-60, 10, 1)
        + words(0, 4, 0)
        + words(0, 7)
    )

    def test_format_4(self):
        found = reader.characters_format_4(view(self.FOUR))
        self.assertEqual(found, {65: 5, 66: 6, 67: 7, 98: 17})

    def test_format_12(self):
        table = words(12, 0) + longs(52, 0, 3) + longs(10, 11, 0) + longs(32, 34, 5)
        table += longs(0x1F600, 0x1F601, 9)
        found = reader.characters_format_12(view(table))
        self.assertEqual(found, {11: 1, 32: 5, 33: 6, 34: 7, 0x1F600: 9, 0x1F601: 10})

    def test_the_wide_list_holds_and_differences_are_named(self):
        twelve = words(12, 0) + longs(28, 0, 1) + longs(65, 67, 5)
        table = words(0, 2) + words(0, 3) + longs(20) + words(3, 10) + longs(64)
        table += self.FOUR + twelve
        found, notes = reader.characters_of({"cmap": view(table)}, 20)
        self.assertEqual(found, {65: 5, 66: 6, 67: 7})
        self.assertIn("1 other than in the list that holds U+0062", notes[0])
        self.assertIn(" 0 other than", notes[1])

    def test_a_drawing_that_isnt_there_stops(self):
        table = words(0, 1) + words(3, 1) + longs(12) + self.FOUR
        with self.assertRaises(reader.FontError):
            reader.characters_of({"cmap": view(table)}, 17)


class Drawings(unittest.TestCase):
    def test_the_four_kinds_of_step(self):
        steps = bytes([5, 3]) + words(-200)
        found = reader.steps(view(steps), 0, [0x12, 0x02, 0x10, 0x00], 0x02, 0x10)
        self.assertEqual(found, ([5, 2, 2, -198], 4))

    def test_a_square_and_an_empty_drawing(self):
        found = outlines_of(b"", SQUARE)
        self.assertEqual(found.lines, [[], [SQUARE_POINTS]])
        self.assertEqual(found.box(1), (0, 0, 100, 100))
        self.assertIsNone(found.box(0))

    def test_a_repeated_mark_and_two_lines(self):
        # Four points with one mark, off the line. Lines of one and three points,
        # and two bytes of instructions.
        drawing = words(2, 1, 1, 10, 10, 0, 3, 2) + bytes([9, 9])
        drawing += bytes([0x3E, 3]) + bytes([1, 2, 3, 4]) + bytes([1, 2, 3, 4])
        found = outlines_of(drawing).lines[0]
        self.assertEqual(
            found, [[(1, 1, False)], [(3, 3, False), (6, 6, False), (10, 10, False)]]
        )

    def test_parts_with_a_move_and_a_size(self):
        parts = words(-1, 0, 0, 0, 0) + words(0x0022, 0) + bytes([10, 0xFB])
        parts += words(0x000B, 0, 200, 40, 0x2000)
        found = outlines_of(SQUARE, parts)
        half = [(200, 40, True), (200, 90, True), (250, 90, True), (250, 40, True)]
        self.assertEqual(found.lines[1], [moved(10, -5), half])
        self.assertEqual(found.parts, {1: [0, 0]})
        self.assertEqual(found.sized, {1})
        self.assertEqual(found.depth(1), 1)

    def test_a_move_is_scaled_only_if_asked(self):
        def first_point(mark):
            parts = words(-1, 0, 0, 0, 0) + words(mark, 0, 200, 40, 0x2000)
            return outlines_of(SQUARE, parts).lines[1][0][0]

        self.assertEqual(first_point(0x000B), (200, 40, True))
        self.assertEqual(first_point(0x080B), (100, 20, True))
        self.assertEqual(first_point(0x180B), (200, 40, True))

    def test_a_quarter_turn(self):
        # xscale 0, scale01 1, scale10 -1, yscale 0: x' = -y, y' = x.
        parts = words(-1, 0, 0, 0, 0) + words(0x0083, 0, 0, 0, 0, 0x4000, 0xC000, 0)
        found = outlines_of(SQUARE, parts).lines[1]
        turned = [(0, 0, True), (-100, 0, True), (-100, 100, True), (0, 100, True)]
        self.assertEqual(found, [turned])

    def test_two_points_laid_on_each_other(self):
        parts = words(-1, 0, 0, 0, 0) + words(0x0022, 0) + bytes([0, 0])
        parts += words(0x0000, 0) + bytes([2, 0])
        found = outlines_of(SQUARE, parts).lines[1]
        self.assertEqual(found, [moved(0, 0), moved(100, 100)])

    def test_a_part_that_gives_the_width(self):
        parts = words(-1, 0, 0, 0, 0) + words(0x0202, 0) + bytes([0, 0])
        above = words(-1, 0, 0, 0, 0) + words(0x0002, 1) + bytes([0, 0])
        found = outlines_of(SQUARE, parts, above)
        self.assertEqual(found.width_from, [(1, 0)])
        self.assertEqual(found.depth(2), 2)

    def test_a_drawing_in_itself_stops(self):
        parts = words(-1, 0, 0, 0, 0) + words(0x0002, 1) + bytes([0, 0])
        with self.assertRaises(reader.FontError):
            outlines_of(SQUARE, parts)


class Groups(unittest.TestCase):
    def test_coverage(self):
        self.assertEqual(reader.coverage(view(words(1, 2, 7, 9))), {7: 0, 9: 1})
        ranges = words(2, 2, 4, 6, 0, 9, 9, 3)
        self.assertEqual(reader.coverage(view(ranges)), {4: 0, 5: 1, 6: 2, 9: 3})

    def test_classes(self):
        self.assertEqual(reader.classes(view(words(1, 8, 3, 2, 0, 1))), {8: 2, 9: 0, 10: 1})
        ranges = words(2, 2, 4, 5, 1, 9, 9, 3)
        self.assertEqual(reader.classes(view(ranges)), {4: 1, 5: 1, 9: 3})


class Pairs(unittest.TestCase):
    def test_a_single_pair_wins_and_an_absent_one_goes_on(self):
        rules = reader.PairRules([lookup(2, 0, SINGLE, CLASSES)])
        expected = {
            (10, 30): -50,  # by name, and not the classes' -9
            (10, 31): 0,  # by name, and not the classes' -11
            (10, 32): 0,  # class 0
            (11, 30): 6,  # the first is class 0
            (11, 99): 5,  # both are class 0
            (20, 30): 7,
            (20, 31): 0,  # in neither table
            (12, 30): 0,  # not covered, though its class would be 0
        }
        for pair, distance in expected.items():
            self.assertEqual(rules.distance(*pair), distance, pair)

    def test_a_class_with_the_distance_0_ends_the_search(self):
        tables = lookup(2, 0, CLASSES, LATER)
        self.assertEqual(reader.PairRules([tables]).distance(10, 32), 0)
        other = reader.PairRules([tables], goes_on_at_zero=True)
        self.assertEqual(other.distance(10, 32), 44)

    def test_lookups_add_up(self):
        rules = reader.PairRules([lookup(2, 0, SINGLE), lookup(2, 0, CLASSES)])
        self.assertEqual(rules.distance(10, 30), -59)

    def test_all_distances(self):
        rules = reader.PairRules([lookup(2, 0, SINGLE)])
        self.assertEqual(rules.all_distances([10, 20, 30, 31]), {(10, 30): -50, (20, 30): 7})

    def test_accents_are_passed_over_as_the_second(self):
        rules = [lookup(2, 0x0008, CLASSES, kinds=KINDS)]
        self.assertEqual(reader.PairRules(rules).distance(10, 31), 0)
        self.assertEqual(reader.PairRules(rules).distance(10, 30), -9)
        seen = [lookup(2, 0, CLASSES, kinds=KINDS)]
        self.assertEqual(reader.PairRules(seen).distance(10, 31), -11)

    def test_an_accent_as_the_first(self):
        first = words(1, 18, 4, 0, 1, 12) + words(1, 30, 12) + words(1, 1, 31)
        rules = [lookup(2, 0x0008, first, kinds=KINDS)]
        self.assertEqual(reader.PairRules(rules).distance(31, 30), 12)
        self.assertEqual(reader.PairRules(rules, skips_first=True).distance(31, 30), 0)

    def test_a_table_far_away(self):
        far = words(1, 2) + longs(8) + SINGLE
        found = lookup(9, 0, far)
        self.assertEqual(found.kind, 2)
        self.assertEqual(reader.PairRules([found]).distance(10, 30), -50)

    def test_the_order_of_the_fields(self):
        # xPlacement and xAdvance for the first, yPlacement for the second.
        table = words(1, 22, 5, 2, 1, 12) + words(1, 30, 3, -4, 9) + words(1, 1, 10)
        values = reader.SinglePairs(view(table)).ask(10, 30)
        self.assertEqual(values, ({"xPlacement": 3, "xAdvance": -4}, {"yPlacement": 9}))

    def test_rules_by_neighbours_stop(self):
        with self.assertRaises(reader.FontError):
            reader.PairRules([lookup(8, 0, words(1, 0))])

    def test_a_class_beyond_the_grid_stops(self):
        broken = CLASSES[:14] + words(2) + CLASSES[16:]
        with self.assertRaises(reader.FontError):
            reader.ClassPairs(view(broken))

    def test_the_older_table(self):
        table = words(0, 1) + words(0, 26, 1, 2, 0, 0, 0) + words(10, 30, -8, 11, 31, 9)
        rules = reader.OlderPairs(view(table))
        self.assertEqual(rules.all_distances([10, 11, 30, 31]), {(10, 30): -8, (11, 31): 9})
        self.assertEqual(rules.all_distances([10, 30]), {(10, 30): -8})


class Places(unittest.TestCase):
    def test_places(self):
        found = reader.accent_places([lookup(4, 0, ACCENTS)])
        self.assertEqual(found, {(10, 50): (50, 400), (11, 50): (60, 410), (11, 51): (52, -15)})

    def test_a_missing_point_goes_on(self):
        rules = [lookup(4, 0, ACCENTS, MORE_ACCENTS)]
        self.assertEqual(reader.accent_places(rules)[10, 51], (100, 200))
        self.assertNotIn((10, 51), reader.accent_places(rules, ends_without_point=True))

    def test_a_later_lookup_replaces(self):
        found = reader.accent_places([lookup(4, 0, MORE_ACCENTS), lookup(4, 0, ACCENTS)])
        self.assertEqual(found[10, 51], (100, 200))
        again = MORE_ACCENTS[:-4] + words(1, 2)
        found = reader.accent_places([lookup(4, 0, MORE_ACCENTS), lookup(4, 0, again)])
        self.assertEqual(found[10, 51], (0, 0))


# One script, latn, with its default. "mark" names lookup 2; "kern" names
# lookups 1 and 0, in that order. The numbers of `more` begin at 3.
def positions_table(kern_lookups=(1, 0), mark_lookup=2, more=()):
    lookups = [lookup_bytes(2, 0, SINGLE), lookup_bytes(2, 0, CLASSES), lookup_bytes(4, 0, ACCENTS)]
    lookups += more
    scripts = words(1) + b"latn" + words(8) + words(4, 0) + words(0, 0xFFFF, 2, 0, 1)
    kern = words(0, len(kern_lookups), *kern_lookups)
    features = words(2) + b"kern" + words(14) + b"mark" + words(14 + len(kern)) + kern
    features += words(0, 1, mark_lookup)
    at, offsets = 2 + 2 * len(lookups), []
    for one in lookups:
        offsets.append(at)
        at += len(one)
    rules = words(len(lookups), *offsets) + b"".join(lookups)
    first = 10
    second = first + len(scripts)
    return words(1, 0, first, second, second + len(features)) + scripts + features + rules


OLDER = words(0, 1) + words(0, 20, 1, 1, 0, 0, 0) + words(10, 30, -8)

# A rule by neighbours, with nothing in it: the reader doesn't open it.
NEIGHBOURS = lookup_bytes(8, 0, words(3, 0, 0, 0, 0))


class Rules(unittest.TestCase):
    def font(self, **tables):
        font = reader.Font.__new__(reader.Font)
        font.tables = {name: view(data, name) for name, data in tables.items()}
        font.positions = None
        if "GPOS" in font.tables:
            font.positions = reader.Positions(font.tables["GPOS"], reader.Skipping(None))
        return font

    def test_lookups_in_the_lists_order(self):
        font = self.font(GPOS=positions_table())
        numbers, rules = font.pair_rules(("latn", "default"))
        self.assertEqual(numbers, (0, 1))
        self.assertEqual(rules.distance(10, 30), -59)
        self.assertEqual(font.accent_rules(("latn", "default"), "mark")[0], (2,))
        self.assertEqual(font.positions.required, {})

    def test_the_older_table_holds_only_without_rules(self):
        system = ("latn", "default")
        glyphs = [10, 30]
        both = self.font(GPOS=positions_table(), kern=OLDER)
        self.assertEqual(both.pair_rules(system)[1].all_distances(glyphs), {(10, 30): -59})
        empty = self.font(GPOS=positions_table(()), kern=OLDER)
        self.assertEqual(empty.pair_rules(system)[1].all_distances(glyphs), {(10, 30): -8})
        alone = self.font(kern=OLDER)
        self.assertEqual(alone.pair_rules(system)[1].all_distances(glyphs), {(10, 30): -8})

    def test_a_rule_by_neighbours_is_left_out(self):
        font = self.font(GPOS=positions_table((1, 0, 3), more=[NEIGHBOURS]))
        numbers, rules = font.pair_rules(("latn", "default"))
        self.assertEqual(numbers, (0, 1, 3))
        self.assertEqual(rules.distance(10, 30), -59)
        self.assertEqual([one.kind for one in font.chosen(numbers, "kern")[1]], [8])

    def test_a_kind_in_the_wrong_feature_stops(self):
        font = self.font(GPOS=positions_table((0, 2)))
        with self.assertRaises(reader.FontError):
            font.pair_rules(("latn", "default"))


# --------------------------------------------------- a whole file made by hand


def small_font(widths=(300, 120, 400), box=(0, 0, 100, 100), positions=None, kinds=None):
    """Drawing 0 is empty, 1 is the square, 2 is made of two squares."""
    square = words(1, *box) + SQUARE[10:]
    square += bytes(-len(square) % 4)
    parts = words(-1, 10, -5, 310, 100) + words(0x0022, 1) + bytes([10, 0xFB])
    parts += words(0x0003, 1, 210, 0)
    glyphs = [b"", square, parts + bytes(-len(parts) % 4)]
    places = [0, 0, len(square), len(square) + len(glyphs[2])]
    four = words(4, 32, 0, 4, 0, 0, 0) + words(66, 0xFFFF, 0, 65, 0xFFFF)
    four += words(-64, 1) + words(0, 0)
    tables = {
        "GPOS": positions or positions_table(),
        "cmap": words(0, 1) + words(3, 1) + longs(12) + four,
        "glyf": b"".join(glyphs),
        "head": words(1, 0, 0, 0) + longs(0, 0x5F0F3CF5) + words(2, 1000) + bytes(16)
        + words(0, -5, 310, 100) + words(0, 0, 2, 1, 0),
        # The right edges: 120 - 100 = 20, and 400 - 310 = 90.
        "hhea": words(1, 0, 0, 0, 0, 400, 0, 20, 310) + bytes(16) + words(3),
        "hmtx": words(widths[0], 0, widths[1], 0, widths[2], 10),
        "loca": longs(*places),
        "maxp": longs(0x00010000) + words(3, 4, 1, 8, 2) + bytes(14) + words(2, 1),
    }
    if kinds is not None:
        tables["GDEF"] = kinds
    at = 12 + 16 * len(tables)
    directory = longs(0x00010000) + words(len(tables), 0, 0, 0)
    body = b""
    for name, data in tables.items():
        filled = data + bytes(-len(data) % 4)
        total = sum(struct.unpack(f">{len(filled) // 4}I", filled)) & 0xFFFFFFFF
        directory += name.encode() + longs(total, at + len(body), len(data))
        body += filled
    whole = directory + body
    total = sum(struct.unpack(f">{len(whole) // 4}I", whole)) & 0xFFFFFFFF
    place = whole.index(longs(0, 0x5F0F3CF5))
    return whole[:place] + longs((0xB1B0AFBA - total) & 0xFFFFFFFF) + whole[place + 4 :]


class WholeFile(unittest.TestCase):
    def wrong(self, data):
        checks = reader.own_checks(reader.Font(data))
        return [what for what, mine, given in checks if mine != given]

    def test_the_files_own_numbers_agree(self):
        font = reader.Font(small_font())
        self.assertEqual(font.characters, {65: 1, 66: 2})
        self.assertEqual(font.widths, [300, 120, 400])
        self.assertEqual(font.outlines.lines[2], [moved(10, -5), moved(210, 0)])
        self.assertEqual(self.wrong(small_font()), [])

    def test_a_width_from_another_place_is_seen(self):
        self.assertIn("greatest width", self.wrong(small_font(widths=(300, 120, 390))))

    def test_a_wrong_box_is_seen(self):
        self.assertEqual(self.wrong(small_font(box=(0, 0, 100, 99))), ["box of drawing 1"])

    def test_a_changed_byte_is_seen(self):
        data = small_font()
        place = data.index(SQUARE[10:]) + 8  # the first step of a point
        changed = data[:place] + bytes([data[place] ^ 1]) + data[place + 1 :]
        wrong = self.wrong(changed)
        self.assertIn("checksum of glyf", wrong)
        self.assertIn("checksum of the file", wrong)
        self.assertIn("box of drawing 1", wrong)

    def test_the_reports_run(self):
        font = reader.Font(small_font())
        said = []
        for report in (
            reader.report_file,
            reader.report_drawings,
            reader.report_lookups,
            reader.report_pairs,
            reader.report_accents,
        ):
            report(font, said.append)
        self.assertIn("0 differ", said[0])

    def said(self, report, **changes):
        said = []
        report(reader.Font(small_font(**changes)), said.append)
        return said

    def test_the_report_names_what_is_used_and_what_is_left_out(self):
        # Drawing 2 is an accent here, and lookup 3 passes over accents. No
        # feature names lookup 5.
        more = [lookup_bytes(2, 0x0008, SINGLE), NEIGHBOURS, lookup_bytes(1, 0, words(0))]
        changes = {
            "positions": positions_table((0, 3, 4), more=more),
            "kinds": words(1, 0, 12, 0, 0, 0) + words(2, 1, 2, 2, 3),
        }
        said = self.said(reader.report_lookups, **changes)
        self.assertIn("  3: kind 2, pairs, 1 tables, named by kern", said)
        self.assertIn("  5: kind 1, single letters, 1 tables, named by NO FEATURE", said)
        said = self.said(reader.report_pairs, **changes)
        name = "GPOS/lookups/lookup"
        for line in (
            f"  used: {name} 0, pairs, 1 tables, mark 0x0000, passes over 0 of 2 drawings",
            f"  used: {name} 3, pairs, 1 tables, mark 0x0008, passes over 1 of 2 drawings",
            f"  LEFT OUT: {name} 4, rules by neighbours before and after, 1 tables",
            "  [33] tables that can move the second too: 0 of 2 []",
        ):
            self.assertIn(line, said)

    def test_places_with_a_character_for_both_are_counted(self):
        # The accent is drawing 2 and the letter drawing 1, and both have a
        # character. In ACCENTS no drawing has one.
        typed = words(1, 12, 18, 1, 24, 36) + words(1, 1, 2) + words(1, 1, 1)
        typed += MORE_ACCENTS[24:]
        positions = positions_table(mark_lookup=3, more=[lookup_bytes(4, 0, typed)])
        # One line for each of the two features, and "mkmk" has no lookup.
        one, none = (f"  {n} of them with a character for both" for n in (1, 0))
        said = self.said(reader.report_accents, positions=positions)
        self.assertIn("  1 places, 1 values", said)
        self.assertEqual([line for line in said if "for both" in line], [one, none])
        said = self.said(reader.report_accents)
        self.assertIn("  3 places, 3 values", said)
        self.assertEqual([line for line in said if "for both" in line], [none, none])

    def run_main(self, data):
        said = io.StringIO()
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "small.bin"
            path.write_bytes(data)
            with contextlib.redirect_stdout(said):
                status = reader.main([str(path), hashlib.sha256(data).hexdigest()])
        return status, said.getvalue().splitlines()

    def test_a_stop_in_one_part_lets_the_others_run(self):
        status, said = self.run_main(small_font())
        self.assertEqual((status, said[-1]), (0, "END"))
        # "mark" names a lookup for pairs. The pairs come after the accents.
        broken = small_font(positions=positions_table(mark_lookup=0))
        status, said = self.run_main(broken)
        self.assertEqual((status, said[-1]), (1, "END, with a stop above"))
        self.assertIn("STOP: GPOS/lookups/lookup 0: kind 2 isn't asked in 'mark'", said)
        self.assertIn("pairs by (0, 1), for latn/default:", said)


if __name__ == "__main__":
    unittest.main()
