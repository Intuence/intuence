//! What the preemption proof's window shows of its processors' turns (TASKS item 402; ADR-0013), apart from the
//! proof, which runs in the kernel alone (`sched::run_window`), so that the host tests it.
//!
//! The scheduler gives contexts of equal weight equal turns, and not equal time: at each tick the next one runs,
//! however long the last turn was. Where a host brings the ticks late, the times of a processor's two workers can
//! come out uneven with nothing wrong in the scheduler. The fairness check sees those times alone. The lines here
//! put beside them the window's ticks, the longest gap between two of them, and each context's turns and time by the
//! scheduler's own account; and where the two workers are further apart than 1.5 to 1, who had each tick.
//!
//! **Equal turns alone don't show a fair scheduler.** A turn ends with a switch, and a context that keeps the
//! processor over several ticks had one turn. So a worker with three times the weight has as many turns as the
//! other, each three ticks long. What shows it is that the turns together are fewer than the ticks: then a tick
//! switched nothing. With equal weights and more than one context ready every tick switches, however late it comes,
//! since the scheduler charges a context by ticks and never by time.
//!
//! **The lines judge nothing:** every bound and every verdict stays the proof's.
#![forbid(unsafe_code)]

use core::fmt;
use core::sync::atomic::{AtomicU64, Ordering};

/// The turns a context had, each counted when it ended, and the time it ran, in its processor's TSC ticks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Part {
    pub turns: u64,
    pub ran: u64,
}

impl Part {
    /// What came to it since `before`, an earlier reading of the same context. Both sums only rise.
    #[must_use]
    pub const fn since(self, before: Self) -> Self {
        Self {
            turns: self.turns.saturating_sub(before.turns),
            ran: self.ran.saturating_sub(before.ran),
        }
    }

    /// What is left of it without `other`, which is a part of it.
    const fn without(self, other: Self) -> Self {
        self.since(other)
    }
}

/// A processor at one moment, its queue's clock: its two workers, and everything that ran there, they among it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reading {
    /// `None` where one of the two has ended: its account went with it, and is never shown as nothing.
    pub workers: Option<[Part; 2]>,
    pub all: Part,
}

/// What came to a processor's contexts in a window: its two workers, and the rest, which on the boot processor is
/// the boot flow.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shares {
    pub workers: [Part; 2],
    pub rest: Part,
}

impl Shares {
    /// What came between two readings of one processor, `opened` where its window opened and `closed` where it
    /// closed. A worker that had not run at the first has nothing there. `None` where a worker had ended.
    #[must_use]
    pub fn between(opened: &Reading, closed: &Reading) -> Option<Self> {
        let ([a, b], [a_before, b_before]) = (closed.workers?, opened.workers?);
        let workers = [a.since(a_before), b.since(b_before)];
        let [a, b] = workers;
        Some(Self {
            workers,
            rest: closed.all.since(opened.all).without(a).without(b),
        })
    }

    /// Whether the scheduler's account has the two workers further apart than 1.5 to 1.
    #[must_use]
    pub const fn uneven(&self) -> bool {
        let [a, b] = self.workers;
        beyond_three_to_two(a.ran, b.ran)
    }
}

/// Whether `a` and `b` are further apart than 1.5 to 1: where it is shown who had each tick. It is no bound
/// of the check, whose own is 2 to 1.
#[must_use]
pub const fn beyond_three_to_two(a: u64, b: u64) -> bool {
    let (low, high) = if a < b { (a, b) } else { (b, a) };
    // In 128 bits, where neither product can overflow.
    high as u128 * 2 > low as u128 * 3
}

/// The most ticks of a window for which it is kept who had them. A window has 50, and a few more where one
/// processor waits for another's.
pub const TICKS_KEPT: usize = 64;

/// Which slot ran, in the low bits of a tick's word, below the gap before it.
const SLOT_BITS: u32 = 8;

/// Who had each of a processor's ticks in the window: which slot of its run queue the window's `n`th tick found
/// running, and the gap before that tick, in TSC ticks. The processor's own tick writes it while the window
/// watches, one store a tick under its queue's lock; the boot flow reads it after it took that lock to end the
/// watch. So no ordering is asked of the words themselves.
#[derive(Debug)]
pub struct Holders([AtomicU64; TICKS_KEPT]);

impl Holders {
    /// Nothing kept.
    #[must_use]
    pub const fn new() -> Self {
        Self([const { AtomicU64::new(0) }; TICKS_KEPT])
    }

    /// Keeps that the window's tick `nth`, from 0, found `slot` running, `gap` TSC ticks after the one before. A
    /// tick past the last place is not kept, and nothing is written.
    pub fn keep(&self, nth: u64, slot: usize, gap: u64) {
        let place = usize::try_from(nth).ok().and_then(|nth| self.0.get(nth));
        if let Some(word) = place {
            // Beyond any slot of a run queue where it does not fit, which none is.
            let slot = u64::try_from(slot).unwrap_or(u64::MAX).min(SLOT_MASK);
            word.store((gap.min(GAP_MAX) << SLOT_BITS) | slot, Ordering::Relaxed);
        }
    }

    /// The first `ticks` of those kept: each one's slot and gap.
    pub fn first(&self, ticks: u64) -> impl Iterator<Item = (u64, u64)> + '_ {
        let ticks = usize::try_from(ticks).unwrap_or(usize::MAX);
        self.0.iter().take(ticks).map(|word| {
            let word = word.load(Ordering::Relaxed);
            (word & SLOT_MASK, word >> SLOT_BITS)
        })
    }
}

impl Default for Holders {
    fn default() -> Self {
        Self::new()
    }
}

/// A slot's bits in a tick's word, and the longest gap that fits above them: over 270 days at 3 GHz.
const SLOT_MASK: u64 = (1 << SLOT_BITS) - 1;
const GAP_MAX: u64 = u64::MAX >> SLOT_BITS;

/// `ticks` of a TSC that runs at `tsc_hz`, in milliseconds.
const fn millis(ticks: u64, tsc_hz: u64) -> u64 {
    let a_millisecond = tsc_hz / 1000;
    ticks / if a_millisecond == 0 { 1 } else { a_millisecond }
}

/// The one of a processor's contexts that is no worker.
const fn rest_of(boot: bool) -> &'static str {
    if boot {
        "the boot flow"
    } else {
        "anything else"
    }
}

/// The processors whose window's line is shown however their shares came out: the first of the proof's order, the
/// boot processor among them. A large machine has hundreds, its serial port can be slow, and these lines judge
/// nothing (ADR-0018).
pub const SHOWN_FIRST: usize = 16;
/// And how many beyond them are shown because their workers are further apart than 1.5 to 1.
pub const SHOWN_UNEVEN: usize = 16;
/// The most processors for which it is shown who had each tick.
pub const SHOWN_HOLDERS: usize = 16;

/// Which lines one processor gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Show {
    /// Its [`WindowLine`].
    pub window: bool,
    /// Its [`HoldersLine`].
    pub holders: bool,
}

/// Counts the processors in the proof's order, says which lines each one gets, and in the end what was left out
/// ([`Shown::left_out`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    /// The processors so far, and of them the uneven ones: further apart than 1.5 to 1.
    all: usize,
    uneven: usize,
    /// The uneven ones shown beyond the first [`SHOWN_FIRST`], and those with who had each tick.
    beyond: usize,
    holders: usize,
    /// Those not shown, and of them the uneven ones.
    left: usize,
    left_uneven: usize,
}

impl Shown {
    /// Which lines the next processor gets, whose workers are `uneven` or not.
    pub fn next(&mut self, uneven: bool) -> Show {
        let one_more = |count: &mut usize| *count = count.saturating_add(1);
        let first = self.all < SHOWN_FIRST;
        let window = first || (uneven && self.beyond < SHOWN_UNEVEN);
        let holders = uneven && window && self.holders < SHOWN_HOLDERS;
        one_more(&mut self.all);
        if uneven {
            one_more(&mut self.uneven);
        }
        if window && !first {
            one_more(&mut self.beyond);
        }
        if holders {
            one_more(&mut self.holders);
        }
        if !window {
            one_more(&mut self.left);
            if uneven {
                one_more(&mut self.left_uneven);
            }
        }
        Show { window, holders }
    }

    /// The line on what was left out, if anything was: a processor, or who had each tick of an uneven one.
    #[must_use]
    pub fn left_out(self) -> Option<LeftOut> {
        (self.left > 0 || self.holders < self.uneven).then_some(LeftOut(self))
    }
}

/// How many processors are not shown, and how many of those were uneven, so that nothing is left out without a
/// word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LeftOut(Shown);

impl fmt::Display for LeftOut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self(shown) = self;
        write!(
            f,
            "windows: {} of {} processors are not shown, {} of them with workers further apart than 1.5 to 1; who had each tick is shown for {} of {} such processors",
            shown.left, shown.all, shown.left_uneven, shown.holders, shown.uneven
        )
    }
}

/// `count` of the window's ticks, as its lines have them.
struct Ticks(u64);

impl fmt::Display for Ticks {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self(count) = self;
        write!(f, "{count} tick{}", if *count == 1 { "" } else { "s" })
    }
}

/// A processor's window: its ticks, the longest gap between two of them, and its [`Shares`]. Where every tick
/// switched, the contexts' turns together are as many as the ticks.
#[derive(Clone, Copy, Debug)]
pub struct WindowLine {
    /// The processor's index, and whether the boot flow is on it.
    pub cpu: usize,
    pub boot: bool,
    /// Its two workers' numbers.
    pub workers: [usize; 2],
    /// `None` where a worker had ended before the window did.
    pub shares: Option<Shares>,
    /// The ticks its window had, the longest gap between two of them, in TSC ticks, and the TSC's rate.
    pub ticks: u64,
    pub longest: u64,
    pub tsc_hz: u64,
}

impl fmt::Display for WindowLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ms = |ticks| millis(ticks, self.tsc_hz);
        write!(
            f,
            "CPU {}'s window: {}, the longest gap {} ms; ",
            self.cpu,
            Ticks(self.ticks),
            ms(self.longest)
        )?;
        let [a, b] = self.workers;
        let Some(Shares {
            workers: [ran_a, ran_b],
            rest,
        }) = self.shares
        else {
            return write!(
                f,
                "worker {a} or {b} had ended before it did, and its account with it"
            );
        };
        write!(
            f,
            "by the scheduler's account {} had {} turn{} in {} ms, worker {a} {} in {} ms, worker {b} {} in {} ms",
            rest_of(self.boot),
            rest.turns,
            if rest.turns == 1 { "" } else { "s" },
            ms(rest.ran),
            ran_a.turns,
            ms(ran_a.ran),
            ran_b.turns,
            ms(ran_b.ran),
        )
    }
}

/// Who had each of a processor's ticks, in their order, each with its milliseconds. Only for one whose workers are
/// further apart than 1.5 to 1, by their own counts or by the scheduler's account ([`Show::holders`]).
#[derive(Clone, Copy, Debug)]
pub struct HoldersLine<'a> {
    pub cpu: usize,
    pub boot: bool,
    /// Its two workers' numbers, and their slots in its run queue.
    pub workers: [usize; 2],
    pub slots: [usize; 2],
    pub holders: &'a Holders,
    /// The ticks its window had: more than were kept, where it had more than [`TICKS_KEPT`].
    pub ticks: u64,
    pub tsc_hz: u64,
}

impl fmt::Display for HoldersLine<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ([a, b], [slot_a, slot_b]) = (self.workers, self.slots);
        write!(f, "CPU {}'s window: who had ", self.cpu)?;
        if self.ticks > TICKS_KEPT as u64 {
            write!(f, "each of the first {TICKS_KEPT} of its ")?;
        } else if self.ticks == 1 {
            f.write_str("its ")?;
        } else {
            f.write_str("each of its ")?;
        }
        write!(
            f,
            "{}, in ms (- {}, {a} and {b} its workers):",
            Ticks(self.ticks),
            rest_of(self.boot)
        )?;
        let mut comma = "";
        for (slot, gap) in self.holders.first(self.ticks) {
            let ms = millis(gap, self.tsc_hz);
            let is = |own: usize| u64::try_from(own).is_ok_and(|own| own == slot);
            if is(slot_a) {
                write!(f, "{comma} {a} {ms}")?;
            } else if is(slot_b) {
                write!(f, "{comma} {b} {ms}")?;
            } else {
                write!(f, "{comma} - {ms}")?;
            }
            comma = ",";
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runqueue::{
        Account, DEFAULT_WEIGHT, FULL_CAPACITY, Leave, ReadBack, RunQueue, Times,
    };
    use alloc::string::{String, ToString};
    use alloc::vec::Vec;

    /// A TSC of 1 GHz, so a millisecond is a million ticks, and the timer's period.
    const HZ: u64 = 1_000_000_000;
    const MS: u64 = HZ / 1000;
    const PERIOD: u64 = 10 * MS;

    /// A processor as the kernel runs it: its queue, its two workers in slots 1 and 2, each one's account, and what
    /// its ticks kept.
    struct Machine {
        queue: RunQueue<u32>,
        accounts: [Account; 3],
        holders: Holders,
        now: u64,
    }

    impl Machine {
        fn new() -> Self {
            Self::with_weights([DEFAULT_WEIGHT; 2])
        }

        fn with_weights([a, b]: [u32; 2]) -> Self {
            let mut queue = RunQueue::new();
            assert_eq!(queue.push_weighted(0x1000, a, None).ok(), Some(1));
            assert_eq!(queue.push_weighted(0x2000, b, None).ok(), Some(2));
            Self {
                queue,
                accounts: [Account::ZERO; 3],
                holders: Holders::new(),
                now: 5 * MS,
            }
        }

        /// The timer's tick, `gap` after the one before it, as `sched::on_tick` takes it.
        fn tick(&mut self, gap: u64) {
            self.now += gap;
            self.queue.begin(self.now);
            let ended = self.queue.current();
            if let Some((nth, gap)) = self.queue.note_tick(self.now, || ReadBack::AsTimed, || 0) {
                self.holders.keep(nth, ended, gap);
            }
            let _ = self.queue.tick(0x3000);
            self.queue.finish();
            let next = self.queue.current();
            if next != ended {
                if ended != 0 {
                    let _ = self.accounts[ended].charge(
                        self.queue.last_stretch(),
                        FULL_CAPACITY,
                        Leave::Involuntary,
                    );
                }
                if next != 0 {
                    let owed = self.queue.take_owed(next);
                    self.accounts[next].settle(owed);
                }
            }
        }

        /// As `sched::reading_of` has it, from the same parts.
        fn reading(&self) -> Reading {
            let part = |slot: usize| {
                let account = self.queue.account_at_clock(slot, self.accounts[slot]);
                Part {
                    turns: account.voluntary + account.involuntary,
                    ran: account.run,
                }
            };
            let ran = |times: Times| times.busy + times.idle;
            Reading {
                workers: Some([part(1), part(2)]),
                all: Part {
                    turns: self.queue.switches(),
                    ran: self.queue.times_at_clock().map_or(0, ran),
                },
            }
        }
    }

    #[test]
    fn the_account_and_the_ticks_are_two_measures_of_one_window() {
        // 51 ticks, some of them late, and a window that opens after a few, as the kernel's does: in the boot
        // flow's turn.
        let mut machine = Machine::new();
        for _ in 0..3 {
            machine.tick(PERIOD);
        }
        assert_eq!(machine.queue.current(), 0);
        let opened = machine.reading();
        let start = machine.now;
        machine.queue.arm_watch(start, PERIOD);
        let gaps: Vec<u64> = (0..51)
            .map(|i| [10, 31, 14, 10, 70][i % 5] * MS + i as u64)
            .collect();
        for &gap in &gaps {
            machine.tick(gap);
        }
        machine.queue.disarm_watch();
        let shares = Shares::between(&opened, &machine.reading()).unwrap();

        // What the ticks kept are the window's gaps, one for one, and their sum is the window.
        let kept: Vec<(u64, u64)> = machine.holders.first(51).collect();
        assert_eq!(kept.iter().map(|(_, gap)| *gap).collect::<Vec<_>>(), gaps);
        assert_eq!(
            kept.iter().map(|(_, gap)| gap).sum::<u64>(),
            machine.now - start
        );
        // Every tick switched, so each context's turns and time are the same by both, and the turns together are as
        // many as the ticks. Equal turns are not equal time.
        let by_ticks = |slot: u64| Part {
            turns: kept.iter().filter(|(s, _)| *s == slot).count() as u64,
            ran: kept
                .iter()
                .filter(|(s, _)| *s == slot)
                .map(|(_, gap)| gap)
                .sum(),
        };
        assert_eq!(shares.rest, by_ticks(0));
        assert_eq!(shares.workers, [by_ticks(1), by_ticks(2)]);
        assert_eq!(shares.rest.turns, 17);
        assert_eq!(shares.workers.map(|worker| worker.turns), [17, 17]);
        assert_ne!(shares.workers[0].ran, shares.workers[1].ran);
    }

    #[test]
    fn a_heavier_worker_has_as_many_turns_and_only_the_ticks_tell_them_apart() {
        // What planted boot F1 showed: the scheduler gives a worker of three times the weight its three ticks one
        // after the other, and they are one turn. So the turns are equal, and fewer than the ticks.
        let mut machine = Machine::with_weights([3 * DEFAULT_WEIGHT, DEFAULT_WEIGHT]);
        machine.tick(PERIOD);
        while machine.queue.current() != 0 {
            machine.tick(PERIOD);
        }
        let opened = machine.reading();
        machine.queue.arm_watch(machine.now, PERIOD);
        for _ in 0..50 {
            machine.tick(PERIOD);
        }
        let ticks = machine.queue.watch().ticks;
        let shares = Shares::between(&opened, &machine.reading()).unwrap();
        let [heavier, other] = shares.workers;
        assert_eq!([shares.rest.turns, heavier.turns, other.turns], [10; 3]);
        assert_eq!([heavier.ran, other.ran], [30 * PERIOD, 10 * PERIOD]);
        assert!(shares.uneven());
        assert_eq!(ticks, 50);
        let order: Vec<u64> = machine.holders.first(5).map(|(slot, _)| slot).collect();
        assert_eq!(order, [0, 1, 1, 1, 2]);
    }

    #[test]
    fn a_worker_that_had_not_run_when_the_window_opened_has_its_whole_account_in_it() {
        // Before the processor's first scheduling event: no times, no account, no switch.
        let mut machine = Machine::new();
        let opened = machine.reading();
        let nothing = Reading {
            workers: Some([Part::default(); 2]),
            all: Part::default(),
        };
        assert_eq!(opened, nothing);
        machine.queue.arm_watch(machine.now, PERIOD);
        for _ in 0..3 {
            machine.tick(PERIOD);
        }
        let closed = machine.reading();
        let shares = Shares::between(&opened, &closed).unwrap();
        assert_eq!(
            shares.workers,
            [Part {
                turns: 1,
                ran: PERIOD
            }; 2]
        );
        // The processor's times begin at its first event, so the boot flow's stretch before it is in none.
        assert_eq!(shares.rest, Part { turns: 1, ran: 0 });
        // A reading that is not later than the first, which the kernel never makes, gives nothing below 0.
        assert_eq!(Shares::between(&closed, &opened), Some(Shares::default()));
        // A worker that has ended took its account along: no shares then, and never a worker without a turn.
        let ended = Reading {
            workers: None,
            ..closed
        };
        assert_eq!(Shares::between(&opened, &ended), None);
        assert_eq!(Shares::between(&ended, &closed), None);
    }

    #[test]
    fn who_had_each_tick_is_shown_only_beyond_one_and_a_half_to_one() {
        assert!(!beyond_three_to_two(0, 0));
        assert!(!beyond_three_to_two(200, 300) && !beyond_three_to_two(300, 200));
        assert!(beyond_three_to_two(200, 301) && beyond_three_to_two(301, 200));
        assert!(beyond_three_to_two(0, 1));
        assert!(!beyond_three_to_two(u64::MAX, u64::MAX));
        assert!(beyond_three_to_two(u64::MAX, u64::MAX / 2));
        let uneven = |a: u64, b: u64| {
            let part = |ran| Part { turns: 17, ran };
            let workers = [part(a), part(b)];
            Shares {
                workers,
                ..Shares::default()
            }
            .uneven()
        };
        assert!(uneven(562 * MS, 243 * MS) && !uneven(601 * MS, 502 * MS));
    }

    fn window_line(
        boot: bool,
        shares: impl Into<Option<Shares>>,
        ticks: u64,
        longest: u64,
    ) -> String {
        WindowLine {
            cpu: if boot { 0 } else { 287 },
            boot,
            workers: if boot { [0, 1] } else { [574, 575] },
            shares: shares.into(),
            ticks,
            longest,
            tsc_hz: HZ,
        }
        .to_string()
    }

    #[test]
    fn the_window_line_has_the_words_that_the_trial_reads() {
        let part = |turns, ms| Part {
            turns,
            ran: ms * MS,
        };
        let shares = Shares {
            workers: [part(17, 566), part(17, 245)],
            rest: part(17, 655),
        };
        assert_eq!(
            window_line(true, shares, 51, 84 * MS),
            "CPU 0's window: 51 ticks, the longest gap 84 ms; by the scheduler's account the boot flow had 17 turns in 655 ms, worker 0 17 in 566 ms, worker 1 17 in 245 ms"
        );
        // The planted boot F1, whose turns are 32 in all: the ticks are the window's own number and not theirs.
        let shares = Shares {
            workers: [part(11, 309), part(11, 109)],
            rest: part(10, 87),
        };
        assert_eq!(
            window_line(true, shares, 52, 15 * MS),
            "CPU 0's window: 52 ticks, the longest gap 15 ms; by the scheduler's account the boot flow had 10 turns in 87 ms, worker 0 11 in 309 ms, worker 1 11 in 109 ms"
        );
        let shares = Shares {
            workers: [part(25, 251), part(25, 249)],
            rest: part(1, 0),
        };
        assert_eq!(
            window_line(false, shares, 51, 11 * MS),
            "CPU 287's window: 51 ticks, the longest gap 11 ms; by the scheduler's account anything else had 1 turn in 0 ms, worker 574 25 in 251 ms, worker 575 25 in 249 ms"
        );
        assert_eq!(
            window_line(true, None::<Shares>, 1, 11 * MS),
            "CPU 0's window: 1 tick, the longest gap 11 ms; worker 0 or 1 had ended before it did, and its account with it"
        );
    }

    /// A machine whose processors, in the proof's order, are uneven or not: the places of those whose window is
    /// shown, of those with who had each tick, and the line on what is left out.
    fn shown(uneven: &[bool]) -> (Vec<usize>, Vec<usize>, Option<String>) {
        let mut shown = Shown::default();
        let (mut windows, mut holders) = (Vec::new(), Vec::new());
        for (place, &uneven) in uneven.iter().enumerate() {
            let show = shown.next(uneven);
            assert!(
                show.window || !show.holders,
                "{place}: who had each tick, without the window"
            );
            if show.window {
                windows.push(place);
            }
            if show.holders {
                holders.push(place);
            }
        }
        (
            windows,
            holders,
            shown.left_out().map(|line| line.to_string()),
        )
    }

    #[test]
    fn a_large_machine_shows_its_first_sixteen_and_sixteen_uneven_ones_more() {
        let places = |range: core::ops::Range<usize>| range.collect::<Vec<_>>();
        // 288 processors, all even: the first 16, and a word on the rest.
        let (windows, holders, left) = shown(&[false; 288]);
        assert_eq!((windows, holders), (places(0..16), Vec::new()));
        assert_eq!(
            left.unwrap(),
            "windows: 272 of 288 processors are not shown, 0 of them with workers further apart than 1.5 to 1; who had each tick is shown for 0 of 0 such processors"
        );
        // All uneven: 16 more, and who had each tick of the first 16.
        let (windows, holders, left) = shown(&[true; 288]);
        assert_eq!((windows, holders), (places(0..32), places(0..16)));
        assert_eq!(
            left.unwrap(),
            "windows: 256 of 288 processors are not shown, 256 of them with workers further apart than 1.5 to 1; who had each tick is shown for 16 of 288 such processors"
        );
        // Uneven far beyond the first 16 alone: both lines, and the even ones between them have none.
        let mut uneven = [false; 288];
        for place in [16, 100, 287] {
            uneven[place] = true;
        }
        let (windows, holders, left) = shown(&uneven);
        assert_eq!(windows, [places(0..16), [16, 100, 287].to_vec()].concat());
        assert_eq!(holders, [16, 100, 287]);
        assert!(
            left.unwrap()
                .starts_with("windows: 269 of 288 processors are not shown, 0 of them ")
        );
    }

    #[test]
    fn a_small_machine_shows_every_processor_and_says_nothing_of_a_rest() {
        for count in [1, 2, 16] {
            let every: Vec<usize> = (0..count).collect();
            for uneven in [false, true] {
                let holders = if uneven { every.clone() } else { Vec::new() };
                let uneven = alloc::vec![uneven; count];
                assert_eq!(shown(&uneven), (every.clone(), holders, None));
            }
        }
        // 20 uneven ones are all shown, but not who had each tick of them all: that is said too.
        let (windows, holders, left) = shown(&[true; 20]);
        assert_eq!((windows.len(), holders.len()), (20, 16));
        assert_eq!(
            left.unwrap(),
            "windows: 0 of 20 processors are not shown, 0 of them with workers further apart than 1.5 to 1; who had each tick is shown for 16 of 20 such processors"
        );
    }

    /// A line of who had each tick: `ticks` of them, `gap` apart, the boot flow and the workers one after the other.
    fn holders_line(ticks: u64, gap: u64) -> String {
        let holders = Holders::new();
        for nth in 0..ticks {
            holders.keep(nth, usize::try_from(nth % 3).unwrap(), gap);
        }
        HoldersLine {
            cpu: 0,
            boot: true,
            workers: [0, 1],
            slots: [1, 2],
            holders: &holders,
            ticks,
            tsc_hz: HZ,
        }
        .to_string()
    }

    #[test]
    fn the_second_line_says_who_had_each_tick() {
        assert_eq!(
            holders_line(5, 12 * MS + 999_999),
            "CPU 0's window: who had each of its 5 ticks, in ms (- the boot flow, 0 and 1 its workers): - 12, 0 12, 1 12, - 12, 0 12"
        );
        // A tick that switched nothing shows the same context twice (plan 3's control F4), and one that is neither
        // worker is shown as the rest, whatever its slot.
        let holders = Holders::new();
        for (nth, slot) in [(0, 2), (1, 2), (2, 9)] {
            holders.keep(nth, slot, MS);
        }
        let line = HoldersLine {
            cpu: 3,
            boot: false,
            workers: [6, 7],
            slots: [1, 2],
            holders: &holders,
            ticks: 3,
            tsc_hz: HZ,
        };
        assert_eq!(
            line.to_string(),
            "CPU 3's window: who had each of its 3 ticks, in ms (- anything else, 6 and 7 its workers): 7 1, 7 1, - 1"
        );
        assert_eq!(
            holders_line(1, 15 * MS),
            "CPU 0's window: who had its 1 tick, in ms (- the boot flow, 0 and 1 its workers): - 15"
        );
        assert_eq!(
            holders_line(0, 0),
            "CPU 0's window: who had each of its 0 ticks, in ms (- the boot flow, 0 and 1 its workers):"
        );
    }

    #[test]
    fn a_window_of_more_ticks_than_are_kept_says_so_and_writes_nothing_past_the_end() {
        let holders = Holders::new();
        for nth in 0..TICKS_KEPT as u64 {
            holders.keep(nth, 1, MS);
        }
        let kept: Vec<_> = holders.first(u64::MAX).collect();
        assert_eq!(kept.len(), TICKS_KEPT);
        for nth in [TICKS_KEPT as u64, 73, u64::MAX] {
            holders.keep(nth, 2, 9 * MS);
        }
        assert_eq!(holders.first(u64::MAX).collect::<Vec<_>>(), kept);
        let line = holders_line(73, MS);
        assert!(
            line.contains("who had each of the first 64 of its 73 ticks, in ms "),
            "{line}"
        );
        assert_eq!(line.matches(',').count(), 63 + 2, "{line}");
        assert!(holders_line(64, MS).contains("who had each of its 64 ticks, in ms "));
        // The first line has the window's own number of ticks, however many were kept: the planted boot F5's.
        let part = |turns, ms| Part {
            turns,
            ran: ms * MS,
        };
        let shares = Shares {
            workers: [part(17, 494), part(17, 171)],
            rest: part(16, 144),
        };
        let line = window_line(true, shares, 82, 11 * MS);
        assert!(
            line.starts_with("CPU 0's window: 82 ticks, the longest gap 11 ms; "),
            "{line}"
        );
        // A gap or a slot past its bits is kept as the largest there is, and never as another tick's.
        holders.keep(0, usize::MAX, u64::MAX);
        assert_eq!(holders.first(1).next(), Some((SLOT_MASK, GAP_MAX)));
    }

    #[test]
    fn each_line_is_whole_at_its_largest_figures() {
        // The console sends a line longer than its buffer in parts and cuts none. This holds how long the two can
        // get, so that whoever changes their words sees it.
        let most = Part {
            turns: u64::MAX,
            ran: u64::MAX,
        };
        let shares = Shares {
            workers: [most; 2],
            rest: most,
        };
        let line = WindowLine {
            cpu: usize::MAX,
            boot: false,
            workers: [usize::MAX; 2],
            shares: Some(shares),
            ticks: u64::MAX,
            longest: u64::MAX,
            tsc_hz: 0,
        }
        .to_string();
        assert_eq!(line.len(), 356, "{line}");
        assert!(line.ends_with(" ms"), "{line}");
        // 64 ticks, the window's whole budget of 10 s before each, which no window can have.
        let line = holders_line(64, 10 * HZ);
        assert_eq!(line.len(), 666, "{line}");
        assert_eq!(line.matches(" 10000").count(), 64, "{line}");
    }
}
