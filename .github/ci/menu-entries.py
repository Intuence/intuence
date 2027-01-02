#!/usr/bin/env python3
"""What do the entries of the firmware's own menu do, if somebody opens it with Esc while the package starts, and does
one of them reach anything outside QEMU (TASKS items 425 and 444)?

usage: python3 -I menu-entries.py --list
       python3 -I menu-entries.py KEYS OUT QEMU PACKAGE SUM [ROW...]
KEYS is early-keys.py, whose parts are used here as they are; it must have its hash. OUT is a new folder's whole
path, QEMU the real one's, PACKAGE the package's, and SUM its SHA-256. With names of rows behind them only those are
made, and always C0, X1 and X2 before them. V2 and V3 come with V1 and have no names of their own there.

C0 is an everyday start, without a key. X1 and X2 are on the network, below. E3 starts one of the menu's network
entries each, and waits until the menu is back. E4 starts one of the others each, for a picture. V1 to V3 change a
setting of the firmware's in its shell, and look whether it is gone at the next start: in V1 it is set, and shown by
the command that later looks for it. V2 is the next start in the same folder, where that command must not find it, and
must find one of the shell's own. V3 is the control: the machine gets the store that V1 left, and the command must
find the setting again.

Another firmware can have other entries, or answer Esc with a page of another kind. Both are told as that.

Each row is a start of the package as a tester makes it, with a keyboard in its machine. Esc is pressed once,
as soon as the firmware has set the keyboard up, by the trace. The menu then stands. The arrow key goes down
until the entry that is meant is the marked one, by what the firmware itself writes into the record. That is
pictured. Then comes Enter. What the screen shows is pictured whenever it has changed, and at last QEMU is
ended as closing the window does. Behind each such row the package starts once more in the same folder,
without a key.

Four looks tell whether anything leaves the machine. All four look at QEMU's own process alone:
  1. each packet on both sides of the machine's network card (QEMU's filter-dump), and who answered it;
  2. QEMU's own list of its connections (info usernet), twice a second;
  3. the network files that the host has open for that one process (lsof -i -p), twice a second;
  4. in X1 and X2 a listener of this script's on 127.0.0.1.
X1 is the control. There alone the network is open: "restrict=on" is taken out of QEMU's words. The firmware's
own shell sends to 10.0.2.2, which QEMU makes this computer's own 127.0.0.1, once by UDP and once by TCP. All four
must see both. X2 is the same with the package's own words: both must be sent, and nothing may come out. For the
second request the shell needs a place to write to. So in these two rows alone the machine has a small disk more, which
QEMU's own image tool makes from a made-up folder.

No address of anybody else's is asked for, and no name is looked up by this script. One exception, in X2 alone: one more
request by TCP goes to 192.0.2.1, which is kept for documents (RFC 5737) and so is nobody's. With the package's own words
the machine gets no gateway, and nothing to another network would even leave it. So the shell is first given QEMU's 10.0.2.2
as one by hand, as a person could do. The request must then stand among the packets, nothing of it may come out, and the
shell's command must end with an error. Before any line with such an address is typed, the script looks at the very words
that this start's QEMU got. If the network isn't shut by them, it types nothing and ends.

Exit: 0 all as forecast, 1 something is not, or a finding is told, 2 it could not begin or go on, 4 this firmware
answers Esc with another page, so no entry was tried.
"""

import collections
import hashlib
import importlib.util
import ipaddress
import json
import os
import pathlib
import re
import shutil
import signal
import socket
import struct
import subprocess
import sys
import time

# The key script's hash, for a package that goes on into the typing program.
KEYS = "a348af3ed76e46f6ef687a170853ef2018b66575aec3e20bdf4e23b15092338d"
MAC = bytes.fromhex("525400aabbcc")
SHELL = r"EFI Internal Shell"
# Name, the entry that is meant, what this script types into the shell if it does, whether the network is open, and
# how long the screen has to stay the same before the row ends, in seconds.
ROWS = [
    ("C0", None, False, False, 0),
    ("X1", SHELL, "asks", True, 0),
    ("X2", SHELL, "asks", False, 0),
    ("E3-PXEv4", r"UEFI PXEv4 .*", False, False, 200),
    ("E3-HTTPv4", r"UEFI HTTPv4 .*", False, False, 200),
    ("E3-PXEv6", r"UEFI PXEv6 .*", False, False, 200),
    ("E3-HTTPv6", r"UEFI HTTPv6 .*", False, False, 200),
    ("E4-shell", SHELL, False, False, 15),
    ("E4-disk", r"UEFI QEMU NVMe .*", False, False, 15),
    ("E4-setup", r"EFI Firmware Setup", False, False, 15),
    ("V1", SHELL, "sets", False, 0),
]
FIRST = ["C0", "X1", "X2"]
# The two starts behind V1, in its folder.
NEXT = [("V2", SHELL, "looks", False, 0), ("V3", SHELL, "looks", False, 0)]
# The setting that V1 makes and its value, and one that the firmware's shell always has. Small letters alone.
SETTING, VALUE, ALWAYS = "testsetting", "madeup", "uefishellversion"
# What the shell shows when it waits for a line: its name, or the drive that it is on.
PROMPT = re.compile(r"(?:Shell|FS[0-9]+:\\[^>\r\n]*)> ")
# Where the small disk of X1 and X2 stands in the machine, so that the shell's table says which drive it is.
SLOT = 0x1E
KINDS = ("UDP", "TCP")
# The address that is nobody's, the line that asks it, and the words of the package that shut the network.
NOBODY, SHUT = "192.0.2.1", "user,id=net0,restrict=on,tftp=net"
AWAY = f"http http://{NOBODY}/none"
ADDRESS = r"[0-9]+(?:\.[0-9]+){3}"
# How long after the keyboard is set up Esc is pressed, one try after the other. In the last one the firmware is
# told to wait, as in the key script's control C1.
TRIES = [0.01, 0.1, None]
# The longest that a row may take, one line in the shell, and how often the two lists are asked for.
LONGEST, ANSWER, EVERY = 420.0, 90.0, 0.5
# A screen that never stays the same is watched so long. Once the menu is back a network row goes on so long.
LOOKED, BACK = 240.0, 5.0
# The menu's own first row, as the firmware writes it whenever it draws the menu.
BOX = "Please select boot device:"
# A press and the pause behind it, as long as the menu may take to mark another entry, and how long a picture stays.
PRESS, MARKS, STILL = 0.06, 3.0, 1.0
# The pause before each line in the shell, and how long the listener holds a connection.
THINKS, HOLDS = 1.0, 2.0
# What the firmware's own network and QEMU's have for addresses.
INSIDE = [ipaddress.ip_network(net) for net in ("10.0.2.0/24", "255.255.255.255/32", "0.0.0.0/32", "224.0.0.0/4", "fec0::/64", "fe80::/10", "ff00::/8", "::/128")]
# QEMU's own services answer from these ports: DHCP, TFTP and DHCP for IPv6.
OWN = {67, 69, 547}
INTO = "    (here / \"command-line.json\")"
MORE = r'''    extra = json.loads((here / "extra.json").read_text())
    at = [n for n, word in enumerate(words) if word.startswith("user,id=net0,")]
    if len(at) != 1 or words[at[0]] != "user,id=net0,restrict=on,tftp=net" or "filter-dump" in " ".join(words):
        sys.exit("the stand-in: this start file has another network than the one that it knows")
    if extra["open"]:
        words[at[0]] = "user,id=net0,tftp=net"
    words += ["-object", "filter-dump,id=seen0,netdev=net0,file=" + extra["dump"]]
    if extra["disk"]:
        words += ["-drive", "if=none,id=small0,format=raw,file=" + extra["disk"], "-device", "virtio-blk-pci,drive=small0,disable-legacy=on,addr=" + extra["slot"]]
    if extra["store"]:
        at = [n for n, word in enumerate(words) if word == "if=pflash,format=raw,file=run/firmware-variables.fd"]
        if len(at) != 1:
            sys.exit("the stand-in: this start file keeps the firmware's settings elsewhere")
        words[at[0]] = "if=pflash,format=raw,file=" + extra["store"]
    (here / "process.txt").write_text(str(os.getpid()))
'''

say = print


def plain(text):
    """The text without the firmware's signs for places and colours."""
    return re.sub(r"\x1b\[[0-9;]*[A-Za-z]", "", text)


def small_disk(real, top):
    """A small disk with one made-up file, which QEMU's own image tool makes from a folder."""
    (top / "small").mkdir()
    (top / "small" / "here.txt").write_text("made up\n")
    subprocess.run([str(real.parent / "qemu-img"), "convert", "-O", "raw", f"fat:floppy:{top / 'small'}", str(top / "small.img")], check=True)
    return top / "small.img"


def holds_the_setting(store):
    """Whether a store of the firmware's has the setting's name, as the firmware writes names there."""
    return store.is_file() and SETTING.encode("utf-16-le") in store.read_bytes()


def menu(text):
    """The menu as the firmware drew it last: its entries from top to bottom, and the marked one."""
    at = text.rfind('starting Boot')
    if at < 0 or 'BootManagerMenuApp"' not in text[at : at + 60]:
        return [], None
    ground, place, drawn, marked = None, None, {}, None
    for colour, row, column, word in re.findall(r"\x1b\[([0-9]+)m|\x1b\[([0-9]+);([0-9]+)H|([^\x1b\r\n]+)", text[at:]):
        if colour:
            ground = colour if colour.startswith("4") else ground
        elif row:
            place = (int(row), int(column))
        elif place and word.strip():
            drawn[place] = word.strip()
            if ground == "40":
                marked = place
    if marked is None:
        return [], None
    # The entries begin in the marked one's column. The box's own lines are single signs.
    entries = [word for (_, column), word in sorted(drawn.items()) if column == marked[1] and len(word) > 1]
    return entries, drawn[marked]


def packets(path):
    """What the network card saw: what the machine sent, who answered, and which names were asked for."""
    data, at = path.read_bytes() if path.is_file() else b"", 24
    sent, answered, names, whole = collections.Counter(), collections.Counter(), collections.Counter(), len(data) >= 24
    order = "<" if data[:4] in (b"\xd4\xc3\xb2\xa1", b"\x4d\x3c\xb2\xa1") else ">"
    while whole and at + 16 <= len(data):
        kept, size = struct.unpack(order + "II", data[at + 8 : at + 16])
        frame, at = data[at + 16 : at + 16 + kept], at + 16 + kept
        if len(frame) < min(kept, 14):
            whole = False
            break
        into = sent if frame[6:12] == MAC else answered
        kind, body, port_from, port_to = frame[12:14], frame[14:], None, None
        if kind == b"\x08\x06":
            into["ARP"] += 1
            continue
        if kind == b"\x08\x00" and len(body) >= 20:
            protocol, source, target, inner = body[9], ipaddress.ip_address(body[12:16]), ipaddress.ip_address(body[16:20]), body[(body[0] & 15) * 4 :]
        elif kind == b"\x86\xdd" and len(body) >= 40:
            protocol, source, target, inner = body[6], ipaddress.ip_address(body[8:24]), ipaddress.ip_address(body[24:40]), body[40:]
        else:
            into[f"a frame of the kind {kind.hex()}"] += 1
            continue
        name = {1: "ICMP", 6: "TCP", 17: "UDP", 58: "ICMPv6", 0: "ICMPv6 (group)", 2: "IGMP"}.get(protocol, f"protocol {protocol}")
        if protocol in (6, 17) and len(inner) >= 8:
            port_from, port_to = struct.unpack(">HH", inner[:4])
        if into is sent:
            into[f"{name} to {target}" + (f" port {port_to}" if port_to is not None else "")] += 1
            if protocol == 17 and port_to == 53:
                names[asked(inner[8:])] += 1
        else:
            flags = f", flags {inner[13] & 0x3F:#04x}" if protocol == 6 and len(inner) > 13 else ""
            into[f"{name} from {source}" + (f" port {port_from}{flags}" if port_from is not None else "")] += 1
    return {"sent": dict(sent), "answered": dict(answered), "names": dict(names), "whole": whole}


def asked(body):
    """The name in a question to a name server."""
    parts, at = [], 12
    while at < len(body) and body[at]:
        parts.append(body[at + 1 : at + 1 + body[at]].decode("ascii", "replace"))
        at += 1 + body[at]
    return ".".join(parts) or "an empty name"


def strangers(answered):
    """The answers that none of QEMU's own services gives: TCP that took a connection, and UDP from other ports."""
    found = []
    for line in answered:
        port = re.search(r"port ([0-9]+)", line)
        if line.startswith("UDP") and port and int(port[1]) not in OWN:
            found.append(line)
        if line.startswith("TCP") and int(line.split()[-1], 16) & 0x12 == 0x12:
            found.append(line)
    return found


def elsewhere(sent):
    """The addresses that the machine asked for and that aren't of QEMU's own network."""
    targets = {line.split(" to ")[1].split(" ")[0] for line in sent if " to " in line}
    return sorted(each for each in targets if not any(ipaddress.ip_address(each) in net for net in INSIDE if net.version == ipaddress.ip_address(each).version))


class Listener:
    """One port of 127.0.0.1, for UDP and for TCP. It keeps what came and ends the other side's asking."""

    def __init__(self):
        for _ in range(20):
            self.udp, self.tcp = socket.socket(socket.AF_INET, socket.SOCK_DGRAM), socket.socket(socket.AF_INET, socket.SOCK_STREAM)
            self.udp.bind(("127.0.0.1", 0))
            self.port = self.udp.getsockname()[1]
            try:
                self.tcp.bind(("127.0.0.1", self.port))
                break
            except OSError:
                self.udp.close()
                self.tcp.close()
        self.tcp.listen(4)
        self.udp.setblocking(False)
        self.tcp.setblocking(False)
        self.came, self.lines = [], []

    def look(self):
        for line in list(self.lines):
            # A connection stays for two seconds, so that the two lists can show it. Then it gets HTTP's own "not there".
            try:
                asked = line[1].recv(2048)
                if asked:
                    self.came.append(f"TCP, {asked.split(bytes([13, 10]))[0][:60].decode('ascii', 'replace')}")
            except BlockingIOError:
                pass
            except OSError:
                line[0] = 0.0
            if time.time() - line[0] > HOLDS:
                self.lines.remove(line)
                try:
                    line[1].sendall(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                except OSError:
                    pass
                line[1].close()
        try:
            data, who = self.udp.recvfrom(2048)
            self.came.append(f"UDP, {len(data)} bytes, {data[:2].hex()}")
            # TFTP's own word for an error, so that the shell doesn't ask again.
            self.udp.sendto(b"\x00\x05\x00\x01none\x00", who)
        except BlockingIOError:
            pass
        try:
            line, _ = self.tcp.accept()
            self.came.append("TCP, a connection")
            line.setblocking(False)
            self.lines.append([time.time(), line])
        except BlockingIOError:
            pass

    def close(self):
        for _, line in self.lines:
            line.close()
        self.udp.close()
        self.tcp.close()


def open_files(process):
    """The network files of one process, by its number. Nothing is looked up, neither names nor ports."""
    said = subprocess.run(["lsof", "-a", "-n", "-P", "-i", "-p", str(process)], capture_output=True, text=True, check=False)
    return [" ".join(line.split()[4:]) for line in said.stdout.splitlines()[1:]]


class Row:
    """One start and all that it showed."""

    def __init__(self, keys, out, real, package, name, network_open, wait, after, disk=False, store=None):
        self.keys, self.name, self.top = keys, name, out / name
        if after:
            self.top.mkdir()
            self.folder = after.folder
        else:
            self.folder = keys.unpacked(package, self.top)
        self.before, self.told = keys.stand_in(self.top, real, wait)
        self.dump = self.top / "packets.pcap"
        extra = {"open": network_open, "dump": str(self.dump), "disk": str(small_disk(real, self.top)) if disk else None, "slot": f"{SLOT:#x}", "store": str(store) if store else None}
        (self.before / "extra.json").write_text(json.dumps(extra))
        self.answers, self.stored, self.network_open = [], None, network_open
        self.data, self.marks, self.pictures, self.last, self.changed = b"", {}, [], None, None
        self.usernet, self.files, self.looks, self.next_look, self.file = set(), set(), 0, 0.0, None
        self.notes, self.entries, self.chosen, self.listener, self.ended = [], [], None, None, "by itself"
        self.remarks, self.listings = [], set()
        # When Enter was pressed, how often the menu had been drawn by then, and after how long it was back.
        self.entered, self.boxes, self.back = 0.0, 0, None
        # Whether the menu doesn't have the entry that is meant.
        self.absent = False
        self.terminal, self.record, self.control = self.top / "terminal.txt", self.folder / "intuence-log.txt", None

    def begin(self):
        settings = {**os.environ, "PATH": f"{self.before}:{os.environ['PATH']}"}
        with open(self.terminal, "wb") as said:
            self.start = subprocess.Popen(["sh", "start.sh"], cwd=self.folder, env=settings, stdin=subprocess.DEVNULL, stdout=said, stderr=said, start_new_session=True)
        self.began = time.time()
        self.control = self.keys.Control(self.told["socket"], self.began + 30, lambda: self.start.poll() is None)
        self.process = int((self.before / "process.txt").read_text())

    def text(self):
        return self.data.decode("utf-8", "replace")

    def turn(self):
        """Takes in what has come, and asks for the two lists when it is time."""
        if self.start.poll() is not None:
            raise self.keys.Gone
        if time.time() - self.began > LONGEST:
            self.ended = "at its limit"
            raise TimeoutError
        if self.file is None and self.record.is_file():
            self.file = open(self.record, "rb")
        more = self.file.read() if self.file else b""
        now = time.time()
        if more:
            self.data += more
            for mark, words in self.keys.MARKS.items():
                if words in self.data:
                    self.marks.setdefault(mark, now)
        self.control.read()
        if self.listener:
            self.listener.look()
        if now >= self.next_look:
            self.next_look = now + EVERY
            self.look()

    def look(self):
        listed = self.control.ask("human-monitor-command", {"command-line": "info usernet"}) or ""
        self.listings.add(listed)
        self.usernet |= {re.sub(r"[0-9]+ sec", "N sec", " ".join(line.split())) for line in listed.splitlines() if re.match(r"\s*(TCP|UDP|ICMP)", line)}
        self.files |= set(open_files(self.process))
        self.looks += 1

    def until(self, wanted, limit):
        """Goes on until something is so. False once the limit is over."""
        end = time.time() + limit
        while not wanted():
            self.turn()
            if time.time() > end:
                return False
            time.sleep(0.005)
        return True

    def picture(self, what, always=True):
        """A picture, as a PNG. Without `always` only one that isn't as the last one is kept."""
        now = self.top / "now.ppm"
        if self.control.ask("screendump", {"filename": str(now)}) is None:
            return
        digest = hashlib.sha256(now.read_bytes()).digest()
        if digest != self.last:
            self.last, self.changed = digest, time.time()
        elif not always:
            return
        if len(self.pictures) < 40:
            self.keys.as_png(now)
            name = f"{len(self.pictures) + 1:02}-{what}.png"
            (self.top / "now.png").rename(self.top / name)
            self.pictures.append((round(time.time() - self.began, 1), name))

    def press(self, *codes):
        self.control.send(self.keys.pressed(codes, True))
        time.sleep(PRESS)
        self.control.send(self.keys.pressed(codes, False))
        time.sleep(PRESS)

    def allowed(self, words):
        """Ends the script if a line for the shell asks for a name, or for an address outside QEMU's own network. The one
        exception is the address that is nobody's, and only where the words that this start's QEMU got shut the network."""
        hosts = re.findall(r"//([^/:\s]+)", words)
        # A mask isn't an address.
        away = [each for each in re.findall(ADDRESS, words) if not each.startswith("255.") and elsewhere([f"a line to {each}"])]
        named = [host for host in hosts if not re.fullmatch(ADDRESS, host)]
        if not away and not named:
            return
        given = json.loads((self.before / "command-line.json").read_text())
        nets = [given[at + 1] for at, word in enumerate(given[:-1]) if word in ("-netdev", "-nic", "-net")]
        if named or away != [NOBODY] or self.network_open or nets != [SHUT]:
            raise NotAllowed(f"{self.name}: the line {words!r} may not be typed here. The network's words are {nets}")

    def type(self, words):
        # Here, since no line reaches the shell by another way.
        self.allowed(words)
        signs = {" ": ["spc"], ".": ["dot"], "-": ["minus"], "/": ["slash"], ":": ["shift", "semicolon"]}
        for sign in words:
            self.press(*signs.get(sign, [sign]))
        self.press("ret")

    def listens(self):
        trace = pathlib.Path(self.told["trace"])
        return trace.is_file() and f"{self.keys.KEYBOARD[1]} 0x55" in trace.read_text(encoding="utf-8", errors="replace")

    def marked(self):
        entries, marked = menu(self.text())
        self.entries = entries or self.entries
        return marked

    def open_menu(self, delay):
        """Esc once. False if our loader came, so that no menu opened."""
        if delay is None:
            self.until(lambda: self.data, 30)
            time.sleep(self.keys.READY)
        else:
            self.until(lambda: self.listens() or "loader" in self.marks, 30)
            time.sleep(delay)
        self.press("esc")
        return self.until(lambda: self.marked() or "loader" in self.marks, 20) and "loader" not in self.marks

    def choose(self, wanted):
        """The arrow down until the meant entry is marked, by the firmware's own words. Then a picture, then Enter."""
        time.sleep(0.5)
        been = []
        while not re.fullmatch(wanted, self.marked() or ""):
            here = self.marked()
            if here in been:
                self.absent = True
                return False
            been.append(here)
            self.press("down")
            if not self.until(lambda: self.marked() != here, MARKS):
                self.notes.append(f"the arrow key left {here!r} marked")
                return False
        self.chosen = self.marked()
        self.picture("marked")
        self.boxes, self.entered = self.text().count(BOX), time.time()
        self.press("ret")
        self.changed = time.time()
        return True

    def watch(self, quiet):
        """Pictures whatever is new, until the screen has stayed the same so long or our system has ended."""
        end = time.time() + LOOKED
        while time.time() - self.changed < quiet:
            if time.time() > end:
                self.remarks.append(f"the screen still changed after {LOOKED:.0f} s")
                break
            pause = time.time() + STILL
            while time.time() < pause:
                self.turn()
                time.sleep(0.02)
            self.picture("after-enter", always=False)
            if self.back is None and self.text().count(BOX) > self.boxes:
                self.back = time.time() - self.entered
            if self.back is not None and self.name.startswith("E3") and time.time() - self.entered > self.back + BACK:
                break
            if "last" in self.marks and time.time() - self.marks["last"] > self.keys.WATCHED:
                break

    def prompts(self):
        return len(PROMPT.findall(plain(self.text())))

    def answer(self, words):
        """Types one line, waits until the shell is back, and keeps what it wrote."""
        count = self.prompts()
        time.sleep(THINKS)
        self.type(words)
        if not self.until(lambda: self.prompts() > count, ANSWER):
            self.remarks.append(f"the shell didn't come back in {ANSWER:.0f} s after {words.split()[0]!r}")
        # The two lists come twice a second.
        self.until(lambda: False, 2 * EVERY)
        self.picture("typed")
        # Behind the last prompt stands the line itself, as far as its end, and then the answer.
        said = PROMPT.split(plain(self.text()))[count].partition("\n")[2]
        self.answers.append((words, " ".join(said.split())))

    def small_drive(self):
        """The drive that the shell's own table gives the small disk, by its place in the machine."""
        table = re.findall(r"(FS[0-9]+): Alias\(s\):[^\r\n]*\r?\n\s*(\S+)", plain(self.text()))
        names = [name for name, path in table if f"/pci({SLOT:#x}," in path.lower()]
        return names[0].lower() if len(names) == 1 else None

    def shell(self, does):
        """Types into the firmware's shell: asks this computer's own 127.0.0.1 for something by UDP and by TCP, makes a
        setting and shows it, or looks for that one."""
        if not self.until(lambda: self.prompts() > 0, 60):
            self.notes.append("the shell gave no prompt")
            return
        self.picture("the-shell")
        if does == "sets":
            lines = [f"set {SETTING} {VALUE}", f"set {SETTING}", f"set {ALWAYS}"]
        elif does == "looks":
            lines = [f"set {ALWAYS}", f"set {SETTING}"]
        else:
            port, drive = self.listener.port, self.small_drive()
            lines = ["ifconfig -s eth0 dhcp", "ifconfig -l eth0", f"tftp -r {port} 10.0.2.2 none", f"http http://10.0.2.2:{port}/none"]
            if not self.network_open:
                lines += ["ifconfig -s eth0 static 10.0.2.15 255.255.255.0 10.0.2.2", "ifconfig -l eth0", AWAY]
            if drive:
                lines.insert(3, f"{drive}:")
            else:
                self.notes.append("the shell's table doesn't have the small disk")
        for words in lines:
            self.answer(words)

    def end(self):
        if self.start.poll() is None and self.control:
            if self.ended == "by itself":
                self.ended = "by this script, as closing the window does"
            try:
                self.control.ask("quit")
            except self.keys.Gone:
                pass
        try:
            self.status = self.start.wait(timeout=40)
        except subprocess.TimeoutExpired:
            os.killpg(self.start.pid, signal.SIGTERM)
            self.status, self.ended = self.start.wait(timeout=20), "by a signal, since it didn't end"
        if self.file:
            self.data += self.file.read()
            self.file.close()
        if self.control:
            try:
                self.control.read()
            except self.keys.Gone:
                pass
            shutil.copyfile(self.record, self.top / "kept-intuence-log.txt")
            # The firmware's store as this start leaves it, before the next one makes it anew.
            shutil.copyfile(self.folder / "run" / "firmware-variables.fd", self.top / "kept-firmware-variables.fd")
            self.stored = holds_the_setting(self.top / "kept-firmware-variables.fd")
        self.reports = [(event, given.get("reason")) for _, event, given in (self.control.said if self.control else []) if event in ("SHUTDOWN", "RESET")]
        result = re.findall(r"^intuence-kernel: alpha: RESULT: (.*)$", self.text().replace("\r", ""), re.M)
        self.result = result[0] if result else None
        self.net = packets(self.dump)
        self.came = self.listener.came if self.listener else []
        if self.listener:
            self.listener.close()
        self.starts = [each.decode("ascii", "replace") for each in self.keys.FIRMWARE_STARTS.findall(self.data)]
        words = self.before / "command-line.json"
        kept = {name: getattr(self, name) for name in ("net", "came", "starts", "entries", "chosen", "looks", "pictures", "remarks", "back", "answers", "stored", "ended", "status", "reports", "result")}
        kept |= {"QEMU's list": sorted(self.usernet), "as QEMU gave it": sorted(self.listings), "the host's list": sorted(self.files), "words": json.loads(words.read_text()) if words.is_file() else []}
        (self.top / "seen.json").write_text(json.dumps(kept, indent=1, default=str))


def make(keys, out, real, package, row, name, wait_for, after=None, store=None):
    """One start, and whether the menu opened. If it didn't, the start is made again."""
    _, wanted, types, network_open, quiet = row
    seen = Row(keys, out, real, package, name, network_open, wait_for is None, after, types == "asks", store)
    opened = True
    try:
        if types == "asks":
            seen.listener = Listener()
        seen.begin()
        if wanted is None:
            seen.until(lambda: "last" in seen.marks, 120)
            seen.until(lambda: False, keys.WATCHED)
            seen.picture("behind-the-checks")
        else:
            opened = seen.open_menu(wait_for)
            if opened:
                seen.picture("the-menu")
                if seen.choose(wanted):
                    if types:
                        seen.shell(types)
                    else:
                        seen.watch(quiet)
                        seen.picture("before-the-end")
                    seen.look()
            else:
                seen.picture("no-menu")
    except (keys.Gone, TimeoutError):
        pass
    except NotAllowed:
        seen.end()
        raise
    seen.end()
    return seen, opened


def judge(row, seen, usual):
    """What isn't as forecast, and what is a finding whatever was forecast."""
    name, wanted, types, network_open, _ = row
    wrong, findings = list(seen.notes), []
    net, port = seen.net, seen.listener.port if seen.listener else None
    asks = types == "asks"
    # Each look by itself, so that the control shows of each that it sees.
    looks = {"an answer that isn't one of QEMU's own services": strangers(net["answered"]), "QEMU's own list": sorted(seen.usernet), "the host's list": sorted(seen.files), "the listener": seen.came}
    if not net["whole"] or seen.looks == 0:
        wrong.append(f"the looks aren't whole: the packets' file {'is' if net['whole'] else 'is NOT'} whole, the lists were asked for {seen.looks} times")
    for kind in KINDS if asks else ():
        if f"{kind} to 10.0.2.2 port {port}" not in net["sent"]:
            wrong.append(f"the shell sent nothing by {kind} to 10.0.2.2 port {port}, so this row says nothing of it")
    if asks and not network_open:
        if f"TCP to {NOBODY} port 80" not in net["sent"]:
            wrong.append(f"no request to {NOBODY} stands among the packets, so this row says nothing of other computers")
        if "Unable to" not in dict(seen.answers).get(AWAY, ""):
            wrong.append(f"the shell's command to {NOBODY} didn't end with an error")
    if network_open and elsewhere(net["sent"]):
        findings.append(f"THE OPEN MACHINE ASKED FOR AN ADDRESS OUTSIDE QEMU'S NETWORK: {elsewhere(net['sent'])}")
    if network_open:
        blind = [f"{look} ({kind})" for look, found in looks.items() for kind in KINDS if not any(kind in line for line in found)]
        if blind:
            wrong.append("THE CONTROL ISN'T SEEN by: " + "; ".join(blind))
    else:
        for look, found in looks.items():
            if found:
                findings.append(f"SOMETHING LEFT THE MACHINE, by {look}: {found}")
    if wanted is None:
        if not seen.result:
            wrong.append("no result")
        elif usual and (seen.result, seen.status) != (usual.result, usual.status):
            wrong.append(f"the result is {seen.result!r} with the status {seen.status}, and C0's is {usual.result!r} with {usual.status}")
    elif seen.absent and types:
        wrong.append("this firmware's menu has no shell, so this row can't be made, and no other row's look is shown to work")
    elif seen.absent:
        # Nothing was chosen, so nothing is claimed. The row says that, and isn't a fault.
        return wrong, findings
    elif not seen.chosen:
        wrong.append("no entry was chosen")
    if types in ("sets", "looks"):
        said = dict(seen.answers)
        shown = VALUE in said.get(f"set {SETTING}", "")
        if f"set {SETTING}" not in said or "=" not in said.get(f"set {ALWAYS}", ""):
            wrong.append(f"the shell's command doesn't show {ALWAYS}, which is always there, so this row says nothing")
        elif name == "V1" and not (shown and seen.stored):
            wrong.append(f"the setting was {'' if shown else 'NOT '}shown right after it was made, and {'is' if seen.stored else 'is NOT'} in the store that the start left")
        elif name == "V2" and (shown or seen.stored):
            findings.append(f"THE CHANGED SETTING IS STILL THERE: {'shown by the shell' if shown else 'not shown'}, {'in' if seen.stored else 'not in'} the store that the start left")
        elif name == "V3" and not shown:
            wrong.append("THE CONTROL: with the store that V1 left the setting isn't found either, so V2 says nothing")
    if name.startswith("E3") and seen.chosen and seen.back is None:
        wrong.append("the menu didn't come back, so the entry was still at work when the row ended")
    if name.startswith("E3") and seen.chosen and not net["sent"]:
        wrong.append("the machine sent nothing at all, so this row says nothing")
    if seen.ended == "by itself" or seen.ended == "at its limit":
        wrong.append(f"it ended {seen.ended}")
    return wrong, findings


def tell(row, seen, wrong, findings):
    if seen.entries:
        say(f"   the menu: {' | '.join(seen.entries)}")
        say(f"   chosen, as the firmware marked it: {seen.chosen or 'nothing'}" + (f". NOT THERE: this firmware's menu has no entry {row[1]!r}" if seen.absent else ""))
    say(f"   the firmware says that it started: {', '.join(seen.starts) or 'nothing that it names'}")
    say(f"   the machine sent: {seen.net['sent'] or 'nothing'}")
    say(f"   it got: {seen.net['answered'] or 'nothing'}")
    say(f"   addresses that aren't QEMU's own: {elsewhere(seen.net['sent']) or 'none asked for'}; names asked for: {seen.net['names'] or 'none'}")
    say(f"   {seen.looks} looks at the two lists. QEMU's: {sorted(seen.usernet) or 'no connection'}. The host's, for process {seen.process if seen.control else 'none'}: {sorted(seen.files) or 'nothing open'}")
    for words, said in seen.answers:
        say(f"   typed {words!r}, and the shell answered: {said[:220] or 'nothing'}")
    if row[0] == "V3":
        say("   this start had the store that V1 left, in place of the new one that the start file made")
    elif row[2] in ("sets", "looks"):
        say(f"   the store that this start left {'has' if seen.stored else 'does not have'} the setting's name in it")
    if row[2] == "asks":
        say(f"   the listener on 127.0.0.1 port {seen.listener.port} got: {seen.came or 'nothing'}")
    if seen.back is not None:
        say(f"   the menu was back {seen.back:.0f} s after Enter")
    if seen.remarks:
        say(f"   {'; '.join(seen.remarks)}")
    say(f"   ended {seen.ended}, status {seen.status}, reports {seen.reports}; {seen.result or 'no result'}")
    if row[1]:
        for line in [line for line in seen.keys.rows_of(seen.terminal.read_text(encoding='utf-8', errors='replace')).splitlines() if line.strip()]:
            say("   the terminal: " + line)
    say(f"   pictures: {', '.join(f'{file} at {when} s' for when, file in seen.pictures) or 'none'}")
    for words in findings:
        say("   FINDING: " + words)
    say("   " + ("as forecast" if not wrong else "NOT AS FORECAST: " + "; ".join(wrong)), flush=True)


class NotAllowed(Exception):
    """A line for the shell asks for an address or a name that this start may not ask for."""


class AnotherPage(Exception):
    """This firmware opens something else with Esc than the menu that this script knows."""


def load(path):
    """The key script as a module, with this script's words in its stand-in."""
    spec = importlib.util.spec_from_file_location("early_keys", path)
    keys = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(keys)
    if keys.STAND_IN.count(INTO) != 1:
        return None
    keys.STAND_IN = keys.STAND_IN.replace(INTO, MORE + INTO)
    return keys


def main(given):
    if given == ["--list"]:
        types_as = {"asks": ", with a request by UDP and one by TCP to this computer's own 127.0.0.1", "sets": ", where one lasting setting is made and shown", "looks": ", where that setting is looked for"}
        for name, wanted, types, network_open, _ in [*ROWS, *NEXT]:
            say(f"{name}: {wanted or 'no key'}" + types_as.get(types, "") +(", THE NETWORK OPEN: something must be seen" if network_open else ": nothing may leave"))
        return 0
    if len(given) < 5 or given[0].startswith("-") or any(name not in [row[0] for row in ROWS] for name in given[5:]):
        say("STOP: usage: --list, or KEYS OUT QEMU PACKAGE SUM [ROW...]")
        return 2
    out, real, package, only = pathlib.Path(given[1]), pathlib.Path(given[2]), pathlib.Path(given[3]), given[5:]
    for path, digest in ((pathlib.Path(given[0]), KEYS), (package, given[4])):
        if hashlib.sha256(path.read_bytes()).hexdigest() != digest:
            say(f"STOP: {path.name} has another hash")
            return 2
    keys = load(given[0])
    if keys is None or not shutil.which("lsof") or not (real.parent / "qemu-img").is_file() or len(str(out)) > 80:
        say("STOP: the key script's stand-in isn't the one that this script knows, there is no lsof or no qemu-img beside QEMU, or OUT is too long")
        return 2
    out.mkdir()
    say(time.strftime("%Y-%m-%d %H:%M:%SZ", time.gmtime()) + f", {shutil.disk_usage(out).free // 2**30} GiB free")
    version = subprocess.run([str(real), "--version"], capture_output=True, text=True, check=False).stdout.splitlines()
    say(version[0] if version else "a QEMU that names no version")
    usual, otherwise, found = None, [], []

    def run(row, name, after=None, store=None):
        nonlocal usual
        for number, delay in enumerate(TRIES, 1):
            this = name if number == 1 else f"{name}-{number}"
            say(f"== {this}, {time.strftime('%H:%M:%SZ', time.gmtime())}" + (": the firmware is told to wait" if delay is None else ""), flush=True)
            seen, opened = make(keys, out, real, package, row, this, delay, after, store)
            if opened:
                break
            others = [each for each in seen.starts if each not in usual.starts]
            if others:
                say(f"   this firmware answers Esc with {', '.join(others)}, and not with a menu that this script knows")
                raise AnotherPage
            say(f"   no menu opened: Esc came {TRIES[number - 1]} s after the keyboard was set up" + ("; made again" if number < len(TRIES) else ", and it was told to wait for one"))
        wrong, findings = judge(row, seen, usual)
        tell(row, seen, wrong, findings)
        if row[0] == "C0" and name == "C0":
            usual = seen
        if wrong:
            otherwise.append(name)
        if findings:
            found.append(name)
        return seen, not wrong

    for row in ROWS:
        if only and row[0] not in only and row[0] not in FIRST:
            continue
        seen, right = run(row, row[0])
        if row[0] == "C0" and not right:
            say("STOP: C0 isn't right, so no other row would say anything")
            return 2
        if row[0] == "X1" and not right:
            say("X1 ISN'T RIGHT: a look that is named there may be blind. The rows below still show the packets, the pictures and the end.")
        if row[0] == "V1":
            # Both in V1's folder. V2 as a tester starts again, V3 with the store that V1 left.
            kept = seen.top / "kept-firmware-variables.fd"
            for following in NEXT:
                store = seen.top / "store-again.fd" if following[0] == "V3" else None
                if store and kept.is_file():
                    shutil.copyfile(kept, store)
                run(following, following[0], seen, store)
        if row[0].startswith(("E", "V")):
            run((f"N-after-{row[0]}", None, False, False, 0), f"N-after-{row[0]}", seen)
    say(time.strftime("%H:%M:%SZ", time.gmtime()))
    say("all as forecast" if not otherwise else "not as forecast: " + ", ".join(otherwise))
    say("no finding" if not found else "FINDINGS in: " + ", ".join(found))
    return 1 if otherwise or found else 0


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1:]))
    except NotAllowed as why:
        say(f"STOP: {why}. Nothing of it was typed, and the machine is ended.")
        sys.exit(2)
    except AnotherPage:
        say("NOT RUN: no row on the menu's entries was made, and nothing is claimed of them. The picture is kept.")
        sys.exit(4)
