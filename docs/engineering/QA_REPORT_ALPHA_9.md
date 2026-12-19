# QA report 9: the whole list on the alpha's package of `main` at `abaacae9`, the merge of TASKS items 373, 374, 376 and 380, on macOS

> 2026-12-09: the product's name became Intuence Operating System (owner items 519 to 522), and its formats took new names (owner items 523 and 526 to 529). Entries written before the rename keep the earlier names; [EARLIER_NAMES.md](EARLIER_NAMES.md) gives each one's new form.

| | |
|---|---|
| **File** | `intuence-operating-system-0.1.0-dev-abaacae9c54d-not-for-publication.zip`, 20,006,697 bytes. **SHA-256 `d49cd4d2ff8e89a3403457b5c9dfe1359de23589401b307bc315248400cc8593`** |
| **Commit** | **Tested at `abaacae9c54d8ecd7456a7d313c89590bca3199e`**, `main`'s merge of pull request 511 (TASKS items 373, 374, 376 and 380), tree `005840b8` |
| **Its `MANIFEST.txt`** | SHA-256 `807648d48864aa474a223f34aacfc416b3ee8a02c1bdb0895b4d191c61e97394`. Its line 2: "# Source: commit abaacae9c54d8ecd7456a7d313c89590bca3199e" |
| **The two images inside** | `boot/EFI/BOOT/BOOTX64.EFI` `fe38dbf534963991a3609767f0a3a44bb8ac285a3d81e0fe036e26f1a68e874f` and `boot/EFI/INTUENCE/KERNEL.VNBF` `7354121d81b1cc006ba05d8d3c0dd9ce754826d76f547e6f7950011a7f6c058c`, by `shasum -a 256`. Both are the figures that the coordinating session gave before the build, from the keeper's build at `d7dd5925`, of the same tree. The ZIP file's and `MANIFEST.txt`'s numbers are new, because both name the commit |
| **What this is** | The whole list on macOS, on the coordinating session's word. That word rests on the Founder session's ruling on report 8 (owner item 440): report 8's two faults fixed in one batch, then the whole list on that one package. The two faults are checked again by name, below |
| **Compared first** | Built here from `abaacae9` with `cargo xtask package`, in two clean folders: the same file both times. **GitHub's two jobs on Linux and its job on macOS built the same number** ([run 50124240782](https://github.com/vighnesha-os/intuence/actions/runs/50124240782), "Test the package", on the push of `abaacae9`), **so by `QA.md`'s rule 3 they count for this file.** Windows built `5c2e901a35946af9c94e2d48521b1f4b79cde8d1e28aa02101832bcd38937307` (owner item 517). The run's job "the same bytes on each host" passed |
| **Against report 8's file** | Member by member, this file differs from report 8's (`46b40f85…f130`, kept here) in the kernel, the loader, `start.sh`, `start.cmd`, `START-HERE.txt` and `MANIFEST.txt`. The test disk, the network's files, the licences and the notices are the same bytes |
| **Result** | **No test of the package failed on macOS. That is not a pass.** By `QA.md`'s rule 3, the package passes only when every test of the list passes on macOS, and these did not:<br>• **three were not run in full:** B3 with a real QEMU of the oldest version the page allows and of today's newest; D4 for page 1's marks; and D9 below 640 by 400;<br>• **D7 was not run (screen locked),** which is never a pass; it moves to the Founder session's step 2;<br>• **nine are a person's** (below).<br>Whether that is enough is the Founder session's decision, not QA's (rule 3). **Report 8's two faults are gone.** In a window, a processor that the loader refuses now leaves its reason and two closing lines on the screen until the window is closed, with no firmware shell (TASKS item 373). A headless start without SMAP now ends by itself within 6 s and names SMAP, with no "try again" (TASKS item 374). Page 1's row 5 reads "Use it only in QEMU." (TASKS item 376). **No new fault was found** |
| **The tool** | `developer-tools/alpha-qa` as it is at `abaacae9`. That includes TASKS item 375's three repairs, the words on E4 that came with TASKS item 374, and page 1's fixture for TASKS item 376. **It counted no FAILED.** Nothing of the tool was changed for this report |
| System | macOS 27.0.1, Apple M1 Max, QEMU 11.1.3 from Homebrew, on mains power. QEMU emulates the processor on this Mac, so no time here says anything about a real one. **The screen was locked** for the whole run, and nobody woke it. No start filled the screen |
| Who and when | TASKS item 258, on 2026-12-17, 18:21 to 19:39 UTC: one AI session (lane D), by the tool and scripts, in two turns of the Mac. The first turn built the package twice and the tool; the second ran the rest. The tool listed 72 starts of its own, beside B6's four, which it does not list, and scripts made 3 more. Nine files were built for a fault. **No person has tried the package, and no person has reviewed this report or the tool** |
| Not independent | The two example programs (TASKS item 256) and the tool (TASKS items 302, 340, 352 and 375, and its words for TASKS item 374) are lane D's own |

The tests are those of [`QA.md`](QA.md). The earlier reports hold for their files only. The eighth, [`QA_REPORT_ALPHA_8.md`](QA_REPORT_ALPHA_8.md), ran the whole list on the file before this one, and is the one compared with here.

## Report 8's two faults, by name

### 1. E3 in a window: a refused processor now holds the screen (TASKS item 373)

Seen by script, with Westmere's processor, in a window kept off this Mac's screen:

- **The loader refuses 2.5 s after the start,** and writes its reason and the two closing lines in the record. The record does not grow after that.
- **The screen, 2 s after the refusal,** shows, from its top:
  - the firmware's two lines, `BdsDxe: loading Boot0001 "UEFI Misc Device" …` and `BdsDxe: starting Boot0001 …`;
  - the loader's banner, "Intuence Operating System 0.1.0-dev UEFI loader (build 0)", and its two lines on the firmware;
  - its reason: "intuence-boot: this processor is below the x86-64-v3 baseline Intuence Operating System requires; missing: AVX AVX2 FMA F16C BMI1 BMI2 LZCNT MOVBE XSAVE; the kernel is not started";
  - the two closing lines: "This start has stopped, for the reason above. Nothing more will happen here." and "Close this window, or leave full screen. The start file then says what to do.";
  - below them, the firmware's own picture.
- **60 s after the refusal, the screen is the same, byte for byte,** and so it was at 10 and 30 s. No firmware shell, no prompt, no countdown, and no restart.
- **How the start ends:** it stays until the window is closed. Closed through QEMU's monitor 62 s after the refusal, as a person closes it, the start ended with status 0 after 64.9 s. The terminal then said:

  ```text
  It ended before Intuence Operating System had finished. Its record, intuence-log.txt,
  says the processor it was given lacks what Intuence Operating System needs: AVX AVX2 FMA F16C BMI1 BMI2 LZCNT MOVBE XSAVE.
  It was given QEMU's software processor, which should have all that Intuence Operating System
  needs. Please keep intuence-log.txt and report it, with your QEMU's version, 11.1.3.
  START-HERE.txt says how.
  ```

  The script's stand-in for QEMU changed the processor without the start file knowing. So the start file speaks of the processor it gave, as in report 8.
- **The same hold follows the loader's refusal of a changed kernel,** seen by script in a window too: one bit changed in the middle of the kernel, and its new number put into `MANIFEST.txt`.
  - The record and the screen say "intuence-boot: kernel rejected: section 2 does not match its digest", with the same two closing lines under it.
  - The screen was the same at 2, 10, 30 and 60 s.
  - Closed through the monitor, the terminal said "It ended before Intuence Operating System had started: its loader refused the kernel it was given. Unpack the ZIP file again." and "If it ends so again, please report it. START-HERE.txt says how."
- **Without a window** (the tool's E3, with Westmere's processor and with `qemu64`), the start ended by itself, with the loader's reason in the record and no line of the kernel's.
- **CI saw the same.** GitHub's two Linux jobs and its macOS job each started QEMU's processor Nehalem in a window: "the loader's reason and closing lines stayed on the screen for 25 s, the firmware did not come back, and closing the window gave the processor's rows". The Windows job did not run that start: its stand-in for QEMU is a shell script that Windows does not run.

### 2. E4 headless: a refused protection is named (TASKS item 374)

Seen by script, with a processor without SMAP and `--headless`:

- **The kernel stops 3.1 s after the start.** Its last line is "supervisor protection from user pages is not in force: user isolation failed", after "SMEP true, SMAP false: supervisor isolation from user pages incomplete".
- **The start ends by itself 5.9 s after it began, 2.9 s after the record's last line,** with status 1. The terminal said:

  ```text
  It ended before Intuence Operating System had finished. Its record, intuence-log.txt,
  says the processor it was given lacks what Intuence Operating System needs: SMAP.
  It was given QEMU's software processor, which should have all that Intuence Operating System
  needs. Please keep intuence-log.txt and report it, with your QEMU's version, 11.1.3.
  START-HERE.txt says how.
  ```

  It names the protection. It does not ask the tester to try again.
- **The tool's E4 passed the same way.** The start ended by itself, well inside the tool's 180 s, and a reading of the screen fell on the kernel's stop: the last screen has the SMAP line. So the tool's own words on E4 hold as written.
- **The slow-timer words are kept for a slow timer.** In the timer group, the starts held back 15 ms of every 20 came to the last page. The terminal said under the result: "Your computer was probably busy or slow, so some checks took longer. That is no fault." No start here came to the start file's ending after 2 minutes with nothing new.
- **CI saw the same:** in all four jobs, "QEMU's processor without SMAP: it ended by itself in" 6.2 to 7.7 s "and said why".

## Page 1's row 5 (TASKS item 376)

**Every page 1 that the tool kept as text, 13 in all, reads row 5 as:** "Use it only in QEMU. It has never fully started elsewhere." Those 13 come from:

- the starts of the package as it is, without and in a window;
- the full-screen starts;
- the starts of the files built for a fault.

D1 held page 1 letter by letter against the screens' page in every start of the package as it is that was read, and it passed each time.

`START-HERE.txt` has the same words, on its line 19. The tool's fixture of page 1, whose row 5 TASKS item 376 changed by hand, has the same first ten rows as page 1 read in this run's first start in a window, row 5 among them.

## `START-HERE.txt`, measured on the packaged file

These figures are from `START-HERE.txt` as it stands in the ZIP file, never from the template that the package is built from, `developer-tools/alpha-package/src/START-HERE.txt`. A script read the member from the ZIP file and counted each line's columns, a character one column wide and a wide East Asian character two.

- **124 lines.** The widest are exactly 80 columns, and there are two of them: line 49, on Windows's double-click, and line 105, on keeping the record. **None is wider than 80.**
- The title is two lines, of 44 and 43 columns, and the rule under it is 44.
- The line that names QEMU's tested version is 74 columns. Line 19, TASKS item 376's, is 62.
- No line has a tab or a carriage return. The file has no character outside ASCII, and no placeholder is left in it.
- **Against report 8's file, one line changed:** line 19, from "Use it only in a virtual machine." to "Use it only in QEMU.".

## What is different from report 8's file

- **Changed:** the kernel, the loader, `start.sh`, `start.cmd`, `START-HERE.txt` and `MANIFEST.txt`.
- **By the folders each merge changed,** only pull request 511 touched the loader's, the kernel's and the start files' sources among those merged since report 8's commit. It holds TASKS item 373 (the loader holds a refusal on the screen, and the start files' side of it), TASKS item 374 (the start files name a refused protection, and show the kernel's last line after 2 minutes with nothing new), TASKS item 376 (page 1's row 5 and `START-HERE.txt`'s line 19) and TASKS item 380 (the timing of the kernel's own drill on processors started late). Nothing in this list reaches TASKS item 380 by a test of its own.

### What went better

- **E3 in a window,** and the loader's refusal of a changed kernel in a window: the reason stays on the screen, under two closing lines, until the window is closed (fault 1 of report 8, above).
- **E4 with `--headless`:** the start ends within 6 s and names SMAP (fault 2 of report 8, above).
- **The tool's three faults of report 8 are gone** (TASKS item 375):
  - D5 holds each file built for a fault to what that file was built to show, and passed on all three;
  - B7's time was measured, 35.5 s;
  - E4 ended by itself inside the tool's limit.

### What is the same

- **The pages, letter by letter,** in every start of the package as it is that was read:
  - headless, and three in a window kept off the screen;
  - in a window, a second start, and from a moved folder;
  - after two broken off;
  - with `--full-screen`;
  - held back by the timer group;
  - at 640 by 480 and 800 by 600.

  Only the number of marks differs, which the list allows.
- **The result** is "86 of 87 checks passed. 1 FAILED, as expected here.", with "FAILED: speculation controls (expected here)" and QEMU's software processor's text.
- **The parts named as missing:** without the test disk, "disk"; without the network card, "network"; with a blank disk, "disk", and it is still blank afterwards.
- **The timer** (TASKS item 267), in the table below.

## Every test

| # | Result | What was seen |
|---|---|---|
| A1 | **passed** | `shasum -a 256` gives the number above, and so does the file of lines for the page |
| A2 | **for a person** | One folder, with `START-HERE.txt` in it, and `start.sh` the only file marked to be run |
| A3 | **passed** | Eleven files, seven of them text, ten checksums that match, the licences and the notices. None of the kinds of value looked for about this person and computer, outside the project's own public address |
| A4 | **passed** | The same file from two folders here, and the same number as GitHub's two Linux jobs and its macOS job (above) |
| A5 | **passed** | It starts from a folder named `పరీక్ష, కొత్త` |
| B1 | **passed** | One line starts it: `sh start.sh --headless`, or `sh start.sh` in a window: page 1 after 2.3 s, the last page after 37.1 s |
| B2 | **passed** | Without QEMU, and without its firmware: one plain message each, and nothing started |
| B3 | **not run** with a real QEMU of the oldest version allowed and of today's newest | A QEMU that says it is 8.2.2 is refused, with the version it needs. With made-up 9.0.4 and 10.2.1 it goes on |
| B4 | **passed** | No question on its terminal, and no port. With a made-up user number of 0 it refuses, in words |
| B5 | **passed** | One bit changed in each of the ten files that the manifest lists, in turn, one digit of the first checksum changed in `MANIFEST.txt` itself, and the kernel taken away: each time the start stopped, named what was damaged or missing, and started nothing. **A changed kernel with its number in the manifest** is refused by the loader, whose record says "kernel rejected: section 2 does not match its digest", followed by the two closing lines. In a window, those lines stay on the screen (above) |
| B6 | **passed** | Two at once from two folders: both end as they should. A second from one folder is refused, and the first goes on |
| B7 | **passed** | With no network allowed to the start's own processes: the same result, and the last page after 35.5 s |
| C1 | **passed** | Page 1 after 2.1 s in three starts, and 2.3 s in a window. Before it: a picture without letters that the tool reads, an empty screen, and a picture again |
| C2 | **passed** | At most 3.9 s without a new mark. The picture stood 8.0 to 8.2 s |
| C3 | **passed** | The last page after 35.7 to 36.1 s in three starts; 37.1 s in a window, and 36.3 and 37.6 s with `--full-screen` |
| C4 | **for a person** | |
| D1 to D3 | **passed** | Both pages, letter by letter, in every start of the package as it is that was read. Page 1's row 5 is TASKS item 376's (above) |
| D4 | **passed** for the last page. **Not run** in full for page 1's marks | Each statement of the last page has its line in the record. Page 1's marks were read up to 85 of 87 (84 dots and the X) in two starts, and 76 in the others: its last marks come less than a reading apart before the picture. So the marks were held against the record only as far as they were seen |
| D5 | **passed** | *(Lane D's own programs.)* Both results, whole and once, and "Worked" for both, in every start of the package as it is. On the three files built to make an example fail, each example reads what its file was built to show (E6) |
| D6 | **passed** | 600 s on the last page: it had not changed once, and the record had not grown |
| D7 | **not run (screen locked)** at the window's first size, which is never a pass. **For a person:** larger and smaller | The tool reads a window's size only when the screen is on and unlocked. It was locked for the whole turn, and still locked at 20:37:10 UTC by a read-only check. Nobody was asked to unlock it, and no window turn was added (the Founder session, owner item 440). The Founder session's diff check, `71e6025f` to `abaacae9`, found no display or window argument changed in `start.sh`, `start.cmd` or `launcher.rs`, and the loader's new ending runs only on a refusal. So a normal start's window should measure as in report 8, 640 by 432 points: **that is an inference, not a measurement.** D7 moves to the Founder session's step 2 on `d49cd4d2…`, and to the owner's step 3 if the screen is still locked then |
| D8 | **for a person** | |
| D9 | **passed** at 640 by 480, 800 by 600 and 1920 by 1080. **Not run** below 640 by 400 | 640 by 480 and 800 by 600: both pages from the top left, at the font's own size, the largest that fits. 1920 by 1080: the kernel's screen of lines, and in the record "86 of 87 checks passed. 1 FAILED, as expected here." with a row and its text for the failed check. At 640 by 360, QEMU's own firmware left the screen black and wrote no line, so the package was never reached. The start file always gives 1280 by 800 |
| E1 | **passed** | No disk: "Not tested. No disk of a kind it knows was found.", a result that asks for a report, and "disk" named in the record and the terminal. A blank one: "Read only. It is not a prepared test disk, so nothing was written.", the same, and it is still blank, byte for byte |
| E2 | **passed** | Without a network card: "Not tested. No network card of a kind it knows was found.", "network" named, and no check failed for it but the expected one |
| E3 | **passed** | With Westmere's processor and with `qemu64`, the loader stops before the kernel runs, names what the processor lacks, and the start ends by itself. **In a window,** the reason and two closing lines hold the screen until the window is closed (report 8's fault 1, above) |
| E4 | **passed** | Without SMAP, the kernel refuses to start, and its last line, "supervisor protection from user pages is not in force: user isolation failed", is on the screen. **With `--headless`,** the start ends by itself within 6 s and its terminal names SMAP (report 8's fault 2, above) |
| E5 | **passed** | With 64 MiB and with 96 MiB, with `--headless` and in a window: the record, the screen at the end and the terminal each name too little memory, "47 MiB free as its checks began, where they need 104 MiB", and 79 MiB with 96 MiB. With `--headless` the start ends by itself. In a window, closed through QEMU's monitor as a person closes it, the terminal gives the same words |
| E6 | **passed** | One failure, seven, and each example's: the rows, the counts and the record agree. "85 of 87 checks passed. 2 FAILED (1 of them expected here). Please report it." with "FAILED: rasterizer". Seven and the expected one make eight: five rows, then "And 3 more FAILED. The end of the full record names them all." Each example reads "FAILED. It did not show what it should. The system went on." |
| E7 | **passed** | A panic while it starts, and one once the last page is up: its lines take the screen, ending with the backtrace, and the record has them |
| E8, E9 | **passed** | 632 lines, complete, with the release in it, named in `START-HERE.txt`, and none of the kinds of value looked for |
| E10 | **for a person** | |
| E11 | **passed** | The dots stopped for 60 s, page 1 still says how to leave, Control+C ends it and nothing runs on, and the record's last "begins:" line, of 78, names the rasterizer |
| F1 | **passed** ended from outside. **For a person:** the window's button and QEMU's question | Asked to quit through QEMU's monitor at the last page, as closing its window does: nothing is left |
| F2 | **passed** | Closed while page 1 was up, and Control+C: nothing runs on, and the record is readable up to there, 78 lines |
| F3 | **passed** | Nothing of ours or of QEMU's outside the folder |
| F4 | **for a person** | It would put the Mac to sleep, which the tool never does |
| G1 to G4 | **passed** | The same pages each time, the record of the start before kept whole as `START-HERE.txt` names it, a start after two broken off, and one from a moved folder, which leaves nothing once deleted |
| H1 to H3 | **passed** | No new port, no file but the package's own and QEMU's firmware among QEMU's 51 arguments, nothing sent |

**A filled screen (item 473):**

- **Refused** with `--headless` and without a terminal, each in words.
- **Stopped before Enter** by "no", by the input's end and by Control+C: "Stopped. Intuence Operating System was not started."
- **After Enter,** Control+C on page 1 gives "Stopped." and the three lines on what to keep.
- **To the last page,** after 37.6 s, then Control+C: the result.
- **Then SIGINT to `start.sh`'s own process alone** (TASKS item 340): `start.sh` ended QEMU itself and gave the result, with status 0.

The tool gave QEMU no window, so whether the page fills a Mac's screen is a person's to see.

**The timer (TASKS item 267).** The tool stopped QEMU and let it go on, again and again, from the moment named.

| Stopped, then let go | From | Starts | What came |
|---|---|---|---|
| 15 ms, then 5 ms | Once the kernel had measured its timer's rate | 3, one of them without the test disk | All three came to a last page that reads right, after 39.6 to 41.2 s. The rate: 62,504 to 62,573 kHz, where 62,500 is right. The two with the disk add "Your computer was probably busy or slow" under the result |
| 15 ms, then 5 ms | QEMU's first moment | 5, one of them without the test disk | All five came to a last page that reads right, after 50.5 to 59.2 s. The rate: 62,500 to 62,507 kHz |
| 55 ms, then 5 ms | Once the kernel had measured its timer's rate | 1, not counted | "timer is wrong", as in reports 5, 6 and 8. The last page never came, and the tool ended it at its limit |
| 55 ms, then 5 ms | The kernel's first line | 1, not counted | The right rate, 62,523 kHz, and the last page after 93.7 s: "86 of 87 checks passed. 1 FAILED, as expected here." |

**A computer that gives QEMU 5 ms in every 60** is far slower than anything that the texts promise, so QA does not count the last two rows against the list.

**The times, beside report 8's.** Each is from this Mac alone, where QEMU emulates the processor.

| | Report 8 | This report |
|---|---|---|
| Page 1 | 2.1 to 2.3 s | 2.1 to 2.3 s |
| The longest stretch without a new mark, the picture left out | 3.9 to 4.1 s | 3.9 s |
| The picture | 8.0 to 10.6 s | 8.0 to 8.2 s |
| The last page | 36.1 to 37.3 s | 35.5 to 37.6 s |

**The two times in the texts hold:** half a minute to a minute, and stuck after 2 minutes without a new dot.

## Scheduler fairness, as information

**Every reading here meets the kernel's rule: 74 readings, in the records of 37 starts.**

- **What the check is.** On each of two processors, the kernel counts how far two busy workers got in the same time. It passes when the smaller count is at least half the larger: `lo * 2 >= hi`, in `sched.rs`'s terms as the coordinating session gave them.
- **What came.** Across all 74 readings, the smaller count was 0.90 to 1.00 times the larger.
- **The closest**, on CPU 0 in the start of the file built to panic on page two: 153,492,000 and 170,602,000, with 51 context switches.
- **The near-miss to compare.** PR 511's first macOS attempt on GitHub (run 50099679657, attempt 1, job 154467655228) printed 534,478,000 and 260,889,000 on CPU 0. There the smaller was 0.49 times the larger, and the check failed by about 2%. By the coordinating session's word, that attempt's rerun passed, and the batch does not touch `sched.rs`. No start here came near it.
- **CI's run 50124240782** printed no fairness line in any of its job logs.

The readings were taken only from QA's own kept records: 62 files, listed by name from the tool's result folders and the scripts' folders, before any was read. They are information, not a condition of the pass.

## The tool

The tool (TASKS item 302) counted **no FAILED** in any of its eleven runs, and its own sums agree with a script's count of its lines.

TASKS item 375's three repairs were each seen on the real run:

- **D5** passed on `fail-seven`, `fail-isolation` and `fail-messages`, each held to what its file was built to show;
- **B7's** last page was read, after 35.5 s, so the time was measured;
- **E4** ended by itself, well inside the tool's 180 s.

Its letters do not read the firmware's text. So E3's last screen is listed as rows it could not read, and E3 is judged on the record, as the list allows.

## GitHub's runs

[Run 50124240782](https://github.com/vighnesha-os/intuence/actions/runs/50124240782) of "Test the package", on the push of `abaacae9` to `main`, on 2026-12-17, attempt 1. All five of its jobs are green. It is the project's own test, `cargo xtask package-test`, and not this list. Rule 3 counts its jobs as the list's on Linux and Windows. Each job's log is kept by QA, outside the repository.

| Job | Built | QEMU | Processor | Finished in | Without disk, device protection and second processor |
|---|---|---|---|---|---|
| Linux, with the QEMU the boot tests are pinned to | `d49cd4d2…`, the file tested | 11.1.3 | An AMD EPYC 9V45, through KVM, and then QEMU's software processor | 38.2 s and 36.1 s | "86 of 87 checks passed. 1 FAILED. Please report it." |
| Linux, with Ubuntu's own QEMU and firmware | `d49cd4d2…`, the file tested | Ubuntu's own 8.2.2 | An Intel Xeon 6975P-C, through KVM. Its software processor was refused, in words | 38.9 s | The same |
| macOS, with Homebrew's QEMU | `d49cd4d2…`, the file tested | 11.1.4 | Software, on an Apple M1 in a virtual machine | 42.4 s | The same |
| Windows, with the QEMU that QEMU's page leads to | `5c2e901a…`, another file (owner item 517) | 11.1.0 | Software, on an Intel Xeon Platinum 8573C. This is Windows Server, not Windows 10 or 11 | 40.4 s | The same |

In all four:

- `--full-screen` was refused where there can be none.
- The lines for a tester fetched the package, compared its SHA-256, and refused it with one bit changed.
- A changed kernel was refused twice: by the start file, and by the loader once the manifest had its number. With its number in the manifest, the start ended by itself in 5.2 to 7.4 s and said why.
- QEMU's processor Nehalem, below the baseline, ended by itself in 4.2 to 6.2 s and said why.
- A processor without SMAP ended by itself in 6.2 to 7.7 s and said why (TASKS item 374).
- A record whose last line holds the special characters of `sh` and `cmd.exe`, whole and cut, ended by itself in 3.2 to 4.2 s, and the start file said the line as text, made no file and ran nothing.
- 64 MiB ended by itself in 26.3 to 36.6 s and said why.
- A second start beside a running one was refused. On Windows the job could not test ending a start, since that system sends a start file no signal.

**In a window, with Nehalem,** the loader's reason and closing lines stayed on the screen for 25 s, and the firmware did not come back, in both Linux jobs and the macOS job (TASKS item 373). The Windows job did not run that start: its stand-in for QEMU is a shell script.

**No person has run the package on Linux or on Windows.**

## QEMU 11.2, as information (owner item 566)

**No start with QEMU 11.2 was possible here.** This is information for testers, not a condition of the pass.

- **GitHub's macOS job** installs QEMU as `START-HERE.txt` says, with `brew install qemu`. On 2026-12-17 at 18:28 UTC, Homebrew gave it QEMU 11.1.4, as on PR 511's runs.
- **The other jobs:** the Linux job pinned for the boot tests builds 11.1.3, Ubuntu's own is 8.2.2, and the Windows job's installer gave 11.1.0.
- **Installing 11.2 on this Mac** would be a download, which needs the owner's word. Nothing was installed.

## Not run, and not shown

- **B3 with a real QEMU 9.0,** the oldest version the page allows, and with today's newest. Only this Mac's 11.1.3 was run, with made-up version numbers beside it. GitHub's jobs ran 8.2.2 (Linux only, with KVM), 11.1.0, 11.1.3 and 11.1.4.
- **D4 for page 1's marks in full,** and **D9 below 640 by 400** (above).
- **D7 at the window's first size, not run (screen locked):** never a pass. It moves to the Founder session's step 2 on this file, and to the owner's step 3 if the screen is still locked then (above).
- **For a person, nine:**
  - A2, C4, D8 and E10;
  - making D7's window larger and smaller;
  - F1 by the window's button;
  - F4, which would put the Mac to sleep;
  - a filled screen as a person sees it;
  - the lines a tester pastes (item 472): the tool opens no port to fetch from, and GitHub's jobs ran them.
- **QEMU's own full screen** on this Mac, by the coordinating session's rule, and in another window than the Mac's, which the tool lists as not run. Command and Tab by a person in a filled screen.
- **A desktop Windows or Linux,** with a person at it. GitHub's servers are another table, and are not Windows 10 or 11.
- **KVM.** This Mac has none, so its last page was seen here only from a kernel built to believe it: "86 of 87 checks passed. 1 FAILED, as expected here.", with KVM's own text for "speculation controls".
- **QEMU 11.2** (above).
- **TASKS item 380** has no test of its own in this list.
- **No person has reviewed the code, the tool,** or this report.
- **A script of QA's read files outside QA's results** during this report's work. The figures here come only from QA's own results, the ZIP file's members and CI's logs. The details are in the coordination record.

## What a stranger would stumble over

- **In a window, the loader's reason is cut at the screen's edge in the middle of a word:** "requires; mi" ends one line, and "ssing: AVX …" begins the next. The words are all there, and the closing lines below are whole. The firmware's own picture stays under them. Neither fails a test by `QA.md`'s words; both are reported as seen, for the loader's owner (TASKS item 373) and the screens' page (item 259).
- **Two lines of `START-HERE.txt` are exactly 80 columns** (above). A terminal of 80 columns holds them, with nothing to spare.

## How it was done

- **Two clean scratch checkouts of `abaacae9`** each built the package with `cargo xtask package`. In the first, the tool was built too, optimised, with `cargo build --release -p alpha-qa`. Before any test, a script read the two images inside each file and held them to the coordinating session's numbers. A script also held this file and report 8's member by member.
- **The tool,** `alpha-qa` at `abaacae9`, ran every group:
  - `file`, `start`, `window`, `compare`, `machine`, `long`, `timer` and `fullscreen` on the file;
  - `faults` on nine files, each built from a copy of `abaacae9` with one fault (`alpha-qa plant`, each copy a repository of its own under a made-up name). `alpha-qa plant --check` found each plant's anchor exactly once.
- **Scripts did what the tool does not,** with a stand-in for QEMU that changes one thing, as the tool's does, and never fills the screen:
  - E3 in a window, and a changed kernel with its number in the manifest in a window, each with pictures of the screen 2, 10, 30 and 60 s after the refusal, then closed through QEMU's monitor;
  - E4 with `--headless`, left up to 240 s.

  A script also read `START-HERE.txt` from the ZIP file and measured its lines, another counted the tool's results, and a third read the fairness lines from QA's kept records, named by path.
- **GitHub's five job logs** were read with `gh` and kept.
- Every run was inside `cargo xtask exclusive`, each step under a time limit. Results, records and pictures are QA's own, outside the repository.
