# alpha-qa

QA's driver for the alpha's package (TASKS items 258 and 302). It starts a package that is
already built as a tester starts it, with the package's own `start.sh`, and writes each test of
[`docs/engineering/QA.md`](../../docs/engineering/QA.md) as passed, FAILED, not run, or for a
person, with what it saw.

It is a host tool, never part of Intuence Operating System. It is std only: no third-party crate
and no first-party one. It builds nothing, and `cargo xtask` never runs it: its `package-test` borrows
the search for what was typed, and nothing else. It runs on macOS and on Linux. Elsewhere it compiles,
says so, and exits non-zero.

## What it does

- It unpacks the ZIP file with the system's own tool (`ditto` on macOS, `unzip` on Linux), and
  names files by SHA-256 from the system's own tool (`shasum` or `sha256sum`).
- It starts `start.sh` with a stand-in for `qemu-system-x86_64` first in `PATH`. The stand-in is
  this program under QEMU's name. It records QEMU's command line and process number. It replaces
  `-monitor none` with a monitor on a Unix socket in the tool's own temporary folder. It makes at
  most one change the test asks for, and then it becomes the real QEMU, which keeps its process
  number.
- It reads the machine's screen four times a second through that monitor (`screendump`), once a
  second on a screen larger than the start file's 1280 by 800, which shows no page, and
  reads it into letters with the font's glyphs in
  [`tests/fixtures/letters.txt`](tests/fixtures/letters.txt). It compares the two pages with
  [`docs/design/ALPHA_SCREENS.md`](../../docs/design/ALPHA_SCREENS.md) letter by letter. Only the
  numbers and the words the page gives as cases may differ. The first row of both pages must be the
  one of the package's own version, which the tool reads in the package's `MANIFEST.txt` (TASKS
  item 403): the page's own for the alpha it shows, that row with a 2 in place of the 1 for Alpha 2
  (TASKS item 425), or the row of a build that is not an alpha. The page's own table gives the last
  two rows as well. The tool knows each by its words, wherever it stands there, and refuses a page
  where Alpha 2's differs by one letter from the tool's. For any other alpha, or a release, no
  first row is right until somebody gives that build one. The results name the version and the row
  expected.
- It reads `intuence-log.txt`, and holds the pages against it.
- **A record that an older start left counts as none** (TASKS item 474). A start that is refused
  before any machine runs leaves the older one's record in the folder. The tool goes by the date: a
  record counts where it is dated at or after the moment at which the start began. That is right
  even where a file system's dates are coarse, since that moment is itself the date of a file in
  the same folder, and `now_by_files` waits until an older record is dated earlier. For an older one the
  results have a line with both times, and no `record-<start>.txt` is kept. Four rows that a record
  without a line would satisfy ask for more since then. E9 needs the record's last line. "E2, no
  check failed for it" needs a verdict that reads, and so does "D4, nothing to test" with a screens'
  page of Alpha 1's day. D9 on a screen without pages is "not run" only where a screen of QEMU's
  was read.
- **It says for each start how long its end took,** in a note that no row judges and that has no limit
  (TASKS items 473 and 474): from the start file's last line until `run/process` was gone, and until
  the tool saw the end. Both are read from the files' dates at once, since no copy keeps them. The
  tool looks at a running start four times a second, so the second time can be up to 250 ms too long.
  Where one of them can't be measured, the note says why.
- **A picture of the screen that could not be taken** is told of once it is known what followed
  (TASKS item 474): a later one could be taken, or none could until the start ended. QEMU's monitor
  can go some milliseconds before QEMU does, so the second is usual at the end of a start. The words
  name no cause, and every row judges what it judged before.
- **A check that had nothing to test is no pass** (TASKS item 430). The tool has its own list of
  those that may, [`src/empty.rs`](src/empty.rs): one for good, and two for a time, "i8042" and
  "keyboard". No package for testers may have those two, and since TASKS item 444 none whose machine
  has the keyboard's controller. **The words that `start.sh` gave QEMU say which it is,** in each
  start: the machine makes the controller itself, or `i8042=off` leaves it out and a device may bring
  one. Where the words don't say it, or say it twice, "D4, nothing to test" fails and says so. Two
  more were on the list until TASKS item 275 gave the package its first program's file, and either of
  those with nothing to test is a fault since then. The list is
  written from the change's plan, the package's machine and the screens' page, and never copied
  from the kernel's list or from xtask's, so that a wrong name on one of them shows. In every start
  whose pages are read, "D4, nothing to test" holds the record against it: exactly the list's
  checks, each with its reason, and none counted as passed. The same checks must stand on the two
  pages, as a dash on page 1 and in a row of the last page, or have given way there as the screens'
  page allows. A record without any such list is refused, unless the screens' page that the tool
  was given has no word for one either, as Alpha 1's.
  Under KVM the tool can't know whether the computer's processor has the guard that the one lasting
  name is for, so there it takes the record's word on that name. **On a machine that lacks a part**
  (E1, E2, and the timer's starts) other checks may have nothing to test as well. Then each has one
  of the two reasons that the screens' page has for it, the verdict says "degraded", and the last
  page names them in capitals. A check of the list with any other reason than the list's own counts
  as one of these too.
- A last page counts once it stands still: two readings in a row the same, or one taken after
  the record has its last line, which the kernel writes only once it has drawn that page. QEMU's
  picture can be taken while a page is being drawn, with rows half there.
- It times page 1, the marks, the picture and the last page. The picture is timed as the
  longest it stood unchanged, from its first reading to the first that differed: before it, the
  screen can stand in one colour for a time while the test program holds the display. C2 lists
  each screen between page 1 and the last page, with the record's last line at the time.
- A start whose last page must be read is made as `sh start.sh` makes it, in a window, with
  the stand-in keeping QEMU's window off the screen (`-display none`). A headless start ends
  within a second of its last page; this one stays on it until the tool ends it through the
  monitor. When none of a headless start's readings falls on its last page, D2 to D5 are "not
  run" for it, not failed. Wherever a result gives the last page's time, a start whose record
  has its last line but whose last page no reading fell on says that its time was not measured,
  and only a start whose record never finished says that its last page never came (TASKS item
  375).
- **It never fills the screen.** Whenever the start file asks QEMU for `full-screen=on`, the
  stand-in gives QEMU `-display none` instead, whatever its group asked for. The `fullscreen`
  group runs the start file in a terminal of its own, made by the system's `script`, and
  types its answers and Control+C there, as a person does. It never sends a signal to the
  group that `script` makes. One test sends SIGINT to start.sh's own process alone (C4's one
  exception, below). A QEMU left there is asked to quit through its own monitor.
- **The timer group holds QEMU back** as a busy computer does. It sends STOP and then CONT,
  again and again, to the start's own process group, which QEMU is in (C4). It begins from
  QEMU's first moment, from the kernel's first line, or once the kernel has measured its
  timer's rate. As report 5's driver did, it lets QEMU go once the record has the timer's
  verdict ("interrupts at 100 Hz" or "timer is wrong"), or 60 s after the start began.
  Whatever happens, it sends CONT at the end, before the start is ended. It
  does not use the monitor's `stop`: that halts QEMU's processor clock but not its real-time
  clock, which no computer does, and the kernel's clock check then fails. Each wait counts
  from its own signal, as report 5's driver did, so the cycle drifts a little: one kept
  exactly to the clock lines up with the kernel's 50 ms measuring window and spoils every
  one. Its moment counts only a record written since the start began, never the start
  before's. Every start reads "since" by the clock that dates the record, which is not the
  computer's own precise clock: it writes a file of its own in the start's folder for a moment,
  and takes that file's date (TASKS item 352). If the start before's record is dated at or after
  it, it writes the file again until it is dated later, and after 3 s it does not start, with
  both times in its error. A limit: if the computer's clock steps back between that moment and
  the record's writing, the record is dated before it and does not count as this start's. Since
  TASKS item 474 that holds for the whole record, and not only while the start runs: each row
  that asks its record for something then fails, and the line on the older record gives both times.

## What it never does

- **C1.** The stand-in never runs itself. The real QEMU's path is resolved before the stand-in
  goes into `PATH`. A path that is the stand-in, by its canonical path or by device and inode, is
  refused.
- **C2.** It changes no setting of the computer: not its network, sleep, display, firewall or
  privacy settings. B7 takes the network away from the start's own processes only, with
  `sandbox-exec`. Nothing is woken, unlocked, clicked or photographed, and F4 is never run.
- **C3.** D7 reads only QEMU's window, found by the process number that the stand-in recorded.
  Only its width and height in points, the main display's size, whether macOS shows it on the
  screen, and whether QEMU is the program in front leave `osascript`. No window's name is read, and
  no other program's name or number comes out. If the screen is locked, asleep or not on the
  console, D7 is "not run". A window that macOS doesn't show, as on another desktop, is judged by the
  same bounds, and the row says "Shown" or "Hidden". macOS is asked twice, the second time some
  seconds later, and the first answer with a size counts.
- **C4.** It signals only the process groups that it started itself. It never kills or looks
  for a process by its name, so another QEMU on the computer is never touched. That includes a
  start that an earlier run left running (see [A run cut short](#a-run-cut-short)): it is ended
  only while it can be shown to be the group that run started.

  One exception: the test "then SIGINT to start.sh alone" sends SIGINT to one process, start.sh's
  own. It is found only as the one child of this tool's own `script` whose command line is the
  one the tool gave, which `run/process` names and whose child is the noted QEMU, and it is
  checked again just before the signal. No other signal goes to a single process. It is SIGINT
  alone, and `kill` sends it only to a process of the same user. Between that last check and the
  signal, the process could end and its number pass to another of this user's processes: the
  checks make that very unlikely, not impossible ([`src/start_file.rs`](src/start_file.rs)).
- **C5.** A plant's anchor must stand exactly once in its file, or the plant is refused by its
  name. Plants go only into a `git archive` copy outside every worktree, from a clean tree. The
  copy's own repository, which `cargo xtask package` needs, holds nothing of the person's (see
  [The plants](#the-plants)).
- **C6.** The fixtures hold no value of the computer they were made on. The person's own values
  (user name, home folder, computer names, network addresses, serial number) are read into
  memory to be looked for, and a result names only the kind of value found, never the value.
  They are not looked for inside the project's own public address, which the package's source
  of `START-HERE.txt` gives (`developer-tools/alpha-package/src/START-HERE.txt`, read from the
  folder the tool runs in): a user name can stand in the name of a GitHub organisation.
- **C7.** Results go to `--out`, which must be outside every worktree. Beside each start's
  terminal words, `terminal-<start>.txt`, it keeps that start's own record, `record-<start>.txt`.
  Neither `results.txt` nor the pictures and records it keeps are ever committed.
- It opens no network port and uses no network. It writes nothing outside `--out`,
  `--into` and the system's temporary folder, where its own folders begin with `alpha-qa-` and
  are deleted. A run cut short leaves its start's folder to the next run with the same `--out`
  (see [A run cut short](#a-run-cut-short)).

## Running it

```bash
cargo build --release -p alpha-qa
```

```bash
target/release/alpha-qa run --package <file>.zip --out <folder outside the repository> start window
```

Build it optimised: unoptimised, a reading of the screen takes longer than the quarter of a
second between readings. Each result of C1 says how often the screen was read at least. In a package
from before TASKS item 444 a headless start's last page stands less than a second and can fall
between two readings. Then D2 to D5 are "not run" for that start. In a newer one such a start has no
last page at all ("A package that goes on into the typing program", below).

**Page 1's marks are asked for in every start that came to the end of its checks** (D4), with a
window or without, by page 1 and the record alone. Page 1 stands for a second with its last marks
(TASKS item 426), so a mark that no reading had is a failure. One row at the run's end speaks for
all starts ([`src/each_start.rs`](src/each_start.rs)): it fails if one start lacks a mark, and names
each start that wasn't asked, with the reason. A start is "not run" there if page 1 didn't read, if
two readings lay a second apart, or if the package is from before that item.

**Page 1 is drawn once more behind the picture** since TASKS item 444, until the typing program
draws. A reading in the middle of that has a part of the page. So what is asked of page 1 is asked of
the last reading before the picture, which the record's own line on the picture tells apart.

Run it from the repository's root. It reads `docs/design/ALPHA_SCREENS.md` there when it runs,
or the file `--screens` gives. **A package from another commit than this tool's needs
`--screens` with its own commit's document.** Otherwise page 1 is held against another version's
words, and D1 fails though nothing is wrong. Nothing compiles the document in: the merge rule
(TASKS item 229) keeps documents out of programs, since a change to a document alone runs only
`check`. This crate's tests read the document too, and `check` runs them.

`alpha-qa help` gives every option, and `alpha-qa list` every group, its tests and the plants.
A real run belongs inside `cargo xtask exclusive`, with each step given a time limit.

### A run cut short

Each start runs in a process group of its own, so a run that is stopped or killed leaves its
start running. A start in a window stays on its last page, with QEMU, until something ends it.
An error while a start is watched ends the whole run, but first it ends that start: QEMU is
asked to quit through its monitor, the start's group is ended, and the error says whether it
was. So each start's group is noted in the results' folder, in `noted-groups`, as soon as it
starts. The note has when the group's first process began, and QEMU's process and
when it began, by `ps`. The note is removed once the start is done and its group is gone.

The next run with the same `--out`, before anything else, ends each noted group that is still
running and still the one that run started, and its first lines say so. A noted group is ended
only while its first process, or its QEMU, is still in it, each known by its number and the
second it began. A group's number goes to no other group while one process of it lives, but
once the group is gone its number can. A group that cannot be shown to be the tool's is left
alone, and the line says so.

The note also names the start's temporary folder (`alpha-qa-<process>-start-<n>`, which holds
the stand-in and QEMU's monitor socket), by its path and its device and inode numbers. Once the
group is gone, at the start's own end or at the next run, the folder is removed before the note.
It is removed only while it is still the folder the tool made: named so, in the system's
temporary folder (both resolved), a folder and not a link, with the noted device and inode
numbers, and the user's own. Anything else is left alone, and the line says why. A group that
stays noted keeps its folder. Not covered: a run cut short in the moment between making the
folder and noting the start, and two smaller folders that no note names, B4's
`alpha-qa-<process>-id-<n>` (the made-up `id`) and the faults group's `alpha-qa-<process>-plant-git-<n>`
(an empty Git template).

A start in a terminal of its own (`fullscreen`) is noted too, but its group is that of
`script`. QEMU runs in a group that `script` makes, which this tool never signals. Ending the
noted group ends `script`, and whether QEMU then ends with the terminal `script` made for it is
not this tool's to make sure of. So once a noted group is gone, the next run looks for the noted
QEMU in any group, by its number and the second it began, for up to 5 s after ending the group
(a process that has ended, which `ps` lists as `Z` until its parent reads how it ended, does not
count). While QEMU is still running, the note stays, with the start's folder and the monitor
socket in it, and the line says so at each next run: nothing more is ended.

### Control+C

Everything the tool starts inherits how it was started. A program started with Control+C's
signal (SIGINT) ignored, as a script's background job (started with `&`) is, passes that on, and
the start file's shell cannot then catch Control+C at all: a start made so never stops on it.

So once in each run, before the first start, the tool checks. It starts a shell of its own as
it starts every start, in a process group of its own, and that shell sends itself SIGINT:
`trap "exit 7" INT; kill -INT $$; exit 0`. It reads nothing of the package. The results'
heading then says one of these:

- `Control+C: reaches the starts this tool makes`: the shell's trap ran. Every test is judged
  as it comes, so a start file whose own trap is broken is FAILED.
- `Control+C: ignored in this run, ...`: the trap could not be set. The tests whose result rests
  on what Control+C does are "not run", with the reason, and a start that always gives
  Control+C is not made. Start the tool in the foreground of a terminal to run them.
- `Control+C: could not be checked (...)`: the shell did not answer 7 or 0. Every test is judged
  as it comes.

Which tests rest on Control+C is one list, `CONTROL_C_TESTS` in [`src/groups.rs`](src/groups.rs):
the tests whose result rests on how their start answers Control+C's signal, typed in its
terminal, sent to its group, or sent to start.sh's own process alone. They are:

- "full screen, Control+C before Enter";
- "full screen, Enter, then Control+C on page 1";
- "full screen, Enter, to the last page, then Control+C";
- "full screen, Enter, to the last page, then SIGINT to start.sh alone";
- "F2, Control+C";
- "E11".

A test of the list is "not run" only when the check says Control+C is ignored and its start was
given Control+C. "Not run" changes only the result: E11's start is given Control+C's signal and
ended as in any run. The two E3 tests, whose result reads only the record from before Control+C,
are always judged. So are E5's (TASKS item 476): each of its starts without a window has to end by
itself, and one that is still running at its limit is FAILED, whatever ends it then. The check does not go through `script`, which the full-screen tests start under: on the Mac it has
passed the disposition on unchanged.

At the last page, Control+C typed in the terminal reaches start.sh and QEMU together, and QEMU
ends on it by its own handling. So "to the last page, then Control+C" shows QEMU's ending on
Control+C and the result line, not start.sh's own trap, which leaves no mark at the last page:
a start.sh that ignores Control+C passes it too (TASKS item 340).

"to the last page, then SIGINT to start.sh alone" is the test of that trap. Once the last page
has been watched for 3 s, it sends SIGINT to start.sh's own process alone (C4's one exception).
That stands in for a Control+C that QEMU does not act on, which is not what a person's keypress
sends. It passes only if start.sh then ended QEMU itself and gave the result: the start ended by
itself, with status 0, the terminal gave the result, and nothing runs on. A start.sh that
ignores the signal does not end, and the tool ends its group after 20 s: FAILED. QEMU's last
line of error output that is not empty, the one that says how it ended, is quoted in the result
and not judged: the same line comes when start.sh ends QEMU only after the tool has ended its
group. If start.sh's own process cannot
be found for sure, no signal is sent, and the test is "not run", with the check that failed and
what was seen. Where that check reads what the start file does (its word in `run/process`, or
QEMU not being its child), the words say the cause may also be a change in the start file.
A `kill` that refuses the signal (a status other than 0) sent nothing, and the test is "not run"
in the same way. A `kill` that cannot be started, or does not end within 5 s, leaves it unknown
whether the signal went: the run then ends with that error, as for any other error of the tool's
own while it watches a start, and the test is neither "not run" nor judged.

### Each start's status

`start.sh` ends with 0 only if there is a whole result, and it asks for no report and no new
start. It ends with 130 exactly where it says "Stopped." and there is no result, and with 1 for
everything else (TASKS item 428). The tool holds every start that it makes against that rule, in
every group ([`src/status.rs`](src/status.rs)):

- **What a start came to** is worked out from its record and its terminal alone. Only then is its
  status looked at. A result counts only if the kernel wrote it before the checks' last line.
- **A result that asks for nothing** is held against the record too: a verdict that reads,
  nothing not measured, not checked or not run, no part that did not work, the mark "expected
  here" for each check that failed, and one line with its reason for each that had nothing to
  test, which this tool's own list must have. The result's numbers must be the verdict's. If the
  record or the terminal says something else, no status is right, and the start is FAILED.
- **"Stopped." and 130 belong together.** The start file says it where somebody told it to stop:
  Control and C, Control and \, any answer but Enter at a full screen's question, or the signals
  HUP and TERM. If it says so and nobody told it, or beside a result, no status is right. If this
  tool told it to stop before a result, and it doesn't say so, no status is right either.
- **Three places say which results are good:** the kernel, the start files and this tool. A test
  fails if one of them changes alone.
- **Each start has a note** in the results, with its status beside the rule. **At the run's end**
  each case that a start came to has a row, whose name begins with "S". It is FAILED if one
  start's status is wrong, and names that start. A note names the cases that no start came to:
  nothing is shown for those.
- **A start that this tool had to end** has no status of its own. It is "not run", which is no
  pass. So a start that has not ended at its limit is first ended as closing its window does.

### A package that goes on into the typing program

From TASKS item 444 on a start with a window goes on into a program that a person types into
([`src/program_lines.rs`](src/program_lines.rs)):

- **The checks end with another line** there. The tool takes the one that the package's own
  `start.sh` looks for. A start file with neither of the two, or with both, ends the run. A record
  with the other one fails its start.
- **Behind that line only the program's own lines can stand,** whole, in their order and once. Any
  other line is a stop of the kernel's. The tool's list is its own, so a changed word is told.
- **How the program ended counts for the status,** and its row has to stand in the terminal, with
  none of the others. Where it did not start, where a fault ended it, where its memory isn't shown
  to be free again, where the record lost lines at its end, or where the window was gone before it
  began, the status is 1.
- **The last page comes only behind the program.** Until the program draws, page 1 is back on the
  screen. So where nothing else is typed, the tool waits until the program's page has stood for a
  second, and presses Esc once. The last page that comes then is read as in every other start. If the
  program doesn't come, no key goes out.
- **A start without a window has no last page.** The start file ends it at the checks' last line, and
  the program has begun by then, at the most. In place of D2 to D5 it is asked three things: page 1
  stood with its six rows until the picture, page 1 had all its marks, and no reading had the last
  page on it. Each of them can fail. A start of which no reading was taken fails too. Every start
  without a window is asked, in two rows at the run's end and the one on the marks.
- **K22: behind its end the record must say that all its memory is free again.** The tool waits up
  to 180 s for that line, longer than a tester has to.
- **A record that says that lines of it were lost shows nothing,** wherever it says so. That start
  fails, and nothing after it in the same group passes.

**What no test of the tool's own shows:** that a real program, page and record come in that order and
in that time. Only a start of a package does.

### The files that QEMU is given, and what a start prints

- **H2: every file that the start file gives QEMU lies in the package's own folder**
  (TASKS item 390). The tool keeps no list of the options that take a file. It parts each argument
  at `,`, `=`, `:` and `"`. H2 is FAILED if a part begins with `/` or `~`, goes through `..`, or
  leads out of the folder by a link, or if an argument has `host=` in it. The result names the
  option and the file's name, never its folder and never an address. Alpha 1's file fails H2: it
  gives QEMU the firmware from QEMU's own folder.
- **What QEMU itself has open** while page 1 is up stands in a note, and is not judged yet. The
  note counts the files by place, from `lsof`, and names only those that lie in none of the places
  it knows, without their folders. If one of the person's own values is in such a name, no name is
  written.
- **H4: a start prints printable ASCII and line ends, and nothing else**
  ([`src/printed.rs`](src/printed.rs)). It is one row at the run's end, for every start of every
  group. A CR counts as a line's end only right before the LF. A start that printed nothing fails
  too. The result gives the first other byte's place and number, never the byte itself. In a
  terminal of its own, a Mac prints `^D` and two backspaces where a test ends the input. Those two
  alone are allowed, and in that test alone.

### Starts in which the tool types

J10 asks whether anything that somebody types is left behind once the program is gone. The tool
types a word through QEMU's own control line, leaves the program, and searches every file that the
start wrote ([`src/typed_start.rs`](src/typed_start.rs)):

- **The first key waits for the program.** Its own line must be in the record, after the checks'
  last one, and its page must have stood unchanged for one second. Then the tool reads the
  package's folder, and only then the first key goes out.
- **The picture of the page comes right before the way out,** with no key in between. It counts
  only if it's the same, byte for byte, as a kept picture that somebody has read.
- **The second look comes once QEMU and `start.sh` have both ended.** What stood in a file before
  the first key, byte for byte, is named and not searched. The record and the terminal are always
  searched.
- **A step that isn't reached makes the row "not run",** with the reason. What was typed by then is
  searched all the same, and a find is a failure.
- **A word is never typed twice in one run.** A word with a part in the package, or in the record of
  an earlier start, isn't typed at all.
- **J10 passes as a whole only with a row for each of the five ways out,** and only if each of them
  has passed. Three of the ways out need a package built for them.
- **The program's pages, the words and the keys are in no result.** The key log and the pages are
  kept beside the package's folder, for whoever ran the test.

J9 presses Esc twice, right after each other. The second one must not end the program. The tool can
time its own keys, but the program doesn't tell whether the second key arrived. So J9 is never a
pass by this tool alone ([`src/typed_twin.rs`](src/typed_twin.rs)).

**How the keys go out.** QEMU's `sendkey` puts a key into a queue, and answers at once. So the tool
names the time for which each key is held, and waits after it until the queue is empty by QEMU's own
rule. While `sendkey` holds a key, no other one gets through. A key that has to stay down while
others come goes out on QEMU's second control line instead, on a socket beside the first one
([`src/events.rs`](src/events.rs)). Only a start that needs that line has it. The tool lets such a
key go before it asks QEMU to quit, however far the start came.

J22 (c) needs that: Esc has to end the program though Control or the left Alt key is stuck down. The
steps and the judgement are there ([`src/typed_held.rs`](src/typed_held.rs)), and no group runs them
yet. It passes only if the test twin showed the same.

**A key that is held repeats, and QEMU repeats none.** So for J5, J9 and J26 (d) the tool presses it
again itself on the second line: once, half a second later twenty times more, 33 ms apart, and then
one release ([`src/typed_repeats.rs`](src/typed_repeats.rs)). Only the test twin can show that the
kernel took the later presses for repeats. New presses in their place are a failure, and one press
alone is "not run". No group runs these steps yet either.

**The other steps of J5, J9 and J26 (d)** press keys and let them go ([`src/typed_rows.rs`](src/typed_rows.rs)).
The tool knows a page by its pixels alone. So a page that has to come back is compared with the one
that stood before: Backspace has to bring back the page without the letter. It reads no words of the
program. Where the status line has to come, the row is for a person, and it names the pictures. In
the starts of J26 (d) most keys must change nothing on the page, so the test twin has to show each
one too. The start on a full page types 4,096 letters. That takes about three and a half minutes for
the keys alone, so its start needs a longer time limit than the others. No group runs these steps yet
either.

## The groups

| Group | Tests |
|---|---|
| `file` | A1 (against the `.lines.txt` file beside the package, if there is one), A3, A5 |
| `start` | One headless start: B1 and B4 without a window, E8, E9, H1 to H3, and its pages where a reading falls on them, or what it is asked in place of its last page. Three starts in a window kept off the screen: C1 to C3, D1 to D5 each, G1. Then G2 and F3 |
| `nowindow` | K8 (TASKS item 444): five starts without a window. Each ends by itself with status 0, and all five say the same. Behind the checks' last line stands either nothing or the one line that the typing program started ([`src/no_window.rs`](src/no_window.rs)). K8's two other parts are "not run" so far |
| `window` | B1 in a window, D7 at the window's first size, F1 ended from outside, F2 both ways, G3, G4 |
| `machine` | B2, B3 with made-up versions, B4 as user 0, B5, B6, B7, D9, E1 to E5. B6's second start from one folder may be refused in either of `start.sh`'s two rows, which name its own process or QEMU's. The row says which one came, and the number in it must be the one that this tool knows from the first start (TASKS items 424 and 425). E3, and E5 with `--headless`, end by themselves since TASKS items 22 and 338, and are judged as they come. A start that has not ended at its limit is ended as a person ends it, and its terminal is read: E3 and E5 with `--headless` by Control+C's signal, E5 in a window through QEMU's monitor. E5 gives less memory in six sizes, each behind the start file's back and with the number changed in the start file, 64 and 96 MiB in a window too. Its record alone says at which of four places a start ended, and the terminal must have that place's own words ([`src/memory.rs`](src/memory.rs)). No row expects a place of a size. Each place has a row of its own, "not run" if no start ended there, so a package whose loader never starts shows in those rows alone. With `--headless` a start of E5's that is still running at its limit is FAILED. The last picture of each is kept as `e5-...-end.ppm`, with its text (TASKS item 476). E4 ends by itself about 3 s after the kernel's SMAP stop line, which comes first (TASKS item 374). Its 180 s stay as the upper bound, longer than the start file's own 2 minutes without a new line in the record; its terminal's last words are quoted and not judged (TASKS item 375) |
| `record` | S19: the last start's record can't be renamed (TASKS item 454). After one start that finishes, the tool locks the record, then the one before it, and then puts a folder in the way. Each time `start.sh` must refuse, in its own words and with status 1, start no machine, and tell nothing of the last result. Once each is out of the way, the package must start again. The control is Alpha 1's own start file, [`tests/fixtures/start-alpha-1.sh`](tests/fixtures/start-alpha-1.sh), byte for byte the published one: beside the locked record it goes on. The locks are for macOS alone. On Linux, where they need an administrator, the folder stands for them, and the row says so. No file outside the folder that was unpacked for this row can be locked, and each lock comes off in every way out: by itself, by a helper if the tool is killed, or by the next run ([`src/locked.rs`](src/locked.rs), [`src/renamed.rs`](src/renamed.rs)) |
| `long` | D6: the last page watched for ten minutes, with QEMU's window kept off the screen |
| `timer` | The timer (TASKS item 267), report 5's rows. QEMU is held back 15 ms of every 20 from the kernel's measured rate (three starts) and from QEMU's first moment (five starts), the last of each without the test disk. Each must reach a last page that reads right. Two starts held back 55 ms of every 60 are written as notes and not counted: that is far slower than anything the texts promise. A check that couldn't be measured then is named, and is no failure of the row. One row more: where the timer came late and nothing else is wrong, the terminal says that the computer was probably busy or slow, and nowhere else (TASKS item 425). The words for "late" are the kernel's own constant, and a test holds the two together |
| `fullscreen` | A start that fills a Mac's screen (owner item 473), with QEMU's window replaced by none. Refused with `--headless` and without a terminal. Stopped before Enter by a "no", by the input's end and by Control+C. After Enter, Control+C on page 1 and on the last page, which shows QEMU's ending and the result line, not start.sh's own trap. Then SIGINT to start.sh's own process alone at the last page, which shows that trap (TASKS item 340). On macOS only |
| `typing` | J9 and J10, on a package whose start goes on into the typing program. First a start in which nobody types. If the program's line isn't in its record, no key goes out in this run, and every row is not run. Then one start for each way out that the package has itself (Esc, and the window closed), and one with a second Esc right after the first. J10 makes a second start where the first one left an open find |
| `faults` | D9's two built files and K12's, page 1's last mark, E6, E7, E11 and the last page's other cases, on a package built from a planted copy |
| `compare` | A4: the SHA-256 of two files built from one commit |

A test that looks for a sentence in a start's terminal finds it also where the start file breaks it
over several rows, but never across a blank line.

## The plants

`alpha-qa plant --source <clean checkout> --into <new folder> <names>` copies the checkout's
commit with `git archive`, applies the plants named, and writes `QA-PLANTS.txt`. Build that copy
with `cargo xtask package`, and run the `faults` group on its file with the same `--plant`.
`alpha-qa plant --check <checkout>` says whether each plant has its place: every anchor stands
exactly once, and every path into a type that the plant's lines name, such as `Proof::Raster`,
stands in the kernel's code. A host test asks the same of its own checkout, so a change of the
kernel that takes a plant's place away fails in that change (TASKS item 472). Neither shows that a
planted copy builds, nor that its fault is seen: that takes a build and a start.

`cargo xtask package` builds only a checkout whose tracked files are those of its commit, and it
names that commit as the package's source. So `plant` makes the copy a repository of its own,
in the copy's own `.git`, with one commit of everything in it:

- **Under a made-up name only:** `alpha-qa <alpha-qa@example.invalid>`, as author and as
  committer, at the fixed time 2000-01-01 00:00 UTC, so the same copy has the same commit each
  time.
- **Shut off from the person's own Git:** every git command the tool runs, the reads of the
  checkout included, has every `GIT_` variable taken away: `GIT_DIR`, `GIT_WORK_TREE`,
  `GIT_INDEX_FILE`, `GIT_OBJECT_DIRECTORY`, `GIT_ALTERNATE_OBJECT_DIRECTORIES` and the rest. So a
  tool started from a hook or inside a worktree cannot write into that repository. Then it gets
  no global or system settings (`GIT_CONFIG_GLOBAL` is `/dev/null` and `GIT_CONFIG_NOSYSTEM` is
  set), no optional lock, and the made-up name and time. The copy's commands also get no signing
  of commits or tags, no credential helper, no template, and hooks only from an empty folder of
  the tool's own, which goes when `plant` ends.
- **Only in its own repository:** after `git init`, the copy must be git's top and its `.git`
  git's folder, or nothing is committed. Every git command names its folder with `-C`.
- **The checkout is only read:** its status, its commit and `git archive`, with no optional lock,
  so not even `status` writes its index. A checkout with anything uncommitted, or a folder inside
  a worktree as the copy, is refused, as before. A file that only the person's own global
  settings ignore counts as uncommitted.
- **Never the project's:** it has no remote and is never pushed. It goes when the copy is deleted.

**What a plant's package names as its source** is that commit, the copy's own, and not the
project's. `cargo xtask package` writes the commit in two places only: the package's two names, and
the line `# Source: commit <commit>` of its `MANIFEST.txt`. The names are:

- **its ZIP file's:** `intuence-operating-system-<version>-<12 digits of the commit>.zip`;
- **its folder's,** which has a word in place of the version: `intuence-operating-system-<word>-<12
  digits of the commit>`, where the word is `alpha-<number>` for an alpha and `dev` for any other
  build (TASKS item 393).

In a build that is no alpha, both names have `-not-for-publication` after the commit, and
`START-HERE.txt` and the first line of `MANIFEST.txt` say it too (TASKS item 403).

No image in the package holds the commit. So a plant's package can be told from a real one:

- both its names carry a commit that is no commit of the project's: a first commit by `alpha-qa`,
  dated 2000-01-01;
- in a build that is no alpha, both its names say that it is not for publication, as every such
  package's do. A plant made at an alpha's version has no such words (TASKS item 403);
- `cargo xtask package` writes it only into the copy's own `target/package`. A copy taken out of
  there, and what the tool unpacks from it into the results, stay until someone deletes them. QA's
  script puts `qa-plant-` and `not-for-publication` in the name of each copy that it takes out.

The project's commit stands in `QA-PLANTS.txt` and in the copy's commit message. Such a package
is for QA alone, and is never published.

| Plant | Test | What |
|---|---|---|
| `fail-one` | E6 | the rasterizer's check fails |
| `fail-seven` | E6 | seven checks fail, the two examples among them |
| `fail-isolation`, `fail-messages` | E6 | one example's check fails |
| `remapped-fails` | D3 | the remapped interrupt's check fails |
| `panic-starting` | E7 | a panic while page 1 is up |
| `panic-page-two` | E7 | a panic once the last page is up |
| `never-ending` | E11 | the rasterizer's check never ends |
| `kvm` | D3 | the record and the pages as if under KVM |
| `last-mark-fails`, `last-mark-open` | D4 | the check with page 1's last mark fails, or can't be measured |
| `small-screen` | D9 | the kernel gets 640 by 360 pixels of the screen, too few for the pages |
| `page-screen` | D9 | its control: 640 by 400, just enough for the pages |
| `loader-screen` | K12 | the loader tells the kernel of 640 by 400 pixels, and the kernel is the tested one |
| `unchanged` | K12 | nothing: its control, which must give the tested package's own loader |

**D9's two built files** (owner item 627). QEMU's picture stays at 1280 by 800, and outside the part
stands what the firmware left there. The tool reads the part alone, as large as the kernel's own line
in the record says ([`src/part.rs`](src/part.rs)). `small-screen` must show no page, and at the end
the record's last lines, each row whole. `page-screen` must show both pages at the font's own size.
Both rows are "not run" unless the record also names a loan of that size to another program. They say
what they don't show: the loader and the firmware with a really small screen.

**K12's built file** (owner item 663) has 640 by 400 too, but there the loader cuts the screen. So the
kernel and the typing program in it have to be the tested ones, byte for byte. The tool takes three
packages for it: `--package` is the one with the plant `loader-screen`, `--tested` the tested one, and
`--unchanged` one from a copy that was made the same way with the plant `unchanged`. It holds them
against each other file by file ([`src/same_files.rs`](src/same_files.rs)):

- the planted one differs from the tested one in the loader and in `MANIFEST.txt` alone, and there in
  the lines on the commit and on the loader;
- the unchanged one differs in the commit's line alone, so the way of building brings nothing of its
  own.

Otherwise nothing is started, and both rows of K12 are "not run". **What the comparison can't show** is
that the two loaders differ in two values alone, since a compiler may place other code anew for them.
The planted lines show that for the source.

It makes two starts. The first is read as every other start is. In the second the tool types the lines
"1" to "9" into the typing program, with a look at the page after each
([`src/typed_field.rs`](src/typed_field.rs)):

- **It counts the lines that stand in the field before the words on more above come.** It knows no
  letter of that page. But a typed line changes nothing above the first one, and those words have
  their own row over the field. At least three lines have to stand.
- **Whether the page's words are right and whole only a kept picture says,** one that somebody has read
  once. There are three: before any key, the last page without the words on more above, and the first
  one with them. Two AI sessions read them on 2027-01-01, each alone, and no person has. If the page or
  its font changes, nothing is kept until somebody has read the new ones. Then the row is for a person,
  and it names the three files.
- **A program that refuses this size fails the row.** A start that came no further is "not run".

**Page 1's last mark** is no dot in the two copies for D4, so they show that the page stands for its
second after any mark (TASKS item 426). The row is "not run" if the check that they change isn't the
last one to begin any more.

D1 to D5 are read on each of these files' last pages too. On a file whose plant makes an example
fail (`fail-seven` both, `fail-isolation` and `fail-messages` one each), D5 holds that example's
row to the screens' page's words for a failed example, "FAILED. It did not show what it should.
The system went on.", and the other to its "Worked" sentence. The record must still say "works"
for both, whole and once: a plant changes only the tally, not the programs (TASKS item 375).

E11 reads TASKS item 264's begin lines (`intuence-kernel: begins: `, with a run's names joined by
"; "): the last must name the rasterizer alone. D9 above 1280 by 800 reads item 264's reason in
the record: a result that ends ", as expected here.", one `alpha: FAILED: ` row for each check the
verdict names as failed, marked "(expected here)" and with its text, and one
`alpha: nothing to test: ` line with a reason for each that it names as having had nothing to test
(TASKS item 430). The first two forms are taken from item 264's records and the third from the
kernel's own tests. All three stood in the record of a real start on 2026-12-30, which was a
development build's at 1280 by 800.

### The saved pages

`tests/real_run.rs` reads pages and a record that a real start once showed. **Each is held against
the screens' page of its own day.** Those of Alpha 1's day are held against
[`tests/fixtures/alpha-1-screens.txt`](tests/fixtures/alpha-1-screens.txt), which is
`docs/design/ALPHA_SCREENS.md` at Alpha 1's commit, byte for byte. Those of a development build of
2026-12-30 with TASKS item 430 in it are held against
[`tests/fixtures/item-430-screens.txt`](tests/fixtures/item-430-screens.txt), the same page as it
was until TASKS item 444 changed three rows of page 1. No saved page is changed when the screens'
page changes.

## For a person

The tool does not run these. Each result says so:

- **A2**: whether the unpacked folder plainly shows the one thing to start.
- **C4**: the time from opening the tester's page to the last page.
- **D7**: making the window larger and smaller. The tool reads its first size only.
- **D7, its place**: where the window opens, and whether a person sees it. The tool reads the size of
  a window that macOS doesn't show, too, so its own row on D7 says nothing of that.
- **D8**: clicking into the window and out again.
- **E10**: reporting a fault as the page says.
- **F1**: closing the window by its button and answering QEMU's question. The tool ends it from
  outside, through QEMU's monitor.
- **A filled screen**, as a person sees it. Whether the page fills a Mac's screen, and
  Command+Tab and then Control+C, are a person's to see. The tool never fills the screen.
- **F4**: letting the computer sleep. The tool never does this.
- **The lines to paste (owner item 472)**: the tool opens no port to fetch from, so a person tries them.

## What its results are not

Each result is what one start on one computer showed. A run in QEMU qualifies no hardware
(CLAUDE.md §74). One AI session wrote this tool, and no person has reviewed it.
