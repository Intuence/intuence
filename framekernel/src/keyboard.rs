//! The keyboard's core (ADR-0022 I2, I4, I6 and I7; TASKS items 289, K2, 427 and 429): the queue, the
//! loan, the records of keys down and the record of the screen's loan, with the secure attention
//! key's mark in it. Pure: no interrupt, no object, no lock and no allocation. K3 keeps one
//! [`Keyboard`] in one `SpinLock`, taken only with interrupts off, and calls it from the keyboard's
//! interrupt handler, `keyboard_read`, the two lenders, the screen's way back, a program's end and
//! the keyboard's thread.
//!
//! **What it holds.**
//! - The queue of I7, with its drop rule: *D*, the number of keys whose press is queued or was
//!   read and whose release is not yet queued, never exceeds the queue's free places. So a press
//!   needs *D* + 2 free places, a repeat *D* + 1 and a queue less than half full, and a release of
//!   a key counted in *D* always fits. With 64 places, *D* stops at 63.
//! - The present loan: its number, never used again in a boot, and its holder's process ID. Never
//!   a reference to an object or a process (P11).
//! - Three records of keys down:
//!   - every key the decoder gave, whichever loan it came under: a key already down here is a
//!     repeat (I5). A loss clears it ([`Keyboard::forget_down`]);
//!   - the present loan's own (I6), cleared when a loan begins;
//!   - the chord's filter's own, of the Control and Alt keys alone (I4 and KB5 as Amendment 2 has
//!     them; TASKS item 313). A press enters a key, and only its release takes it out. A loss, a
//!     loan's start and a loan's end leave it as it is.
//! - The record of the screen's loan (I4, Amendment 2; TASKS item 427; `keyboard/screen.rs`): whose
//!   it is, whether the screen has been given, and what ended it first. If that was the chord, it
//!   is the mark. The keyboard is lent only to the process whose record this is, and its loan ends
//!   where the record goes out, both in one hold of the lock.
//!
//! **A key never crosses into another loan** (I2 as Amendment 2 has it; TASKS item 429). Nothing is
//! queued while nothing is lent, and both ends of a loan empty the queue. So a key that is there when
//! a loan is to begin is the kernel's own fault: no loan begins, and the number of such keys is kept
//! for the keyboard's check ([`Keyboard::begin_loan`], [`Keyboard::keys_left_waiting`]).
//!
//! **What is not here.** The objects and their `readable` signal, the thread, the interrupt, the
//! system call and the process's flag are K3's. [`Keyboard::readable`] says what the signal must
//! be, so that the thread can set it from the queue's state under the lock. The process's flag is
//! set where the record goes out ([`Keyboard::end_screen`]).
//!
//! **Nothing typed is printed** (KB9): the queue, the records and the events have no `Debug`
//! outside the host tests, and [`Keyboard`]'s own prints counts only.

mod keys;
mod queue;
mod screen;

pub use keys::Keys;
pub use queue::{EVENT_BYTES, Event, Kind, Queue};
pub use screen::{Cause, NotBegun, Out, Over};

use screen::Screen;

/// The kernel's queue: 64 events, 1 KiB (I7).
pub const CAPACITY: usize = 64;

/// The chord's Delete: page 0x07's "Delete Forward" (I4). The keypad's Delete is not it.
const DELETE: u16 = 0x4C;
/// Left and right Control, and left and right Alt.
const CONTROLS: [u16; 2] = [0xE0, 0xE4];
const ALTS: [u16; 2] = [0xE2, 0xE6];
/// The usages a key event may carry (I3): `0x00` to `0x03` are not keys.
const KEYS: core::ops::RangeInclusive<u16> = 0x04..=0xE7;

/// A loan of the keyboard (I2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Loan {
    /// The loan's number: from 1, never used twice in a boot.
    pub number: u64,
    /// The holder's process ID, which the kernel never uses twice in a boot (ADR-0005 C1).
    pub holder: u64,
}

/// What the handler's one write did with a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Write {
    /// Queued for the present loan. The handler wakes the keyboard's thread.
    Queued,
    /// Dropped by I7's rule, and counted; the next event queued carries the flag.
    Dropped,
    /// To nobody, and not a drop: a release or repeat of a key the present loan never saw
    /// pressed (I6), or a usage that is no key.
    Withheld,
    /// Nothing is lent: the key was decoded for the chord, and goes nowhere.
    NotLent,
    /// The chord: Delete was pressed while a Control and an Alt were held, or a Delete that wasn't
    /// yet the chord's was released. The loan of the keyboard it ended, if one was on (I4): a loan
    /// of the screen whose end it asks for stands in the thread's notice. The handler wakes the
    /// keyboard's thread.
    Chord(Option<Loan>),
    /// The chord's Delete again: its release, or a repeat that has nothing to end. To nobody, and
    /// nothing is said of it.
    ChordKey,
}

/// What a read gave (I1's answers that come from the queue).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Read {
    /// This many events, oldest first, at the start of the buffer.
    Events(usize),
    /// The loan is on and nothing is queued.
    ShouldWait,
    /// The handle's loan has ended: nothing is read after that.
    LoanEnded,
}

/// Why the keyboard was not lent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The secure attention key ended a loan of this process in this boot (I4).
    Escaped,
    /// The process does not have the screen (KB2): its loan's record is not there, or the screen
    /// has not been given to it yet, or something other than the chord has ended that loan.
    NoDisplay,
    /// The keyboard is lent.
    Lent,
    /// A key is still queued, though nothing is lent. The kernel has failed (I2), and the keyboard is
    /// lent to nobody for the rest of this boot, since nothing takes that key out.
    KeyWaiting,
    /// No loan number is left.
    Exhausted,
}

/// The keyboard's state, with a queue of `CAP` events.
#[derive(Clone)]
#[cfg_attr(test, derive(PartialEq, Eq))]
pub struct Keyboard<const CAP: usize> {
    queue: Queue<CAP>,
    present: Option<Loan>,
    /// The last loan number given; 0 before the first.
    last_loan: u64,
    /// Every key down that the decoder gave, whichever loan it came under.
    down: Keys,
    /// The present loan's keys counted in *D*: pressed during it, the press queued or read, the
    /// release not yet queued (I6, I7).
    held: Keys,
    /// The present loan's keys whose press was dropped, until their release.
    lost: Keys,
    /// The chord's filter's own record: the Control and Alt keys that are down (KB5).
    filter: Keys,
    /// The note that the chord's Delete is down: its repeats and its release go to nobody.
    chord_delete: bool,
    /// The record of the screen's loan, and its last end. The mark is in it.
    screen: Screen,
    /// Chords since the thread last asked: `Some(Some(holder))` if one ended a loan.
    notice: Option<Option<u64>>,
    /// The notices there have been: for each the thread writes one line (wrapping).
    notices: u64,
    /// The next event queued carries the flag.
    flag_next: bool,
    /// Events dropped in this boot (saturating).
    dropped: u64,
    /// Keys that were queued when a loan was to begin and nothing was lent: 0 unless the kernel failed.
    keys_left_waiting: usize,
}

impl<const CAP: usize> core::fmt::Debug for Keyboard<CAP> {
    /// Counts and the loans only, never a key (KB9).
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Keyboard")
            .field("queued", &self.queue.len())
            .field("loan", &self.present)
            .field("screen", &self.screen.out())
            .field("dropped", &self.dropped)
            .finish_non_exhaustive()
    }
}

impl<const CAP: usize> Default for Keyboard<CAP> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const CAP: usize> Keyboard<CAP> {
    pub const fn new() -> Self {
        Self {
            queue: Queue::new(),
            present: None,
            last_loan: 0,
            down: Keys::EMPTY,
            held: Keys::EMPTY,
            lost: Keys::EMPTY,
            filter: Keys::EMPTY,
            chord_delete: false,
            screen: Screen::NONE,
            notice: None,
            notices: 0,
            flag_next: false,
            dropped: 0,
            keys_left_waiting: 0,
        }
    }

    /// The handler's one write: a key the decoder gave, `pressed` or released, whose last byte
    /// arrived at `time` microseconds (I4, I6, I7).
    ///
    /// The chord is looked for first, before any queue and any drop decision. A key already down
    /// is a repeat. Then the present loan's record decides who gets it: a release or repeat of a
    /// key this loan never saw pressed goes to nobody.
    pub fn write_key(&mut self, usage: u16, pressed: bool, time: u64) -> Write {
        if !KEYS.contains(&usage) {
            return Write::Withheld;
        }
        let repeat = pressed && self.down.contains(usage);
        if pressed {
            self.down.insert(usage);
        } else {
            self.down.remove(usage);
        }

        // The chord's filter (I4, KB5), on its own record.
        if CONTROLS.contains(&usage) || ALTS.contains(&usage) {
            if pressed {
                self.filter.insert(usage);
            } else {
                self.filter.remove(usage);
            }
        }
        if usage == DELETE
            && let Some(write) = self.filter_delete(pressed, time)
        {
            return write;
        }

        if self.present.is_none() {
            return Write::NotLent;
        }
        let d = self.held.count();
        if pressed && !repeat {
            if self.queue.free() >= d + 2 {
                self.held.insert(usage);
                return self.queue_event(usage, Kind::Pressed, time);
            }
            self.lost.insert(usage);
            return self.drop_event();
        }
        if pressed {
            if self.held.contains(usage) {
                if self.queue.free() > d && self.queue.len() < CAP / 2 {
                    return self.queue_event(usage, Kind::Repeated, time);
                }
                return self.drop_event();
            }
            if self.lost.contains(usage) {
                return self.drop_event();
            }
            return Write::Withheld;
        }
        if self.held.contains(usage) {
            // Counted in D, so it fits: the rule above keeps a place for it.
            self.held.remove(usage);
            return self.queue_event(usage, Kind::Released, time);
        }
        if self.lost.contains(usage) {
            self.lost.remove(usage);
            return self.drop_event();
        }
        Write::Withheld
    }

    /// What the filter does with a Delete (I4 and KB5 as Amendment 2 has them; TASKS item 313):
    /// `None` if it is a key like any other. In this order:
    ///
    /// 1. Pressed while a Control and an Alt are held, also if Delete is thought to be down
    ///    already: the chord, and the note is set. If the note was set before and the chord has
    ///    nothing left to end, neither of the keyboard nor of the screen, this is a repeat, whose
    ///    line is written once, and nothing is said again.
    /// 2. Released while both are held, without the note: the chord too. The press had reached the
    ///    program as an ordinary key. No note is left, since Delete has just come up.
    /// 3. With the note: to nobody. The release clears it.
    ///
    /// So no Delete that carries a Control and an Alt is ever queued. An event's modifiers are the
    /// present loan's keys, and a press that enters a Control or an Alt there enters it in the
    /// filter's record as well.
    ///
    /// **Accepted by name (KB13).** A Control or an Alt whose release was lost, or that a lost byte
    /// turned into the other side's, counts as held until that key is released. Until then Delete
    /// with the other one alone can end a loan. A chord that is held until it repeats ends a loan
    /// that begins meanwhile. After a lost release of the chord's own Delete, the next Delete alone
    /// goes to nobody. An end that nobody meant is the safe failure.
    fn filter_delete(&mut self, pressed: bool, time: u64) -> Option<Write> {
        let noted = self.chord_delete;
        if self.chord_held() && (pressed || !noted) {
            self.chord_delete = pressed;
            if noted && self.present.is_none() && !self.screen.has_one_to_end() {
                return Some(Write::ChordKey);
            }
            return Some(Write::Chord(self.escape(time)));
        }
        if noted {
            self.chord_delete = pressed;
            return Some(Write::ChordKey);
        }
        None
    }

    /// The chord, whose Delete came at `time`, all of it in the handler's one hold of the lock: ends the
    /// present loan and empties its queue, if one is on; marks the process that has the screen, or is
    /// on its way to it, unless something else ended that loan first; and leaves the thread its
    /// notice, on which it starts the screen's way back. The keyboard's loan that it ended.
    ///
    /// Without a record of the screen's loan it marks nobody. It still ends the keyboard's loan,
    /// though none is on without that record.
    fn escape(&mut self, time: u64) -> Option<Loan> {
        let ended = self.present;
        if ended.is_some() {
            self.close();
        }
        let holder = self
            .screen
            .keys_came(time)
            .or(ended.map(|loan| loan.holder));
        if self.notice.is_none() {
            // Not at each press: a chord that comes before the thread has asked adds no line.
            self.notices = self.notices.wrapping_add(1);
        }
        self.notice = match (self.notice, holder) {
            // A chord that ended a loan is kept over one that ended none.
            (Some(Some(holder)), None) => Some(Some(holder)),
            _ => Some(holder),
        };
        ended
    }

    /// Either Control and either Alt are in the filter's record, whichever loan they were pressed
    /// under.
    fn chord_held(&self) -> bool {
        CONTROLS.iter().any(|&u| self.filter.contains(u))
            && ALTS.iter().any(|&u| self.filter.contains(u))
    }

    fn queue_event(&mut self, usage: u16, kind: Kind, time: u64) -> Write {
        let event = Event {
            time,
            usage,
            kind,
            modifiers: self.held.modifiers(),
            dropped_before: self.flag_next,
        };
        if self.queue.push(event) {
            self.flag_next = false;
            Write::Queued
        } else {
            self.drop_event()
        }
    }

    fn drop_event(&mut self) -> Write {
        self.dropped = self.dropped.saturating_add(1);
        self.flag_next = true;
        Write::Dropped
    }

    /// Ends the present loan: nothing queued for it reaches anyone (I2).
    fn close(&mut self) {
        self.present = None;
        self.queue.clear();
        self.flag_next = false;
    }

    /// `keyboard_read`'s core: takes up to `out.len()` events of loan `loan` out of the queue,
    /// oldest first, into `out` (I1). The caller refuses an empty buffer before it gets here.
    pub fn read(&mut self, loan: u64, out: &mut [Event]) -> Read {
        if self.present.map(|p| p.number) != Some(loan) {
            return Read::LoanEnded;
        }
        let mut n = 0;
        for slot in out.iter_mut() {
            let Some(event) = self.queue.pop() else { break };
            *slot = event;
            n += 1;
        }
        if n == 0 {
            Read::ShouldWait
        } else {
            Read::Events(n)
        }
    }

    /// Whether loan `loan`'s object has `readable` raised (I1, I7): while it is the present loan
    /// and an event is queued, and for good once it has ended. The keyboard's thread sets the
    /// signal from this, under the lock.
    pub fn readable(&self, loan: u64) -> bool {
        match self.present {
            Some(p) if p.number == loan => !self.queue.is_empty(),
            _ => loan != 0 && loan <= self.last_loan,
        }
    }

    /// Whether the secure attention key ended a loan of `holder` in this boot, which both lenders
    /// ask first (I4, P11), and the screen's lender again before it answers for a loan that was over
    /// early. `escaped` is the process's own flag, read in this same hold of the lock. It is set in
    /// the hold in which the record with the mark goes out, so one of the two always says it.
    pub fn is_escaped(&self, holder: u64, escaped: bool) -> bool {
        escaped || self.screen.mark() == Some(holder)
    }

    /// The first step of the screen's lender (`handover.rs`), for its loan `loan` to `holder`: if
    /// this process may have the screen and no other loan of it is there, `leave` takes it from the
    /// console, and the record goes in. All of it is one hold of the lock, so from here on the
    /// chord finds the loan.
    ///
    /// # Errors
    ///
    /// [`NotBegun`], with nothing changed.
    pub fn begin_screen<E>(
        &mut self,
        loan: u64,
        holder: u64,
        escaped: bool,
        leave: impl FnOnce() -> Result<(), E>,
    ) -> Result<(), NotBegun<E>> {
        if self.is_escaped(holder, escaped) {
            return Err(NotBegun::Escaped);
        }
        self.screen.begin(loan, holder, leave)
    }

    /// The last question of the screen's lender, asked once the loan can be mapped: is the record
    /// of `loan` still there, and has nothing ended it? Then the screen counts as given, and the
    /// keyboard may follow it.
    pub fn give_screen(&mut self, loan: u64) -> bool {
        self.screen.give(loan)
    }

    /// The end of loan `loan` of the screen, for whatever reason, in one hold of the lock (I2, I4,
    /// KB1): its record goes out, the keyboard's loan ends, and if the chord ended the screen's loan
    /// first, `flag` sets the process's own flag. `gave_back`: the program closed its handle to the
    /// screen. `now` is the monotonic clock in microseconds, read in this same hold: the loan's end is
    /// kept with it, or with the chord's own time ([`Over::at`]). True if the keyboard's loan ended
    /// with it, so that the thread has work. If there is no record of that loan, nothing changes.
    pub fn end_screen(
        &mut self,
        loan: u64,
        gave_back: bool,
        now: u64,
        flag: impl FnOnce(),
    ) -> bool {
        let Some(over) = self.screen.end(loan, gave_back, now) else {
            return false;
        };
        if over.cause == Cause::KeysCame {
            flag();
        }
        let keys = self.present.is_some();
        if keys {
            self.close();
        }
        keys
    }

    /// The last thread of the process `holder` has been counted out. If it has the screen, or is to
    /// get it, and nothing ended that loan before, this did.
    pub fn program_ended(&mut self, holder: u64) {
        self.screen.program_ended(holder);
    }

    /// What ended the last loan of the screen that the process `holder` had, or was to have:
    /// [`Cause::Running`] while nothing has, and any other answer is final. `None` if the core knows
    /// nothing of it, since it never had one or another loan has ended since.
    pub fn cause_of(&self, holder: u64) -> Option<Cause> {
        self.screen.cause_of(holder)
    }

    /// The record of the screen's loan, while there is one.
    pub const fn screen(&self) -> Option<Out> {
        self.screen.out()
    }

    /// The last loan of the screen that is over.
    pub const fn last_over(&self) -> Option<Over> {
        self.screen.over()
    }

    /// Lends the keyboard to `holder` (I2): a new loan number, and the loan's records cleared
    /// (I6). Only to the process that has the screen (KB2), which is asked here, in the same hold of
    /// the lock: the record is there, is this process's, says that the screen was given, and
    /// nothing has ended that loan. A program that has ended, or that gave the screen back, does
    /// not have it; only one that the chord escaped from is answered as that.
    ///
    /// **Not while a key is still queued** (I2; TASKS item 429). The end of a loan empties the queue, so
    /// such a key means that the kernel has failed. The refusal uses up no loan number and leaves the
    /// queue as it is, so every later try is refused too: the keyboard is lent to nobody for the rest
    /// of the boot. It is asked after the three before it: while the keyboard is lent, the queue may
    /// rightly hold that holder's keys.
    ///
    /// **Accepted by name:** the key that is left stays in the kernel's memory until the machine is off,
    /// since this refusal does not wipe it as a loan's end does. No program can read that memory, and
    /// nothing prints it.
    pub fn begin_loan(&mut self, holder: u64, escaped: bool) -> Result<Loan, Refused> {
        if self.is_escaped(holder, escaped) {
            return Err(Refused::Escaped);
        }
        if !self.screen.is_held_by(holder) {
            return Err(Refused::NoDisplay);
        }
        if self.present.is_some() {
            return Err(Refused::Lent);
        }
        if !self.queue.is_empty() {
            self.keys_left_waiting = self.queue.len();
            return Err(Refused::KeyWaiting);
        }
        let number = self.last_loan.checked_add(1).ok_or(Refused::Exhausted)?;
        self.last_loan = number;
        self.held = Keys::EMPTY;
        self.lost = Keys::EMPTY;
        self.flag_next = false;
        let loan = Loan { number, holder };
        self.present = Some(loan);
        Ok(loan)
    }

    /// Ends loan `loan` of the keyboard alone (I2): its handle was closed, or it could not be
    /// given. The screen's loan stays, and the chord still ends that. True if it ended now; ending
    /// a loan that has already ended changes nothing (P11).
    pub fn end_loan(&mut self, loan: u64) -> bool {
        if self.present.map(|p| p.number) == Some(loan) {
            self.close();
            true
        } else {
            false
        }
    }

    /// The handler's resynchronisation (T1, K3): a byte was lost between keys, so the record of
    /// every key down is forgotten. The chord's filter keeps its own (KB5; TASKS item 313): the
    /// Control and Alt that a person holds still make the chord, and no Delete that carries both
    /// reaches the holder. The present loan's `held` and `lost` stay: a release still owed is the
    /// program's, and the loan's end clears them. The note on the chord's Delete stays too, so its
    /// repeats and its release still go to nobody.
    ///
    /// A key of the present loan that is still down and repeats after this is a press again,
    /// since the record that made it a repeat is gone: its holder sees a second press before the
    /// release. A loss the decoder cannot see (a whole break byte, no error bit) is not cleared
    /// here; that key stays down until its next break.
    pub fn forget_down(&mut self) {
        self.down = Keys::EMPTY;
    }

    /// The present loan.
    pub const fn present(&self) -> Option<Loan> {
        self.present
    }

    /// The process the chord marked, while the record of its screen's loan is there (I4).
    pub fn mark(&self) -> Option<u64> {
        self.screen.mark()
    }

    /// The chords since the thread last asked, if any: `Some(Some(holder))` if one ended a loan of
    /// `holder`'s, whose display the thread then takes back by that ID, and `Some(None)` if none
    /// did. The console's line is the thread's.
    pub fn take_notice(&mut self) -> Option<Option<u64>> {
        self.notice.take()
    }

    /// The notices there have been in this boot (wrapping), each with one line that the thread
    /// writes, or has written. Whoever writes about the end of a loan waits until that many are
    /// written, so that no two lines mix.
    pub const fn notices(&self) -> u64 {
        self.notices
    }

    /// Events dropped in this boot (I7: counted, never named).
    pub const fn dropped(&self) -> u64 {
        self.dropped
    }

    /// Events queued.
    pub const fn queued(&self) -> usize {
        self.queue.len()
    }

    /// The keys that were queued when a loan was to begin and nothing was lent, which then didn't
    /// ([`Refused::KeyWaiting`]): how many, never which. 0 unless the kernel has failed in this boot.
    pub const fn keys_left_waiting(&self) -> usize {
        self.keys_left_waiting
    }

    /// Whether the decoder has given a key's press and not yet its release, whichever loan it came
    /// under. A key whose release was lost counts as down.
    pub fn a_key_is_down(&self) -> bool {
        self.down != Keys::EMPTY
    }

    /// The present loan's *D*: keys whose press is queued or read and whose release is not yet
    /// queued.
    #[cfg(test)]
    pub(crate) fn counted(&self) -> usize {
        self.held.count()
    }

    /// The newest event queued, for the host tests.
    #[cfg(test)]
    pub(crate) fn newest(&self) -> Option<Event> {
        self.queue.newest()
    }

    /// Lays a key into the queue as no code of the kernel's does, for the host tests: what a loan's
    /// end would leave there if it did not empty the queue.
    #[cfg(test)]
    pub(crate) fn leave_a_key(&mut self) {
        assert!(self.queue.push(Event {
            time: 1,
            usage: 0x04,
            kind: Kind::Pressed,
            modifiers: 0,
            dropped_before: false,
        }));
    }

    /// Lends `holder` the screen and then the keyboard, for the host tests, each step answered as
    /// it is when nothing comes between. A loan of the screen that is still there goes back first.
    #[cfg(test)]
    pub(crate) fn lend_both(&mut self, holder: u64) -> Loan {
        if let Some(out) = self.screen() {
            let _ = self.end_screen(out.loan, false, 0, || ());
        }
        let loan = self.last_over().map_or(1, |over| over.loan + 1);
        assert_eq!(
            self.begin_screen(loan, holder, false, || Ok::<(), ()>(())),
            Ok(())
        );
        assert!(self.give_screen(loan));
        self.begin_loan(holder, false).expect("the lend")
    }
}

#[cfg(test)]
mod tests;
