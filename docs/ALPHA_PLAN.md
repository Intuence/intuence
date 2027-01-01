# The alpha plan

An alpha is one package of Intuence Operating System that a tester starts. This page says what each alpha lets you do, what it is waiting for, how it is tested, and what it cannot do.

**Where we are:** Alphas 0 and 1 are reached, and Alpha 2 is being built. **Alpha 1 is published for testing:** [the guide for testers](ALPHA_TEST_GUIDE.md) says how to get it and start it.

## At a glance

<!-- PROGRESS.md reads the states from this table. After a change here, run `cargo xtask progress` and commit PROGRESS.md with it (docs/requirements/README.md, "Changing the matrix"). -->

| Alpha | What you can do with it | What has to come first | State |
|---|---|---|---|
| [**0**](#alpha-0-it-starts-checks-itself-and-stops) | Start it, watch it check itself, and read the result | Nothing: it is done | **Reached** on 18 December 2026 |
| [**1**](#alpha-1-the-same-made-sturdier) | The same, made sturdier, and clearer about why it stopped | Nothing: it is done | **Reached** on 23 December 2026, and [published](https://github.com/Intuence/intuence/releases/tag/v0.1.0-alpha.1) |
| [**2**](#alpha-2-you-type-and-a-program-shows-it) | Type in English and see your words | The faults that Alpha 1's tests found; starting a signed program from a file; one design for text and controls | **Being built** |
| [**3**](#alpha-3-the-first-controls) | Move between a label, a button and a text field by keyboard, and edit text | The same design as for Alpha 2 | Planned |
| [**4**](#alpha-4-it-installs-onto-a-virtual-disk) | Install it onto a virtual disk, and start it from that disk | A design for what runs outside the kernel, and for how a driver runs | Planned |
| [**5**](#alpha-5-you-save-a-file-and-find-it-again) | Write a few lines, save them, start again and find them | Two designs: the filesystem and encryption | Planned |
| [**After 5**](#after-alpha-5-the-smallest-desktop) | Use a text editor and Settings, in windows | Alpha 5, and a design for keyboards and pointers | Planned, with no number yet |

**They come in this order, and none has a date.** Two waits are longer than the table suggests:

- **After Alpha 1,** there is a longer wait with nothing new to try, because the way every later program starts is built before Alpha 2.
- **Alpha 5** needs two designs that the owner accepts before anything is built on them.

**All of them have this in common:**

- They run only in QEMU, a free program that runs a computer inside yours. They are not for a real computer.
- They are not for real files. Nobody should keep anything in them that they need.
- They are in English only, and so is the smallest desktop. Hindi and Telugu come before the first public release with an installer, or are decided again then.
- Whether one goes to anyone outside the project is the owner's decision, each time.

## Alpha 0: it starts, checks itself and stops

**Reached on 18 December 2026. Not published.**

**What it does.** One file starts it in QEMU on a Mac, on Linux or on Windows. Its first page says what it is and is not. It runs 87 checks, a test program draws a picture for about 8 seconds, and a result page stays until you close the window. The whole record goes to `intuence-log.txt`. The checks show, among other things, that:

- a program that breaks a memory rule on purpose is ended, and the others go on;
- one example program cannot change another's memory;
- two example programs exchange messages, and every answer is right;
- test data is written to a virtual disk and read back;
- a small file comes from QEMU's own network, not from the internet.

Its screens: [the first page](assets/alpha/d49cd4d2-abaacae9-page-1.png), [the picture](assets/alpha/d49cd4d2-abaacae9-picture.png) and [the result](assets/alpha/d49cd4d2-abaacae9-result.png).

**How it was tested:**

1. **QA's run,** on 17 December 2026 ([report 9](engineering/QA_REPORT_ALPHA_9.md)). No test of the package failed in 72 starts on macOS. By QA's own rule that is still not a pass: three tests were not run in full, one was not run (D7, because the screen was locked), and nine need a person. The Founder session, the AI session that decides for the owner within set limits, ruled that it was enough to go on, with each of those named.
2. **The Founder session's start,** the same day.
3. **The owner's start,** on 18 December 2026, in a window and in full screen. 86 of 87 checks passed both times, and the one failure was the expected one.

**What it cannot do, or what was not checked:**

- It shows nothing you type and takes no click.
- It has never fully started on a physical computer.
- No person has started it on Linux or on Windows. GitHub's machines did.
- On QEMU's software processor, the check of the speculation controls always fails. Programs are then not fully protected from each other, and the record calls the result "degraded".
- Its signature uses a test key that anyone can use.
- AI tools wrote almost all of it, and no person has reviewed it line by line.
- In full screen on a 16:9 display it leaves black bands at the sides, because its picture is 16:10.
- No person tried the pointer or the window's close button.

**The exact file:**

| | |
|---|---|
| **Name** | `intuence-operating-system-0.1.0-dev-abaacae9c54d-not-for-publication.zip` |
| **SHA-256** | `d49cd4d2ff8e89a3403457b5c9dfe1359de23589401b307bc315248400cc8593` |
| **Built from** | commit `abaacae9c54d8ecd7456a7d313c89590bca3199e`, `main`'s merge of pull request 511 |
| **What its first page calls it** | "Intuence Operating System 0.1.0-dev, build 0" |

From Alpha 1 on, an alpha's first page gives the number that this page gives, such as "Alpha 1".

## Alpha 1: the same, made sturdier

**Reached on 23 December 2026, and [published for testing](https://github.com/Intuence/intuence/releases/tag/v0.1.0-alpha.1).** It adds nothing new to try. It is Alpha 0 with the faults put right that its tests and reviews found. [README shows its screens](../README.md#what-you-see-when-it-starts).

The numbers in brackets, here and below, are tasks in [`TASKS.md`](engineering/TASKS.md).

**What changed since Alpha 0:**

- **Fewer ways for a program to stop the whole system.** The kernel has checks that halt the machine when something is wrong. Claude followed every path from a program's requests and faults to one of these checks. Where it could not rule out that a program sets one off, the kernel was changed. By that reading, those that are left on these paths halt only if the kernel itself has a fault (items 350 and 367). The checks in the kernel's own work are not settled yet, and that work can use data that a program left behind (item 412).
- **When it stops, it says why more clearly.** The boot loader's refusal breaks its lines between words, and two kinds of stop that a start without a window could not name now have a line it knows (items 386 and 378).
- **On Windows, the start file is sturdier.** It no longer waits for good when QEMU does not close, and it shows text from inside the virtual machine safely (items 399, 385 and 392).
- **On Windows, a start without a window says what Windows may ask after Ctrl+C.** If you answer No, it now ends at once. Before, it waited more than two minutes and then showed a row that was not true (item 400).
- **The tests are written against QEMU 11.2.0** (item 379).
- **It brings the firmware file that QEMU 11.2 no longer includes** (item 389).
- **The testers' guide says plainly** what full screen looks like on a wide display (item 387).
- **One check says what it saw,** and not only that it ran (item 381).
- **It is built with Rust 1.100.1** (item 372).
- **On a slow computer, fewer starts should report a fault that is only the computer's slowness** (item 394). So far, only our own tests with planted faults have shown it: no slow computer has used it yet.
- **Two small parts of the kernel have mathematical proofs,** with a tool called Verus: how it keeps track of free memory, and how it checks a program's handles (items 149 and 382). The proofs are about the source code, and they change nothing in the build.
- **It says which alpha it is.** The number is in the name of the package's folder, on the first line of its two pages, and in its start files (items 393 and 403).

**How it was tested:**

1. **QA's run,** on 23 December 2026 ([report 10](engineering/QA_REPORT_ALPHA_10.md)). In 98 starts on a Mac with QEMU 11.2.0, one test failed: with 64 MiB of memory the start stops early, and its message doesn't say that memory was the reason. It is among the limits below. By QA's own rule the package has not passed: beside that failure, three tests were not run in full, and nine need a person. The size of the window, which could not be measured for Alpha 0, was measured: the whole page fits. The Founder session ruled that it was enough to go on, with each of those named.
2. **The Founder session's start and the one on the owner's behalf,** on 23 December 2026. Claude made them once, as one round for both. In a window it saw the first page, the picture and the last page, and in full screen the same: 86 of 87 checks passed both times, and the one failure was the expected one. The owner has pictures of the screens. It did not try the pointer, the window's close button, or Command and Tab in full screen, because its tools could not reach QEMU's window.

**No person started Alpha 1 before this was written.** The owner gave the last test to Claude (owner item 612), and decided that Alpha 1 can be published without three people from outside trying it first (owner item 613).

**What it cannot do, or what was not checked:**

- It shows nothing you type and takes no click.
- It has never fully started on a physical computer.
- No person has started it on any system. GitHub's machines started it on Linux, on Windows and on a Mac. On Windows they built it there from the same source, and that file has other bytes. On the Mac, one check was not measured in two of three starts, because that computer was too slow at the time.
- On QEMU's software processor, the check of the speculation controls always fails. Programs are then not fully protected from each other, and the record calls the result "degraded".
- Its signature uses a test key that anyone can use.
- AI tools wrote almost all of it, and no person has reviewed it line by line.
- In full screen on a 16:9 display it leaves black bands at the sides, because its picture is 16:10.

**The exact file:**

| | |
|---|---|
| **Name** | `intuence-operating-system-0.1.0-alpha.1-5067f4165a29.zip` |
| **SHA-256** | `22b4106fa0dfae39f419cff89b01b001ef40239c2e343e3341a19f666fcf1b25` |
| **Built from** | commit `5067f4165a294b61fb8901eca0ce244a900ef34b`, `main`'s merge of pull request 566 |
| **What its first page calls it** | "Intuence Operating System, Alpha 1" |

**Known limits,** to be put right in the first change after Alpha 1:

- In a terminal 80 columns wide or narrower, some of the start file's lines wrap in the middle of a word (item 391).
- If the boot loader refuses to start the system, the screen with its words has been seen in pictures from a Mac alone. There the lines break between words, at three sizes of the screen. On Linux an automatic test found the words on that screen, and nobody has looked at a picture of it. On Windows its words are tested in the log alone (the rest of item 386).

**Two more limits, with no date yet:**

- On a slow computer, three checks can end as "not measured": scheduler weights, wait timing and CPU accounting. The start says so, and it never counts as a pass (item 411).
- With only 64 MiB of memory, a start on QEMU 11.2.0 stops early, and its message doesn't say that memory was the reason. The start file gives 512 MiB, and says so if somebody has changed that (item 424).
- Without a window, Ctrl and `\` ends the start file and leaves QEMU running unseen. That was seen on a Mac, and Linux should do the same (item 424).

**Mended since, for Alpha 2** (on `main` since 23 December 2026 and later; Alpha 1's file stays as it is):

- The start files' lines fit 79 columns, and none breaks in the middle of a word (item 391).
- Ctrl and `\` no longer leaves QEMU running unseen (item 424).
- If somebody has changed the start file's memory and the start ends without a result, the start file says that number (item 424). The kernel now names too little memory in plain words as well, also when it stops before its first check.
- The first page stays for one second after its last mark, so that all of its marks can be seen (item 426).
- An automatic test now looks at the screen on which the boot loader refuses to start the system. No line may be cut there, and nothing of the firmware's picture may be left. It doesn't read the words on that screen (item 386).

## Alpha 2: you type, and a program shows it

**Being built.** You type in English, and a program shows your words. **That program is a signed file of its own.** In Alphas 0 and 1, the program that draws the picture is part of the kernel's file.

**First come the faults and gaps that Alpha 1's tests left** (item 424 among them). QA's whole list has to pass on Alpha 2, and no test is made easier for it.

- **Built already:** the kernel hands typed keys to the one program that has the right to the keyboard ([ADR-0022](adr/ADR-0022-typed-input.md)). The boot loader can check a signed program's file, and the kernel checks each of its pages (items 244 and 245). A signed program now starts from its file, once in each start of the package (items 246 to 248 and 275). Its key is a test key that anyone can use, like the kernel's.
- **Refused, each seen in our own test starts:** a file with a bad signature, a file with a changed page, and a program that is not on the list. The package itself doesn't show these refusals.
- **Built already, for the text:** Unicode's rules for letters and line breaks, the layout that says where each letter stands, a reader for font files, and a first label and text field (items 441, 442 and 445). They are libraries, tested on the development computer and at GitHub. The program that you type into is the first that uses them.
- **Built since 2027-01-01, so that it shows text:** the font itself, the code that draws its letters into a program's picture (items 442 and 445), and the program that you type into (item 444). The font, Noto Sans, and the Unicode data are chosen, with their licences ([ADR-0024](adr/ADR-0024-text-and-first-controls.md)). Unicode's rules for words come with Alpha 3.
- **When it runs:** after the checks. It has the screen to itself, and it names the key that ends it. Then the result page comes back. It never asks for a password or any other secret.
- **Who tries it before it is published:** one person from the project, on one Mac. No person has tried it on Linux or Windows. GitHub's machines start the package on both and read its result, which is not the same. Nobody from outside tries it first (owner item 662).
- **Control, Alt and Delete in QEMU's window** (settled on 2026-12-31): nobody has shown how a person sends them into it, so the guide says to close the window instead.

## Alpha 3: the first controls

**Planned.** A label, a button, and a text field with its cursor and a selection. You move between them by keyboard. Each has a name and a role from its first line of code, so that a screen reader can use it later. The controls' first form is decided before they are built, because programs will depend on it.

## Alpha 4: it installs onto a virtual disk

**Planned.** A program shows an empty virtual disk and warns that everything on it will be lost. It waits until you confirm on the keyboard. Then it installs the system and reads it all back, and QEMU starts from that disk alone.

If the install is cut off halfway, the next start says that the disk is unfinished, and a second install finishes it.

- **Decided already:** the disk's system partition is FAT16, written from the published standard ECMA-107.
- **To decide first:** which parts of the system run outside the kernel, and how a driver runs. The interface for disks follows from that.

## Alpha 5: you save a file, and find it again

**Planned.** You write a few lines and save them in a file on the virtual disk. After the next start, the file opens again with the same words in it.

- **To decide first:** two designs, accepted together. One is the filesystem. The other is encryption and how passwords are stored. Only the filesystem's first version has to be built for this alpha, because the format leaves room for encryption.
- **To build:** that first version, and the SDK's interface for files. Today's filesystem format is for tests only, and the system cannot write to it ([ADR-0006](adr/ADR-0006-intuencefs.md)).
- **What its first page will say:** that nobody should keep real files in it, and whether the next alpha will still open the ones it saves.

## After Alpha 5: the smallest desktop

**Planned, with no number yet.** One screen, a text editor, and a Settings window that offers only what works. You move, close and switch windows by keyboard alone or by pointer. The first screen lists what it cannot do.

**Its test:** within ten minutes, a new person writes something, saves it and finds it again.

These come later, each with its milestone in [the roadmap](ROADMAP.md):

- the rest of the window system, and keyboards on USB;
- the guided installer, accounts and recovery, and a filesystem and encryption ready for people's own files;
- Hindi and Telugu, shown and typed, before the first public release with an installer;
- networking for programs;
- sound and speech, before that same release, so that a person who cannot see can install the system alone;
- Secure Boot with the project's own keys;
- a first full start on a physical computer of the kind it is built for, once there is one to test on ([ADR-0009](adr/ADR-0009-hardware-targets.md)).

[`AFTER_THE_ALPHA.md`](AFTER_THE_ALPHA.md) has the detailed tasks behind Alphas 2 to 4, with estimates of their size. The estimates are not promises.

## How an alpha is reached

**We test each alpha ourselves first,** in this order, on one finished file:

1. **QA passes it in writing,** and names the file by its SHA-256. QA runs its whole list on a Mac. For Linux and Windows, GitHub's machines start the package as a tester would and read its result. QA's report says plainly that no person has run it there. On Windows, the file they start is built separately, so its bytes differ from the one under test ([QA's rules](engineering/QA.md)).
2. **The Founder session starts it,** from the testers' guide alone.
3. **The owner starts it,** in under ten minutes, and can then say what it did and what it cannot do. For Alpha 1 the owner gave this step to Claude. Claude starts the file on the owner's behalf, follows `START-HERE.txt` line by line, and sends the owner pictures of the screens (owner item 612). That is not a start by a person, and Alpha 1's section says so.

A changed file begins again at step 1. When an alpha is reached, its section above gives the exact file, its test report and its limits, and README gets its screens.

## Before any alpha is published

Reaching an alpha is not publishing it. All of these come first:

- **The owner's word,** and a trademark search for the name.
- **A decision on the signing key.** Today's test key is public, so anyone can sign with it. Alpha 1 keeps it, and says so on its first page. Alpha 2 keeps it too, for Alpha 2 alone. Its first page, `START-HERE.txt` and its start files say that anyone can use this key (owner item 664). Alpha 1's SHA-256 is published beside it, and GitHub's lock keeps the file from being swapped (owner item 619). The first public release needs the project's own key.
- **The licences** of everything in the package. Testers install QEMU themselves.
- **No open finding from the fuzz tests.** Findings stay private until they are fixed, and the coordinating session checks this before a file goes to anyone.
- **Both Mac tests passed on GitHub's own Macs, on exactly the version that is published** (owner item 640). These are the job `macos` of "Images on macOS", which compares the system's images with Linux's, and the job `macos` of "Test the package", which starts the package, with `same-bytes-mac`, which compares its bytes with Linux's. The alpha's section names each by its run and its attempt, and the commit that GitHub gives for that run is the one that is published. Whoever reads the package's job notes there whether its comparison with QEMU's template ran, since not every version of QEMU has one. No merge waits for them, because GitHub often has no Mac, so this is where they are asked for. A job that was skipped or cancelled hasn't passed, and is started again until it has. A commit that changed documents alone has no run of either workflow until somebody starts one by hand. GitHub starts a branch or a tag and no bare commit, so as long as such a commit has no tag, that works only while it is `main`'s tip.

Before a public release, three people outside the project who have never seen it also try it. Alphas 1 and 2 are exceptions: the owner decided that each can be published without them (owner items 613 and 662), and their sections say so.

## About this page

An AI session, the Founder session, rewrote it on 22 December 2026 at the owner's request. It carries owner items 573, 593, 604, 605, 612 and 613, and the owner approved the plan for Alphas 2 to 5 the same day. The coordinating session, another AI session, wrote Alpha 1's section anew on 23 December 2026, when it was reached. Lane B's session, another one, added owner item 640's step on 25 December 2026. No person has reviewed the page line by line. Its earlier versions are in this file's history.

All its evidence comes from QEMU, on its software processor or on real processors through KVM.
