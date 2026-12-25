# TASKS item 415: on Windows, a start without a window that Ctrl+C reaches at three odd moments, and no QEMU that nobody watches

- **Files:**
  - `src/start.cmd`. A start without a window runs in two halves: one runs QEMU, and one watches its record.
    - In the wait after "quit", the watching half also looks each second for QEMU's own end, with the two lines by which it already leaves before that wait.
    - Once this start's file of QEMU's errors has been there for 15 looks and no number file came, that file alone tells whether QEMU has ended. It is removed before each start, and a look after the removal says whether it is gone (`said_new`).
    - Before the half goes by that file alone, it checks that this folder keeps an open file from others. It tries `run\process`, which the start itself holds open (`unheld`).
    - The watching half holds `run\watching` open for as long as it lasts (`hold`). It does so only if no old `run\watching` and no old `run\status` stayed, and if this folder keeps an open file from others.
    - The other half tries to open that file directly before QEMU's line. If it can, the watching half has gone. Then it starts no QEMU, and writes the status 0 itself (`left`).
    - Where the watching half holds its file and no file of QEMU's errors came in 30 looks, it leaves (`unbegun`).
    - If an earlier start's `run\asked` stays, this start's word has the name `run\asked-2`, and the end goes by that name.
  - `src/launcher.rs`: host tests alone. Six tests hold the new text, three of them new, with 36 more planted copies that they must catch.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-23 and 2026-12-24.
- **Applicable specifications:** none. What `cmd.exe` and Windows do with these lines is shown by CI's Windows job and by two control rounds, and not taken from a document.
- **Architecture decision:** none. Lane C2's plans 2 and 3 (`t415-t416-plan-2.md`, `d615e5cf…`; `t415-t416-plan-3.md`, `2b5ed411…`) and its paper on the held file (`t415-hold-page-2.md`, `f885a1d4…`), accepted by the Founder session under owner items 440 and 615. `said_new` and `unheld` are the Chief Security Architect's points 1 and 2 (`e8b62f94…`). So are the held file, as one of two ways that it named, and two conditions on it (`07b0f5e3…`).
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it. Two AI sessions read the change of `start.cmd`: the coordinating session and the Chief Security Architect.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:**
  - On the development Mac, Rust 1.100.1 (main log `e940505c…`), on this item's own commit before the records: all 160 tests of the crate pass, three more than before it, and 1,421 of xtask's. Clippy finds nothing. With TASKS item 416 on top, rustfmt has nothing to change, and Clippy for `x86_64-pc-windows-msvc` finds nothing in this crate. Two faults planted in `start.cmd`, each a line or a name changed, were caught by xtask's test that was named before the run. `start.cmd` does not run on a Mac, so this holds its text alone.
  - On Windows Server 2025, the first control round (run 51552663409, on a branch that is never merged) had the first form, without the held file. The figures are in the narrative.
  - On Windows Server 2025, the second control round (run 51583750057, on a branch that is never merged, 2026-12-24), with the final form:
    - On this item's start file without the held file, a QEMU started after the answer Y, and nobody watched it (F). With the held file none did, in six starts of six (S5). S1 to S4, S6 and S7 were as they must be.
    - Fifteen controls (H1 to H15), each one change of the start file away from the start that it stands beside, were red. Every red line of theirs had been written down before the run, and none of those was missing.
    - Seven starts with something unusual in the way (G1 to G7), such as an old file, a folder in a file's place or a late half, went as written down before.
  - CI's own package job runs it for the first time in this item's pull request, with the starts S3 to S7 of `package-ctrl-c`.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**What was wrong.** All three edges are for a start without a window, and all three were found by reading.
- **Ctrl+C in the 15 seconds after "quit".** QEMU ends, but no status comes, since the other half stands at Windows' question. So the wait ran out, and the start said that QEMU did not quit. That was not true.
- **Ctrl+C before the watching half had seen QEMU's number file.** It then never learned that QEMU had ended. The start went on for more than two minutes and ended with the same untrue row.
- **Ctrl+C before QEMU's own line.** The half that is to run QEMU goes on once the other one has gone, whatever the answer was. So a QEMU started then, and nobody watched it.

**The third edge, as the first round showed it after the answer N.** The starts had two planted changes: a short wait for the record, and about 5 s before QEMU's line. In each, a QEMU began after the watching half had gone. One was still running 49.9 s after the start began, and the other 88.4 s, when their consoles were closed. After the answer Y the watching half goes at once. Y is the answer that the start file's own rows recommend. The second round showed the edge after Y too, on this item's start file without the held file and with a wait planted before QEMU's line: a QEMU began with nobody watching it, and it was still running 30 s after the answer, when its console was closed. By reading, the start file before this item does the same after Y.

**A first mend was not enough.** It asked whether the watching half had left its word, `run\asked`. In two starts of the same round it kept QEMU from starting after N. After Y there is no such word. So it did nothing for the answer that the rows recommend, and it did not land. The held file goes by the watching half itself, and not by what it wrote.

**Why a held file may decide.** Windows keeps an open file from others, and it lets go of it when the half ends, however it ends. In four cases the start behaves as before, and QEMU starts: the file isn't there yet, an old one stayed, something stands in its place, or the folder doesn't keep an open file from others. The second round had each of the first three once, and QEMU started (G1, G2 and G3). For the fourth, the start file was only made to think so (H3 and G5).

**One line isn't shown to be needed.** The half that leaves QEMU out writes the status 0 itself. Without that line the start ended in the same way (O1). It stays, since it says in words what the end is to go by. With another status there the start says that QEMU stopped with an error (H12).

**Why the file of QEMU's errors may decide.** Windows keeps it from others while QEMU runs. The half takes "it can be opened" for "QEMU has ended" only if three things hold: the file is of this start, it has been there for 15 looks, and the folder does keep an open file from others. If one of them doesn't hold, the half stays, and the start behaves as before.

**What was measured in the first round,** once each, on one machine:

| Ctrl+C came | The start ended |
|---|---|
| just after "quit" (S3) | 1.2 s after the first N, with status 1 and the rows of a quiet ending |
| where the number file was never seen (S4) | 1.1 s after the first N, with status 130 |
| 0.3 s and 0.6 s after the start file's own row about Ctrl+C, in the real file | 13.6 s after the first N, both with status 130. By reading, it was more than two minutes before this item |

The controls for the first two edges, W2, W3 and W7, were each red by the words that had been written down before. W2 had six more red lines, all on its list, and waited 30 s in place of 10.

**What was measured in the second round,** on another machine, with the final form:

| Ctrl+C came | The start ended |
|---|---|
| just after "quit" (S3) | 1.3 s after the first N, with status 1 and the rows of a quiet ending |
| where the number file was never seen (S4) | 1.2 s after the first N, with status 130 |
| in a planted wait before QEMU's line, answered with Y (S5, six times) | 1.1 s after the first Y, with status 255, which Windows chose. No QEMU started |
| in the same wait, answered with N, with 10 looks in place of 30 (S6) | 8.6 s after the first N, with status 130. No QEMU started |
| after such a wait, while the system started (S7) | 1.2 s after the first N, with status 130. QEMU had started after the wait |

About 1 s of each time is the command's own, since it gives its second answer about 1 s after its first one.

**The command's own look at `run\watching` can't get in the watching half's way.** The file isn't there until that half makes it, and from then on it is kept from everybody else.

**No row changed.** The row for a start that had written no record is TASKS item 428's. A mark for "Stopped." was asked for with this item, and none is needed. In the wait after "quit" the start was already ending by itself, and what it then says is true.

**Limits:**
- **After Ctrl+C before QEMU's line and the answer N, the start still ends late.** The watching half first makes its 30 looks, and then Windows asks once more. With 10 looks the end came 8.6 s after the first N, and it took three answers. For 30 looks that makes about 29 s after such an early Ctrl+C, and less after a later one. This is an estimate, and nobody has measured it. The looks are counted from the watching half's beginning, and not from Ctrl+C, and they stand still while Windows' question is open.
- **Ctrl+C in the short moment before the watching half has opened its file, and then Y:** a QEMU can still start that nobody watches.
- **The same where that file can't be made** although nothing stands in its place.
- **If another program, such as a scanner, has `run\watching` open at the moment of the look,** QEMU starts as before. S5 was green six times on one machine. That doesn't show that the file is always free in time once the watching half has gone, or that Windows never asks between the look and QEMU's start.
- **On a computer where the other half needs longer than the 30 looks,** the start says "Stopped." and ends with 130 although nobody stopped it. In the second round's starts without a planted wait, QEMU's file of errors came 0.7 or 0.8 s after the start began, by looks 100 ms apart. The 30 looks last about 30 s.
- **Of the count of the looks,** the line that sets it to nothing, and two of its conditions, are held by a host test alone. S4 had a QEMU for longer than 30 looks and its watching half stayed, so the count does stand still beside a QEMU.
- An old `run\status` or `run\quiet` that can't be removed still misleads a start in its own ways.
- In the instant after the start file itself has ended a QEMU by its number, a Ctrl+C can still bring the untrue row.
- That Windows keeps an open file from others was shown on a local disk. A folder that really doesn't was not tried. By reading, the start behaves as before there.
- S3 to S7 run on copies of the start file with planted changes, which make the moment certain.
- Windows' question can come with a sentence of its own in its place. That is in the entry of TASKS item 416.
- It ran on a server Windows, as an administrator, in a console that a program held. No person has tried it in a window of their own.
