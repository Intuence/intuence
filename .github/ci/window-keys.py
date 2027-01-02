#!/usr/bin/env python3
"""Do the keys that belong to QEMU's own window on Linux reach the keyboard's own check, when somebody presses them
while the checks run (TASKS items 425 and 444)? Ctrl, Alt and plus make the window larger. Ctrl, Alt and G free the
pointer. Each comes as a real key press in the window, and not on QEMU's control line, which goes past it.

usage: xvfb-run -a -s '-screen 0 1920x1080x24' python3 -I window-keys.py KEYS OUT QEMU PACKAGE SUM
KEYS is early-keys.py, whose parts are used here as they are; it must have its hash. OUT is a new folder's whole
path, QEMU the real one's, PACKAGE the package's, and SUM its SHA-256. It needs a QEMU with a GTK window, a screen
that DISPLAY names (one in memory will do), and xdotool, which sends the key presses to that window.

Each start is `sh start.sh` as a tester types it, in a folder of its own that is unpacked anew, with the window that
the start file chooses. The start file stays byte for byte. A small program stands before QEMU in its PATH and
becomes the real one. It makes the machine with a keyboard, and gives QEMU a control line and a trace.

  W0         no key: the measure for all others
  W1         the letter A, in the keyboard's check. The control: it must arrive, by QEMU's trace, so that a key
             press in the window is seen at all
  W2 and W3  Ctrl, Alt and plus: in the middle of the checks, and in the keyboard's check
  W4 and W5  Ctrl, Alt and G: the same
  W6         while the typing program runs, as the start file tells a tester: a word, then Ctrl, Alt and plus, Ctrl, Alt
             and minus, and Ctrl, Alt and G. Then one letter more, and Backspace
  W9         the control for W7 and W8: Ctrl and Alt are held down on QEMU's control line, which the window doesn't see,
             and Delete alone is pressed in the window. The system has to take the screen back from the program
  W7         a word, then Ctrl, Alt and G, a click back into the window, and Delete alone
  W8         a word, then Ctrl and Alt held down in the window, another window gets the keyboard, both are let go there,
             and QEMU's window gets the keyboard back. Then Delete alone

What is told for each: which keys the machine's keyboard got, by QEMU's trace; how many bytes the keyboard's check
counted, and how often it was tried again, by its own line in the record; the result; and what the terminal says. A
result or a word on the terminal that isn't W0's is a finding, and so is a second try, or another line behind the checks
in the record.

In W6 to W9 the machine's own screen is pictured behind each step. The window's size doesn't change that picture, and the
program's cursor doesn't blink, so the same page gives the same picture, byte for byte. The word's first letter is the
control: it has to change the page. In W6 to W8 the page behind each step has to be the word's. One letter more has
to change it, and Backspace has to bring the word's page back. So one sign came with that letter, and none before it.
The window's size is told and not judged. In W7 and W8 the Delete key does nothing in the program, and the system must not
take the screen back: it does that for Ctrl, Alt and Delete together, and here only Delete is down.

WHAT "ANOTHER WINDOW" IS HERE: the screen is only memory and has no window manager. The other window belongs to a second
QEMU without a machine, which this script starts and ends. It gets the keyboard by X's own call. So W8 shows what QEMU's
window does when it loses the keyboard with two keys down. It doesn't show a real desktop, which can take these keys for
itself, change windows by keys of its own, or use Wayland in place of X. And nobody's hand pressed anything.

No network, nothing outside OUT but what QEMU and the screen in memory keep for themselves, and nothing is deleted.
Exit: 0 every start as W0, 1 a finding, 2 it could not begin or go on.
"""

import hashlib
import importlib.util
import os
import pathlib
import re
import shutil
import subprocess
import sys
import time

KEYS = "42c61852e2947e05eb42f3c603aaca9c5d7a28be17a8bc4992d49cb7222bcfbd"
TITLE = "Intuence Operating System"
# The record's line that begins each moment: one of the checks in the middle, the keyboard's own, and the typing program.
MIDDLE, CHECK, RUNS = b"begins: a Rust program in ring 3", b"begins: keyboard", b"intuence-kernel: alpha: typing program: started"
# The word that W6 to W9 type first, the letter more, and how it is taken back, as xdotool names the keys.
WORD, MORE, BACK = "hello", "x", "BackSpace"
# What each of them does with the word on the page, step by step: a key press by its name, or one of three other things.
CLICKS, LEAVES, HOLDS = "a click into the window", "leaving the window with Ctrl and Alt down", "Ctrl and Alt held on the control line"
STEPS = {
    "W6": ["ctrl+alt+plus", "ctrl+alt+minus", "ctrl+alt+g"],
    "W7": ["ctrl+alt+g", CLICKS, "Delete"],
    "W8": [LEAVES, "Delete"],
    "W9": [HOLDS, "Delete"],
}
# What the record says when the system has taken the screen and the keys back from the program.
TAKEN = "intuence-kernel: alpha: typing program: taken back"
# The other window of W8, by its title.
OTHER = "another window of this test"
# So long after a press the page is looked at. It has settled once two looks this far apart are the same.
THINKS, STILL, SETTLES = 1.0, 0.3, 20.0
# Name, the keys as xdotool names them, and the moment.
STARTS = [
    ("W0", None, None),
    ("W1", "a", CHECK),
    ("W2", "ctrl+alt+plus", MIDDLE),
    ("W3", "ctrl+alt+plus", CHECK),
    ("W4", "ctrl+alt+g", MIDDLE),
    ("W5", "ctrl+alt+g", CHECK),
    ("W6", "a word, and the window's own keys behind it", RUNS),
    ("W9", "a word, and Delete with Ctrl and Alt held", RUNS),
    ("W7", "a word, the keys that free the pointer, and Delete", RUNS),
    ("W8", "a word, another window with two keys down, and Delete", RUNS),
]
# A start that says nothing if the other one isn't right.
CONTROL_OF = {"W7": "W9", "W8": "W9"}
# The words of the key script's stand-in that take the window away. Here it stays.
HIDES = '    words[words.index("-display") + 1] = "none"\n'
COUNTED = rb"([0-9]+) bytes from the controller, tried again ([0-9]+) times"
LONGEST = 600.0
# The keys of these starts by Linux's numbers, for a reader.
LINUX = {"13": "=", "29": "left Ctrl", "30": "A", "34": "G", "42": "left Shift", "54": "right Shift", "56": "left Alt", "78": "the pad's +"}

say = print


def key_of(kind, number, down):
    """A key in QEMU's trace. Newer versions give Linux's number of it, and older ones a number of QEMU's own."""
    name = LINUX.get(number, f"key {number}") if kind == "lnx" else f"QEMU's key {number}"
    return f"{name} {'down' if down == '1' else 'up'}"


def xdotool(*words):
    done = subprocess.run(["xdotool", *words], capture_output=True, text=True, timeout=20, check=False)
    return done.returncode, done.stdout.split()


def window(until, turn, title=TITLE):
    """A window by its title, QEMU's own if none is given, with the keyboard given to it."""
    while time.time() < until:
        status, found = xdotool("search", "--onlyvisible", "--name", title)
        if status == 0 and found:
            # The last one: the same program can have a window inside another.
            if xdotool("windowfocus", "--sync", found[-1])[0] == 0:
                return found[-1]
        turn()
        time.sleep(0.05)
    return None


def keys_in(trace):
    """Each key that the machine's keyboard got, by QEMU's trace."""
    lines = trace.read_text(encoding="utf-8", errors="replace").splitlines() if trace.is_file() else []
    return [key_of(*each) for line in lines if "ps2_keyboard_event" in line for each in re.findall(r" (qcode|lnx) (\S+) down ([01])", line)]


def leaving(ours, real, turn):
    """Ctrl and Alt go down in QEMU's window, another window gets the keyboard, both are let go there, and QEMU's window gets
    it back. Gives whether each step was taken."""
    other = subprocess.Popen([str(real), "-machine", "none", "-nodefaults", "-display", "gtk", "-name", OTHER], stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        theirs = window(time.time() + 20, turn, OTHER)
        if not theirs or theirs == ours:
            return False
        steps = [("windowfocus", "--sync", ours), ("keydown", "ctrl"), ("keydown", "alt"), ("windowfocus", "--sync", theirs), ("keyup", "alt"), ("keyup", "ctrl"), ("windowfocus", "--sync", ours)]
        taken = True
        for step in steps:
            taken = xdotool(*step)[0] == 0 and taken
            time.sleep(STILL)
        return taken
    finally:
        other.terminate()
        other.wait(timeout=20)


def typed(keys, control, top, trace, window, turn, name, real):
    """The steps of W6 to W9 in a program that runs. Gives the picture behind each, and for each press whether xdotool took
    it, which keys the keyboard got, and the window's size behind it."""
    pages, presses = [], []

    def look(what):
        path, before, until = top / f"step-{len(pages) + 1:02}.ppm", None, time.time() + SETTLES
        while time.time() < until:
            turn()
            now = path.read_bytes() if control.ask("screendump", {"filename": str(path)}) is not None else None
            if now is not None and now == before:
                keys.as_png(path)
                pages.append((what, hashlib.sha256(now).hexdigest()))
                return
            before = now
            time.sleep(STILL)
        pages.append((what, None))

    def press(key):
        got = len(keys_in(trace))
        if key == CLICKS:
            taken = xdotool("mousemove", "--window", window, "200", "200", "click", "1")[0] == 0
        elif key == LEAVES:
            taken = leaving(window, real, turn)
        elif key == HOLDS:
            control.send(keys.pressed(["ctrl", "alt"], True))
            taken = True
        else:
            taken = xdotool("key", "--clearmodifiers", key)[0] == 0
        time.sleep(THINKS)
        turn()
        size = dict(re.findall(r"(WIDTH|HEIGHT)=([0-9]+)", "\n".join(xdotool("getwindowgeometry", "--shell", window)[1])))
        presses.append((key, taken, keys_in(trace)[got:], f"{size.get('WIDTH', '?')} by {size.get('HEIGHT', '?')}"))

    look("empty")
    press(WORD[0])
    look("first-letter")
    for letter in WORD[1:]:
        press(letter)
    look("word")
    for key in STEPS[name]:
        press(key)
        look("behind " + key)
    if name == "W9":
        control.send(keys.pressed(["ctrl", "alt"], False))
        return pages, presses
    press(MORE)
    look("one-letter-more")
    press(BACK)
    look("and-taken-back")
    return pages, presses


def one(keys, out, real, package, name, press, moment):
    """One start and what it showed."""
    top = out / name
    folder = keys.unpacked(package, top)
    before, told = keys.stand_in(top, real, False)
    seen = {"window": None, "pressed": None, "ended": "by itself", "picture": None, "typed": None}
    terminal, record = top / "terminal.txt", folder / "intuence-log.txt"
    settings = {**os.environ, "PATH": f"{before}:{os.environ['PATH']}"}
    with open(terminal, "wb") as said:
        start = subprocess.Popen(["sh", "start.sh"], cwd=folder, env=settings, stdin=subprocess.DEVNULL, stdout=said, stderr=said, start_new_session=True)
    began, control, data, last = time.time(), None, b"", None

    def turn():
        nonlocal data, last
        if start.poll() is not None or time.time() - began > LONGEST:
            raise keys.Gone
        control.read()
        data = record.read_bytes() if record.is_file() else b""
        if last is None and keys.LAST in data:
            last = time.time()

    try:
        control = keys.Control(told["socket"], began + 30, lambda: start.poll() is None)
        seen["window"] = window(time.time() + 20, turn)
        while last is None or time.time() - last < keys.WATCHED:
            turn()
            if press and moment != RUNS and seen["pressed"] is None and moment in data:
                seen["pressed"] = xdotool("key", "--clearmodifiers", press)[0] == 0
            time.sleep(0.01)
        if moment == RUNS and RUNS in data and seen["window"]:
            seen["typed"] = typed(keys, control, top, pathlib.Path(told["trace"]), seen["window"], turn, name, real)
            seen["pressed"] = all(taken for _, taken, _, _ in seen["typed"][1])
        picture = top / "behind-the-checks.ppm"
        if control.ask("screendump", {"filename": str(picture)}) is not None:
            keys.as_png(picture)
        seen["ended"] = "by this script, as closing the window does"
        control.ask("quit")
    except keys.Gone:
        if start.poll() is None:
            seen["ended"] = "at its limit"
            if control:
                try:
                    control.ask("quit")
                except keys.Gone:
                    pass
    seen["status"] = start.wait(timeout=60)
    data = record.read_bytes() if record.is_file() else b""
    (top / "kept-intuence-log.txt").write_bytes(data)
    seen["got"] = keys_in(pathlib.Path(told["trace"]))
    seen["behind"] = [line.decode("ascii", "replace").strip() for line in data.split(keys.LAST)[-1].splitlines() if line.strip()] if keys.LAST in data else None
    seen["counted"] = [(int(b), int(t)) for b, t in re.findall(COUNTED, data)]
    results = re.findall(rb"^intuence-kernel: alpha: RESULT: ([^\r\n]*)", data, re.M)
    seen["result"] = results[0].decode("ascii", "replace") if results else None
    seen["terminal"] = terminal.read_text(encoding="utf-8", errors="replace")
    return seen


def judge(keys, name, press, seen, usual):
    wrong, findings = [], []
    if not seen["window"]:
        wrong.append("no window of QEMU's was found, so no key was pressed in one")
    if press and not seen["pressed"]:
        wrong.append("the keys were not pressed: the moment didn't come, or xdotool refused")
    if not press and seen["got"]:
        wrong.append(f"the keyboard got {seen['got'][:6]}, and nobody pressed a key")
    if name == "W1" and ([each.rsplit(" ", 1)[1] for each in seen["got"]] != ["down", "up"] or len({each.rsplit(" ", 1)[0] for each in seen["got"]}) != 1):
        wrong.append(f"THE CONTROL: not one letter arrived, down and up, but {seen['got'][:6]}, so the other starts say nothing")
    if name == "W0" and (not seen["result"] or len(seen["counted"]) != 1):
        wrong.append("no whole start")
    if name == "W0" and seen["behind"] != [RUNS.decode()]:
        wrong.append(f"behind the checks the record has {seen['behind']}, and not the one line that the typing program started")
    if name in STEPS:
        pages = dict(seen["typed"][0]) if seen["typed"] else {}
        got = {key: keyboard for key, _, keyboard, _ in seen["typed"][1]} if seen["typed"] else {}
        first = got.get(WORD[0], [])
        if len(pages) != (3 if name == "W9" else 5) + len(STEPS[name]) or None in pages.values():
            wrong.append(f"the page wasn't pictured behind each step: {[what for what, page in pages.items() if page is None] or 'the program had not started, or there was no window'}")
        elif pages["first-letter"] == pages["empty"] or len(first) != 2:
            wrong.append(f"THE CONTROL: the word's first letter did not come onto the page alone, and the keyboard got {first}, so nothing else here says anything")
        elif pages["word"] == pages["first-letter"]:
            wrong.append("the rest of the word did not come onto the page")
        elif name == "W9":
            if seen["behind"] != [RUNS.decode(), TAKEN] or pages["behind Delete"] == pages["word"]:
                wrong.append(f"THE CONTROL: with Ctrl and Alt held, Delete did not take the screen back. Behind the checks the record has {seen['behind']}")
        elif name == "W8" and sum(each.endswith(" down") for each in got.get(LEAVES, [])) < 2:
            wrong.append(f"Ctrl and Alt did not both go down in the machine before the window lost the keyboard: {got.get(LEAVES)}")
        else:
            if TAKEN in (seen["behind"] or []):
                findings.append("THE SCREEN WAS TAKEN BACK, and nobody pressed the three keys together")
            for key in STEPS[name]:
                if pages["behind " + key] != pages["word"]:
                    findings.append(f"THE PAGE IS ANOTHER ONE behind {key}")
            if pages["one-letter-more"] == pages["word"]:
                findings.append("THE PROGRAM TOOK NO LETTER MORE behind these keys")
            if pages["and-taken-back"] != pages["word"]:
                findings.append("one letter more and Backspace don't bring the word's page back")
    if name == "W9":
        # The program is gone at its end, so its record and its terminal aren't W0's.
        if usual and (seen["result"], seen["status"]) != (usual["result"], usual["status"]):
            wrong.append(f"another result: {seen['result']!r} with the status {seen['status']}, and W0's is {usual['result']!r} with {usual['status']}")
        return wrong, findings
    if usual:
        if seen["behind"] != usual["behind"]:
            findings.append(f"ANOTHER LINE BEHIND THE CHECKS in the record: {seen['behind']}")
        if (seen["result"], seen["status"]) != (usual["result"], usual["status"]):
            findings.append(f"ANOTHER RESULT: {seen['result']!r} with the status {seen['status']}, and W0's is {usual['result']!r} with {usual['status']}")
        if any(tries for _, tries in seen["counted"]):
            findings.append("the keyboard's check was tried again")
        if keys.words_of(seen["terminal"]) != keys.words_of(usual["terminal"]):
            findings.append("the terminal has other words than W0's")
    return wrong, findings


def main(given):
    if len(given) != 5 or given[0].startswith("-"):
        say("STOP: usage: KEYS OUT QEMU PACKAGE SUM")
        return 2
    path, out, real, package = map(pathlib.Path, given[:4])
    for file, digest in ((path, KEYS), (package, given[4])):
        if hashlib.sha256(file.read_bytes()).hexdigest() != digest:
            say(f"STOP: {file.name} has another hash")
            return 2
    spec = importlib.util.spec_from_file_location("early_keys", path)
    keys = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(keys)
    displays = subprocess.run([str(real), "-display", "help"], capture_output=True, text=True, check=False).stdout.split()
    names = subprocess.run([str(real), "-trace", "help"], capture_output=True, text=True, check=False)
    traces = set((names.stdout + names.stderr).split())
    for right, what in (
        (keys.STAND_IN.count(HIDES) == 1, "the stand-in isn't the one that this script knows"),
        ("gtk" in displays, "this QEMU has no GTK window"),
        (bool(os.environ.get("DISPLAY")), "no screen: DISPLAY is empty"),
        (bool(shutil.which("xdotool")), "there is no xdotool"),
        ("ps2_keyboard_event" in traces, "this QEMU has no trace that says which keys the keyboard got"),
        (len(str(out)) <= 80, "OUT is too long for a socket in it"),
    ):
        if not right:
            say(f"STOP: {what}")
            return 2
    keys.STAND_IN = keys.STAND_IN.replace(HIDES, "")
    keys.HAS[:] = ["ps2_keyboard_event"]
    out.mkdir()
    say(time.strftime("%Y-%m-%d %H:%M:%SZ", time.gmtime()) + f", {shutil.disk_usage(out).free // 2**30} GiB free")
    say(subprocess.run([str(real), "--version"], capture_output=True, text=True, check=False).stdout.splitlines()[0])
    usual, otherwise, found = None, [], []
    for name, press, moment in STARTS:
        say(f"== {name}, {time.strftime('%H:%M:%SZ', time.gmtime())}: {press or 'no key'}" + (f", at {moment.decode()!r}" if moment else ""), flush=True)
        seen = one(keys, out, real, package, name, press, moment)
        wrong, findings = judge(keys, name, press, seen, usual)
        if CONTROL_OF.get(name) in otherwise:
            wrong.append(f"{CONTROL_OF[name]}, its control, isn't right, so this start says nothing")
        if seen["typed"]:
            for key, taken, got, size in seen["typed"][1]:
                say(f"   {key}{'' if taken else ', which xdotool refused'}: the keyboard got {', '.join(got) or 'nothing'}; then the window is {size}")
            say(f"   the pages: {', '.join(f'{what} {page[:8] if page else None}' for what, page in seen['typed'][0])}")
        else:
            say(f"   the machine's keyboard got: {', '.join(seen['got']) or 'nothing'}")
        say(f"   the keyboard's check counted, and tried again: {', '.join(f'{b} bytes, {t} times' for b, t in seen['counted']) or 'no line on it'}")
        say(f"   ended {seen['ended']}, status {seen['status']}; {seen['result'] or 'no result'}")
        if findings or wrong:
            for line in [line for line in keys.rows_of(seen["terminal"]).splitlines() if line.strip()]:
                say("   the terminal: " + line)
        for words in findings:
            say("   FINDING: " + words)
        say("   " + ("as W0" if usual and not wrong and not findings else "the measure" if not wrong and not usual else "told above" if not wrong else "NOT RIGHT: " + "; ".join(wrong)), flush=True)
        if wrong:
            otherwise.append(name)
        if findings:
            found.append(name)
        if name in ("W0", "W1") and wrong:
            say(f"STOP: {name} isn't right, so no other start would say anything")
            return 2
        if name == "W0":
            usual = seen
    say(time.strftime("%H:%M:%SZ", time.gmtime()))
    say("no finding" if not found else "FINDINGS in: " + ", ".join(found))
    if otherwise:
        say("not right: " + ", ".join(otherwise))
    return 1 if otherwise or found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
