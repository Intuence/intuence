# QA report 10: the whole list on Alpha 1's package, `main` at `5067f416`, on macOS

> 2026-12-09: the product's name became Intuence Operating System (owner items 519 to 522), and its formats took new names (owner items 523 and 526 to 529). Entries written before the rename keep the earlier names; [EARLIER_NAMES.md](EARLIER_NAMES.md) gives each one's new form.

| | |
|---|---|
| **File** | `intuence-operating-system-0.1.0-alpha.1-5067f4165a29.zip`, 20,577,540 bytes. **SHA-256 `22b4106fa0dfae39f419cff89b01b001ef40239c2e343e3341a19f666fcf1b25`** |
| **Commit** | **Built and tested at `5067f4165a294b61fb8901eca0ce244a900ef34b`**, `main`'s merge of pull request 566 |
| **Its `MANIFEST.txt`** | SHA-256 `45a7dfc537caa9c39121aab56ed530c40dc03d0edb68b8c621a36b549588f11d`. Its line 2: "# Source: commit 5067f4165a294b61fb8901eca0ce244a900ef34b". Its line 3 names the compiler, rustc 1.100.1 |
| **The two images inside** | `boot/EFI/BOOT/BOOTX64.EFI` `adab33803459ecb313e88b5e9f92002451e499969463abe267b8c3dc6fd56a77` and `boot/EFI/INTUENCE/KERNEL.VNBF` `062bbec8053f32dccc472a8a8c924885d85b09a5a265cab23263898e961ca4fd`. Both are the figures given to QA before the build |
| **Result** | **One test failed: E5 with 64 MiB of memory,** in both its starts. The start ends safely and says something, but it names the wrong cause (below). By the Founder session's ruling (owner items 440 and 615), it stays FAILED and does not hold up Alpha 1.<br>**The package has not passed the list.** By `QA.md`'s rule 3, it passes only when every test passes on macOS. Beside E5, these did not:<br>• **not run in full:** B3 with a real QEMU of the oldest version the page allows; D4 for page 1's marks; D9 below 640 by 400;<br>• **for a person, nine** (below).<br>Whether that is enough is the Founder session's decision, not QA's |
| **Better than report 9** | D7 is measured: the window at its first size, on the unlocked screen. The loader's refusal screen is clean, with no word cut (TASKS item 386) |
| **Worse than report 9, or new** | E5 with 64 MiB failed, and passed then. A script of QA's own asked for the wrong phrases, so eight of its starts had to run again later (TASKS items 378 and 385, below) |
| **The tool** | `developer-tools/alpha-qa` as it is at `5067f416`. Nothing of it was changed for this report |
| **System** | macOS 27.0.1, Apple M1 Max, on mains power, with **QEMU 11.2.0 from Homebrew**. QEMU emulates the processor on this Mac, so no time here says anything about a real one |
| **Who and when** | TASKS item 258, on 2026-12-23, 01:04 to 02:38 UTC: one AI session (lane D), by the tool and by scripts. **No person has tried the package for this report, and no person has reviewed the report or the tool** |
| **Not independent** | The two example programs (TASKS item 256) and the tool (TASKS items 302, 340, 352 and 375) are lane D's own |

The tests are those of [`QA.md`](QA.md). The earlier reports hold for their files only. The ninth, [`QA_REPORT_ALPHA_9.md`](QA_REPORT_ALPHA_9.md), ran the whole list on an earlier file, and is the one compared with here.

## The one failure: E5 with 64 MiB

**What the list asks:** with too little memory, it stops and says so.

**What came,** with `--headless` and in a window alike:

- The kernel's record says "36 memory regions, 2 MiB usable" and then "no usable region can hold the 737-page frame bitmap and table pool". It stops there, safely.
- With `--headless` the start then ends by itself. In a window it stops and stays until somebody closes the window, as every stop in a window does (TASKS item 338).
- The terminal says, at the end or once the window is closed:

  ```text
  It ended before Intuence Operating System had finished: it could not use what its loader
  handed it. Its record, intuence-log.txt, says:
    no usable region can hold the 737-page frame bitmap and table pool
  Please keep intuence-log.txt and report it, with your QEMU's version, 11.2.0. START-HERE.txt says how.
  ```

- Neither the record, the screen nor the terminal says that there was too little memory. So the words send the reader to the wrong cause.

**With 96 MiB both starts pass:** "says it had too little memory: 79 MiB free as its checks began, where they need 104 MiB."

**Report 9 passed E5 with 64 MiB, on QEMU 11.1.3.** There the kernel had 47 MiB free, came as far as its own check of memory, and named it. Here it was given 2 MiB it could use, and stopped before that check.

**The difference comes with QEMU, and not with the package.** QA started this same file twice more with 64 MiB, on this Mac's older QEMU 11.1.3 with the firmware that comes with it, once each way. It is a diagnosis, outside the list and its count of starts. Both named the right cause:

- the record: "36 memory regions, 6 MiB usable", then "reclaimed 44 MiB of loader and boot-services memory; 47 MiB free", then "too little memory: 47 MiB free as the checks began, and they need 104 MiB";
- the terminal: "says it had too little memory: 47 MiB free as its checks began, where they need 104 MiB."

It changes nothing in the FAILED. The page names QEMU 11.2.0 as the version Alpha 1 was tested with, and there the words are wrong.

**Why it does not hold up Alpha 1** (the Founder session's ruling):

- The stop is safe, with a line that names it. With `--headless` the start ends by itself.
- It takes a changed amount of memory. The start file always gives the machine 512 MiB, and has no option for less.
- Somebody who changes that number in the start file gets a sentence that names the change: "It was started with 64 MiB. The start file gives it 512 MiB: start it again from the start file, unchanged." It was tested on all four systems at `5067f416`. QA's tool changed the memory behind the start file's back, so the start file did not know of it and could not say it.
- 96 MiB passes both ways.

The fix is TASKS item 424, after Alpha 1.

**What GitHub's green job did not show.** `cargo xtask package-test` starts the same package with 64 MiB too, and is green on every system. It takes either ending, and asks only for the row "It was started with 64 MiB". So its green says that the start ended by itself, and not that it named the memory. Its times were 5.2 s on QEMU 11.2.0, 28.3 s on 8.2.2 and 40.0 s on 11.1.4, and 6.8 s on Windows with 11.2.0. Those times fit QA's own starts: short on 11.2.0, where the kernel stops early, and long on the older ones. The logs do not show the words.

## What was checked again by name

### The loader's refusal screen (TASKS items 373, 384 and 386)

Five starts by script, each in a window kept off this Mac's screen. So the pictures are of the machine's own screen, and not of what a tester sees on a Mac's. The loader refused each, 2.0 to 3.0 s after the start.

| Start | Screen | SHA-256 of the screen's picture |
|---|---|---|
| Westmere's processor | 1280 by 800 | `b0956a5f9803edfe4e7f75e047acb61786ca143c0a4d4b770fc921c6b9bded82` |
| `qemu64`, whose list of what is missing is the longest | 1280 by 800 | `de124a63e96c09e91bf8b5421a9c8fe10270b6004feebf1fbd0d058998c25e89` |
| `qemu64` | 640 by 480 | `cae120708bf2e1d58a8aec5f3f81356fde9727aa165714ea4ef3c154c3688581` |
| `qemu64` | 800 by 600 | `71b611e2f8384fdd8a4550b13181b94ce7f276237b665b3fca88e6705b79f71b` |
| One bit of the kernel changed, its new number in `MANIFEST.txt` | 1280 by 800 | `59affe141be2e0698ad523d07746ed6fe7449b2dccdc05de701ade70b22ae06d` |

- **The screen holds** (373, 384). In each start it was the same 2, 10, 30 and 60 s after the refusal, byte for byte. Enter and then Space were sent to the machine about 5 s after the refusal, and nothing changed: no firmware shell, no restart, and the record did not grow.
- **No word is cut** (386). Report 9 saw "requires; mi" at the end of one line and "ssing: AVX …" on the next. Now a long line breaks between two words, and its next row is set in. At 640 by 480, for example:

  ```text
  intuence-boot: this processor is below the x86-64-v3 baseline Intuence
    Operating System requires; missing: SSSE3 SSE4.1 SSE4.2 POPCNT AVX AVX2 FMA
    F16C BMI1 BMI2 LZCNT MOVBE XSAVE; the kernel is not started

  This start has stopped, for the reason above. Nothing more will happen here.
  Close this window, or leave full screen. The start file then says what to do.
  ```

- **The record keeps each reason on one line,** and the screen's rows, joined with one space, give that line word for word.
- **Nothing of the firmware is left on the screen.** The loader's words start at the top, and the rest is black. Report 9 saw the firmware's own picture below them. This is the first report that looks at the cleared screen.
- **How it was read.** The tool's letters do not read the firmware's text. So one AI session looked at one picture of each start and read every line by eye.
- **Its limit.** These pictures are from a Mac alone, with the firmware that comes with QEMU 11.2.0. On Linux an automatic test found the words on that screen, and nobody has looked at a picture of it. On Windows its words are tested in the log alone.

Closed through QEMU's monitor, as a person closes the window, each start ended with status 0, and the terminal said why: what the processor lacks, or "its loader refused the kernel it was given. Unpack the ZIP file again."

### A processor without SMAP (TASKS item 374)

By script, with `--headless`: the start ended by itself 6.1 s after it began, 3.5 s after the record's last line, with status 1. The terminal names SMAP, and there is no "try again". The tool's own start passed the same way.

### Two more stop lines, and the special characters (TASKS items 378 and 385)

**These starts have a stand-in for QEMU, and no machine.** It writes 57 real first lines and then the line under test, and the start file has to say the right thing about it. The kernel's halts are not easily made on purpose. That the start file holds the kernel's own words is the project's host tests' to show, not QA's.

**They ran later than the rest, and here is why.** T2's script asked for phrases that no stop line of the start file holds. So it refused seven of its starts, and they never ran. An eighth ran with half a line, and **its row in the terminal had an empty name** ("cannot go on without: . So it stopped."). These were faults of QA's script, not of the package:

- the list of QEMU versions caught them at T2's end; the script's own end had said 0;
- the repaired script ran all eight in a turn of its own, on the same file;
- what is expected of each start is what was written before T2. Only the script changed: `c8cbe15b…` with `e06afca2…` before, `5daec036…` with `ed6ee4ff…` after;
- before any start, a check without a machine showed that all eight are accepted, and that a made-up phrase, T2's phrase and a line of another stop are refused.

**All eight came out as written down before,** word for word:

| The line under test | How it was started | How it ended | What the terminal said |
|---|---|---|---|
| `invalid image: relocations not applied` | Without a window | By itself after 5.1 s, 4.0 s after the record's last line, with status 1 | "it could not use what its loader handed it. Its record, intuence-log.txt, says:" and the line |
| The same | In a window, closed after 12 s | With status 0 once it was closed, after 13.1 s | The same rows |
| The same words in the middle of another line | Without a window | At the 2-minute ending, after 125.6 s, with status 1 | "nothing new came in its record, intuence-log.txt, for 2 minutes", and not a stop |
| `the kernel did not start on the boot flow` | Without a window | By itself after 5.1 s, with status 1 | "it stopped on an error in its own code. Its record, intuence-log.txt, says:" and the line |
| The same | In a window, closed after 12 s | With status 0 once it was closed, after 13.1 s | The same rows |
| The same words in the middle of another line | Without a window | At the 2-minute ending, after 125.2 s, with status 1 | "nothing new came in its record, intuence-log.txt, for 2 minutes", and not a stop |
| The first line, with special characters after it (385) | Without a window | By itself after 5.1 s, with status 1 | The line as text, cut to its width: ``invalid image: relocations not applied QA canary & \| < > ^ % ! $ ` " ' ; ...`` No file named `canary` was made, and nothing ran |
| `supervisor protection from user pages is not in force: user isolation failed` | Without a window | By itself after 5.1 s, with status 1 | "says what failed that it cannot go on without: user isolation. So it stopped." The name is there now |

**Two of the written expectations could not be seen as they are worded, both by accepted design:**

- *"The start ends by itself within 10 s … in a window."* A start in a window is never ended by the start file (TASKS item 338). Its rows come once the window is closed. So the stand-in ended after 12 s, as closing the window does.
- *"The line is shown filtered"* at a stop. `start.sh` keeps only printable characters in the last line of its 2-minute ending. It does not yet do that to a stop line's row (TASKS item 390, after Alpha 1). Here the row was cut to its width before the first control character, so this start shows nothing about it.

**At the 2-minute ending the characters are shown as text.** The start ended after 125.7 s. Its last row was ``intuence-kernel: QA canary & | < > ^ % ! $ ` " ' ; ( ) ?? ?[31m red ?[0m ...``, with each control character shown as "?". No file named `canary` was made, and nothing ran.

**The two start files, read in the package:**

- Both hold the same stop strings for these halts.
- Both keep the same 95 printable characters of ASCII in the last line of the 2-minute ending, and cut it to 76.
- `start.cmd` also filters a stop line's row, and `start.sh` does not yet (TASKS item 390).
- `start.cmd` cannot run on macOS. It counts from GitHub's Windows job alone. No person ran it.

### The window's first size (D7), measured

On the unlocked screen, with QEMU 11.2.0's real window. Two programs measured it and agree:

- **640 by 432 points, on a display of 1920 by 1080 points at scale 2.** That is the machine's 1280 by 800 pixels, one to one, under a title bar.
- **The whole window is inside the visible part of the screen,** 12 s after the start and again at the last page.
- **It shows nothing about Windows or Linux.** `START-HERE.txt` gives another size for those.
- Only the window of the QEMU that QA had started was read, by its process number. Nothing was read or kept about any other window, and no picture of the Mac's screen was taken.

### Black bands beside a full screen (TASKS item 387)

`START-HERE.txt` says it on lines 53 to 59, and the start file says it before a start in a window. QA starts no real full screen. As arithmetic, 1280 by 800 fills 1728 of 1920 points, so 96 stay black at each side. The Founder session saw exactly that (below).

## `START-HERE.txt`, measured on the packaged file

- **130 lines. None is wider than 80 columns,** and two are exactly 80: line 49, on Windows's double-click, and line 109, on keeping the record.
- No line has a tab or a carriage return. The file has no character outside ASCII, and no placeholder is left in it.
- It names QEMU 11.2.0 as the version tested, on lines 33 and 34 (TASKS item 379).

## What is different from report 9's file

- **New:** `firmware-variables/528k.fd`. So the package has 12 files, not 11.
- **Changed:** `MANIFEST.txt`, `START-HERE.txt`, `THIRD-PARTY.txt`, the loader, the kernel, `start.cmd` and `start.sh`.
- **The same bytes:** the test disk, the network's files and the two licences.
- **The names no longer say "not for publication"** (TASKS item 403). The first row of both pages names the alpha: "Intuence Operating System, Alpha 1", with "A development snapshot" at its right.
- **This Mac's QEMU changed too,** from 11.1.3 to 11.2.0. So a difference from report 9 can come from the package or from QEMU.
- **Seven pull requests changed the kernel's or the loader's folder in between,** by `git log` and the names of the files alone:
  - the kernel's: 522, 526, 540, 555, 559 and 566;
  - the loader's: 542.
- **What of them this list tests:**
  - TASKS item 403's first row (566), on every page that was read;
  - TASKS items 384 and 386 (542), on the refusal screen;
  - the timer's half of TASKS item 394 (555), in the timer group's eight counted starts.
- **What changed no running code:** TASKS item 379's change in the kernel's folder (559) is comments and a test that runs on the building computer.
- **What has no test of its own here:** TASKS items 149, 350, 367, 372, 381, 382, and the half of 394 on the scheduler's weights. No record of these starts says that a check was "not measured".

## Every test

| # | Result | What was seen |
|---|---|---|
| A1 | **passed** | `shasum -a 256` gives the number above, and so do the page's lines |
| A2 | **for a person** | |
| A3 | **passed** | Twelve files, seven of them text, eleven checksums that match, the licences and the notices. None of the kinds of value looked for about this person and computer, outside the project's own public address |
| A4 | **passed** | The same file from two clean builds here, and from three of GitHub's jobs: both on Linux (158186236870 and 158186237266) and the one on macOS (158209297929), all in run 51213654328. Windows' file has other bytes by design (`eee24140…`, job 158186236963; owner item 517) |
| A5 | **passed** | It starts from a folder named `పరీక్ష, కొత్త` |
| B1 | **passed** | One line starts it, with `--headless` or in a window |
| B2 | **passed** | Without QEMU, and without its firmware: one plain message each, and nothing started |
| B3 | **not run** with a real QEMU of the oldest version allowed | Today's newest, 11.2.0, is the one all of this ran on. A QEMU that says it is 8.2.2 is refused, in words. With made-up 9.0.4 and 10.2.1 it goes on |
| B4 | **passed** | No question on its terminal, and no port. With a made-up user number of 0 it refuses, in words |
| B5 | **passed** | One bit changed in each of the twelve files in turn, and the kernel taken away: each time the start stopped, named the file, and started nothing. A changed kernel with its number in the manifest is refused by the loader |
| B6 | **passed** | Two at once from two folders: both end as they should. A second from one folder is refused, and the first goes on |
| B7 | **passed** | With no network allowed to the start's own processes: the same result, and the last page after 35.9 s |
| C1 | **passed** | Page 1 after 2.0 to 2.3 s |
| C2 | **passed** | At most 3.8 s without a new mark. The picture stood 7.9 to 8.1 s |
| C3 | **passed** | The last page after 35.8 to 35.9 s in three starts; the limit is 120 s |
| C4 | **for a person** | |
| D1 to D3 | **passed** | Both pages, letter by letter, in every start of the package as it is that was read |
| D4 | **passed** for the last page. **Not run** in full for page 1's marks | Each statement of the last page has its line in the record. Of the six starts whose marks the tool counts, page 1 was read last with 86 of its 87 marks in one, 85 in another and 76 in four: its last marks come less than a reading apart before the picture |
| D5 | **passed** | *(Lane D's own programs.)* Both results, whole and once, and "Worked" for both |
| D6 | **passed** | 600 s on the last page: it did not change, and the record did not grow |
| D7 | **passed** at the window's first size. **For a person:** larger and smaller | Measured on the unlocked screen (above) |
| D8 | **for a person** | |
| D9 | **passed** at 640 by 480, 800 by 600 and 1920 by 1080. **Not run** below 640 by 400 | Asked for 640 by 360, the firmware gave 1280 by 800. The start file always gives 1280 by 800 |
| E1 | **passed** | No disk, and a blank one: the accepted words, a result that asks for a report, and "disk" named in the record and the terminal. The blank disk is still blank, byte for byte |
| E2 | **passed** | Without a network card: the accepted words, "network" named, and no check failed for it |
| E3 | **passed** | With Westmere's processor and with `qemu64`: the loader stops before the kernel runs and names what the processor lacks. In a window the screen holds, and is clean (above) |
| E4 | **passed** | Without SMAP the kernel refuses to start and says so on the screen. With `--headless` the start ends by itself and names SMAP (above) |
| E5 | **FAILED** with 64 MiB. **Passed** with 96 MiB | The first section |
| E6 | **passed** | One failure, seven, and each example's: the rows, the counts and the record agree |
| E7 | **passed** | A panic while it starts, and one once the last page is up: its lines take the screen, ending with the backtrace, and the record has them. **E7 does not ask whether page 1 was already on the screen when the first of the two stopped.** So a kernel that had stopped earlier would pass this row too. A check of that comes later (TASKS item 419) |
| E8, E9 | **passed** | 633 lines, complete, with the release in it, named in `START-HERE.txt`, and none of the kinds of value looked for |
| E10 | **for a person** | |
| E11 | **passed** | The dots stopped for 60 s, page 1 still says how to leave, Control+C ends it, and the record's last "begins:" line names the rasterizer |
| F1 | **passed** ended from outside. **For a person:** the window's button and QEMU's question | |
| F2 | **passed** | Closed while page 1 was up, and Control+C: nothing runs on, and the record is readable up to there |
| F3 | **passed** | Nothing of ours or of QEMU's outside the folder |
| F4 | **for a person** | |
| G1 to G4 | **passed** | The same pages each time, the record before kept whole, a start after two broken off, and one from a moved folder, which leaves nothing once deleted |
| H1 to H3 | **passed** | No new port. Every file among QEMU's 51 arguments is the package's own, in its folder, or QEMU's firmware. Nothing sent |

**A filled screen (item 473):** refused with `--headless` and without a terminal; stopped before Enter by "no", by the input's end and by Control+C; Control+C on page 1 and at the last page; and SIGINT to `start.sh` alone. All eight passed. The tool gave QEMU no window there, so whether the page fills a Mac's screen is not shown by it.

**The timer (TASKS item 267).** The tool stopped QEMU and let it go on, again and again, from the moment named.

| Stopped, then let go | From | Starts | What came |
|---|---|---|---|
| 15 ms, then 5 ms | Once the kernel had measured its timer's rate | 3, one of them without the test disk | All three came to a last page that reads right, after 38.4 to 38.6 s. The rate: 62,504 to 62,604 kHz, where 62,500 is right |
| 15 ms, then 5 ms | QEMU's first moment | 5, one of them without the test disk | All five came to a last page that reads right, after 47.6 to 53.3 s. The rate: 62,498 to 62,503 kHz |
| 55 ms, then 5 ms | Once the kernel had measured its timer's rate | 1, not counted | "timer is wrong", as before. The last page never came, and the tool ended it at its limit |
| 55 ms, then 5 ms | The kernel's first line | 1, not counted | The last page after 93.4 s: "86 of 87 checks passed. 1 FAILED, as expected here." |

- **A computer that gives QEMU 5 ms in every 60** is far slower than anything that the texts promise, so QA does not count the last two rows.
- **The tool now writes "4 runs of the timer's check"** for a slow start, where the earlier tool would have said 7. The kernel did not change there: the tool used to count some runs twice (TASKS item 403).

**The two times in the texts hold:** half a minute to a minute, and stuck after 2 minutes without a new dot.

## Two messages looked for in every record

QA searched the kept records for two messages of the kernel that must never come: "TLB shootdown: CPU <n> did not answer within a second", and Rust's "attempt to … with overflow". The expectations were written before T2.

| | T2 | T3 |
|---|---|---|
| Real records | 60 | 6 |
| Searched | 60 | 6 |
| With the kernel's line that names the release | 52 | 6 |
| Of starts that the loader refused | 8 | 0 |
| Different, by SHA-256 | 57 | 6 |
| **The flush's message** | **0** | **0** |
| **A sum's message** | **0** | **0** |

- **T2's search ended with 3, not 0.** Its rule called two starts with the same record a finding, and it found three such pairs. All three are refusals by the loader, once by the tool and once by a script, with the same words each time: `e3-qemu64` with `e3q64-window`, `b5-kernel-in-manifest` with `b5-window`, and `e3-Westmere` with `e3-window`. Their six files are six files, written minutes apart, and each start by script unpacked the package into a new folder. So the rule was too strict. The coordinating session and then the Founder session accepted the three **after the result was known,** for that reason. Neither the script nor its rule was changed.
- **The nine files built for a fault** were searched too, with "no" expected of each: 0 and 0.
- **The pair on QEMU 11.1.3** (E5, above) came after both searches. A plain search of its two records found neither message: 0 and 0. In a sample that holds both, it found each once.
- **Not searched:** 23 starts without a machine, and 9 whose record a stand-in wrote.
- **14 kept files are not their own start's record.** Starts 16 to 29 of the first run end before any machine. The tool kept beside each the record that already lay in the folder, start 15's. They are not among the 60, and this was written down before T2.

## The starts, and the QEMU of each

| | Report 9 | This report | Why |
|---|---|---|---|
| Listed by the tool | 72 | 73 | One more file in the package, so one more start with a changed bit |
| B6, which the tool does not list | 4 | 4 | |
| By script | 3 | 15 | 384, 386, 378 and 385 have starts of their own |
| The window on the unlocked screen | 0 | 6 | D7 was not run in report 9 |
| **All** | **79** | **98** | |

Both columns were counted by script from the tool's kept results. **Seven of the 15 by script were refused in T2,** and one had half a line. All eight ran in the later turn (above), so 98 is each start counted once.

**Every start that had a machine ran on QEMU 11.2.0:**

- by its own words in the terminal, for most;
- by the line of the run, for the window group's five starts, in T2 and again in T3, and B3's two with a made-up version. The tool deletes the window group's folder with their words in it. So they rest on that run's own QEMU line, and on the program's SHA-256 before the first and after the last;
- by the SHA-256 of the named QEMU program, checked before the first and after the last, for the nine files built for a fault;
- 23 starts ended before any machine, and 9 had a stand-in in its place.

The program: SHA-256 `5cc03b87685241362ff61ee2e6864c1a1ce46a8a1c6946186d584f4a3368963a`.

## The tool

- It counted **two FAILED,** both E5 with 64 MiB. In T2: 74 passed, 2 FAILED, 7 not run and 8 for a person in the first run; 17 passed, 0 FAILED, 1 not run and 9 for a person in the second; and 0 FAILED on the nine files built for a fault. In T3: 12 passed, 0 FAILED, 1 not run and 8 for a person.
- Its line on the version, in all three runs: `Version: 0.1.0-alpha.1, from MANIFEST.txt. First row of both pages: "  Intuence Operating System, Alpha 1                  A development snapshot"`.
- **The nine files built for a fault** are named `qa-plant-…-not-for-publication-…` and are never given to anyone. The folder inside each keeps the package's own name. Each showed the fault it was built for.

## The Founder session's starts

On 2026-12-23, 02:27 to 02:31 UTC, the Founder session started the same file on this Mac, on the owner's behalf. This is its account, not QA's:

1. **In a window:** page 1, the picture and the last page, "86 of 87 checks passed. 1 FAILED, as expected here." Ended with Control+C on the last page.
2. **`--full-screen`, Control+C before Enter:** "Stopped. Intuence Operating System was not started."
3. **`--full-screen`, Enter:** 1728 by 1080 points in the middle of a screen of 1920 by 1080, with black bands of 96 at each side. The same result. Control+C in the terminal gave the result there and ended everything.

Afterwards the 11 files that `MANIFEST.txt` names were unchanged. The only new files were `intuence-log.txt`, `intuence-log-before.txt` and `run/`.

- **It is one round of starts, not two.** The plan asked for the full screen in two of its three tests, and the same starts served both.
- **Not done:** the pointer, the window's close button, and Command+Tab.
- **No person started it.** A script opened the terminal, and it was not a window of Terminal.
- **Seen beside it, and small:** in a window, Control+C on the last page ends the start with status 130 and says nothing, not even the result.

## GitHub's runs

[Run 51213654328](https://github.com/vighnesha-os/intuence/actions/runs/51213654328) of "Test the package", on the push of `5067f416` to `main`, on 2026-12-23. It is the project's own test, `cargo xtask package-test`, and not this list. Rule 3 counts its jobs as the list's on Linux and Windows. QA read the jobs' logs, and they are kept outside the repository.

**It was green in its third attempt.** In the first two, the macOS job was cancelled after 15 minutes without a computer to run on, and had tested nothing. So "the same bytes on each host" failed in those two for want of the macOS file. The other jobs ran once, in the first attempt.

| Job | Built | QEMU | Processor | Finished in | Its result |
|---|---|---|---|---|---|
| Linux, with the QEMU the boot tests are pinned to (158186236870) | `22b4106f…`, the file tested | 11.2.0 | An AMD EPYC 9V45, through KVM, and then QEMU's software processor | 38.1 s and 36.1 s | Through KVM: "85 of 87 checks passed. 2 FAILED, as expected here." |
| Linux, with Ubuntu's own QEMU and firmware (158186237266) | `22b4106f…`, the file tested | Ubuntu's own 8.2.2 | An Intel Xeon Platinum 8573C, through KVM. Its software processor was refused, in words | 37.2 to 39.2 s | "85 of 87 checks passed. 2 FAILED, as expected here." |
| macOS, with Homebrew's QEMU (158209297929) | `22b4106f…`, the file tested | 11.1.4 | Software, on an Apple M1 in a virtual machine | 43.7 to 50.0 s | "86 of 87 checks passed. 1 FAILED, as expected here." in one of three starts. In the other two, one check was not measured (below) |
| Windows, with the QEMU that QEMU's page leads to (158186236963) | `eee24140…`, another file by design (owner item 517) | 11.2.0 | Software, on an AMD EPYC 9V45 | 37.8 to 38.0 s | "86 of 87 checks passed. 1 FAILED, as expected here." |

**The same bytes on each host** (158213810644) passed: the two Linux files and macOS' are the file tested, and Windows' is not, as expected.

**On GitHub's Mac, two of three starts ended with "85 of 87 checks passed. 1 FAILED (expected here), 1 not measured. Please report it."** The check not measured is "CPU accounting", and the job says why: "the computer was too slow to measure it" (TASKS item 278). The test counts that as information. A tester with a slow Mac would see "Please report it" (below).

In all four jobs:

- The lines for a tester fetched the package, compared its SHA-256, and refused it with one bit changed.
- A changed kernel was refused twice: by the start file, and by the loader once the manifest had its number.
- `--full-screen` was refused where there can be none.
- QEMU's processor Nehalem, below the baseline, ended by itself in 4.2 to 6.8 s, and a processor without SMAP in 6.2 to 7.2 s, each with why.
- **The two stop lines of TASKS item 378,** "relocations not applied" and "the kernel did not start on the boot flow", ended the start by itself in 3.2 to 4.8 s "and said its rows". On Windows that is `start.cmd`.
- **Records with the special characters of `sh` and `cmd.exe`** (TASKS item 385), in fifteen records: each start ended by itself, and by the job's last line every such line "was said as text, whole and cut, made no file and ran nothing".
- 64 MiB ended by itself in 5.2 to 40.0 s. What the job's "said why" does not show is said under E5, above.
- A second start beside a running one was refused. On Windows the job could not test ending a start, since that system sends a start file no signal.

**In a window, with Nehalem,** "the loader's reason and closing lines stayed on the screen for 25 s, the firmware did not come back", in both Linux jobs and the macOS job. The Windows job did not run that start: its stand-in for QEMU is a shell script.

**No person has run the package on Linux or on Windows.** GitHub's Windows is Windows Server, not Windows 10 or 11.

## Scheduler fairness, as information

**Every reading here meets the kernel's rule: 92 readings, in the records of 46 starts.**

- **What the check is.** On each of two processors, the kernel counts how far two busy workers got in the same time. It passes when the smaller count is at least half the larger: `lo * 2 >= hi`, as in report 9.
- **What came.** Across all 92 readings, the smaller count was 0.90 to 1.00 times the larger. Report 9 had the same range in 74 readings.
- **The closest,** on CPU 1 in a start of T3's window group (`g3`): 253,529,000 and 228,440,000, with 50 context switches.
- **The near-miss to compare** is report 9's: PR 511's first macOS attempt on GitHub, where the smaller was 0.49 times the larger. No start here came near it.
- **GitHub's run 51213654328** printed no fairness line in any of the six job logs that QA read.

The readings were taken by report 9's reader, only from QA's own kept records: 66 files, listed by name before any was read. The other 20 hold no such line, since those starts ended before the check. They are information, not a condition of the pass.

## Not run, and not shown

- **B3 with a real QEMU 9.0,** the oldest version the page allows.
- **D4 for page 1's marks in full,** and **D9 below 640 by 400** (above).
- **For a person, nine:**
  - A2, C4, D8 and E10;
  - making D7's window larger and smaller;
  - F1 by the window's button;
  - F4, which would put the Mac to sleep;
  - a filled screen as a person sees it;
  - the lines a tester pastes (item 472).
- **TASKS item 378's two halts from a real kernel.** Only a stand-in wrote their lines. In a window neither would show anything on the screen, since both come before the kernel has it (a stated limit in the screens' page).
- **TASKS item 384's build for real computers.** It is not in this package.
- **`start.cmd` on this Mac.**
- **Two changes for Windows alone.** A QEMU that does not quit when asked (TASKS item 399) was tried in GitHub's Windows job of this run: the start file ended its own QEMU by its number, and left another one running. Control+C with an answer of "No" (TASKS item 400) was not tried in this run. It was tried on 2026-12-22 with the same `start.cmd`, byte for byte (SHA-256 `137845735977df6da41f6462a5fb3f9d3212be88b25df9293f0e8c8c58a1dddc`): eleven starts on GitHub's Windows in run 51112325585, ten of them of the package's file, and all 54 predictions held. That is TASKS item 403's record. QA checked the file's number, and did not read that run. A test for it in the tree comes later (TASKS item 416).
- **A desktop Windows or Linux,** with a person at it.
- **KVM.** This Mac has none, so its last page was seen here only from a file built to believe it.
- **No person has reviewed the code, the tool or this report.**
- **Four parts of QA's own scripts were read and never tried.** Each is a stop for a case that did not come up: a start whose name cannot be read; two files for one start; a QEMU line in words that the list cannot read; and two QEMU lines in one results file. Two more parts had only been read before T2, and T2 did use them: the QEMU version of the nine files built for a fault, and the calls that keep the window group's records.

## What a stranger would stumble over

- **With very little memory, the words name the wrong cause** (E5, above).
- **In a terminal of 80 columns or fewer, some of the start files' lines wrap in the middle of a word** (TASKS item 391).
- **In a window, Control+C on the last page ends the start without giving the result** (the Founder session's starts, above). This too is in TASKS item 424, after Alpha 1.
- **On a slow Mac the result can ask for a report** with nothing wrong: "1 not measured. Please report it." (GitHub's Mac, above). The alpha's plan names this limit (TASKS item 411).

## How it was done

- **Two clean checkouts of `5067f416`** each built the package with `cargo xtask package`, and the first built the tool. The two files are the same. A script held the two images to the figures given before the build, and each member against report 9's file.
- **T2,** 01:08 to 02:18 UTC: every group of the tool, the nine files built for a fault, and the starts by script. **It ended with 1,** for its own list of QEMU versions, which had seven gaps: the seven starts that were refused.
- **T3,** 02:23 to 02:26 UTC: the window group again on the unlocked screen, and one start as a tester makes it, whose window was measured. It ended with 0.
- **T2b,** 02:31 to 02:38 UTC: the eight starts, on QEMU 11.2.0, and then the pair on 11.1.3. It ended with 0.
- **The search for the two messages** ran once after T2 and once after T3.
- The project's branches, worktrees and remotes were listed before and after T2, and were the same.

## Added on 2026-12-23, after the report: which of the passed checks had nothing to test

Lane D counted this afterwards, by reading the records of this report. No start was made for it, and no result above changes. **Four of the 87 checks had nothing to test, and all four count among the 86 that passed.** The last page doesn't say so. Alpha 1's page on GitHub and the testers' guide do.

| Check | The record's own words |
|---|---|
| `sealed image` | "the boot loader verified no program, so there is no image to map, and nothing to prove" |
| `IBPB at each change of process` | "148 changes of process on 2 processors, 0 barriers, 3522 resumes without one; this processor has no IBPB to measure" |
| `i8042` | "the FADT says this platform has none" |
| `keyboard` | "not supported: no i8042 controller answered" |

- **How it was counted:** one whole record was read line by line (`out-a/start/record-start-1.txt`, `7bfb4042…`, 633 lines). Its 84 lines with `begins: ` name 87 checks, since three of them name two each. The verdict counts 87 too.
- **In how many starts:** 25 of the report's records name all 87 checks, and every one of them has the same four lines.

**Six more tested only a part.** Here the check did its work, and the record says of a part that it wasn't run or can't be shown on this machine. This table is a judgement of lane D's, since other checks also met a smaller machine than a real one.

| Check | What was left out, in the record's words |
|---|---|
| `load balancing` | Six of its nine parts: "needs three processors taking part (2): not run" |
| `affinity` | "no group of the plan of two or more leaves out CPU 1: not exercised" |
| `hardware capacity` | "heat: not supported: no thermal sensor", and the processor's own sources of capacity on "0 of 2" |
| `NVMe` | "no online processor has an APIC ID above 255 (the largest is 1): nothing beyond compatibility-format MSI to prove" |
| `IOMMU proofs through NVMe` | "reserved memory: none is identity-mapped for the NVMe controller …, so the proofs through it did not run" |
| `remapped I/O APIC` | "the source-ID check cannot be shown on this platform" |

From Alpha 2 on, a check with nothing to test isn't counted as passed (ADR-0013's Amendment 6; TASKS item 430).
