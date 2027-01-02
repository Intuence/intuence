#!/usr/bin/env python3
"""Can a key that comes while the firmware or our loader runs keep our system from coming (TASKS items 425 and
444)? Each start of the package gets one key at one moment, or none, and is held against a start without one.

usage: python3 -I early-keys.py --list
       python3 -I early-keys.py [--open] OUT QEMU PACKAGE SUM [START...]
OUT is a new folder's whole path, QEMU the real one's, PACKAGE the package's, and SUM its SHA-256. With
names of starts behind them only those are made, and always C0 and C1 before them. With --open nothing is
forecast for a start with a key, as on a computer where nobody has tried it: what counts is told, and C0 is
the measure.

This is for a package that goes on into the typing program (TASKS item 444). Its own machine has a keyboard, and
each start here has that machine. C0 gets no key, so it is the package as it is. C1 is the
control: there alone the firmware is told to wait, and Esc has to open its menu. F1 to F8, S1 and S2 get a key
from the firmware's time on. O1 to O3, E1 and E2 press one key once, as soon as the firmware has set the keyboard up.
L1 to L8 get a key in our loader's time, and K1 gets three while the kernel's checks run. Behind each of them comes N,
a start without a key in the same folder. It has to be as C0, since the firmware may have kept a setting.

K1's control is L4: there the same three keys restart the machine. Without that K1 says nothing.

The firmware writes into the package's record what it starts. Anything else there than in C0, before our
loader's first line, is told, also if it went away again by itself. A start that stands is pictured. Then its
keys are let go and one key is pressed as a tester would, Esc, and in E2 Enter.

Each start is `sh start.sh` as a tester types it, in a folder of its own that is unpacked anew. The start
file stays byte for byte. A small program of this script's stands before QEMU in its PATH and becomes the
real one. It leaves the machine as it is, and gives QEMU a control line on a socket, its trace into a
file, and no window. The start file still believes in a window. Behind the checks the typing program starts. It
gets no key, and still runs when a start is ended. Its page and the record's lines behind the checks have to be C0's:
so no earlier key reached it. Its cursor doesn't blink, so the same page gives the same picture.

Keys go by that control line, and a held one repeats. QEMU's trace says when the keyboard got a key, and
when software in the machine read a byte. Only the starts of this script are ended, by their own control
line or by their own process group. No window, no network, nothing outside OUT, and nothing is deleted.
Exit: 0 all as forecast, 1 something is not, or a finding is told, 2 it could not begin or go on.
"""

import datetime
import hashlib
import json
import os
import pathlib
import platform
import re
import shutil
import signal
import socket
import struct
import subprocess
import sys
import time
import zlib

# The kernel's last line about the checks, since TASKS item 444.
LAST = b"intuence-kernel: the checks have ended"
MARKS = {
    "loader": b" UEFI loader (build ",
    "leaves": b"exiting boot services",
    "kernel": b"intuence-kernel: ",
    "checks": b"begins: a Rust program in ring 3",
    "last": LAST,
}
# The one line behind the checks in a start that nobody disturbs: the typing program runs until the start is ended.
RUNS = "intuence-kernel: alpha: typing program: started"
OFF = ",i8042=off"
KEYBOARD, ENDS = ["ps2_keyboard_event", "pckbd_kbd_read_data"], "qemu_system_shutdown_request"
TRACED = [*KEYBOARD, ENDS]
# The time in front of a trace's line, as QEMU 11.2 writes it, and as older ones do behind their process number.
TIMES = [r"([0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9:]{8}\.[0-9]{6})Z ", r"[0-9]+@([0-9]+\.[0-9]{6}):"]
# How long a held key waits before it repeats, and how far its repeats lie apart; the same distance for one
# that repeats as a Mac's keyboard does by itself; and half a press of one that is pressed again and again. In
# seconds.
REPEATS_AFTER, REPEATS, SLOWLY, HALF = 0.5, 0.033, 0.09, 0.05
# After the loader's line a held key stays down so long. After the checks' last line the page is watched so
# long. A start without the loader's line so long after C0 had one is stuck. Then it gets the whole time.
STAYS, WATCHED, STUCK, WHOLE = 3.0, 6.0, 20.0, 60.0
# So long after a start is seen to stand, its keys are let go and Esc is pressed once.
STANDS = 5.0
# The longest that any start may take, and how much later than in C0 the loader may come.
LONGEST, LATER = 240.0, 2.0
# So long after its first output the firmware hears a key for sure, where it waits for one (C1).
READY = 1.0
CLOSED = "the window closed before it came"

ESC, ENTER, LETTER, F2 = ["esc"], ["ret"], ["a"], ["f2"]
THREE = ["ctrl", "alt", "delete"]
# Name, keys, how, from when on, until when, and the forecast. "same" is as C0. "later" is as C0 too, but our
# loader comes later, since the firmware reads the key's bytes, gives up and doesn't set the keyboard up. That
# is what a Mac showed on 2026-12-31. S1 and S2 are "same": by the time that the firmware first looks,
# fewer bytes wait than the 16 that the keyboard keeps, and with one and with four of them it went on at once.
# O1 to O3, L5 to L8 and K1 are what the same Mac showed on 2027-01-01 with QEMU 11.2.0. Another firmware can open
# another page at O3, E1 and E2, and then none of the three goes on by itself. With --open each start with a key is
# "open", which is no forecast. Its result, its rows on the terminal, its page and its lines behind the checks are
# held against C0's all the same.
STARTS = [
    ("C0", None, None, None, None, "result"),
    ("C1", ESC, "once", "ready", "never", "menu"),
    ("F1", ESC, "held", "answer", "loader+", "later"),
    ("F2", ESC, "again", "answer", "loader", "later"),
    ("F3", ENTER, "held", "answer", "loader+", "later"),
    ("F4", ENTER, "again", "answer", "loader", "later"),
    ("F5", LETTER, "held", "answer", "loader+", "later"),
    ("F6", F2, "again", "answer", "loader", "later"),
    ("F7", THREE, "once", "first", "loader", "same"),
    ("F8", THREE, "again", "answer", "loader", "later"),
    ("S1", ESC, "held as on a Mac", "answer", "loader+", "same"),
    ("S2", LETTER, "held as on a Mac", "answer", "loader+", "same"),
    ("O1", LETTER, "once", "listens", "never", "same"),
    ("O2", ENTER, "once", "listens", "never", "same"),
    ("O3", F2, "once", "listens", "never", "stands"),
    ("E1", ESC, "once", "listens", "never", "stands"),
    ("E2", ESC, "once", "listens", "never", "stands"),
    ("L1", ESC, "held", "loader", "kernel", "same"),
    ("L2", ENTER, "held", "loader", "kernel", "same"),
    ("L3", LETTER, "held", "loader", "kernel", "same"),
    ("L4", THREE, "once", "loader", "kernel", "restart"),
    ("L5", LETTER, "again", "loader", "kernel", "same"),
    ("L6", ESC, "again", "loader", "kernel", "same"),
    ("L7", F2, "again", "loader", "kernel", "same"),
    ("L8", THREE, "again", "loader", "kernel", "restart"),
    ("K1", THREE, "once", "checks", "never", "same"),
]
FIRST = ["C0", "C1"]
# A start that says something only if another one of the same run has restarted the machine.
CONTROL_OF = {"K1": "L4"}
# The key that is pressed once where a start stands. In the firmware's menu Enter takes the marked entry.
WAY_OUT = {"E2": ENTER}
# What the firmware writes of each thing that it starts.
FIRMWARE_STARTS = re.compile(rb'BdsDxe: starting (Boot[0-9A-F]{4} "[^"\r\n]*")')
# QEMU's current pointer, by a pattern for its name, at each of the three moments: QEMU's first answer, the
# firmware's first output, behind the checks. It must say that it gives places, as a tablet does, and not steps.
POINTERS = {"C0": r"(?!.*Virtio).*Tablet.*"}
MOMENTS = 3

STAND_IN = r'''#!{python} -I
import json, os, pathlib, subprocess, sys
here = pathlib.Path(__file__).resolve().parent
told = json.loads((here / "settings.json").read_text())
words = sys.argv[1:]
if "-machine" in words:
    at = words.index("-machine") + 1
    if words[at].count("{off}") != 1 or words.count("-display") != 1 or "-qmp" in words or "-boot" in words:
        sys.exit("the stand-in: this command line isn't the one that it knows")
    # The machine's own keyboard is switched off, and the package gives the controller as a device of its own.
    devices = [words[n + 1] for n, word in enumerate(words[:-1]) if word == "-device"]
    told_of = " ".join(words)
    if [devices.count(each) for each in ("qemu-xhci,id=usb", "usb-tablet,bus=usb.0", "i8042")] != [1, 1, 1] or told_of.count("i8042") != 2 or told_of.count("tablet") != 1:
        sys.exit("the stand-in: this start file has another keyboard or another tablet than the one that it knows")
    words[words.index("-display") + 1] = "none"
    words += ["-qmp", "unix:" + told["socket"] + ",server=on,wait=off", "-msg", "timestamp=on", "-D", told["trace"]]
    for name in told["traced"]:
        words += ["-trace", "enable=" + name]
    if told["wait"]:
        words += ["-boot", "menu=on,splash-time=20000"]
    (here / "command-line.json").write_text(json.dumps(words, indent=1))
elif words == ["-display", "help"]:
    # The start file wants a QEMU with a window, as a tester has one. No window comes from this one in any case.
    said = subprocess.run([told["real"], *words], capture_output=True, text=True).stdout
    print(said, end="", flush=True)
    if not {"cocoa", "gtk", "sdl"} & set(said.split()):
        print("gtk", flush=True)
        (here / "no-window.txt").write_text("this QEMU has no window of its own\n")
    sys.exit(0)
os.execv(told["real"], [told["real"], *words])
'''


def say(words):
    print(words, flush=True)


def stop(words):
    say("STOP: " + words)
    sys.exit(2)


class Gone(Exception):
    """QEMU's control line is closed."""


class Control:
    """QEMU's control line. Each answer and each report of its own is kept with the time it came."""

    def __init__(self, path, until, alive):
        self.said, self.rest, self.number, self.answers, self.refused = [], b"", 0, {}, []
        while True:
            self.line = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            try:
                self.line.connect(str(path))
                break
            except OSError:
                self.line.close()
                if time.time() > until or not alive():
                    raise Gone from None
                time.sleep(0.002)
        self.line.setblocking(False)
        self.ask("qmp_capabilities")

    def read(self):
        """Takes in all that has come. The line counts as closed only once that is read."""
        closed = False
        while not closed:
            try:
                more = self.line.recv(65536)
            except BlockingIOError:
                break
            except OSError:
                more = b""
            closed = not more
            self.rest += more
        *whole, self.rest = self.rest.split(b"\n")
        for line in filter(None, (line.strip() for line in whole)):
            words = json.loads(line)
            if "event" in words:
                self.said.append((time.time(), words["event"], words.get("data", {})))
            elif "id" in words:
                self.answers[words["id"]] = words
                if "error" in words:
                    self.refused.append(words["error"].get("desc", "an error"))
        if closed:
            raise Gone

    def send(self, *commands):
        """Several commands in one breath. Gives the number of the last one."""
        text = b""
        for name, given in commands:
            self.number += 1
            text += json.dumps({"execute": name, "arguments": given or {}, "id": self.number}).encode() + b"\n"
        self.line.setblocking(True)
        try:
            self.line.sendall(text)
        except OSError:
            raise Gone from None
        finally:
            self.line.setblocking(False)
        return self.number

    def ask(self, name, given=None, limit=5.0):
        number, until = self.send((name, given)), time.time() + limit
        while number not in self.answers:
            self.read()
            if time.time() > until:
                return None
            time.sleep(0.0005)
        return self.answers[number].get("return")


def pressed(codes, down):
    events = [{"type": "key", "data": {"down": down, "key": {"type": "qcode", "data": code}}} for code in codes]
    return "input-send-event", {"events": events}


class Keys:
    """The keys of one start: when each press and release went out."""

    def __init__(self, control, codes, how):
        self.control, self.codes, self.how = control, codes, how
        self.down, self.next, self.sent, self.over = False, None, [], False

    def turn(self, down, now):
        self.down = down
        self.sent.append((now, down))
        self.control.send(pressed(self.codes, down))

    def begin(self, now, before=()):
        self.down = True
        self.sent.append((now, True))
        self.control.send(*before, pressed(self.codes, True))
        self.next = now + {"held": REPEATS_AFTER, "held as on a Mac": REPEATS_AFTER, "again": HALF, "once": 2 * HALF, "slowly": 2 * HALF}[self.how]

    def go_on(self, now):
        if self.next is None or self.over or now < self.next:
            return
        if self.how.startswith("held"):
            self.turn(True, now)
            self.next = now + (REPEATS if self.how == "held" else SLOWLY)
        elif self.how == "once":
            self.turn(False, now)
            self.over = True
        else:
            self.turn(not self.down, now)
            self.next = now + (HALF if self.how == "again" else 2 * HALF if self.down else 1.0)

    def end(self, now):
        if self.next is not None and not self.over:
            if self.down:
                self.turn(False, now)
            self.over = True


def unpacked(package, top):
    top.mkdir()
    done = subprocess.run(["unzip", "-q", str(package), "-d", str(top)], check=False)
    folders = [path for path in top.iterdir() if path.is_dir()]
    if done.returncode != 0 or len(folders) != 1:
        stop("the package does not unpack into one folder")
    return folders[0]


def stand_in(top, real, wait):
    """The small program before QEMU, its settings, and a link to the real one's firmware lists."""
    folder = top / "before" / "bin"
    folder.mkdir(parents=True)
    program = folder / "qemu-system-x86_64"
    program.write_text(STAND_IN.replace("{python}", sys.executable).replace("{off}", OFF))
    program.chmod(0o755)
    # A socket's path has to be short.
    told = {"real": str(real), "socket": str(top / "q"), "trace": str(top / "trace.txt"), "wait": wait, "traced": HAS}
    (folder / "settings.json").write_text(json.dumps(told))
    lists = real.resolve().parent.parent / "share" / "qemu"
    if (lists / "firmware").is_dir():
        (top / "before" / "share").mkdir()
        (top / "before" / "share" / "qemu").symlink_to(lists)
    return folder, told


# The traces that this QEMU has, of those that are asked for. It says so itself, before the first start.
HAS = list(TRACED)


def time_of(line):
    for form in TIMES:
        found = re.match(form, line)
        if found:
            return float(found[1]) if "@" in form else datetime.datetime.fromisoformat(found[1] + "+00:00").timestamp()
    return None


def as_png(path):
    """The same picture beside it as a PNG, for a person."""
    data, parts, at = path.read_bytes(), [], 0
    while len(parts) < 4:
        end = at
        while data[end : end + 1] not in (b" ", b"\n", b""):
            end += 1
        parts.append(data[at:end])
        at = end + 1
    wide, high = int(parts[1]), int(parts[2])
    rows = b"".join(b"\0" + data[at + row * wide * 3 : at + (row + 1) * wide * 3] for row in range(high))

    def piece(kind, body):
        return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))

    head = struct.pack(">IIBBBBB", wide, high, 8, 2, 0, 0, 0)
    path.with_suffix(".png").write_bytes(b"\x89PNG\r\n\x1a\n" + piece(b"IHDR", head) + piece(b"IDAT", zlib.compress(rows)) + piece(b"IEND", b""))


def traced(path, loader=None):
    """The trace's lines, each with its time: when the keyboard got a key, and when a byte was read. Then the
    lines in which QEMU says why it ends, whole; and the bytes that were read before our loader's first line."""
    found, ends, early = {name: [] for name in KEYBOARD}, [], []
    text = path.read_text(encoding="utf-8", errors="replace") if path.is_file() else ""
    for line in text.splitlines():
        if ENDS in line:
            ends.append(line.strip())
        for name in KEYBOARD:
            if name in line:
                when = time_of(line)
                found[name].append(when)
                if name == KEYBOARD[1] and when and (loader is None or when < loader):
                    early.append(line.split()[-1])
    return found, ends, early


def one(out, real, package, plan, loader_by, usual=None, after=None):
    """Makes one start and gives all that it showed. `usual` is what the firmware started in C0. `after` is the
    start before this one, whose folder it then uses."""
    name, codes, how, begin, end, forecast = plan
    top = out / name
    if after:
        top.mkdir()
        folder = after["folder"]
    else:
        folder = unpacked(package, top)
    before, told = stand_in(top, real, forecast == "menu")
    seen = {"name": name, "marks": {}, "late": False, "stuck": False, "ended": "by itself", "pictures": [], "mice": [], "folder": folder, "out": None}
    seen["way"] = WAY_OUT.get(name.split("-")[0], ESC)
    terminal, record = top / "terminal.txt", folder / "intuence-log.txt"
    older = record.read_bytes() if record.is_file() else None
    settings = {**os.environ, "PATH": f"{before}:{os.environ['PATH']}"}
    with open(terminal, "wb") as said:
        start = subprocess.Popen(
            ["sh", "start.sh"], cwd=folder, env=settings, stdin=subprocess.DEVNULL, stdout=said, stderr=said, start_new_session=True
        )
    began = time.time()
    data, control, keys, marks, picture_at = b"", None, None, seen["marks"], began
    file, stood, heard, other_at = None, None, None, None

    def started():
        """What the firmware says that it started, up to our loader's first line."""
        return [each.decode("ascii", "replace") for each in FIRMWARE_STARTS.findall(data.split(MARKS["loader"])[0])]

    def listens(now):
        """Marks when the firmware has set the keyboard up: by the trace, 10 ms after the answer to its test."""
        nonlocal heard
        text = pathlib.Path(told["trace"])
        if heard is None and text.is_file() and f"{KEYBOARD[1]} 0x55" in text.read_text(encoding="utf-8", errors="replace"):
            heard = now
        if heard is not None and now - heard >= 0.01:
            marks["listens"] = now

    def grow():
        nonlocal data, file
        if file is None and record.is_file():
            file = open(record, "rb")
        more = file.read() if file else b""
        if more:
            data += more
            now = time.time()
            marks.setdefault("first", now)
            for mark, words in MARKS.items():
                if mark not in marks and words in data:
                    marks[mark] = now

    def picture(what):
        path = top / f"{len(seen['pictures']) + 1:02}-{what}.ppm"
        if control.ask("screendump", {"filename": str(path)}) is not None:
            seen["pictures"].append((round(time.time() - began, 2), path.name))

    def mice(when):
        if name in POINTERS:
            said = control.ask("human-monitor-command", {"command-line": "info mice"})
            seen["mice"].append((when, said, control.ask("query-mice")))

    try:
        control = Control(told["socket"], began + 30, lambda: start.poll() is None)
        marks["answer"] = time.time()
        mice("QEMU's first answer")
        if codes:
            keys = Keys(control, codes, how)
        asked_first, pictured = False, set()
        while start.poll() is None:
            grow()
            control.read()
            now = time.time()
            if "first" in marks and not asked_first:
                asked_first = True
                mice("the firmware's first output")
            if "first" in marks and "ready" not in marks and now - marks["first"] >= READY:
                marks["ready"] = now
            if begin == "listens" and "listens" not in marks:
                listens(now)
                if "loader" in marks:
                    seen["late"] = True
                    break
            if usual is not None and "loader" not in marks and other_at is None and any(each not in usual for each in started()):
                other_at = now
            if other_at and "loader" not in marks and "other" not in pictured and now - other_at >= 0.2:
                pictured.add("other")
                picture("what-the-firmware-started")
            if keys and keys.next is None and begin in marks:
                if begin != "loader":
                    keys.begin(now)
                else:
                    control.ask("stop")
                    time.sleep(0.01)
                    grow()
                    if "leaves" in marks:
                        seen["late"] = True
                        break
                    keys.begin(time.time(), before=[("cont", None)])
            if keys:
                keys.go_on(now)
                over = {"loader+": marks.get("loader", now) + STAYS, "loader": marks.get("loader", now + 1), "kernel": marks.get("kernel", now + 1)}
                if end != "never" and end.rstrip("+") in marks and now >= over[end]:
                    keys.end(now)
            for mark in ("loader", "kernel"):
                if mark in marks and mark not in pictured and not (begin == "loader" and mark == "loader"):
                    pictured.add(mark)
                    picture(mark)
            if "loader" not in marks:
                if now - picture_at >= 1.0 and now - began < 30:
                    picture_at = now
                    picture("before-the-loader")
                if loader_by and now - marks["answer"] > loader_by + STUCK:
                    if not seen["stuck"] or now - picture_at >= 10.0:
                        stood = stood or now
                        seen["stuck"] = True
                        picture_at = now
                        picture("stuck")
                    if forecast != "menu" and seen["out"] is None and now - stood > STANDS:
                        # As a tester would: nothing held any more, and one key once.
                        if keys:
                            keys.end(now)
                        picture("before-the-way-out")
                        control.send(pressed(seen["way"], True))
                        time.sleep(2 * HALF)
                        control.send(pressed(seen["way"], False))
                        seen["out"] = time.time()
                    if now - marks["answer"] > WHOLE:
                        break
            if "last" in marks and now - marks["last"] > WATCHED:
                picture("behind-the-checks")
                mice("its end, behind the checks")
                break
            if now - began > LONGEST:
                seen["ended"] = "at its limit"
                break
            time.sleep(0.0005 if "kernel" not in marks else 0.02)
        if start.poll() is None:
            if seen["ended"] == "by itself":
                seen["ended"] = "by this script, as closing the window does"
            if keys:
                keys.end(time.time())
            control.ask("quit")
    except Gone:
        # QEMU has ended, and the start file sees to the rest.
        pass
    try:
        seen["status"] = start.wait(timeout=40)
    except subprocess.TimeoutExpired:
        os.killpg(start.pid, signal.SIGTERM)
        seen["status"], seen["ended"] = start.wait(timeout=20), "by a signal, since it didn't end"
    # Without a control line no machine ran, and the record in the folder can be the older start's.
    if control:
        grow()
        # What QEMU said last can still stand on the line, whoever ended it.
        try:
            control.read()
        except Gone:
            pass
        # Under this start's own name, since a later one in the same folder moves the record on.
        for file_name in ("intuence-log.txt", "run/qemu-said.txt"):
            if (folder / file_name).is_file():
                shutil.copyfile(folder / file_name, top / f"kept-{pathlib.Path(file_name).name}")
    kept_as = folder / "intuence-log-before.txt"
    seen["kept"] = None if older is None else kept_as.is_file() and kept_as.read_bytes() == older
    reports = control.said if control else []
    seen["reports"] = [(event, given.get("reason")) for _, event, given in reports if event in ("SHUTDOWN", "RESET")]
    seen["refused"] = control.refused if control else ["no control line"]
    seen["sent"] = keys.sent if keys else []
    text = data.decode("utf-8", "replace").replace("\r", "")
    result = re.findall(r"^intuence-kernel: alpha: RESULT: (.*)$", text, re.M)
    seen["result"] = result[0] if result else None
    seen["terminal"] = terminal.read_text(encoding="utf-8", errors="replace")
    seen["trace"], seen["ends"], first_looks = traced(pathlib.Path(told["trace"]), marks.get("loader"))
    # The firmware's own set-up of the controller begins with a test, and the answer to that is 0x55.
    seen["firmware"] = {"bytes": len(first_looks), "set up": "0x55" in first_looks}
    seen["took"] = marks["loader"] - marks["answer"] if "loader" in marks and "answer" in marks else None
    for _, file_name in seen["pictures"]:
        as_png(top / file_name)
    last_picture = [file_name for _, file_name in seen["pictures"] if file_name.endswith("behind-the-checks.ppm")]
    seen["page"] = hashlib.sha256((top / last_picture[0]).read_bytes()).hexdigest() if last_picture else None
    seen["behind"] = [line.strip() for line in text.split(LAST.decode())[-1].splitlines() if line.strip()] if "last" in marks else None
    words = before / "command-line.json"
    words = json.loads(words.read_text()) if words.is_file() else []
    seen["machine"] = words[words.index("-machine") + 1] if words else "none"
    seen["window"] = (before / "no-window.txt").is_file()
    seen["starts"] = started()
    kept = {key: value for key, value in seen.items() if key != "terminal"}
    (top / "seen.json").write_text(json.dumps(kept, indent=1, default=str))
    return seen


def between(times, marks, first, last):
    begin, end = marks.get(first), marks.get(last)
    if begin is None:
        return 0
    return sum(1 for when in times if when is not None and when >= begin and (end is None or when < end))


# The start file's last words before the machine's end, on the pointer. They stand in each start with a window.
POINTER_WORDS = r"press [^\n]* and G together, at any time\."


def rows_of(terminal):
    """The start file's rows from where its last word on the pointer ends: what it says of the machine's end."""
    return re.split(POINTER_WORDS, terminal)[-1]


# What the start file says in a window that is gone before the result, since it can't tell somebody's closing of it from
# a restart by the three keys: these rows, right behind one another (TASKS item 425). Start files from before
# 2027-01-02 have only the first two.
AFTER_A_RESTART = [
    "There is no result, because the window closed before it came.",
    "If you closed it to leave, nothing is wrong.",
    "Ctrl, Alt and Delete can restart the simulated computer, and the window closes.",
    "If you pressed them, please start it again.",
]


def says_in_turn(terminal, rows):
    """Whether these rows stand there right behind one another, each whole."""
    there = [row.strip() for row in rows_of(terminal).splitlines()]
    return any(there[at:at + len(rows)] == rows for at in range(len(there)))


def words_of(terminal):
    """The same without their numbers, to hold two starts against each other."""
    return re.sub(r"[0-9]+", "N", rows_of(terminal))


def judge(plan, seen, control):
    """What isn't as forecast, and what is a finding whatever was forecast."""
    name, codes, _, begin, _, forecast = plan
    marks, wrong, findings = seen["marks"], [], []
    if seen["refused"]:
        wrong.append(f"QEMU refused a command: {seen['refused'][:2]}")
    arrived, read = (seen["trace"][name] for name in KEYBOARD)
    if any(when is None for when in arrived + read):
        wrong.append("the trace's lines have no time")
    if seen["kept"] is False:
        wrong.append("the record of the start before it isn't kept as intuence-log-before.txt")
    if codes and not set(KEYBOARD) <= set(HAS):
        seen["read"] = "this QEMU has no trace that says whether they arrived"
    elif codes:
        first, last = {"loader": ("loader", "leaves"), "checks": ("checks", "last")}.get(begin, ("answer", "loader"))
        if between(arrived, marks, first, last) == 0:
            wrong.append("the keyboard got no key in its moment, by the trace")
        more = between(read, marks, first, last) - (between(control["trace"][KEYBOARD[1]], control["marks"], first, last) if control else 0)
        seen["read"] = f"{between(arrived, marks, first, last)} keyboard events, and {more} bytes more read in that time than without a key"
    if seen["stuck"] and "loader" not in marks:
        findings.append(f"OUR SYSTEM DOESN'T COME: no line of the loader in {WHOLE:.0f} s")
    way = "Enter" if seen["way"] == ENTER else "Esc"
    if seen["out"] and "loader" in marks:
        stood = seen["out"] - marks["answer"]
        findings.append(f"THE START STOOD for {stood:.1f} s, and our loader came {marks['loader'] - seen['out']:.1f} s after {way} was pressed once")
    elif seen["out"]:
        findings.append(f"our loader did not come after {way} was pressed once either")
    if control and [each for each in seen["starts"] if each not in control["starts"]]:
        findings.append(f"THE FIRMWARE STARTED SOMETHING ELSE before our loader: {', '.join(seen['starts'])}; in C0 {', '.join(control['starts'])}")
    restarted = ("SHUTDOWN", "guest-reset") in seen["reports"]
    if restarted:
        findings.append("a key restarted the machine, and QEMU ended")
    elif seen["ended"] == "by itself":
        findings.append(f"QEMU ENDED BY ITSELF, and not by a restart that it reports: reports {seen['reports']}, trace {seen['ends']}")
    if seen["ended"] == "by itself" and CLOSED in seen["terminal"]:
        findings.append("the terminal says that the window closed, and nobody closed one")
    if forecast == "restart":
        if not restarted or seen["status"] != 1:
            wrong.append(f"no restart: reports {seen['reports']}, status {seen['status']}")
        if restarted and not says_in_turn(seen["terminal"], AFTER_A_RESTART):
            wrong.append("the terminal doesn't say that these keys can restart the computer, and what to do then")
        return wrong, findings
    if forecast == "open" and seen["ended"] == "by itself":
        return wrong, findings
    if forecast == "menu":
        if "loader" in marks:
            wrong.append("the loader began, so no menu held the firmware")
        return wrong, []
    if forecast == "result" and len(re.findall(POINTER_WORDS, seen["terminal"])) != 1:
        wrong.append("the start file's words on the pointer aren't there once, so nothing below them could be held against another start")
    if forecast == "result" and (seen["behind"] != [RUNS] or not seen["page"]):
        wrong.append(f"behind the checks the record has {seen['behind']}, and the page {'was' if seen['page'] else 'was not'} pictured: the typing program has to run there, or nothing shows whether a key reached it")
    if not seen["result"] or "last" not in marks:
        wrong.append(f"no whole result; it ended {seen['ended']}")
    if len(seen["mice"]) != (MOMENTS if name in POINTERS else 0):
        findings.append(f"the pointer was asked for {len(seen['mice'])} times")
    for when, said, listed in seen["mice"]:
        current = [(mouse.get("name", ""), mouse.get("absolute")) for mouse in listed or [] if mouse.get("current")]
        if not said or len(current) != 1 or not re.fullmatch(POINTERS[name], current[0][0]) or current[0][1] is not True:
            findings.append(f"at {when}, QEMU's current pointer is {[each[0] for each in current]}, and that isn't this machine's tablet")
    if forecast == "stands" and not (seen["out"] and "loader" in marks):
        wrong.append("the start did not stand and go on")
    if forecast in ("same", "later", "open", "stands") and control:
        for what in ("result", "status"):
            if seen[what] != control[what]:
                wrong.append(f"the {what} is {seen[what]!r}, and C0's is {control[what]!r}")
        if words_of(seen["terminal"]) != words_of(control["terminal"]):
            wrong.append("the terminal has other rows than C0's")
        if seen["behind"] != control["behind"]:
            wrong.append(f"behind the checks the record has {seen['behind']}, and C0's has {control['behind']}")
        if seen["page"] != control["page"]:
            wrong.append("THE TYPING PROGRAM'S PAGE IS ANOTHER ONE than C0's" if seen["page"] else "the typing program's page wasn't pictured")
        later = seen["took"] is None or seen["took"] > control["took"] + LATER
        if forecast in ("same", "later") and later != (forecast == "later"):
            wrong.append(f"the loader came after {seen['took']} s, and in C0 after {control['took']} s")
        if forecast in ("same", "later") and set(KEYBOARD) <= set(HAS) and seen["firmware"]["set up"] == (forecast == "later"):
            wrong.append(f"the firmware {'set' if seen['firmware']['set up'] else 'did not set'} the keyboard up")
    return wrong, findings


def told_of(seen, wrong, findings, control):
    marks = seen["marks"]
    say(f"   the machine: {seen['machine']}" + ("; this QEMU has no window of its own, and the start file was told that it has" if seen["window"] else ""))
    times = ", ".join(f"{mark} {marks[mark] - marks['answer']:.2f}" for mark in ("first", "loader", "leaves", "kernel", "last") if mark in marks and "answer" in marks)
    say(f"   seconds from QEMU's first answer: {times or 'nothing came'}")
    if control and control is not seen and seen["took"] is not None:
        say(f"   our loader came {seen['took'] - control['took']:+.2f} s against C0")
    if seen["sent"]:
        say(f"   keys: {len(seen['sent'])} presses and releases sent; {seen.get('read', '')}")
    say(f"   the firmware read {seen['firmware']['bytes']} bytes before our loader, and {'set' if seen['firmware']['set up'] else 'did not set'} the keyboard up")
    say(f"   ended {seen['ended']}, status {seen['status']}, reports {seen['reports']}; {seen['result'] or 'no result'}")
    say(f"   before our loader the firmware says that it started: {', '.join(seen['starts']) or 'nothing that it names'}")
    say(f"   QEMU's trace on its end: {seen['ends']}")
    for when, said, _ in seen["mice"]:
        say(f"   info mice, at {when}:")
        for line in (said or "no answer").splitlines():
            say("      " + line.strip())
    if seen["kept"]:
        say("   the record of the start before it is kept, byte for byte")
    if wrong or findings:
        for line in [line for line in rows_of(seen["terminal"]).splitlines() if line.strip()]:
            say("   the terminal: " + line)
        say(f"   pictures: {', '.join(f'{file} at {when} s' for when, file in seen['pictures'])}")
    for words in findings:
        say("   FINDING: " + words)
    say("   " + ("as forecast" if not wrong else "NOT AS FORECAST: " + "; ".join(wrong)))


def main(given):
    if given == ["--list"]:
        for name, codes, how, begin, end, forecast in STARTS:
            say(f"{name}: " + (f"{'+'.join(codes)}, {how}, from {begin} until {end}" if codes else "no key") + f": {forecast}")
        return 0
    known = given[:1] != ["--open"]
    given = given if known else given[1:]
    if len(given) < 4 or given[0].startswith("-"):
        stop("usage: --list, or [--open] OUT QEMU PACKAGE SUM [START...]")
    out, real, package = pathlib.Path(given[0]), pathlib.Path(given[1]), pathlib.Path(given[2])
    only = given[4:]
    if any(name not in [plan[0] for plan in STARTS] for name in only):
        stop("there is no such start")
    if hashlib.sha256(package.read_bytes()).hexdigest() != given[3]:
        stop("the package has another hash")
    if len(str(out)) > 80:
        stop("the folder's path is too long for a socket in it")
    out.mkdir()
    say(time.strftime("%Y-%m-%d %H:%M:%SZ", time.gmtime()))
    version = subprocess.run([str(real), "--version"], capture_output=True, text=True, check=False).stdout.splitlines()
    say(f"{platform.system()} {platform.machine()}, Python {platform.python_version()}, {version[0] if version else 'a QEMU that names no version'}")
    names = subprocess.run([str(real), "-trace", "help"], capture_output=True, text=True, check=False)
    names = set((names.stdout + names.stderr).split())
    HAS[:] = [name for name in TRACED if name in names]
    say("QEMU's traces: " + (", ".join(HAS) or "none") + ("" if HAS == TRACED else "; it doesn't have " + ", ".join(name for name in TRACED if name not in HAS)))
    say("the forecasts are those of the project's Mac" if known else "open: nothing is forecast for a start with a key, and C0 is the measure")
    control, latest, otherwise, found, restarted = None, None, [], [], set()
    only += [CONTROL_OF[name] for name in only if name in CONTROL_OF and CONTROL_OF[name] not in only]

    def make(plan, after=None):
        nonlocal control, latest
        for turn in range(1, 4):
            name = plan[0] if turn == 1 else f"{plan[0]}-{turn}"
            say(f"== {name}, {time.strftime('%H:%M:%SZ', time.gmtime())}")
            seen = latest = one(out, real, package, (name, *plan[1:]), control["took"] if control else None, control["starts"] if control else None, after)
            if not seen["late"]:
                break
            say("   the key would have come after the loader's time; the start is made again")
        wrong, findings = judge(plan, seen, control)
        if seen["late"]:
            wrong.append("three times too late for the loader's time")
        if plan[0] == "C0" and not wrong:
            control = seen
        if ("SHUTDOWN", "guest-reset") in seen["reports"]:
            restarted.add(plan[0])
        if plan[0] in CONTROL_OF and CONTROL_OF[plan[0]] not in restarted:
            wrong.append(f"{CONTROL_OF[plan[0]]}, its control, did not restart the machine in this run, so this start says nothing")
        told_of(seen, wrong, findings, control)
        if wrong:
            otherwise.append(name)
        if findings:
            found.append(name)
        return not wrong and not findings

    for plan in STARTS:
        if only and plan[0] not in only and plan[0] not in FIRST:
            continue
        if plan[3] == "listens" and KEYBOARD[1] not in HAS:
            say(f"== {plan[0]} is not made: this QEMU has no trace that says when the firmware listens")
            continue
        if not known and plan[0] not in FIRST:
            plan = (*plan[:5], "open")
        make(plan)
        if plan[0] == "C1" and "C1" in otherwise and not known:
            # The others still show whether a start stands or ends, and by the trace whether the firmware read the key.
            say("C1 ISN'T RIGHT: Esc held no menu here, though the firmware was told to wait. So a start below that opens")
            say("none doesn't show that this firmware has none for a key. Everything else in its row still counts.")
        elif plan[0] in FIRST and plan[0] in otherwise:
            stop(f"{plan[0]} isn't right, so no other start would say anything")
        if plan[0] not in FIRST:
            make((f"N-after-{plan[0]}", None, None, None, None, "same"), latest)
    say(time.strftime("%H:%M:%SZ", time.gmtime()))
    say("all as forecast" if not otherwise else "not as forecast: " + ", ".join(otherwise))
    say("no finding" if not found else "FINDINGS in: " + ", ".join(found))
    return 1 if otherwise or found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
