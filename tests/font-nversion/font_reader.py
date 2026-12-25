#!/usr/bin/env python3
"""The second reader of Noto Sans Regular (TASKS item 447).

It reads the font file by the readings in READINGS.md, whose numbers stand in
brackets below. When it was written, its author had seen neither the first
reader (`intuence-font`) nor the format of that reader's output.

    python3 -I font_reader.py <font file> <its SHA-256>

It reads one known file. It is not a hardened reader: whatever the readings do
not allow stops it, with the table and the place.

It is started by hand alone: by no CI job, no gate and no cargo step. Nothing
ships it. Whoever changes it doesn't open the first reader, and whoever changes
that one doesn't open this file: see the beginning of READINGS.md.
"""

import hashlib
import sys
from fractions import Fraction


class FontError(Exception):
    """The file holds something that the readings do not allow."""


# ---------------------------------------------------------------- the bytes


class View:
    """A part of the file. Each read is held against the part's end [5]."""

    def __init__(self, data, start, end, name):
        if not 0 <= start <= end <= len(data):
            raise FontError(f"{name}: {start} to {end} lies outside the file")
        self.data, self.start, self.end, self.name = data, start, end, name

    def __len__(self):
        return self.end - self.start

    def take(self, at, size):
        if at < 0 or self.start + at + size > self.end:
            raise FontError(f"{self.name}: bytes {at} to {at + size} lie outside")
        return self.data[self.start + at : self.start + at + size]

    def number(self, at, size, signed):
        return int.from_bytes(self.take(at, size), "big", signed=signed)  # [1]

    def u8(self, at):
        return self.number(at, 1, False)

    def i8(self, at):
        return self.number(at, 1, True)

    def u16(self, at):
        return self.number(at, 2, False)

    def i16(self, at):
        return self.number(at, 2, True)

    def u32(self, at):
        return self.number(at, 4, False)

    def tag(self, at):
        return self.take(at, 4).decode("ascii")

    def size(self, at):
        """A size with 14 bits after the point [23]."""
        return Fraction(self.i16(at), 1 << 14)

    def at(self, offset, name):
        """The part from `offset` to this part's end."""
        return View(self.data, self.start + offset, self.end, f"{self.name}/{name}")

    def part(self, first, last, name):
        if self.start + last > self.end:
            raise FontError(f"{self.name}/{name}: {first} to {last} lies outside")
        return View(self.data, self.start + first, self.start + last, f"{self.name}/{name}")


# ----------------------------------------------------------------- the file


def tables_of(data):
    """The file's tables by name, and the checksum that it gives for each [2, 3]."""
    whole = View(data, 0, len(data), "file")
    if whole.u32(0) != 0x00010000:
        raise FontError("file: not a font with outlines of the kind in 'glyf'")
    tables, sums = {}, {}
    for number in range(whole.u16(4)):
        record = 12 + 16 * number
        name = whole.tag(record)
        if name in tables:
            raise FontError(f"file: two tables are named {name!r}")
        first, length = whole.u32(record + 8), whole.u32(record + 12)
        tables[name] = View(data, first, first + length, name)
        sums[name] = whole.u32(record + 4)
    return tables, sums


def checksum(data, zero_at=None):
    """The sum of the 32-bit numbers, filled up with zeros [4]."""
    if zero_at is not None:
        data = data[:zero_at] + bytes(4) + data[zero_at + 4 :]
    data += bytes(-len(data) % 4)
    numbers = (int.from_bytes(data[at : at + 4], "big") for at in range(0, len(data), 4))
    return sum(numbers) % (1 << 32)


# ------------------------------------------------------------------- widths


def widths_of(tables, count):
    """The width and the left edge of every drawing [6 to 8]."""
    full = tables["hhea"].u16(34)
    if not 0 < full <= count:
        raise FontError(f"hhea: {full} full widths for {count} drawings")
    table = tables["hmtx"]
    widths, edges = [], []
    for glyph in range(count):
        entry = min(glyph, full - 1)
        widths.append(table.u16(4 * entry))
        if glyph < full:
            edges.append(table.i16(4 * glyph + 2))
        else:
            edges.append(table.i16(4 * full + 2 * (glyph - full)))
    return widths, edges


# --------------------------------------------------------------- characters


def characters_format_4(table):
    """Segments for the first 65,536 characters [14]."""
    table = table.part(0, table.u16(2), "4")
    segments = table.u16(6) // 2
    ends = [table.u16(14 + 2 * n) for n in range(segments)]
    starts_at = 14 + 2 * segments + 2
    starts = [table.u16(starts_at + 2 * n) for n in range(segments)]
    deltas_at = starts_at + 2 * segments
    distances_at = deltas_at + 2 * segments
    if not ends or ends[-1] != 0xFFFF or ends != sorted(set(ends)):
        raise FontError(f"{table.name}: the segments are not in order")
    found = {}
    segment = 0
    for character in range(0x10000):
        while ends[segment] < character:
            segment += 1
        if starts[segment] > character:
            continue
        delta = table.u16(deltas_at + 2 * segment)
        distance = table.u16(distances_at + 2 * segment)
        if distance == 0:
            glyph = (character + delta) % 0x10000
        else:
            here = distances_at + 2 * segment
            glyph = table.u16(here + distance + 2 * (character - starts[segment]))
            if glyph != 0:
                glyph = (glyph + delta) % 0x10000
        if glyph != 0:  # [16]
            found[character] = glyph
    return found


def characters_format_12(table):
    """Groups for all of Unicode [15]."""
    table = table.part(0, table.u32(4), "12")
    found = {}
    before = -1
    for number in range(table.u32(12)):
        record = 16 + 12 * number
        first, last, glyph = (table.u32(record + 4 * n) for n in range(3))
        if not before < first <= last <= 0x10FFFF:
            raise FontError(f"{table.name}: group {number} is not in order")
        before = last
        for character in range(first, last + 1):
            if glyph + character - first != 0:  # [16]
                found[character] = glyph + character - first
    return found


def characters_of(tables, count):
    """Which drawing each character has, and where the file's lists differ."""
    table = tables["cmap"]
    lists, notes = {}, []
    for number in range(table.u16(2)):
        record = 4 + 8 * number
        platform, encoding = table.u16(record), table.u16(record + 2)
        if platform != 0 and (platform, encoding) not in ((3, 1), (3, 10)):  # [11]
            notes.append(f"list {platform}/{encoding} isn't Unicode, and isn't read")
            continue
        one = table.at(table.u32(record + 4), f"{platform}/{encoding}")
        form = one.u16(0)
        if form == 4:
            lists[platform, encoding] = (4, characters_format_4(one))
        elif form == 12:
            lists[platform, encoding] = (12, characters_format_12(one))
        elif form == 14:  # [17]
            notes.append(f"list {platform}/{encoding} is for variants, and isn't read")
        else:
            raise FontError(f"{one.name}: format {form}")
    if not lists:
        raise FontError("cmap: no Unicode list")
    widest = max(form for form, _ in lists.values())  # [12]
    chosen = next(found for form, found in lists.values() if form == widest)
    for name, (form, found) in lists.items():  # [13]
        same_reach = {c for c in chosen if form == 12 or c < 0x10000}
        differ = {c for c in same_reach | set(found) if found.get(c) != chosen.get(c)}
        notes.append(
            f"list {name[0]}/{name[1]}, format {form}: {len(found)} characters, "
            f"{len(differ)} other than in the list that holds"
            + "".join(f" U+{c:04X}" for c in sorted(differ)[:20])
        )
    beyond = [c for c, glyph in chosen.items() if glyph >= count]
    if beyond:
        raise FontError(f"cmap: U+{beyond[0]:04X} has a drawing that isn't there")
    return chosen, notes


# ----------------------------------------------------------------- outlines


class Outlines:
    """Every drawing as a list of lines, each a list of (x, y, lies on the line)."""

    def __init__(self, tables, count):
        form = tables["head"].i16(50)
        if form not in (0, 1):
            raise FontError(f"head: form {form} for the places")
        places = tables["loca"]
        if form == 0:  # [18]
            at = [2 * places.u16(2 * n) for n in range(count + 1)]
        else:
            at = [places.u32(4 * n) for n in range(count + 1)]
        if at != sorted(at):
            raise FontError("loca: the places are not in order")
        self.views = [
            tables["glyf"].part(at[n], at[n + 1], str(n)) for n in range(count)
        ]
        self.parts = {}  # drawing -> its parts, for those that are made of parts
        self.sized = set()  # drawings with a part that has a size [24]
        self.width_from = []  # (drawing, part) where the part gives the width [9]
        self.left_over = {}  # drawing -> bytes behind its last point
        self.lines = [self.read(n, ()) for n in range(count)]

    def box(self, glyph):
        """The box that the file gives, or None without an outline [20]."""
        view = self.views[glyph]
        return None if len(view) == 0 else tuple(view.i16(at) for at in (2, 4, 6, 8))

    def read(self, glyph, above):
        if glyph in above:  # [25]
            raise FontError(f"glyf/{glyph}: the drawing contains itself")
        if glyph >= len(self.views):
            raise FontError(f"glyf: part {glyph} isn't there")
        view = self.views[glyph]
        if len(view) == 0:  # [19]
            return []
        lines = view.i16(0)
        if lines < 0:
            return self.made_of_parts(glyph, view, (*above, glyph))
        return self.plain(glyph, view, lines)

    def plain(self, glyph, view, lines):  # [21]
        if lines == 0:
            return []
        lasts = [view.u16(10 + 2 * n) for n in range(lines)]
        if lasts != sorted(set(lasts)):
            raise FontError(f"{view.name}: the lines' last points are not in order")
        points = lasts[-1] + 1
        at = 10 + 2 * lines
        at += 2 + view.u16(at)
        marks = []
        while len(marks) < points:
            mark = view.u8(at)
            at += 1
            marks.append(mark)
            if mark & 0x08:
                marks += [mark] * view.u8(at)
                at += 1
        if len(marks) != points:
            raise FontError(f"{view.name}: more marks than points")
        xs, at = steps(view, at, marks, 0x02, 0x10)
        ys, at = steps(view, at, marks, 0x04, 0x20)
        self.left_over[glyph] = len(view) - at
        everything = [(x, y, bool(m & 0x01)) for x, y, m in zip(xs, ys, marks)]
        firsts = [0] + [last + 1 for last in lasts[:-1]]
        return [everything[a : b + 1] for a, b in zip(firsts, lasts)]

    def made_of_parts(self, glyph, view, above):  # [23]
        result, parts = [], []
        at, more = 10, True
        while more:
            mark, part = view.u16(at), view.u16(at + 2)
            at += 4
            wide, is_move = bool(mark & 0x0001), bool(mark & 0x0002)
            read = {
                (True, True): view.i16,
                (True, False): view.u16,
                (False, True): view.i8,
                (False, False): view.u8,
            }[wide, is_move]
            step = 2 if wide else 1
            one, two = read(at), read(at + step)
            at += 2 * step

            sizes = mark & (0x0008 | 0x0040 | 0x0080)
            xx, xy, yx, yy = 1, 0, 0, 1
            if sizes == 0x0008:
                xx = yy = view.size(at)
                at += 2
            elif sizes == 0x0040:
                xx, yy = view.size(at), view.size(at + 2)
                at += 4
            elif sizes == 0x0080:
                xx, xy, yx, yy = (view.size(at + 2 * n) for n in range(4))
                at += 8
            elif sizes != 0:
                raise FontError(f"{view.name}: two kinds of size at once")
            if sizes:
                self.sized.update(above)

            lines = [
                [(xx * x + yx * y, xy * x + yy * y, on) for x, y, on in line]
                for line in self.read(part, above)
            ]
            if is_move:
                dx, dy = one, two
                if mark & 0x0800 and not mark & 0x1000:
                    dx, dy = xx * dx + yx * dy, xy * dx + yy * dy
            else:
                before = [point for line in result for point in line]
                own = [point for line in lines for point in line]
                if one >= len(before) or two >= len(own):
                    raise FontError(f"{view.name}: a point that isn't in the outline")
                dx = before[one][0] - own[two][0]
                dy = before[one][1] - own[two][1]
            result += [[(x + dx, y + dy, on) for x, y, on in line] for line in lines]

            parts.append(part)
            if mark & 0x0200 and len(above) == 1:
                self.width_from.append((glyph, part))
            more = bool(mark & 0x0020)
        self.parts[glyph] = parts
        return result

    def depth(self, glyph):
        parts = self.parts.get(glyph)
        return 0 if parts is None else 1 + max(self.depth(part) for part in parts)


def steps(view, at, marks, short, same):
    """One coordinate of every point, and the place behind the last step [21]."""
    value, values = 0, []
    for mark in marks:
        if mark & short:
            step = view.u8(at) if mark & same else -view.u8(at)
            at += 1
        elif mark & same:
            step = 0
        else:
            step = view.i16(at)
            at += 2
        value += step
        values.append(value)
    return values, at


# ------------------------------------- what pairs and accents both rest on


def coverage(view):
    """Drawing -> its number in the table's own order."""
    form, count = view.u16(0), view.u16(2)
    if form == 1:
        return {view.u16(4 + 2 * n): n for n in range(count)}
    if form == 2:
        found = {}
        for n in range(count):
            first, last, number = (view.u16(4 + 6 * n + 2 * k) for k in range(3))
            for glyph in range(first, last + 1):
                found[glyph] = number + glyph - first
        return found
    raise FontError(f"{view.name}: format {form} of a coverage")


def classes(view):
    """Drawing -> its class. A drawing that isn't in it has class 0 [31]."""
    form = view.u16(0)
    if form == 1:
        first, count = view.u16(2), view.u16(4)
        return {first + n: view.u16(6 + 2 * n) for n in range(count)}
    if form == 2:
        found = {}
        for n in range(view.u16(2)):
            first, last, number = (view.u16(4 + 6 * n + 2 * k) for k in range(3))
            for glyph in range(first, last + 1):
                found[glyph] = number
        return found
    raise FontError(f"{view.name}: format {form} of a class table")


FIELDS = (
    "xPlacement",
    "yPlacement",
    "xAdvance",
    "yAdvance",
    "xPlacement for small screens",
    "yPlacement for small screens",
    "xAdvance for small screens",
    "yAdvance for small screens",
)


def value_fields(mark, name):
    """The fields that a value has, in the file's order [32]."""
    if mark & 0xFF00:
        raise FontError(f"{name}: unknown fields in a value")
    return [field for bit, field in enumerate(FIELDS) if mark & (1 << bit)]


def value_at(view, at, fields):
    return {field: view.i16(at + 2 * n) for n, field in enumerate(fields)}


class SinglePairs:
    """Pairs of two single drawings [30]."""

    def __init__(self, view):
        self.name = view.name
        self.first = coverage(view.at(view.u16(2), "coverage"))
        one = value_fields(view.u16(4), view.name)
        two = value_fields(view.u16(6), view.name)
        self.moves_second = bool(two)
        self.fields = set(one), set(two)
        self.sets = []
        size = 2 + 2 * len(one) + 2 * len(two)
        for number in range(view.u16(8)):
            pairs = view.at(view.u16(10 + 2 * number), f"set {number}")
            found = {}
            for n in range(pairs.u16(0)):
                record = 2 + size * n
                values = value_at(pairs, record + 2, one)
                seconds = value_at(pairs, record + 2 + 2 * len(one), two)
                found[pairs.u16(record)] = (values, seconds)
            self.sets.append(found)
        if len(self.first) != len(self.sets):
            raise FontError(f"{view.name}: coverage and sets differ in number")

    def ask(self, first, second):
        """The two values, or None if the pair doesn't match."""
        number = self.first.get(first)
        return None if number is None else self.sets[number].get(second)

    def values(self):
        return (pair for found in self.sets for pair in found.values())


class ClassPairs:
    """Pairs of two classes [31]."""

    def __init__(self, view):
        self.name = view.name
        self.first = coverage(view.at(view.u16(2), "coverage"))
        one = value_fields(view.u16(4), view.name)
        two = value_fields(view.u16(6), view.name)
        self.moves_second = bool(two)
        self.fields = set(one), set(two)
        self.firsts = classes(view.at(view.u16(8), "first classes"))
        self.seconds = classes(view.at(view.u16(10), "second classes"))
        rows, columns = view.u16(12), view.u16(14)
        for found, count in ((self.firsts, rows), (self.seconds, columns)):
            if max(found.values(), default=0) >= count:
                raise FontError(f"{view.name}: a class beyond the {count} of the grid")
        size = 2 * len(one) + 2 * len(two)
        self.grid = []
        for row in range(rows):
            line = []
            for column in range(columns):
                record = 16 + size * (row * columns + column)
                values = value_at(view, record, one)
                line.append((values, value_at(view, record + 2 * len(one), two)))
            self.grid.append(line)

    def ask(self, first, second):
        """The two values, or None if the pair doesn't match."""
        if first not in self.first:
            return None
        return self.grid[self.firsts.get(first, 0)][self.seconds.get(second, 0)]

    def values(self):
        return (pair for line in self.grid for pair in line)


class Accents:
    """Places of accents on letters, or on other accents [39, 42]."""

    def __init__(self, view):
        self.name = view.name
        if view.u16(0) != 1:
            raise FontError(f"{view.name}: format {view.u16(0)} for accents")
        self.formats = set()
        marks = coverage(view.at(view.u16(2), "accents"))
        bases = coverage(view.at(view.u16(4), "carriers"))
        count = view.u16(6)
        points = view.at(view.u16(8), "accents' points")
        self.marks = {}
        for glyph, number in marks.items():
            if number >= points.u16(0):
                raise FontError(f"{view.name}: an accent without a point")
            group = points.u16(2 + 4 * number)
            if group >= count:
                raise FontError(f"{view.name}: an accent's class {group} of {count}")
            self.marks[glyph] = (group, self.point(points, points.u16(4 + 4 * number)))
        points = view.at(view.u16(10), "carriers' points")
        self.bases = {}
        for glyph, number in bases.items():
            if number >= points.u16(0):
                raise FontError(f"{view.name}: a carrier without points")
            offsets = [points.u16(2 + 2 * (number * count + n)) for n in range(count)]
            self.bases[glyph] = [
                None if offset == 0 else self.point(points, offset) for offset in offsets
            ]

    def point(self, view, offset):
        anchor = view.at(offset, f"point at {offset}")
        form = anchor.u16(0)
        if form not in (1, 2, 3):
            raise FontError(f"{anchor.name}: format {form} of a point")
        self.formats.add(form)
        return anchor.i16(2), anchor.i16(4)

    def ask(self, base, mark):
        """The accent's move from the carrier's own beginning.

        None if the two aren't both here. "no point" if the carrier has none
        for this accent's class [40].
        """
        if base not in self.bases or mark not in self.marks:
            return None
        group, own = self.marks[mark]
        carrier = self.bases[base][group]
        if carrier is None:
            return "no point"
        return carrier[0] - own[0], carrier[1] - own[1]


KINDS = {
    1: "single letters",
    2: "pairs",
    3: "letters that hang on each other",
    4: "accents on letters",
    5: "accents on joined letters",
    6: "accents on accents",
    7: "rules by neighbours",
    8: "rules by neighbours before and after",
}

# What ADR-0024 uses for Alpha 2, by its note of 2026-12-24 to T9, and in which
# feature this reader asks for it [36].
USED = {"kern": (2,), "mark": (4, 6), "mkmk": (4, 6)}
LEFT_OUT = (1, 3, 5, 7, 8)


class Lookup:
    """One lookup: its kind, what it skips, and its tables in their order."""

    def __init__(self, view, skipping):
        self.name = view.name
        self.kind, self.mark = view.u16(0), view.u16(2)
        count = view.u16(4)
        tables = [view.at(view.u16(6 + 2 * n), f"table {n}") for n in range(count)]
        if self.kind == 9:  # [35]
            kinds = {table.u16(2) for table in tables}
            if len(kinds) != 1:
                raise FontError(f"{view.name}: tables of different kinds")
            self.kind = kinds.pop()
            tables = [table.at(table.u32(4), "far") for table in tables]
        self.filter = view.u16(6 + 2 * count) if self.mark & 0x0010 else None
        self.skipping = skipping
        self.tables = [self.read(table) for table in tables]

    def read(self, view):
        if self.kind == 2:
            form = view.u16(0)
            if form == 1:
                return SinglePairs(view)
            if form == 2:
                return ClassPairs(view)
            raise FontError(f"{view.name}: format {form} for pairs")
        if self.kind in (4, 6):
            return Accents(view)
        return None

    def skips(self, glyph):  # [34]
        return self.skipping.skips(glyph, self.mark, self.filter)


class Skipping:
    """Which drawings a lookup passes over [34]."""

    def __init__(self, table):
        self.kinds, self.groups, self.sets = {}, {}, []
        if table is None:
            return
        minor = table.u16(2)
        if table.u16(4):
            self.kinds = classes(table.at(table.u16(4), "kinds"))
        if table.u16(10):
            self.groups = classes(table.at(table.u16(10), "accents' classes"))
        if minor >= 2 and table.u16(12):
            sets = table.at(table.u16(12), "sets")
            for n in range(sets.u16(2)):
                self.sets.append(coverage(sets.at(sets.u32(4 + 4 * n), f"set {n}")))

    def skips(self, glyph, mark, chosen):
        kind = self.kinds.get(glyph, 0)
        if kind == 1:
            return bool(mark & 0x0002)
        if kind == 2:
            return bool(mark & 0x0004)
        if kind != 3:
            return False
        if mark & 0x0008:
            return True
        if mark & 0x0010:
            return glyph not in self.sets[chosen]
        group = mark >> 8
        return group != 0 and self.groups.get(glyph, 0) != group


class Positions:
    """The rules for pairs and accents, for each script and language [27]."""

    def __init__(self, table, skipping):
        if table.u16(0) != 1:
            raise FontError(f"GPOS: version {table.u16(0)}")
        rules = table.at(table.u16(8), "lookups")
        self.lookups = [
            Lookup(rules.at(rules.u16(2 + 2 * n), f"lookup {n}"), skipping)
            for n in range(rules.u16(0))
        ]
        names = table.at(table.u16(6), "features")
        self.features = []
        for n in range(names.u16(0)):
            one = names.at(names.u16(2 + 6 * n + 4), f"feature {n}")
            numbers = [one.u16(4 + 2 * k) for k in range(one.u16(2))]
            self.features.append((names.tag(2 + 6 * n), numbers))
        self.systems, self.required = {}, {}
        scripts = table.at(table.u16(4), "scripts")
        for n in range(scripts.u16(0)):
            script = scripts.tag(2 + 6 * n)
            view = scripts.at(scripts.u16(2 + 6 * n + 4), script)
            if view.u16(0):
                self.language(script, "default", view.at(view.u16(0), "default"))
            for k in range(view.u16(2)):
                name = view.tag(4 + 6 * k)
                self.language(script, name, view.at(view.u16(4 + 6 * k + 4), name))

    def language(self, script, name, view):
        self.systems[script, name] = [view.u16(6 + 2 * n) for n in range(view.u16(4))]
        if view.u16(2) != 0xFFFF:
            self.required[script, name] = self.features[view.u16(2)][0]

    def rules(self, system, feature):
        """The lookups of a feature, in the list's order [28]."""
        numbers = {
            number
            for index in self.systems[system]
            if self.features[index][0] == feature
            for number in self.features[index][1]
        }
        return tuple(sorted(numbers))


# ------------------------------------------------------------------- pairs


class PairRules:
    """The distance of two drawings by some lookups [28 to 34].

    `goes_on_at_zero` and `skips_first` are the other readings of 31 and 34.
    """

    def __init__(self, lookups, goes_on_at_zero=False, skips_first=False):
        self.lookups = lookups
        self.goes_on_at_zero = goes_on_at_zero
        self.skips_first = skips_first
        for lookup in lookups:
            if lookup.kind != 2:  # [36]
                raise FontError(f"{lookup.name}: kind {lookup.kind} moves letters too")

    def distance(self, first, second):
        total = 0
        for lookup in self.lookups:
            if lookup.skips(second) or (self.skips_first and lookup.skips(first)):
                continue
            for table in lookup.tables:  # [29]
                values = table.ask(first, second)
                if values is None:
                    continue
                own = values[0].get("xAdvance", 0)
                if own == 0 and self.goes_on_at_zero and isinstance(table, ClassPairs):
                    continue
                total += own
                break
        return total

    def all_distances(self, glyphs):
        """Every pair whose distance isn't zero."""
        starts = [g for g in glyphs if any(g in t.first for r in self.lookups for t in r.tables)]
        found = {}
        for first in starts:
            for second in glyphs:
                distance = self.distance(first, second)
                if distance != 0:
                    found[first, second] = distance
        return found


class OlderPairs:
    """The older table for pairs, where it holds [26, 37]."""

    def __init__(self, table):
        self.found = {}
        at = 4
        for number in range(table.u16(2)):
            length, mark = table.u16(at + 2), table.u16(at + 4)
            if mark != 0x0001:
                raise FontError(f"kern: table {number} is of kind {mark:#06x}")
            for n in range(table.u16(at + 6)):
                record = at + 14 + 6 * n
                pair = table.u16(record), table.u16(record + 2)
                self.found[pair] = self.found.get(pair, 0) + table.i16(record + 4)
            at += length

    def all_distances(self, glyphs):
        known = set(glyphs)
        return {
            pair: distance
            for pair, distance in self.found.items()
            if distance != 0 and known.issuperset(pair)
        }


# ----------------------------------------------------------------- accents


def accent_places(lookups, ends_without_point=False):
    """(carrier, accent) -> the accent's move from the carrier's beginning.

    A later lookup replaces what an earlier one gave [41]. `ends_without_point`
    is the other reading of 40.
    """
    found = {}
    for lookup in lookups:
        pairs = {
            (base, mark)
            for table in lookup.tables
            for base in table.bases
            for mark in table.marks
            if not lookup.skips(base)
        }
        for base, mark in pairs:
            for table in lookup.tables:
                place = table.ask(base, mark)
                if place is None or (place == "no point" and not ends_without_point):
                    continue
                if place != "no point":
                    found[base, mark] = place
                break
    return found


# ------------------------------------------------------------------ the font


class Font:
    def __init__(self, data):
        self.data = data
        self.tables, self.sums = tables_of(data)
        for name in ("head", "hhea", "hmtx", "maxp", "cmap", "loca", "glyf"):
            if name not in self.tables:
                raise FontError(f"file: no table {name!r}")
        self.count = self.tables["maxp"].u16(4)
        self.units = self.tables["head"].u16(18)
        self.widths, self.edges = widths_of(self.tables, self.count)
        self.characters, self.lists = characters_of(self.tables, self.count)
        self.outlines = Outlines(self.tables, self.count)
        self.skipping = Skipping(self.tables.get("GDEF"))
        self.positions = None
        if "GPOS" in self.tables:
            self.positions = Positions(self.tables["GPOS"], self.skipping)

    def pair_rules(self, system, **other_reading):
        """What gives the pairs' distances for a script and language [26]."""
        numbers = self.positions.rules(system, "kern") if self.positions else ()
        if numbers:
            return numbers, PairRules(self.chosen(numbers, "kern")[0], **other_reading)
        if "kern" in self.tables:
            return "the older table", OlderPairs(self.tables["kern"])
        return (), PairRules([])

    def accent_rules(self, system, feature):
        numbers = self.positions.rules(system, feature) if self.positions else ()
        return numbers, self.chosen(numbers, feature)[0]

    def chosen(self, numbers, feature):
        """The lookups that are used, and those that ADR-0024 leaves out [36]."""
        used, left = [], []
        for number in numbers:
            lookup = self.positions.lookups[number]
            if lookup.kind in USED[feature]:
                used.append(lookup)
            elif lookup.kind in LEFT_OUT:
                left.append(lookup)
            else:
                raise FontError(f"{lookup.name}: kind {lookup.kind} isn't asked in {feature!r}")
        return used, left


# -------------------------------------------- the file's own check of all this


def extent(lines):
    points = [point for line in lines for point in line]
    xs, ys = [p[0] for p in points], [p[1] for p in points]
    return min(xs), min(ys), max(xs), max(ys)


def own_checks(font):
    """(what, mine, the file's) for each number that the file gives itself."""
    checks = []
    for name, table in font.tables.items():  # [4]
        zero_at = 8 if name == "head" else None
        mine = checksum(table.take(0, len(table)), zero_at)
        checks.append((f"checksum of {name}", mine, font.sums[name]))
    head = font.tables["head"]
    whole = checksum(font.data, head.start + 8)
    checks.append(("checksum of the file", (0xB1B0AFBA - whole) % (1 << 32), head.u32(8)))
    checks.append(("the number in head", 0x5F0F3CF5, head.u32(12)))

    lines, widths, edges = font.outlines.lines, font.widths, font.edges
    drawn = [n for n in range(font.count) if lines[n]]
    boxes = {n: extent(lines[n]) for n in drawn}
    for n in drawn:
        checks.append((f"box of drawing {n}", boxes[n], font.outlines.box(n)))
    corners = list(zip(*boxes.values()))
    mine = min(corners[0]), min(corners[1]), max(corners[2]), max(corners[3])
    checks.append(("box of the font", mine, tuple(head.i16(36 + 2 * n) for n in range(4))))

    hhea = font.tables["hhea"]
    reach = {n: edges[n] + boxes[n][2] - boxes[n][0] for n in drawn}
    checks.append(("greatest width", max(widths), hhea.u16(10)))
    checks.append(("smallest left edge", min(edges[n] for n in drawn), hhea.i16(12)))
    right = min(widths[n] - reach[n] for n in drawn)
    checks.append(("smallest right edge", right, hhea.i16(14)))
    checks.append(("greatest extent", max(reach.values()), hhea.i16(16)))

    maxp, parts = font.tables["maxp"], font.outlines.parts
    points = [sum(len(line) for line in one) for one in lines]
    plain = [n for n in range(font.count) if n not in parts]

    def most(numbers):
        return max(numbers, default=0)

    checks.append(("most points, plain", most(points[n] for n in plain), maxp.u16(6)))
    checks.append(("most lines, plain", most(len(lines[n]) for n in plain), maxp.u16(8)))
    checks.append(("most points, of parts", most(points[n] for n in parts), maxp.u16(10)))
    checks.append(("most lines, of parts", most(len(lines[n]) for n in parts), maxp.u16(12)))
    checks.append(("most parts", most(len(p) for p in parts.values()), maxp.u16(28)))
    depth = most(font.outlines.depth(n) for n in parts)
    checks.append(("most levels of parts", depth, maxp.u16(30)))
    return checks


# ------------------------------------------------------------------ the report


def names_of(font):
    """Drawing -> a character that has it, for the report's lines."""
    names = {}
    for character, glyph in sorted(font.characters.items()):
        names.setdefault(glyph, f"U+{character:04X}")
    return names


def report_file(font, say):
    checks = own_checks(font)
    wrong = [check for check in checks if check[1] != check[2]]
    say(f"the file's own numbers: {len(checks)} compared, {len(wrong)} differ")
    for what, mine, given in wrong:
        say(f"  {what}: mine {mine}, the file's {given}")


def report_drawings(font, say):
    outlines = font.outlines
    drawn = [n for n in range(font.count) if outlines.lines[n]]
    say(f"drawings: {font.count}, {len(drawn)} with an outline, {len(outlines.parts)} made of parts")
    say(f"units in the letter's height: {font.units}")
    say(f"widths: {len(set(font.widths))} different values")
    say(f"points: {sum(len(line) for one in outlines.lines for line in one)}")
    say(f"characters: {len(font.characters)}, with {len(set(font.characters.values()))} drawings")
    for note in font.lists:
        say(f"  {note}")
    shifted = [n for n in drawn if font.edges[n] != extent(outlines.lines[n])[0]]
    promised = bool(font.tables["head"].u16(16) & 0x0002)
    say(f"[10] left edge other than the outline's: {len(shifted)} drawings {shifted[:20]}")
    say(f"[10] head promises that they are equal: {promised}")
    other = [(g, p) for g, p in outlines.width_from if font.widths[g] != font.widths[p]]
    say(f"[9] width from a part: {len(outlines.width_from)} marked, {len(other)} differ {other[:20]}")
    say(f"[24] drawings with a sized part: {len(outlines.sized)} {sorted(outlines.sized)[:20]}")
    behind = {n: left for n, left in outlines.left_over.items() if left > 3}
    say(f"drawings with more than 3 bytes behind the last point: {len(behind)}")


def report_chosen(font, numbers, feature, glyphs, say):
    """What is used, what it passes over, and what is left out [34, 36]."""
    used, left = font.chosen(numbers, feature)
    for lookup in used:
        over = sum(lookup.skips(glyph) for glyph in glyphs)
        say(
            f"  used: {lookup.name}, {KINDS[lookup.kind]}, {len(lookup.tables)} tables, "
            f"mark {lookup.mark:#06x}, passes over {over} of {len(glyphs)} drawings"
        )
    for lookup in left:
        say(f"  LEFT OUT: {lookup.name}, {KINDS[lookup.kind]}, {len(lookup.tables)} tables")


def report_pairs(font, say):
    systems = font.positions.systems if font.positions else {("none", "none"): []}
    glyphs = sorted(set(font.characters.values()))
    names = names_of(font)
    asked = {}
    for system in systems:
        numbers, _ = font.pair_rules(system)
        asked.setdefault(numbers, []).append("/".join(system))
    for numbers, where in asked.items():
        system = next(s for s in systems if "/".join(s) == where[0])
        _, rules = font.pair_rules(system)
        found = rules.all_distances(glyphs)
        say(f"pairs by {numbers}, for {', '.join(where)}:")
        say(f"  {len(glyphs) ** 2} asked, {len(found)} with a distance, {len(set(found.values()))} values")
        if not isinstance(rules, PairRules):
            continue
        report_chosen(font, numbers, "kern", glyphs, say)
        tables = [table for lookup in rules.lookups for table in lookup.tables]
        both = [table.name for table in tables if table.moves_second]
        say(f"  [33] tables that can move the second too: {len(both)} of {len(tables)} {both}")
        for text, other in (
            ("[31] a distance of 0 goes on", {"goes_on_at_zero": True}),
            ("[34] an accent as the first is skipped", {"skips_first": True}),
        ):
            second = font.pair_rules(system, **other)[1].all_distances(glyphs)
            differ = [p for p in found.keys() | second.keys() if found.get(p) != second.get(p)]
            shown = [f"{names[a]} {names[b]}" for a, b in sorted(differ)[:10]]
            say(f"  {text}: {len(differ)} pairs would differ {shown}")
        for lookup in rules.lookups:
            for table in lookup.tables:
                more = [sorted(fields) for fields in table.fields]
                used = {
                    f"{field} of the {which}"
                    for pair in table.values()
                    for which, values in zip(("first", "second"), pair)
                    for field, value in values.items()
                    if value != 0 and (which, field) != ("first", "xAdvance")
                }
                say(f"  {table.name}: fields {more}, others in use {sorted(used)}")


def report_accents(font, say):
    if font.positions is None:
        return
    known = set(font.characters.values())
    glyphs = sorted(known)
    for feature in ("mark", "mkmk"):
        asked = {}
        for system in font.positions.systems:
            numbers, _ = font.accent_rules(system, feature)
            asked.setdefault(numbers, []).append(system)
        for numbers, where in asked.items():
            lookups = font.accent_rules(where[0], feature)[1]
            say(f"{feature} by {numbers}, for {', '.join('/'.join(s) for s in where)}:")
            report_chosen(font, numbers, feature, glyphs, say)
            found = accent_places(lookups)
            second = accent_places(lookups, ends_without_point=True)
            differ = [p for p in found.keys() | second.keys() if found.get(p) != second.get(p)]
            say(f"  {len(found)} places, {len(set(found.values()))} values")
            typed = sum(known.issuperset(pair) for pair in found)
            say(f"  {typed} of them with a character for both")
            say(f"  [40] a missing point ends the lookup: {len(differ)} places would differ")
            formats = {form for lookup in lookups for table in lookup.tables for form in table.formats}
            say(f"  [42] formats of the points: {sorted(formats)}")


def report_lookups(font, say):
    """Every lookup of the file, and which features name it [36]."""
    if font.positions is None:
        return
    say(f"lookups in the file: {len(font.positions.lookups)}")
    for number, lookup in enumerate(font.positions.lookups):
        named = {name for name, numbers in font.positions.features if number in numbers}
        by = ", ".join(sorted(named)) or "NO FEATURE"
        what = KINDS.get(lookup.kind, "unknown")
        say(f"  {number}: kind {lookup.kind}, {what}, {len(lookup.tables)} tables, named by {by}")


def main(arguments):
    if len(arguments) != 2:
        print("usage: font_reader.py <font file> <its SHA-256>")
        return 2
    with open(arguments[0], "rb") as file:
        data = file.read()
    found = hashlib.sha256(data).hexdigest()
    if found != arguments[1]:
        print(f"STOP: the file's SHA-256 is {found}, and not the one asked for")
        return 2
    print(f"file: {len(data)} bytes, SHA-256 {found}")
    try:
        font = Font(data)
        print(f"tables: {' '.join(sorted(font.tables))}")
        if font.positions:
            print(f"features for positions: {sorted({name for name, _ in font.positions.features})}")
            print(f"[27] required features: {font.positions.required}")
    except FontError as error:
        print(f"STOP: {error}")
        return 1
    status = 0
    # A stop in one part says nothing about the others, so they still run.
    for report in (report_file, report_drawings, report_lookups, report_accents, report_pairs):
        try:
            report(font, print)
        except FontError as error:
            print(f"STOP: {error}")
            status = 1
    print("END" if status == 0 else "END, with a stop above")
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
