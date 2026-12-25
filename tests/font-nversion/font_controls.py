#!/usr/bin/env python3
"""Shows on the font itself that the comparison isn't blind (TASKS item 447).

    python3 -I -B font_controls.py <font file> <its SHA-256> <list of texts> <output>

<output> is what the comparison is held against: the first reader's output, or
for a trial this reader's own. The untouched reader has to agree with it first.
Then faults are planted: first into copies of that output, and then misreadings
into copies of this reader. What has to come is fixed here, before the run.

It writes no file. "This file can't show it" is a result of its own: then the
hand-made test that is named shows the misreading instead.

It is started by hand alone: by no CI job, no gate and no cargo step. Nothing
ships it. Whoever changes one of the two readers doesn't open the other one: see
the beginning of READINGS.md.
"""

import hashlib
import sys
import types
from collections import namedtuple
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import compare_lines as comparing  # noqa: E402

SOURCES = {
    name: (HERE / f"{name}.py").read_text(encoding="utf-8")
    for name in ("font_reader", "font_lines")
}

# The output for another font: a small one made by hand, with two characters.
OTHER_FONT = """\
font 1000 900 250 40
width U+0041 120
width U+0042 400
points U+0041 0,0 0,100 100,100 100,0
points U+0042 10,-5 10,95 110,95 110,-5 / 210,0 210,100 310,100 310,0
"""


# ------------------------------------------------ faults in the other's output


def named(line):
    """Whose line it is, as the comparison names it."""
    words = line.split(" ")
    if words[0] == "font":
        return "font"
    if words[0] == "text":
        return line.split(" / ")[0]
    return " ".join(words[: 2 if words[0] in ("width", "points") else 3])


def away_from_zero(number):
    return number - 1 if number < 0 else number + 1


def ends_in_two_points(line):
    """Whether the last closed line of an outline has two points or more."""
    words = line.split(" / ")[-1].split(" ")
    return len(words) > 1 and "," in words[-2]


def new_line(lines, kind, seconds):
    """A line for two characters that have none, and where it belongs."""
    widths = [line.split(" ")[1] for line in lines if line.startswith("width ")]
    known = {int(word[2:], 16): word for word in widths}
    there = {named(line) for line in lines}
    for a in known:
        for b in known:
            name = f"{kind} {known[a]} {known[b]}"
            if a in comparing.LETTERS and b in seconds and name not in there:
                before = [
                    at
                    for at, line in enumerate(lines)
                    if comparing.KINDS.index(line.split(" ")[0]) < comparing.KINDS.index(kind)
                    or (line.startswith(f"{kind} ") and comparing.read_line(line)[1] < (a, b))
                ]
                return before[-1] + 1, name
    raise ValueError(f"every two characters have a line {kind}")


def edits(lines):
    """(what is done, the lines after it, the differences that have to come)."""

    def at_middle(kind, wanted=lambda line: True):
        found = [
            at
            for at, line in enumerate(lines)
            if line.startswith(f"{kind} ") and wanted(line)
        ]
        return found[len(found) // 2]

    def changed(at, line):
        return [*lines[:at], line, *lines[at + 1 :]]

    def without(at):
        return [*lines[:at], *lines[at + 1 :]]

    def with_more(at, line):
        return [*lines[:at], line, *lines[at:]]

    def left_out(kind, at):
        planned = [(kind, named(lines[at]), "in the first alone")]
        return f"{kind}: a line left out", without(at), planned

    def added(kind, at, line):
        planned = [(kind, named(line), "in the second alone")]
        return f"{kind}: a line added", with_more(at, line), planned

    # The whole font.
    words = lines[0].split(" ")
    gap = int(words[4])
    yield (
        "font: the gap by 1",
        changed(0, " ".join([*words[:4], str(gap + 1)])),
        [("font", "font", f"gap: {gap} and {gap + 1}")],
    )

    # A width.
    at = at_middle("width")
    word, who, width = lines[at].split(" ")
    yield (
        "width: by 1",
        changed(at, f"{word} {who} {int(width) + 1}"),
        [("width", named(lines[at]), f"width: {width} and {int(width) + 1}")],
    )
    yield left_out("width", at)
    last = max(n for n, line in enumerate(lines) if line.startswith("width "))
    yield added("width", last + 1, "width U+10FFFF 1")

    # An outline: its last point.
    at = at_middle("points", ends_in_two_points)
    who = named(lines[at])
    *before, point = lines[at].split(" ")
    closed = lines[at].split(" / ")
    number = len(closed)
    place = len(closed[-1].split(" ")) - (2 if number == 1 else 0)
    x, y = point.strip("()").split(",")
    moved = point.replace(f"{x},", f"{int(x) + 1},", 1)
    turned = point.strip("()") if point.startswith("(") else f"({point})"
    where = f"line {number}, point {place}"
    yield (
        "points: one by 1",
        changed(at, " ".join([*before, moved])),
        [("points", who, f"{where}: {x},{y} and {int(x) + 1},{y} (by 1)")],
    )
    yield (
        "points: one from on the line to off it, or back",
        changed(at, " ".join([*before, turned])),
        [("points", who, f"{where}: on the line in one alone")],
    )
    yield (
        "points: the last one left out",
        changed(at, " ".join(before)),
        [("points", who, f"line {number}: {place} and {place - 1} points")],
    )
    yield left_out("points", at)
    last = max(n for n, line in enumerate(lines) if line.startswith("points "))
    yield added("points", last + 1, "points U+10FFFF none")

    # A pair.
    at = at_middle("pair", lambda line: line.split(" ")[3] != "0")
    *before, one, two = lines[at].split(" ")
    for what, other in (("by 1", away_from_zero(int(one))), ("the sign turned", -int(one))):
        yield (
            f"pair: {what}",
            changed(at, " ".join([*before, str(other), two])),
            [("pair", named(lines[at]), f"after the left one: {one} and {other}")],
        )
    yield left_out("pair", at)
    at, name = new_line(lines, "pair", comparing.LETTERS)
    yield added("pair", at, f"{name} -10 0")

    # An accent.
    at = at_middle("accent")
    *before, up = lines[at].split(" ")
    other = away_from_zero(int(up))
    yield (
        "accent: by 1",
        changed(at, " ".join([*before, str(other)])),
        [("accent", named(lines[at]), f"above: {up} and {other}")],
    )
    yield left_out("accent", at)
    at, name = new_line(lines, "accent", comparing.ACCENTS)
    yield added("accent", at, f"{name} 10 0")

    # A whole text.
    at = at_middle("text", lambda line: line.count(" / ") == 2)
    who, places, width = lines[at].split(" / ")
    first, second, *more = places.split(" ")
    x, y = second.split(",")
    yield (
        "text: a place by 1",
        changed(at, " / ".join([who, " ".join([first, f"{int(x) + 1},{y}", *more]), width])),
        [("text", who, f"place 2: {x},{y} and {int(x) + 1},{y}")],
    )
    yield (
        "text: the width by 1",
        changed(at, " / ".join([who, places, str(int(width) + 1)])),
        [("text", who, f"width of the text: {width} and {int(width) + 1}")],
    )
    yield left_out("text", at)
    yield added("text", len(lines), "text U+0041 / 0,0 / 1")
    yield (
        "text: two of them exchanged",
        [*lines[:-2], lines[-1], lines[-2]],
        [("text", "text", "another order of the texts")],
    )

    # The end cut off behind a whole line.
    keep = 2 * len(lines) // 3
    rest = [(line.split(" ")[0], named(line), "in the first alone") for line in lines[keep:]]
    yield "all: the last third left out", lines[:keep], rest


def broken(lines):
    """(what is done, the bytes, the words that the comparison has to stop with)."""
    whole = "".join(f"{line}\n" for line in lines)
    half = whole[: len(whole) // 2].rstrip("\n")
    yield "all: cut off in the middle of a line", half.encode(), "the last line has no end"
    yield "all: nothing at all", b"", "the output is empty"


def not_whole(lines, listed):
    """(what is done, both outputs, the list, why the run has to be refused)."""
    known, texts = len(listed), [line for line in lines if line.startswith("text ")]
    rest = lines[: -len(texts)]
    yield (
        "text: the last one left out of both outputs",
        lines[:-1],
        listed,
        [f"{known - 1} of the list's {known} texts compared, and 0 that it doesn't have"],
    )
    yield (
        "text: an empty list, and no text in both outputs",
        rest,
        [],
        [
            "nothing to compare for text",
            "0 of the list's 0 texts compared, and 0 that it doesn't have",
        ],
    )


def control_output(mine, data, listed):
    """The faults in copies of the other's output. Gives (as planned, in all)."""
    lines = data.decode("ascii").splitlines()
    good = count = 0
    for what, changed, planned in edits(lines):
        other = comparing.read_output("".join(f"{line}\n" for line in changed).encode())
        found = [tuple(finding) for finding in comparing.compare(mine, other)]
        same = bool(planned) and sorted(found) == sorted(planned)
        good, count = good + same, count + 1
        state = "caught" if same else "NOT AS PLANNED"
        shown = "; ".join(f"{name}: {how}" for _, name, how in found[:2])
        print(f"{state}: {what}: {len(found)} differences, {len(planned)} planned. {shown}")
    for what, changed, planned in broken(lines):
        try:
            comparing.read_output(changed)
            said = "nothing"
        except comparing.FormError as error:
            said = str(error)
        good, count = good + (said == planned), count + 1
        print(f"{'caught' if said == planned else 'NOT AS PLANNED'}: {what}: {said}")
    for what, changed, asked, planned in not_whole(lines, comparing.read_list(listed)):
        both = comparing.read_output("".join(f"{line}\n" for line in changed).encode())
        said = list(comparing.refusals(both, both, asked))
        good, count = good + (said == planned), count + 1
        print(f"{'caught' if said == planned else 'NOT AS PLANNED'}: {what}: {said}")
    found = comparing.compare(mine, comparing.read_output(OTHER_FONT.encode()))
    same = ("width", "width U+0043", "in the first alone") in {tuple(one) for one in found}
    good, count = good + same, count + 1
    print(f"{'caught' if same else 'NOT AS PLANNED'}: all: another font: {len(found)} differences")
    return good, count


# -------------------------------------------------- misreadings in this reader

# `must` gives the names that all have to come, `only` the kinds of line that
# may come, and `inside` the names that may. `silent` says beforehand whether
# this file can show it: "no" (it has to), "yes" (it can't) or "perhaps".
# `by_hand` is the test that shows it on bytes made by hand.
Misreading = namedtuple(
    "Misreading",
    "what module changes only must silent by_hand inside may_stop",
    defaults=(lambda facts: set(), "no", None, None, False),
)


def names(*wanted):
    return lambda facts: set(wanted)


def texts(*numbers):
    return lambda facts: {facts.texts[number - 1] for number in numbers}


def negative_pairs(facts):
    return {
        comparing.name_of("pair", who) for who, what in facts.mine["pair"].items() if what[0] < 0
    }


MISREADINGS = [
    Misreading(
        "7 the width from the wrong place",
        "font_reader",
        [("table.u16(4 * entry)", "table.u16(4 * entry + 2)")],
        ("width", "pair", "accent", "text"),
        names("width U+0041"),
    ),
    Misreading(
        "8 no width behind the end of the list",
        "font_reader",
        [
            (
                "widths.append(table.u16(4 * entry))",
                "widths.append(table.u16(4 * entry) if glyph < full else 0)",
            )
        ],
        ("width", "pair", "accent", "text"),
        silent="perhaps",
        by_hand="Widths.test_the_last_width_holds_for_the_rest",
    ),
    Misreading(
        "9 a distance of 0 in a table of classes goes on",
        "font_lines",
        [
            (
                "if values is not None:",
                'if values is not None and not (values[0].get("xAdvance", 0) == 0 '
                "and isinstance(table, reader.ClassPairs)):",
            )
        ],
        ("pair", "text"),
        silent="yes",
        by_hand="Placed.test_a_class_with_the_distance_0_ends_the_search",
    ),
    Misreading(
        "10 class 0 is no class",
        "font_reader",
        [
            (
                "        if first not in self.first:\n",
                "        if first not in self.first or second not in self.seconds:\n",
            )
        ],
        ("pair", "text"),
        silent="perhaps",
        by_hand="Pairs.test_a_single_pair_wins_and_an_absent_one_goes_on",
    ),
    Misreading(
        "11 a distance without its sign",
        "font_reader",
        [("{field: view.i16(at + 2 * n)", "{field: view.u16(at + 2 * n)")],
        ("pair", "text"),
        negative_pairs,
    ),
    Misreading(
        "12 'no step' and a step of two bytes exchanged",
        "font_reader",
        [("        elif mark & same:\n", "        elif not mark & same:\n")],
        ("points",),
        may_stop=True,
        by_hand="Drawings.test_the_four_kinds_of_step",
    ),
    Misreading(
        "12, second half: the sign of a short step turned round",
        "font_reader",
        [
            (
                "view.u8(at) if mark & same else -view.u8(at)",
                "-view.u8(at) if mark & same else view.u8(at)",
            )
        ],
        ("points",),
        names("points U+0041"),
    ),
    Misreading(
        "13 a part without its place",
        "font_reader",
        [("[(x + dx, y + dy, on)", "[(x, y, on)")],
        ("points",),
        inside=lambda facts: facts.of_parts,
    ),
    Misreading(
        "14 the distance from the table's beginning",
        "font_reader",
        [("table.u16(here + distance +", "table.u16(distance +")],
        comparing.KINDS,
        silent="perhaps",
        may_stop=True,
        by_hand="Characters.test_format_4",
    ),
    Misreading(
        "15 the accent's own point left on",
        "font_reader",
        [("return carrier[0] - own[0], carrier[1] - own[1]", "return carrier[0], carrier[1]")],
        ("accent", "text"),
        texts(1),
    ),
    Misreading(
        "16 the older table asked although the newer has rules",
        "font_reader",
        [("        if numbers:\n", '        if numbers and "kern" not in self.tables:\n')],
        ("pair", "text"),
        silent="yes",
        by_hand="Rules.test_the_older_table_holds_only_without_rules",
    ),
    Misreading(
        "the heights from the table for widths",
        "font_lines",
        [
            (
                "return table.i16(68), -table.i16(70), table.i16(72)",
                'return tuple(font.tables["hhea"].i16(at) * by for at, by in ((4, 1), (6, -1), (8, 1)))',
            )
        ],
        ("font",),
        silent="perhaps",
        by_hand="WholeFile.test_the_lines_of_a_small_font",
    ),
    Misreading(
        "the left edge left out",
        "font_lines",
        [("{whole(x + shift)}", "{whole(x)}")],
        ("points",),
        silent="yes",
        by_hand="Lines.test_points",
    ),
    Misreading(
        "no half of the width is kept",
        "font_lines",
        [("return max(width + change, (width + 1) // 2)", "return width + change")],
        ("pair", "text"),
        lambda facts: facts.half,
        silent="perhaps",
        by_hand="Placed.test_half_of_the_width_stays",
        inside=lambda facts: facts.half | set(facts.texts),
    ),
    Misreading(
        "text 1: accents between two letters aren't passed over",
        "font_lines",
        [("while second < len(glyphs) and lookup.skips(glyphs[second]):", "while False:")],
        ("accent", "text"),
        texts(1, 2, 3),
    ),
    Misreading(
        "text 2: the next pair begins one letter later",
        "font_lines",
        [("at = second + 1 if table.moves_second else second", "at = second + 1")],
        ("text",),
        texts(4, 5),
    ),
    Misreading(
        "text 3: an accent's place counts from the letter's changed width",
        "font_lines",
        [
            (
                "places.append((places[before][0] + right,",
                "places.append((pen - self.font.widths[glyphs[before]] + right,",
            )
        ],
        ("text",),
        texts(1, 2, 3),
    ),
    Misreading(
        "text 4: every accent lies on the letter",
        "font_lines",
        [("if lookup.kind in (4, 6)]", "if lookup.kind == 4]")],
        ("text",),
        texts(7, 9),
    ),
    Misreading(
        "text 5: the nearest accent carries the next one",
        "font_lines",
        [("            if lookup.skips(glyphs[before]):", "            if False:")],
        ("text",),
        texts(9),
    ),
]


def load(module=None, changes=()):
    """The reader and its lines as new modules, one of them with a misreading."""
    made = []
    for name, source in SOURCES.items():
        if name == module:
            for old, new in changes:
                if source.count(old) != 1:
                    raise ValueError(f"{old!r} is there {source.count(old)} times")
                source = source.replace(old, new)
        one = types.ModuleType(name)
        one.__file__ = str(HERE / f"{name}.py")
        sys.modules[name] = one
        exec(compile(source, one.__file__, "exec"), one.__dict__)
        made.append(one)
    return made


def own_check(reader, font):
    """How many of the file's own numbers and lists speak against the reader."""
    wrong = sum(mine != given for _, mine, given in reader.own_checks(font))
    return wrong + sum("format" in note and ", 0 other than" not in note for note in font.lists)


def misread(plan, data, listed):
    """The lines of a reader with that misreading, and what the file says to it."""
    reader, printing = load(plan.module, plan.changes)
    try:
        font = reader.Font(data)
        lines = printing.lines_of(font, printing.texts_of(listed))
        output = comparing.read_output("".join(f"{line}\n" for line in lines).encode())
        return output, f"the file's own check: {own_check(reader, font)} against it"
    except Exception as error:  # a misreading may break the reader anywhere
        return None, f"{type(error).__name__}: {error}"


def judge(plan, output, other, facts):
    """(state, words) for one misreading. The state is "" if it isn't as planned."""
    if output is None:
        return ("stopped" if plan.may_stop else ""), "the reader stops by itself"
    found, must = comparing.compare(output, other), plan.must(facts)
    if not found and must:
        return "", f"no difference, and {len(must)} lines had to differ"
    if not found:
        state = "THIS FILE CAN'T SHOW IT" if plan.silent != "no" else ""
        return state, f"no difference; shown by hand: {plan.by_hand}"
    names_found = {finding.name for finding in found}
    many = ", ".join(
        f"{len({finding.name for finding in found if finding.kind == kind})} {kind}"
        for kind in comparing.KINDS
        if any(finding.kind == kind for finding in found)
    )
    words = [f"lines that differ: {many}"]
    missing = sorted(must - names_found)
    if missing:
        words.append(f"MISSING: {len(missing)} of {len(must)}, first {missing[:3]}")
    elif must:
        words.append(f"all {len(must)} lines named before the run came")
    strange = {finding.name for finding in found if finding.kind not in plan.only}
    if plan.inside is not None:
        strange |= names_found - plan.inside(facts)
    if strange:
        words.append(f"NOT EXPECTED: {len(strange)}, first {sorted(strange)[:3]}")
    if plan.silent == "yes":
        words.append("planned as not to be seen in this file")
    good = not missing and not strange and plan.silent != "yes"
    return ("caught" if good else ""), "; ".join(words)


def facts_of(data, listed, mine):
    """What the untouched reader says, for the names that have to come."""
    reader, printing = load()
    font = reader.Font(data)
    placing = printing.Placing(font)
    letters = printing.asked(font, printing.LETTERS)
    half = set()
    for a, one in letters:
        for b, two in letters:
            for glyph, change in zip((one, two), placing.changes([one, two])):
                if printing.kept(font.widths[glyph], change) != font.widths[glyph] + change:
                    half.add(f"pair U+{a:04X} U+{b:04X}")
    return types.SimpleNamespace(
        mine=mine,
        half=half,
        of_parts={
            f"points U+{c:04X}"
            for c, glyph in font.characters.items()
            if glyph in font.outlines.parts
        },
        texts=[comparing.name_of("text", (one, 0)) for one in printing.texts_of(listed)],
    )


def control_reader(data, listed, mine, other):
    """The misreadings in copies of this reader. Gives (as planned, in all)."""
    facts, good, hidden = facts_of(data, listed, mine), 0, 0
    for plan in MISREADINGS:
        output, note = misread(plan, data, listed)
        state, words = judge(plan, output, other, facts)
        good += bool(state)
        hidden += state == "THIS FILE CAN'T SHOW IT"
        print(f"{state or 'NOT AS PLANNED'}: {plan.what}: {words}; {note}")
    print(f"{hidden} of {len(MISREADINGS)} misreadings can't be seen in this file")
    return good, len(MISREADINGS)


def main(arguments):
    if len(arguments) != 4:
        print("usage: font_controls.py <font file> <its SHA-256> <list of texts> <output>")
        return 2
    data, listed, given = (Path(arguments[at]).read_bytes() for at in (0, 2, 3))
    if hashlib.sha256(data).hexdigest() != arguments[1]:
        print("STOP: the font file isn't the one asked for")
        return 2
    print(f"the output: {len(given)} bytes, SHA-256 {hashlib.sha256(given).hexdigest()}")
    reader, printing = load()
    lines = printing.lines_of(reader.Font(data), printing.texts_of(listed))
    mine = comparing.read_output("".join(f"{line}\n" for line in lines).encode())
    other = comparing.read_output(given)
    found = comparing.compare(mine, other)
    refused = list(comparing.refusals(mine, other, comparing.read_list(listed)))
    print(f"untouched: {len(found)} differences, not compared: {refused}")
    if found or refused:
        print("STOP: the untouched reader and that output have to agree first")
        return 1
    one = control_output(mine, given, listed)
    two = control_reader(data, listed, mine, other)
    print(f"faults in the output: {one[0]} of {one[1]} as planned")
    print(f"misreadings in the reader: {two[0]} of {two[1]} as planned")
    return 0 if one[0] == one[1] and two[0] == two[1] else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
