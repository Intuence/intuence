//! The typing program and its twin from their start to their end (TASKS item 444), with a stand-in
//! for the kernel. Both have their real files here, but for the kernel's own calls (`calls.rs` and
//! `mapped.rs`). They run on the lent screen's real layer. The font is made up, but for the last
//! part, which is about the program's own.
//!
//! [`told`] reads the twin's strip from a picture, as a test's tool does. It was written from the
//! words in `strip.rs`, and takes no number and no code from there.

// `shape.rs` names the kernel's client, which is built for Intuence Operating System alone. This
// crate has the same types, made from the same interface.
extern crate intuence_directory as intuence_kernel_client;

// Some of it is for the controls' own tests alone.
#[allow(dead_code)]
#[path = "../../../ui/controls/src/tests/engines.rs"]
mod engines;
#[path = "../../typing-program/src/program.rs"]
mod program;
#[path = "../../typing-program/src/shape.rs"]
mod shape;
#[path = "../../typing-program/src/strip.rs"]
mod strip;

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;

// The test engines look for these names here.
use intuence_controls::{
    Canvas, Caret, Direction, Engine, FontEngine, Length, Place, Position, Side, Text,
};
use intuence_controls::{
    Event, FieldMemory, Input, Layer, MemoryLayer, Picture, Scale, What, look,
};
use intuence_crypto::Sha256;
use intuence_directory::system_kernel::types::DisplayInfo;
use intuence_font::Font;
use intuence_keys::{ESCAPE, Key, LEFT_SHIFT, Stroke, US};
use intuence_lent_screen::{
    CallFailed, Colours, Form, KEYS, Kernel, RawKey, Read, ReportedScreen, Screen,
};
use intuence_rendering::Rect;
use intuence_typing_rules::{LINES, Memory, Next, PAGE_BYTES, Page};
use intuence_typography::{DrawingRoom, Line, Room};

use program::{CALL_FAILED, ENDED, NO_PAGE, NO_RECORD, NO_SCREEN, Start, Store};
use strip::{Ended, WaitUntil};

const A: u16 = 0x04;
const B: u16 = 0x05;
const ENTER: u16 = 0x28;
const SHIFT_KEY: u16 = 0xE1;

const PRESSED: u8 = 1;
const RELEASED: u8 = 2;
const HELD: u8 = 3;

/// The clock at the twin's start, and when the kernel is asked for it first, in microseconds.
const BEGAN: u64 = 500;
const FIRST: u64 = 2_000;

type Sides = (i32, i32);
const SMALL: Sides = (640, 400);

/// Memory for a test, which lives until its process ends.
fn kept<T: 'static>(things: Vec<T>) -> &'static mut [T] {
    Box::leak(things.into_boxed_slice())
}

fn font() -> &'static [u8] {
    kept(engines::font_with(&[]).write())
}

fn store((width, height): Sides) -> Store {
    Store {
        picture: kept(vec![0; (width * height) as usize]),
        words: kept(vec![0; PAGE_BYTES]),
        words_lines: kept(vec![Line::EMPTY; PAGE_BYTES + 1]),
        label_lines: kept(vec![Line::EMPTY; LINES]),
        places: Box::leak(Box::new(Room::EMPTY)),
        drawing: Box::leak(Box::new(DrawingRoom::EMPTY)),
    }
}

// The stand-in for the kernel.

/// What a wait brings.
#[derive(Clone)]
enum Brings {
    Keys(Vec<RawKey>),
    LoanEnded,
    /// The wait itself fails.
    NoWait,
    /// The read after it fails.
    NoRead,
    /// Keys, and from then on the clock fails.
    NoClock(Vec<RawKey>),
}

/// One wait: when it ends, what it brings, and the clock from the read on until the next wait. So
/// the last one is when the picture for these keys is on the screen. In microseconds.
#[derive(Clone)]
struct Step {
    at: u64,
    brings: Brings,
    shown: u64,
}

/// All that the program can see of the machine, and what it did with it.
struct World {
    steps: VecDeque<Step>,
    /// In nanoseconds.
    now: u64,
    no_clock: bool,
    /// What a person sees, and what they saw each time that the program came to wait.
    screen: Vec<u32>,
    looks: Vec<Vec<u32>>,
    calls: Vec<&'static str>,
    /// How often it wanted to draw after its screen was gone.
    in_vain: usize,
}

impl World {
    fn new(steps: Vec<Step>) -> RefCell<Self> {
        RefCell::new(Self {
            steps: steps.into(),
            now: FIRST * 1_000,
            no_clock: false,
            screen: Vec::new(),
            looks: Vec::new(),
            calls: Vec::new(),
            in_vain: 0,
        })
    }

    fn wait(&mut self) -> Result<(), CallFailed> {
        let next = self.steps.front();
        let next = next.expect("the program goes on after its end");
        self.now = next.at * 1_000;
        if matches!(next.brings, Brings::NoWait) {
            return Err(CallFailed);
        }
        Ok(())
    }

    /// The program comes to wait, so its picture is as a tool sees it.
    fn look(&mut self) {
        self.calls.push("wait");
        self.looks.push(self.screen.clone());
    }
}

struct Stand<'w>(&'w RefCell<World>);

impl Kernel for Stand<'_> {
    fn wait(&mut self) -> Result<(), CallFailed> {
        let mut world = self.0.borrow_mut();
        world.look();
        world.wait()
    }

    fn read(&mut self, keys: &mut [RawKey; KEYS]) -> Result<Read, CallFailed> {
        let mut world = self.0.borrow_mut();
        world.calls.push("read");
        let step = world.steps.pop_front().expect("a wait before each read");
        world.now = step.shown * 1_000;
        world.no_clock |= matches!(step.brings, Brings::NoClock(_));
        match step.brings {
            Brings::Keys(new) | Brings::NoClock(new) => {
                keys[..new.len()].copy_from_slice(&new);
                Ok(Read::Keys(new.len()))
            }
            Brings::LoanEnded => Ok(Read::LoanEnded),
            Brings::NoWait | Brings::NoRead => Err(CallFailed),
        }
    }

    fn clock(&mut self) -> Result<u64, CallFailed> {
        let mut world = self.0.borrow_mut();
        world.calls.push("clock");
        if world.no_clock {
            return Err(CallFailed);
        }
        Ok(world.now)
    }
}

impl WaitUntil for Stand<'_> {
    fn wait_until(&mut self, deadline: u64) -> Result<(), CallFailed> {
        let mut world = self.0.borrow_mut();
        world.look();
        let in_time = |step: &Step| step.at * 1_000 < deadline;
        if world.steps.front().is_some_and(in_time) {
            return world.wait();
        }
        world.now = deadline;
        Ok(())
    }
}

/// The program's start on this machine.
struct Desk<'w> {
    world: &'w RefCell<World>,
    says: Result<ReportedScreen, CallFailed>,
    maps: bool,
}

impl<'w> Start for Desk<'w> {
    type Kernel = Stand<'w>;

    fn screen(&mut self) -> Result<ReportedScreen, CallFailed> {
        self.world.borrow_mut().calls.push("screen");
        self.says
    }

    fn map(self, form: &Form) -> Result<(Screen, Stand<'w>), CallFailed> {
        self.world.borrow_mut().calls.push("map");
        if !self.maps {
            return Err(CallFailed);
        }
        let screen = Screen::in_memory(kept(vec![0; form.words()]));
        Ok((screen, Stand(self.world)))
    }
}

fn reported((width, height): Sides) -> ReportedScreen {
    let [width, height] = [width, height].map(i32::unsigned_abs);
    ReportedScreen {
        width,
        height,
        stride: width * 4,
        length: u64::from(width) * u64::from(height) * 4,
        colours: Some(Colours::BlueFirst),
    }
}

/// The lent screen's layer, and beside it the same picture in memory that a test can read: the lent
/// screen can't be read by anybody.
struct Seen<'l, 'w, L> {
    lent: &'l mut L,
    memory: MemoryLayer<'static>,
    world: &'w RefCell<World>,
}

impl<'l, 'w, L: Layer> Seen<'l, 'w, L> {
    fn new(lent: &'l mut L, world: &'w RefCell<World>, sides: Sides) -> Self {
        let pixels = (sides.0 * sides.1) as usize;
        let [drawn, shown] = [(); 2].map(|()| kept(vec![0; pixels]));
        Self {
            lent,
            memory: MemoryLayer::new(drawn, shown, sides, &US).unwrap(),
            world,
        }
    }
}

impl<L: Layer> Layer for Seen<'_, '_, L> {
    fn picture(&mut self) -> Option<Picture<'_>> {
        if self.lent.picture().is_none() {
            self.world.borrow_mut().in_vain += 1;
            return None;
        }
        self.memory.picture()
    }

    fn show(&mut self, changed: Rect) {
        self.lent.show(changed);
        self.memory.show(changed);
        self.world.borrow_mut().screen = self.memory.shown().to_vec();
    }

    fn next(&mut self) -> Option<Event> {
        self.lent.next()
    }

    fn more(&mut self) -> bool {
        self.lent.more()
    }

    fn now(&mut self) -> u64 {
        self.lent.now()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Who {
    Program,
    Twin,
}

const BOTH: [Who; 2] = [Who::Program, Who::Twin];

/// Runs one of the two to its end, with the font that is made up.
fn play(who: Who, sides: Sides, steps: Vec<Step>) -> (u64, World) {
    play_with(font(), who, sides, steps)
}

/// Runs one of the two to its end. Gives its exit code, and how the machine stands then.
fn play_with(font: &'static [u8], who: Who, sides: Sides, steps: Vec<Step>) -> (u64, World) {
    let world = World::new(steps);
    let start = Desk {
        world: &world,
        says: Ok(reported(sides)),
        maps: true,
    };
    let store = Some(store(sides));
    let code = match who {
        Who::Program => program::run(start, store, font, |page, engine, layer| {
            page.run(engine, &mut Seen::new(layer, &world, sides))
        }),
        Who::Twin => {
            let end = Cell::new(None);
            let start = Ended { start, end: &end };
            program::run(start, store, font, |page, engine, layer| {
                let mut layer = Seen::new(layer, &world, sides);
                strip::rounds(page, engine, &mut layer, BEGAN * 1_000, &end)
            })
        }
    };
    (code, world.into_inner())
}

fn key(time: u64, usage: u16, kind: u8, modifiers: u8) -> RawKey {
    RawKey {
        time,
        page: 0x07,
        usage,
        kind,
        modifiers,
        ..RawKey::default()
    }
}

fn pressed(time: u64, usage: u16) -> RawKey {
    key(time, usage, PRESSED, 0)
}

fn released(time: u64, usage: u16) -> RawKey {
    key(time, usage, RELEASED, 0)
}

fn step(at: u64, keys: Vec<RawKey>, shown: u64) -> Step {
    let brings = Brings::Keys(keys);
    Step { at, brings, shown }
}

fn end_of_the_loan(at: u64) -> Step {
    Step {
        at,
        brings: Brings::LoanEnded,
        shown: at,
    }
}

// The strip, as a tool reads it.

/// What the strip says, with each time in 32 bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Told {
    count: u32,
    usage: u32,
    stroke: u32,
    modifiers: u32,
    lost: u32,
    time: u32,
    asked: Option<u32>,
    took: u32,
}

fn bits(bytes: &[u8]) -> Vec<bool> {
    let each = |byte: &u8| [128, 64, 32, 16, 8, 4, 2, 1].map(|bit| byte & bit != 0);
    bytes.iter().flat_map(each).collect()
}

/// Whether the last 16 of these bits are the check sum of all before them: a long division by hand,
/// which has to leave nothing.
fn sum_fits(mut bits: Vec<bool>) -> bool {
    bits[..16].iter_mut().for_each(|bit| *bit = !*bit);
    for at in 0..bits.len() - 16 {
        if bits[at] {
            // The polynomial 0x1021, and the 1 above its 16 bits.
            for term in [0, 4, 11, 16] {
                bits[at + term] ^= true;
            }
        }
    }
    !bits[bits.len() - 16..].contains(&true)
}

/// `None` if there is no whole strip in the picture.
fn told(picture: &[u32], (width, height): Sides) -> Option<Told> {
    let pixel = |x: i32, y: i32| picture[(y * width + x) as usize] & 0x00FF_FFFF;
    let square = |number: i32| {
        let first = pixel(12 + 4 * number, height - 10);
        let mut all = (0..32).map(|at| pixel(12 + 4 * number + at % 4, height - 10 + at / 4));
        let whole = all.all(|one| one == first);
        match first {
            0x00_0000 if whole => Some(true),
            0xFF_FFFF if whole => Some(false),
            _ => None,
        }
    };
    let strip: Vec<bool> = (0..140).map(square).collect::<Option<_>>()?;
    let mut all = bits(b"typing-twin: for tests alone, and in no package for testers");
    all.extend(&strip);
    if !sum_fits(all) {
        return None;
    }
    let mut rest = strip.as_slice();
    let mut take = |bits: usize| {
        let (number, after) = rest.split_at(bits);
        rest = after;
        let add = |sum: u32, bit: &bool| sum * 2 + u32::from(*bit);
        number.iter().fold(0, add)
    };
    let [count, usage, stroke, modifiers, lost, time] = [16, 8, 2, 8, 1, 32].map(&mut take);
    let [stands, since, took] = [1, 32, 24].map(&mut take);
    assert!(stands == 1 || since == 0, "a time without a question");
    Some(Told {
        count,
        usage,
        stroke,
        modifiers,
        lost,
        time,
        asked: (stands == 1).then_some(since),
        took,
    })
}

/// What the strip said each time that the twin came to wait.
fn each_told(world: &World, sides: Sides) -> Vec<Told> {
    let looks = world.looks.iter();
    let read = |look: &Vec<u32>| told(look, sides).expect("a strip that can be read");
    looks.map(read).collect()
}

/// The rule for a second Esc, from the strip alone. The two times can lie either way round.
fn has_to_end(told: &Told) -> bool {
    let since = told.asked.expect("a question that stands");
    let after = told.time.wrapping_sub(since).cast_signed();
    after >= 300_000 && told.lost == 0
}

#[test]
fn the_tool_knows_the_check_sum() {
    // The published check value of this sum, for these nine digits.
    let whole = |sum: [u8; 2]| bits(&[b"123456789".as_slice(), &sum].concat());
    assert!(sum_fits(whole([0x29, 0xB1])));
    assert!(!sum_fits(whole([0x29, 0xB0])));
}

/// `first-frame` and the typing program map the screen by the same two functions. No library that
/// both use may call the kernel, so each has its copy.
#[test]
fn both_programs_map_the_screen_alike() {
    let functions = |file: &'static str| {
        let at = file.find("/// Maps the first `length` bytes of `object`");
        &file[at.expect("where they begin")..]
    };
    let typing = functions(include_str!("../../typing-program/src/mapped.rs"));
    let first_frame = include_str!("../../../tests/kernel/first-frame/src/mapped.rs");
    assert_eq!(functions(first_frame), typing);
}

// 1. The end of the program, and of its twin.

/// Whoever reads a code outside of the program knows these numbers.
#[test]
fn the_five_codes_stay_as_they_are() {
    let codes = [ENDED, NO_RECORD, NO_SCREEN, CALL_FAILED, NO_PAGE];
    assert_eq!(codes, [0, 1, 2, 3, 4]);
}

/// Two steps: a letter, and then `last`.
fn after_a_letter(last: Brings) -> Vec<Step> {
    let (at, shown) = (20_000, 21_000);
    let brings = last;
    vec![
        step(10_000, vec![pressed(9_000, A)], 11_000),
        Step { at, brings, shown },
    ]
}

#[test]
fn the_exit_code_says_how_it_ended() {
    let escape = || vec![pressed(9_000, ESCAPE)];
    let ends = [
        (
            "Esc on an empty page",
            vec![step(10_000, escape(), 11_000)],
            ENDED,
        ),
        ("the loan is over", after_a_letter(Brings::LoanEnded), ENDED),
        ("a wait fails", after_a_letter(Brings::NoWait), CALL_FAILED),
        ("a read fails", after_a_letter(Brings::NoRead), CALL_FAILED),
        (
            "the clock fails, for the question's time",
            after_a_letter(Brings::NoClock(escape())),
            CALL_FAILED,
        ),
    ];
    for who in BOTH {
        for (name, steps, expected) in &ends {
            let (code, world) = play(who, SMALL, steps.clone());
            assert_eq!(code, *expected, "{who:?}: {name}");
            let left = world.steps.len();
            // A wait that fails takes nothing.
            let expected = usize::from(*name == "a wait fails");
            assert_eq!(left, expected, "{who:?}: {name}");
        }
    }
}

/// What the start on a machine gives that isn't as it should be, and which calls were made.
fn bad_start(
    who: Who,
    says: Result<ReportedScreen, CallFailed>,
    maps: bool,
    store: Option<Store>,
    font: &'static [u8],
) -> (u64, Vec<&'static str>) {
    let world = World::new(Vec::new());
    let start = Desk {
        world: &world,
        says,
        maps,
    };
    let code = match who {
        Who::Program => program::run(start, store, font, |page, engine, layer| {
            page.run(engine, layer)
        }),
        Who::Twin => strip::run(start, store, font, BEGAN * 1_000),
    };
    (code, world.into_inner().calls)
}

#[test]
fn a_start_that_fails_has_a_code_of_its_own() {
    let good = || Ok(reported(SMALL));
    let changed = |change: fn(&mut ReportedScreen)| {
        let mut screen = reported(SMALL);
        change(&mut screen);
        Ok(screen)
    };
    for who in BOTH {
        // Its own memory and its font come first, before it asks the kernel for anything.
        let found = bad_start(who, good(), true, None, font());
        assert_eq!(found, (NO_PAGE, vec![]), "{who:?}: no memory");
        for bad in [b"no font".as_slice(), b""] {
            let found = bad_start(who, good(), true, Some(store(SMALL)), bad);
            assert_eq!(found, (NO_PAGE, vec![]), "{who:?}: no font");
        }

        let start = |says, maps| bad_start(who, says, maps, Some(store(SMALL)), font());
        let failed = start(Err(CallFailed), true);
        assert_eq!(failed, (CALL_FAILED, vec!["screen"]), "{who:?}");
        let failed = start(good(), false);
        assert_eq!(failed, (CALL_FAILED, vec!["screen", "map"]), "{who:?}");

        for says in [
            changed(|screen| screen.colours = None),
            changed(|screen| screen.width = 0),
            changed(|screen| screen.stride -= 4),
            changed(|screen| screen.length -= 1),
        ] {
            assert_eq!(start(says, true), (NO_SCREEN, vec!["screen"]), "{who:?}");
        }
        // One line more than its picture has.
        let larger = start(Ok(reported((640, 401))), true);
        assert_eq!(larger, (NO_SCREEN, vec!["screen", "map"]), "{who:?}");
        // The page doesn't fit.
        let small = start(Ok(reported((200, 100))), true);
        assert_eq!(small.0, NO_PAGE, "{who:?}");
        assert_eq!(small.1[..2], ["screen", "map"], "{who:?}");
    }
}

/// What the client makes of the kernel's answer on the screen, with this number for its format.
fn answer(format: u32) -> DisplayInfo {
    let mut bytes = [0; 32];
    // The length has 64 bits, and the high ones are 0.
    for (at, number) in [
        (0, 32),
        (4, 640),
        (8, 400),
        (12, 2_560),
        (16, format),
        (24, 1_024_000),
    ] {
        bytes[at..at + 4].copy_from_slice(&u32::to_le_bytes(number));
    }
    DisplayInfo::decode(&bytes, 32, u16::MAX).expect("an answer that the client takes")
}

/// The kernel may name a format that this program is too old to know. That is no failed call and no
/// reason to stop halfway: the screen is one that the program can't draw on.
#[test]
fn a_format_without_a_name_is_a_screen_that_it_cannot_draw_on() {
    let named = [(1, Colours::BlueFirst), (2, Colours::RedFirst)];
    for (number, colours) in named {
        let says = shape::reported(&answer(number));
        assert_eq!((says.width, says.height), (640, 400));
        assert_eq!((says.stride, says.length), (2_560, 1_024_000));
        assert_eq!(says.colours, Some(colours));
        assert!(Form::of(&says).is_some());
    }

    // The last two would have a name if one half of their bits were read alone.
    for number in [0, 3, u32::MAX, 1 << 16, (1 << 16) | 1] {
        let says = shape::reported(&answer(number));
        assert!(Form::of(&says).is_none(), "{number:#x}");
        for who in BOTH {
            let found = bad_start(who, Ok(says), true, Some(store(SMALL)), font());
            assert_eq!(found, (NO_SCREEN, vec!["screen"]), "{who:?}: {number:#x}");
        }
    }

    // The kernel may also leave something out.
    let mut without = [answer(1); 5];
    without[0].width = None;
    without[1].height = None;
    without[2].stride = None;
    without[3].format = None;
    without[4].length = None;
    for info in without {
        assert!(Form::of(&shape::reported(&info)).is_none(), "{info:?}");
    }
}

/// The twin's own start, and not the one of these tests, which looks at each picture.
#[test]
fn the_twin_runs_to_its_end() {
    let steps = vec![step(10_000, vec![pressed(9_000, ESCAPE)], 11_000)];
    let (expected, seen) = play(Who::Twin, SMALL, steps.clone());
    let world = World::new(steps);
    let start = Desk {
        world: &world,
        says: Ok(reported(SMALL)),
        maps: true,
    };
    let code = strip::run(start, Some(store(SMALL)), font(), BEGAN * 1_000);
    let world = world.into_inner();
    assert_eq!((code, world.now), (expected, seen.now));
    assert_eq!(world.calls, seen.calls);
}

#[test]
fn the_memory_is_there_once() {
    let store = Store::take().expect("the first one gets it");
    assert_eq!(store.picture.len(), 1_280 * 800);
    assert_eq!(store.words.len(), 4_096);
    assert_eq!(store.words_lines.len(), 4_097);
    assert_eq!(store.label_lines.len(), 256);
    assert!(Store::take().is_none());
}

// 2. The twin's strip.

/// The question's time is known only after the picture that shows it. If the strip were drawn with
/// that picture, it would say that no question stands, until the next key.
#[test]
fn two_escs_in_one_read_leave_a_question_that_stands() {
    let escapes = vec![
        pressed(30_000, ESCAPE),
        released(31_000, ESCAPE),
        pressed(32_000, ESCAPE),
        released(33_000, ESCAPE),
    ];
    let steps = vec![
        step(10_000, vec![pressed(9_000, A), released(9_500, A)], 11_000),
        step(34_000, escapes, 40_000),
        end_of_the_loan(50_000),
    ];
    let (code, world) = play(Who::Twin, SMALL, steps);
    assert_eq!(code, ENDED);
    let [_, letter, question] = each_told(&world, SMALL)[..] else {
        panic!("three waits");
    };
    assert_eq!((letter.count, letter.asked), (2, None));
    assert_eq!((question.count, question.asked), (6, Some(40_000)));
    assert_eq!((question.stroke, question.time), (2, 33_000));
}

#[test]
fn the_strip_says_what_arrived() {
    let shift = LEFT_SHIFT;
    let after_a_loss = RawKey {
        flags: 1,
        ..pressed(41_000, B)
    };
    // Past what 32 bits hold.
    let late = (1_u64 << 32) + 5;
    let low = 5;
    let steps = vec![
        step(10_000, vec![pressed(9_000, A)], 15_000),
        step(20_000, vec![key(20_000, A, HELD, 0)], 26_000),
        step(
            32_000,
            vec![
                key(30_000, SHIFT_KEY, PRESSED, shift),
                key(31_000, A, RELEASED, shift),
            ],
            33_000,
        ),
        step(41_000, vec![after_a_loss], 41_001),
        step(late, vec![pressed(late, B)], late + 0x00FF_FFFE),
        step(
            late + 20_000_000,
            vec![pressed(late + 20_000_000, B)],
            late + 40_000_000,
        ),
        step(
            late + 50_000_000,
            vec![pressed(late + 50_000_000, ESCAPE)],
            late + 50_007_000,
        ),
        step(
            late + 60_000_000,
            vec![released(late + 60_000_000, ESCAPE)],
            late + 60_000_001,
        ),
        step(
            late + 70_000_000,
            vec![pressed(late + 70_000_000, A)],
            late + 70_000_002,
        ),
        end_of_the_loan(late + 80_000_000),
    ];
    let (code, world) = play(Who::Twin, SMALL, steps);
    assert_eq!(code, ENDED);

    let asked = Some(low + 50_007_000);
    let escape = u32::from(ESCAPE);
    let lines = [
        // Count; key, what it did, modifier keys, lost; its time; the question; how long it took.
        (0, [0, 0, 0, 0], 0, None, 1_500),
        (1, [4, 1, 0, 0], 9_000, None, 6_000),
        (2, [4, 3, 0, 0], 20_000, None, 6_000),
        (4, [4, 2, 2, 0], 31_000, None, 3_000),
        (5, [5, 1, 0, 1], 41_000, None, 1),
        (6, [5, 1, 0, 0], low, None, 0x00FF_FFFE),
        (7, [5, 1, 0, 0], low + 20_000_000, None, 0x00FF_FFFF),
        (8, [escape, 1, 0, 0], low + 50_000_000, asked, 7_000),
        (9, [escape, 2, 0, 0], low + 60_000_000, asked, 1),
        (10, [4, 1, 0, 0], low + 70_000_000, None, 2),
    ];
    let expected = lines.map(|(count, last, time, asked, took)| {
        let [usage, stroke, modifiers, lost] = last;
        Told {
            count,
            usage,
            stroke,
            modifiers,
            lost,
            time,
            asked,
            took,
        }
    });
    assert_eq!(each_told(&world, SMALL), expected);
}

/// A tool compares the twin's picture with the program's, so nothing else may differ.
#[test]
fn outside_the_strip_the_twin_looks_like_the_program() {
    let three_lines = |at: u64| {
        let keys = [SHIFT_KEY, A, B, ENTER].repeat(3);
        let keys = keys.into_iter().map(|usage| pressed(at, usage));
        step(at, keys.collect(), at + 1_000)
    };
    let lost = RawKey {
        flags: 1,
        ..pressed(500_000, B)
    };
    // More lines than the field shows, then lost keys, and then the question.
    let mut steps: Vec<Step> = (1..=12).map(|at| three_lines(at * 10_000)).collect();
    steps.push(step(500_000, vec![lost], 501_000));
    steps.push(step(600_000, vec![pressed(600_000, ESCAPE)], 601_000));
    steps.push(end_of_the_loan(700_000));

    for sides in [SMALL, (640, 480), (1_280, 800)] {
        let [program, twin] = BOTH.map(|who| play(who, sides, steps.clone()));
        assert_eq!((program.0, twin.0), (ENDED, ENDED));
        let (program, twin) = (program.1.looks, twin.1.looks);
        assert_eq!((program.len(), twin.len()), (15, 15));
        assert!(program[0] != program[14], "nothing was typed");
        let (width, height) = sides;
        for (look, (plain, with_strip)) in program.iter().zip(&twin).enumerate() {
            assert_eq!(told(plain, sides), None, "the program has a strip");
            for (at, (one, other)) in (0..).zip(plain.iter().zip(with_strip)) {
                let (x, y) = (at % width, at / width);
                if (12..572).contains(&x) && (height - 10..height - 2).contains(&y) {
                    assert_eq!(*one, look::GROUND, "the page needs the strip's place");
                } else {
                    assert!(one == other, "{sides:?}, look {look}: {x}, {y}");
                }
            }
        }
    }
}

/// A letter, and an Esc for the question, which is on the screen since 100,000. The next Esc ends
/// the twin, at 400,000 and not before. Its strip is on the screen since 410,000.
fn up_to_the_end(after: Vec<Step>) -> (u64, World) {
    let mut steps = vec![
        step(10_000, vec![pressed(9_000, A)], 11_000),
        step(
            90_000,
            vec![pressed(80_000, ESCAPE), released(85_000, ESCAPE)],
            100_000,
        ),
        step(400_000, vec![pressed(400_000, ESCAPE)], 410_000),
    ];
    steps.extend(after);
    play(Who::Twin, SMALL, steps)
}

#[test]
fn the_last_strip_stays_for_one_second() {
    let last = Told {
        count: 4,
        usage: u32::from(ESCAPE),
        stroke: 1,
        modifiers: 0,
        lost: 0,
        time: 400_000,
        asked: Some(100_000),
        took: 10_000,
    };
    assert!(has_to_end(&last));
    let check = |(code, world): (u64, World), expected: u64, ended_at: u64, waits: usize| {
        assert_eq!((code, world.now), (expected, ended_at * 1_000));
        assert_eq!(world.steps.len(), 0);
        let told = each_told(&world, SMALL);
        assert_eq!(told.len(), 3 + waits);
        assert!(told[3..].iter().all(|told| *told == last));
        // Not only the strip: nothing on the screen changes any more.
        assert!(world.looks[3..].iter().all(|look| *look == world.screen));
    };

    check(up_to_the_end(Vec::new()), ENDED, 1_410_000, 1);

    // Keys change nothing in it, and it isn't longer for them.
    let keys = vec![
        step(450_000, vec![released(450_000, ESCAPE)], 460_000),
        step(900_000, vec![pressed(900_000, A)], 910_000),
        step(1_409_999, vec![pressed(1_409_999, ESCAPE)], 1_409_999),
    ];
    check(up_to_the_end(keys), ENDED, 1_410_000, 4);

    // The end of the loan ends it at once, and so does a call that fails.
    check(
        up_to_the_end(vec![end_of_the_loan(700_000)]),
        ENDED,
        700_000,
        1,
    );
    let at = 700_000;
    for (brings, waits) in [
        (Brings::NoRead, 1),
        (Brings::NoClock(vec![pressed(at, A)]), 2),
    ] {
        let shown = at;
        let step = Step { at, brings, shown };
        // After a clock that fails there is one more wait, and its read asks for the time.
        let mut after = vec![step];
        after.extend((waits == 2).then(|| end_of_the_loan(at)));
        let (code, world) = up_to_the_end(after);
        assert_eq!((code, world.now), (CALL_FAILED, at * 1_000));
        assert_eq!(world.looks.len(), 3 + waits);
    }
}

#[test]
fn an_esc_on_an_empty_page_has_its_last_strip_too() {
    let steps = vec![step(10_000, vec![pressed(9_000, ESCAPE)], 11_000)];
    let (code, world) = play(Who::Twin, SMALL, steps);
    assert_eq!((code, world.now), (ENDED, 1_011_000_000));
    let [_, last] = each_told(&world, SMALL)[..] else {
        panic!("two waits");
    };
    assert_eq!((last.count, last.time, last.asked), (1, 9_000, None));
}

/// If the kernel takes the screen or the keyboard back, there is nothing left to draw on and
/// nothing to wait for.
#[test]
fn the_end_of_the_loan_has_no_last_strip() {
    for who in BOTH {
        let steps = after_a_letter(Brings::LoanEnded);
        let (code, world) = play(who, SMALL, steps);
        assert_eq!((code, world.now), (ENDED, 21_000_000), "{who:?}");
        assert_eq!((world.in_vain, world.looks.len()), (0, 2), "{who:?}");
        assert!(world.looks[1] == world.screen, "{who:?}");
    }
}

#[test]
fn a_tool_can_judge_the_second_esc() {
    // It came before the question's picture. So the difference is below 0.
    let early = vec![
        pressed(80_000, ESCAPE),
        released(85_000, ESCAPE),
        pressed(90_000, ESCAPE),
    ];
    let shown = 100_000;
    let judged = |more: Vec<Step>| {
        let mut steps = vec![
            step(10_000, vec![pressed(9_000, A)], 11_000),
            step(95_000, early.clone(), shown),
        ];
        steps.extend(more);
        let (code, world) = play(Who::Twin, SMALL, steps);
        assert_eq!(code, ENDED);
        let told = *each_told(&world, SMALL).last().unwrap();
        let ended_itself = world.now == (u64::from(told.time) + 1_000_000) * 1_000;
        (has_to_end(&told), ended_itself)
    };
    let over = 5_000_000;
    let goes_on = (false, false);
    assert_eq!(judged(vec![end_of_the_loan(over)]), goes_on);
    let next = |time: u64, key: RawKey| step(time, vec![released(time, ESCAPE), key], time);
    let too_early = next(shown + 299_999, pressed(shown + 299_999, ESCAPE));
    assert_eq!(judged(vec![too_early, end_of_the_loan(over)]), goes_on);
    let in_time = next(shown + 300_000, pressed(shown + 300_000, ESCAPE));
    assert_eq!(judged(vec![in_time]), (true, true));
    let after_a_loss = RawKey {
        flags: 1,
        ..pressed(shown + 900_000, ESCAPE)
    };
    let doubted = next(shown + 900_000, after_a_loss);
    assert_eq!(judged(vec![doubted, end_of_the_loan(over)]), goes_on);
}

/// A tool can take its picture while the strip is being drawn. Then it must not get an answer that
/// was never there.
#[test]
fn half_a_strip_is_no_answer() {
    let steps = vec![
        step(10_000, vec![pressed(9_000, A)], 11_000),
        step(20_000, vec![released(19_000, A)], 21_000),
        end_of_the_loan(30_000),
    ];
    let (_, world) = play(Who::Twin, SMALL, steps);
    let [none, old, new] = &world.looks[..] else {
        panic!("three waits");
    };
    let (width, height) = SMALL;
    let blank = vec![look::GROUND; old.len()];
    assert_eq!(told(&blank, SMALL), None);
    for (old, new) in [(&blank, none), (none, old), (old, new)] {
        let [before, after] = [old, new].map(|look| told(look, SMALL));
        assert!(before != after);
        // `part` says which pixels are drawn already.
        let mixed = |part: &dyn Fn(i32, i32) -> bool| {
            let pixels = (0..).zip(old.iter().zip(new));
            let pick = |(at, (old, new)): (i32, (&u32, &u32))| {
                if part(at % width, at / width) {
                    *new
                } else {
                    *old
                }
            };
            told(&pixels.map(pick).collect::<Vec<_>>(), SMALL)
        };
        let fine = |found: Option<Told>| found.is_none() || found == before || found == after;
        for squares in 0..=140 {
            assert!(fine(mixed(&|x, _| x < 12 + 4 * squares)), "{squares}");
        }
        for rows in 0..=8 {
            assert!(fine(mixed(&|_, y| y < height - 10 + rows)), "{rows} rows");
        }
        assert_eq!(mixed(&|_, _| false), before);
        assert_eq!(mixed(&|_, _| true), after);
    }
}

// 3. The program's own font.

/// `docs/engineering/DATA_AND_FONT_INVENTORY.md` has the same SHA-256 for the file as it was
/// published.
#[test]
fn the_program_has_the_release_s_font() {
    let digest = Sha256::digest(program::FONT);
    let found: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    let published = "f3961a9cde016d41a4879aecda1474d3a36d6bf54fa0e4643de029cc2248b0e8";
    assert_eq!(found, published);
}

/// What the program shows on a screen of this size: at first, after these keys, and after an Esc.
/// Drawn without the program and without its files but the font: by the page's own calls, into a
/// picture in memory. A tool that compares the screen with what it should be can do the same.
fn drawn_outside((width, height): Sides, keys: &[u16]) -> [Vec<u32>; 3] {
    let other = |what| Input::Other(Event { time: 0, what });
    let key = |usage, stroke| Input::Key {
        time: 0,
        key: Key {
            usage,
            stroke,
            modifiers: 0,
        },
        keys_lost: false,
    };
    let size = What::Size {
        width,
        height,
        scale: Scale::PLAIN,
    };
    let began = [other(size), other(What::KeyboardGained)];
    let both = |&usage| [Stroke::Pressed, Stroke::Released].map(|stroke| key(usage, stroke));
    let typed: Vec<Input> = keys.iter().flat_map(both).collect();
    let escape = [key(ESCAPE, Stroke::Pressed)];

    let pixels = (width * height) as usize;
    let (mut drawn, mut shown) = (vec![0; pixels], vec![0; pixels]);
    let mut layer = MemoryLayer::new(&mut drawn, &mut shown, (width, height), &US).unwrap();

    let mut places = Box::new(Room::<PAGE_BYTES>::EMPTY);
    let mut drawing = Box::new(DrawingRoom::EMPTY);
    let font = Font::open(program::FONT).unwrap();
    let mut engine = FontEngine::new(font, &mut places, &mut drawing);

    let (mut words, mut lines) = (vec![0; PAGE_BYTES], vec![Line::EMPTY; PAGE_BYTES + 1]);
    let mut label_lines = vec![Line::EMPTY; LINES];
    let memory = Memory {
        field: FieldMemory {
            words: &mut words,
            lines: &mut lines,
        },
        lines: &mut label_lines,
    };
    let mut page = Page::new(Direction::LeftToRight, memory).unwrap();
    [&began[..], &typed, &escape].map(|input| {
        layer.give(input);
        assert_eq!(page.turn(&mut engine, &mut layer), Ok(Next::GoOn));
        layer.shown().to_vec()
    })
}

/// The program with its own font, from its start until a second Esc ends it. Each of its three
/// pictures is the one that a tool draws for itself.
#[test]
fn with_its_own_font_the_program_shows_what_a_tool_draws() {
    // "hello": h, e, l, l, o.
    let word = [0x0B, 0x08, 0x0F, 0x0F, 0x12];
    for sides in [SMALL, (800, 600), (1_280, 800)] {
        let both = |&usage| [pressed(9_000, usage), released(9_000, usage)];
        let steps = vec![
            step(10_000, word.iter().flat_map(both).collect(), 11_000),
            step(20_000, vec![pressed(19_000, ESCAPE)], 21_000),
            step(
                400_000,
                vec![released(30_000, ESCAPE), pressed(399_000, ESCAPE)],
                401_000,
            ),
        ];
        let (code, world) = play_with(program::FONT, Who::Program, sides, steps);
        assert_eq!((code, world.steps.len()), (ENDED, 0), "{sides:?}");
        let outside = drawn_outside(sides, &word);
        assert!(world.looks == outside, "{sides:?}");
        let [empty, with_words, asks] = &outside;
        assert!(empty != with_words && with_words != asks, "{sides:?}");
    }
}
