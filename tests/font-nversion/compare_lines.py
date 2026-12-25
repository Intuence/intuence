#!/usr/bin/env python3
"""Compares what the two font readers print (TASKS items 442 and 447).

    python3 -I compare_lines.py <first output> <second output> <list of texts>

Both outputs have to be in the form of LINE-FORMAT.md. The status is 0 only if
every kind of line and every text of the list was compared and nothing differs.
It is 1 if all was compared and something differs. It is 2 if an output or the
list isn't in the format, or if a kind of line or a text of the list wasn't
compared. An empty list counts as not compared.

It is started by hand alone: by no CI job, no gate and no cargo step. Nothing
ships it. Whoever changes one of the two readers doesn't open the other one: see
the beginning of READINGS.md.
"""

import hashlib
import re
import sys
from collections import namedtuple

KINDS = ("font", "width", "points", "pair", "accent", "text")
LETTERS = range(0x0000, 0x0180)
ACCENTS = range(0x0300, 0x0370)
SHOWN = 50

NUMBER = re.compile(r"0|-?[1-9][0-9]*")
CHARACTER = re.compile(r"U\+([0-9A-F]{4}|[1-9A-F][0-9A-F]{4}|10[0-9A-F]{4})")

# One difference: the kind of line, whose line it is, and what differs.
Finding = namedtuple("Finding", "kind name what")


class FormError(Exception):
    """An output isn't in the line format."""


# ------------------------------------------------------------- reading a line


def number(word):
    if not NUMBER.fullmatch(word):
        raise FormError(f"{word!r} isn't a number in the form asked for")
    return int(word)


def character(word):
    found = CHARACTER.fullmatch(word)
    if not found:
        raise FormError(f"{word!r} isn't a character in the form asked for")
    return int(found.group(1), 16)


def place(word):
    parts = word.split(",")
    if len(parts) != 2:
        raise FormError(f"{word!r} isn't a place")
    return number(parts[0]), number(parts[1])


def point(word):
    """(x, y, lies on the line)."""
    if word.startswith("(") and word.endswith(")"):
        return (*place(word[1:-1]), False)
    return (*place(word), True)


def numbers(words, count):
    if len(words) != count:
        raise FormError(f"{len(words)} figures, and not {count}")
    return tuple(number(word) for word in words)


def split_at_bars(words):
    """The words between the bars. No part may be empty."""
    parts = [[]]
    for word in words:
        if word == "/":
            parts.append([])
        else:
            parts[-1].append(word)
    if not all(parts):
        raise FormError("nothing stands beside a bar")
    return parts


def read_points(words):
    if words == ["none"]:
        return "none"
    if words[:1] == ["wrong"]:
        if len(words) != 2:
            raise FormError("'wrong' needs one more word")
        return "wrong"  # the word behind it is each reader's own
    return tuple(tuple(point(word) for word in part) for part in split_at_bars(words))


def read_two(words, seconds):
    """The two characters and the two figures of a pair or of an accent."""
    first, second = character(words[0]), character("".join(words[1:2]))
    if first not in LETTERS or second not in seconds:
        raise FormError("a character that isn't asked for")
    figures = numbers(words[2:], 2)
    if figures == (0, 0):
        raise FormError("a line with nothing but zeros")
    return (first, second), figures


def read_text(words):
    parts = split_at_bars(words)
    characters = tuple(character(word) for word in parts[0])
    if parts[1:] == [["wrong"]]:
        return characters, "wrong"
    if len(parts) != 3 or len(parts[1]) != len(characters):
        raise FormError("a text needs a place for each character, and a width")
    return characters, (tuple(place(word) for word in parts[1]), numbers(parts[2], 1)[0])


def read_line(line):
    """The kind, whose line it is, and what it says."""
    words = line.split(" ")
    if "" in words:
        raise FormError("two spaces together, or one at an end")
    kind, rest = words[0], words[1:]
    if kind not in KINDS:
        raise FormError(f"{kind!r} is no kind of line")
    if kind == "font":
        return kind, (), numbers(rest, 4)
    if not rest:
        raise FormError("a line without a character")
    if kind == "width":
        return kind, (character(rest[0]),), numbers(rest[1:], 1)
    if kind == "points":
        return kind, (character(rest[0]),), read_points(rest[1:])
    if kind == "text":
        return (kind, *read_text(rest))
    return (kind, *read_two(rest, LETTERS if kind == "pair" else ACCENTS))


def read_output(data):
    """Kind -> {whose line it is: what it says}, in the order of the lines."""
    if not data:
        raise FormError("the output is empty")
    if not data.endswith(b"\n"):
        raise FormError("the last line has no end")
    if any(byte != 0x0A and not 0x20 <= byte <= 0x7E for byte in data):
        raise FormError("a byte that isn't plain ASCII")
    found = {kind: {} for kind in KINDS}
    before = (-1, ())
    for place_in_file, line in enumerate(data.decode("ascii").split("\n")[:-1], 1):
        try:
            kind, who, what = read_line(line)
            if kind == "text":
                # The same text may stand in the list twice.
                who = who, sum(who == other for other, _ in found[kind])
                here = (KINDS.index(kind), ())
                in_order = before[0] <= here[0]
            else:
                here = (KINDS.index(kind), who)
                in_order = before < here
            if not in_order:
                raise FormError("not in the order asked for, or there twice")
        except FormError as error:
            raise FormError(f"line {place_in_file}: {error}") from None
        before = here
        found[kind][who] = what
    if len(found["font"]) != 1:
        raise FormError("no line for the whole font")
    return found


def read_list(data):
    """The texts of the list, each named as in an output."""
    if data and not data.endswith(b"\n"):
        raise FormError("the last line has no end")
    found = []
    for line in data.decode("latin-1").split("\n")[:-1]:
        characters = tuple(character(word) for word in line.split(" "))
        found.append((characters, sum(characters == other for other, _ in found)))
    return found


# ------------------------------------------------------------------ comparing


def name_of(kind, who):
    characters = who[0] if kind == "text" else who
    return " ".join([kind, *(f"U+{one:04X}" for one in characters)])


def compare_points(first, second):
    if "none" in (first, second) or "wrong" in (first, second):
        words = [one if isinstance(one, str) else "an outline" for one in (first, second)]
        yield f"{words[0]} and {words[1]}"
        return
    if len(first) != len(second):
        yield f"{len(first)} and {len(second)} closed lines"
    for line, (one, two) in enumerate(zip(first, second), 1):
        if len(one) != len(two):
            yield f"line {line}: {len(one)} and {len(two)} points"
        for at, (a, b) in enumerate(zip(one, two), 1):
            if a[2] != b[2]:
                yield f"line {line}, point {at}: on the line in one alone"
            if a[:2] != b[:2]:
                near = max(abs(a[0] - b[0]), abs(a[1] - b[1])) == 1
                far = " (by 1)" if near else ""
                yield f"line {line}, point {at}: {a[0]},{a[1]} and {b[0]},{b[1]}{far}"


def compare_text(first, second):
    if "wrong" in (first, second):
        yield "'wrong' in one alone"
        return
    for at, (a, b) in enumerate(zip(first[0], second[0]), 1):
        if a != b:
            yield f"place {at}: {a[0]},{a[1]} and {b[0]},{b[1]}"
    if first[1] != second[1]:
        yield f"width of the text: {first[1]} and {second[1]}"


FIELDS = {
    "font": ("size", "height above", "height below", "gap"),
    "width": ("width",),
    "pair": ("after the left one", "after the right one"),
    "accent": ("to the right", "above"),
}


def compare_line(kind, first, second):
    if kind == "points":
        yield from compare_points(first, second)
    elif kind == "text":
        yield from compare_text(first, second)
    else:
        for field, a, b in zip(FIELDS[kind], first, second):
            if a != b:
                yield f"{field}: {a} and {b}"


def compare(first, second):
    """Every difference, in the order of the kinds."""
    findings = []
    for kind in KINDS:
        one, two = first[kind], second[kind]
        for who in [*one, *(who for who in two if who not in one)]:
            name = name_of(kind, who)
            if who not in two:
                findings.append(Finding(kind, name, "in the first alone"))
            elif who not in one:
                findings.append(Finding(kind, name, "in the second alone"))
            elif one[who] != two[who]:
                whats = compare_line(kind, one[who], two[who])
                findings += [Finding(kind, name, what) for what in whats]
    both = [[who for who in one if who in two] for one, two in (
        (first["text"], second["text"]),
        (second["text"], first["text"]),
    )]
    if both[0] != both[1]:
        findings.append(Finding("text", "text", "another order of the texts"))
    return findings


def refusals(first, second, listed):
    """Why the run doesn't count, if something wasn't compared."""
    for kind in KINDS:
        if not first[kind].keys() & second[kind].keys():
            yield f"nothing to compare for {kind}"
    compared = first["text"].keys() & second["text"].keys()
    if not listed or compared != set(listed):
        inside = len(compared & set(listed))
        yield (
            f"{inside} of the list's {len(listed)} texts compared, "
            f"and {len(compared) - inside} that it doesn't have"
        )


def report(first, second, findings, say):
    for kind in KINDS:
        one, two = first[kind], second[kind]
        mine = [finding for finding in findings if finding.kind == kind]
        whose = {finding.name for finding in mine}
        say(
            f"{kind}: {len(one)} and {len(two)} lines, {len(one.keys() & two.keys())} compared, "
            f"{len(set(one.values()))} and {len(set(two.values()))} different answers, "
            f"{len(whose)} lines differ, in {len(mine)} places"
        )
        for finding in mine[:SHOWN]:
            say(f"  {finding.name}: {finding.what}")
        if len(mine) > SHOWN:
            say(f"  and {len(mine) - SHOWN} more places")


def main(arguments):
    if len(arguments) != 3:
        print("usage: compare_lines.py <first output> <second output> <list of texts>")
        return 2
    read = []
    names = ("first output", "second output", "list of texts")
    for which, path, form in zip(names, arguments, (read_output, read_output, read_list)):
        with open(path, "rb") as file:
            data = file.read()
        print(f"{which}: {len(data)} bytes, SHA-256 {hashlib.sha256(data).hexdigest()}")
        try:
            read.append(form(data))
        except FormError as error:
            print(f"STOP: the {which} isn't in the format: {error}")
            return 2
    first, second, listed = read
    findings = compare(first, second)
    report(first, second, findings, print)
    refused = list(refusals(first, second, listed))
    for why in refused:
        print(f"NOT RUN: {why}")
    end = f"{len(findings)} differences" if findings else "no difference"
    print(end + (", but this isn't a whole comparison" if refused else ""))
    if refused:
        return 2
    return 1 if findings else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
