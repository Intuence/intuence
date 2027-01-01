# TASKS item 444: the package's kernel starts the program that a person types into

- **Files:** `framekernel/src/first_file/run/typing.rs`: new, the one place that starts it; `framekernel/src/after_the_checks.rs`: new,
  with `Line`; `framekernel/src/first_file/run.rs`: `prepare` and `Waiting`, new, and the comparison with the loans;
  `framekernel/src/first_file.rs`; `framekernel/src/console.rs`: `end_the_record`, new, and what a writer asks before each piece;
  `framekernel/src/alpha.rs`: the order after the picture, and `LastPage`; `framekernel/src/alpha_page/typing_program.rs`:
  `kept_from_starting`, and the words that the start files look for; `framekernel/src/process.rs`: `is_held_to`;
  `framekernel/src/sealed.rs` and `framekernel/src/typed_text.rs`: the line on a damaged page; `framekernel/src/sched.rs`: `rest` and
  `a_processor_with_room`, new; `framekernel/src/lending.rs`: `Returning::any_before_the_state`, new;
  `framekernel/src/freed.rs`: `Screen::of`, new; `framekernel/src/display.rs`, `framekernel/src/kbd.rs`, `framekernel/src/report.rs`,
  `framekernel/src/serial.rs`, `framekernel/src/kernel.rs`, `framekernel/src/launch.rs`, `framekernel/src/launch/given_up.rs`,
  `framekernel/src/launch/ready_child.rs` and `framekernel/src/lib.rs`
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-31, from its plan of 2026-12-30
- **Applicable specifications:** none
- **Architecture decision:** ADR-0021 Amendment 2, P1 to P7, with the notes of 2026-12-31; ADR-0013, the row "Program from its file";
  TASKS item 444
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the Chief Security Architect (an AI session) read the change on 2026-12-31. Its two changes to the code and its texts are
  in. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** eleven new host tests; `boot-alpha` and `boot-open-record`, in which the build tool types into the program; 75 starts
  by hand, 64 of them with something changed (2027-01-01, below); a comparison of the checks behind the program's own, with it and
  without it (2027-01-01, below); the whole `cargo xtask check` on the commit that lands, named in its pull request
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

In the package's kernel alone, the check "program from its file" now ends with the program ready and not run. It is compared with what it
may hold, and counted. Once all checks have ended, the kernel writes the record's last line about them. Then one place starts the program.

**So a package's start no longer shows, before its result, that such a program runs to its end.** Our own kernel's check still does.

**In this order:** the machine is counted. The mark for a stop's report is set. The program is lent the screen and the keyboard. It is
compared once more, now with both loans, from its own table and from the list that its start record is written from. Its record is
written and its first thread is queued. The line `started` follows. The boot flow then rests until the loan of the screen is over, whoever
ended it. It writes one line about the end and draws the last page. If the program has ended, it counts the machine again and writes one
line on the memory.

**A program that isn't started** has its loans taken back first of all, and is then given up by a kernel thread. If no thread takes it on,
the boot flow keeps it and tries again. That comes behind the last page and behind every line of the record.

**Behind the record's last line only the lines about the program go out,** and the report of a stop. The console closes the record in the
same section in which it hands the last line over. A line that another processor has half written then is ended there, and its rest is
left out. It is a net, and no rule rests on it.

**One comparison had to change.** `is_held_to` refused every process that has the right to the keyboard. The place that starts the program
gives that right with the loan, so the second comparison would have refused every start. No test showed that. Each caller says now
whether the process is to have it.

**The count asks for the screen in one order.** First whether the way back still goes on, and then who has the screen, since the console
has it before the way back counts as over. The other way round, a last step between the two questions would have told a tester that the
memory of a good start could not be fully accounted for. No test holds that order. What each of the screen's eight states means for the
count is a function of its own (`Screen::of`), with a test. A loan that another processor is just ending counts as on its way.

**The boot flow's next line begins anew behind the record's last one,** whatever it had said before. No test holds that either.

**A build for tests alone** (`--cfg intuence_open_record`) is the same kernel with its record left open, and it says how long and how deep
its last steps went. No package holds it.

**The program lies ready while sixteen more checks run.** TASKS item 246 made a comparison the condition for that. It ran on 2027-01-01, on
the development Mac, in QEMU with its software processor and two processors: three starts of the package's kernel, and three of one that
gives the program up inside its own check. Each kernel had one line more, behind the verdict, with the counts of its memory and what each
processor's queue holds. Each machine was ended there. The patches for that never land.

- **The words** of every line from the first of the sixteen checks to the verdict were the same in all six starts.
- **The figures:** of 545, 521 were the same in all six starts. For 20 the two kernels' ranges meet: 14 times, one figure worked out from a
  time, one address, and four counts. The other four had one value in each kernel: the place of the breakpoint in the kernel's image, in two
  lines; the free memory, 489 MiB with the program and 494 without it; and the processor's clock rate.
- **The clock rate had not been forecast, so the comparison's script ended with "not as forecast".** `/sys` showed 999 MHz in the three
  starts with the ready program, and 1000 in the three without it. The program can't have caused that: the kernel measures the rate in
  line 72 of the record, and the program's check begins in line 596. In each record `/sys` shows that measurement, cut off to whole MHz,
  and all the measurements lie between 999,973 and 1,000,004 kHz. The control below has the ready program too, and showed 999, 1000 and
  1000. The comparison was not repeated.
- **What the kernel came to hold** while the sixteen checks ran was the same in all six starts, and each queue had as many threads.
- **The control** was a third kernel, in which the ready program keeps a thread in a queue. Each of its three starts told of one thread
  and one kernel stack more. Its words were the same as the others': none of the sixteen checks tells what a queue holds, so for a
  thread left behind only the new line has eyes.
- **The comparison of the words has a trial of its own:** sixteen made-up changes of a saved record, each judged as it had to be
  (`ready-beside-r1.trial.py`, SHA-256 eab38d323f0a1b1821cdca70c1831572e9013759048b12cbc92b6bce4af4e4fc).

**The starts of 2027-01-01 with something changed.** What a start as it is can't show was shown by starts in which the kernel, the program
or the medium was changed. The coordinating session ran them in two turns of 75 starts, on the development Mac, in QEMU with its software
processor and two processors. Eleven had nothing changed, and all were right. Of the other 64, some bring a situation about, and some have
a planted fault that the start has to tell. **The changed kernels and programs were throwaway ones. None ever left the tests' folder.**

Before the record's last line about the checks:

- **Each of these failed the program's check before the verdict.** 86 of 89 checks passed, and the program was not started, because its
  check did not pass: a program that can't be made; one with a third handle; one with the right to the developer's calls; and one that was
  given the right to the keyboard too early. The faults: the program is made ready behind the verdict, which then says 87 of 89; the
  comparison goes by the list alone; no comparison asks for the developer's calls; none asks for the right to the keyboard. With each of
  the last three the program started.
- **A medium without the program's file** came to 85 of 89, since "sealed image" had nothing to test there either. The fault: a missing file
  counts as passed. Then it was 86 of 89, with no failed check on the file. The program was still kept back, because of "sealed image".

At the second comparison and around the loans, mostly with the record open:

- **Each of these was refused, and the line was `did not start`:** a fifth handle; a missing loan of the keyboard; the developer's calls, in
  a kernel whose first comparison doesn't ask for them; and a processor's queue without room for the first thread. So was every program by
  the comparison as it had been before this item. The faults: the comparison goes by the list alone, and the program starts with five
  handles; and the loans are left to the thread that gives the program up, so that the last page never stands.
- **The keys between the two loans** kept the program from ever running, and the line was `taken back`. The fault: a loan that is refused
  because of the keys counts as a failure, and the line is `did not start`.
- **The start record written from what was noted before the loans** is a fault of ADR-0005 (K9 (20)). The program found neither its screen
  nor its keyboard, and ended with an error of its own.

While the program runs, and at its end:

- **A program that draws its page without pause and asks for no key** lost the screen to the keys, with both kernels. The line was `taken
  back`, no other came, and the last page was right, pixel for pixel. Before the keys came, four pictures had a sign in the page's corner
  and lacked it by turns, so the program was drawing. Without the keys the program as it is keeps the screen, and no last page comes.
- **What the program chooses stays out of the record.** The typed word was made into a number, and the program faulted at that address,
  ended with that exit code, made a call of that number, and had a part of it in a fault's error code. Each time the line named the kind
  alone, and the word stood nowhere in the record: not as letters, not as a hexadecimal number and not as a decimal one, in either order
  of its bytes. The fault: the kernel writes what the program chose. Each of the four then stood there.
- **Its own errors:** after a panic, and after a call that failed, the line was `ended by a fault: an error of its own`, and the last page
  had its row. The fault: every exit counts as an ordinary end, and the line was `ended by itself`, without a row.
- **One line about its end:** a program that gave the screen back, ran on and faulted had `gave the screen back` alone. The fault writes a
  second line for what came later.
- **A damaged page of its file** that is found once the mark is set gave that kind, and no page's number. In two kernels whose line on
  such a page goes by something else than the mark, the number stood there.
- **What was typed:** each key's number written by the keyboard's thread or by the read, and the word written in a line, were told at the
  first such line. In the package's kernel the lines of the keyboard's thread stayed out by themselves, as the net promises. The word in a
  line that begins as the program's own do came through, and was told. A key that is lost before the queue was told by the page, which
  lacked it.
- **The order of the lines:** `started` written behind the wait, a record that isn't closed at its last line, and a count of the memory
  after `taken back` were each told.
- **The count of the memory:** with one reference too many, with what the ready program holds taken as nothing, and with the first count
  made behind the loans, the line was `its memory could not be fully accounted for`.

At a stop of the kernel:

- **One stop inside the program's own call for a key,** with letters in all four general registers, **and one after the keys took the screen
  back,** with addresses of the kernel's image in all four (the note to P6 of 2026-12-27). Each report says "not shown" four times, and none
  of the eight values stood anywhere in the two records. The faults: the report asks no mark, the mark is never set, and the mark goes out
  with the loans. Each time all four values stood in the report.
- **The program's page is gone after a stop.** The screen had the kernel's own text alone, with the report at its end, by the build tool's
  reading and by the coordinating session's look at the pictures. The faults: the program's page stays after a stop, and the last page is
  drawn over the program's without clearing it. Neither screen could be read as the kernel's text.
- **A stop behind the record's last line is told** although the record is closed there. The fault: what closes the record holds the report
  back too, and nothing stood behind `started`.

**Four of the 64 came out otherwise than forecast.** Two were told by another sign than the one that was named. A missing file that counts
as passed left a line on the program after all, as above. And with a missing loan of the keyboard that isn't missed, the program didn't
sit and wait: it found no keyboard, and ended with an error of its own. The other two were to keep 16 bytes of the heap, and came out as
good starts, with nothing missing. The compiler may leave out a box that nobody looks at. So both were cut anew, so that it has to stay,
and ran again the same day. With 16 bytes kept at each key event that is read, 240 were missing at the end, and with 16 kept as the last
page is drawn, 16 were. Each time the line was `its memory could not be fully accounted for`. So that count sees 16 bytes, and in the
first two starts there had been none to see.

**A look into the built kernels says the same.** The new form of each has one place more that asks for memory, in the read of the keys or
in the drawing of the last page, and the old form has none more in that function. The second one's old form has one place more in another
function, which reads the firmware's tables. That isn't explained, and is taken for the compiler's arrangement. The look itself had been
blind at first: it counted one of the allocator's three entrances. So its control, which has to find the new forms, belongs to it. And a
planted fault that the compiler may leave out isn't planted until somebody has seen it in the built code.

**What this does not show.**

- **The sixteen checks beside the ready program, on other machines.** Nobody has compared them on a physical computer, or with more than two
  processors, and no test that stays repeats the comparison.
- **A program that comes back to the boot flow a second time,** because no thread takes it on. That stands by reading.
- **The keys in the moment right behind the second comparison.** By reading, the program then runs without screen and keyboard, and the
  line is `taken back`.
- **The starts of 2027-01-01 with something changed** ran once each, on one Mac, and no test repeats them. What stays as a test is in
  `boot-alpha` and `boot-open-record` ([the build tool's entry](../xtask/444-a-typed-start-and-the-open-record.md)) and in the host tests.
- **Three texts have come out of no kernel in these starts:** that the memory could not be counted in time, `another exception`, and `the
  kernel lost sight of it`. They stand on the host tests.
- **A key can go missing without a word.** If a byte from the keyboard is lost before the kernel reads it, a press may not arrive, or may
  arrive as another key, and the kernel tells nobody. The program's line "Some keys did not arrive." comes only for keys that the kernel's
  own queue had no room for. So a page without that line doesn't show that nothing is missing. TASKS item 484 is for a release that comes
  without its press. It isn't shown yet that everything a person types quickly arrives.
- **A Loader Service that keeps its handle to this program** and reaches into it, or starts it, after the first comparison (a test of
  ADR-0021 Amendment 2). For Alpha 2 a stand-in counts (the Founder session's decision, owner items 440 and 615):
  - **Which one:** the check "programs started by programs" (TASKS item 246), in every start. There a program of the test makes a child
    ready for the kernel. By then it has lost its say over the child and its right to launch, and a map, an unmap and a protect in the
    child are refused. Its planted faults are in ADR-0013, under "The form `Ready`".
  - **What is the same:** the place that takes the ready program (`launch::ready_child`), and the kernel's functions behind the calls.
  - **What the real service would add:** that these refusals come behind the first comparison of this very program. In the stand-in
    nothing is compared. And the kernel makes the three calls there in the creator's name, since the creator's own handle would be refused
    first. Today the service can't ask at all: its process has ended before the kernel looks at the program.
- **The program's wrong ends as tests that stay.** For Alpha 2 they are shown with programs changed for one start, which were thrown away.
  The small program that does on purpose what such a test needs is still owed.
