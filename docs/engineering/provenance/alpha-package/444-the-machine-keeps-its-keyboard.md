# TASKS item 444: the machine of a package has a keyboard controller again

- **Files:** `src/machine.rs`: the machine's type, its USB tablet and its keyboard controller, what its comment says of them, and the
  test `a_usb_tablet_stands_before_the_keyboard_s_controller`; `src/launcher.rs` and `tests/start_script.rs`: the machine that the
  tests expect in both start files
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-31
- **Applicable specifications:** QEMU's manual, "USB emulation", on `usb-tablet` and `qemu-xhci`, and "QEMU Monitor", on `info mice`,
  read on 2026-12-31
- **Architecture decision:** ADR-0013 N4, with its note of 2026-12-31; ADR-0024 T12; TASKS item 444
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session's (an AI session), on 2026-12-31. The Chief Security Architect's session, an AI session: read
  `machine.rs`, this entry and the records of the first starts on 2026-12-31, and what was added to this entry by 2027-01-01, by
  reading alone. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** what QEMU itself names as its current pointing device, asked again and again in a start of the package's machine:
  - **macOS** (an Apple M1 Max, QEMU 11.2.0 with its firmware, 2026-12-31): the USB tablet at every look, 1,333 to 1,339 in each of five
    machines, one for each kind of USB controller. The control, with the virtio tablet, lost to the mouse as the loader left the firmware,
    and it stayed so for the other 1,028 of 1,334 looks
  - **Windows** (GitHub's runner, QEMU 11.2.0, run 53027264110): the USB tablet at 1,535 of 1,535 looks. The control lost at 1,012 of
    1,564, from the same moment on
  - **Ubuntu** (GitHub's runner, QEMU 8.2.2 with KVM, run 53027264110): the USB tablet at 187 of 187 looks. **The control kept its place
    there too,** at 151 of 151. So this look does not show there that the change was needed. It shows that this QEMU names the mouse when it
    is told to use it, and that the mouse was in the new machine's list
  - The first of the two runs, 53025793738, was red: on Ubuntu the look called itself not run, since the control never showed the mouse,
    and on Windows the job stopped before the look by a mistake in it. The look was changed after that, as the line on Ubuntu says
  - **The list on the host** (macOS, 2026-12-31): the package's tests on the joined draft, 96, 4 and 85, all green. Four planted faults in
    the list, each alone, all caught as forecast: the virtio tablet back in its place, the keyboard's controller first, the machine's own
    controller left on for KVM alone, and a device of the person's own computer beside the tablet
  - **The package's own boots** (macOS, 2026-12-31 and 2027-01-01, on the joined drafts): `cargo xtask package-test` started the package by
    `start.sh`, and the test's keys reached the program. At its first page and at its question QEMU named the USB tablet. Two planted
    faults, each in a start of its own, were refused at the first page by that look: a machine without the tablet, and one whose mouse
    stands in front of it
  - **A pointer that never rests** (macOS, QEMU 11.2.0, 2027-01-01): 4,168 moves from edge to edge of the screen in 44 s, up to the last
    page, the longest pause 16 ms by QEMU's own trace. The result, the record line for line and the last page pixel for pixel were those
    of the start beside it without a move
- **Known external firmware/data dependencies:** unchanged
- **Open-source references consulted (§3):** none

## Narrative

Until now the start files gave QEMU a machine without a keyboard and mouse controller. The reason was a click in QEMU's window,
which would hold the pointer of the person's own computer (TASKS item 253). It also meant that no key reached a program in the
package.

**The program that a person types into needs the keyboard.** So the machine has the controller again. But that controller brings a
mouse, and QEMU has one current pointing device. While that is the mouse, a click in the window takes the person's pointer.

**The tablet that the machine had already could not hold the mouse off.** It was a virtio tablet. It was the current device until the
loader left the firmware, and the mouse was from then on. That was seen with QEMU 11.2.0 on a Mac and on Windows. On Ubuntu, with QEMU
8.2.2, the virtio tablet kept its place.

**A USB tablet did hold it off,** at every look from the machine's first moment to the last page, behind each kind of USB controller
that QEMU's manual names. So the machine has a USB tablet in the old one's place, on an xHCI controller, and the keyboard's controller
is a device that stands behind both.

**What changes in the machine, by name:**

- One PCI function stands in another's place: the USB controller for the virtio tablet. The bus has nine, as before.
- The system has no driver for it. At its first step on the bus it takes the controller's right to reach the memory, and reads back that
  it is gone. It never gives that right again, and the controller has no mapping behind the IOMMU.
- The controller has a PCI Express capability, which the virtio tablet had not. So one line of the record says "2 of 9 functions" where
  it said "1 of 9", and the package's test expects that.
- **The firmware now drives a USB controller before our loader runs,** which it did not do before in this machine. On the Mac, QEMU gave
  the tablet's USB address as 0 at the first look, and as 1 at the loader's first line.

**What it costs,** on that Mac with QEMU's software processor, in ten starts of each machine in turn, each alone (2026-12-31):

| The machine | To the loader's first line, median | Free frames as the kernel begins |
|---|--:|--:|
| As it was: the virtio tablet, no keyboard's controller | 1,475.5 ms (1,374 to 1,518) | 114,233 |
| With the keyboard's controller behind it | 1,555.5 ms (1,462 to 1,687) | 114,226 |
| As it is now: the USB tablet and the keyboard's controller | 1,724 ms (1,646 to 1,795) | 114,205 |

So the firmware takes a quarter of a second longer in all, and two thirds of that are the USB controller's. It holds 112 KiB more when the
kernel begins, 84 of them for the USB controller. **With little memory nothing changes:** with 64 MiB each of the three stops in the
loader, which finds no room for the kernel. With 96 MiB each stops in the kernel, which says that it has too little memory: 78 MiB free,
where its checks need 104.

**Two checks of the package have something to test now:** the keyboard's controller and the keyboard. A package's own kernel no
longer expects them to have nothing to test. If one of them does, the start asks for a report.

**Keys reach the firmware and our loader too now,** before the system looks at them. A tool pressed them on one Mac, with QEMU 11.2.0 and
its firmware (2026-12-31 and 2027-01-01), each in a start of its own:

- **Esc, once, in about 0.3 s** after the firmware has set the keyboard up, opens the firmware's own list, "Please select boot device:". It
  stays until a key comes. Esc or Enter closes it, and the start goes on as always. Both start files and `START-HERE.txt` say so.
  *(Since 2027-01-02 they say to close the window and to start again, since another firmware has a page on which Esc leads nowhere:
  [the entry on that row](425-one-row-for-either-page-of-the-firmware.md).)*
- **The list's entries** lead to the firmware's settings, to its shell, to the test disk and to four starts by network. Each was chosen
  once. With `restrict=on` nothing left QEMU: two requests that were sent to this computer on purpose, one by UDP and one by TCP, came out
  with the network open, and not with the package's own words. The network starts gave up by themselves after about a minute, and the list
  was back. Each next start in the same folder was as always. **No start asked for another computer than this one.** That none can be
  reached rests on what QEMU's manual says of `restrict=on`.
- **A setting that was changed in the firmware's shell was gone at the next start,** because the start file gives each start a new store.
  It was there again only when the old store was put back by hand. That was shown for one setting. For the test disk, and on Windows,
  it rests on reading the two start files.
- **Control, Alt and Delete in the first half second of our loader** end the machine, since QEMU is told not to start it again. The start
  file then says that there is no result, with status 1. So a log that ends before the kernel's first line can come from these three keys,
  and whoever reads such a report asks for them.
- **A key that is held down** made our loader come up to 8 s later on the Mac, in six starts, since the firmware reads about 257 repeats of
  it first. Nothing else changes.

**On Windows a tool pressed Esc and those three keys too:** on GitHub's Windows with QEMU 11.2.0 and its software processor, on a branch that
is never merged (2027-01-01).

- **One Esc alone,** 200 ms before our loader came in a start without a key, opened the list. It stood for five seconds, and one more Esc
  closed it. Then our system started as always (run 53149171582). In seven starts of the run before, Esc came at least 0.8 s before our
  loader, and there was no list (run 53146544883).
- **Esc pressed again and again,** eleven times in the first 2.7 s, opened the list and closed it, and our system started as always
  (run 53139863472). So a repeated Esc does no harm there either.
- **Control, Alt and Delete** right behind our loader's first line ended the machine in each of the three runs. The start file said that
  there is no result, with status 1.

**On Ubuntu 26.04 a tool tried the list, the network and the three keys too,** with Ubuntu's own QEMU 10.2.1 and its firmware, on a branch
that is never merged (2027-01-01, run 53166302493). The package was the one of `main` before this change (`7cc6f439`), and the tool gave it
the three new devices of this machine.

- **One Esc** opened the list. One more Esc, or Enter, closed it, and our system started as always. Control, Alt and Delete ended the
  machine, and the start file said that there is no result, with status 1.
- **Each of the four network entries** was chosen once. Each asked four times for an address and gave up after about a minute, and the list
  was back.
- **With the package's own words nothing left QEMU:** neither the requests to this computer, one by UDP and one by TCP, nor one by TCP to
  192.0.2.1, an address that is kept for documents and is nobody's. With the network open the two requests to this computer came out, so the
  looks can see such a thing. A request to another computer by IPv6 wasn't tried, and none by a computer's name.
- **A setting that was changed in the firmware's shell** was gone at the next start, and there again only with the old store.
- **A key that was held down, or pressed again and again,** made our loader come 8 s later in six starts. In two starts a held key was
  repeated more slowly, as a Mac's own keyboard repeats it, and our loader came 22.5 s later. Nothing else changed.

**With Debian 13's QEMU 10.0.13 and its firmware this couldn't be tried:** an early Esc brings the firmware's setup page there, and not the
menu (run 53178215868). One more Esc, or Enter, didn't lead on, and the next start was right again each time. In what did run there, nothing
left QEMU.

**On one Mac with QEMU 11.2.0 a person clicked in the window** on 2027-01-01. The pointer wasn't taken, and the person saw the arrow all
the time.

**For whoever reads a report:** a letter key that is held down can give one letter or a row of them. On that Mac it gave one. So neither is
a fault of the program by itself, and a report on it needs the system's name and QEMU's version first. Nobody has tried it on Linux or
Windows yet.

**What this does not show.** The host's test holds the machine's list and its order, and not what QEMU makes of them. That was looked at
in QEMU itself, on the three systems that the package names, with one version of QEMU on each. The package's test asks for it in a real
start. Of the early keys, Esc and the three keys together were tried on that one Mac and on GitHub's Windows. On Ubuntu a tool tried
Esc, Enter, a letter, F2 and the three keys together. No person has clicked in the window on Linux or Windows yet.
