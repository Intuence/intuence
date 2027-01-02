//! How late this computer was while a start of the package ran (TASKS item 460).
//!
//! `package-test` refuses a start in which the kernel could not measure something, unless the record shows by another sign
//! that the computer was slow. Somebody then has to find out which of the two was the reason. So a small thread measures the
//! computer: it wants to wake every 10 ms, and notes when it did.
//!
//! **Nothing is judged by it.** It gives one line for somebody to read, and no rule of `package-test` sees that line. It isn't
//! in the path of a start either: nobody waits for the thread, and where it fails, the line says so.
//!
//! **What the line can't say** is whose fault it was. A system in the machine that keeps every processor busy makes this
//! thread late too, and a clock that jumps ahead looks like a computer that stood still.

use std::io::{self, Write as _};
use std::sync::{Arc, Mutex, TryLockError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use std::{iter, mem};

/// How long the thread wants to sleep each time.
const STEP: Duration = Duration::from_millis(10);

/// How long the end of a start waits at most for the thread's notes.
const AT_MOST: Duration = Duration::from_secs(1);

/// A start that took at least this long is told of in tenths too.
const IN_TENTHS: Duration = Duration::from_secs(10);

/// The watch on this computer during one start. Its line is printed when it goes away, unless somebody took the line before:
/// so a start that ends in a way nobody thought of has one too.
pub(super) struct Watch(State);

enum State {
    Runs {
        began: Instant,
        thread: JoinHandle<()>,
        /// When the thread woke, since the beginning. Once this is gone, the thread ends at its next waking.
        woke: Arc<Mutex<Vec<Duration>>>,
    },
    /// It is stopped, with what the thread noted, or why there is nothing.
    Over(Result<Seen, String>),
    /// Somebody has its line.
    Told,
}

/// What the thread noted.
struct Seen {
    /// When it woke, since the beginning.
    woke: Vec<Duration>,
    /// When it was stopped, or its last waking where it had ended by itself.
    until: Duration,
    /// Whether it had ended by itself.
    by_itself: bool,
}

impl Watch {
    /// The watch on a start that began at `began`.
    pub(super) fn since(began: Instant) -> Self {
        Self::with_sleep(began, || thread::sleep(STEP))
    }

    /// As [`Watch::since`], with `sleep` in the place of the thread's own.
    fn with_sleep(began: Instant, mut sleep: impl FnMut() + Send + 'static) -> Self {
        let woke = Arc::new(Mutex::new(Vec::new()));
        let notes = Arc::downgrade(&woke);
        let thread = thread::Builder::new().spawn(move || {
            loop {
                sleep();
                let at = began.elapsed();
                let Some(notes) = notes.upgrade() else { return };
                let Ok(mut notes) = notes.lock() else { return };
                notes.push(at);
            }
        });
        Watch(match thread {
            Ok(thread) => State::Runs {
                began,
                thread,
                woke,
            },
            Err(e) => State::Over(Err(format!("its thread could not be started: {e}"))),
        })
    }

    /// Ends the watch, if it still runs. Nobody waits for the thread.
    pub(super) fn stop(&mut self) {
        let State::Runs {
            began,
            thread,
            woke,
        } = &self.0
        else {
            return;
        };
        // Before its notes are gone: behind that it ends because it has to.
        let by_itself = thread.is_finished();
        let now = began.elapsed();
        let seen = taken(woke, AT_MOST).map(|woke| {
            let last = woke.last().copied().unwrap_or_default();
            Seen {
                woke,
                until: if by_itself { last } else { now },
                by_itself,
            }
        });
        self.0 = State::Over(seen);
    }

    /// Ends the watch and gives its line, once.
    pub(super) fn line(&mut self) -> Option<String> {
        self.stop();
        let processors = || thread::available_parallelism().ok().map(usize::from);
        match mem::replace(&mut self.0, State::Told) {
            State::Over(seen) => Some(told(&seen, processors())),
            State::Runs { .. } | State::Told => None,
        }
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        if let Some(line) = self.line() {
            // Without `println!`, which panics where nobody takes the output: no start may end by this.
            let _ = writeln!(io::stdout(), "{line}");
        }
    }
}

/// The thread's notes, out of its hands. It holds them for a moment at each waking, and nobody waits for that longer than
/// `limit`.
fn taken(woke: &Mutex<Vec<Duration>>, limit: Duration) -> Result<Vec<Duration>, String> {
    let from = Instant::now();
    loop {
        match woke.try_lock() {
            Ok(mut woke) => return Ok(mem::take(&mut *woke)),
            Err(TryLockError::Poisoned(_)) => {
                return Err("its thread broke off while it wrote".to_owned());
            }
            Err(TryLockError::WouldBlock) if from.elapsed() >= limit => {
                let limit = limit.as_millis();
                return Err(format!("its notes were not free within {limit} ms"));
            }
            Err(TryLockError::WouldBlock) => thread::sleep(Duration::from_millis(1)),
        }
    }
}

/// The line on what was seen, on a computer with so many processors, where that is known.
fn told(seen: &Result<Seen, String>, processors: Option<usize>) -> String {
    let with = processors.map_or_else(String::new, |count| format!(" with {count} processor(s)"));
    let said = seen
        .as_ref()
        .map_or_else(|why| format!("no figures, since {why}"), Seen::figures);
    format!(
        "xtask: package-test: this computer{with}, by a thread that wanted to wake every {} ms: {said}; nothing is judged by it (TASKS item 460)",
        STEP.as_millis()
    )
}

/// A stretch without waking: from when to when.
type Stretch = (Duration, Duration);

/// How long a stretch was: nothing where the clock went back.
fn length((from, to): Stretch) -> Duration {
    to.saturating_sub(from)
}

/// How much of a stretch lies between `from` and `to` and behind the sleep that the thread wanted.
fn late_between(stretch: Stretch, from: Duration, to: Duration) -> Duration {
    let late_from = stretch.0 + STEP;
    stretch.1.min(to).saturating_sub(late_from.max(from))
}

fn in_ms(time: Duration) -> String {
    format!("{:.1}", time.as_secs_f64() * 1000.0)
}

impl Seen {
    /// The figures, as the line has them.
    fn figures(&self) -> String {
        let begins = iter::once(Duration::ZERO).chain(self.woke.iter().copied());
        let mut stretches: Vec<Stretch> = begins.zip(self.woke.iter().copied()).collect();
        // The last sleep was cut off. It counts where it was already too long.
        let last = self.woke.last().copied().unwrap_or_default();
        let open = self.until > last + STEP;
        if open {
            stretches.push((last, self.until));
        }
        let mut late: Vec<Duration> = stretches
            .iter()
            .map(|one| length(*one).saturating_sub(STEP))
            .collect();
        late.sort_unstable();

        let mut said = vec![format!(
            "it woke {} times in {:.1} s",
            self.woke.len(),
            self.until.as_secs_f64()
        )];
        if let (Some(median), Some(most)) = (late.get(late.len() / 2), late.last()) {
            said.push(format!(
                "late by {} ms in the median and by {} ms at most",
                in_ms(*median),
                in_ms(*most)
            ));
            let [ten, fifty, hundred] = [10, 50, 100].map(|ms| {
                let bound = Duration::from_millis(ms);
                late.iter().filter(|late| **late > bound).count()
            });
            said.push(format!(
                "by more than 10, 50 and 100 ms {ten}, {fifty} and {hundred} times"
            ));
        }
        if let Some(longest) = stretches.iter().copied().max_by_key(|one| length(*one)) {
            said.push(format!(
                "longest without waking: {} ms, from {:.1} s {}",
                in_ms(length(longest)),
                longest.0.as_secs_f64(),
                if open && longest.1 == self.until {
                    "to the end"
                } else {
                    "on"
                }
            ));
        }
        if self.until >= IN_TENTHS {
            let tenth = self.until / 10;
            let shares: Vec<String> = (0..10)
                .map(|n| {
                    let (from, to) = (tenth * n, tenth * (n + 1));
                    let late: Duration = stretches
                        .iter()
                        .map(|one| late_between(*one, from, to))
                        .sum();
                    format!("{:.0}", 100.0 * late.as_secs_f64() / tenth.as_secs_f64())
                })
                .collect();
            said.push(format!(
                "late for {} % of each tenth of that time",
                shares.join(", ")
            ));
        }
        let back = stretches.iter().filter(|(from, to)| to < from).count();
        if back > 0 {
            said.push(format!("the clock went back {back} time(s)"));
        }
        if self.by_itself {
            said.push(format!(
                "it ended by itself after {:.1} s",
                self.until.as_secs_f64()
            ));
        }
        said.join("; ")
    }
}

/// No test here goes by how late a real thread was: the computers that run them are slow at times, and that is what this file
/// is about.
#[cfg(test)]
mod tests {
    use std::sync::mpsc::{self, Receiver, RecvError, Sender};

    use super::*;
    use crate::{LATE_TIMER, NOT_MEASURED, slow_host_shown};

    /// What a thread noted that went without waking so often, for so many microseconds each, and was stopped `rest`
    /// microseconds behind that.
    fn seen(stretches: &[(usize, u64)], rest: u64) -> Seen {
        let mut now = Duration::ZERO;
        let mut woke = Vec::new();
        for (times, micros) in stretches {
            for _ in 0..*times {
                now += Duration::from_micros(*micros);
                woke.push(now);
            }
        }
        Seen {
            woke,
            until: now + Duration::from_micros(rest),
            by_itself: false,
        }
    }

    /// The test's end of a sleep that it leads.
    struct Led {
        asleep: Receiver<()>,
        wake: Sender<()>,
    }

    impl Led {
        /// The thread sleeps and wakes so many times, and sleeps again. Its notes are written by then.
        fn wakes(&self, times: usize) {
            self.asleep.recv().expect("it sleeps");
            for _ in 0..times {
                self.wake.send(()).expect("it waits for this");
                self.asleep.recv().expect("it sleeps again");
            }
        }
    }

    /// A sleep that tells the test of itself, and lasts until the test ends it. It panics once the test's end is gone.
    fn led() -> (impl FnMut() + Send + 'static, Led) {
        let (sleeps, asleep) = mpsc::channel();
        let (wake, wakes) = mpsc::channel();
        let sleep = move || {
            sleeps.send(()).expect("the test listens");
            wakes.recv().expect("the test leads");
        };
        (sleep, Led { asleep, wake })
    }

    #[test]
    fn every_figure_is_by_the_wakings() {
        let steady = 10_300;
        let noted = seen(
            &[
                (200, steady),
                (1, 224_000),
                (1, 30_000),
                (1, 70_000),
                (97, steady),
            ],
            5_000,
        );
        assert_eq!(
            told(&Ok(noted), Some(10)),
            "xtask: package-test: this computer with 10 processor(s), by a thread that wanted to wake every 10 ms: it woke 300 times in 3.4 s; late by 0.3 ms in the median and by 214.0 ms at most; by more than 10, 50 and 100 ms 3, 2 and 1 times; longest without waking: 224.0 ms, from 2.1 s on; nothing is judged by it (TASKS item 460)"
        );
    }

    #[test]
    fn one_long_stall_counts_once() {
        let said = seen(&[(1, 10_000), (1, 250_000), (1, 10_000)], 0).figures();
        assert!(said.starts_with("it woke 3 times in 0.3 s; "), "{said}");
        assert!(said.contains(" and by 240.0 ms at most; "), "{said}");
        let counts = "; by more than 10, 50 and 100 ms 1, 1 and 1 times; ";
        assert!(said.contains(counts), "{said}");
    }

    /// Late by exactly 10, 50 and 100 ms, and by a microsecond more than 100.
    #[test]
    fn more_than_a_bound_is_not_the_bound() {
        let said = seen(&[(1, 20_000), (1, 60_000), (1, 110_000), (1, 110_001)], 0).figures();
        let counts = "; by more than 10, 50 and 100 ms 3, 2 and 1 times; ";
        assert!(said.contains(counts), "{said}");
    }

    #[test]
    fn a_stretch_that_lasts_to_the_end_counts() {
        let said = seen(&[(2, 10_000)], 500_000).figures();
        assert_eq!(
            said,
            "it woke 2 times in 0.5 s; late by 0.0 ms in the median and by 490.0 ms at most; by more than 10, 50 and 100 ms 1, 1 and 1 times; longest without waking: 500.0 ms, from 0.0 s to the end"
        );
        let never = seen(&[], 3_000_000).figures();
        assert!(never.starts_with("it woke 0 times in 3.0 s; "), "{never}");
        assert!(never.ends_with(" 3000.0 ms, from 0.0 s to the end"));
        // A sleep that was cut off in its time is no lateness.
        let usual = seen(&[(2, 10_000)], 9_000).figures();
        assert!(usual.contains(" and by 0.0 ms at most; "), "{usual}");
        assert!(!usual.contains("to the end"), "{usual}");
        // Nothing was noted, and it was stopped at once.
        assert_eq!(seen(&[], 0).figures(), "it woke 0 times in 0.0 s");
    }

    /// The clock goes back by 990 ms.
    #[test]
    fn a_clock_that_goes_back_is_told_of_and_is_no_lateness() {
        let mut noted = seen(&[(100, 10_000)], 0);
        noted.woke.extend([STEP, STEP * 2]);
        noted.until = Duration::from_millis(25);
        let said = noted.figures();
        assert!(said.contains(" and by 0.0 ms at most; "), "{said}");
        assert!(said.ends_with("; the clock went back 1 time(s)"), "{said}");
    }

    #[test]
    fn a_slow_stretch_stands_in_its_tenth() {
        // From 6 to 8 s of 20 it was late for half of the time.
        let slow = seen(&[(600, 10_000), (100, 20_000), (1_200, 10_000)], 0).figures();
        let shares = "; late for 0, 0, 0, 50, 0, 0, 0, 0, 0, 0 % of each tenth of that time";
        assert!(slow.ends_with(shares), "{slow}");
        // One stall, late from 1 to 3 s of 20.
        let stall = seen(&[(99, 10_000), (1, 2_010_000), (1_700, 10_000)], 0).figures();
        let shares = "; late for 50, 50, 0, 0, 0, 0, 0, 0, 0, 0 % of each tenth of that time";
        assert!(stall.ends_with(shares), "{stall}");
        // 9.99 s are too short for it.
        let short = seen(&[(999, 10_000)], 0).figures();
        assert!(!short.contains("tenth"), "{short}");
    }

    /// Whoever reads a log by the words of a check that was not measured, or by the signs of a slow host, doesn't find this
    /// line.
    #[test]
    fn the_line_has_no_word_of_a_slow_host_s_signs() {
        let mut back = seen(&[(1_200, 10_000), (1, 900_000)], 700_000);
        back.woke.push(STEP);
        back.by_itself = true;
        for noted in [Ok(back), Err("its thread could not be started".to_owned())] {
            let line = told(&noted, Some(3));
            assert!(!line.contains(NOT_MEASURED), "{line}");
            assert!(!line.contains(LATE_TIMER), "{line}");
            assert!(!slow_host_shown(&line), "{line}");
            assert!(slow_host_shown(&format!("{line}\n{LATE_TIMER}")));
        }
    }

    #[test]
    fn a_watch_without_figures_says_why() {
        let woke = Mutex::new(vec![STEP]);
        let held = woke.lock().expect("no other holder");
        let why = taken(&woke, Duration::ZERO);
        drop(held);
        assert_eq!(why, Err("its notes were not free within 0 ms".to_owned()));
        assert_eq!(
            told(&Err("nobody knows".to_owned()), None),
            "xtask: package-test: this computer, by a thread that wanted to wake every 10 ms: no figures, since nobody knows; nothing is judged by it (TASKS item 460)"
        );
        assert_eq!(taken(&woke, Duration::ZERO), Ok(vec![STEP]));
    }

    #[test]
    fn a_thread_that_ended_by_itself_is_told_of() {
        let (sleep, led) = led();
        let mut watch = Watch::with_sleep(Instant::now(), sleep);
        led.wakes(3);
        drop(led);
        let State::Runs { thread, .. } = &watch.0 else {
            panic!("the thread was not started");
        };
        while !thread.is_finished() {
            thread::yield_now();
        }
        let line = watch.line().expect("its line");
        assert!(line.contains(": it woke 3 times in "), "{line}");
        assert!(line.contains("; it ended by itself after "), "{line}");
    }

    #[test]
    fn a_stopped_thread_ends_and_its_line_comes_once() {
        let (sleep, led) = led();
        let mut watch = Watch::with_sleep(Instant::now(), sleep);
        led.wakes(2);
        let line = watch.line().expect("its line");
        assert!(line.contains(": it woke 2 times in "), "{line}");
        assert!(!line.contains("by itself"), "{line}");
        assert_eq!(watch.line(), None);
        // It wakes once more, and doesn't sleep again.
        led.wake.send(()).expect("it still sleeps");
        assert_eq!(led.asleep.recv(), Err(RecvError));
    }
}
