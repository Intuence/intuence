#!/usr/bin/env python3
"""Faults planted into copies of font_lines.py and compare_lines.py.

The hand-made tests must catch each one, by the test that is named here before
the run. It needs no font (TASKS item 447).

    python3 -I -B line_controls.py

It works in a folder of its own beside this file, and takes it away at the end.

It is started by hand alone: by no CI job, no gate and no cargo step. Nothing
ships it. Whoever changes one of the two readers doesn't open the other one: see
the beginning of READINGS.md.
"""

import re
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
TESTS = 35
OTHERS = ("font_reader.py", "test_font_reader.py", "test_font_lines.py")

LINES = [
    (
        "halfway goes to the smaller number",
        "math.floor(value + Fraction(1, 2))",
        "math.ceil(value - Fraction(1, 2))",
        "Lines.test_rounding",
    ),
    (
        "no half of the width is kept",
        "return max(width + change, (width + 1) // 2)",
        "return width + change",
        "Placed.test_half_of_the_width_stays",
    ),
    (
        "the half is rounded down",
        "(width + 1) // 2)",
        "width // 2)",
        "Placed.test_half_of_the_width_stays",
    ),
    (
        "accents between two letters aren't passed over",
        "while second < len(glyphs) and lookup.skips(glyphs[second]):",
        "while False:",
        "Placed.test_an_accent_between_two_letters",
    ),
    (
        "a distance of 0 goes on to the next table",
        "if values is not None:",
        'if values is not None and values[0].get("xAdvance", 0) != 0:',
        "Placed.test_a_class_with_the_distance_0_ends_the_search",
    ),
    (
        "the next pair begins one letter later",
        "at = second + 1 if table.moves_second else second",
        "at = second + 1",
        "Placed.test_the_next_pair_begins_with_the_second_letter",
    ),
    (
        "the next pair begins with a letter that was moved",
        "at = second + 1 if table.moves_second else second",
        "at = second",
        "Placed.test_a_table_that_moves_the_second_too",
    ),
    (
        "an accent's place counts from the letter's changed width",
        "places.append((places[before][0] + right,",
        "places.append((pen - self.font.widths[glyphs[before]] + right,",
        "Placed.test_an_accent_between_two_letters",
    ),
    (
        "every accent lies on the letter",
        "if lookup.kind in (4, 6)]",
        "if lookup.kind == 4]",
        "Placed.test_an_accent_on_an_accent",
    ),
    (
        "the nearest accent carries the next one",
        "            if lookup.skips(glyphs[before]):",
        "            if False:",
        "Placed.test_an_accent_over_another_on_a_third",
    ),
    (
        "an accent counts as the letter that carries",
        "if lookup.kind == 4 and characters[before] in ACCENTS:",
        "if False:",
        "Placed.test_an_accent_over_another_on_the_letter",
    ),
    (
        "an earlier lookup's place holds",
        "found[at] = before, move, step",
        "found.setdefault(at, (before, move, step))",
        "Placed.test_an_accent_on_an_accent",
    ),
    (
        "the left edge is left out",
        "{whole(x + shift)}",
        "{whole(x)}",
        "Lines.test_points",
    ),
    (
        "an accent's place is printed from the letter's beginning",
        "right, up = places[1][0] - own, places[1][1]",
        "right, up = places[1]",
        "Lines.test_accents",
    ),
    (
        "the height below with its sign",
        "return table.i16(68), -table.i16(70), table.i16(72)",
        "return table.i16(68), table.i16(70), table.i16(72)",
        "WholeFile.test_the_lines_of_a_small_font",
    ),
    (
        "a pair without a change gets a line",
        "    if after == [0, 0]:",
        "    if False:",
        "Lines.test_pairs",
    ),
    (
        "a wrong line in the list is let through",
        "        if not all(found):",
        "        if not any(found):",
        "Lines.test_the_list_of_texts",
    ),
]

COMPARING = [
    (
        "a line that only the second has isn't seen",
        "for who in [*one, *(who for who in two if who not in one)]:",
        "for who in one:",
        "Compared.test_a_line_that_only_one_has",
    ),
    (
        "a figure's sign isn't compared",
        "            if a != b:\n                yield",
        "            if abs(a) != abs(b):\n                yield",
        "Compared.test_one_change_in_each_kind_of_line",
    ),
    (
        "on the line and off it count as the same",
        "            if a[2] != b[2]:",
        "            if False:",
        "Compared.test_one_change_in_each_kind_of_line",
    ),
    (
        "a missing point isn't seen",
        "        if len(one) != len(two):",
        "        if False:",
        "Compared.test_one_change_in_each_kind_of_line",
    ),
    (
        "a missing closed line isn't seen",
        "    if len(first) != len(second):",
        "    if False:",
        "Compared.test_two_lines_of_an_outline_joined",
    ),
    (
        "a place in a text isn't compared",
        "        if a != b:\n            yield",
        "        if False:\n            yield",
        "Compared.test_one_change_in_each_kind_of_line",
    ),
    (
        "a text's width isn't compared",
        "    if first[1] != second[1]:",
        "    if False:",
        "Compared.test_one_change_in_each_kind_of_line",
    ),
    (
        "the texts' order isn't compared",
        "    if both[0] != both[1]:",
        "    if False:",
        "Compared.test_texts_in_another_order_and_a_text_that_is_there_twice",
    ),
    (
        "an output that is cut off counts as whole",
        '    if not data.endswith(b"\\n"):',
        "    if False:",
        "Compared.test_what_isnt_in_the_form_stops",
    ),
    (
        "the order of the lines isn't checked",
        "            if not in_order:",
        "            if False:",
        "Compared.test_what_isnt_in_the_form_stops",
    ),
    (
        "a number in another form is let through",
        'r"0|-?[1-9][0-9]*"',
        'r"-?[0-9]+"',
        "Compared.test_what_isnt_in_the_form_stops",
    ),
    (
        "a kind without a line counts as equal",
        "        if not first[kind].keys() & second[kind].keys():",
        "        if False:",
        "Compared.test_a_kind_without_a_line_is_not_run",
    ),
    (
        "a text that the list has and the outputs don't isn't missed",
        "    if not listed or compared != set(listed):",
        "    if not listed:",
        "Compared.test_the_texts_are_held_against_the_list",
    ),
    (
        "an empty list counts as compared",
        "    if not listed or compared != set(listed):",
        "    if compared != set(listed):",
        "Compared.test_the_texts_are_held_against_the_list",
    ),
    (
        "a run that is refused has the status of a good one",
        "    if refused:\n        return 2\n",
        "",
        "Compared.test_the_texts_are_held_against_the_list",
    ),
]

CONTROLS = {"font_lines.py": LINES, "compare_lines.py": COMPARING}


def run(folder):
    """The number of tests that ran, the names of those that failed, the status."""
    command = [sys.executable, "-I", "-B", str(folder / "test_font_lines.py"), "-v"]
    done = subprocess.run(command, capture_output=True, text=True, timeout=120)
    ran = re.search(r"^Ran (\d+) tests", done.stderr, re.MULTILINE)
    failed = re.findall(r"^(?:FAIL|ERROR): \w+ \(__main__\.([\w.]+)\)", done.stderr, re.MULTILINE)
    return int(ran.group(1)) if ran else 0, set(failed), done.returncode


def main():
    sources = {
        name: (HERE / name).read_text(encoding="utf-8") for name in (*OTHERS, *CONTROLS)
    }
    shown = 0
    with tempfile.TemporaryDirectory(dir=HERE, prefix="controls-") as name:
        folder = Path(name)
        for one, source in sources.items():
            (folder / one).write_text(source, encoding="utf-8")
        ran, failed, status = run(folder)
        print(f"untouched: {ran} ran, {len(failed)} failed, status {status}")
        if (ran, len(failed), status) != (TESTS, 0, 0):
            print("STOP: the untouched copy has to pass first")
            return 1

        for one, controls in CONTROLS.items():
            source = sources[one]
            for what, old, new, planned in controls:
                if source.count(old) != 1:
                    print(f"STOP: {what}: its place is there {source.count(old)} times")
                    return 1
                (folder / one).write_text(source.replace(old, new), encoding="utf-8")
                ran, failed, status = run(folder)
                caught = ran == TESTS and status == 1 and planned in failed
                shown += caught
                state = "caught" if caught else "NOT SHOWN"
                print(f"{state}: {one}: {what}: {planned}, {len(failed)} failed")
            (folder / one).write_text(source, encoding="utf-8")

    count = sum(len(controls) for controls in CONTROLS.values())
    print(f"{shown} of {count} caught as planned")
    return 0 if shown == count else 1


if __name__ == "__main__":
    sys.exit(main())
