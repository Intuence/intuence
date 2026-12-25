#!/usr/bin/env python3
"""Tests of the comparison with the Mac's own font engine (TASKS item 447, step 6).

The engine is never opened here: a made-up one stands in its place, and none of
the Mac's frameworks is loaded. Every expected answer was worked out on paper.
No font is needed.

    python3 -I test_engine_compare.py

They are started by hand alone: by no CI job, no gate and no cargo step. Nothing
ships them.
"""

import contextlib
import hashlib
import io
import sys
import tempfile
import unittest
from collections import Counter
from fractions import Fraction
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import engine_calls as calling  # noqa: E402
import engine_compare as comparing  # noqa: E402
import font_lines as printing  # noqa: E402
import font_reader as reader  # noqa: E402
from test_font_lines import KERN, KINDS, positions, with_heights  # noqa: E402
from test_font_reader import SQUARE_POINTS, small_font  # noqa: E402

A, B, ACUTE = 0x41, 0x42, 0x301
FIGURE = 7777.25  # what a made-up engine says where it differs, and what no output may hold

# Two points off the line, one after the other: (50, 100) lies between them, and on it.
ARCH = [(0, 0, True), (0, 100, False), (100, 100, False), (100, 0, True)]
ARCH_RING = [(0, 0, True), (0, 100, False), (50, 100, True), (100, 100, False), (100, 0, True)]
ARCH_PATH = [
    (comparing.TO, [(0.0, 0.0)]),
    (comparing.CURVE, [(0.0, 100.0), (50.0, 100.0)]),
    (comparing.CURVE, [(100.0, 100.0), (100.0, 0.0)]),
    (comparing.LINE, [(0.0, 0.0)]),
    (comparing.END, []),
]


def ours():
    """Our answers for a made-up font with A, B and an acute."""
    return {
        "heights": {"font": (900, 250, 40)},
        "characters": {A: 1, B: 2, ACUTE: 4},
        "widths": {A: 601, B: 500, ACUTE: 0},
        "outlines": {A: [list(SQUARE_POINTS)], B: [list(ARCH_RING)], ACUTE: []},
        "pairs": {
            (A, B): ([1, 2], [(0, 0), (521, 0)], 1021, True),
            (B, A): ([2, 1], [(0, 0), (500, 0)], 1101, False),
        },
        "accents": {(A, ACUTE): ([1, 4], [(0, 0), (290, 210)], 601, True)},
        "texts": {(A, B, A): ([1, 2, 1], [(0, 0), (521, 0), (1021, 0)], 1622, True)},
    }


def theirs(**changes):
    """An engine that agrees, but for the changes: {kind: {place: its answer}}."""
    found = ours()
    for kind in ("pairs", "accents", "texts"):
        found[kind] = {place: line[:3] for place, line in found[kind].items()}
    for kind, places in changes.items():
        found[kind].update(places)
    return found


def tallies(mine, others):
    return {kind: comparing.Tally(kind, mine[kind], others[kind]) for kind in comparing.APART}


FAR_AWAY = {
    "heights": {"font": (FIGURE, FIGURE, FIGURE)},
    "characters": {A: 7777},
    "widths": {A: FIGURE},
    "outlines": {A: [[(FIGURE, FIGURE, True), *SQUARE_POINTS[1:]]]},
    "pairs": {(A, B): ([1, 2], [(0, 0), (FIGURE, FIGURE)], FIGURE)},
    "accents": {(A, ACUTE): ([1, 4], [(0, 0), (FIGURE, FIGURE)], FIGURE)},
    "texts": {(A, B, A): ([1, 2, 1], [(0, 0), (FIGURE, 0), (FIGURE, 0)], FIGURE)},
}


# --------------------------------------------------------------------- outlines


class Rings(unittest.TestCase):
    def test_between_two_points_off_the_line_lies_one_on_it(self):
        self.assertEqual(comparing.ring_of(ARCH, 0), ARCH_RING)
        self.assertEqual(comparing.ring_of(ARCH, 10)[2], (60, 100, True))
        halves = comparing.ring_of([(0, 0, False), (5, 7, False)], 0)
        self.assertEqual(halves[1], (Fraction(5, 2), Fraction(7, 2), True))
        self.assertEqual(len(halves), 4)  # also between the last and the first

    def test_a_repeated_point_on_the_line_counts_once(self):
        ring = [(0, 0, True), (0, 0, True), (5, 5, False), (5, 5, False), (0, 0, True)]
        self.assertEqual(comparing.plain(ring), [(0, 0, True), (5, 5, False), (5, 5, False)])

    def test_a_path_gives_the_same_ring(self):
        self.assertEqual(comparing.rings_of_path(ARCH_PATH), [ARCH_RING])
        self.assertEqual(comparing.rings_of_path(ARCH_PATH * 2), [ARCH_RING, ARCH_RING])
        self.assertEqual(comparing.rings_of_path([]), [])

    def test_a_path_of_another_form_is_not_read(self):
        longer = (comparing.LONGER_CURVE, [(0.0, 1.0), (1.0, 1.0), (1.0, 0.0)])
        self.assertIsNone(comparing.rings_of_path([ARCH_PATH[0], longer]))
        self.assertIsNone(comparing.rings_of_path(ARCH_PATH[1:]))
        self.assertIsNone(comparing.rings_of_path([*ARCH_PATH, ARCH_PATH[3]]))
        self.assertIsNone(comparing.rings_of_path([ARCH_PATH[0], (9, [])]))

    def test_a_ring_may_begin_anywhere_and_not_turn_round(self):
        later = ARCH_RING[2:] + ARCH_RING[:2]
        self.assertEqual(comparing.apart_ring(ARCH_RING, later), 0)
        self.assertEqual(comparing.apart_ring(ARCH_RING, ARCH_RING[::-1]), comparing.FAR)
        self.assertEqual(comparing.apart_ring(ARCH_RING, ARCH_RING[1:]), comparing.FAR)

    def test_a_points_kind_counts(self):
        other = [(0, 0, False), *ARCH_RING[1:]]
        self.assertEqual(comparing.apart_ring(ARCH_RING, other), comparing.FAR)


# ------------------------------------------------------------------- how far apart


class Apart(unittest.TestCase):
    def test_a_hundredth_is_no_difference_and_more_is(self):
        def differ(width):
            return comparing.Tally("widths", {A: 601}, {A: width}).differ

        self.assertEqual([differ(601.0), differ(601.0078125), differ(600.9921875)], [[], [], []])
        self.assertEqual([differ(601.015625), differ(600.984375)], [[A], [A]])
        near = comparing.Tally("widths", {A: 601}, {A: 601.0078125})
        self.assertEqual((near.compared, near.exact), (1, 0))

    def test_what_is_no_number_differs(self):
        self.assertEqual(comparing.gap(1, float("nan")), comparing.FAR)
        self.assertEqual(comparing.gap(1, float("inf")), comparing.FAR)

    def test_lines_that_can_not_be_compared(self):
        mine = ours()["pairs"][A, B]
        for why in ("no font named", "another font", "another size"):
            self.assertEqual(comparing.apart_line(mine, why), why)
        self.assertEqual(comparing.apart_line(mine, ([9], [(0, 0)], 1021)), "other drawings")
        self.assertEqual(comparing.apart_line(mine, ([1, 2], [(0, 0), (521, 0)], 1021)), 0)
        self.assertEqual(comparing.apart_line(mine, ([1, 2], [(0, 0), (521, 3)], 1021)), 3)
        self.assertEqual(comparing.apart_line(mine, ([1, 2], [(0, 0), (521, 0)], 1025)), 4)

    def test_every_character_is_counted(self):
        tally = comparing.Tally("characters", {A: 1, B: 2}, {A: 1, B: 3, ACUTE: 4})
        self.assertEqual(sorted(tally.differ), [B, ACUTE])
        self.assertEqual((tally.compared, tally.exact), (1112064, 1112062))
        self.assertEqual(tally.telling, 2)


# ------------------------------------------------------------------- what is said


class Words(unittest.TestCase):
    def test_a_difference_in_each_kind_and_no_figure_of_the_engine(self):
        mine, others = ours(), theirs(**FAR_AWAY)
        lines = list(comparing.report(tallies(mine, others), mine, others))
        self.assertEqual(
            lines[:7],
            [
                "differs: heights: font: above (ours 900), below (ours 250), gap (ours 40)",
                "differs: characters: U+0041: ours has another drawing",
                "differs: widths: U+0041: ours 601",
                "differs: outlines: U+0041: closed line 1 of 1",
                "differs: pairs: U+0041 U+0042: character 2 across (ours 521), "
                "character 2 up (ours 0), the whole width (ours 1021)",
                "differs: accents: U+0041 U+0301: character 2 across (ours 290), "
                "character 2 up (ours 210), the whole width (ours 601)",
                "differs: texts: U+0041 U+0042 U+0041: character 2 across (ours 521), "
                "character 3 across (ours 1021), the whole width (ours 1622)",
            ],
        )
        self.assertNotIn("7777", "\n".join(lines))

    def test_the_sums(self):
        mine = ours()
        apart = {(A, B): "another font", (B, A): ([7], [(0, 0)], 1)}
        others = theirs(outlines={A: None}, pairs=apart)
        lines = list(comparing.report(tallies(mine, others), mine, others))
        self.assertIn("not compared: outlines: U+0041: another form", lines)
        self.assertIn("not compared: pairs: U+0041 U+0042: another font", lines)
        self.assertIn(
            "outlines: 2 compared, 1 of them not empty, 2 exactly equal, 0 differ, 1 another form",
            lines,
        )
        self.assertIn(
            "pairs: 0 compared, 0 of them changed by the font, 0 exactly equal, 0 differ, "
            "1 another font, 1 other drawings",
            lines,
        )
        self.assertIn(
            "widths: 3 compared, 2 of them not 0, 3 exactly equal, 0 differ, none left out", lines
        )

    def test_a_character_that_only_the_engine_has(self):
        self.assertEqual(comparing.what_differs("characters", None, 5), "ours has no drawing")

    def test_another_number_of_closed_lines(self):
        words = comparing.what_differs("outlines", [ARCH_RING], [ARCH_RING, ARCH_RING])
        self.assertEqual(words, "the number of closed lines")


# ------------------------------------------------------------- the planted faults


class Controls(unittest.TestCase):
    def results(self, others):
        mine = ours()
        return list(comparing.controls(tallies(mine, others), mine, others))

    def test_all_are_as_planned_where_both_agree(self):
        results = self.results(theirs())
        self.assertEqual(len(results), 15)
        self.assertEqual([words for good, words in results if not good], [])

    def test_a_comparison_that_sees_nothing_is_found(self):
        for kind in comparing.APART:
            with mock.patch.dict(comparing.APART, {kind: lambda mine, other: 0}):
                bad = [words for good, words in self.results(theirs()) if not good]
            self.assertTrue(bad, kind)
            self.assertTrue(all(f", {kind}, " in words for words in bad), bad)

    def test_a_kind_that_differs_everywhere_needs_no_plant(self):
        results = self.results(theirs(heights=FAR_AWAY["heights"]))
        self.assertIn((True, "a height 1 more: no place agrees, so it can't be planted"), results)

    def test_a_kind_of_which_nothing_was_compared_is_found(self):
        results = self.results(theirs(accents={(A, ACUTE): "another size"}))
        bad = [words for good, words in results if not good]
        self.assertEqual(len(bad), 2)
        self.assertTrue(all(words.startswith("an accent 1 ") for words in bad))

    def test_a_changed_head_can_not_be_planted_where_no_pair_was_in_our_font(self):
        good, words = comparing.another_font_is_named(None, {(A, B): "another font"})
        self.assertFalse(good)
        self.assertIn("so it can't be planted", words)

    def test_they_say_no_figure_of_the_engine(self):
        results = self.results(theirs(**FAR_AWAY))
        self.assertNotIn("7777", "\n".join(words for _, words in results))


# ------------------------------------------------------------------- the questions


class Questions(unittest.TestCase):
    def test_our_answers(self):
        font = reader.Font(with_heights(small_font(positions=positions(KERN), kinds=KINDS)))
        found = comparing.our_answers(font, [(A, B)])
        self.assertEqual(found["heights"], {"font": (900, 250, 40)})
        self.assertEqual(found["characters"], {A: 1, B: 2})
        self.assertEqual(found["widths"], {A: 120, B: 400})
        self.assertEqual(found["outlines"][A], [SQUARE_POINTS])
        self.assertEqual(len(found["outlines"][B]), 2)
        self.assertEqual(found["outlines"][B][0][0], (10, -5, True))
        # 120 - 80 is less than 60, and 400 - 400 less than 200.
        self.assertEqual(
            found["pairs"],
            {
                (A, A): ([1, 1], [(0, 0), (120, 0)], 240, False),
                (A, B): ([1, 2], [(0, 0), (60, 0)], 460, True),
                (B, A): ([2, 1], [(0, 0), (330, 0)], 450, True),
                (B, B): ([2, 2], [(0, 0), (200, 0)], 600, True),
            },
        )
        self.assertEqual(found["accents"], {})
        self.assertEqual(found["texts"], {(A, B): found["pairs"][A, B]})

    def test_what_a_line_of_text_only_draws(self):
        drawn = [comparing.in_a_line(c) for c in (0x20, A, 0xA0, ACUTE, 0x00, 0x0D, 0xAD)]
        self.assertEqual(drawn, [True, True, True, True, False, False, False])

    def test_what_the_engine_is_asked(self):
        asked = []

        class Fake:
            def drawings(self, characters):
                asked.extend(characters)
                return [{A: 1, 0x1F600: 3}.get(c, 0) for c in characters]

            def widths(self, drawings):
                return [100.0 * drawing for drawing in drawings]

            def heights(self):
                return 900.0, 250.0, 40.0

            def outline(self, drawing):
                return ARCH_PATH if drawing == 2 else []

            def line(self, characters):
                return characters

        found = comparing.engine_answers(Fake(), ours())
        self.assertEqual(len(asked), comparing.CHARACTERS)
        self.assertEqual(len(set(asked)), comparing.CHARACTERS)
        self.assertFalse(any(0xD800 <= c < 0xE000 for c in asked))
        self.assertEqual(found["characters"], {A: 1, 0x1F600: 3})
        self.assertEqual(found["widths"], {A: 100.0, B: 200.0, ACUTE: 400.0})
        self.assertEqual(found["outlines"], {A: [], B: [ARCH_RING], ACUTE: []})
        self.assertEqual(found["pairs"], {(A, B): (A, B), (B, A): (B, A)})


# ------------------------------------------------------------------- a whole run


class Run(unittest.TestCase):
    """The run on a made-up file, with a made-up engine and made-up answers."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.path, self.listed = Path(folder.name) / "made.ttf", Path(folder.name) / "texts"
        self.data = with_heights(small_font())
        self.path.write_bytes(self.data)
        self.listed.write_bytes(b"")
        self.font = reader.Font(self.data)
        lines = "".join(f"{line}\n" for line in printing.lines_of(self.font, []))
        self.events = []
        self.engine = self.fake()
        self.patch("Engine", lambda path, size: self.engine)
        self.patch("FONT", hashlib.sha256(self.data).hexdigest())
        self.patch("LINES", hashlib.sha256(lines.encode()).hexdigest())
        self.patch("our_answers", lambda font, texts: ours())
        self.patch("engine_answers", lambda engine, mine: theirs())

    def patch(self, name, value):
        change = mock.patch.object(comparing, name, value)
        change.start()
        self.addCleanup(change.stop)

    def fake(self, path=None, other_table=None, units=1000, blind=False):
        test = self

        class Fake:
            pieces = Counter({"the opened font": 2, "a copy of the same file": 3})
            head = b"\x01\x02"

            def line(self, characters):
                test.assertIn(characters, ours()["pairs"])
                same = blind or self.head == b"\x01\x02"
                return ([1, 2], [(0, 0), (521, 0)], 1021) if same else "another font"

            def path(self):
                test.events.append("asked")
                return str(path or test.path)

            def table(self, name):
                view = test.font.tables[name]
                data = view.take(0, len(view))
                return data[:-1] if name == other_table else data

            def units(self):
                return units

            def close(self):
                test.events.append("closed")

        return Fake()

    def run_it(self):
        said, complained = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(said), contextlib.redirect_stderr(complained):
            status = comparing.main([str(self.path), str(self.listed)])
        return status, said.getvalue(), complained.getvalue()

    def test_where_both_agree_the_status_is_0(self):
        status, said, complained = self.run_it()
        self.assertEqual((status, complained), (0, ""))
        self.assertIn(f"all {len(self.font.tables)} tables byte for byte", said)
        self.assertIn(
            "\npieces of text, by their font: 2 in the opened font, 3 in a copy of the same file\n",
            said,
        )
        self.assertEqual(said.count("\nas planned: "), 16)
        self.assertIn(
            "as planned: one byte of the table `head` changed, pairs, U+0041 U+0042: another font",
            said,
        )
        self.assertEqual(self.engine.head, b"\x01\x02")
        self.assertNotIn("NOT AS PLANNED", said)
        self.assertEqual(self.events, ["asked", "closed"])

    def test_a_difference_gives_1(self):
        self.patch("engine_answers", lambda engine, mine: theirs(widths={A: FIGURE}))
        status, said, complained = self.run_it()
        self.assertEqual((status, complained), (1, ""))
        self.assertIn("differs: widths: U+0041: ours 601\n", said)
        self.assertNotIn("7777", said)

    def test_another_file_is_never_opened(self):
        self.path.write_bytes(self.data + b"\0")
        status, said, complained = self.run_it()
        self.assertEqual((status, said, self.events), (2, "", []))
        self.assertIn("this runs for one file alone", complained)

    def test_a_file_on_which_the_readers_do_not_agree_is_never_opened(self):
        self.patch("LINES", "0" * 64)
        status, said, complained = self.run_it()
        self.assertEqual((status, said, self.events), (2, "", []))
        self.assertIn("on which both readers agree", complained)

    def test_another_font_of_the_engine_is_refused(self):
        for engine, words in (
            (self.fake(path=self.listed), "comes from another file"),
            (self.fake(other_table="hmtx"), "other bytes for hmtx"),
            (self.fake(units=2048), "another number of units"),
        ):
            self.engine, self.events = engine, []
            status, said, complained = self.run_it()
            self.assertEqual((status, said), (2, ""))
            self.assertIn(words, complained)
            self.assertEqual(self.events, ["asked", "closed"])

    def test_a_file_that_changes_meanwhile_is_refused(self):
        def change(engine, mine):
            self.path.write_bytes(self.data + b"\0")
            return theirs()

        self.patch("engine_answers", change)
        self.assertEqual(self.run_it()[:2], (2, ""))

    def test_an_engine_that_never_names_another_font_is_refused(self):
        self.engine = self.fake(blind=True)
        status, said, complained = self.run_it()
        self.assertEqual(status, 2)
        self.assertIn("NOT AS PLANNED: one byte of the table `head` changed", said)
        self.assertIn("a control isn't as planned", complained)

    def test_the_refusal_where_no_line_and_where_only_some_could_be_compared(self):
        """As in the run of 2026-12-24, whose widths and outlines were compared and no line."""
        for why in ("no font named", "another font", "another size"):
            for kinds in (["pairs", "accents", "texts"], ["accents", "texts"], ["texts"]):
                other = theirs(**{kind: dict.fromkeys(ours()[kind], why) for kind in kinds})
                self.patch("engine_answers", lambda engine, mine, other=other: other)
                status, said, complained = self.run_it()
                self.assertEqual(status, 2)
                words = f"nothing that says something was compared: {' '.join(kinds)}\n"
                self.assertIn(words, complained)
                self.assertIn(f"\nnot compared: texts: U+0041 U+0042 U+0041: {why}\n", said)
                self.assertRegex(said, rf"\ntexts: 0 compared, .*, 1 {why}\n")
                self.assertRegex(said, r"\nwidths: 3 compared, .*, none left out\n")

    def test_a_part_of_one_kind_is_named_and_counted_and_never_equal(self):
        self.patch("engine_answers", lambda engine, mine: theirs(pairs={(B, A): "another font"}))
        status, said, complained = self.run_it()
        self.assertEqual((status, complained), (0, ""))
        self.assertIn("\nnot compared: pairs: U+0042 U+0041: another font\n", said)
        self.assertIn(
            "\npairs: 1 compared, 1 of them changed by the font, 1 exactly equal, 0 differ, "
            "1 another font\n",
            said,
        )

    def test_a_control_that_is_not_caught_is_refused(self):
        with mock.patch.dict(comparing.APART, {"widths": lambda mine, other: 0}):
            status, said, complained = self.run_it()
        self.assertEqual(status, 2)
        self.assertIn("NOT AS PLANNED: a width 1 more, widths, U+0041: no difference", said)
        self.assertIn("a control isn't as planned", complained)

    def test_an_error_says_its_place_and_no_figure(self):
        def broken(engine, mine):
            raise ValueError(f"the width {FIGURE}")

        self.patch("engine_answers", broken)
        status, said, complained = self.run_it()
        self.assertEqual((status, said), (2, ""))
        self.assertIn("STOP: ValueError in broken, line ", complained)
        self.assertNotIn("7777", complained)
        self.assertEqual(self.events, ["asked", "closed"])


class Pieces(unittest.TestCase):
    """Which font a piece of a line is in, with made-up frameworks behind the real calls."""

    OPENED, COPY, ANOTHER, SMALLER = 10, 11, 12, 13  # fonts, as the engine would name them

    def engine(self, *pieces):
        """An engine whose next line has these pieces, each by the font that it names."""
        engine = calling.Engine.__new__(calling.Engine)
        engine.base, engine.text = mock.Mock(), mock.Mock()
        engine.font, engine.size, engine.head = self.OPENED, 1000.0, b"\x01\x02"
        engine.name_of_font, engine.attributes, engine.pieces = 1, 2, Counter()
        heads = {self.OPENED: engine.head, self.COPY: engine.head, self.SMALLER: engine.head}
        engine.table = lambda name, font: heads.get(font, b"\x01\x03") if name == "head" else None
        engine.text.CTFontGetSize = lambda font: 999.0 if font == self.SMALLER else 1000.0
        engine.base.CFEqual = lambda one, other: int(one == other)
        engine.base.CFArrayGetCount.return_value = len(pieces)
        engine.base.CFArrayGetValueAtIndex = lambda runs, number: number + 100
        engine.text.CTRunGetAttributes = lambda run: run
        engine.base.CFDictionaryGetValue = lambda attributes, name: pieces[attributes - 100]
        engine.text.CTRunGetGlyphCount.return_value = 1
        engine.text.CTLineGetTypographicBounds.return_value = 9.0

        def drawings(run, whole, numbers):
            numbers[0] = run

        def places(run, whole, points):
            points[0] = calling.Pair(run / 4, 0.5)

        engine.text.CTRunGetGlyphs, engine.text.CTRunGetPositions = drawings, places
        return engine

    def test_a_line_in_the_opened_font_or_a_copy_is_read(self):
        engine = self.engine(self.OPENED, self.COPY)
        self.assertEqual(engine.line((A, B)), ([100, 101], [(25.0, 0.5), (25.25, 0.5)], 9.0))
        self.assertEqual(engine.pieces, {"the opened font": 1, "a copy of the same file": 1})

    def test_each_other_font_is_named_by_its_reason(self):
        for font, why in (
            (None, "no font named"),
            (self.ANOTHER, "another font"),  # its `head` differs in one byte
            (self.SMALLER, "another size"),
        ):
            for pieces in ((font,), (self.OPENED, font), (font, self.OPENED)):
                engine = self.engine(*pieces)
                self.assertEqual(engine.line((A, B)), why)
                self.assertEqual(engine.pieces[why], 1)
                self.assertEqual(sum(engine.pieces.values()), len(pieces))


class Loading(unittest.TestCase):
    def test_an_engine_loads_the_three_frameworks_that_are_named_and_nothing_before(self):
        loaded = []

        class Stop(Exception):
            pass

        class Library:
            def __init__(self, path):
                loaded.append(path)

            def __getattr__(self, name):
                if name == "CFURLCreateFromFileSystemRepresentation" and len(loaded) == 3:
                    raise Stop
                return mock.Mock()

        self.assertEqual(list(calling.CALLS), ["CoreFoundation", "CoreText", "CoreGraphics"])
        with mock.patch.object(calling.ctypes, "CDLL", Library), self.assertRaises(Stop):
            calling.Engine("/nowhere", 1000)
        folder = "/System/Library/Frameworks"
        self.assertEqual(loaded, [f"{folder}/{one}.framework/{one}" for one in calling.CALLS])


if __name__ == "__main__":
    unittest.main()
