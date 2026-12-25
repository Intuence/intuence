#!/usr/bin/env python3
"""Our readers' answers for the release's font, held against the Mac's own engine.

For TASKS item 447, by its note in ADR-0024, under "Tests". It runs for one file
alone, by its SHA-256, and only once both readers gave the same lines for it.

    python3 -I engine_compare.py <font file> <list of texts>

It never prints a figure of the engine: only the place, our own figure, and
that the two differ. A difference is a question, which the format's pages and
the file's bytes settle. It's never a reason by itself to change a reader.

The status is 0 if everything that was compared agrees, 1 if something
differs, and 2 if the run can't be counted.

It is started by hand alone: by no CI job, no gate and no cargo step. Nothing
ships it, and what it prints stays out of the repository. Whoever changes one of
the two readers doesn't open the other one: see the beginning of READINGS.md.
"""

import hashlib
import math
import os.path
import platform
import sys
import traceback
import unicodedata
from fractions import Fraction
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import font_lines as printing  # noqa: E402
import font_reader as reader  # noqa: E402
from engine_calls import Engine, EngineError  # noqa: E402  (loading it calls nothing)

FONT = "f3961a9cde016d41a4879aecda1474d3a36d6bf54fa0e4643de029cc2248b0e8"
LINES = "eb9ced1a91bc13649b7703fdebb8227c142ce355d1aa74c6fce7fece8a591bde"  # both readers' output
LIMIT = Fraction(1, 100)  # of a unit: further apart is a difference
CHARACTERS = 0x110000 - 0x800  # all of Unicode, without the surrogates
TO, LINE, CURVE, LONGER_CURVE, END = range(5)  # the elements of a path
FAR = math.inf


class Refused(Exception):
    """The run can't be counted."""


# ------------------------------------------------------------------ our answers


def in_a_line(character):
    """Whether a line of text only draws it: not a control or a format character."""
    return unicodedata.category(chr(character)) not in ("Cc", "Cf")


def ring_of(line, shift):
    """A closed line's points. Halfway between two neighbours off the line, one lies on it."""
    ring = []
    for at, (x, y, on) in enumerate(line):
        ring.append((x + shift, y, on))
        next_x, next_y, next_on = line[(at + 1) % len(line)]
        if not on and not next_on:
            ring.append((Fraction(x + next_x) / 2 + shift, Fraction(y + next_y) / 2, True))
    return plain(ring)


def rings_of(font, drawing):
    lines = font.outlines.lines[drawing]
    if not lines:
        return []
    shift = font.edges[drawing] - font.outlines.box(drawing)[0]
    return [ring_of(line, shift) for line in lines]


def our_answers(font, texts):
    placing = printing.Placing(font)
    letters = [c for c, _ in printing.asked(font, printing.LETTERS) if in_a_line(c)]
    accents = [c for c, _ in printing.asked(font, printing.ACCENTS) if in_a_line(c)]

    def lines(asked):
        """Drawings, places, width, and whether the font changes anything in that text."""
        found = {}
        for characters in asked:
            drawings = placing.drawings(characters)
            places, width = placing.place(characters)
            widths = [font.widths[drawing] for drawing in drawings]
            by_width_alone = [(sum(widths[:at]), 0) for at in range(len(widths))]
            changed = (places, width) != (by_width_alone, sum(widths))
            found[characters] = drawings, places, width, changed
        return found

    return {
        "heights": {"font": printing.heights(font)},
        "characters": dict(font.characters),
        "widths": {c: font.widths[drawing] for c, drawing in font.characters.items()},
        "outlines": {c: rings_of(font, drawing) for c, drawing in font.characters.items()},
        "pairs": lines((a, b) for a in letters for b in letters),
        "accents": lines((a, b) for a in letters for b in accents),
        "texts": lines(texts),
    }


# ----------------------------------------------------------- the engine's answers


def rings_of_path(elements):
    """The same rings from the engine's path, or None if it has another form."""
    rings, ring = [], None
    for kind, points in elements:
        if kind == TO:
            ring = [(*points[0], True)]
            rings.append(ring)
        elif kind == END:
            ring = None
        elif ring is None or kind not in (LINE, CURVE):
            return None
        elif kind == LINE:
            ring.append((*points[0], True))
        else:
            ring += [(*points[0], False), (*points[1], True)]
    return [plain(one) for one in rings]


def engine_answers(engine, ours):
    """What the engine says to the same questions. It stays in this process's memory."""
    characters = {}
    for first in range(0, 0x110000, 0x1000):
        block = [c for c in range(first, first + 0x1000) if not 0xD800 <= c < 0xE000]
        if block:
            found = zip(block, engine.drawings(block))
            characters.update((c, drawing) for c, drawing in found if drawing != 0)
    asked = list(ours["characters"].items())
    widths = engine.widths([drawing for _, drawing in asked])
    return {
        "heights": {"font": engine.heights()},
        "characters": characters,
        "widths": {c: width for (c, _), width in zip(asked, widths)},
        "outlines": {c: rings_of_path(engine.outline(drawing)) for c, drawing in asked},
        **{
            kind: {characters: engine.line(characters) for characters in ours[kind]}
            for kind in ("pairs", "accents", "texts")
        },
    }


def tables_that_differ(ours, engine):
    """The tables, by name, that aren't the same bytes for the engine as in our file."""
    return [name for name, data in ours.items() if engine.get(name) != data]


# ------------------------------------------------------------------- how far apart


def gap(mine, other):
    apart = abs(mine - other)
    return apart if apart == apart else FAR  # a "not a number" isn't equal to anything


def same_spot(one, other):
    return one[2] and other[2] and all(gap(one[n], other[n]) <= LIMIT for n in (0, 1))


def plain(ring):
    """Without a point on the line that repeats the one before it, since that draws nothing."""
    kept = []
    for point in ring:
        if not (kept and same_spot(kept[-1], point)):
            kept.append(point)
    while len(kept) > 1 and same_spot(kept[0], kept[-1]):
        kept.pop()
    return kept


def apart_numbers(mine, other):
    if len(mine) != len(other):
        return FAR
    return max((gap(a, b) for a, b in zip(mine, other)), default=0)


def apart_ring(mine, other):
    """A ring may begin at any of its points, but it has to go the same way round."""
    if len(mine) != len(other):
        return FAR
    nearest = FAR
    for turn in range(len(other)):
        furthest = 0
        for at, (x, y, on) in enumerate(mine):
            to_x, to_y, to_on = other[(at + turn) % len(other)]
            furthest = max(furthest, gap(x, to_x), gap(y, to_y)) if on == to_on else FAR
            if furthest > LIMIT:
                break
        else:
            nearest = min(nearest, furthest)
    return nearest


def apart_outline(mine, other):
    if other is None:
        return "another form"
    if len(mine) != len(other):
        return FAR
    return max((apart_ring(a, b) for a, b in zip(mine, other)), default=0)


def apart_line(mine, other):
    """How far two lines of text are apart, or why they can't be compared."""
    if isinstance(other, str):
        return other
    if list(mine[0]) != list(other[0]):
        return "other drawings"
    return apart_numbers(flat(mine), flat(other))


def flat(line):
    return [number for place in line[1] for number in place] + [line[2]]


APART = {
    "heights": apart_numbers,
    "characters": lambda mine, other: 0 if mine == other else FAR,
    "widths": gap,
    "outlines": apart_outline,
    "pairs": apart_line,
    "accents": apart_line,
    "texts": apart_line,
}


SAYS_SOMETHING = {  # an empty outline and two letters by their widths alone say little
    "heights": lambda mine: True,
    "characters": lambda mine: mine is not None,
    "widths": lambda mine: mine != 0,
    "outlines": lambda mine: bool(mine),
    "pairs": lambda mine: mine[3],
    "accents": lambda mine: mine[3],
    "texts": lambda mine: mine[3],
}


class Tally:
    """What came out for one kind."""

    def __init__(self, kind, mine, others):
        self.compared = self.exact = self.telling = 0
        self.differ, self.left = [], {}
        for place in mine | others if kind == "characters" else mine:
            apart = APART[kind](mine.get(place), others.get(place))
            if isinstance(apart, str):
                self.left.setdefault(apart, []).append(place)
                continue
            self.compared += 1
            self.telling += SAYS_SOMETHING[kind](mine.get(place))
            self.exact += apart == 0
            if apart > LIMIT:
                self.differ.append(place)
        if kind == "characters":  # and those that have no drawing on either side
            neither = CHARACTERS - self.compared
            self.compared, self.exact = CHARACTERS, self.exact + neither

    def equal(self, mine):
        """The places that agree."""
        other = set(self.differ).union(*self.left.values())
        return [place for place in mine if place not in other]


# ---------------------------------------------------------------------- in words


def name(place):
    if isinstance(place, str):
        return place
    return printing.names(place) if isinstance(place, tuple) else printing.name(place)


def what_differs(kind, mine, other):
    """Where the two part, with our own figures alone."""
    if kind == "heights":
        parts = zip(("above", "below", "gap"), mine, other)
        return ", ".join(f"{what} (ours {a})" for what, a, b in parts if gap(a, b) > LIMIT)
    if kind == "characters":
        return f"ours has {'no' if mine is None else 'another'} drawing"
    if kind == "widths":
        return f"ours {mine}"
    if kind == "outlines":
        if len(mine) != len(other):
            return "the number of closed lines"
        far = [n for n, (a, b) in enumerate(zip(mine, other), 1) if apart_ring(a, b) > LIMIT]
        return f"closed line {', '.join(str(n) for n in far)} of {len(mine)}"
    parts = []
    for at, ((x, y), (to_x, to_y)) in enumerate(zip(mine[1], other[1]), 1):
        if gap(x, to_x) > LIMIT:
            parts.append(f"character {at} across (ours {x})")
        if gap(y, to_y) > LIMIT:
            parts.append(f"character {at} up (ours {y})")
    if gap(mine[2], other[2]) > LIMIT:
        parts.append(f"the whole width (ours {mine[2]})")
    return ", ".join(parts)


TELLING = {
    "heights": "a line's heights",
    "characters": "with a drawing",
    "widths": "not 0",
    "outlines": "not empty",
    "pairs": "changed by the font",
    "accents": "changed by the font",
    "texts": "changed by the font",
}


def report(tallies, ours, theirs):
    for kind, tally in tallies.items():
        for place in tally.differ:
            words = what_differs(kind, ours[kind].get(place), theirs[kind].get(place))
            yield f"differs: {kind}: {name(place)}: {words}"
        for why, places in tally.left.items():
            for place in places:
                yield f"not compared: {kind}: {name(place)}: {why}"
    for kind, tally in tallies.items():
        left = "".join(f", {len(places)} {why}" for why, places in tally.left.items())
        yield (
            f"{kind}: {tally.compared} compared, {tally.telling} of them {TELLING[kind]}, "
            f"{tally.exact} exactly equal, {len(tally.differ)} differ{left or ', none left out'}"
        )


# --------------------------------------------------------------- faults in our side


def moved(line, at, right=0, up=0, wider=0):
    drawings, places, width, changed = line
    places = list(places)
    places[at] = places[at][0] + right, places[at][1] + up
    return drawings, places, width + wider, changed


def first_point(rings, right=0, turned=False):
    """The outline with the first point of its first closed line changed."""
    (x, y, on), *others = rings[0]
    return [[(x + right, y, on != turned), *others], *rings[1:]]


def other_way(rings):
    return [rings[0][::-1], *rings[1:]]


def begun_later(rings):
    return [[*rings[0][1:], rings[0][0]], *rings[1:]]


def has_three(rings):
    return bool(rings) and len(rings[0]) >= 3


def is_moved(line):
    """Whether the font moves this accent up or down."""
    return line[1][1][1] != 0


def is_changed(line):
    """Whether the font changes this pair's distance."""
    return line[3]


FAULTS = (  # what is done, the kind, which places will do, the change, whether it has to be seen
    ("a height 1 more", "heights", None, lambda v: (v[0] + 1, *v[1:]), True),
    ("another drawing", "characters", None, lambda v: v + 1, True),
    ("a character left out", "characters", None, lambda v: None, True),
    ("a width 1 more", "widths", None, lambda v: v + 1, True),
    ("a point 1 to the right", "outlines", has_three, lambda v: first_point(v, right=1), True),
    ("a point's kind changed", "outlines", has_three, lambda v: first_point(v, turned=True), True),
    ("a closed line left out", "outlines", has_three, lambda v: v[1:], True),
    ("a closed line the other way round", "outlines", has_three, other_way, True),
    ("a closed line begun one point later", "outlines", has_three, begun_later, False),
    ("a second letter 1 on", "pairs", is_changed, lambda v: moved(v, 1, right=1, wider=1), True),
    ("a pair 1 wider", "pairs", is_changed, lambda v: moved(v, 1, wider=1), True),
    ("an accent 1 to the right", "accents", is_moved, lambda v: moved(v, 1, right=1), True),
    ("an accent 1 higher", "accents", is_moved, lambda v: moved(v, 1, up=1), True),
    ("a text 1 wider", "texts", None, lambda v: moved(v, 1, wider=1), True),
)


def controls(tallies, ours, theirs):
    """(as planned, in words) for each fault: exactly its own place has to be new."""
    for what, kind, wanted, change, seen in FAULTS:
        mine, tally = ours[kind], tallies[kind]
        fits = [p for p in mine if wanted is None or wanted(mine[p])]
        agree = set(tally.equal(mine))
        place = next((p for p in fits if p in agree), None)
        if place is None:  # a kind of which every place differs already isn't compared blindly
            differ = any(p in fits for p in tally.differ)
            yield differ, f"{what}: no place agrees, so it can't be planted"
            continue
        again = Tally(kind, mine | {place: change(mine[place])}, theirs[kind])
        new = set(again.differ) ^ set(tally.differ)
        good = new == ({place} if seen else set()) and again.left == tally.left
        yield good, f"{what}, {kind}, {name(place)}: {'differs' if new else 'no difference'}"
    empty = next(c for c in range(0x110000) if c not in ours["characters"] | theirs["characters"])
    again = Tally("characters", ours["characters"] | {empty: 1}, theirs["characters"])
    good = set(again.differ) ^ set(tallies["characters"].differ) == {empty}
    seen = "differs" if good else "not seen"
    yield good, f"a character too many, characters, {name(empty)}: {seen}"


def another_font_is_named(engine, pairs):
    """The last fault: with one byte of `head` changed on our side, a piece is in another font."""
    what = "one byte of the table `head` changed"
    place = next((p for p, line in pairs.items() if not isinstance(line, str)), None)
    if place is None:
        return False, f"{what}: no pair was in our font, so it can't be planted"
    kept, changed = engine.head, bytearray(engine.head)
    changed[len(changed) // 2] ^= 1
    engine.head = bytes(changed)
    found = engine.line(place)
    engine.head = kept
    good = found == "another font"
    return good, f"{what}, pairs, {name(place)}: {'another font' if good else 'not seen'}"


# --------------------------------------------------------------------------- the run


def read_file(path, wanted):
    data = Path(path).read_bytes()
    found = hashlib.sha256(data).hexdigest()
    if found != wanted:
        raise Refused(f"the font's SHA-256 is {found}, and this runs for one file alone")
    return data


def both_readers_agree(font, texts):
    """This reader's lines have to be the ones that the first reader gave too."""
    lines = "".join(f"{line}\n" for line in printing.lines_of(font, texts))
    if hashlib.sha256(lines.encode("ascii")).hexdigest() != LINES:
        raise Refused("these aren't the lines on which both readers agree")


def is_this_file(engine, path, font):
    """The engine has to have this very file, and not a font of the same name."""
    where = engine.path()
    if where is None or os.path.realpath(where) != os.path.realpath(path):
        raise Refused("the engine's font comes from another file")
    ours = {table: view.take(0, len(view)) for table, view in font.tables.items()}
    theirs = {table: engine.table(table) for table in ours}
    apart = tables_that_differ(ours, theirs)
    if apart:
        raise Refused(f"the engine has other bytes for {' '.join(apart)}")
    if engine.units() != font.units:
        raise Refused("the engine has another number of units")
    changed = bytearray(ours["glyf"])
    changed[len(changed) // 2] ^= 1
    if tables_that_differ(ours | {"glyf": bytes(changed)}, theirs) != ["glyf"]:
        raise Refused("one changed byte of a table wasn't seen")
    return len(ours)


def run(path, listed, say):
    data = read_file(path, FONT)
    font, texts = reader.Font(data), printing.texts_of(Path(listed).read_bytes())
    both_readers_agree(font, texts)
    ours = our_answers(font, texts)
    engine = Engine(path, font.units)
    try:
        tables = is_this_file(engine, path, font)
        theirs = engine_answers(engine, ours)
        pieces = ", ".join(f"{count} in {what}" for what, count in engine.pieces.items())
        last = another_font_is_named(engine, theirs["pairs"])
    finally:
        engine.close()
    read_file(path, FONT)
    say(f"macOS {platform.mac_ver()[0]}, Python {platform.python_version()}")
    say(f"the engine has this very file: its path, and all {tables} tables byte for byte")
    say(f"pieces of text, by their font: {pieces or 'none'}")
    tallies = {kind: Tally(kind, ours[kind], theirs[kind]) for kind in APART}
    for line in report(tallies, ours, theirs):
        say(line)
    results = [*controls(tallies, ours, theirs), last]
    for good, words in results:
        say(f"{'as planned' if good else 'NOT AS PLANNED'}: {words}")
    silent = [kind for kind, tally in tallies.items() if tally.telling == 0]
    if silent:
        raise Refused(f"nothing that says something was compared: {' '.join(silent)}")
    if not all(good for good, _ in results):
        raise Refused("a control isn't as planned")
    return 1 if any(tally.differ for tally in tallies.values()) else 0


def main(arguments):
    if len(arguments) != 2:
        print("usage: engine_compare.py <font file> <list of texts>", file=sys.stderr)
        return 2
    try:
        return run(*arguments, print)
    except (OSError, Refused, EngineError, reader.FontError) as error:
        print(f"STOP: {error}", file=sys.stderr)
    except Exception as error:  # by its kind and place alone, since its words may hold a figure
        last = traceback.extract_tb(error.__traceback__)[-1]
        print(f"STOP: {type(error).__name__} in {last.name}, line {last.lineno}", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
