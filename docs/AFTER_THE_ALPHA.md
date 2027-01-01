# After the alpha: typing, text and an installer

The developer alpha ([the plan](ALPHA_PLAN.md)) starts in QEMU, checks itself and stops. This page says what comes after it, in order, as the fewest tasks: first typed input, then text and simple controls, then an installer that writes to a virtual disk. Each task says what must be decided before it starts. Task 1 landed on 10 December 2026. Tasks 2, 3 and 5 are partly built, for Alpha 2, and the others are not started (as of 26 December 2026). Task 4 is in section 5 since owner item 604; every task keeps its number.

**How to read it:**

- Everything here runs in QEMU. No physical machine in the declared scope exists to test on ([ADR-0009](adr/ADR-0009-hardware-targets.md)).
- A decision on an interface that programs depend on, or on a format, needs the approval of the owner, or of the Founder session under item 440, before anything is built on it (`CLAUDE.md` §1 and §84).
- Each task's size is given in batches. A batch is one merged set of changes, and from 30 November to 7 December 2026 the project merged about one a day. **Each size is an estimate, not a promise,** and none is measured.
- The coordinating session gives each task its number when it is assigned.

## 1. Typed input

**Built today:** a program receives typed keys. The kernel decodes the PC keyboard's PS/2 codes and hands each key to the one program that holds the keyboard's right, through the interface that [ADR-0022](adr/ADR-0022-typed-input.md) decided (TASKS item 289, landed on 10 December 2026). A US layout, a library above the kernel, turns keys into characters. One program shows them, Alpha 2's typing program (TASKS item 444).

**To decide first:**

- **How a program receives keys:** a kernel interface, reached through `system.core` with a right given at a program's start, as the display is ([ADR-0021](adr/ADR-0021-graphics-path.md) G2). A program without the right receives no key. As a kernel interface, it does not come before Diagnostics, the first service that the SDK builds from end to end (ADR-0011 N14 step 4). If its ADR makes input a service instead, Diagnostics is built first. This is a binary-interface decision, so it is the owner's, or the Founder session's under item 440.
- **What a key event carries:** the key's number from the keyboard page of the USB HID Usage Tables, never a PS/2 code, so that a USB keyboard later changes no interface. The layout, US first, is applied above the driver, not in the kernel's interface.
- **The secure attention key,** the key that only the system ever receives, so that no program can fake a password prompt (`CLAUDE.md` §52): the ADR says how it is kept from every program, though the screen that answers it comes with the compositor. It also says who may hold the right, and what happens to keys when a program loses the keyboard or ends (§58).
- **Which keyboard first:** PS/2, which QEMU's machine has and which the decoder already reads. A physical machine's keyboard is usually on USB, which waits for the USB driver (milestone M10).

**Decided on 7 December 2026:** [ADR-0022](adr/ADR-0022-typed-input.md), accepted by the Founder session under item 440 (decision items 501 to 509), with ADR-0005 Amendment 14. Task 1 is TASKS item 289. The owner answered item 510, how the Usage Tables' notice is read, the same day: yes.

**Task 1, keys to a program** (1 to 2 batches, estimate, not a promise). The keyboard's interrupt is connected, its codes are decoded, and the key events go through the new interface to the one program that holds the right. A boot test has QEMU type a fixed sequence of keys, and the program must receive exactly that sequence. A control runs a program without the right, which must receive nothing. **Landed on 10 December 2026** (TASKS item 289, pull request 323). The fuzz target of the keyboard's decoder followed on 1 January 2027 (TASKS item 307, pull request 715).

## 2. Text and simple controls

**Built today:** the kernel draws its own pages with one font, 8 by 16 pixels, of the printable ASCII characters, drawn by hand for this project. Programs have a software renderer, a library that fills and blends rectangles, and one program uses it to draw a frame on a screen the kernel lends it. The first parts of the text engine, a reader for font files, and a first label and text field are libraries (TASKS items 441, 442 and 445). One program shows text with them, Alpha 2's typing program, in English alone (TASKS item 444). It is loaded from a file of its own, signed with a test key (item 593), which TASKS items 246 to 248, not on this page, made possible.

**Decided first, in one ADR: [ADR-0024](adr/ADR-0024-text-and-first-controls.md), accepted on 2026-12-22 and 2026-12-23.** What it had to answer:

- **The font,** with its licence and source recorded (`CLAUDE.md` §4 and §51). Only English is built now (owner item 604). But the font, or its family, must be able to cover Latin, Devanagari for Hindi, and Telugu: the installer of the first public release offers all three languages ([INTERACTION.md](design/INTERACTION.md) §4 and §5; owner item 457), and adding one must change no control. Drawing our own, as the console font was drawn, is practical only for Latin at one size. An openly licensed font is the other way: `CLAUDE.md` §4 permits it as a non-code asset.
- **The Unicode 18.0 data** and its licence, recorded the same way.
- **Where the text engine runs:** as a library inside each program, or as a service.
- **What shaping is checked against,** for every script, though only Latin is built now (item 604): Unicode's own test files, the font's own data, and, when their languages are built, a person who reads Hindi and one who reads Telugu (INTERACTION.md §5), whom the owner arranges.
- **The first form of the controls and their events** (`CLAUDE.md` §50). Programs will depend on it, so it is the owner's decision, or the Founder session's under item 440. Decision item 597 fixes five things about it, and the ADR answers what each leaves open:
  - **Every control is a named node from its first line of code.** A node has a role, a name, a value, a state, the actions it takes, and its language and direction. A control without a name is not finished ([INTERACTION.md](design/INTERACTION.md) §2). The ADR lists the first roles and states, and says how a change is reported and what a node tells of a field that holds a secret. Who may read another program's nodes, or act on them, is item 588's, and comes with the compositor.
  - **Start and end, never left and right,** wherever a program gives a place. The ADR names what stays left and right, such as the arrow keys, and says which way those keys move in text that runs right to left.
  - **Sizes in units with a scale, never in pixels.** The ADR says what one unit is, so that a target of 24 by 24 units and text at 200% can be measured (INTERACTION.md §5). It says who sets the scale while nothing can read a screen's real size, and how a scale that is not a whole number is drawn.
  - **Every text carries its language and its direction,** a control's name included. The ADR says how one text holds a part in another language, and what is said of a text whose language nobody knows, such as a file's name.
  - **One thin layer between a control and the screen or window:** something to draw on, and a stream of events. A control sees nothing else. Until the compositor the layer is the lent screen and keyboard; at M8 it is a window, and the controls do not change. So its events have room from the start for a pointer, for a new size or scale, for gaining and losing the keyboard, and for the screen being taken back.
- **Keyboard layouts, as a small state machine** (item 597; [ADR-0022](adr/ADR-0022-typed-input.md) leaves them to this ADR). Key events go in and text comes out: any number of characters for one key, or none; keys that wait for the next one, such as an accent before its letter; layers, such as the one on the right Alt key; and Caps Lock. Today's US layout gives at most one character for a key and remembers nothing. The ADR says what clears a waiting key, which layout comes first for Hindi and for Telugu and from which free source, and how a field takes text, so that a typing method (item 588) can give it too.
- **Arabic and text that runs right to left** are designed in from the start, though they are built with M8: Unicode's bidirectional algorithm (UAX #9), and Arabic's joining and shaping. The font, or its family, covers Arabic too.

**Task 2, Unicode's rules** (2 to 3 batches, estimate, not a promise). Normalization, the division of text into what a reader sees as one letter and into words, and line breaking. ADR-0024 splits it: letters and line breaks come with Alpha 2 (TASKS item 441), words with Alpha 3, and normalization when something first compares two texts. Each is tested on the development computer against Unicode's own test files.

**Task 3, fonts, and Latin text on the screen** (2 to 3 batches, estimate, not a promise). A reader for the chosen font's files and a rasterizer that draws its letters. A font file is untrusted input, so the reader is fuzzed. A program shows a line of English.

**Task 4, Hindi and Telugu,** is in section 5 (owner item 604).

**Task 5, the first controls** (2 to 3 batches, estimate, not a promise). A label, a button and a text field with its cursor and a selection, moved between by the keyboard, in one program on a lent screen. Each is a named node from its first line of code, and sees only the thin layer. On the development computer, a test prints the nodes and does each action through them, and it must fail when a name is taken away. In QEMU, tests press the keys, as task 1 does, and check the nodes as well as the picture. The US layout does not use all that the layouts' state machine can do, and the layouts that will are in section 5 (item 604). So a layout made up for the test shows it: one key gives two characters, one waits for the next key, and one layer holds other characters. No person is offered that layout.

## 3. An installer that writes to a virtual disk

**Built today:** a driver that writes to QEMU's NVMe disk and reads it back, a reader of a disk's partition table (GPT), and a filesystem format for tests, with a reader tested on the development computer. No filesystem is mounted, and nothing is written to one.

**To decide first:**

- **The system partition's format:** for task 6's first version, FAT16 from ECMA-107 (section 4). For physical machines it is decided later.
- **How a program writes to a disk:** the SDK's storage interface, a first version that lists the disks and reads, writes and flushes the blocks of one. Formatting a disk is a dangerous operation, so it needs a right of its own (`CLAUDE.md` §31). Both are binary-interface decisions, so they are the owner's, or the Founder session's under item 440.
- **Diagnostics first, if storage is a service:** a design record says first which parts of the system run outside the kernel (item 578). If storage is one of them, Diagnostics (`system.diagnostics` 0.1, which serves the boot report; ADR-0011 calls it `intuence.diagnostics`, the name it had before item 583) is built before it, as ADR-0011 N14 step 4 orders.

**Task 6, writers for GPT and the system partition** (1 to 2 batches, estimate, not a promise). Its first test is whether QEMU's firmware starts from a GPT disk whose system partition is FAT16 and marked with the system partition's type. If it does not, the task stops and reports. Each writer is tested on the development computer. The partition table is read back by the project's own GPT reader, and both by QEMU's firmware, which must start from them.

**Task 7, the installer, onto a virtual disk** (2 to 3 batches, estimate, not a promise). A program that holds the right to format shows the empty disk and warns that everything on it will be lost. It waits for a confirmation typed on the keyboard, writes the partition table and the system partition with the loader and the kernel, flushes, and reads it all back. Then QEMU starts the machine from that disk alone, without the package's folder. A control cuts the install off halfway: the next start must see an unfinished disk and say so, and a second install must finish it.

**Not on this page; each comes with M9:** the guided installer of INTERACTION.md §4, which five or so people try on paper before it is built; the installed system's own filesystem, because today's format is for tests only and never ships ([ADR-0006](adr/ADR-0006-intuencefs.md) F7), so a format that can ship needs an ADR of its own, which item 585 plans, and its first version comes before M9, with Alpha 5; accounts, encryption, recovery, and Secure Boot with the project's own keys. A person who cannot see must be able to install alone before the first public release with an installer (owner item 457), so sound and speech, which are planned for M10, must come before that release.

**Tasks 1 to 3 and 5 to 7 together:** 10 to 16 batches, estimate, not a promise, after their decisions. Without task 1, which has landed, 9 to 14. Not counted: section 5's two tasks (item 604), and TASKS items 246 to 248.

## 4. For the owner: the system partition's format

**The question.** A UEFI computer starts from a system partition in FAT32 (UEFI 2.11 §13.3). The document that defines FAT32, and FAT's long file names, is Microsoft's "EFI FAT32 File System Specification", version 1.03. It opens with an agreement. Nobody in the project has accepted it, and accepting it is the owner's act. Below are what it asks and what else is possible. **None of this is legal advice.**

**What the agreement asks, in plain words.** This summary is made from the text that lane B's session read on 3 December 2026, a file whose history says that its agreement was updated on 30 March 2011. Nothing after the agreement was read, then or now, and nothing was downloaded for this page.

- **Who is bound:** anyone who downloads, copies or otherwise uses the document. Doing any of those is the acceptance; nothing is signed. The agreement is made with one person or one organisation, and the project has no organisation yet.
- **What it gives:** leave to copy the document only to make parts of products that follow it unchanged, with nothing changed, added or extended. And a promise that Microsoft will not sue over its patents, those filed by the end of 2010, that such a part cannot avoid. The promise does not cover what was not needed to follow the document, or what had a reasonable alternative.
- **Its main limit:** both cover only parts that only the firmware uses while the computer starts, and only for listed purposes. The purposes are: changing an operating system as far as it needs to work directly with UEFI firmware; imitating UEFI firmware; and firmware, programs and drivers that install, repair or maintain what the computer uses while it starts, give an operating system UEFI's runtime services, diagnose and correct failures, identify a computer or take its inventory, or manufacture, install and set up hardware, firmware or an operating system. Reading or writing FAT disks for anything else, such as a USB stick with a person's files, is not on the list.
- **It cannot be passed on:** neither the leave nor the promise can be transferred or given to others. The project publishes its code under MIT or Apache-2.0 for anyone to reuse. What that means for code written from the document is a question for an attorney.
- **When it ends:** at once for whoever starts a patent suit, over a product that follows the document, against Microsoft, its customers or its distributors, or against others who hold the same promise or their customers. Microsoft may also end it if its terms are broken, and then every copy must be destroyed.
- **Export:** whoever accepts agrees to follow the United States' export rules for the document and for anything made directly from it, and declares that no US agency has taken away their right to export.
- **The rest:** it covers that one version only. Microsoft gives no warranty, and its liability is at most what was paid or US$5, whichever is more. The law of Washington State applies if the document was obtained in the United States.
- **Copies on other websites** are the same document, with the same agreement at their start.

**What else is possible:**

1. **Accept the agreement.** A session then reads the document and writes the system partition's FAT32 within the agreement's limits. A FAT reader for a person's own disks would be a separate question.
2. **FAT16 from ECMA-107, for an installation medium.** ECMA-107 (1995) describes FAT12 and FAT16 with short names only, and lane B's reading found no terms of use in it. UEFI names FAT12 and FAT16 for removable media, and its firmware must find a boot volume on a CD by El Torito (UEFI 2.11 §13.3.2). Short names are enough, since the file a removable medium starts from on x86-64 is `\EFI\BOOT\BOOTX64.EFI` (§13.3.1.3). So a CD image is possible: ISO 9660, which Ecma publishes free as ECMA-119, holding a FAT16 boot image. That image could also start other virtual machine programs. The terms of ECMA-119 and of El Torito's document are read when that task starts.
3. **FAT16 for the installed disk's system partition too.** UEFI says that a system partition is FAT32, but also that every UEFI firmware must read FAT12, FAT16 and FAT32, and that the size of the medium chooses among them, by rules that are in Microsoft's document (§13.3 and §13.3.1.1). **What is seen:** QEMU 11.1.3, given a folder the way the alpha's start file gives it one, shows its firmware a disk with an old-style (MBR) partition table and one FAT16 partition of about 504 MiB. The alpha's loader starts from such a disk. That was checked on 7 December 2026 by reading the disk that QEMU makes. **What is not seen:** any physical machine's firmware, a GPT disk, or a partition marked with the system partition's own type. So this way would be tried firmware by firmware, and the machines in the declared scope cannot be tried yet.
4. **Not checked:** the SD Association's file system specification also describes FAT, and its site offers specifications under terms of their own. Nobody in the project has read those terms.

**The CTO session's recommendation:**

- **Use FAT16 from ECMA-107 now,** because it needs no agreement: for an installation medium (way 2), and for task 6's first version on QEMU's virtual disk (way 3). Whether QEMU's firmware starts from a GPT disk whose system partition is FAT16 is that task's first test.
- **Let an attorney read the agreement before it is accepted,** because the project has no organisation, publishes its code for anyone, and the agreement limits what the code may be used for.
- **Decide the system partition for physical machines after that,** between ways 1 and 3.

**Decided by the Founder session on 7 December 2026, under item 440:** this recommendation is accepted. Accepting Microsoft's agreement stays the owner's legal act, after an attorney has read it. Until then no session downloads the document, copies it, or reads past its agreement.

## 5. Before the first public release with an installer: Hindi and Telugu

**Decided by the owner on 22 December 2026 (item 604):** the alphas and the smallest desktop are in English only. Hindi and Telugu come before the first public release with an installer, or are decided again then. Until the owner changes it, item 457 stands: that release has all three languages in full. The design answers for every script from the start (item 492), so these tasks add data, shaping and layouts, and change no control.

**Task 4, Hindi and Telugu on the screen** (2 to 4 batches, estimate, not a promise). Shaping for Devanagari and Telugu from the font's tables. The cursor, the delete key and line breaks go by what a reader sees as one letter. A program shows a line of each, and a person who reads the language checks it. Arabic, with text that runs right to left, comes with M8.

**Task 8, typing in Hindi and in Telugu** (size not estimated). One keyboard layout for each language, on the state machine of section 2 and from the free source that the ADR names. In QEMU, tests press the keys and check the text in task 5's field, and a person who reads the language checks it.

An AI session wrote this page on 7 December 2026, and the Founder session accepted it the same day under item 440, with changes. No person has reviewed it. On 22 December 2026 the page took in decision items 578, 583, 585, 593, 597 and 604, and what had been built since.
