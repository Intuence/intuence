//! Host tests of the record of the screen's loan (ADR-0022 I4, Amendment 2; TASKS item 427), on the whole
//! core. Two of them go through every order in which the steps of a program, of a person at the keyboard and
//! of a lender can come. A step is one hold of the core's lock, with what the kernel does beside it in the same
//! section. The hand-over of the screen has its own, in `handover/tests.rs`, with the moment between a loan's
//! closing and the hold in which its record goes out.

use super::*;
extern crate std;
use crate::keyboard::{CAPACITY, Event, Keyboard, Kind, Loan, Read, Refused, Write};
use std::vec::Vec;

const P1: u64 = 101;
const P2: u64 = 102;
const CONTROL: u16 = 0xE0;
const ALT: u16 = 0xE2;
const DELETE: u16 = 0x4C;
/// The time of every Delete here, and what the clock says where a record goes out.
const KEY_CAME: u64 = 5;
const RECORD_OUT: u64 = 9;

/// The core, and as much of the kernel around it as a loan of the screen has.
struct World {
    k: Keyboard<CAPACITY>,
    /// The loan that can be taken back (`display::OPEN`): of any number of takers, one closes it.
    open: Option<u64>,
    /// P1's own flag.
    flagged: bool,
    /// What the keyboard's thread took from the core, until it has started the way back.
    notice: Option<Option<u64>>,
    /// The lines it has written.
    written: u64,
}

impl World {
    /// P1 has the screen, by loan 1.
    fn new() -> Self {
        let mut world = Self {
            k: Keyboard::new(),
            open: Some(1),
            flagged: false,
            notice: None,
            written: 0,
        };
        assert_eq!(world.begin_screen(1, P1), Ok(()));
        assert!(world.k.give_screen(1));
        world
    }

    fn begin_screen(&mut self, loan: u64, holder: u64) -> Result<(), NotBegun<()>> {
        let flagged = self.flagged && holder == P1;
        self.k.begin_screen(loan, holder, flagged, || Ok(()))
    }

    fn begin_loan(&mut self, holder: u64) -> Result<Loan, Refused> {
        self.k.begin_loan(holder, self.flagged && holder == P1)
    }

    /// Somebody takes the screen back, unless somebody has: `display::bring_back`'s one section.
    fn take_back(&mut self, gave_back: bool) {
        if let Some(loan) = self.open.take() {
            let flag = || self.flagged = true;
            let _ = self.k.end_screen(loan, gave_back, RECORD_OUT, flag);
        }
    }

    /// The secure attention key. Control and Alt do nothing by themselves, so only Delete is a step.
    fn press(&mut self) -> Write {
        let _ = self.k.write_key(CONTROL, true, 0);
        let _ = self.k.write_key(ALT, true, 0);
        self.k.write_key(DELETE, true, KEY_CAME)
    }

    fn release(&mut self) {
        for usage in [DELETE, ALT, CONTROL] {
            let _ = self.k.write_key(usage, false, 0);
        }
    }

    /// The thread's section.
    fn ask(&mut self) {
        self.notice = self.k.take_notice();
    }

    /// The rest of the thread's round: the way back, if the notice names P1, and then the line.
    fn way_back(&mut self) {
        if let Some(named) = self.notice.take() {
            if named == Some(P1) {
                self.take_back(false);
            }
            self.written += 1;
        }
    }

    /// P1 closes its handle to the keyboard, or reads it.
    fn read(&mut self, loan: u64) -> Read {
        let none = Event {
            time: 0,
            usage: 0,
            kind: Kind::Released,
            modifiers: 0,
            dropped_before: false,
        };
        self.k.read(loan, &mut [none; 1])
    }

    /// What holds after every step: the keyboard is lent only to the process that has the screen, and once the
    /// key came first, both lenders refuse P1.
    fn check(&mut self, first: Cause, order: &[Step]) {
        if let Some(loan) = self.k.present() {
            let holds = self.k.screen().is_some_and(|out| {
                out.holder == loan.holder && out.given && out.cause != Cause::KeysCame
            });
            assert!(holds, "the keyboard is lent without the screen: {order:?}");
        }
        let cause = self.k.cause_of(P1);
        assert_eq!(cause, Some(first), "what ended the loan: {order:?}");
        assert_eq!(self.k.cause_of(P2), None, "P2 never had one: {order:?}");
        let by_key = first == Cause::KeysCame;
        assert_eq!(
            self.flagged,
            by_key && self.k.screen().is_none(),
            "the flag goes with the record: {order:?}"
        );
        if by_key {
            let screen = self.begin_screen(9, P1);
            assert_eq!(
                screen,
                Err(NotBegun::Escaped),
                "the screen after the key: {order:?}"
            );
            let keyboard = self.begin_loan(P1);
            assert_eq!(
                keyboard,
                Err(Refused::Escaped),
                "the keyboard after the key: {order:?}"
            );
        }
    }

    /// What holds once every step is done: the console has the screen, no loan and no record is left, the
    /// thread wrote one line, and another process can be lent both.
    fn check_the_end(&mut self, order: &[Step]) {
        assert_eq!(self.open, None, "the screen is still out: {order:?}");
        assert_eq!(self.k.screen(), None, "a record is left: {order:?}");
        let keyboard = self.k.present();
        assert_eq!(keyboard, None, "a loan of the keyboard: {order:?}");
        let lines = (self.k.notices(), self.written);
        assert_eq!(lines, (1, 1), "lines promised and written: {order:?}");
        let next = self.begin_screen(2, P2);
        assert_eq!(next, Ok(()), "the next lender: {order:?}");
        assert!(self.k.give_screen(2), "its last question: {order:?}");
        assert!(self.begin_loan(P2).is_ok(), "and its keyboard: {order:?}");
    }
}

/// One step of somebody's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    /// P1 reads the keyboard.
    Read,
    /// P1 closes its handle to the screen.
    GiveBack,
    /// P1's last thread is counted out.
    Count,
    /// P1's last thread is reaped, and its end takes the screen back.
    Reap,
    /// The secure attention key.
    Press,
    /// Its repeat, while it is held.
    Repeat,
    /// The keyboard's thread asks the core.
    Ask,
    /// The rest of its round.
    WayBack,
    /// The keyboard's lender: the one section in which its loan begins.
    Lend,
    /// The keyboard's lender: P1 gets the handle.
    Grant,
    /// P1 closes its handle to the keyboard, if it has one.
    CloseKeyboard,
}

/// Every order in which the steps of `actors` can come, each actor's own in the order given: `visit` gets each
/// whole. How many there were.
fn orders(actors: &[&[Step]], visit: &mut dyn FnMut(&[Step])) -> usize {
    fn go(left: &mut [&[Step]], path: &mut Vec<Step>, visit: &mut dyn FnMut(&[Step])) -> usize {
        let mut seen = 0;
        for at in 0..left.len() {
            let Some(whole) = left.get(at).copied() else {
                continue;
            };
            if let Some((&step, rest)) = whole.split_first() {
                set(left, at, rest);
                path.push(step);
                seen += go(left, path, visit);
                path.pop();
                set(left, at, whole);
            }
        }
        if seen == 0 {
            visit(path);
            return 1;
        }
        seen
    }
    fn set<'a>(left: &mut [&'a [Step]], at: usize, to: &'a [Step]) {
        if let Some(steps) = left.get_mut(at) {
            *steps = to;
        }
    }
    go(&mut actors.to_vec(), &mut Vec::new(), visit)
}

const KEYS: [Step; 4] = [Step::Press, Step::Repeat, Step::Ask, Step::WayBack];

/// What ended the loan is the first thing that did, and nothing after it changes that: in all 210 orders of a
/// program that reads, may give the screen back, ends and is reaped, and of the secure attention key with a
/// repeat and the thread's round. With the keyboard lent, and after the program has closed it.
#[test]
fn the_first_to_end_the_loan_stays_in_every_order() {
    let gives_back: &[Step] = &[Step::Read, Step::GiveBack, Step::Count, Step::Reap];
    let keeps_it: &[Step] = &[Step::Read, Step::Count, Step::Reap];
    let mut all = 0;
    for program in [gives_back, keeps_it] {
        for with_keyboard in [true, false] {
            all += orders(&[program, &KEYS], &mut |order| {
                one_order_of_an_end(order, with_keyboard);
            });
        }
    }
    assert_eq!(all, 210);
}

fn one_order_of_an_end(order: &[Step], with_keyboard: bool) {
    let mut w = World::new();
    let loan = w.begin_loan(P1).expect("the lend").number;
    if !with_keyboard {
        assert!(w.k.end_loan(loan));
    }
    let (mut first, mut pressed) = (Cause::Running, false);
    for &step in order {
        let mut now = Cause::Running;
        match step {
            Step::Read => {
                let over = !with_keyboard || pressed || w.k.screen().is_none();
                let want = if over {
                    Read::LoanEnded
                } else {
                    Read::ShouldWait
                };
                assert_eq!(w.read(loan), want, "the program's read: {order:?}");
            }
            Step::GiveBack => {
                now = Cause::GaveItBack;
                w.take_back(true);
            }
            Step::Count => {
                now = Cause::ProgramEnded;
                w.k.program_ended(P1);
            }
            Step::Reap => w.take_back(false),
            Step::Press => {
                (now, pressed) = (Cause::KeysCame, true);
                assert!(matches!(w.press(), Write::Chord(_)), "{order:?}");
            }
            Step::Repeat => {
                let write = w.k.write_key(DELETE, true, KEY_CAME + 1);
                assert_eq!(write, Write::ChordKey, "the key's repeat: {order:?}");
            }
            Step::Ask => w.ask(),
            Step::WayBack => w.way_back(),
            other => panic!("{other:?} is no step of this test"),
        }
        if first == Cause::Running {
            first = now;
        }
        w.check(first, order);
    }
    w.check_the_end(order);
}

/// The keyboard follows the screen in all 420 orders of its lender's two steps, of the secure attention key with
/// the thread's round, and of a program that closes its handle to the screen and the one to the keyboard. So a
/// loan of the keyboard never begins after the screen's has ended, and none outlives it.
#[test]
fn the_keyboard_never_outlives_the_screen_in_any_order() {
    let actors: [&[Step]; 4] = [
        &[Step::Lend, Step::Grant],
        &[Step::Press, Step::Ask, Step::WayBack],
        &[Step::GiveBack],
        &[Step::CloseKeyboard],
    ];
    let all = orders(&actors, &mut one_order_of_a_lend);
    assert_eq!(all, 420);
}

fn one_order_of_a_lend(order: &[Step]) {
    let mut w = World::new();
    let (mut first, mut lent, mut handle) = (Cause::Running, None, None);
    for &step in order {
        let mut now = Cause::Running;
        match step {
            Step::Lend => {
                let answer = w.begin_loan(P1);
                let want = match first {
                    Cause::Running => None,
                    Cause::KeysCame => Some(Refused::Escaped),
                    _ => Some(Refused::NoDisplay),
                };
                assert_eq!(answer.err(), want, "the keyboard's lender: {order:?}");
                lent = answer.ok();
            }
            Step::Grant => handle = lent.map(|loan| loan.number),
            Step::CloseKeyboard => {
                if let Some(loan) = handle.take() {
                    let _ = w.k.end_loan(loan);
                }
            }
            Step::GiveBack => {
                now = Cause::GaveItBack;
                w.take_back(true);
            }
            Step::Press => {
                now = Cause::KeysCame;
                assert!(matches!(w.press(), Write::Chord(_)), "{order:?}");
            }
            Step::Ask => w.ask(),
            Step::WayBack => w.way_back(),
            other => panic!("{other:?} is no step of this test"),
        }
        if first == Cause::Running {
            first = now;
        }
        w.check(first, order);
    }
    if let Some(loan) = lent {
        let read = w.read(loan.number);
        assert_eq!(read, Read::LoanEnded, "a read after the end: {order:?}");
    }
    w.check_the_end(order);
}

/// What both lenders answer about a loan that is ending, and about one that is over, for each way to end.
///
/// 1. The record is there and something has ended the loan: the screen's lender refuses, and so does the
///    keyboard's.
/// 2. It is gone, and the keys came first: both refuse, since the process is escaped from.
/// 3. It is gone, and something else came first: the core has nothing against a new loan of the screen, and the
///    keyboard's lender refuses until that is given.
#[test]
fn both_lenders_answers_while_a_loan_ends_and_after_it() {
    for cause in [
        Cause::KeysCame,
        Cause::ProgramEnded,
        Cause::GaveItBack,
        Cause::KernelTookIt,
    ] {
        let mut w = World::new();
        let by_key = cause == Cause::KeysCame;
        match cause {
            Cause::KeysCame => {
                let _ = w.press();
            }
            Cause::ProgramEnded => w.k.program_ended(P1),
            _ => {}
        }
        // Row 1. The other two causes take the record out as they are set.
        if by_key || cause == Cause::ProgramEnded {
            assert_eq!(w.k.screen().map(|out| out.cause), Some(cause));
            let own = if by_key {
                (Err(NotBegun::Escaped), Err(Refused::Escaped))
            } else {
                (Err(NotBegun::Out), Err(Refused::NoDisplay))
            };
            let both = (w.begin_screen(2, P1), w.begin_loan(P1));
            assert_eq!(both, own, "row 1, its own process: {cause:?}");
            let other = (Err(NotBegun::Out), Err(Refused::NoDisplay));
            let both = (w.begin_screen(2, P2), w.begin_loan(P2));
            assert_eq!(both, other, "row 1, another process: {cause:?}");
        }
        w.take_back(cause == Cause::GaveItBack);
        assert_eq!(w.k.screen(), None);
        let over = Over {
            loan: 1,
            holder: P1,
            cause,
            at: if by_key { KEY_CAME } else { RECORD_OUT },
        };
        assert_eq!(w.k.last_over(), Some(over), "the last end");
        if by_key {
            let both = (w.begin_screen(2, P1), w.begin_loan(P1));
            let escaped = (Err(NotBegun::Escaped), Err(Refused::Escaped));
            assert_eq!(both, escaped, "row 2");
        } else {
            let refused = Err(Refused::NoDisplay);
            assert_eq!(w.begin_loan(P1), refused, "row 3, no loan: {cause:?}");
            assert_eq!(w.begin_screen(2, P1), Ok(()), "row 3: {cause:?}");
            assert_eq!(w.begin_loan(P1), refused, "row 3, not given: {cause:?}");
            assert!(w.k.give_screen(2), "row 3: {cause:?}");
            assert!(w.begin_loan(P1).is_ok(), "row 3, given: {cause:?}");
        }
    }
}

/// The thread writes one line for each notice, so as many are promised, and not one for each press. A program
/// crashes, and the keys come twice before its end is written about, with the thread held off. Whoever writes
/// about that end waits for as many lines as were promised by then, and has them all.
#[test]
fn a_line_is_promised_for_each_notice_and_not_for_each_press() {
    let mut w = World::new();
    w.k.program_ended(P1);
    assert_eq!(w.k.notices(), 0);
    for _ in 0..2 {
        assert!(matches!(w.press(), Write::Chord(None)));
        w.release();
    }
    let promised = w.k.notices();
    assert_eq!(promised, 1, "two presses before the thread asks");
    assert!(w.written < promised, "the writer waits");
    w.ask();
    w.way_back();
    assert_eq!(w.written, promised, "and goes on now");
    assert_eq!(w.k.cause_of(P1), Some(Cause::ProgramEnded));
    // The next press is the next line.
    let _ = w.press();
    assert_eq!(w.k.notices(), 2);
    w.ask();
    w.way_back();
    assert_eq!(w.written, 2);
}

/// A record is never written over, and each question and each end is for one loan alone.
#[test]
fn a_record_is_changed_only_by_its_own_loan() {
    let mut w = World::new();
    let left = core::cell::Cell::new(false);
    let leave = || {
        left.set(true);
        Ok::<(), ()>(())
    };
    let out = w.k.screen();
    assert_eq!(w.k.begin_screen(2, P2, false, leave), Err(NotBegun::Out));
    assert!(!left.get(), "the console was not asked");
    assert!(!w.k.give_screen(2), "loan 2 has no record to give");
    assert!(
        !w.k.end_screen(2, true, RECORD_OUT, || panic!("nobody is flagged")),
        "no loan of the keyboard ended"
    );
    assert_eq!(w.k.screen(), out, "loan 2 has no record to end");
    w.k.program_ended(P2);
    assert_eq!(w.k.screen(), out, "another process ended");
    assert_eq!(w.k.last_over(), None);
    assert_eq!(w.begin_loan(P2), Err(Refused::NoDisplay), "it is P1's");

    // A console that keeps the screen: no record.
    let mut k = Keyboard::<CAPACITY>::new();
    let kept = k.begin_screen(1, P1, false, || Err("kept"));
    assert_eq!(kept, Err(NotBegun::Console("kept")));
    assert!(k == Keyboard::new());
}
