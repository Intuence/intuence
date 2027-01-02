//! The program's tests, on the controls' three test engines: two false ones, and the real one with
//! a font that is made up. The last test runs the program beside a model of its rules ([`model`]),
//! which was written first and from the tables of ADR-0024 T12 alone.

// Some of it is for the controls' own tests alone.
#[allow(dead_code)]
#[path = "../../../ui/controls/src/tests/engines.rs"]
mod engines;
mod lent;
mod model;
#[path = "../../../ui/typography/src/tests/public_types.rs"]
mod public_types;
mod release_font;

use std::collections::BTreeMap;

use intuence_controls::{
    Action, Change, Input, MemoryLayer, Node, Picture, Role, Scale, States, look,
};
use intuence_keys::{
    BACKSPACE, LEFT_ALT, LEFT_CTRL, LEFT_SHIFT, NUM_LOCK, RIGHT_ALT, RIGHT_SHIFT, US,
};
use intuence_rendering::Rect;

use crate::*;
use engines::{Line, Script, Toy};
use model::{How, Model};
use public_types::public_types;

const A: u16 = 0x04;
const ENTER: u16 = 0x28;
const LEFT_ARROW: u16 = 0x50;
const PAD_PLUS: u16 = 0x57;
const PAD_ENTER: u16 = 0x58;
const PAD_FIVE: u16 = 0x5D;
const PAD_FULL_STOP: u16 = 0x63;
const SHIFT_KEY: u16 = 0xE1;

// The words of the status, written out again: a test that took them from the program would agree
// with any change.
const ASKS: &str = "Press Esc again to end. Your words will be gone. To go on, keep typing.";
const LOST_AND_HERE: &str = "Some keys did not arrive. The rest of what you typed is here.";
const LOST: &str = "Some keys did not arrive.";
const FULL: &str = "This page is full. Backspace makes room.";
const PAD: &str = "The number pad is off. Num Lock turns it on; on a Mac, the clear key.";
const NOTHING: &str = "";

/// What brings each line of the status: the question, lost keys, a pad that is off, a full page.
const EACH_STATUS: [(bool, bool, bool, bool, &str); 5] = [
    (true, false, false, false, ASKS),
    (false, true, false, false, LOST_AND_HERE),
    (false, false, true, false, PAD),
    (false, true, false, true, LOST),
    (false, false, false, true, FULL),
];

/// Memory for a test, which lives until its process ends.
fn kept<T: 'static>(things: Vec<T>) -> &'static mut [T] {
    Box::leak(things.into_boxed_slice())
}

fn key(time: u64, usage: u16, stroke: Stroke, modifiers: u8) -> Input {
    Input::Key {
        time,
        key: Key {
            usage,
            stroke,
            modifiers,
        },
        keys_lost: false,
    }
}

fn pressed(time: u64, usage: u16) -> Input {
    key(time, usage, Stroke::Pressed, 0)
}

fn held(time: u64, usage: u16) -> Input {
    key(time, usage, Stroke::Repeated, 0)
}

fn let_go(time: u64, usage: u16) -> Input {
    key(time, usage, Stroke::Released, 0)
}

/// The same key, and some before it never arrived.
fn after_a_loss(input: Input) -> Input {
    match input {
        Input::Key { time, key, .. } => Input::Key {
            time,
            key,
            keys_lost: true,
        },
        other => other,
    }
}

fn other(what: What) -> Input {
    Input::Other(Event { time: 0, what })
}

/// What a program gets first: the size of the screen, and the keyboard.
fn start(width: i32, height: i32) -> Vec<Input> {
    let size = What::Size {
        width,
        height,
        scale: Scale::PLAIN,
    };
    vec![other(size), other(What::KeyboardGained)]
}

/// The layer of these tests: a picture in memory, and how often the program used two of its calls.
struct Counting {
    layer: MemoryLayer<'static>,
    shown: usize,
    asked_for_the_time: usize,
}

impl Layer for Counting {
    fn picture(&mut self) -> Option<Picture<'_>> {
        self.layer.picture()
    }

    fn show(&mut self, changed: Rect) {
        self.shown += 1;
        self.layer.show(changed);
    }

    fn next(&mut self) -> Option<Event> {
        self.layer.next()
    }

    fn more(&mut self) -> bool {
        self.layer.more()
    }

    fn now(&mut self) -> u64 {
        self.asked_for_the_time += 1;
        self.layer.now()
    }
}

/// The program on a screen in memory, as a person has it.
struct Desk {
    page: Page<'static, Toy>,
    engine: Toy,
    layer: Counting,
}

impl Desk {
    fn new(script: Script, room: usize) -> Self {
        Self::with(script, room, (640, 480))
    }

    fn with(script: Script, room: usize, sides: (i32, i32)) -> Self {
        Self::on(Toy::new(script), room, sides)
    }

    fn on(engine: Toy, room: usize, (width, height): (i32, i32)) -> Self {
        let memory = Memory {
            field: FieldMemory {
                words: kept(vec![0; room]),
                lines: kept(vec![Line::default(); room + 1]),
            },
            lines: kept(vec![Line::default(); LINES]),
        };
        let pixels = (width * height) as usize;
        let (drawn, shown) = (kept(vec![0; pixels]), kept(vec![0; pixels]));
        let mut desk = Self {
            page: Page::new(engine.script.direction(), memory).unwrap(),
            engine,
            layer: Counting {
                layer: MemoryLayer::new(drawn, shown, (width, height), &US).unwrap(),
                shown: 0,
                asked_for_the_time: 0,
            },
        };
        assert_eq!(desk.turn(start(width, height), 0), Next::GoOn);
        desk
    }

    /// One turn: all of `input` is there at once, and a person sees the picture after it from
    /// `shown` on.
    fn turn(&mut self, input: Vec<Input>, shown: u64) -> Next {
        self.layer.layer.give(kept(input));
        self.layer.layer.set_clock(shown);
        let next = self.page.turn(&mut self.engine, &mut self.layer).unwrap();
        self.check_the_picture();
        next
    }

    fn draw(&mut self) {
        let done = self.page.show(&mut self.engine, &mut self.layer);
        assert_eq!(done, Ok(()));
        self.check_the_picture();
    }

    fn check_the_picture(&self) {
        let same = self.layer.layer.drawn() == self.layer.layer.shown();
        assert!(same, "something was drawn and not shown");
    }

    fn put(&mut self, words: &str) {
        put(&mut self.page.window, &mut self.engine, words);
    }

    fn facts(&mut self, question: bool, lost: bool, pad: bool) {
        facts(&mut self.page, question, lost, pad);
    }
}

/// Puts `words` in place of all that is in the window's field, in one action.
fn put<E: Engine, const N: usize>(window: &mut Window<'_, E, N>, engine: &mut E, words: &str) {
    let position = |at| Position {
        at,
        side: Side::Before,
    };
    let node = field_of(window);
    let (number, end) = (node.number, node.value.unwrap().words.len());
    let action = Action::ReplaceWords {
        from: position(0),
        to: position(end),
        words,
    };
    assert_eq!(window.act(engine, number, action), Ok(()));
}

/// Lets the question, the line on lost keys and the line on the pad stand as asked, whatever a
/// person would have to do for that.
fn facts<E: Engine>(page: &mut Page<'_, E>, question: bool, lost: bool, pad: bool) {
    let since = Some(0);
    page.question = question.then_some(Question { since, lost: false });
    page.loss = lost.then_some(Loss { since });
    page.pad_is_off = pad;
}

fn field_of<'p, E: Engine, const N: usize>(window: &'p Window<'_, E, N>) -> Node<'p> {
    let mut nodes = window.children();
    nodes.find(|node| node.role == Role::TextField).unwrap()
}

fn field<'p, E: Engine>(page: &'p Page<'_, E>) -> Node<'p> {
    field_of(&page.window)
}

fn words_of<E: Engine>(page: &Page<'_, E>) -> String {
    field(page).value.unwrap().words.to_owned()
}

/// The label below the field that says its changes aloud.
fn status<'p, E: Engine>(page: &'p Page<'_, E>) -> Option<Node<'p>> {
    let nodes = page.window.children();
    let mut below = nodes.skip_while(|node| node.role != Role::TextField);
    below.find(|node| node.states.has(States::SAY_CHANGES_ALOUD))
}

fn says<'p, E: Engine>(page: &'p Page<'_, E>) -> &'p str {
    status(page).map_or(NOTHING, |node| node.name)
}

/// The label above the field that says its changes aloud.
fn above<'p, E: Engine>(page: &'p Page<'_, E>) -> Option<Node<'p>> {
    let nodes = page.window.children();
    let mut above = nodes.take_while(|node| node.role != Role::TextField);
    above.find(|node| node.states.has(States::SAY_CHANGES_ALOUD))
}

// 1. The words.

#[test]
fn the_page_has_the_words_of_the_record() {
    for script in Script::ALL {
        let mut desk = Desk::new(script, 64);
        assert_eq!(desk.page.window.root().name, "Type something");
        let expected = [
            (Role::Label, "Type something"),
            (
                Role::Label,
                "This is a first test of typing. Your words appear below. The keys work as on a \
                 US keyboard. On others, some give another letter or sign. This program does not \
                 save what you type, and sends it nowhere.",
            ),
            (Role::Label, "Never type a password here."),
            (Role::TextField, "Type something"),
            (Role::Label, "Esc ends this program."),
        ];
        let nodes: Vec<_> = desk.page.window.children().collect();
        let found: Vec<_> = nodes.iter().map(|node| (node.role, node.name)).collect();
        assert_eq!(found, expected);
        let quiet = |node: &Node<'_>| !node.states.has(States::SAY_CHANGES_ALOUD);
        assert!(nodes.iter().all(quiet));

        // The two that come and go say so aloud, one above the field and one below it.
        desk.put(&"\n".repeat(40));
        desk.facts(true, false, false);
        desk.draw();
        let name = above(&desk.page).unwrap().name;
        let expected =
            "There is more above. It is not lost, but this version cannot move up to it.";
        assert_eq!((name, says(&desk.page)), (expected, ASKS));
    }
}

// 2. Esc.

#[test]
fn esc_ends_an_empty_page_at_once() {
    let escape = pressed(9, ESCAPE);
    for (input, expected) in [
        (vec![escape], Next::End),
        (
            vec![pressed(1, A), pressed(2, BACKSPACE), escape],
            Next::End,
        ),
        (vec![after_a_loss(escape)], Next::End),
        (vec![held(8, ESCAPE), let_go(9, ESCAPE)], Next::GoOn),
    ] {
        for script in Script::ALL {
            let mut desk = Desk::new(script, 64);
            assert_eq!(desk.turn(input.clone(), 10), expected);
        }
    }
}

/// The question stands on the screen since 1,100,000, below one letter.
fn asked(script: Script) -> Desk {
    let mut desk = Desk::new(script, 64);
    assert_eq!(desk.turn(vec![pressed(1, A)], 2), Next::GoOn);
    let next = desk.turn(vec![pressed(1_000_000, ESCAPE)], 1_100_000);
    let now = (next, says(&desk.page), words_of(&desk.page));
    assert_eq!(now, (Next::GoOn, ASKS, "a".to_owned()));
    desk
}

#[test]
fn esc_with_words_asks_first() {
    let late = 9_000_000;
    let with_alt = key(late, ESCAPE, Stroke::Pressed, LEFT_ALT);
    // What comes in one turn, and then what the status says and which words are there. `None` if
    // the program ended.
    for (name, input, expected) in [
        (
            "too early",
            vec![pressed(1_399_999, ESCAPE)],
            Some((ASKS, "a")),
        ),
        ("in time", vec![pressed(1_400_000, ESCAPE)], None),
        (
            "held",
            vec![held(late, ESCAPE), let_go(late, ESCAPE)],
            Some((ASKS, "a")),
        ),
        ("with the Alt key down", vec![with_alt], None),
        ("a letter", vec![pressed(late, A)], Some((NOTHING, "aa"))),
        ("a held letter", vec![held(late, A)], Some((NOTHING, "aa"))),
        ("a letter let go", vec![let_go(late, A)], Some((ASKS, "a"))),
        (
            "Backspace",
            vec![pressed(late, BACKSPACE)],
            Some((NOTHING, "")),
        ),
        (
            "Shift alone",
            vec![pressed(late, SHIFT_KEY)],
            Some((NOTHING, "a")),
        ),
        (
            "an arrow",
            vec![pressed(late, LEFT_ARROW)],
            Some((NOTHING, "a")),
        ),
        (
            "keys lost right before it",
            vec![after_a_loss(pressed(late, ESCAPE))],
            Some((ASKS, "a")),
        ),
        (
            "keys lost earlier",
            vec![after_a_loss(let_go(late, A)), pressed(late + 1, ESCAPE)],
            Some((ASKS, "a")),
        ),
        (
            "the next one after a loss",
            vec![
                after_a_loss(pressed(late, ESCAPE)),
                pressed(late + 1, ESCAPE),
            ],
            None,
        ),
        (
            "a new question in the same turn",
            vec![
                pressed(late, A),
                pressed(late + 1, ESCAPE),
                pressed(late + 900_000, ESCAPE),
            ],
            Some((ASKS, "aa")),
        ),
    ] {
        for script in Script::ALL {
            let mut desk = asked(script);
            let next = desk.turn(input.clone(), 10_000_000);
            let words = words_of(&desk.page);
            let found = (next == Next::GoOn).then_some((says(&desk.page), words.as_str()));
            assert_eq!(found, expected, "{script:?}: {name}");
        }
    }
}

#[test]
fn an_early_esc_does_not_start_the_time_again() {
    let mut desk = asked(Script::Plain);
    let early = desk.turn(vec![pressed(1_200_000, ESCAPE)], 1_300_000);
    assert_eq!((early, says(&desk.page)), (Next::GoOn, ASKS));
    let next = desk.turn(vec![pressed(1_400_000, ESCAPE)], 1_500_000);
    assert_eq!(next, Next::End);
}

#[test]
fn the_time_goes_with_the_question() {
    let mut desk = asked(Script::Plain);
    desk.turn(vec![pressed(2_000_000, A)], 2_100_000);
    desk.turn(vec![pressed(3_000_000, ESCAPE)], 3_100_000);
    // Long after the first question, and right after the second.
    let next = desk.turn(vec![pressed(3_200_000, ESCAPE)], 3_300_000);
    assert_eq!((next, says(&desk.page)), (Next::GoOn, ASKS));
}

#[test]
fn nobody_answers_a_question_that_is_not_on_the_screen() {
    // Two in one turn, however far apart.
    let mut desk = Desk::new(Script::Plain, 64);
    let input = vec![
        pressed(1, A),
        pressed(2, ESCAPE),
        pressed(9_000_000, ESCAPE),
    ];
    let next = desk.turn(input, 9_100_000);
    assert_eq!((next, says(&desk.page)), (Next::GoOn, ASKS));

    // Keys that were lost before the question could be seen are no reason to doubt the answer.
    let mut desk = Desk::new(Script::Plain, 64);
    desk.turn(vec![pressed(1, A)], 2);
    let input = [pressed(3, ESCAPE), let_go(4, ESCAPE)].map(after_a_loss);
    desk.turn(input.to_vec(), 1_000_000);
    let next = desk.turn(vec![pressed(1_300_000, ESCAPE)], 1_400_000);
    assert_eq!(next, Next::End);
}

/// The question and since when it has been on the screen, as a tool sees it that reads the
/// program's twin.
#[test]
fn the_question_says_since_when_it_stands() {
    // Nothing before the question, and then the time of the first picture with it. That is not the
    // time of the Esc.
    let mut desk = Desk::new(Script::Plain, 64);
    desk.turn(vec![pressed(1, A)], 2);
    assert_eq!(desk.page.question_since(), None);
    let key = Key {
        usage: ESCAPE,
        stroke: Stroke::Pressed,
        modifiers: 0,
    };
    let escape = Event {
        time: 1_000_000,
        what: What::Key {
            key,
            keys_lost: false,
        },
    };
    let next = desk.page.event(&mut desk.engine, &escape);
    assert_eq!(next, Ok(Next::GoOn));
    assert_eq!(desk.page.question_since(), None, "no picture has shown it");
    desk.layer.layer.set_clock(1_100_000);
    desk.draw();
    let asked_at = Some(1_100_000);
    assert_eq!(desk.page.question_since(), asked_at);

    // The same after an Esc that came too early.
    let next = desk.turn(vec![pressed(1_200_000, ESCAPE)], 1_300_000);
    assert_eq!((next, desk.page.question_since()), (Next::GoOn, asked_at));

    // And after the Esc that ended the program.
    let next = desk.turn(vec![pressed(1_400_000, ESCAPE)], 1_500_000);
    assert_eq!((next, desk.page.question_since()), (Next::End, asked_at));

    // Nothing once it is gone.
    let mut desk = asked(Script::Plain);
    assert_eq!(desk.page.question_since(), asked_at);
    desk.turn(vec![pressed(2_000_000, A)], 2_100_000);
    assert_eq!(desk.page.question_since(), None);
}

// 3. The line of status.

/// All sixteen ways in which its four facts can stand, and the way from each to each.
#[test]
fn the_status_says_the_first_thing_that_holds() {
    let bits = |number: usize| [1, 2, 4, 8].map(|bit| number & bit != 0);
    let expected = |number| match bits(number) {
        [true, _, _, _] => ASKS,
        [_, true, false, _] => LOST_AND_HERE,
        [_, true, true, _] => LOST,
        [_, _, true, _] => FULL,
        [_, _, _, true] => PAD,
        _ => NOTHING,
    };
    let mut desk = Desk::new(Script::Plain, 4);
    let mut go = |number| {
        let [question, lost, full, pad] = bits(number);
        desk.put(if full { "full" } else { "" });
        desk.facts(question, lost, pad);
        desk.draw();
        assert_eq!(says(&desk.page), expected(number), "{number}");
        let told = desk.page.window.changes();
        let told = told.map(|turn| turn.changes().collect::<Vec<_>>());
        let mut told = told.unwrap_or_default();
        told.retain(|change| !matches!(change, Change::Words { .. }));
        told.len()
    };
    for from in 0..16 {
        for to in 0..16 {
            go(from);
            // A screen reader hears of it once, or not at all.
            let once = usize::from(expected(from) != expected(to));
            assert_eq!(go(to), once, "{from} to {to}");
        }
    }
}

// 4. Lost keys.

/// The line stands on the screen since 1,000,000. The key that brought it came at 500,000.
fn lost(room: usize) -> Desk {
    let mut desk = Desk::new(Script::Plain, room);
    desk.turn(vec![after_a_loss(pressed(500_000, A))], 1_000_000);
    let expected = if room == 1 { LOST } else { LOST_AND_HERE };
    assert_eq!(says(&desk.page), expected);
    desk
}

#[test]
fn the_line_on_lost_keys_stays_two_seconds_at_least() {
    let gone = |mut desk: Desk, input: Input| {
        desk.turn(vec![input], 9_000_000);
        ![LOST, LOST_AND_HERE].contains(&says(&desk.page))
    };
    assert!(!gone(lost(64), pressed(2_999_999, A)));
    assert!(gone(lost(64), pressed(3_000_000, A)));
    // Any key that is pressed, and none that is held or let go.
    assert!(gone(lost(64), pressed(3_000_000, SHIFT_KEY)));
    assert!(!gone(lost(64), held(5_000_000, A)));
    assert!(!gone(lost(64), let_go(5_000_000, A)));
    // On a full page the same, with a shorter line.
    assert!(!gone(lost(1), pressed(2_999_999, A)));
    assert!(gone(lost(1), pressed(3_000_000, A)));
}

#[test]
fn more_lost_keys_start_the_two_seconds_again() {
    let mut desk = lost(64);
    // The words stay as they are, and so does the picture.
    let picture = desk.layer.layer.shown().to_vec();
    desk.turn(vec![after_a_loss(let_go(2_900_000, SHIFT_KEY))], 2_950_000);
    assert!(picture == desk.layer.layer.shown());
    desk.turn(vec![pressed(4_949_999, A)], 4_949_999);
    assert_eq!(says(&desk.page), LOST_AND_HERE);
    desk.turn(vec![pressed(4_950_000, A)], 4_960_000);
    assert_eq!(says(&desk.page), NOTHING);
}

#[test]
fn a_page_that_becomes_full_does_not_start_them_again() {
    let mut desk = lost(2);
    desk.turn(vec![pressed(1_500_000, A)], 1_600_000);
    assert_eq!(says(&desk.page), LOST);
    desk.turn(vec![pressed(3_000_000, SHIFT_KEY)], 3_100_000);
    assert_eq!(says(&desk.page), FULL);
}

#[test]
fn the_question_covers_the_line_on_lost_keys() {
    let mut desk = lost(64);
    desk.turn(vec![pressed(1_500_000, ESCAPE)], 1_600_000);
    assert_eq!(says(&desk.page), ASKS);
    // Two seconds after it was first there. But nobody could read it while the question stood.
    desk.turn(vec![pressed(3_500_000, A)], 3_600_000);
    assert_eq!(says(&desk.page), LOST_AND_HERE);
    desk.turn(vec![pressed(5_599_999, A)], 5_599_999);
    assert_eq!(says(&desk.page), LOST_AND_HERE);
    desk.turn(vec![pressed(5_600_000, A)], 5_700_000);
    assert_eq!(says(&desk.page), NOTHING);

    // A question that came and went between two pictures covered nothing.
    let mut desk = lost(64);
    let input = vec![pressed(1_100_000, ESCAPE), pressed(1_200_000, A)];
    desk.turn(input, 1_300_000);
    assert_eq!(says(&desk.page), LOST_AND_HERE);
    desk.turn(vec![pressed(3_000_000, A)], 3_100_000);
    assert_eq!(says(&desk.page), NOTHING);
}

// 5. The number pad.

#[test]
fn the_number_pad_says_that_it_is_off() {
    for (name, input, says_now, words) in [
        ("the digit held", held(3, PAD_FIVE), PAD, ""),
        ("the digit let go", let_go(3, PAD_FIVE), PAD, ""),
        ("the full stop", pressed(3, PAD_FULL_STOP), PAD, ""),
        ("Shift", pressed(3, SHIFT_KEY), PAD, ""),
        ("Control", pressed(3, 0xE0), PAD, ""),
        ("the last modifier key", pressed(3, 0xE7), PAD, ""),
        ("a letter let go", let_go(3, A), PAD, ""),
        ("a letter that is still held", held(3, A), PAD, "a"),
        ("a letter", pressed(3, A), NOTHING, "a"),
        ("the pad's plus sign", pressed(3, PAD_PLUS), NOTHING, "+"),
        ("the pad's Enter", pressed(3, PAD_ENTER), NOTHING, "\n"),
        ("an arrow", pressed(3, LEFT_ARROW), NOTHING, ""),
        ("Backspace", pressed(3, BACKSPACE), NOTHING, ""),
        ("Num Lock", pressed(3, NUM_LOCK), NOTHING, ""),
    ] {
        for script in Script::ALL {
            let mut desk = Desk::new(script, 64);
            desk.turn(vec![pressed(1, NUM_LOCK), pressed(2, PAD_FIVE)], 2);
            assert_eq!((says(&desk.page), words_of(&desk.page).as_str()), (PAD, ""));
            desk.page.window.changes();
            desk.turn(vec![input], 4);
            let found = (says(&desk.page), words_of(&desk.page));
            assert_eq!(found, (says_now, words.to_owned()), "{script:?}: {name}");
            // A line that stays isn't told anew.
            let told = desk.page.window.changes().is_some();
            assert_eq!(told, (says_now, words) != (PAD, ""), "{script:?}: {name}");
        }
    }
}

#[test]
fn num_lock_counts_as_on_at_the_start() {
    let mut desk = Desk::new(Script::Plain, 64);
    let twice = [NUM_LOCK, PAD_FIVE, NUM_LOCK, PAD_FIVE];
    let all = [PAD_FIVE].into_iter().chain(twice);
    desk.turn(all.map(|usage| pressed(1, usage)).collect(), 2);
    let found = (says(&desk.page), words_of(&desk.page));
    assert_eq!(found, (NOTHING, "55".to_owned()));
}

// 6. A full page.

#[test]
fn a_full_page_says_so_until_there_is_room() {
    let mut desk = Desk::new(Script::Plain, PAGE_BYTES);
    let lines = ("x".repeat(63) + "\n").repeat(64);
    desk.put(&lines[..4_095]);
    let mut step = |usage, bytes, expected| {
        desk.turn(vec![pressed(1, usage)], 2);
        let found = (words_of(&desk.page).len(), says(&desk.page));
        assert_eq!(found, (bytes, expected));
    };
    step(SHIFT_KEY, 4_095, NOTHING);
    step(A, 4_096, FULL);
    // It takes no more, and the program goes on.
    step(A, 4_096, FULL);
    step(ENTER, 4_096, FULL);
    step(BACKSPACE, 4_095, NOTHING);
}

// 7. Lines out of view.

#[test]
fn the_row_above_says_that_there_is_more() {
    for script in Script::ALL {
        let mut desk = Desk::new(script, 64);
        let rows = rows(&desk);
        for lines in 2..rows + 4 {
            desk.turn(vec![pressed(1, ENTER)], 2);
            assert_eq!(above(&desk.page).is_some(), lines > rows, "{lines}");
        }
        for lines in (1..rows + 3).rev() {
            desk.turn(vec![pressed(1, BACKSPACE)], 2);
            assert_eq!(above(&desk.page).is_some(), lines > rows, "{lines}");
        }
    }
}

/// How many whole lines the field holds. There are 8 units above and below them.
fn rows(desk: &Desk) -> usize {
    let height = field(&desk.page).place.height.minus(Length::units(16));
    let line = desk.engine.line_height(look::TEXT);
    usize::try_from(height.in_parts() / line.in_parts()).unwrap()
}

// 8. One picture for all that came at once.

#[test]
fn many_keys_in_one_turn_give_one_picture() {
    let mut desk = Desk::new(Script::Plain, 128);
    desk.layer.shown = 0;
    desk.turn((0..64).map(|time| pressed(time, A)).collect(), 99);
    assert_eq!(words_of(&desk.page).len(), 64);
    // The field alone, once. And nobody needs to know when.
    assert_eq!((desk.layer.shown, desk.layer.asked_for_the_time), (1, 0));
    desk.turn(vec![pressed(100, ESCAPE)], 101);
    assert_eq!(desk.layer.asked_for_the_time, 1);
    // The question's time is known by now.
    desk.turn(vec![let_go(102, ESCAPE)], 103);
    assert_eq!(desk.layer.asked_for_the_time, 1);
}

// 9. The page on each screen.

#[test]
fn every_word_is_whole_and_the_field_has_three_lines() {
    for script in Script::ALL {
        page_on_each_screen(&format!("{script:?}"), &|| Toy::new(script));
    }
}

fn page_on_each_screen(engine_name: &str, engine: &dyn Fn() -> Toy) {
    for width in [640, 800, 1_280] {
        for height in [400, 440, 479, 480, 600, 800] {
            let name = format!("{engine_name} {width} {height}");
            let mut desk = Desk::on(engine(), 64, (width, height));
            let nodes = desk.page.window.children();
            let labels: Vec<_> = nodes.filter(|node| node.role == Role::Label).collect();
            assert_eq!(labels.len(), 4, "{name}");
            for label in &labels {
                whole(&desk, label, &name);
            }
            assert!(rows(&desk) >= 3, "{name}: {} lines", rows(&desk));

            // With each line of the status, and lines out of view above.
            desk.put(&"\n".repeat(40));
            for (question, lost, pad, full, expected) in EACH_STATUS {
                if full {
                    desk.put(&"\n".repeat(64));
                }
                desk.facts(question, lost, pad);
                desk.engine.drawn.clear();
                desk.draw();
                let label = status(&desk.page).unwrap();
                assert_eq!(label.name, expected, "{name}");
                whole(&desk, &label, &name);
                if question {
                    whole(&desk, &above(&desk.page).unwrap(), &name);
                }
            }

            // One below the other, and none past the edge.
            let area = desk.page.window.root().place;
            let mut top = Length::ZERO;
            for node in desk.page.window.children() {
                assert!(node.place.top >= top, "{name}: {}", node.name);
                assert!(node.place.end() <= area.end(), "{name}: {}", node.name);
                top = node.place.bottom();
            }
            assert!(top <= area.bottom(), "{name}");
        }
    }
}

/// Each word of the label was drawn inside its place, since the engine's list was emptied.
fn whole(desk: &Desk, label: &Node<'_>, name: &str) {
    let place = label.place;
    let drawn = desk.engine.drawn.iter();
    let lines: Vec<_> = drawn
        .filter(|line| line.1.top >= place.top && line.1.bottom() <= place.bottom())
        .collect();
    let shown: String = lines.iter().map(|line| line.0.as_str()).collect();
    assert_eq!(shown, label.name, "{name}");
    // The place of its words, which is shorter than the label's.
    assert!(lines.iter().all(|line| line.2 <= line.1.length), "{name}");
}

// The end, and what is no end.

/// A page and its layer for [`Page::run`], which takes everything in `input` at once.
fn run(mut input: Vec<Input>, (width, height): (i32, i32)) -> (Result<(), Refused>, String) {
    let mut desk = Desk::new(Script::Plain, 64);
    let mut all = start(width, height);
    all.append(&mut input);
    desk.layer.layer.give(kept(all));
    let done = desk.page.run(&mut desk.engine, &mut desk.layer);
    (done, words_of(&desk.page))
}

#[test]
fn the_program_runs_until_its_end() {
    let size = (640, 480);
    let words = |words: &str| (Ok(()), words.to_owned());
    // No more will come.
    assert_eq!(run(vec![pressed(1, A)], size), words("a"));
    // After its end it takes nothing.
    for last in [
        pressed(1, ESCAPE),
        other(What::KeyboardLost),
        other(What::ScreenGone),
    ] {
        let input = vec![last, pressed(2, A)];
        assert_eq!(run(input.clone(), size), words(""));
        // And it is the end, whatever comes after it.
        let mut desk = Desk::new(Script::Plain, 64);
        assert_eq!(desk.turn(input, 3), Next::End);
    }
    // A screen that the page doesn't fit on is an error, and not an end.
    assert_eq!(run(vec![], (640, 200)).0, Err(Refused::NoRoom));
}

/// ADR-0024, its threats: what holds typed words can't be printed for debugging.
#[test]
fn nothing_typed_can_be_printed() {
    let mut desk = Desk::new(Script::Plain, 64);
    desk.turn(vec![pressed(1, A)], 2);
    assert_eq!(format!("{:?}", desk.page), "Page { .. }");
    let memory = Memory {
        field: FieldMemory {
            words: kept(vec![b'a']),
            lines: kept(vec![0_usize; 2]),
        },
        lines: kept(vec![0; 1]),
    };
    assert_eq!(format!("{memory:?}"), "Memory { .. }");
}

/// Every public type of the crate, by its source files. Whoever adds one has to decide what it can
/// tell of what was typed. If it is anything, the test above gets it as well.
#[test]
fn every_public_type_was_judged_by_what_it_tells() {
    let print_their_name_alone = vec!["Memory", "Page"];
    // Whether the program goes on.
    let tell_nothing = vec!["Next"];
    let mut judged = [print_their_name_alone, tell_nothing].concat();
    judged.sort_unstable();
    assert_eq!(public_types(), judged);
}

/// The probe for the no-panic check gets through every entry point of a page, and is not refused.
#[test]
fn the_probe_goes_through_every_entry_point() {
    let memory = Memory {
        field: FieldMemory {
            words: kept(vec![0; 8]),
            lines: kept(vec![0; 9]),
        },
        lines: kept(vec![0; LINES]),
    };
    let (drawn, shown) = (kept(vec![0; 307_200]), kept(vec![0; 307_200]));
    let mut layer = MemoryLayer::new(drawn, shown, (640, 480), &US).unwrap();
    let size = What::Size {
        width: 640,
        height: 480,
        scale: Scale::PLAIN,
    };
    let first = Event {
        time: 0,
        what: size,
    };
    layer.give(kept(vec![other(What::KeyboardGained), pressed(1, A)]));
    let done = no_panic_probe(&first, memory, &mut layer);
    assert_eq!(done, Ok([Next::GoOn; 2]));
}

// 10. Beside the model.

/// Numbers that look random and are the same in every run.
struct Dice(u64);

impl Dice {
    fn below(&mut self, count: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % count as u64) as usize
    }

    fn one_of<T: Copy>(&mut self, things: &[T]) -> T {
        things[self.below(things.len())]
    }
}

/// Somebody who presses keys at random, and often right at one of the two limits.
struct Person {
    time: u64,
    shift: bool,
    /// When each picture was on the screen.
    pictures: Vec<u64>,
}

impl Person {
    /// One key, for the model and for the program.
    fn key(&mut self, dice: &mut Dice) -> (model::Stroke, Input) {
        let recent = &self.pictures[self.pictures.len().saturating_sub(3)..];
        let limits = [299_999, 300_000, 1_999_999, 2_000_000];
        let at_a_limit = dice.one_of(recent) + dice.one_of(&limits);
        let most = dice.one_of(&[100_000, 3_000_000]);
        let later = self.time + dice.below(most) as u64;
        self.time = if dice.below(2) == 0 && at_a_limit >= self.time {
            at_a_limit
        } else {
            later
        };

        let (how, stroke) = dice.one_of(&[
            (How::Pressed, Stroke::Pressed),
            (How::Pressed, Stroke::Pressed),
            (How::Pressed, Stroke::Pressed),
            (How::Pressed, Stroke::Pressed),
            (How::Held, Stroke::Repeated),
            (How::LetGo, Stroke::Released),
        ]);
        let (kind, usage) = dice.one_of(&[
            (model::Key::Letter('a'), A),
            (model::Key::Letter('b'), A + 1),
            (model::Key::Letter('c'), A + 2),
            (model::Key::Enter, ENTER),
            (model::Key::Backspace, BACKSPACE),
            (model::Key::Backspace, BACKSPACE),
            (model::Key::Esc, ESCAPE),
            (model::Key::Esc, ESCAPE),
            (model::Key::Esc, ESCAPE),
            (model::Key::Esc, ESCAPE),
            (model::Key::Shift, SHIFT_KEY),
            (model::Key::NumLock, NUM_LOCK),
            (model::Key::PadFive, PAD_FIVE),
            (model::Key::PadFive, PAD_FIVE),
            (model::Key::PadPlus, PAD_PLUS),
            (model::Key::Arrow, LEFT_ARROW),
        ]);
        match (kind, how) {
            (model::Key::Shift, How::Pressed) => self.shift = true,
            (model::Key::Shift, How::LetGo) => self.shift = false,
            _ => {}
        }
        let kind = match kind {
            model::Key::Letter(letter) if self.shift => {
                model::Key::Letter(letter.to_ascii_uppercase())
            }
            other => other,
        };
        let mut modifiers = if self.shift {
            dice.one_of(&[LEFT_SHIFT, RIGHT_SHIFT])
        } else {
            0
        };
        if kind == model::Key::Esc {
            modifiers |= dice.one_of(&[0, LEFT_CTRL, LEFT_ALT, RIGHT_ALT]);
        }
        let lost = dice.below(8) == 0;
        let input = key(self.time, usage, stroke, modifiers);
        let input = if lost { after_a_loss(input) } else { input };
        let stroke = model::Stroke {
            time: self.time,
            key: kind,
            how,
            lost,
        };
        (stroke, input)
    }
}

/// One run. Gives what the status said after each turn, and how it ended, if it did.
///
/// The page is never told a size, so nothing is laid out for a screen or drawn. The plain engine
/// alone, since the model takes each character for a letter.
fn beside_the_model(number: usize, dice: &mut Dice) -> Vec<&'static str> {
    let room = 1 + dice.below(8);
    let (mut words, mut field_lines) = (vec![0; room], vec![Line::default(); room + 1]);
    let mut lines = vec![Line::default(); LINES];
    let memory = Memory {
        field: FieldMemory {
            words: &mut words,
            lines: &mut field_lines,
        },
        lines: &mut lines,
    };
    let mut page = Page::<Toy>::new(Direction::LeftToRight, memory).unwrap();
    let mut engine = Toy::new(Script::Plain);
    let (drawn, shown) = (kept(vec![0; 1]), kept(vec![0; 1]));
    let mut layer = MemoryLayer::new(drawn, shown, (1, 1), &US).unwrap();
    layer.give(kept(vec![other(What::KeyboardGained)]));
    assert_eq!(page.turn(&mut engine, &mut layer), Ok(Next::GoOn));

    let mut model = Model::new(room);
    model.shown(0);
    let mut person = Person {
        time: 0,
        shift: false,
        pictures: vec![0],
    };
    let mut said = Vec::new();
    for _ in 0..1 + dice.below(12) {
        let keys: Vec<_> = (0..1 + dice.below(4)).map(|_| person.key(dice)).collect();
        layer.give(kept(keys.iter().map(|(_, input)| *input).collect()));
        let clock = person.time + dice.below(60_000) as u64;
        layer.set_clock(clock);
        let next = page.turn(&mut engine, &mut layer).unwrap();
        // The model gets no key after the one that ends the program.
        let over = keys.iter().any(|(stroke, _)| model.key(*stroke));
        assert_eq!(next == Next::End, over, "{number}: {model:?}");
        assert_eq!(words_of(&page), model.words(), "{number}: {model:?}");
        if over {
            let empty = model.words().is_empty();
            said.push(if empty { "ended empty" } else { "ended" });
            break;
        }
        model.shown(clock);
        person.pictures.push(clock);
        assert_eq!(says(&page), model.says(), "{number}: {model:?}");
        said.push(model.says());
    }
    said
}

#[test]
fn ten_thousand_runs_beside_the_model() {
    let mut dice = Dice(444);
    let mut said = BTreeMap::new();
    for number in 0..10_000 {
        for words in beside_the_model(number, &mut dice) {
            *said.entry(words).or_insert(0) += 1;
        }
    }
    // Each of them came often enough to count for something.
    let all = [ASKS, LOST_AND_HERE, LOST, FULL, PAD, NOTHING];
    for words in all.into_iter().chain(["ended", "ended empty"]) {
        let times = said.get(words).copied().unwrap_or(0);
        assert!(times >= 200, "{times} times: {words}");
    }
}
