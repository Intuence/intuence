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

What is told for each: which keys the machine's keyboard got, by QEMU's trace; how many bytes the keyboard's check
counted, and how often it was tried again, by its own line in the record; the result; and what the terminal says. A
result or a word on the terminal that isn't W0's is a finding, and so is a second try.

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

KEYS = "57203e221ef3327a50ee260cb0a1cdd93d6fc48a136caf90d771767215d71f7d"
TITLE = "Intuence Operating System"
# The record's line that begins each moment: one of the checks in the middle, and the keyboard's own.
MIDDLE, CHECK = b"begins: a Rust program in ring 3", b"begins: keyboard"
# Name, the keys as xdotool names them, and the moment.
STARTS = [
    ("W0", None, None),
    ("W1", "a", CHECK),
    ("W2", "ctrl+alt+plus", MIDDLE),
    ("W3", "ctrl+alt+plus", CHECK),
    ("W4", "ctrl+alt+g", MIDDLE),
    ("W5", "ctrl+alt+g", CHECK),
]
# The words of version 9's stand-in that take the window away. Here it stays.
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


def window(until, turn):
    """QEMU's own window, by its title, with the keyboard given to it."""
    while time.time() < until:
        status, found = xdotool("search", "--onlyvisible", "--name", TITLE)
        if status == 0 and found:
            # The last one: the same program can have a window inside another.
            if xdotool("windowfocus", "--sync", found[-1])[0] == 0:
                return found[-1]
        turn()
        time.sleep(0.05)
    return None


def one(keys, out, real, package, name, press, moment):
    """One start and what it showed."""
    top = out / name
    folder = keys.unpacked(package, top)
    before, told = keys.stand_in(top, real, True, False)
    seen = {"window": None, "pressed": None, "ended": "by itself", "picture": None}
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
            if press and seen["pressed"] is None and moment in data:
                seen["pressed"] = xdotool("key", "--clearmodifiers", press)[0] == 0
            time.sleep(0.01)
        picture = top / "last-page.ppm"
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
    trace = pathlib.Path(told["trace"])
    lines = trace.read_text(encoding="utf-8", errors="replace").splitlines() if trace.is_file() else []
    seen["got"] = [key_of(*each) for line in lines if "ps2_keyboard_event" in line for each in re.findall(r" (qcode|lnx) (\S+) down ([01])", line)]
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
    if usual:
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
