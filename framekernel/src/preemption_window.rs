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
//!
//! And how the window ends where the boot processor's timer dies while it waits (TASKS item 404): the boot flow
//! polls by its own clock ([`Looks`]), a worker there gives up after its own time ([`OwnTime`]), and the line says
//! since when no tick has come.
//!
//! And what a window that is thrown away had (TASKS item 461). Where the computer's own stalls held it up it is
//! measured again, and fairness is judged on the last one alone. One line for each such window says how uneven its
//! workers were ([`ThrownAway`]), and judges nothing either.
#![forbid(unsafe_code)]

use core::fmt;
use core::sync::atomic::{AtomicU64, Ordering};

use crate::runqueue::{ReadBack, TickWatch};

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
/// And how many beyond both are shown because their share failed. In a boot of 2026-12-26 with 65 processors the
/// last of four such came when the 16 uneven ones were used up, and nothing said how its window had been.
pub const SHOWN_FAILED: usize = 8;
/// The most processors for which it is shown who had each tick.
pub const SHOWN_HOLDERS: usize = 16;

/// How far apart a processor's two workers are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spread {
    /// 1.5 to 1 at the most.
    Even,
    /// Further, and the check of the shares let it pass.
    Uneven,
    /// The check didn't: further than 2 to 1, or one of them never ran.
    Failed,
}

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
    /// The uneven ones shown beyond the first [`SHOWN_FIRST`], the failed ones shown beyond those, and the ones
    /// with who had each tick.
    beyond: usize,
    failed: usize,
    holders: usize,
    /// Those not shown, of them the uneven ones, and of those the failed ones.
    left: usize,
    left_uneven: usize,
    left_failed: usize,
}

impl Shown {
    /// Which lines the next processor gets, whose workers are so far apart.
    pub fn next(&mut self, spread: Spread) -> Show {
        let one_more = |count: &mut usize| *count = count.saturating_add(1);
        let (uneven, failed) = (spread != Spread::Even, spread == Spread::Failed);
        let first = self.all < SHOWN_FIRST;
        let beyond = !first && uneven && self.beyond < SHOWN_UNEVEN;
        let last = !first && !beyond && failed && self.failed < SHOWN_FAILED;
        let window = first || beyond || last;
        let holders = uneven && window && self.holders < SHOWN_HOLDERS;
        one_more(&mut self.all);
        if uneven {
            one_more(&mut self.uneven);
        }
        if beyond {
            one_more(&mut self.beyond);
        }
        if last {
            one_more(&mut self.failed);
        }
        if holders {
            one_more(&mut self.holders);
        }
        if !window {
            one_more(&mut self.left);
            if uneven {
                one_more(&mut self.left_uneven);
            }
            if failed {
                one_more(&mut self.left_failed);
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

/// How many processors are not shown, how many of those were uneven and how many had a share that failed, so that
/// nothing is left out without a word. It names the last by the check's bound: this line judges nothing, and
/// "failed" is a word that a boot stops on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LeftOut(Shown);

impl fmt::Display for LeftOut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self(shown) = self;
        write!(
            f,
            "windows: {} of {} processors are not shown, {} of them with workers further apart than 1.5 to 1 and {} further apart than 2 to 1; who had each tick is shown for {} of {} uneven processors",
            shown.left,
            shown.all,
            shown.left_uneven,
            shown.left_failed,
            shown.holders,
            shown.uneven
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

/// When the boot flow looks at the processors' watches while it waits for the window's end (TASKS item 404): at
/// once, and then once in `every` TSC ticks of its own clock at most. It polls, and each look takes every
/// processor's queue lock: without this it would hold those locks nearly all the time, and so disturb the very
/// ticks that it counts.
#[derive(Clone, Copy, Debug)]
pub struct Looks {
    every: u64,
    last: Option<u64>,
}

impl Looks {
    /// None made yet.
    #[must_use]
    pub const fn once_in(every: u64) -> Self {
        Self { every, last: None }
    }

    /// Whether the boot flow looks at `now`, its own TSC. If so, that look is counted.
    pub fn due(&mut self, now: u64) -> bool {
        let due = self
            .last
            .is_none_or(|last| now.wrapping_sub(last) >= self.every);
        if due {
            self.last = Some(now);
        }
        due
    }
}

/// The time a worker has seen itself run (TASKS items 402 and 404): the steps between its readings of the TSC that
/// are shorter than a bound. In a longer one it was preempted, or its processor was away, and it counts nothing.
///
/// Each worker has one of its own, from its first reading on. Every run of the window has new workers, so a time
/// never adds up over two runs.
#[derive(Clone, Copy, Debug)]
pub struct OwnTime {
    last: u64,
    ran: u64,
}

impl OwnTime {
    /// Nothing seen yet, at the worker's first reading `now`.
    #[must_use]
    pub const fn from(now: u64) -> Self {
        Self { last: now, ran: 0 }
    }

    /// The worker's next reading, `now`: the step since the last one, if it is shorter than `bound`.
    pub fn step(&mut self, now: u64, bound: u64) -> Option<u64> {
        let step = now.wrapping_sub(self.last);
        self.last = now;
        if step >= bound {
            return None;
        }
        self.ran = self.ran.saturating_add(step);
        Some(step)
    }

    /// Whether the worker has seen itself run for `life` or longer.
    #[must_use]
    pub const fn outlived(&self, life: u64) -> bool {
        self.ran >= life
    }
}

/// Whether the boot processor's timer has died while the window waited (TASKS item 404; ADR-0013 R4's note): by
/// `end`, where the wait ended, the processor is short of the `wanted` ticks, and none came in the last second.
/// Then no later proof on that processor can count on its tick. A slow host whose ticks still come, however late,
/// is no such case.
#[must_use]
pub const fn timer_died(watch: &TickWatch, wanted: u64, end: u64, tsc_hz: u64) -> bool {
    watch.ticks < wanted && silent_for(watch, end) >= tsc_hz
}

/// Whether the boot processor has no tick left to count on where the window ended: its timer died
/// ([`timer_died`]), or it read back otherwise than it was set, and nobody can then say whether it goes on
/// ticking, or how fast. What a later proof says by a tick of the wrong rate can't be trusted, and a count far too
/// long makes such a proof last as long as it likes.
#[must_use]
pub const fn tick_lost(watch: &TickWatch, wanted: u64, end: u64, tsc_hz: u64) -> bool {
    matches!(watch.read_back, ReadBack::Otherwise(..)) || timer_died(watch, wanted, end, tsc_hz)
}

/// How long before `end` the watch's last tick came, or where it had none, how long before it the watch began. In
/// TSC ticks: `end` is the boot flow's reading and the tick's time is its processor's own, as in
/// `RunQueue::note_tick` for a run that is not the first.
#[must_use]
pub const fn silent_for(watch: &TickWatch, end: u64) -> u64 {
    end.saturating_sub(watch.last)
}

/// How the line of a window's run begins: how long the window lasted, which run it was, and what of the runs'
/// budget is spent.
#[derive(Clone, Copy, Debug)]
pub struct RunHead {
    pub elapsed_ms: u64,
    pub attempt: u32,
    pub spent_seconds: u64,
    pub budget_seconds: u64,
}

impl fmt::Display for RunHead {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "window of {} ms, run {}, {} s of {} spent: ",
            self.elapsed_ms, self.attempt, self.spent_seconds, self.budget_seconds
        )
    }
}

/// What that line says of a processor that is short of its ticks: how many came, and since when none has. The
/// second is what tells a dead timer from a slow one.
#[derive(Clone, Copy, Debug)]
pub struct ShortOfTicks {
    pub cpu: usize,
    pub ticks: u64,
    pub wanted: u64,
    /// [`silent_for`], in milliseconds.
    pub silent_ms: u64,
}

impl fmt::Display for ShortOfTicks {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "CPU {} took {} of {} ticks, none in the last {} ms",
            self.cpu, self.ticks, self.wanted, self.silent_ms
        )
    }
}

/// Whether `a` and `b` are further apart than 2 to 1: exactly where the fairness check, in `sched::prove`, does not
/// call two workers' counts fair. So a count of zero is beyond it, and two of them are.
#[must_use]
pub const fn beyond_two_to_one(a: u64, b: u64) -> bool {
    let (low, high) = if a < b { (a, b) } else { (b, a) };
    // In 128 bits, where the product can't overflow.
    low == 0 || high as u128 > low as u128 * 2
}

/// One processor of a window that is thrown away: its workers' numbers, what the two counted of their own time, by
/// which fairness is judged, and what its [`WindowLine`] would have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seen {
    pub cpu: usize,
    pub workers: [usize; 2],
    pub counts: [u64; 2],
    /// `None` where a worker had ended before the window did.
    pub shares: Option<Shares>,
    pub ticks: u64,
    /// In TSC ticks.
    pub longest: u64,
}

impl Seen {
    /// Whether its two counts are further apart than those of `other`, as ratios. Nothing is further apart than two
    /// counts of which one is zero, or both are.
    const fn further_apart(&self, other: &Self) -> bool {
        let (low, high) = self.low_and_high();
        let (other_low, other_high) = other.low_and_high();
        if low == 0 || other_low == 0 {
            return low == 0 && other_low != 0;
        }
        // In 128 bits, where neither product can overflow.
        high as u128 * other_low as u128 > other_high as u128 * low as u128
    }

    const fn low_and_high(&self) -> (u64, u64) {
        let [a, b] = self.counts;
        if a < b { (a, b) } else { (b, a) }
    }
}

/// What a window that is thrown away had (TASKS item 461), gathered one processor after the other in the proof's
/// order: the one whose workers' counts are furthest apart, the first of them in a tie, and how many processors there
/// are of each kind that the line counts. The same few words for a machine of any size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThrownAway {
    worst: Option<Seen>,
    all: usize,
    beyond: usize,
    turns_apart: usize,
    without_account: usize,
}

impl ThrownAway {
    /// Takes the next processor in.
    pub fn add(&mut self, seen: Seen) {
        let count = |kind: &mut usize, is: bool| *kind = kind.saturating_add(usize::from(is));
        let [a, b] = seen.counts;
        count(&mut self.all, true);
        count(&mut self.beyond, beyond_two_to_one(a, b));
        // Without an account nothing is known of the turns: neither that they are apart nor that they aren't.
        match seen.shares {
            Some(Shares {
                workers: [a, b], ..
            }) => count(&mut self.turns_apart, a.turns.abs_diff(b.turns) > 1),
            None => count(&mut self.without_account, true),
        }
        if self.worst.is_none_or(|worst| seen.further_apart(&worst)) {
            self.worst = Some(seen);
        }
    }

    /// The line on run `attempt`'s window, with a TSC that runs at `tsc_hz`; `None` without any processor, which no
    /// machine has.
    #[must_use]
    pub fn line(self, attempt: u32, tsc_hz: u64) -> Option<ThrownAwayLine> {
        self.worst.map(|worst| ThrownAwayLine {
            window: self,
            worst,
            attempt,
            tsc_hz,
        })
    }
}

/// What the kernel says of a window that is thrown away. It is a figure and no verdict, and no word of it is one that
/// a reader of the kernel's record takes for a failure (held in `xtask`'s `thrown_windows.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThrownAwayLine {
    window: ThrownAway,
    worst: Seen,
    attempt: u32,
    tsc_hz: u64,
}

impl fmt::Display for ThrownAwayLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { window, worst, .. } = self;
        let ([a, b], [count_a, count_b]) = (worst.workers, worst.counts);
        write!(
            f,
            "thrown away, run {}: CPU {} is the most uneven of {}, its workers {a} and {b} with {count_a} and {count_b} by their own counts, ",
            self.attempt, worst.cpu, window.all
        )?;
        match worst.shares {
            Some(Shares {
                workers: [a, b], ..
            }) => write!(f, "{} and {} turns", a.turns, b.turns)?,
            None => f.write_str("its account ended with a worker")?,
        }
        write!(
            f,
            ", {}, the longest gap {} ms; beyond 2 to 1: {}; turns more than one apart: {}",
            Ticks(worst.ticks),
            millis(worst.longest, self.tsc_hz),
            window.beyond,
            window.turns_apart
        )?;
        if window.without_account > 0 {
            write!(f, "; without an account: {}", window.without_account)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runqueue::{Account, DEFAULT_WEIGHT, FULL_CAPACITY, Leave, RunQueue, Times};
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

    /// A machine whose processors, in the proof's order, came out like this: the places of those whose window is
    /// shown, of those with who had each tick, and the line on what is left out.
    fn shown(spreads: &[Spread]) -> (Vec<usize>, Vec<usize>, Option<String>) {
        let mut shown = Shown::default();
        let (mut windows, mut holders) = (Vec::new(), Vec::new());
        for (place, &spread) in spreads.iter().enumerate() {
            let show = shown.next(spread);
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
        let (windows, holders, left) = shown(&[Spread::Even; 288]);
        assert_eq!((windows, holders), (places(0..16), Vec::new()));
        assert_eq!(
            left.unwrap(),
            "windows: 272 of 288 processors are not shown, 0 of them with workers further apart than 1.5 to 1 and 0 further apart than 2 to 1; who had each tick is shown for 0 of 0 uneven processors"
        );
        // All uneven: 16 more, and who had each tick of the first 16.
        let (windows, holders, left) = shown(&[Spread::Uneven; 288]);
        assert_eq!((windows, holders), (places(0..32), places(0..16)));
        assert_eq!(
            left.unwrap(),
            "windows: 256 of 288 processors are not shown, 256 of them with workers further apart than 1.5 to 1 and 0 further apart than 2 to 1; who had each tick is shown for 16 of 288 uneven processors"
        );
        // Uneven far beyond the first 16 alone: both lines, and the even ones between them have none.
        let mut uneven = [Spread::Even; 288];
        for place in [16, 100, 287] {
            uneven[place] = Spread::Uneven;
        }
        let (windows, holders, left) = shown(&uneven);
        assert_eq!(windows, [places(0..16), [16, 100, 287].to_vec()].concat());
        assert_eq!(holders, [16, 100, 287]);
        assert!(
            left.unwrap()
                .starts_with("windows: 269 of 288 processors are not shown, 0 of them ")
        );
    }

    /// A boot of 2026-12-26 on 65 processors: four shares failed, and the last of them came when the 16 uneven
    /// ones were used up. The places are that boot's, but for the four from 48 on: it said how many uneven ones it
    /// left out, and not which.
    #[test]
    fn a_share_that_failed_is_shown_after_the_uneven_ones_are_used_up() {
        let mut spreads = [Spread::Even; 65];
        for place in [
            1, 12, 13, 15, 20, 24, 25, 26, 27, 33, 34, 37, 38, 39, 40, 41, 46, 47, 48, 49, 50, 51,
            60, 61, 64,
        ] {
            spreads[place] = Spread::Uneven;
        }
        for place in [17, 21, 43, 53] {
            spreads[place] = Spread::Failed;
        }
        let (windows, holders, left) = shown(&spreads);
        assert_eq!(
            windows[16..],
            [
                17, 20, 21, 24, 25, 26, 27, 33, 34, 37, 38, 39, 40, 41, 43, 46, 53
            ]
        );
        assert_eq!(
            holders,
            [
                1, 12, 13, 15, 17, 20, 21, 24, 25, 26, 27, 33, 34, 37, 38, 39
            ]
        );
        assert_eq!(
            left.unwrap(),
            "windows: 32 of 65 processors are not shown, 8 of them with workers further apart than 1.5 to 1 and 0 further apart than 2 to 1; who had each tick is shown for 16 of 29 uneven processors"
        );
    }

    #[test]
    fn eight_shares_that_failed_are_shown_beyond_the_uneven_ones_and_the_rest_is_counted() {
        let (windows, holders, left) = shown(&[Spread::Failed; 288]);
        assert_eq!(windows, (0..40).collect::<Vec<_>>());
        assert_eq!(holders, (0..16).collect::<Vec<_>>());
        assert_eq!(
            left.unwrap(),
            "windows: 248 of 288 processors are not shown, 248 of them with workers further apart than 1.5 to 1 and 248 further apart than 2 to 1; who had each tick is shown for 16 of 288 uneven processors"
        );
        // One alone takes a place of the uneven ones, so all eight are left for later ones.
        let mut spreads = [Spread::Uneven; 288];
        spreads[16] = Spread::Failed;
        spreads[100..110].fill(Spread::Failed);
        let (windows, _, left) = shown(&spreads);
        assert_eq!(windows, (0..32).chain(100..108).collect::<Vec<_>>());
        assert!(
            left.unwrap()
                .contains(" 248 of them with workers further apart than 1.5 to 1 and 2 further ")
        );
    }

    #[test]
    fn a_small_machine_shows_every_processor_and_says_nothing_of_a_rest() {
        for count in [1, 2, 16] {
            let every: Vec<usize> = (0..count).collect();
            for spread in [Spread::Even, Spread::Uneven, Spread::Failed] {
                let holders = if spread == Spread::Even {
                    Vec::new()
                } else {
                    every.clone()
                };
                let spreads = alloc::vec![spread; count];
                assert_eq!(shown(&spreads), (every.clone(), holders, None));
            }
        }
        // 20 uneven ones are all shown, but not who had each tick of them all: that is said too.
        let (windows, holders, left) = shown(&[Spread::Uneven; 20]);
        assert_eq!((windows.len(), holders.len()), (20, 16));
        assert_eq!(
            left.unwrap(),
            "windows: 0 of 20 processors are not shown, 0 of them with workers further apart than 1.5 to 1 and 0 further apart than 2 to 1; who had each tick is shown for 16 of 20 uneven processors"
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
    fn the_boot_flow_looks_once_a_period_however_often_it_polls() {
        // A round of 1 us, for ten periods: the first look at once, then one a period.
        let mut looks = Looks::once_in(PERIOD);
        let from = u64::MAX - 3 * PERIOD;
        let at: Vec<u64> = (0..10 * PERIOD / 1000)
            .map(|round| round * 1000)
            .filter(|&at| looks.due(from.wrapping_add(at)))
            .collect();
        assert_eq!(at, (0..10).map(|n| n * PERIOD).collect::<Vec<_>>());
        // Back after the two workers' turns, it looks in its first round.
        let back = from.wrapping_add(12 * PERIOD);
        assert!(looks.due(back) && !looks.due(back + PERIOD - 1) && looks.due(back + PERIOD));
    }

    #[test]
    fn a_worker_gives_up_after_its_own_time_and_not_after_the_clock_s() {
        // The kernel's figures: steps below 3 ms count, and 12 s are a worker's life.
        const BOUND: u64 = 3 * MS;
        const LIFE: u64 = 12 * HZ;
        let mut own = OwnTime::from(7);
        let mut now = 7;
        let mut run = |own: &mut OwnTime, step: u64| {
            now += step;
            own.step(now, BOUND)
        };
        // 1 ms a round for half its life: every round counts.
        for _ in 0..6000 {
            assert_eq!(run(&mut own, MS), Some(MS));
        }
        // The machine stands still for 20 s, longer than a life: one long step, which counts nothing.
        assert_eq!(run(&mut own, 20 * HZ), None);
        // A step as long as the bound counts nothing either, and one just below it does.
        assert_eq!(run(&mut own, BOUND), None);
        assert_eq!(run(&mut own, BOUND - 1), Some(BOUND - 1));
        for _ in 0..5996 {
            assert_eq!(run(&mut own, MS), Some(MS));
        }
        // 11,999 ms less one tick so far: it goes on until the last tick of its life is there.
        assert!(!own.outlived(LIFE));
        assert_eq!(run(&mut own, MS), Some(MS));
        assert!(!own.outlived(LIFE));
        assert_eq!(run(&mut own, 1), Some(1));
        assert!(own.outlived(LIFE));
        // The next run's worker begins anew, whatever the time is.
        assert!(!OwnTime::from(now).outlived(1));
    }

    #[test]
    fn a_timer_is_dead_only_if_it_is_short_and_silent_for_a_second() {
        let end = 30 * HZ;
        let watch = |ticks: u64, silent: u64| TickWatch {
            ticks,
            last: end - silent,
            ..TickWatch::armed(end - 10 * HZ, PERIOD)
        };
        let died = |ticks, silent| timer_died(&watch(ticks, silent), 50, end, HZ);
        assert!(died(3, 9970 * MS) && died(49, HZ));
        // To the tick: a second less one is a slow host's, and so is a gap of any length once the ticks are there.
        assert!(!died(49, HZ - 1));
        assert!(!died(50, 9 * HZ) && !died(51, 9 * HZ));
        // No tick at all: silent since the watch was armed.
        let none = TickWatch::armed(end - 10 * HZ, PERIOD);
        assert_eq!(silent_for(&none, end), 10 * HZ);
        assert!(timer_died(&none, 50, end, HZ));
        // A tick every 300 ms (plan 4's D5): 33 of them in the window, and one within the last second.
        assert!(!died(33, 100 * MS));
        // A tick that its processor's own counter puts after the end is none in the past.
        assert_eq!(silent_for(&watch(1, 0), end - 5), 0);
    }

    #[test]
    fn a_timer_set_otherwise_is_not_counted_on_even_while_it_ticks() {
        let end = 30 * HZ;
        // All its ticks came, and the last one just now.
        let watch = |read_back| TickWatch {
            ticks: 50,
            last: end,
            read_back,
            ..TickWatch::armed(end - HZ, PERIOD)
        };
        let lost = |read_back| tick_lost(&watch(read_back), 50, end, HZ);
        assert!(lost(ReadBack::Otherwise(
            "initial count",
            3_125_000,
            625_000
        )));
        assert!(lost(ReadBack::Otherwise(
            "LVT entry",
            0x40,
            (1 << 17) | 0x40
        )));
        assert!(!lost(ReadBack::AsTimed));
        // Its registers could not be read: the check fails for it, but ticks that come are ticks.
        assert!(!lost(ReadBack::Unread));
        // A dead one is lost however it read back.
        let dead = TickWatch {
            read_back: ReadBack::AsTimed,
            ..TickWatch::armed(end - 10 * HZ, PERIOD)
        };
        assert!(tick_lost(&dead, 50, end, HZ));
    }

    #[test]
    fn the_short_line_names_the_cause_within_the_console_s_line() {
        let line = |elapsed_ms, attempt, spent_seconds, cpu, ticks, silent_ms| {
            let head = RunHead {
                elapsed_ms,
                attempt,
                spent_seconds,
                budget_seconds: crate::runqueue::WINDOW_RUNS_SECONDS,
            };
            let short = ShortOfTicks {
                cpu,
                ticks,
                wanted: 50,
                silent_ms,
            };
            std::format!("intuence-kernel: scheduler: {head}{short}: scheduler failed\n")
        };
        assert_eq!(
            line(10_000, 1, 10, 0, 3, 9970),
            "intuence-kernel: scheduler: window of 10000 ms, run 1, 10 s of 120 spent: CPU 0 took 3 of 50 ticks, none in the last 9970 ms: scheduler failed\n"
        );
        // The largest of each: a host that stood still for hours, the last run, the largest machine tested.
        let longest = line(9_999_999, 32, 9999, 767, 49, 9_999_999);
        assert!(longest.len() <= 160, "{}: {longest}", longest.len());
    }

    /// The processor at `place` of a window that is thrown away, with its workers' own counts, and their turns if
    /// there is an account of them.
    fn seen(place: usize, counts: [u64; 2], turns: Option<[u64; 2]>) -> Seen {
        let part = |turns| Part { turns, ran: 0 };
        Seen {
            cpu: place,
            workers: [2 * place, 2 * place + 1],
            counts,
            shares: turns.map(|turns| Shares {
                workers: turns.map(part),
                rest: Part::default(),
            }),
            ticks: 51,
            longest: 30 * MS,
        }
    }

    /// A window of processors with these counts, in the proof's order, and with equal turns.
    fn thrown_away(counts: &[[u64; 2]]) -> ThrownAway {
        let mut window = ThrownAway::default();
        for (place, &counts) in counts.iter().enumerate() {
            window.add(seen(place, counts, Some([17, 17])));
        }
        window
    }

    #[test]
    fn the_most_uneven_processor_is_shown_wherever_it_stands() {
        const MOST: u64 = u64::MAX;
        let worst = |counts: &[[u64; 2]]| thrown_away(counts).worst.unwrap().cpu;
        assert_eq!(worst(&[[7, 9]]), 0);
        // By the ratio, whichever worker has more, and not by the difference.
        assert_eq!(worst(&[[500, 900], [30, 10], [10, 29]]), 1);
        assert_eq!(worst(&[[500, 900], [10, 29], [30, 10]]), 2);
        // The first one in a tie, of equal ratios too.
        assert_eq!(worst(&[[200, 100], [1, 2], [300, 600]]), 0);
        assert_eq!(worst(&[[5, 5]; 288]), 0);
        // Nothing is further apart than a pair with a zero in it, and among those the first one stays.
        assert_eq!(worst(&[[1, MOST], [9, 0]]), 1);
        assert_eq!(worst(&[[1, MOST], [0, 0], [0, 1]]), 1);
        assert_eq!(worst(&[[1, MOST], [0, 1], [0, 0]]), 1);
        assert_eq!(worst(&[[0, 0], [1, MOST]]), 0);
        // Two ratios whose products don't fit in 64 bits.
        assert_eq!(worst(&[[MOST, MOST / 2 + 1], [MOST, MOST / 2]]), 1);
        // A large machine, the one at its beginning, in it and at its end.
        for place in [0, 1, 143, 287] {
            let mut counts = [[557, 556]; 288];
            counts[place] = [557, 171];
            assert_eq!(worst(&counts), place);
        }
        assert_eq!(ThrownAway::default().line(1, HZ), None);
    }

    #[test]
    fn beyond_two_to_one_begins_where_the_fairness_check_s_bound_ends() {
        // The check's own words, in `sched::prove`. Whoever changes them comes here, and changes both.
        let bound = "let fair = lo > 0 && lo * 2 >= hi;";
        assert_eq!(include_str!("sched.rs").matches(bound).count(), 1);
        let fair = |lo: u64, hi: u64| lo > 0 && lo * 2 >= hi;
        for (lo, hi) in [
            (0, 0),
            (0, 1),
            (1, 1),
            (1, 2),
            (1, 3),
            (171, 342),
            (171, 343),
            (u64::MAX / 2, u64::MAX - 1),
            (u64::MAX / 2, u64::MAX),
        ] {
            assert_eq!(beyond_two_to_one(lo, hi), !fair(lo, hi), "{lo} and {hi}");
            assert_eq!(beyond_two_to_one(hi, lo), !fair(lo, hi), "{hi} and {lo}");
        }
        // To the count: exactly 2 to 1 is within the bound, and one more is beyond it.
        assert!(!beyond_two_to_one(171, 342) && beyond_two_to_one(171, 343));
        // Where the check's own product would not fit.
        assert!(!beyond_two_to_one(u64::MAX, u64::MAX));
        let window = thrown_away(&[[171, 342], [343, 171], [0, 5], [9, 9]]);
        assert_eq!((window.all, window.beyond), (4, 2));
    }

    #[test]
    fn turns_are_apart_from_two_on_and_unknown_without_an_account() {
        let mut window = ThrownAway::default();
        let turns = [
            Some([17, 17]),
            Some([17, 18]),
            Some([18, 17]),
            Some([17, 19]),
            Some([25, 17]),
            None,
        ];
        for (place, turns) in turns.into_iter().enumerate() {
            window.add(seen(place, [9, 9], turns));
        }
        assert_eq!((window.all, window.turns_apart), (6, 2));
        assert_eq!(window.without_account, 1);
    }

    #[test]
    fn the_line_on_a_window_that_is_thrown_away_has_the_words_that_xtask_reads() {
        let line = |window: ThrownAway, attempt| window.line(attempt, HZ).unwrap().to_string();
        let window = thrown_away(&[[340_000_000, 339_000_000], [557_012_000, 171_034_000]]);
        assert_eq!(
            line(window, 1),
            "thrown away, run 1: CPU 1 is the most uneven of 2, its workers 2 and 3 with 557012000 and 171034000 by their own counts, 17 and 17 turns, 51 ticks, the longest gap 30 ms; beyond 2 to 1: 1; turns more than one apart: 0"
        );
        // One without an account stands among the others, and is counted.
        let mut window = window;
        window.add(seen(2, [340_000_000, 338_000_000], None));
        assert_eq!(
            line(window, 31),
            "thrown away, run 31: CPU 1 is the most uneven of 3, its workers 2 and 3 with 557012000 and 171034000 by their own counts, 17 and 17 turns, 51 ticks, the longest gap 30 ms; beyond 2 to 1: 1; turns more than one apart: 0; without an account: 1"
        );
        // Or it is the most uneven one itself: then its turns aren't known, and the line says why.
        window.add(seen(3, [900_000_000, 1], None));
        assert_eq!(
            line(window, 2),
            "thrown away, run 2: CPU 3 is the most uneven of 4, its workers 6 and 7 with 900000000 and 1 by their own counts, its account ended with a worker, 51 ticks, the longest gap 30 ms; beyond 2 to 1: 2; turns more than one apart: 0; without an account: 2"
        );
    }

    #[test]
    fn each_line_is_whole_at_its_largest_figures() {
        // The console sends a line longer than its buffer in parts and cuts none. This holds how long the three can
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
        // And the one on a window that is thrown away.
        let line = ThrownAway {
            worst: Some(Seen {
                cpu: usize::MAX,
                workers: [usize::MAX; 2],
                counts: [u64::MAX; 2],
                shares: Some(shares),
                ticks: u64::MAX,
                longest: u64::MAX,
            }),
            all: usize::MAX,
            beyond: usize::MAX,
            turns_apart: usize::MAX,
            without_account: usize::MAX,
        }
        .line(u32::MAX, 0)
        .unwrap()
        .to_string();
        assert_eq!(line.len(), 476, "{line}");
        assert!(line.contains(" ms; beyond 2 to 1: "), "{line}");
    }
}
