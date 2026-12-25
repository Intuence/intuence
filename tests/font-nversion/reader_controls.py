#!/usr/bin/env python3
"""Nineteen misreadings, each put into a copy of the second font reader.

The hand-made tests must catch each one, by the test that is named here before
the run. Their numbers and letters only name them.

    python3 -I -B reader_controls.py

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
TESTS = 46

CONTROLS = [
    (
        "7 the width from the wrong place",
        "table.u16(4 * entry)",
        "table.u16(4 * entry + 2)",
        "Widths.test_the_last_width_holds_for_the_rest",
    ),
    (
        "8 no width behind the end of the list",
        "widths.append(table.u16(4 * entry))",
        "widths.append(table.u16(4 * entry) if glyph < full else 0)",
        "Widths.test_the_last_width_holds_for_the_rest",
    ),
    (
        "9 a distance of 0 goes on",
        "def __init__(self, lookups, goes_on_at_zero=False,",
        "def __init__(self, lookups, goes_on_at_zero=True,",
        "Pairs.test_a_class_with_the_distance_0_ends_the_search",
    ),
    (
        "10 class 0 is no class",
        "        if first not in self.first:\n",
        "        if first not in self.first or second not in self.seconds:\n",
        "Pairs.test_a_single_pair_wins_and_an_absent_one_goes_on",
    ),
    (
        "11 a distance without its sign",
        "{field: view.i16(at + 2 * n)",
        "{field: view.u16(at + 2 * n)",
        "Pairs.test_a_single_pair_wins_and_an_absent_one_goes_on",
    ),
    (
        "12 'no step' and a step of two bytes exchanged",
        "        elif mark & same:\n",
        "        elif not mark & same:\n",
        "Drawings.test_the_four_kinds_of_step",
    ),
    (
        "12, second half: the sign of a short step turned round",
        "view.u8(at) if mark & same else -view.u8(at)",
        "-view.u8(at) if mark & same else view.u8(at)",
        "Drawings.test_the_four_kinds_of_step",
    ),
    (
        "13 a part without its place",
        "[(x + dx, y + dy, on)",
        "[(x, y, on)",
        "Drawings.test_parts_with_a_move_and_a_size",
    ),
    (
        "14 the distance from the table's beginning",
        "table.u16(here + distance +",
        "table.u16(distance +",
        "Characters.test_format_4",
    ),
    (
        "15 the accent's own point left on",
        "return carrier[0] - own[0], carrier[1] - own[1]",
        "return carrier[0], carrier[1]",
        "Places.test_places",
    ),
    (
        "16 the older table asked although the newer has rules",
        "        if numbers:\n",
        '        if numbers and "kern" not in self.tables:\n',
        "Rules.test_the_older_table_holds_only_without_rules",
    ),
    (
        "A the lookups in another order than the list's",
        "return tuple(sorted(numbers))",
        "return tuple(sorted(numbers, reverse=True))",
        "Rules.test_lookups_in_the_lists_order",
    ),
    (
        "B a read past the end of a table",
        "if at < 0 or self.start + at + size > self.end:",
        "if at < 0:",
        "Bytes.test_outside_stops",
    ),
    (
        "C a rule by neighbours is taken for a used one",
        'USED = {"kern": (2,),',
        'USED = {"kern": (2, 8),',
        "Rules.test_a_rule_by_neighbours_is_left_out",
    ),
    (
        "D a used kind in the wrong feature is passed over in silence",
        "LEFT_OUT = (1, 3, 5, 7, 8)",
        "LEFT_OUT = (1, 3, 4, 5, 6, 7, 8)",
        "Rules.test_a_kind_in_the_wrong_feature_stops",
    ),
    (
        "E what is left out isn't named",
        "    for lookup in left:\n",
        "    for lookup in left[:0]:\n",
        "WholeFile.test_the_report_names_what_is_used_and_what_is_left_out",
    ),
    (
        "F what a lookup passes over isn't counted",
        "over = sum(lookup.skips(glyph) for glyph in glyphs)",
        "over = 0",
        "WholeFile.test_the_report_names_what_is_used_and_what_is_left_out",
    ),
    (
        "G a stop in one part ends the parts after it",
        "            status = 1\n",
        "            return 1\n",
        "WholeFile.test_a_stop_in_one_part_lets_the_others_run",
    ),
    (
        "H a place without characters counts as one with them",
        "typed = sum(known.issuperset(pair) for pair in found)",
        "typed = len(found)",
        "WholeFile.test_places_with_a_character_for_both_are_counted",
    ),
]


def run(folder):
    """The number of tests that ran, and the names of those that failed."""
    command = [sys.executable, "-I", "-B", str(folder / "test_font_reader.py"), "-v"]
    done = subprocess.run(command, capture_output=True, text=True, timeout=120)
    ran = re.search(r"^Ran (\d+) tests", done.stderr, re.MULTILINE)
    failed = re.findall(r"^(?:FAIL|ERROR): \w+ \(__main__\.([\w.]+)\)", done.stderr, re.MULTILINE)
    return int(ran.group(1)) if ran else 0, set(failed), done.returncode


def main():
    source = (HERE / "font_reader.py").read_text(encoding="utf-8")
    shown = 0
    with tempfile.TemporaryDirectory(dir=HERE, prefix="controls-") as name:
        folder = Path(name)
        tests = (HERE / "test_font_reader.py").read_text(encoding="utf-8")
        (folder / "test_font_reader.py").write_text(tests, encoding="utf-8")
        copy = folder / "font_reader.py"

        copy.write_text(source, encoding="utf-8")
        ran, failed, status = run(folder)
        print(f"untouched: {ran} ran, {len(failed)} failed, status {status}")
        if (ran, len(failed), status) != (TESTS, 0, 0):
            print("STOP: the untouched copy has to pass first")
            return 1

        for what, old, new, planned in CONTROLS:
            if source.count(old) != 1:
                print(f"STOP: {what}: its place is there {source.count(old)} times")
                return 1
            copy.write_text(source.replace(old, new), encoding="utf-8")
            ran, failed, status = run(folder)
            caught = ran == TESTS and status == 1 and planned in failed
            shown += caught
            print(f"{'caught' if caught else 'NOT SHOWN'}: {what}: {planned}, {len(failed)} failed")

    print(f"{shown} of {len(CONTROLS)} caught as planned")
    return 0 if shown == len(CONTROLS) else 1


if __name__ == "__main__":
    sys.exit(main())
