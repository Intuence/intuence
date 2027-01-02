# TASKS item 460: the package's test says beside every start how late the computer was

- **Files:** new is `src/package_test/this_computer.rs`; `src/package_test.rs`: where a start begins, ends and is refused, and one test
- **Authoring agent or contributor:** a Claude Code session (Claude Opus 5.6), 2027-01-01 and 2027-01-02
- **Applicable specifications:** none
- **Architecture decision:** the Founder session's, 2026-12-26 (owner items 440 and 615): the computer is measured, and nothing is judged by
  it
- **Source dependencies:** Rust's standard library alone. No `unsafe`, no other program, no third-party crate
- **Toolchain requirements:** unchanged
- **Code review:** No person has reviewed this change
- **Licensing status:** unchanged
- **Test evidence:** on the development Mac, 2027-01-02, 02:58Z to 03:09Z: the formatter and Clippy named nothing, and none of xtask's 1,719
  tests was red, the eleven new ones among them. Nine planted faults were each caught by exactly the tests named beforehand (Narrative). `cargo
  xtask package-test` passed in 524 seconds with QEMU 11.2.0, with a line for each of its 55 starts
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**Why.** The package's test refuses a start in which the kernel could not measure something, unless the record shows by another sign that the
computer was slow. Three such starts were refused on GitHub's computers by 2027-01-01. Their logs say what the kernel saw, and nothing of the
computer. So nobody could tell which of the two was the reason.

**What it does.** A small thread runs beside each start. It sleeps for 10 ms, notes when it woke, and sleeps again. At the start's end one line
says how often it woke, how late it was in the median and at most, how often by more than 10, 50 and 100 ms, and its longest stretch without
waking, with its time. A start of 10 seconds or more is told of in tenths too: for how much of each one the thread was late. One of the refused
starts was slow through a whole window of half a second, and the longest single stall can't show that. The line names the number of processors
as well.

**Nothing is judged by it.** The line goes to the output alone. No rule of the test gets it, nothing more is let through, and no start is done
again. Whether such a lateness may ever count as a sign is the owner's decision (owner item 622).

**It isn't in the path of a start.** Nobody waits for the thread: it is told to stop, and ends at its next waking. Its notes are asked for over
a second at most. A thread that couldn't be started, one that ended early and notes that nobody could take are each a sentence in the line, and
the start is judged as without it.

**Every start has its line, also one that nobody thought of.** The line comes when the value that stands for the start goes away, and Rust sees
to that on every way out of a function. A refused start says it earlier, behind its record and under a heading of its own.

**The tests and their planted faults.** Seven of the eleven tests feed the figures with made-up wakings. No test goes by how late a real thread
was, since the computers that run them are slow at times. Two have a thread whose sleeps the test itself ends, one by one. The test of a refused
start has a thread with real sleeps, and asks only that the line is there, in its place. The last one has no thread.

| Planted fault | Caught by |
|---|---|
| Only a start that has ended says how late the computer was | the test of a refused start |
| A thread that ended early is told of only where it never woke | the test of a thread that ends by itself |
| A stretch that lasts to the end is left out | the test of such a stretch |
| A stall counts for every waking that it missed | the four tests that have a stall and ask how often |
| "More than" counts the bound too | the test of the bounds |
| A clock that goes back makes a large lateness | the test of such a clock |
| The thread goes on behind the start's end | the test of a stopped thread |
| A second line comes | the same |
| A tenth counts the sleep that the thread wanted | the test of the tenths |

Two tests have no fault of their own: that the line has no word by which a log is searched for a slow computer, and that a watch without
figures says why.

**In the real run** the log has one line for every start: 55 for 55. 51 starts say that they begin, and the other four were counted by reading the
source. The largest lateness of all was 16.2 ms. In six starts one waking came more than 10 ms late, in the other 49 none, and nowhere one more than
50 ms.

**How to read the line.** A sleep of 10 ms took about 12.5 ms on this Mac in every start, with nothing wrong. So the median says 2.4 or 2.5 ms
there, and each tenth of a good start 16 to 19 %. That is the ground, and not a slow computer. What counts is a tenth far above the others of the
same start, and the counts over 10, 50 and 100 ms. The line takes nothing off for the ground, since that would hide a computer that is slow all
along. The median stands beside it, so whoever reads it has both. Linux and Windows can have another ground, which the first runs on GitHub's
computers will show.

**Limits, by name.**

- **The line can't say whose fault a lateness was.** A system in the machine that keeps every processor busy makes the thread late too.
- **A clock that jumps ahead** looks like a computer that stood still.
- **No real refused start has shown its line yet.** A made-up one has, in a test.
- **The record has no time of the computer's,** so the line's times can be laid beside it only roughly.
- **Windows and Linux:** nothing of this has run there yet.
- **No slow stretch has been seen in a real start.** That the tenths show one rests on the test with made-up wakings.
- **Where the start file refuses at once,** the test has a few runs that it doesn't treat as a start of its own: a second start beside the first,
  a firmware code of another length, a full screen, and an old QEMU under KVM. They have no line. Nor has `package-ctrl-c`, a command of its own.
