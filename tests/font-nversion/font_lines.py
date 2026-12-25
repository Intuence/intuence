#!/usr/bin/env python3
"""What the second font reader read, in the lines that both readers print.

For TASKS item 447. The form is LINE-FORMAT.md. Numbers in brackets are readings
in READINGS.md.

    python3 -I font_lines.py <font file> <its SHA-256> [<list of texts>]

The lines go to the standard output, and notes about them to the standard
error. If anything stops the reader, no line is printed, and the status is 1.

It is started by hand alone: by no CI job, no gate and no cargo step. Nothing
ships it. Whoever changes it doesn't open the first reader, and whoever changes
that one doesn't open this file: see the beginning of READINGS.md.
"""

import hashlib
import math
import re
import sys
from fractions import Fraction
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import font_reader as reader  # noqa: E402

SYSTEM = ("latn", "default")
LETTERS = range(0x0000, 0x0180)
ACCENTS = range(0x0300, 0x0370)
CHARACTER = re.compile(r"U\+([0-9A-F]{4}|[1-9A-F][0-9A-F]{4}|10[0-9A-F]{4})")


def name(character):
    return f"U+{character:04X}"


def names(characters):
    return " ".join(name(character) for character in characters)


def whole(value):
    """To the nearest whole unit, and from halfway to the larger number."""
    return math.floor(value + Fraction(1, 2))


def kept(width, change):
    """A character keeps at least half of its own width, rounded up."""
    return max(width + change, (width + 1) // 2)


# -------------------------------------------------------- a line of characters


class Placing:
    """Where the characters of a text stand, by the rules that are used."""

    def __init__(self, font):
        self.font = font
        if font.positions and SYSTEM not in font.positions.systems:
            raise reader.FontError(f"GPOS: no rules for {'/'.join(SYSTEM)}")
        _, pairs = font.pair_rules(SYSTEM)
        if not isinstance(pairs, reader.PairRules):
            raise reader.FontError("kern: the older table isn't read for whole texts")
        self.pairs = pairs.lookups
        numbers = set()
        for feature in ("mark", "mkmk"):
            numbers.update(font.accent_rules(SYSTEM, feature)[0])
        lookups = [font.positions.lookups[number] for number in sorted(numbers)]
        self.accents = [lookup for lookup in lookups if lookup.kind in (4, 6)]

    def drawings(self, characters):
        """The characters' drawings, or None if one of them has none."""
        found = [self.font.characters.get(character) for character in characters]
        return None if None in found else found

    def changes(self, glyphs):
        """By how much the font changes the distance after each drawing."""
        total = [0] * len(glyphs)
        for lookup in self.pairs:  # one lookup over the whole text, then the next [43]
            at = 0
            while at < len(glyphs):
                second = at + 1
                while second < len(glyphs) and lookup.skips(glyphs[second]):  # [34]
                    second += 1
                if second == len(glyphs):
                    break
                for table in lookup.tables:
                    values = table.ask(glyphs[at], glyphs[second])
                    if values is not None:
                        total[at] += values[0].get("xAdvance", 0)
                        total[second] += values[1].get("xAdvance", 0)
                        at = second + 1 if table.moves_second else second  # [44]
                        break
                else:
                    at += 1
        return total

    def holds(self, characters, glyphs):
        """Accent -> what it hangs on, its move from there, and which lookup."""
        found = {}
        for step, lookup in enumerate(self.accents):
            for at, glyph in enumerate(glyphs):
                if characters[at] not in ACCENTS:
                    continue
                before = self.carrier(lookup, characters, glyphs, at)
                if before is None:
                    continue
                for table in lookup.tables:
                    move = table.ask(glyphs[before], glyph)
                    if move is not None and move != "no point":  # [40]
                        found[at] = before, move, step  # [41, 47]
                        break
        return found

    def carrier(self, lookup, characters, glyphs, at):
        for before in range(at - 1, -1, -1):
            if lookup.skips(glyphs[before]):  # [34, 46]
                continue
            if lookup.kind == 4 and characters[before] in ACCENTS:  # [45]
                continue
            return before
        return None

    def place(self, characters):
        """The place of each character's drawing, and the width of the text."""
        glyphs = self.drawings(characters)
        if glyphs is None:
            return None
        changes, holds = self.changes(glyphs), self.holds(characters, glyphs)
        places, pen = [], 0
        for at, glyph in enumerate(glyphs):
            if at in holds:
                before, (right, up), _ = holds[at]
                places.append((places[before][0] + right, places[before][1] + up))  # [48, 49]
            else:
                places.append((pen, 0))
            pen += kept(self.font.widths[glyph], changes[at])  # [50, 51]
        return places, pen


# ------------------------------------------------------------------- the lines


def heights(font):
    """How far a line reaches above and below, and the gap [52]."""
    if "OS/2" not in font.tables:
        raise reader.FontError("file: no table 'OS/2'")
    table = font.tables["OS/2"]
    return table.i16(68), -table.i16(70), table.i16(72)


def points_of(font, glyph):
    lines = font.outlines.lines[glyph]
    if not lines:
        return "none"
    shift = font.edges[glyph] - font.outlines.box(glyph)[0]  # [10]
    parts = []
    for line in lines:
        words = []
        for x, y, on in line:
            word = f"{whole(x + shift)},{whole(y)}"
            words.append(word if on else f"({word})")
        parts.append(" ".join(words))
    return " / ".join(parts)


def asked(font, characters):
    """Those of the characters that have a drawing, with it."""
    return [(c, font.characters[c]) for c in characters if c in font.characters]


def pair_line(font, placing, first, second):
    """The line for two characters, or None if nothing changes."""
    changes = placing.changes([first[1], second[1]])
    after = []
    for (_, glyph), change in zip((first, second), changes):
        width = font.widths[glyph]
        after.append(kept(width, change) - width)
    if after == [0, 0]:
        return None
    return f"pair {name(first[0])} {name(second[0])} {after[0]} {after[1]}"


def accent_line(font, placing, first, accent):
    """The line for a character and an accent, or None if it isn't moved."""
    places, _ = placing.place((first[0], accent[0]))
    change = placing.changes([first[1], accent[1]])[0]
    own = kept(font.widths[first[1]], change)
    right, up = places[1][0] - own, places[1][1]
    if (right, up) == (0, 0):
        return None
    return f"accent {name(first[0])} {name(accent[0])} {right} {up}"


def text_line(placing, characters):
    found = placing.place(characters)
    if found is None:
        return f"text {names(characters)} / wrong"
    places, width = found
    return f"text {names(characters)} / {' '.join(f'{x},{y}' for x, y in places)} / {width}"


def lines_of(font, texts):
    """Every line, in the order of the format."""
    placing = Placing(font)
    everything = sorted(font.characters.items())
    letters, accents = asked(font, LETTERS), asked(font, ACCENTS)
    lines = [f"font {font.units} {' '.join(str(one) for one in heights(font))}"]
    lines += [f"width {name(c)} {font.widths[glyph]}" for c, glyph in everything]
    lines += [f"points {name(c)} {points_of(font, glyph)}" for c, glyph in everything]
    pairs = (pair_line(font, placing, a, b) for a in letters for b in letters)
    lines += [line for line in pairs if line is not None]
    marks = (accent_line(font, placing, a, b) for a in letters for b in accents)
    lines += [line for line in marks if line is not None]
    lines += [text_line(placing, characters) for characters in texts]
    return lines


# ------------------------------------------------------------- the list of texts


def texts_of(data):
    """The texts of a list, each as its characters."""
    if data and not data.endswith(b"\n"):
        raise reader.FontError("texts: the last line has no end")
    texts = []
    for number, line in enumerate(data.decode("latin-1").split("\n")[:-1], 1):
        found = [CHARACTER.fullmatch(word) for word in line.split(" ")]
        if not all(found):
            raise reader.FontError(f"texts: line {number} isn't a text")
        texts.append(tuple(int(one.group(1), 16) for one in found))
    return texts


# ------------------------------------------------------------------- the notes


def notes_on_file(font):
    checks = reader.own_checks(font)
    wrong = [what for what, mine, given in checks if mine != given]
    yield f"the file's own numbers: {len(checks)} compared, {len(wrong)} differ {wrong[:10]}"
    yield from (f"  {note}" for note in font.lists)
    table, hhea = font.tables["OS/2"], font.tables["hhea"]
    typo = table.i16(68), table.i16(70), table.i16(72)
    yield f"[52] the font asks for these heights by its flag: {bool(table.u16(62) & 0x0080)}"
    yield f"[52] the same in hhea: {typo == tuple(hhea.i16(at) for at in (4, 6, 8))}"
    yield f"[52] the same in usWin: {typo == (table.u16(74), -table.u16(76), 0)}"
    ends = min(font.characters), min(max(font.characters), 0xFFFF)
    yield f"[52] first and last character as in cmap: {(table.u16(64), table.u16(66)) == ends}"


def notes_on_characters(font, placing):
    kinds, known = font.skipping.kinds, asked(font, LETTERS)
    marks = asked(font, ACCENTS)
    letters = [name(c) for c, glyph in known if kinds.get(glyph) == 3]
    others = [name(c) for c, glyph in marks if kinds.get(glyph) != 3]
    yield f"characters asked: {len(known)} on the left, {len(marks)} accents"
    yield f"[45] left ones that the font calls accents: {len(letters)} {letters}"
    yield f"[45] accents that the font calls something else: {len(others)} {others}"
    wide = [name(c) for c, glyph in marks if font.widths[glyph] != 0]
    yield f"[50] accents with a width of their own: {len(wide)} {wide}"
    empty = [name(c) for c, glyph in known if font.widths[glyph] == 0]
    yield f"[50] left ones without a width: {len(empty)} {empty}"
    over = {
        name(c)
        for c, glyph in marks
        for lookup in placing.accents
        if lookup.skips(glyph) and any(glyph in table.marks for table in lookup.tables)
    }
    yield f"[46] accents that a lookup moves and passes over as well: {len(over)} {sorted(over)}"
    places = reader.accent_places(placing.accents)
    apart = sum(
        placing.holds((a, b), (one, two)).get(1, (0, None))[1] != places.get((one, two))
        for a, one in known
        for b, two in marks
    )
    yield f"accents where this reader's two ways differ: {apart} of {len(known) * len(marks)}"


def notes_on_half(font, placing):
    """For how many pairs the project's own rule changes the figure [51]."""
    known, short, first = asked(font, LETTERS), [], []
    rules, apart = font.pair_rules(SYSTEM)[1], 0
    for a, one in known:
        for b, two in known:
            changes = placing.changes([one, two])
            apart += changes[0] != rules.distance(one, two)
            for glyph, change in zip((one, two), changes):
                if kept(font.widths[glyph], change) != font.widths[glyph] + change:
                    short.append(f"{name(a)} {name(b)}")
                    break
            if changes[1] != 0:
                first.append(f"{name(a)} {name(b)}")
    yield f"[51] pairs that the half rule changes: {len(short)} of {len(known) ** 2} {short[:20]}"
    yield f"[44] pairs that change the distance after the right one: {len(first)} {first[:20]}"
    yield f"pairs where this reader's two ways differ: {apart} of {len(known) ** 2}"
    glyphs = sorted(set(font.characters.values()))
    everywhere = rules.all_distances(glyphs)
    many = sum(
        kept(font.widths[a], change) != font.widths[a] + change
        for (a, _), change in everywhere.items()
    )
    yield f"[51] in the whole font: {many} of {len(everywhere)} pairs with a distance"


def notes_on_texts(font, placing, texts):
    for number, characters in enumerate(texts, 1):
        glyphs = placing.drawings(characters)
        if glyphs is None:
            yield f"text {number}, {names(characters)}: a character has no drawing"
            continue
        changes, holds = placing.changes(glyphs), placing.holds(characters, glyphs)
        on = [str(holds[at][0] + 1) if at in holds else "-" for at in range(len(glyphs))]
        half = [
            at + 1
            for at, glyph in enumerate(glyphs)
            if kept(font.widths[glyph], changes[at]) != font.widths[glyph] + changes[at]
        ]
        late = [
            at + 1
            for at, (before, _, step) in holds.items()
            if before in holds and holds[before][2] > step
        ]
        yield (
            f"text {number}, {names(characters)}: changes {changes}, hangs on {' '.join(on)}, "
            f"[51] half rule at {half}, [49] carrier moved later at {late}"
        )


def notes_of(font, texts):
    placing = Placing(font)
    yield from notes_on_file(font)
    yield from notes_on_characters(font, placing)
    yield from notes_on_half(font, placing)
    yield from notes_on_texts(font, placing, texts)


def main(arguments):
    if len(arguments) not in (2, 3):
        print("usage: font_lines.py <font file> <its SHA-256> [<list of texts>]", file=sys.stderr)
        return 2
    try:
        data = Path(arguments[0]).read_bytes()
        found = hashlib.sha256(data).hexdigest()
        if found != arguments[1]:
            raise reader.FontError(f"file: its SHA-256 is {found}, and not the one asked for")
        texts = texts_of(Path(arguments[2]).read_bytes()) if len(arguments) == 3 else []
        font = reader.Font(data)
        lines, notes = lines_of(font, texts), list(notes_of(font, texts))
    except (OSError, ValueError, LookupError, reader.FontError) as error:
        print(f"STOP: {error}", file=sys.stderr)
        return 1
    sys.stdout.write("".join(f"{line}\n" for line in lines))
    for note in notes:
        print(note, file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
