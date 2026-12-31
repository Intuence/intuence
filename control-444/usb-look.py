# TASKS item 444: does a USB tablet stay QEMU's current pointing device on this system too? For Linux, Windows and macOS. On a control branch only,
# never merged.
# usage: python3 -I usb-look.py QEMU CODE VARIABLES PACKAGE OUT [kvm]
#   QEMU       the qemu-system-x86_64 that the package's start file takes on this system
#   CODE       the firmware's code, and VARIABLES its settings, unused: the two files that the start file copies into the package's folder `run`
#   PACKAGE    an unpacked package that its own start file has started once with --headless. This look holds CODE and VARIABLES against what that start
#              has left in `run`. So it's the same firmware that a tester gets. The package is copied, and nothing is written into it
#   OUT        a folder for the results, which must not exist yet
#   kvm        for a second run on Linux: the start file's machine for KVM
# It needs Python 3.9 or newer and nothing else. On our Mac it runs inside `xtask exclusive`.
#
# First QEMU's version, and whether it lists the three devices by name. Then two machines, one behind the other. Each is the package's own, with its words
# taken out of its start.sh, but for what points, the window, the monitor and the record:
#   the control   the virtio tablet, and the keyboard's controller behind it. On our Mac the controller's mouse is the current device from the moment that
#                 the loader leaves the firmware. A firmware that doesn't start the mouse may leave the tablet in its place. It ends ten seconds
#                 later. Then QEMU is told by hand to use the mouse (`mouse_set`), and has to name it: so this look can see a mouse in front
#   USB           a USB tablet behind an xHCI controller, and the keyboard's controller behind both. It ends five seconds after the system's result
# QEMU is asked `info mice` by a monitor on this computer's own address, as often as it answers until five seconds after the kernel's first line, and every
# second from then on. A star marks the current device, and "(absolute)" stands behind one that says where it is. The rule is the Founder session's: the
# tablet is the current one AT EVERY LOOK. `info usb` is asked twice, at the first look and at the loader's first line: a device that has got an address by
# then was started by the firmware.
# There is no window, and no key and no pointer is sent. The machine's network ends in QEMU. The look ends its own two machines and touches no other.
# Exit: 0 YES, 1 NO, 2 NOT RUN (QEMU doesn't name the mouse even when it's told to use it, or a machine gave no answer), 9 STOP.
import datetime
import json
import os
import re
import shlex
import shutil
import socket
import subprocess
import sys
import tempfile
import threading
import time

USB = ["-device", "qemu-xhci,id=usb", "-device", "usb-tablet,bus=usb.0"]
TABLET = ["-device", "virtio-tablet-pci,disable-legacy=on"]
KEYBOARD = ["-device", "i8042"]
NAMES = ("i8042", "qemu-xhci", "usb-tablet")
CONTROL = "the control"
MACHINES = {CONTROL: [*TABLET, *KEYBOARD], "USB": [*USB, *KEYBOARD]}
PROCESSORS = {
    "software": ["-machine", "q35,i8042=off", "-cpu", "max"],
    "kvm": ["-machine", "q35,i8042=off,accel=kvm,kernel-irqchip=split", "-cpu", "host"],
}
LOADER, LEAVES, KERNEL, RESULT = "intuence-boot: ", "intuence-boot: exiting boot services", "intuence-kernel: ", "alpha: RESULT: "
RECORD = "intuence-log.txt"
# What the start file says itself, and this look says otherwise.
ITS_OWN = ("-display", "-monitor", "-serial")
POINTS = ("virtio-tablet-pci", "qemu-xhci", "usb-tablet", "i8042")
LONGEST = 600


def stop(why):
    print(f"STOP: {why}")
    sys.exit(9)


def taken_from(script):
    """The machine's words in the text of start.sh, without what points, the window, the monitor and the record."""
    parts = re.findall(r'^set -- "\$@" \\\n(.*?-serial file:\S+)\n', script, re.DOTALL | re.MULTILINE)
    if len(parts) != 1:
        stop("start.sh isn't as this look knows it")
    words = iter(shlex.split(parts[0].replace("\\\n", " ")))
    kept = []
    for word in words:
        if word in ITS_OWN:
            next(words)
        elif word == "-device":
            device = next(words)
            if device.split(",")[0] not in POINTS:
                kept += [word, device]
        else:
            kept.append(word)
    if any("$" in word for word in kept) or "file=run/firmware-code.fd" not in " ".join(kept):
        stop("the machine's words in start.sh aren't as this look knows them")
    return kept


def same(one, other):
    """Whether two files have the same bytes."""
    with open(one, "rb") as first, open(other, "rb") as second:
        return first.read() == second.read()


def the_record(folder):
    try:
        with open(os.path.join(folder, RECORD), encoding="utf-8", errors="replace") as file:
            return file.read()
    except OSError:
        return ""


def reached(port, program):
    """The connection to `port` once `program` listens there, or nothing if that program ends or 20 seconds go by."""
    until = time.monotonic() + 20
    while program.poll() is None and time.monotonic() < until:
        try:
            return socket.create_connection(("127.0.0.1", port), 5)
        except OSError:
            time.sleep(0.05)
    return None


class Asked:
    """QEMU's monitor. Its answers are read beside, so that no wait here can hold QEMU up."""

    def __init__(self, one):
        one.settimeout(None)
        self.one, self.said = one, bytearray()
        threading.Thread(target=self.reads, daemon=True).start()
        # Its greeting first, or the first answer would be taken for it.
        self.prompt_behind(0)

    def reads(self):
        try:
            while part := self.one.recv(4096):
                self.said.extend(part)
        except OSError:
            pass

    def prompt_behind(self, begins):
        until = time.monotonic() + 10
        while time.monotonic() < until and not bytes(self.said[begins:]).rstrip(b" ").endswith(b"(qemu)"):
            time.sleep(0.002)

    def tells(self, command):
        try:
            self.one.sendall(f"{command}\n".encode())
        except OSError:
            pass

    def answers(self, command, wanted):
        """The rows of QEMU's answer that hold one of `wanted`, on one line."""
        begins = len(self.said)
        self.tells(command)
        self.prompt_behind(begins)
        text = re.sub(r"\x1b\[[0-9;]*[A-Za-z]", "", bytes(self.said[begins:]).decode("utf-8", "replace")).replace("\r", "")
        return " | ".join(row.strip() for row in text.split("\n") if any(word in row for word in wanted))

    def mice(self):
        return self.answers("info mice", ("Mouse #", "No mouse"))

    def usb(self):
        return self.answers("info usb", ("Device ", "USB support not enabled"))


def look(name, qemu_file, code, variables, package, words, processor):
    """What QEMU says of the machine `name` at each look, with the moment, and what the system came to."""
    with tempfile.TemporaryDirectory() as top:
        folder = os.path.join(top, "package")
        # Without what an earlier start left there.
        shutil.copytree(package, folder, ignore=lambda at, _: {"run", RECORD} if at == package else set())
        os.makedirs(os.path.join(folder, "run"))
        for source, target in ((code, "firmware-code.fd"), (variables, "firmware-variables.fd"), (os.path.join(folder, "test-disk.img"), "test-disk.img")):
            shutil.copyfile(source, os.path.join(folder, "run", target))
        with socket.socket() as free:
            free.bind(("127.0.0.1", 0))
            port = free.getsockname()[1]
        given = [qemu_file, *PROCESSORS[processor], *words, *MACHINES[name], "-display", "none", "-serial", f"file:{RECORD}"]
        given += ["-chardev", f"socket,id=look,host=127.0.0.1,port={port},server=on,wait=off", "-mon", "chardev=look"]
        with open(os.path.join(top, "said"), "wb") as said:
            qemu = subprocess.Popen(given, cwd=folder, stdin=subprocess.DEVNULL, stdout=said, stderr=subprocess.STDOUT)
        since = time.monotonic()
        looks, usb, ended, left, spoke, by_hand = [], [], None, None, None, ""
        try:
            one = reached(port, qemu)
            asked = Asked(one) if one else None
            if asked:
                usb.append(asked.usb())
            while asked and qemu.poll() is None and time.monotonic() - since < LONGEST:
                text = the_record(folder)
                now = time.monotonic()
                if LOADER in text and len(usb) == 1:
                    usb.append(asked.usb())
                left = left or (LEAVES in text and round(now - since, 3)) or None
                spoke = spoke or (KERNEL in text and round(now - since, 3)) or None
                ended = ended or (RESULT in text and now) or None
                looks.append((round(time.monotonic() - since, 3), asked.mice()))
                now = time.monotonic()
                if ended and now - ended > 5 or name == CONTROL and spoke and now - since > spoke + 10:
                    break
                time.sleep(0.002 if spoke is None or now - since < spoke + 5 else 1)
            mouse = re.search(r"Mouse #([0-9]+): [^|]*PS/2 Mouse", looks[-1][1]) if looks else None
            if asked and name == CONTROL and mouse and qemu.poll() is None:
                asked.answers(f"mouse_set {mouse[1]}", ())
                by_hand = asked.mice()
            if asked:
                asked.tells("quit")
                qemu.wait(20)
        except subprocess.TimeoutExpired:
            pass
        finally:
            if qemu.poll() is None:
                qemu.kill()
            qemu.wait()
        with open(os.path.join(top, "said"), encoding="utf-8", errors="replace") as file:
            heard = file.read()
        return {"looks": looks, "usb": usb, "left": left, "spoke": spoke, "ended": ended is not None, "by hand": by_hand, "qemu said": heard, "record": the_record(folder)}


def current(answer):
    """The device with the star in one answer, or nothing."""
    stars = [device for device in answer.split(" | ") if device.startswith("*")]
    return stars[0] if len(stars) == 1 else ""


def stretches(looks):
    """The current device from look to look: each with its first and its last moment and the number of looks."""
    found = []
    for at, answer in looks:
        device = current(answer) or "NO ANSWER"
        if found and found[-1][0] == device:
            found[-1][2], found[-1][3] = at, found[-1][3] + 1
        else:
            found.append([device, at, at, 1])
    return found


def verdict(found):
    """What the two machines came to, in words, and the status that this look ends with."""
    for name, one in found.items():
        if not one["looks"] or one["spoke"] is None:
            return f"NOT RUN: {name}: no answer, or the kernel never spoke. QEMU said: {one['qemu said'].strip()[-400:] or 'nothing'}", 2
    tablet = {name: ["absolute" in current(answer) for _, answer in one["looks"]] for name, one in found.items()}
    if "PS/2 Mouse" not in current(found[CONTROL]["by hand"]):
        return "NOT RUN: QEMU doesn't name the mouse as its current device even when it's told to use it, so this look can't tell on this system", 2
    if "PS/2 Mouse" not in found["USB"]["looks"][-1][1]:
        return "NOT RUN: the new machine has no mouse in QEMU's list, so nothing could take the tablet's place", 2
    if not all(tablet["USB"]):
        return f"NO: the USB tablet isn't the current device at {tablet['USB'].count(False)} of {len(tablet['USB'])} looks", 1
    if not found["USB"]["ended"]:
        return "NO: the USB tablet is the current device at every look, but the system didn't come to its result", 1
    lost = tablet[CONTROL].count(False)
    old = f"the mouse took its place at {lost} of {len(tablet[CONTROL])} looks" if lost else f"it kept its place at all {len(tablet[CONTROL])} looks"
    return f"YES: the USB tablet is the current device at every one of {len(tablet['USB'])} looks. The old tablet, in the control: {old}", 0


def main():
    if len(sys.argv) not in (6, 7) or sys.argv[6:] not in ([], ["kvm"]):
        stop("QEMU CODE VARIABLES PACKAGE OUT [kvm]")
    qemu, code, variables, package, out = map(os.path.abspath, sys.argv[1:6])
    processor = "kvm" if sys.argv[6:] else "software"
    for given, copied, whole in ((code, "firmware-code.fd", True), (variables, "firmware-variables.fd", False)):
        left = os.path.join(package, "run", copied)
        if not os.path.exists(left):
            stop(f"{left} isn't there: start the package once with its own start file and --headless")
        # The settings have been written to in that start, so only their size can be the same.
        if not (same(given, left) if whole else os.path.getsize(given) == os.path.getsize(left)):
            stop(f"{given} isn't what the package's own start has taken")
    with open(os.path.join(package, "start.sh"), encoding="utf-8") as file:
        words = taken_from(file.read())
    os.mkdir(out)
    began = f"{datetime.datetime.now(datetime.timezone.utc):%FT%TZ}"
    asks = [subprocess.run([qemu, *what], capture_output=True, text=True, stdin=subprocess.DEVNULL, timeout=60, check=False).stdout for what in (["--version"], ["-device", "help"])]
    named = {name: f'name "{name}"' in asks[1] for name in NAMES}
    said = [f"{began}, {sys.platform}, {processor}, {asks[0].splitlines()[0] if asks[0] else 'no version'}", f"by name in its list of devices: {named}"]
    found = {}
    for name in MACHINES:
        found[name] = one = look(name, qemu, code, variables, package, words, processor)
        with open(os.path.join(out, f"{name.split()[-1]}.record.txt"), "w", encoding="utf-8") as file:
            file.write(one["record"])
        said.append(f"{name}: the loader left at {one['left']} s, the kernel's first line at {one['spoke']} s; {len(one['looks'])} looks; USB: {one['usb']}")
        said += [f"  from {begins} to {ends} s, {count} looks: {device}" for device, begins, ends, count in stretches(one["looks"])]
        said += [f"  the whole list at the last look: {one['looks'][-1][1]}"] if one["looks"] else []
        said += [f"  told by hand to use the mouse: {one['by hand'] or 'no answer'}"] if name == CONTROL else []
    said += [row.split("alpha: ")[1] for row in found["USB"]["record"].splitlines() if RESULT in row]
    with open(os.path.join(out, "found.json"), "w", encoding="utf-8") as file:
        json.dump({name: {key: value for key, value in one.items() if key != "record"} for name, one in found.items()}, file, indent=1)
    words, status = verdict(found)
    with open(os.path.join(out, "verdict.txt"), "w", encoding="utf-8") as file:
        file.write("\n".join([*said, words]) + "\n")
    print("\n".join([*said, words]))
    return status


if __name__ == "__main__":
    sys.exit(main())
