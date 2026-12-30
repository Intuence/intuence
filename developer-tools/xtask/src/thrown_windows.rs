//! What a kernel boot must say of each preemption window that is thrown away (TASKS item 461; `ThrownAway` in
//! `framekernel/src/preemption_window.rs`).
//!
//! Where the computer's own stalls held a window up, the kernel throws it away and measures again. Fairness is judged
//! on the last window alone, so one line for each window that is thrown away says how uneven its workers were. Here a
//! boot fails if that line is missing, stands for another run, or can't be read.
//!
//! **No figure in it is judged but one:** both counts are above zero. The kernel measures again only where every worker
//! ran, and the next run begins by setting the counts to zero. So a zero says that they were read too late, and that
//! the line's figures are of no window at all.

use crate::Result;

/// How the line of a window's run begins, up to how long it lasted (`RunHead` in the kernel's file).
const RUN: &str = "intuence-kernel: scheduler: window of ";

/// How that line ends where the window is thrown away and measured again (`say_window` in the kernel's `sched.rs`). If
/// these words change there and not here, each line on a window that was thrown away is one too many, and the boot fails.
const AGAIN: &str = ": stalled, run again";

/// How the line on a window that is thrown away begins, up to its run's number.
pub(crate) const LINE: &str = "intuence-kernel: scheduler: thrown away, run ";

/// What the line says, as far as it is used here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Thrown {
    run: u32,
    counts: [u64; 2],
    /// The processors whose workers were further apart than 2 to 1, and those whose workers' turns were more than one
    /// apart.
    beyond: usize,
    turns_apart: usize,
}

/// What follows [`LINE`], read whole: `None` if anything in it isn't as the kernel writes it.
fn read(rest: &str) -> Option<Thrown> {
    let figure = |text: &str| text.parse::<u64>().ok();
    let (run, rest) = rest.split_once(": CPU ")?;
    let (cpu, rest) = rest.split_once(" is the most uneven of ")?;
    let (all, rest) = rest.split_once(", its workers ")?;
    let (first, rest) = rest.split_once(" and ")?;
    let (second, rest) = rest.split_once(" with ")?;
    let (count_first, rest) = rest.split_once(" and ")?;
    let (count_second, rest) = rest.split_once(" by their own counts, ")?;
    let rest = if let Some(rest) = rest.strip_prefix("its account ended with a worker, ") {
        rest
    } else {
        let (turns_first, rest) = rest.split_once(" and ")?;
        let (turns_second, rest) = rest.split_once(" turns, ")?;
        figure(turns_first).and(figure(turns_second))?;
        rest
    };
    let (ticks, rest) = rest.split_once(" ticks, the longest gap ")?;
    let (longest, rest) = rest.split_once(" ms; beyond 2 to 1: ")?;
    let (beyond, rest) = rest.split_once("; turns more than one apart: ")?;
    let (turns_apart, without) = rest
        .split_once("; without an account: ")
        .unwrap_or((rest, "0"));
    for text in [cpu, all, first, second, ticks, longest, without] {
        figure(text)?;
    }
    Some(Thrown {
        run: run.parse().ok()?,
        counts: [figure(count_first)?, figure(count_second)?],
        beyond: beyond.parse().ok()?,
        turns_apart: turns_apart.parse().ok()?,
    })
}

/// The run's number in the line of a window's run, whose text after [`RUN`] is `rest`.
fn run_of(rest: &str) -> Option<u32> {
    let (_, rest) = rest.split_once(" ms, run ")?;
    let (run, _) = rest.split_once(", ")?;
    run.parse().ok()
}

/// What a boot test makes of the log of a whole kernel boot: each window that was thrown away has its line, and what is
/// [`told`] of them is printed.
pub(crate) fn judge(log: &str) -> Result {
    let thrown = check(log)?;
    println!("{}", told(log, &thrown));
    Ok(())
}

/// The count of the windows that were thrown away, zeros too, so that a run's log says of how many boots its figures
/// are. Behind it stands each line whole that has a figure above 0. `boot-test` prints a boot's whole record as well, but
/// `package-test` shows and keeps those of a few starts alone.
fn told(log: &str, thrown: &[Thrown]) -> String {
    let mut told = format!("xtask: {}", counted(thrown));
    for line in log.lines().map(str::trim_end) {
        let said = line.strip_prefix(LINE).and_then(read);
        if said.is_some_and(|said| said.beyond > 0 || said.turns_apart > 0) {
            told.push_str("\n  | ");
            told.push_str(line);
        }
    }
    told
}

/// How many windows of the boot were thrown away, and of how many of them the line has something to look at.
fn counted(thrown: &[Thrown]) -> String {
    let with = |figure: fn(&Thrown) -> usize| thrown.iter().filter(|line| figure(line) > 0).count();
    format!(
        "preemption windows thrown away: {} in this boot, {} with workers beyond 2 to 1, {} with turns more than one apart",
        thrown.len(),
        with(|line| line.beyond),
        with(|line| line.turns_apart)
    )
}

/// The lines on the windows that were thrown away in the log of a kernel boot, each held to its run: one after the line
/// of each such run and before the next run's, and none beside them.
fn check(log: &str) -> Result<Vec<Thrown>> {
    let mut thrown = Vec::new();
    // The run whose window was thrown away and whose line hasn't come yet.
    let mut owed: Option<u32> = None;
    for line in log.lines().map(str::trim_end) {
        if let Some(rest) = line.strip_prefix(RUN) {
            if let Some(run) = owed {
                return Err(missing(run));
            }
            if line.ends_with(AGAIN) {
                owed = Some(run_of(rest).ok_or_else(|| {
                    format!(
                        "the run's number in this line can't be read: \"{line}\" (TASKS item 461)"
                    )
                })?);
            }
        } else if let Some(rest) = line.strip_prefix(LINE) {
            let said = read(rest).ok_or_else(|| {
                format!("the line on a preemption window that was thrown away can't be read: \"{line}\" (TASKS item 461)")
            })?;
            if owed.take() != Some(said.run) {
                return Err(format!(
                    "this line stands for no preemption window that was thrown away just before it: \"{line}\" (TASKS item 461)"
                ));
            }
            if said.counts.contains(&0) {
                return Err(format!(
                    "a worker of a preemption window that was thrown away counted nothing, so its counts were read after \
                     the next run had begun: \"{line}\" (TASKS item 461)"
                ));
            }
            thrown.push(said);
        }
    }
    owed.map_or(Ok(thrown), |run| Err(missing(run)))
}

fn missing(run: u32) -> String {
    format!(
        "the preemption window of run {run} was thrown away, and no line says how uneven its workers were (TASKS item 461)"
    )
}

#[cfg(test)]
mod tests {
    use super::{AGAIN, LINE, RUN, Thrown, check, counted, judge, missing, read, told};
    use framekernel::preemption_window::{Part, RunHead, Seen, Shares, ThrownAway};

    /// A TSC of 1 GHz.
    const HZ: u64 = 1_000_000_000;

    /// The kernel's own line on a window of run `run` that is thrown away, with one processor for each of `counts`, and
    /// the workers' turns, which are the same on each, or no account of them.
    fn line(run: u32, counts: &[[u64; 2]], turns: Option<[u64; 2]>) -> String {
        let mut window = ThrownAway::default();
        for (cpu, &counts) in counts.iter().enumerate() {
            window.add(Seen {
                cpu,
                workers: [2 * cpu, 2 * cpu + 1],
                counts,
                shares: turns.map(|turns| Shares {
                    workers: turns.map(|turns| Part { turns, ran: 0 }),
                    rest: Part::default(),
                }),
                ticks: 51,
                longest: 401_000_000,
            });
        }
        let line = window.line(run, HZ).expect("a processor");
        format!("intuence-kernel: scheduler: {line}")
    }

    /// The kernel's line of run `run`, whose window is thrown away or counts.
    fn run(run: u32, again: bool) -> String {
        let head = RunHead {
            elapsed_ms: 902,
            attempt: run,
            spent_seconds: 0,
            budget_seconds: 120,
        };
        let end = if again {
            "CPU 1's 15th switch at 542 ms, longest gap 401 ms: stalled, run again"
        } else {
            "every timer as timed, every 15th switch within 500 ms (after a stalled run)"
        };
        format!("intuence-kernel: scheduler: {head}{end}")
    }

    /// What the workers of two processors counted in a window with a hold on the second one.
    const HELD: [[u64; 2]; 2] = [[340_000_000, 339_000_000], [557_012_000, 171_034_000]];

    /// A line that the kernel may print between any two.
    const OTHER: &str =
        "intuence-kernel: stalled shootdown: CPU 0 waited 1000 ms for CPU 1 (stall 1 of this boot)";

    fn log(lines: &[&str]) -> String {
        lines.join("\r\n") + "\r\n"
    }

    #[test]
    fn each_window_that_is_thrown_away_has_its_line() {
        let (first, second) = (
            line(1, &HELD, Some([17, 17])),
            line(2, &HELD, Some([17, 18])),
        );
        assert_eq!(check(&log(&[&run(1, false), OTHER])), Ok(Vec::new()));
        let boot = log(&[
            &run(1, true),
            OTHER,
            &first,
            &run(2, true),
            &second,
            OTHER,
            &run(3, false),
        ]);
        let runs: Vec<u32> = check(&boot)
            .expect("a line for each")
            .iter()
            .map(|said| said.run)
            .collect();
        assert_eq!(runs, [1, 2]);
        assert_eq!(judge(&boot), Ok(()));
    }

    /// What a real start said from its preemption windows' begin line to the next check's: with one processor on GitHub's
    /// Mac on 2026-12-19 (job 155957273269). Its first window was thrown away, and its kernel had no line on that yet.
    const HELD_UP: &str = "\
intuence-kernel: begins: preemption; scheduler fairness
intuence-kernel: balancing: idle pull and idle kick set up: 1 of 1 processors take part in moves; a cache-hot thread (ran within 1000 us) stays in its last-level cache, read from the package, since no processor reports a cache; a thread moves again after more than 1, 4 or 16 ticks, by the widest level its move crosses
intuence-kernel: page protection: the first thread's stack guard page faulted (#PF error 0x0)
intuence-kernel: scheduler: window of 1392 ms, run 1, 1 s of 120 spent: CPU 0's 15th switch at 558 ms, longest gap 90 ms: stalled, run again
intuence-kernel: scheduler: window of 1883 ms, run 2, 5 s of 120 spent: every timer as timed, every 15th switch within 500 ms (after a stalled run)
intuence-kernel: scheduler: tick phases: 1 processor, the one at place k starting its timer k/1 of a period after it saw GO, the boot processor at place 0 (TASKS item 203); on each one's own counter, for the online processors in index order: from seeing GO to its timer's start, its wait and start-up, [109] us, its first tick's phase from its own GO, modulo the period of 9999 us, [569] us; each of those ticks its processor's first since its timer started: true; they show the stagger as each processor applied it, not the processors' phases relative to one another (a trend, judged by nothing)
intuence-kernel: scheduler: CPU 0: workers 0 and 1 counted 601270000 and 501612000, 51 context switches
intuence-kernel: preemptive multitasking: 2 non-yielding threads on 1 CPUs all ran, in 1883 ms
intuence-kernel: begins: scheduler weights
";

    /// The same of a start whose first window counted: with two processors on a Mac on 2026-12-25, with the kernel of TASKS
    /// items 402 and 404.
    const CLEAN: &str = "\
intuence-kernel: begins: preemption; scheduler fairness
intuence-kernel: balancing: idle pull and idle kick set up: 2 of 2 processors take part in moves; a cache-hot thread (ran within 1000 us) stays in its last-level cache, read from the package, since no processor reports a cache; a thread moves again after more than 1, 4 or 16 ticks, by the widest level its move crosses
intuence-kernel: page protection: the first thread's stack guard page faulted (#PF error 0x0)
intuence-kernel: scheduler: window of 510 ms, run 1, 0 s of 120 spent: every timer as timed, every 15th switch within 500 ms
intuence-kernel: scheduler: tick phases: 2 processors, the one at place k starting its timer k/2 of a period after it saw GO, the boot processor at place 0 (TASKS item 203); on each one's own counter, for the online processors in index order: from seeing GO to its timer's start, its wait and start-up, [113, 5200] us, its first tick's phase from its own GO, modulo the period of 9999 us, [3577, 6536] us; each of those ticks its processor's first since its timer started: true; they show the stagger as each processor applied it, not the processors' phases relative to one another (a trend, judged by nothing)
intuence-kernel: scheduler: CPU 0: workers 0 and 1 counted 169038000 and 173638000, 51 context switches
intuence-kernel: scheduler: CPU 0's window: longest gap between ticks 13 ms; by the scheduler's account the boot flow had 17 turns in 154 ms, worker 0 17 in 170 ms, worker 1 17 in 174 ms
intuence-kernel: scheduler: CPU 1: workers 2 and 3 counted 252261000 and 240789000, 50 context switches
intuence-kernel: scheduler: CPU 1's window: longest gap between ticks 12 ms; by the scheduler's account anything else had 1 turn in 0 ms, worker 2 25 in 255 ms, worker 3 24 in 235 ms
intuence-kernel: preemptive multitasking: 4 non-yielding threads on 2 CPUs all ran, in 510 ms
intuence-kernel: begins: scheduler weights
";

    #[test]
    fn the_lines_of_real_starts_are_held_too() {
        assert_eq!((check(CLEAN), judge(CLEAN)), (Ok(Vec::new()), Ok(())));
        assert_eq!(judge(HELD_UP), Err(missing(1)));
        // With this kernel's line where the kernel prints it, right behind its run's. No start has printed one yet, so its
        // figures are made up.
        let said = line(1, &HELD[..1], Some([17, 17]));
        let boot = HELD_UP.replacen(AGAIN, &format!("{AGAIN}\n{said}"), 1);
        let runs = check(&boot).map(|all| all.iter().map(|said| said.run).collect::<Vec<u32>>());
        assert_eq!(runs, Ok(vec![1]));
        assert_eq!(judge(&boot), Ok(()));
    }

    #[test]
    fn a_window_that_is_thrown_away_without_a_word_fails_the_boot() {
        let first = line(1, &HELD, Some([17, 17]));
        // Cut off in its beginning, the line isn't there.
        let cut = LINE.trim_end();
        for lines in [
            vec![run(1, true), run(2, false)],
            vec![run(1, true)],
            vec![run(1, true), run(2, false), first.clone()],
            vec![run(1, true), cut.to_owned(), run(2, false)],
            vec![run(1, true), first.clone(), run(2, true), run(3, false)],
        ] {
            let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
            let refused = check(&log(&lines)).expect_err("no line");
            assert!(
                refused.contains(" was thrown away, and no line says "),
                "{refused}"
            );
        }
    }

    #[test]
    fn a_line_for_another_run_or_for_none_fails_the_boot() {
        let (first, second) = (
            line(1, &HELD, Some([17, 17])),
            line(2, &HELD, Some([17, 17])),
        );
        for lines in [
            [&*run(1, true), &*second, &*run(2, false)],
            [&*run(1, false), &*first, OTHER],
            [&*first, &*run(1, true), OTHER],
            [&*run(1, true), &*first, &*first],
        ] {
            let refused = check(&log(&lines)).expect_err("another run's line");
            assert!(
                refused.contains("stands for no preemption window"),
                "{refused}"
            );
        }
    }

    #[test]
    fn counts_of_zero_fail_the_boot() {
        for counts in [[0, 0], [0, 171_034_000], [557_012_000, 0]] {
            let said = line(1, &[HELD[0], counts], Some([17, 17]));
            let refused = check(&log(&[&run(1, true), &said])).expect_err("a zero");
            assert!(refused.contains("counted nothing"), "{refused}");
        }
        let said = line(1, &[HELD[0], [557_012_000, 1]], Some([17, 17]));
        assert!(check(&log(&[&run(1, true), &said])).is_ok());
    }

    #[test]
    fn the_line_is_read_whole_in_each_of_its_forms() {
        let read_of = |line: &str| read(line.strip_prefix(LINE).expect("its beginning"));
        let said = Thrown {
            run: 31,
            counts: HELD[1],
            beyond: 1,
            turns_apart: 0,
        };
        assert_eq!(read_of(&line(31, &HELD, Some([17, 18]))), Some(said));
        assert_eq!(read_of(&line(31, &HELD, None)), Some(said));
        let apart = Thrown {
            turns_apart: 2,
            ..said
        };
        assert_eq!(read_of(&line(31, &HELD, Some([17, 19]))), Some(apart));
        // Cut off anywhere before its last figure, or with a figure that is none, it isn't read.
        let whole = line(31, &HELD, Some([17, 17]));
        let rest = whole.strip_prefix(LINE).expect("its beginning");
        for end in 0..rest.len() {
            assert_eq!(read(&rest[..end]), None, "{:?}", &rest[..end]);
        }
        assert_eq!(rest.matches("401").count(), 1);
        assert_eq!(read(&rest.replace("401", "many")), None);
        assert_eq!(read(&format!("{rest}; and more")), None);
        let refused = check(&log(&[&run(1, true), &format!("{LINE}1: something else")]));
        assert!(refused.is_err_and(|refused| refused.contains("can't be read")));
    }

    #[test]
    fn the_count_is_printed_for_every_boot() {
        assert_eq!(
            counted(&[]),
            "preemption windows thrown away: 0 in this boot, 0 with workers beyond 2 to 1, 0 with turns more than one apart"
        );
        let boot = log(&[
            &run(1, true),
            &line(1, &HELD, Some([17, 19])),
            &run(2, true),
            &line(2, &HELD, Some([17, 17])),
            &run(3, true),
            &line(3, &HELD[..1], Some([17, 17])),
        ]);
        assert_eq!(
            counted(&check(&boot).expect("three lines")),
            "preemption windows thrown away: 3 in this boot, 2 with workers beyond 2 to 1, 1 with turns more than one apart"
        );
    }

    /// A line with either figure above 0 is printed as the kernel wrote it, behind the count. One with both at 0 isn't.
    #[test]
    fn each_line_with_a_figure_above_zero_is_printed_whole() {
        let even = &HELD[..1];
        let (beyond, apart, neither, both) = (
            line(1, &HELD, Some([17, 17])),
            line(2, even, Some([17, 19])),
            line(3, even, Some([17, 18])),
            line(4, &HELD, Some([17, 19])),
        );
        let boot = log(&[
            &run(1, true),
            &beyond,
            OTHER,
            &run(2, true),
            &apart,
            &run(3, true),
            &neither,
            &run(4, true),
            &both,
            &run(5, false),
        ]);
        assert_eq!(
            told(&boot, &check(&boot).expect("four lines")),
            format!(
                "xtask: preemption windows thrown away: 4 in this boot, 2 with workers beyond 2 to 1, 2 with turns more than one apart\n  | {beyond}\n  | {apart}\n  | {both}"
            )
        );
        let boot = log(&[
            &run(1, true),
            &line(1, even, Some([17, 17])),
            &run(2, false),
        ]);
        assert_eq!(
            told(&boot, &check(&boot).expect("one line")),
            "xtask: preemption windows thrown away: 1 in this boot, 0 with workers beyond 2 to 1, 0 with turns more than one apart"
        );
    }

    /// The words of the two kernel lines that are read here: the run's line up to its number, and how it ends.
    #[test]
    fn the_run_s_line_is_the_kernel_s() {
        assert!(run(1, true).starts_with(RUN) && run(1, true).ends_with(AGAIN));
        let kernel = include_str!("../../../framekernel/src/sched.rs");
        assert_eq!(kernel.matches("\"stalled, run again\"").count(), 1);
    }

    /// The line is a figure and no failure. So none of its forms holds a word by which a boot test, a start file, the
    /// package's test or the alpha's own tool knows a failure, a check that was not measured, or a line of theirs; and
    /// alone it is no sign of a slow host.
    #[test]
    fn no_reader_of_the_record_takes_the_line_for_a_failure() {
        use alpha_package::launcher::{BAD_KERNEL_FILE, NO_KERNEL_FILE, NO_NX};
        let texts = crate::package::texts();
        let mut words = crate::boot_failures();
        words.extend(texts.stops.all());
        words.extend([NO_NX, NO_KERNEL_FILE, BAD_KERNEL_FILE]);
        words.extend([crate::NOT_MEASURED, crate::NOT_CHECKED, "failed"]);
        words.extend(
            [
                &texts.result,
                &texts.parts,
                &texts.verdict,
                &texts.last_line,
                &texts.late,
                &texts.timer_wrong,
                &texts.too_little,
                &texts.unmeasured,
                &texts.unchecked,
                &texts.keys_came,
            ]
            .map(String::as_str),
        );
        // How the lines begin that the alpha's own tool looks for.
        words.extend([
            "intuence-kernel: Intuence Operating System ",
            "intuence-kernel: boot verdict: ",
            "intuence-kernel: begins: ",
            "intuence-kernel: panic: ",
            "intuence-kernel: M1 entry complete; halting",
            "intuence-kernel: user mode: write: ",
            "intuence-kernel: isolation: result: ",
            "intuence-kernel: messages: result: ",
            "intuence-kernel: alpha: ",
        ]);
        assert!(!words.contains(&""));
        let taken = |line: &str| words.iter().find(|word| line.contains(**word)).copied();
        let most = [[u64::MAX, 0]; 288];
        for line in [
            line(1, &HELD, Some([17, 17])),
            line(1, &HELD, Some([17, 30])),
            line(1, &HELD, None),
            line(1, &[[0, 0]], Some([0, 0])),
            line(u32::MAX, &most, Some([u64::MAX, 0])),
        ] {
            assert_eq!(taken(&line), None, "{line}");
            assert!(!crate::slow_host_shown(&line), "{line}");
        }
        // The controls: a word of each kind is found.
        assert!(taken("workers 0 and 1 counted 9 and 3: scheduler failed").is_some());
        assert!(taken("intuence-kernel: alpha: a line").is_some());
        assert!(crate::slow_host_shown(&run(1, true)));
    }
}
