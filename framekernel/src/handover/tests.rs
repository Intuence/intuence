//! Host tests of the screen's hand-over (ADR-0022 I4, Amendment 2; TASKS item 427): the real order of steps, on
//! the real keyboard core and the real word of `lending.rs`.
//!
//! **Every order.** Before each step of the lender, and once it is done, the others may take any number of
//! theirs: the secure attention key with the keyboard's thread, and whoever else can end the loan. Each run
//! follows one list of choices, and the next run changes the last one that has another way to go, until none has.
//! So no order is left out, and none comes twice.
//!
//! **After each step** what must hold is asked ([`World::check`]), and after each run how it ended
//! ([`World::check_the_end`]). The test keeps its own account of what ended the loan first and of what failed,
//! and compares the core's and the lender's answers with it.

use super::*;
extern crate std;
use crate::keyboard::{Cause, Keyboard, Refused as NotLent, Write};
use crate::lending::{Lending, Refused, State};
use std::time::Instant;
use std::vec::Vec;

const P1: u64 = 101;
const P2: u64 = 102;
/// The hand-over's loan. The one that follows it, to another process, is the next.
const LOAN: u64 = 1;
const CONTROL: u16 = 0xE0;
const ALT: u16 = 0xE2;
const DELETE: u16 = 0x4C;

/// What the program's grant can fail with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NoHandle {
    NoMemory,
    /// The program has ended, and its table is closed.
    Ended,
}

type Answer = Result<u64, Stopped<Refused, NoHandle>>;

/// How the lender's own steps go, if nobody comes between.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    /// The program gets the screen.
    Good,
    /// Step 2: the console is still drawing.
    StillDrawing,
    /// Step 4: a report that ends the kernel has taken the screen.
    Seized,
    /// Step 9: no memory for the handle.
    NoMemory,
}

/// One step of somebody else's: one section of the kernel's, or the few that somebody makes one after another. The
/// thread's round is tried with its taking back at once, and with each part of that apart: another processor can come
/// between two parts, since only the core's lock makes a section one step for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    /// The secure attention key.
    Press,
    /// The keyboard's thread asks the core.
    Ask,
    /// It takes the screen back from the process it was told of: the next three at once.
    Escape,
    /// It looks for that process's loan.
    Look,
    /// It closes that loan, if nobody has.
    Close,
    /// And then takes the record out, and the screen back.
    Finish,
    /// Somebody who tells the program to give the screen back looks for the loan that is out.
    RecallLook,
    /// And takes it back.
    RecallTake,
    /// The program's last thread is counted out.
    Count,
    /// It is reaped: the program's table closes, and its end takes the screen back.
    Reap,
    /// A check of the screen failed, and it is lent to nobody from here on.
    Withhold,
    /// So it is taken back from whoever has it, and the console keeps it.
    Keep,
    /// The program closes its handle to the screen, once it has it.
    GiveBack,
}

/// The secure attention key and the thread's round.
const KEYS: &[Step] = &[Step::Press, Step::Ask, Step::Escape];
/// The same, with every part of the round by itself.
const KEYS_IN_FULL: &[Step] = &[
    Step::Press,
    Step::Ask,
    Step::Look,
    Step::Close,
    Step::Finish,
];
const RECALL: &[Step] = &[Step::RecallLook, Step::RecallTake];
const PROGRAM_ENDS: &[Step] = &[Step::Count, Step::Reap];
const CHECK_FAILS: &[Step] = &[Step::Withhold, Step::Keep];
const GIVES_BACK: &[Step] = &[Step::GiveBack];

/// The choices of one run, each with the number of ways there were to go. A run goes on past its list with the
/// first way each time.
#[derive(Default)]
struct Choices {
    list: Vec<(usize, usize)>,
    at: usize,
}

impl Choices {
    fn next(&mut self, ways: usize) -> usize {
        if self.at == self.list.len() {
            self.list.push((0, ways));
        }
        let &(chosen, of) = self.list.get(self.at).expect("a choice");
        assert_eq!(of, ways, "a run is not the same twice");
        self.at += 1;
        chosen
    }

    /// Goes back to the last choice with another way to go, and takes that. `false` if there is none.
    fn go_back(&mut self) -> bool {
        self.at = 0;
        while let Some((chosen, ways)) = self.list.pop() {
            if chosen + 1 < ways {
                self.list.push((chosen + 1, ways));
                return true;
            }
        }
        false
    }
}

/// The kernel around the hand-over: what `display.rs` and `kbd.rs` keep, and what the test keeps beside it.
struct World<'a> {
    choices: &'a mut Choices,
    way: Way,
    /// What the others have still to do, each in its own order.
    left: [&'static [Step]; 3],

    /// The loan that is handed over, and to whom.
    lender: (u64, u64),
    k: Keyboard<4>,
    lending: Lending,
    /// The loan that may be mapped and taken back, or 0.
    open: u64,
    /// The holder's entry: its loan and its process.
    holder: Option<(u64, u64)>,
    withheld: bool,
    /// P1's own flag.
    flagged: bool,
    /// P1's handle table takes a handle.
    table_open: bool,
    /// P1 has the handle.
    has_handle: bool,
    /// The process the keyboard's thread was told of, the loan it found, and the one it closed.
    told: Option<u64>,
    found: Option<u64>,
    closed: Option<u64>,
    /// The loan that somebody else found.
    recalled: Option<u64>,

    /// The test's own account: the loan has begun, what ended it first, and why the lender gave up.
    begun: bool,
    first: Option<Cause>,
    why: Option<Stopped<Refused, NoHandle>>,
    /// The checks are off: another process is lent the screen, at the end.
    after: bool,
}

impl<'a> World<'a> {
    fn new(choices: &'a mut Choices, way: Way, others: [&'static [Step]; 3]) -> Self {
        let mut k = Keyboard::<4>::new();
        // Held from the start: only Delete is a step.
        assert_eq!(k.write_key(CONTROL, true, 0), Write::NotLent);
        assert_eq!(k.write_key(ALT, true, 0), Write::NotLent);
        Self {
            choices,
            way,
            left: others,
            lender: (LOAN, P1),
            k,
            lending: Lending::new(),
            open: 0,
            holder: None,
            withheld: false,
            flagged: false,
            table_open: true,
            has_handle: false,
            told: None,
            found: None,
            closed: None,
            recalled: None,
            begun: false,
            first: None,
            why: None,
            after: false,
        }
    }

    /// The others' next steps that can be made now.
    fn possible(&self) -> usize {
        self.left.iter().filter(|steps| self.can(steps)).count()
    }

    fn can(&self, steps: &[Step]) -> bool {
        match steps.first() {
            None => false,
            Some(Step::GiveBack) => self.has_handle,
            Some(_) => true,
        }
    }

    /// The others take steps, as the run's choices say, until it is the lender's turn; or until none is left, once
    /// the lender is done.
    fn others(&mut self, lender_is_done: bool) {
        loop {
            let possible = self.possible();
            if possible == 0 {
                return;
            }
            let mut chosen = self.choices.next(possible + usize::from(!lender_is_done));
            if !lender_is_done {
                if chosen == 0 {
                    return;
                }
                chosen -= 1;
            }
            let at = (0..self.left.len())
                .filter(|&at| self.left.get(at).is_some_and(|steps| self.can(steps)))
                .nth(chosen)
                .expect("a step that can be made");
            let steps = self.left.get_mut(at).expect("somebody");
            let (&step, rest) = steps.split_first().expect("a step");
            *steps = rest;
            self.make(step);
            self.check();
        }
    }

    fn make(&mut self, step: Step) {
        match step {
            Step::Press => {
                if self.k.screen().is_some() {
                    self.ended_by(Cause::KeysCame);
                }
                let write = self.k.write_key(DELETE, true, 0);
                assert_eq!(write, Write::Chord(None));
            }
            Step::Ask => self.told = self.k.take_notice().expect("a press came before"),
            Step::Look => self.found = self.find(self.told),
            Step::Close => self.closed = self.found.filter(|&loan| self.close(loan)),
            Step::Finish => {
                if let Some(loan) = self.closed.take() {
                    self.finish(loan, false);
                }
            }
            Step::Escape => self.take(self.find(self.told)),
            Step::RecallLook => self.recalled = self.holder.map(|(loan, _)| loan),
            Step::RecallTake => self.take(self.recalled),
            Step::Count => {
                if self.k.screen().is_some() {
                    self.ended_by(Cause::ProgramEnded);
                }
                self.k.program_ended(P1);
            }
            Step::Reap => {
                self.table_open = false;
                self.has_handle = false;
                self.take(self.find(Some(P1)));
            }
            Step::Withhold => self.withheld = true,
            Step::Keep => {
                self.take(self.holder.map(|(loan, _)| loan));
                let _ = self.lending.keep();
            }
            Step::GiveBack => {
                self.has_handle = false;
                self.bring_back(LOAN, true);
            }
        }
    }

    /// The loan that `process` has by the holder's entry.
    fn find(&self, process: Option<u64>) -> Option<u64> {
        self.holder
            .filter(|&(_, holder)| Some(holder) == process)
            .map(|(loan, _)| loan)
    }

    fn take(&mut self, loan: Option<u64>) {
        if let Some(loan) = loan {
            self.bring_back(loan, false);
        }
    }

    /// `display::bring_back`: of any number of callers one closes the loan, and in the same section the holder's
    /// entry and the record go out and the word says so. The console has the screen again after that. Its own
    /// steps there are `lending.rs`'s, and nothing of the core's is asked on the way.
    fn bring_back(&mut self, loan: u64, gave_back: bool) {
        if self.close(loan) {
            self.finish(loan, gave_back);
        }
    }

    /// `display::Loan::close`.
    fn close(&mut self, loan: u64) -> bool {
        let closed = self.open == loan;
        if closed {
            self.open = 0;
        }
        closed
    }

    /// The rest of `display::bring_back`, for whoever closed the loan.
    fn finish(&mut self, loan: u64, gave_back: bool) {
        self.ended_by(if gave_back {
            Cause::GaveItBack
        } else {
            Cause::KernelTookIt
        });
        let holder = self.holder.take();
        self.end_the_record(loan, holder.map(|(_, process)| process), gave_back);
        assert!(self.lending.take_back(), "{:?}", self.lending);
        assert!(self.lending.back(self.withheld));
    }

    /// `kbd::end_screen`.
    fn end_the_record(&mut self, loan: u64, process: Option<u64>, gave_back: bool) {
        let keys = self.k.end_screen(loan, gave_back, 0, || {
            assert_eq!(process, Some(P1), "nobody else is escaped from");
            self.flagged = true;
        });
        assert!(!keys, "the keyboard was not lent");
    }

    /// The test's own account: something ends the loan, and the first stays.
    fn ended_by(&mut self, cause: Cause) {
        let _ = self.first.get_or_insert(cause);
    }

    /// What holds after every step.
    fn check(&mut self) {
        if self.after {
            return;
        }
        let at = &self.choices.list;
        let known = self.begun.then(|| self.first.unwrap_or(Cause::Running));
        assert_eq!(self.k.cause_of(P1), known, "what ended the loan: {at:?}");
        assert_eq!(self.k.cause_of(P2), None, "P2 never had one: {at:?}");
        let by_key = self.first == Some(Cause::KeysCame);
        let there = self.k.screen().is_some();
        assert_eq!(
            self.flagged,
            by_key && !there,
            "the flag goes with the record: {at:?}"
        );
        // The next lender finds no record, whenever the console draws again.
        let state = self.lending.state();
        assert!(
            !there || state != State::Console,
            "the console has the screen, and a record is there: {at:?}"
        );
        assert!(
            self.open == 0 || !state.console_draws(),
            "the console draws, and a loan is open: {at:?}"
        );
        if by_key {
            let leave = || Ok::<(), ()>(());
            let screen = self.k.begin_screen(9, P1, self.flagged, leave);
            assert_eq!(
                screen,
                Err(NotBegun::Escaped),
                "the screen after the key: {at:?}"
            );
            let keyboard = self.k.begin_loan(P1, self.flagged);
            assert_eq!(
                keyboard,
                Err(NotLent::Escaped),
                "the keyboard after the key: {at:?}"
            );
        }
    }

    /// A step of the lender's own failed.
    fn failed(&mut self, why: Stopped<Refused, NoHandle>) {
        assert_eq!(self.why, None);
        self.why = Some(why);
    }

    /// How a run ended, with every step made that could be.
    fn check_the_end(&mut self, answer: Answer) {
        let list = self.choices.list.clone();
        let by_key = self.first == Some(Cause::KeysCame);
        let want = match self.why {
            None => Ok(LOAN),
            // "Escaped", to a process that the key came first for, and to no other.
            Some(why) if by_key => Err(Stopped::Escaped {
                step_failed: why != Stopped::TakenBack,
            }),
            Some(why) => Err(why),
        };
        assert_eq!(answer, want, "the lender's answer: {list:?}");

        let out = answer.is_ok() && self.first.is_none();
        assert!(
            !out || (self.table_open && !self.withheld),
            "nobody took the screen back: {list:?}"
        );
        let state = self.lending.state();
        let seized = self.why == Some(Stopped::Seized) || state == State::Seized;
        if out {
            assert_eq!(
                (state, self.open),
                (State::Lent, LOAN),
                "the program has it: {list:?}"
            );
        } else {
            assert_eq!(
                (self.open, self.holder),
                (0, None),
                "the screen is still out: {list:?}"
            );
            assert_eq!(self.k.screen(), None, "a record is left: {list:?}");
            assert!(state.console_draws(), "nobody draws: {state:?}: {list:?}");
        }
        assert_eq!(self.k.present(), None, "a loan of the keyboard: {list:?}");

        // Another process is lent the screen, and the keyboard with it.
        self.after = true;
        self.way = Way::Good;
        self.table_open = true;
        self.lender = (LOAN + 1, P2);
        let next = hand_over(self);
        if out {
            let refused = Err(Stopped::NotBegun(NotBegun::Out));
            assert_eq!(next, refused, "a second loan beside the first: {list:?}");
        } else if seized || self.withheld {
            let kept = Err(Stopped::NotBegun(NotBegun::Console(Refused::Kept)));
            assert!(
                next == kept || next == Err(Stopped::Withheld),
                "the screen is the console's to keep: {next:?}: {list:?}"
            );
        } else {
            assert_eq!(next, Ok(LOAN + 1), "the next lender: {list:?}");
            let keyboard = self.k.begin_loan(P2, false);
            assert!(keyboard.is_ok(), "its keyboard: {keyboard:?}: {list:?}");
        }
    }
}

impl Steps for World<'_> {
    type Handle = u64;
    type Refused = Refused;
    type Failed = NoHandle;

    fn begin(&mut self) -> Result<(), NotBegun<Refused>> {
        self.others(false);
        let ((loan, process), lending) = (self.lender, &self.lending);
        let flagged = self.flagged && process == P1;
        let begun = self
            .k
            .begin_screen(loan, process, flagged, || lending.lend());
        match begun {
            Ok(()) => self.begun = true,
            Err(why) if !self.after => self.failed(Stopped::NotBegun(why)),
            Err(_) => {}
        }
        self.check();
        begun
    }

    fn stop_drawing(&mut self) -> bool {
        self.others(false);
        let stopped = self.way != Way::StillDrawing;
        if !stopped {
            self.failed(Stopped::StillDrawing);
        }
        stopped
    }

    fn clear(&mut self) {
        self.others(false);
    }

    fn say_lent(&mut self) -> bool {
        self.others(false);
        if self.way == Way::Seized {
            assert_eq!(self.lending.seize(), Some(State::Clearing));
            self.failed(Stopped::Seized);
        }
        let lent = self.lending.lent();
        assert_eq!(lent, self.way != Way::Seized);
        lent
    }

    fn write_holder(&mut self) {
        self.others(false);
        self.holder = Some(self.lender);
    }

    fn open(&mut self) {
        self.others(false);
        self.open = self.lender.0;
        self.check();
    }

    fn withheld(&mut self) -> bool {
        self.others(false);
        if self.withheld && !self.after {
            self.failed(Stopped::Withheld);
        }
        self.withheld
    }

    fn give(&mut self) -> bool {
        self.others(false);
        let given = self.k.give_screen(self.lender.0);
        if !self.after {
            assert_eq!(
                given,
                self.first.is_none(),
                "the last question: {:?}",
                self.choices.list
            );
            if !given {
                self.failed(Stopped::TakenBack);
            }
        }
        given
    }

    fn grant(&mut self) -> Result<u64, NoHandle> {
        self.others(false);
        let why = if !self.table_open {
            NoHandle::Ended
        } else if self.way == Way::NoMemory {
            NoHandle::NoMemory
        } else {
            self.has_handle = !self.after;
            return Ok(self.lender.0);
        };
        self.failed(Stopped::Failed(why));
        Err(why)
    }

    fn end_record(&mut self) {
        self.others(false);
        let (loan, process) = self.lender;
        if self.k.screen().is_some() {
            self.ended_by(Cause::KernelTookIt);
        }
        self.end_the_record(loan, Some(process), false);
        self.check();
    }

    fn console_goes_on(&mut self) {
        self.others(false);
        assert!(self.lending.give_up());
        self.check();
    }

    fn take_back(&mut self, _why: Early) {
        self.others(false);
        self.bring_back(self.lender.0, false);
        self.check();
    }

    fn escaped(&mut self) -> bool {
        self.others(false);
        let process = self.lender.1;
        self.k.is_escaped(process, self.flagged && process == P1)
    }
}

/// Every order of a hand-over that goes `way` with the steps of `others`, each checked: how many there are.
fn every_order(way: Way, others: [&'static [Step]; 3]) -> usize {
    let mut choices = Choices::default();
    let mut runs = 0;
    loop {
        let mut world = World::new(&mut choices, way, others);
        let answer = hand_over(&mut world);
        world.others(true);
        world.check_the_end(answer);
        runs += 1;
        if !choices.go_back() {
            return runs;
        }
    }
}

/// The secure attention key, one other way to end the loan, and each way the lender's own steps can go: in every
/// order the loan ends if the key came while there was one, "escaped" is said of that process and of no other, and
/// in the end the console has the screen, or the program that nothing ended the loan of.
///
/// Each number is of the orders there are at least, with three steps of the key's and two of somebody else's among
/// the lender's. Those are nine if every one of them goes well, eleven if only the last fails, five if the console
/// goes on drawing and six if a report has the screen. An end that comes between adds some. A check of the screen
/// that fails before the hand-over begins ends that at its first step, which takes away as many as there are orders of
/// the key's three with what is left.
#[test]
fn the_loan_ends_as_it_must_in_every_order() {
    let started = Instant::now();
    let mut all = 0;
    for (way, least, less) in [
        (Way::Good, 20_020, 364),
        (Way::NoMemory, 20_020, 364),
        (Way::StillDrawing, 2_520, 120),
        (Way::Seized, 4_620, 165),
    ] {
        for (other, least) in [
            (RECALL, least),
            (PROGRAM_ENDS, least),
            (CHECK_FAILS, least - less),
            // Its one step comes after the lender's last alone.
            (GIVES_BACK, 1),
        ] {
            let orders = every_order(way, [KEYS, other, &[]]);
            assert!(orders >= least, "{way:?}, {other:?}: only {orders} orders");
            all += orders;
        }
    }
    // As above, with each part of the thread's round apart.
    let orders = every_order(Way::Good, [KEYS_IN_FULL, RECALL, &[]]);
    assert!(orders >= 240_240, "only {orders} orders");
    all += orders;
    std::println!(
        "handover: {all} orders held, in {} ms",
        started.elapsed().as_millis()
    );
}

/// The key, somebody who takes the screen back, and the program's end, all at once.
#[test]
#[ignore = "millions of orders: run by name when the hand-over or the record changes"]
fn the_loan_ends_as_it_must_with_everything_at_once() {
    let started = Instant::now();
    let orders = every_order(Way::Good, [KEYS, RECALL, PROGRAM_ENDS]);
    assert!(orders >= 2_402_400, "only {orders} orders");
    std::println!(
        "handover: {orders} orders held with everything at once, in {} ms",
        started.elapsed().as_millis()
    );
}

/// Nothing comes between: the nine steps, or as many as there are up to one that fails, and what follows it.
#[test]
fn each_way_through_answers_by_itself() {
    let kept = Stopped::NotBegun(NotBegun::Console(Refused::Kept));
    for (way, withheld, table_open, want) in [
        (Way::Good, false, true, Ok(LOAN)),
        (Way::StillDrawing, false, true, Err(Stopped::StillDrawing)),
        (Way::Seized, false, true, Err(Stopped::Seized)),
        (
            Way::NoMemory,
            false,
            true,
            Err(Stopped::Failed(NoHandle::NoMemory)),
        ),
        (
            Way::Good,
            false,
            false,
            Err(Stopped::Failed(NoHandle::Ended)),
        ),
        (Way::Good, true, true, Err(Stopped::Withheld)),
    ] {
        let mut choices = Choices::default();
        let mut world = World::new(&mut choices, way, [&[]; 3]);
        (world.withheld, world.table_open) = (withheld, table_open);
        let answer = hand_over(&mut world);
        assert_eq!(answer, want, "{way:?}");
        world.check_the_end(answer);
        assert!(choices.list.is_empty(), "nobody had a choice");
    }
    // The console keeps its screen: the hand-over doesn't begin.
    let mut choices = Choices::default();
    let mut world = World::new(&mut choices, Way::Good, [&[]; 3]);
    world.withheld = true;
    assert!(world.lending.keep());
    let answer = hand_over(&mut world);
    assert_eq!(answer, Err(kept));
    world.check_the_end(answer);
}
