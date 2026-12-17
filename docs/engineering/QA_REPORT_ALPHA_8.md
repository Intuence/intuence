# QA report 8: the whole list on the alpha's package of `main` at `cc5effd6`, the first file after TASKS item 22, on macOS

> 2026-12-09: the product's name became Intuence Operating System (owner items 519 to 522), and its formats took new names (owner items 523 and 526 to 529). Entries written before the rename keep the earlier names; [EARLIER_NAMES.md](EARLIER_NAMES.md) gives each one's new form.

| | |
|---|---|
| **File** | `intuence-operating-system-0.1.0-dev-cc5effd69091-not-for-publication.zip`, 19,998,475 bytes. **SHA-256 `46b40f85d8ab1fe0c618a33bee0721e53743244e7771365b5ec7d6eb6fc7f130`** |
| **Commit** | **Tested at `cc5effd69091f944731fcd9ce9f3d098094ce217`** (pull request 469). No input of the package changed between it and `main`'s `0c5670117d96973a0c61aa6a7e8d7f4747acf40f`, by the coordinating session's check: `r8-pin.md`, SHA-256 `5a2aaad7da6f73b959f4822eb7d57a8ae289c2b71f55dd8360d29cd3ada78953`, kept with QA's evidence outside the repository. The Founder session set the pin there (owner item 440), since `main`'s run at `0c567011` had no package job to count under rule 3 |
| **Its `MANIFEST.txt`** | SHA-256 `58eb3d4fb90b418e0129381d7590c9e451668231ced244eaed456fb6d0a6ea51` |
| **What this is** | The whole list on macOS, on the coordinating session's word, which rests on the owner's "Yes, start it" (owner item 558) and the Founder session's terms (owner item 440). It is the first file after TASKS item 22, so E3 was run again |
| **Compared first** | Built here from `cc5effd6` with `cargo xtask package`, in two clean folders: the same file both times. **GitHub's two jobs on Linux and its job on macOS built the same number** ([run 49305052612](https://github.com/vighnesha-os/intuence/actions/runs/49305052612), "Test the package", on the push of `cc5effd6`), **so by `QA.md`'s rule 3 they count for this file.** Windows built `6b825a7ca421150c1e5fb9fb09cbb7a13f6155c34feb4e3a23a5e1545064e60b` (owner item 517). The run's job "the same bytes on each host" passed |
| **A void first build** | A first build at `0c567011`, at 02:40:22 UTC, is void. It was replaced by the build at `cc5effd6` once the pin moved, and no run of the tool was made on it. Its file, `79024b7ee272f9715ec7539beb5bd3c3d52167b3470b6f5268af62ee884c0efa`, differs from the tested one only in `MANIFEST.txt`'s line for the commit and in the names |
| **Against report 7's file** | Report 7's commit, `85eac19d`, was built again here, and gave report 7's number, `ae993e869496f6260b1643ee55e88d942be88e4f2d6032b02041cb313e23410c`. Member by member, this file differs from it in the kernel, the loader, `start.sh`, `start.cmd`, `START-HERE.txt` and `MANIFEST.txt`. The test disk, the network's files, the licences and the notices are the same bytes |
| **Result** | **No test of the package failed on macOS. That is not a pass:** by `QA.md`'s rule 3, the package passes only when every test of the list passes on macOS, and **three were not run in full**: B3 with a real QEMU of the oldest version the page allows and of today's newest, D4 for page 1's marks, and D9 below 640 by 400. **Nine are a person's**, F4 and the lines a tester pastes (item 472) among them (below). Whether that is enough is the Founder session's decision, not QA's (rule 3). **E3 now passes** (TASKS item 22), and **E5 with `--headless` now passes** (TASKS item 338): the two tests that failed in report 6. **Two faults were found** and are reported as found, below: in a window, a processor that the loader refuses leaves the firmware's own shell on the screen; and a headless start that the kernel refuses for a missing protection ends with words that ask the tester to try again |
| **The tool** | `developer-tools/alpha-qa` as it is at `cc5effd6`, which is as it is at `0c567011` (no file of it changed). It counted 3 FAILED, all its own: D5 on the three files built to make an example fail, where E6 is the test and passed. Its faults are under their own heading. Nothing of the tool was changed for this report |
| System | macOS 27.0.1, Apple M1 Max, QEMU 11.1.3 from Homebrew, on mains power. QEMU emulates the processor on this Mac, so no time here says anything about a real one. **The screen was locked** for the first turns, and nobody woke it. **It was unlocked when looked at again at 04:00 UTC**, and the window group was run again then for D7. No start filled the screen |
| Who and when | TASKS item 258, on 2026-12-17, 02:40 to 04:03 UTC: one AI session (lane D), by the tool and scripts, in eight turns of the Mac, one of them the void build. The tool listed 82 starts of its own, beside B6's four, which it does not list, and scripts made 2 more. Nine files were built for a fault. **No person has tried the package, and no person has reviewed this report or the tool** |
| Not independent | The two example programs (TASKS item 256) and the tool (TASKS items 302, 340 and 352) are lane D's own |

The tests are those of [`QA.md`](QA.md). The earlier reports hold for their files only. The sixth, [`QA_REPORT_ALPHA_6.md`](QA_REPORT_ALPHA_6.md), is the last that ran the whole list, and the one compared with here.

## `START-HERE.txt`, measured on the packaged file

These figures are from `START-HERE.txt` as it stands in the ZIP file, never from the template that the package is built from, `developer-tools/alpha-package/src/START-HERE.txt`. A script read the member from the ZIP file and counted each line's columns, a character one column wide and a wide East Asian character two.

- **124 lines.** The widest are exactly 80 columns, and there are two of them: line 49, on Windows's double-click, and line 105, on keeping the record. **None is wider than 80.** A terminal of 80 columns holds both, with nothing to spare.
- The title is two lines, of 44 and 43 columns, and the rule under it is 44, as long as the title's first line.
- The line that names QEMU's tested version is 74 columns.
- No line has a tab or a carriage return. The file has no character outside ASCII, and no placeholder is left in it.

Report 7's three lines of 88 and 89 columns are gone: TASKS item 334's later texts split the title and the tested version's line.

## What is different from report 6's and report 7's file

- **Changed:** the kernel, the loader, `start.sh`, `start.cmd`, `START-HERE.txt` and `MANIFEST.txt`.
- **Among the changes,** by the pull requests merged since report 7's commit that touch the package's sources:
  - TASKS item 22 (pull request 407): the loader refuses a processor below the baseline before the kernel runs.
  - TASKS item 338 (pull request 405): a start without a window ends by itself after 2 minutes with nothing new in its record, and says so.
  - TASKS item 337 (pull request 425) and TASKS item 341 (pull request 433), in the kernel and the loader. Nothing in this list reaches them by a test of its own.

### What went better

- **E3 passes.** With Westmere's processor and with `qemu64`, the loader stops before the kernel runs and names what the processor lacks. Its record: "this processor is below the x86-64-v3 baseline Intuence Operating System requires; missing: AVX AVX2 FMA F16C BMI1 BMI2 LZCNT MOVBE XSAVE; the kernel is not started", and with `qemu64` also "SSSE3 SSE4.1 SSE4.2 POPCNT". The record has no line of the kernel's. The start ends by itself, and the terminal says it: "It ended before Intuence Operating System had finished. Its record, intuence-log.txt, says the processor it was given lacks what Intuence Operating System needs", with the same list.
- **E5 with `--headless` passes.** With 64 MiB and with 96 MiB, the start ends by itself and its terminal gives the reason: "says it had too little memory: 47 MiB free as its checks began, where they need 104 MiB", and 79 MiB with 96 MiB.
- **A headless start that the kernel stops ends by itself** after 2 minutes with nothing new in its record (TASKS item 338). Seen with E4, by script: it ended 124.9 s after it began, 121.9 s after its record's last line.

### What is the same

- **The pages, letter by letter,** in every start of the package as it is that was read: headless, three in a window kept off the screen, in a window, a second start, from a moved folder, after two broken off, with `--full-screen`, held back by the timer group, and at 640 by 480 and 800 by 600. Only the number of marks differs, which the list allows.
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
| B5 | **passed** | One bit changed in each of the ten files that the manifest lists, in turn, one digit of the first checksum changed in `MANIFEST.txt` itself, and the kernel taken away: each time the start stopped, named the file that was damaged or missing, and started nothing. For the changed checksum it named the file the checksum is for, `START-HERE.txt`. **A changed kernel with its number in the manifest** is refused by the loader, whose record says "kernel rejected: section 2 does not match its digest", and the terminal says "its loader refused the kernel it was given. Unpack the ZIP file again." |
| B6 | **passed** | Two at once from two folders: both end as they should. A second from one folder is refused, and the first goes on |
| B7 | **passed** | With no network allowed to the start's own processes: the same result. Its time was not measured: the tool lost QEMU's monitor as the start ended (the tool's faults, below) |
| C1 | **passed** | Page 1 after 2.1 to 2.3 s in three starts, and 2.3 s in a window. Before it: a picture without letters that the tool reads, an empty screen, and a picture again |
| C2 | **passed** | At most 3.9 to 4.1 s without a new mark. The picture stood 8.0 to 10.6 s |
| C3 | **passed** | The last page after 36.1 to 37.3 s, in a window, with `--full-screen` or without |
| C4 | **for a person** | |
| D1 to D3 | **passed** | Both pages, letter by letter, in every start of the package as it is that was read |
| D4 | **passed** for the last page. **Not run** in full for page 1's marks | Each statement of the last page has its line in the record. Page 1's marks were read up to 76 of 87: its last marks come less than a reading apart before the picture. So the marks were held against the record only as far as they were seen |
| D5 | **passed** | *(Lane D's own programs.)* Both results, whole and once, and "Worked" for both, in every start of the package as it is |
| D6 | **passed** | 600 s on the last page: it had not changed once, and the record had not grown |
| D7 | **passed** at the window's first size. **For a person:** larger and smaller | Measured once the screen was unlocked: 640 by 432 points on a main display of 1920 by 1080, and the page whole in it |
| D8 | **for a person** | |
| D9 | **passed** at 640 by 480, 800 by 600 and 1920 by 1080. **Not run** below 640 by 400 | 640 by 480 and 800 by 600: both pages from the top left, at the font's own size, the largest that fits. 1920 by 1080: the kernel's screen of lines, and in the record "86 of 87 checks passed. 1 FAILED, as expected here." with a row and its text for the failed check. At 640 by 360, QEMU's own firmware left the screen black and wrote no line, so the package was never reached. The start file always gives 1280 by 800 |
| E1 | **passed** | No disk: "Not tested. No disk of a kind it knows was found.", a result that asks for a report, and "disk" named in the record and the terminal. A blank one: "Read only. It is not a prepared test disk, so nothing was written.", the same, and it is still blank, byte for byte |
| E2 | **passed** | Without a network card: "Not tested. No network card of a kind it knows was found.", "network" named, and no check failed for it but the expected one |
| E3 | **passed** | See above (TASKS item 22). **In a window,** the refusal does not stay on the screen: the firmware's own shell takes it (the faults found, below) |
| E4 | **passed** | Without SMAP, the kernel refuses to start, and its last line, "supervisor protection from user pages is not in force: user isolation failed", is on the screen. **With `--headless`** the terminal does not say why (the faults found, below) |
| E5 | **passed** | With 64 MiB and with 96 MiB, with `--headless` and in a window: the record, the screen at the end and the terminal each name too little memory. With `--headless` the start ends by itself. In a window, closed through QEMU's monitor as a person closes it, the terminal gives the same words |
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

**A filled screen (item 473):** refused with `--headless` and without a terminal, each in words. Stopped before Enter by "no", by the input's end and by Control+C: "Stopped. Intuence Operating System was not started." After Enter, Control+C on page 1 gives "Stopped." and the three lines on what to keep. To the last page, after 36.1 s, then Control+C: the result. Then SIGINT to `start.sh`'s own process alone (TASKS item 340): `start.sh` ended QEMU itself and gave the result, with status 0. The tool gave QEMU no window, so whether the page fills a Mac's screen is a person's to see.

**The timer (TASKS item 267).** The tool stopped QEMU and let it go on, again and again, from the moment named.

| Stopped, then let go | From | Starts | What came |
|---|---|---|---|
| 15 ms, then 5 ms | Once the kernel had measured its timer's rate | 3, one of them without the test disk | All three came to a last page that reads right, after 39.9 to 40.4 s. The rate: 62,529 to 62,554 kHz, where 62,500 is right |
| 15 ms, then 5 ms | QEMU's first moment | 5, one of them without the test disk | All five came to a last page that reads right, after 48.0 to 49.8 s. The rate: 62,481 to 62,505 kHz |
| 55 ms, then 5 ms | Once the kernel had measured its timer's rate | 1, not counted | "timer is wrong", as in reports 5 and 6. It was a start in a window, which waits until the window is closed: the tool ended it at its limit |
| 55 ms, then 5 ms | The kernel's first line | 1, not counted | The right rate, 62,497 kHz, and the last page after 93.7 s: "86 of 87 checks passed. 1 FAILED, as expected here." |

**A computer that gives QEMU 5 ms in every 60** is far slower than anything that the texts promise, so QA does not count the last two rows against the list.

**The times, beside report 6's.** Each is from this Mac alone, where QEMU emulates the processor.

| | Report 6 | This report |
|---|---|---|
| Page 1 | 2.1 to 2.3 s | 2.1 to 2.3 s |
| The longest stretch without a new mark, the picture left out | 3.9 s | 3.9 to 4.1 s |
| The picture | 7.9 to 10.3 s | 8.0 to 10.6 s |
| The last page | 34.7 to 36.0 s | 36.1 to 37.3 s |

**The two times in the texts hold:** half a minute to a minute, and stuck after 2 minutes without a new dot.

## The faults found

Neither fails a test by `QA.md`'s words. Each is reported as found, for the owner of the file it is in, and nothing was changed in this package.

### 1. In a window, a processor that the loader refuses leaves the firmware's shell on the screen

Seen by script, with Westmere's processor, in a window kept off this Mac's screen (E3):

- **The loader refuses 2.5 s after the start,** and writes its reason. Within 2 s, the firmware goes on to its next way to start, its own shell, which clears the screen. From then on the screen shows "UEFI Interactive Shell v2.2", the firmware's mapping table, and "Press ESC in 5 seconds to skip startup.nsh or any other key to continue." counting down: so it was 2 s after the refusal. Then a `Shell>` prompt stands under them: so it was 10, 30 and 60 s after.
- **Nothing on the screen says what happened,** that the processor lacks anything, or that the window should be closed. The prompt takes what is typed into it.
- **The reason comes in the terminal only once the window is closed.** Closed through QEMU's monitor 62 s after the refusal, as a person closes it, the terminal gave the same words as without a window, with the list of what the processor lacks.
- **The same fall to the shell follows the loader's refusal of a changed kernel** (B5): its record has the firmware starting its shell after "kernel rejected". That start was without a window, so its screen was not looked at.

It is neither a black screen nor a restart in a circle, so E3 passes by `QA.md`'s words. But a tester in a window sees a prompt of the firmware's, which none of the texts names, and may wait at it. For the loader's and the start file's owners (TASKS items 22 and 253), and the screens' page (item 259).

### 2. A headless start that the kernel refuses for a missing protection asks the tester to try again

Seen by script, with a processor without SMAP and `--headless` (E4). The kernel stops 3.0 s after the start, and its last line names what is missing. After 2 minutes with nothing new in the record, the start file ends it (TASKS item 338) and says:

```text
It ended before Intuence Operating System had finished: nothing new came in its record,
intuence-log.txt, for 2 minutes, so the start file ended it. Please keep intuence-log.txt,
which says how far it came, and try again: each start is a new one.
If it happens again, please report it. START-HERE.txt says how.
```

The terminal names nothing of the reason, and trying again gives the same end on the same processor. The record's last line has the reason, and so does the machine's screen, which a window shows (E4, read by the tool). For the start file's owner (TASKS items 253 and 338).

## The tool's own faults

The tool (TASKS item 302) counted 3 FAILED. All three are its own, and none is a fault of the package. **None is mended in this report.** Each is proposed to the coordinating session, to number.

| Test | The tool's result | Why | What was seen instead |
|---|---|---|---|
| D5 on `fail-seven`, `fail-isolation` and `fail-messages` | FAILED | These files are built to make one example, or both, fail. D5 holds their last pages against "Worked", as for the package as it is. In report 6 those pages could not be read, so it said "not run". E6 is the test for these files, and it passed on all three | Each example that was made to fail reads "FAILED. It did not show what it should. The system went on.", and the other "Worked" |
| B7's time | passed, "after never" | A reading of the screen found QEMU's monitor closed ("Broken pipe"), and no reading fell on the last page. The tool then wrote "never" for its time, where it should say "not measured" | The terminal and the record give the result |
| E4 | passed, "the start did not end when asked" | E4's start is given 90 s, and then 20 s more. At that limit nothing is asked of it, yet the words say "when asked". The limit is shorter than the start file's 2 minutes, so the tool, not the start file, ended it | A start by script, left 240 s, ended by itself (fault 2, above) |

## GitHub's runs

[Run 49305052612](https://github.com/vighnesha-os/intuence/actions/runs/49305052612) of "Test the package", on the push of `cc5effd6` to `main`, on 2026-12-14, all five jobs green. It is the project's own test, `cargo xtask package-test`, and not this list. Rule 3 counts its jobs as the list's on Linux and Windows. Each job's log is kept by QA, outside the repository.

| Job | Built | QEMU | Processor | Finished in | Without disk, IOMMU and second processor |
|---|---|---|---|---|---|
| Linux, with the QEMU the boot tests are pinned to | `46b40f85…`, the file tested | 11.1.3 | An Intel Xeon Platinum 8573C, through KVM, and then QEMU's software processor | 37.2 s and 39.3 s | "86 of 87 checks passed. 1 FAILED. Please report it." |
| Linux, with Ubuntu's own QEMU and firmware | `46b40f85…`, the file tested | Ubuntu's own 8.2.2 | An Intel Xeon 6975P-C, through KVM. Its software processor was refused, in words | 37.9 s | The same |
| macOS, with Homebrew's QEMU | `46b40f85…`, the file tested | 11.1.4 | Software, on an Apple M1 in a virtual machine | 47.0 s | "85 of 87 checks passed. 1 FAILED, 1 not measured. Please report it.": the wait's timing, where that computer was too slow to measure it |
| Windows, with the QEMU that QEMU's page leads to | `6b825a7c…`, another file (owner item 517) | 11.1.0 | Software, on an AMD EPYC 9V74. This is Windows Server, not Windows 10 or 11 | 39.5 s | "86 of 87 checks passed. 1 FAILED. Please report it." |

In all four:

- `--full-screen` was refused where there can be none.
- The lines for a tester fetched the package, compared its SHA-256, and refused it with one bit changed.
- A changed kernel was refused twice: by the start file, and by the loader once the manifest had its number.
- **QEMU's processor Nehalem**, below the baseline, ended by itself in 4.3 to 7.3 s and said why: the CI's own E3, after TASKS item 22.
- **64 MiB** ended by itself in 27.3 to 37.4 s and said why.
- A second start beside a running one was refused. On Windows the job could not test ending a start, since that system sends a start file no signal.

**No person has run the package on Linux or on Windows.**

## Not run, and not shown

- **B3 with a real QEMU 9.0,** the oldest version the page allows, and with today's newest. Only this Mac's 11.1.3 was run, with made-up version numbers beside it. GitHub's jobs ran 8.2.2 (Linux only, with KVM), 11.1.0, 11.1.3 and 11.1.4.
- **D4 for page 1's marks in full,** and **D9 below 640 by 400** (above).
- **For a person, nine:** A2, C4, making D7's window larger and smaller, D8, E10, F1 by the window's button, F4 (it would put the Mac to sleep), a filled screen as a person sees it, and the lines a tester pastes (item 472: the tool opens no port to fetch from; GitHub's jobs ran them).
- **QEMU's own full screen** on this Mac, by the coordinating session's rule, and in another window than the Mac's, which the tool lists as not run. Command and Tab by a person in a filled screen.
- **A desktop Windows or Linux,** with a person at it. GitHub's servers are another table, and are not Windows 10 or 11.
- **KVM.** This Mac has none, so its last page was seen here only from a kernel built to believe it: "86 of 87 checks passed. 1 FAILED, as expected here.", with KVM's own text for "speculation controls".
- **TASKS items 337 and 341** have no test of their own in this list.
- **No person has reviewed the code, the tool,** or this report.

## What a stranger would stumble over

- **The firmware's shell after a refused processor, in a window** (fault 1).
- **"try again" after a refusal that will come again** (fault 2).
- **Two lines of `START-HERE.txt` are exactly 80 columns** (above). A terminal of 80 columns holds them, with nothing to spare.

## How it was done

- **Two clean scratch checkouts of `cc5effd6`** each built the package with `cargo xtask package`, and the tool there, optimised, with `cargo build --release -p alpha-qa`. A third, of `85eac19d`, built report 7's file again, and a script held the two files member by member.
- **The tool,** `alpha-qa` at `cc5effd6`, ran every group: `file`, `start`, `window`, `compare`, `machine`, `long`, `timer` and `fullscreen` on the file, and `faults` on nine files built from copies of `cc5effd6` with one fault each (`alpha-qa plant`, each copy a repository of its own under a made-up name). `alpha-qa plant --check` found each plant's anchor exactly once. The `window` group ran a second time once the screen was unlocked, for D7, and gave the first run's results again.
- **Scripts did what the tool does not:** E3 in a window, with pictures of the screen 2, 10, 30 and 60 s after the refusal, closed through QEMU's monitor; and E4 with `--headless`, left 240 s. Their stand-in for QEMU changes one thing, as the tool's does, and never fills the screen. A script also read `START-HERE.txt` from the ZIP file and measured its lines, and another counted the tool's results.
- **GitHub's five job logs** were read with `gh` and kept.
- Every run was inside `cargo xtask exclusive`, each step under a time limit. Results, records and pictures are QA's own, outside the repository.
