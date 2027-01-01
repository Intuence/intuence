"""What one page, one key and the most costly key cost in the typing program (TASKS items 444 and 445; budget row B28).
First figures, which judge nothing (ADR-0018 V9). For a control branch that is never merged.

Usage:
  python3 -I key-cost.py check
  python3 -I key-cost.py keys STARTS TEXT PACKAGE SUM

check   starts no QEMU and writes nothing: the reader of the strip, with its controls, and the small program in front of
        QEMU, which gets /bin/echo in place of the real one.
keys    STARTS starts (1 to 3) of the package around the typing program's twin. In each, one after the other:
          1. the first page, before any key: from the twin's start until the page is on the screen
          2. 20 letters on the empty page, each measured
          3. the same paragraph goes on to 4,050 letters, which are not measured
          4. 20 letters, 5 times Backspace and one Enter, each measured
        TEXT is "words" (short words with a space between them) or "one-word" (the same without the spaces).
PACKAGE is the whole path of the ZIP file, and SUM its SHA-256. RUNNER_TEMP has to name a folder. Everything is written
into a new folder there.

How a start goes: the package is unpacked into a new folder, and its own start.sh starts it, unchanged, with --software.
In front of QEMU stands key-cost-qemu.sh: no window opens, and QEMU takes keys and gives pictures on a socket. The
program is waited for by the line "started" in the record. Nothing looks at the screen before that.

How a key is measured: it is pressed and stays down. Half a second later comes the first look, so that a look doesn't
disturb a key that takes less. The twin's strip (desktop/typing-program/src/strip.rs) has the time from the key's
interrupt until the picture was on the screen, by the kernel's clock. The look counts only if the strip's check sum
fits, its count is the one before and one more, and its key is the one that was pressed. Then the key is let go, and
that has to come too. So nothing here measures with the computer's own clock.

Five pages of each start are compared with those of the development computer, by the SHA-256 of all that stands above
the strip. If one differs, the start stops, and its figures count for nothing. No picture is kept or shown.

How a start may end: start.sh gives 0 for a good result of the checks, and 1 for one that asks for a report or a new
start. On a slow computer a check can be "not measured", and then the result asks for a report. The page and the figures
don't rest on that, so such a start is told in the log, and the run goes on. A 1 without such a result stops the run,
since start.sh has other reasons for it, and so does any other status.

WHAT THE LOG HAS: the computer, QEMU's version, the package's name and SHA-256, the figures, and the record's own line
with the result. Nothing else of the record. A stop is said by its number alone, and the numbers are in STOPS below.

It starts unzip, sh (start.sh) and, behind that, QEMU, one at a time. It uses no network and builds nothing. What is
typed is the made-up text below. Exit: 0 all starts were measured, 1 a stop.
"""

import hashlib
import json
import os
import platform
import re
import shutil
import signal
import socket
import statistics
import subprocess
import sys
import time

sys.dont_write_bytecode = True

HERE = os.path.dirname(os.path.abspath(__file__))
SHIM = "key-cost-qemu.sh"
LOG_FILE = "intuence-log.txt"
STARTED = "intuence-kernel: alpha: typing program: started"
RESULT = "intuence-kernel: alpha: RESULT: "
STILL = "  The typing program was still running when the window closed."
MISSING = "  The end of the record is missing some lines."
# How a result ends, in the kernel's words (framekernel/src/alpha_page.rs): a good one, and one that asks for something.
ALL_PASSED = re.compile(r"all [0-9]+ checks passed\.")
EXPECTED = ", as expected here."
ASKS = (" Please report it.", " Please start it again.")
LETTERS = 4070
MEASURED = 20
BATCH = 16
FIRST_LOOK = 0.5
# In seconds: until the program begins, and for one call of this script at the most.
BEGINS = 600
MOST = 55 * 60
END = time.monotonic() + MOST
WORDS = ("the", "river", "runs", "past", "nine", "old", "stone", "barns", "and", "a", "quiet", "road", "where", "small",
         "blue", "birds", "jump", "over", "dry", "leaves", "with", "great", "zeal", "each", "morning", "before", "six")
# The keys' numbers on HID's page 7, which the strip has, and QEMU's names for them.
USAGE = {letter: 4 + at for at, letter in enumerate("abcdefghijklmnopqrstuvwxyz")}
USAGE.update({"ret": 40, "backspace": 42, "spc": 44})
PRESSED, RELEASED = 1, 2
MARK = b"typing-twin: for tests alone, and in no package for testers"
FIELDS = (("count", 16), ("usage", 8), ("stroke", 2), ("modifiers", 8), ("lost", 1), ("time", 32), ("asked", 1),
          ("since", 32), ("took", 24))
LONGEST = 0xFFFFFF
# The rows at the picture's lower edge that the strip and its margin take.
STRIP_ROWS = 10
# The SHA-256 of each page above the strip, at 1280 by 800, as the development computer had it in all seven starts.
EMPTY_PAGE = "ebec5b0af82c9fe08de59638c137d94d6388a4a4e8d4ac5cdc62eda8c8445935"
PAGES = {
    "words": {
        "first page": EMPTY_PAGE,
        "20 letters": "f2e497897ad7e2846947f9aefecdd073b316d47d6b7572c43ea1007d87d0c7a3",
        "4,070 letters": "999857e24f8c721364b41acfd6633081aa3ef726aefc8984047fd67d2832c52f",
        "after Backspace": "aa9a5b694c9d5cc1baafe2d9469af831162a016c3e325ddc48a245d67338dcbd",
        "after Enter": "e5103fd8ee3e500a5a289cde7b148724c8c478473614ec81fbe0a6c882957f16",
    },
    "one-word": {
        "first page": EMPTY_PAGE,
        "20 letters": "9facf5a1e934e8b0f26587283b6ee846ac71a9a3d93a640af1df475c9fd27ffa",
        "4,070 letters": "220e3a50101b5ef755d5c2324b17442370b1092fdb5ddd15eba6308798e744fa",
        "after Backspace": "7d4dc6e1294eccafbccb480d1ac431df9d7c3b29cb2fe69024f0329a414a48d2",
        "after Enter": "81842b110f2c2d8735a8e9631d8c9e76ab944a293946edd9a56104e3da71065d",
    },
}
STOPS = {
    1: "the call isn't one of those above, or RUNNER_TEMP is missing",
    2: "PACKAGE is no whole path, or its SHA-256 is another one",
    3: "no qemu-system-x86_64 in PATH",
    4: "the package can't be unpacked, or doesn't hold just one folder",
    5: "QEMU's control line didn't come, ended, or refused a command",
    6: "the start ended before the program began",
    7: "the program didn't begin in time",
    8: "a look is no whole picture",
    9: "the strip's bit for keys is set",
    10: "the strip's count is higher than what was sent",
    11: "no strip with the right count came in time",
    12: "the strip has another key than the one that was pressed or let go",
    13: "the time is longer than the strip can say",
    14: "a page isn't the development computer's",
    15: "the start file didn't end after QEMU was told to quit, or its end doesn't fit the record's result",
    16: "QEMU's own number isn't there while it runs, or it still runs at the end",
    17: "this call has taken as long as it may",
    18: "a control of the check is wrong",
}


class Stop(Exception):
    """The run ends here. STOPS has the number's words."""


def say(line):
    print(time.strftime("%FT%TZ ", time.gmtime()) + line, flush=True)


# The strip, as a tool reads it. Written from the words at the head of desktop/typing-program/src/strip.rs.


def bits_of(number, width):
    return [number >> at & 1 for at in range(width - 1, -1, -1)]


def check_sum(bits):
    """CRC with 16 bits: the polynomial 0x1021, 0xFFFF at the start, nothing changed at the end."""
    sum16 = 0xFFFF
    for bit in bits:
        high = sum16 >> 15
        sum16 = sum16 << 1 & 0xFFFF
        if high != bit:
            sum16 ^= 0x1021
    return sum16


def bytes_as_bits(text):
    return [bit for byte in text for bit in bits_of(byte, 8)]


def picture_of(data):
    """Width, height and the pixels of a binary PPM."""
    found = re.match(rb"P6\s+(\d+)\s+(\d+)\s+255\s", data)
    if not found:
        raise Stop(8)
    width, height = int(found[1]), int(found[2])
    pixels = data[found.end():]
    if len(pixels) != width * height * 3:
        raise Stop(8)
    return width, height, pixels


def told(data):
    """What the strip in this picture says, or None if there is no whole one."""
    width, height, pixels = picture_of(data)
    if width < 12 + 140 * 4 or height < STRIP_ROWS:
        return None
    bits = []
    row = [pixels[((height - STRIP_ROWS + down) * width + 12) * 3:][:140 * 4 * 3] for down in range(8)]
    for square in range(140):
        parts = {line[square * 12:square * 12 + 12] for line in row}
        if parts == {b"\0" * 12}:
            bits.append(1)
        elif parts == {b"\xff" * 12}:
            bits.append(0)
        else:
            return None
    said, sum16 = bits[:124], bits[124:]
    if check_sum(bytes_as_bits(MARK) + said) != int("".join(map(str, sum16)), 2):
        return None
    strip, at = {}, 0
    for name, width_of in FIELDS:
        strip[name] = int("".join(map(str, said[at:at + width_of])), 2)
        at += width_of
    return strip


def page_of(data):
    """The SHA-256 of all that stands above the strip."""
    width, height, pixels = picture_of(data)
    return hashlib.sha256(pixels[:(height - STRIP_ROWS) * width * 3]).hexdigest()


# The machine.


class Line:
    """QEMU's control line, QMP."""

    def __init__(self, path, deadline):
        while True:
            self.socket = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            try:
                self.socket.connect(path)
                break
            except OSError:
                self.socket.close()
                if time.monotonic() > deadline:
                    raise Stop(5) from None
                time.sleep(0.2)
        self.socket.settimeout(60)
        self.file = self.socket.makefile("rb")
        if "QMP" not in json.loads(self.file.readline() or b"{}"):
            raise Stop(5)
        self.ask("qmp_capabilities")

    def ask(self, command, **words):
        try:
            self.socket.sendall(json.dumps({"execute": command, "arguments": words}).encode() + b"\n")
            while True:
                line = self.file.readline()
                answer = json.loads(line) if line else {"error": "closed"}
                if "error" in answer:
                    raise Stop(5)
                if "return" in answer:
                    return answer["return"]
        except OSError:
            raise Stop(5) from None

    def close(self):
        self.file.close()
        self.socket.close()


class Start:
    """One start of the package, from its unpacking to its end."""

    def __init__(self, folder, package, real, kind):
        self.folder, self.kind = folder, kind
        os.mkdir(folder)
        done = subprocess.run(["/usr/bin/unzip", "-q", package, "-d", os.path.join(folder, "package")],
                              stdin=subprocess.DEVNULL, capture_output=True, timeout=120)
        inside = [entry.path for entry in os.scandir(os.path.join(folder, "package")) if entry.is_dir()]
        if done.returncode != 0 or len(inside) != 1:
            raise Stop(4)
        self.package = inside[0]
        self.record = os.path.join(self.package, LOG_FILE)
        self.dump = os.path.join(folder, "look.ppm")
        # start.sh looks for the firmware's lists beside the QEMU that it finds.
        os.makedirs(os.path.join(folder, "q", "bin"))
        shim = os.path.join(folder, "q", "bin", "qemu-system-x86_64")
        shutil.copyfile(os.path.join(HERE, SHIM), shim)
        os.chmod(shim, 0o755)
        os.symlink(os.path.join(os.path.dirname(os.path.dirname(real)), "share"), os.path.join(folder, "q", "share"))
        self.path = os.path.join(folder, "qmp")
        if len(self.path) > 100:
            raise Stop(1)
        world = dict(os.environ, REAL_QEMU=real, QMP_SOCKET=self.path)
        world["PATH"] = os.path.dirname(shim) + ":" + world["PATH"]
        self.said = open(os.path.join(folder, "start-said.txt"), "wb")
        self.child = subprocess.Popen(["/bin/sh", os.path.join(self.package, "start.sh"), "--software"],
                                      stdin=subprocess.DEVNULL, stdout=self.said, stderr=subprocess.STDOUT, env=world,
                                      start_new_session=True)
        self.line = None
        self.count = 0
        self.figures = []
        self.at = "its beginning"

    def lines(self):
        try:
            with open(self.record, encoding="ascii", errors="replace") as file:
                return file.read().splitlines()
        except FileNotFoundError:
            return []

    def qemu(self):
        """QEMU's number, as the start file wrote it down, or None."""
        try:
            with open(os.path.join(self.package, "run", "machine"), encoding="ascii") as file:
                return int(file.read())
        except (FileNotFoundError, ValueError):
            return None

    def wait_for_the_program(self):
        deadline = time.monotonic() + BEGINS
        self.line = Line(self.path, time.monotonic() + 120)
        while STARTED not in self.lines():
            if self.child.poll() is not None:
                raise Stop(6)
            if time.monotonic() > deadline:
                raise Stop(7)
            time.sleep(0.5)
        # The control of the look at the end: here the number is there, and that process runs.
        self.number = self.qemu()
        if self.number is None or not runs(self.number):
            raise Stop(16)

    def look(self):
        self.line.ask("screendump", filename=self.dump)
        with open(self.dump, "rb") as file:
            return file.read()

    def strip_with(self, count, seconds=60):
        """The first strip that has counted this many key events, its picture, and how many looks it took."""
        deadline = time.monotonic() + seconds
        if deadline > END:
            raise Stop(17)
        looks = 0
        while True:
            looks += 1
            data = self.look()
            strip = told(data)
            if strip:
                if strip["lost"]:
                    raise Stop(9)
                if strip["count"] == count & 0xFFFF:
                    return strip, data, looks
                if (strip["count"] - count) & 0xFFFF < 0x8000:
                    raise Stop(10)
            if time.monotonic() > deadline:
                raise Stop(11)
            time.sleep(0.1)

    def send(self, keys, down=True, up=True):
        events = []
        for key in keys:
            for state, wanted in ((True, down), (False, up)):
                if wanted:
                    events.append({"type": "key", "data": {"down": state, "key": {"type": "qcode", "data": key}}})
        self.line.ask("input-send-event", events=events)
        self.count += len(events)

    def type_on(self, keys):
        """Not measured: 16 letters at a time, and the next only when the strip has counted them. They go in twos, since
        QEMU's keyboard keeps 16 bytes at the most, and two letters with their releases are 6."""
        self.at = "the typing in between"
        for at in range(0, len(keys), BATCH):
            batch = keys[at:at + BATCH]
            for two in range(0, len(batch), 2):
                self.send(batch[two:two + 2])
                time.sleep(0.01)
            self.strip_with(self.count)

    def note(self, what, number, strip, looks):
        if strip["took"] == LONGEST:
            raise Stop(13)
        self.figures.append((what, number, strip["took"], looks))

    def is_page(self, name, data):
        """The page has to be the development computer's, letter for letter."""
        self.at = "the page: " + name
        if page_of(data) != PAGES[self.kind][name]:
            raise Stop(14)

    def measure(self, what, keys, page):
        data = None
        for number, key in enumerate(keys, 1):
            self.at = "%s %d" % (what, number)
            self.send([key], up=False)
            time.sleep(FIRST_LOOK)
            strip, data, looks = self.strip_with(self.count)
            if (strip["usage"], strip["stroke"], strip["modifiers"]) != (USAGE[key], PRESSED, 0):
                raise Stop(12)
            self.note(what, number, strip, looks)
            self.send([key], down=False)
            time.sleep(0.1)
            strip, data, looks = self.strip_with(self.count)
            if (strip["usage"], strip["stroke"]) != (USAGE[key], RELEASED):
                raise Stop(12)
            time.sleep(0.1)
        self.is_page(page, data)

    def first_page(self):
        # Long enough for the page, so that no look comes while it is drawn.
        self.at = "the first page"
        time.sleep(3)
        strip, data, looks = self.strip_with(0)
        self.note("page", 1, strip, looks)
        self.is_page("first page", data)

    def ends(self, result):
        """Ends QEMU, and looks how the start file ends. Whether its status is a 1 that goes with `result`."""
        self.at = "its end"
        try:
            self.line.ask("quit")
        except Stop:
            # It may be gone before it answers.
            pass
        self.line.close()
        self.line = None
        try:
            status = self.child.wait(timeout=90)
        except subprocess.TimeoutExpired:
            raise Stop(15) from None
        with open(os.path.join(self.folder, "start-said.txt"), encoding="utf-8", errors="replace") as file:
            said = file.read().splitlines()
        end = judged(status, said, result)
        if end is None:
            raise Stop(15)
        if runs(self.number):
            raise Stop(16)
        return end == "asks"

    def over(self):
        """Whatever happened: nothing of this start runs on."""
        if self.line:
            self.line.close()
        if self.child.poll() is None:
            # start.sh ends its QEMU at this signal, and has 25 seconds for it.
            self.child.send_signal(signal.SIGTERM)
            try:
                self.child.wait(timeout=60)
            except subprocess.TimeoutExpired:
                os.killpg(self.child.pid, signal.SIGKILL)
                self.child.wait(timeout=10)
        self.said.close()
        if os.path.exists(self.path):
            os.unlink(self.path)


def judged(status, said, result):
    """How start.sh ended: "good", "asks" for a 1 whose result asks for a report or a new start, or None for a stop.
    `said` has its rows, and `result` is the record's line, or None. The program has to have been running still. And the
    end of the record has to be whole: one that lacks lines there gives a 1 as well, whatever its result asks for."""
    if STILL not in said or MISSING in said or result is None:
        return None
    words = result[len(RESULT):]
    if status == 0 and (ALL_PASSED.fullmatch(words) or words.endswith(EXPECTED)):
        return "good"
    if status == 1 and words.endswith(ASKS):
        return "asks"
    return None


def runs(number):
    """Whether a process has this number."""
    try:
        os.kill(number, 0)
        return True
    except ProcessLookupError:
        return False


def text(kind):
    """The made-up paragraph as QEMU's names of its keys: LETTERS of them, without a line's end."""
    between = {"words": "-", "one-word": ""}[kind]
    whole = ""
    while len(whole) < LETTERS:
        whole += "".join(word + between for word in WORDS)
    return ["spc" if letter == "-" else letter for letter in whole[:LETTERS]]


def sha256(path):
    with open(path, "rb") as file:
        return hashlib.sha256(file.read()).hexdigest()


def first_line(*words):
    done = subprocess.run(words, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=30)
    return (done.stdout.splitlines() or [""])[0].strip()


def computer():
    """The processor and the system, in the words of this computer."""
    if platform.system() == "Darwin":
        return "%s, %d processors, macOS %s" % (first_line("/usr/sbin/sysctl", "-n", "machdep.cpu.brand_string"),
                                                os.cpu_count(), first_line("/usr/bin/sw_vers", "-productVersion"))
    with open("/proc/cpuinfo", encoding="utf-8", errors="replace") as file:
        name = re.search(r"^model name\s*: (.*)$", file.read(), re.M)
    with open("/etc/os-release", encoding="utf-8") as file:
        system = re.search(r'^PRETTY_NAME="(.*)"$', file.read(), re.M)
    return "%s, %d processors, %s" % (name[1] if name else "a processor without a name", os.cpu_count(),
                                      system[1] if system else platform.system())


def one(scratch, real, package, number, kind):
    """One start, measured."""
    say("start %d: load %s" % (number, " ".join("%.2f" % load for load in os.getloadavg())))
    start = Start(os.path.join(scratch, str(number)), package, real, kind)
    try:
        start.wait_for_the_program()
        say("start %d: the program has begun" % number)
        keys = text(kind)
        start.first_page()
        start.measure("ordinary", keys[:MEASURED], "20 letters")
        began = time.monotonic()
        start.type_on(keys[MEASURED:LETTERS - MEASURED])
        say("start %d: %d letters are typed, in %d s" % (number, LETTERS - MEASURED, time.monotonic() - began))
        start.measure("last letters", keys[LETTERS - MEASURED:], "4,070 letters")
        start.measure("Backspace", ["backspace"] * 5, "after Backspace")
        start.measure("Enter", ["ret"], "after Enter")
        result = next((line for line in start.lines() if line.startswith(RESULT)), None)
        say("start %d: %s" % (number, result or "the record has no result"))
        if start.ends(result):
            say("start %d: the start file ended with 1, since its result asks for a report or a new start. The figures "
                "don't rest on that." % number)
    except Stop:
        say("start %d: it stopped at %s" % (number, start.at))
        raise
    finally:
        start.over()
        # Each single figure, in microseconds, also of a start that then stopped.
        sums = {}
        for what, _, took, _ in start.figures:
            sums.setdefault(what, []).append(took)
        for what, each in sums.items():
            say("start %d: %s, in microseconds: %s" % (number, what, " ".join(map(str, each))))
        say("start %d: %d figures, %d of them after more than one look" %
            (number, len(start.figures), sum(1 for figure in start.figures if figure[3] > 1)))
    return {
        "first page": sums["page"][0],
        "first letter": sums["ordinary"][0],
        "ordinary key, the middle of 20": statistics.median(sums["ordinary"]),
        "ordinary key, the largest of 20": max(sums["ordinary"]),
        "last 20 letters, the largest": max(sums["last letters"]),
        "Backspace, the largest of 5": max(sums["Backspace"]),
        "Enter": sums["Enter"][0],
        "the most costly of the 26": max(sums["last letters"] + sums["Backspace"] + sums["Enter"]),
    }


def measured(starts, kind, package, wanted):
    temp = os.environ.get("RUNNER_TEMP", "")
    if starts not in ("1", "2", "3") or kind not in PAGES or not os.path.isdir(temp):
        raise Stop(1)
    if not os.path.isabs(package) or sha256(package) != wanted:
        raise Stop(2)
    real = shutil.which("qemu-system-x86_64")
    if not real:
        raise Stop(3)
    real = os.path.realpath(real)
    scratch = os.path.join(temp, "key-cost-" + kind)
    os.mkdir(scratch)
    say("package %s, %s" % (os.path.basename(package), wanted))
    say("on %s" % computer())
    say("%s, its software processor" % first_line(real, "--version"))
    say("text: %s" % kind)
    answers = [one(scratch, real, package, number, kind) for number in range(1, int(starts) + 1)]
    say("== the middle of %d starts, and all of them, in ms" % len(answers))
    for what in answers[0]:
        each = [answer[what] / 1000 for answer in answers]
        say("%s: %.1f (%s)" % (what, statistics.median(each), ", ".join("%.1f" % took for took in each)))


# The reader's own controls, without any machine.


def drawn(numbers, mark=MARK, width=640, height=400):
    """A made-up picture with a strip that says `numbers`, drawn without the reader's code but for the sum."""
    said = [bit for (_, wide), number in zip(FIELDS, numbers) for bit in bits_of(number, wide)]
    said += bits_of(check_sum(bytes_as_bits(mark) + said), 16)
    pixels = bytearray(b"\xfa" * (width * height * 3))
    for at, bit in enumerate(said):
        for down in range(8):
            for right in range(4):
                place = ((height - STRIP_ROWS + down) * width + 12 + at * 4 + right) * 3
                pixels[place:place + 3] = b"\0\0\0" if bit else b"\xff\xff\xff"
    return b"P6\n%d %d\n255\n" % (width, height) + bytes(pixels)


def check():
    wrong = []

    def holds(what, good):
        say(("ok      " if good else "WRONG   ") + what)
        if not good:
            wrong.append(what)

    # The sum's published check value, for the nine digits.
    holds("the check sum of 123456789 is 0x29B1", check_sum(bytes_as_bits(b"123456789")) == 0x29B1)
    numbers = (4071, 30, 1, 0, 0, 0x89ABCDEF, 0, 0, 12345)
    data = drawn(numbers)
    holds("a strip is read as it was drawn", told(data) == dict(zip([name for name, _ in FIELDS], numbers)))
    holds("and at 1280 by 800", told(drawn(numbers, width=1280, height=800)) == told(data))
    head = len(b"P6\n640 400\n255\n")
    for square in (0, 60, 139):
        place = head + ((400 - STRIP_ROWS) * 640 + 12 + square * 4) * 3
        other = bytearray(data)
        for down in range(8):
            for right in range(4):
                at = place + (down * 640 + right) * 3
                other[at:at + 3] = bytes(255 - part for part in other[at:at + 3])
        holds("square %d turned round is refused" % square, told(bytes(other)) is None)
        holds("and the page above it is the same", page_of(bytes(other)) == page_of(data))
        other = bytearray(data)
        other[place:place + 3] = b"\x80\x80\x80"
        holds("one grey pixel in square %d is refused" % square, told(bytes(other)) is None)
    holds("a strip with another mark is refused", told(drawn(numbers, mark=MARK[:-1])) is None)
    holds("a picture without a strip is refused",
          told(b"P6\n640 400\n255\n" + b"\xfa" * (640 * 400 * 3)) is None)
    # The lowest row above the strip, its last pixel: one shade more or less makes another page.
    other = bytearray(data)
    other[head + (400 - STRIP_ROWS) * 640 * 3 - 1] ^= 1
    holds("one shade in the last row above the strip makes another page", page_of(bytes(other)) != page_of(data))
    for kind in PAGES:
        keys = text(kind)
        holds("the text %s has %d keys, each with a number" % (kind, LETTERS),
              len(keys) == LETTERS and all(key in USAGE for key in keys) and ("spc" in keys) == (kind == "words"))
        holds("and five pages", len(set(PAGES[kind].values())) == 5)
    holds("all events of a start fit the strip's count", 2 * (LETTERS + 6) < 0x10000)
    holds("this process runs, and one that has ended doesn't", runs(os.getpid()) and not runs(ended()))

    # How a start may end: each kind of result with each status. Without the row on a program that still ran, and with
    # the one on missing lines, each is a stop.
    for kind, words, goes_on in (
        ("all passed", "all 89 checks passed.", {0: "good"}),
        ("as expected", "87 of 89 checks passed. 1 FAILED and 1 had nothing to test, as expected here.", {0: "good"}),
        ("asks for a report", "86 of 89 checks passed. 1 FAILED (expected here), 1 had nothing to test (expected "
                              "here), 1 not measured. Please report it.", {1: "asks"}),
        ("all passed, and a report", "all 89 checks passed, but the picture FAILED. Please report it.", {1: "asks"}),
        ("asks for a new start", "88 of 89 checks passed. 1 not checked. Please start it again.", {1: "asks"}),
        ("cut", "86 of 89 checks passed. 1 FAILED (expected here), 1 not mea", {}),
        ("cut behind the count", "87 of 89 checks passed.", {}),
        ("none", None, {}),
    ):
        line = None if words is None else RESULT + words
        for status in (0, 1, 2, 130, -15):
            wanted = goes_on.get(status)
            holds("a result: %s, status %d: %s" % (kind, status, wanted or "a stop"),
                  judged(status, ["", STILL, ""], line) == wanted)
        for name, rows in (("without the row", ["", ""]), ("with missing lines", ["", STILL, MISSING, ""])):
            holds("the same %s, whatever the status: a stop" % name,
                  all(judged(status, rows, line) is None for status in (0, 1, 2, 130, -15)))

    # The small program in front of QEMU, with echo behind it.
    world = {"PATH": "/usr/bin:/bin", "REAL_QEMU": "/bin/echo", "QMP_SOCKET": "/tmp/a b"}
    for given, wanted in (
        # Words that every echo prints as they are. Linux's has options of its own, and "--version" is one of them.
        (["one"], "one\n"),
        (["one", "two"], "one two\n"),
        # Echo names no window, as the pinned QEMU doesn't.
        (["-display", "help"], "-display help\ngtk\n"),
        (["-m", "512", "-display", "cocoa,show-cursor=on", "-monitor", "none", "-serial", "file:x y"],
         "-m 512 -display none -monitor none -qmp unix:/tmp/a b,server=on,wait=off -serial file:x y\n"),
    ):
        done = subprocess.run(["/bin/sh", os.path.join(HERE, SHIM), *given], stdin=subprocess.DEVNULL,
                              capture_output=True, text=True, timeout=10, env=world)
        holds("the shim with %s" % " ".join(given), done.stdout == wanted and done.returncode == 0)
    if wrong:
        raise Stop(18)
    say("check: all controls hold")


def ended():
    """The number of a process that has ended."""
    child = subprocess.Popen(["/bin/sh", "-c", ":"], stdin=subprocess.DEVNULL)
    child.wait()
    return child.pid


def main(words):
    if words == ["check"]:
        check()
    elif len(words) == 5 and words[0] == "keys":
        measured(*words[1:])
    else:
        raise Stop(1)
    say("DONE: " + words[0])


try:
    main(sys.argv[1:])
except Stop as reason:
    say("STOP %s" % reason)
    sys.exit(1)
except (OSError, subprocess.SubprocessError, ValueError) as reason:
    # Its words can name this computer's folders, so they stay out.
    say("STOP: %s" % type(reason).__name__)
    sys.exit(1)
