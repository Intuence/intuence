//! The layer's tests, with a stand-in for the kernel and ordinary memory as the screen.

#[path = "../../typography/src/tests/public_types.rs"]
mod public_types;

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::Barrier;
use std::thread;

use intuence_controls::{Event, Layer, Scale, What};
use intuence_keys::{LEFT_SHIFT, US};
use intuence_rendering::Rect;

use crate::*;
use public_types::public_types;

const A: u16 = 0x04;
const B: u16 = 0x05;
const ESCAPE: u16 = 0x29;
/// What stands in the screen's memory before anything is drawn. No picture here has it.
const GUARD: u32 = 0xDEAD_BEEF;
const EVERYTHING: Rect = Rect::new(0, 0, i32::MAX, i32::MAX);

/// Memory for a test, which lives until its process ends.
fn kept<T: 'static>(things: Vec<T>) -> &'static mut [T] {
    Box::leak(things.into_boxed_slice())
}

// 1. The screen.

/// Five pixels in each of four lines, and three words behind each line that show nothing.
const REPORTED: ReportedScreen = ReportedScreen {
    width: 5,
    height: 4,
    stride: 32,
    length: 128,
    colours: Some(Colours::BlueFirst),
};

/// A picture whose pixels all differ.
fn picture(pixels: u32) -> Vec<u32> {
    (1..=pixels).map(|number| number * 0x0001_0203).collect()
}

#[test]
fn exactly_the_changed_pixels_reach_the_screen() {
    // More memory than the lines need, and a picture that is longer than the screen.
    let longer = ReportedScreen {
        length: 128 + 40,
        ..REPORTED
    };
    let form = Form::of(&longer).unwrap();
    let mut screen = Screen::in_memory(kept(vec![GUARD; 42]));
    let picture = picture(40);
    let ends = [i32::MIN, i32::MAX];
    let sides = || (-3..=8).chain(ends);
    let mut some = 0;
    for x in sides() {
        for y in sides() {
            for w in sides() {
                for h in sides() {
                    screen.write(0, std::iter::repeat_n(GUARD, 42));
                    screen.show(&form, &picture, Rect::new(x, y, w, h));
                    let (left, top) = (i64::from(x), i64::from(y));
                    let (right, bottom) = (left + i64::from(w), top + i64::from(h));
                    let expected: Vec<u32> = (0..42)
                        .map(|word| {
                            let (at_x, at_y) = (word % 8, word / 8);
                            let on_the_screen = at_x < 5 && at_y < 4;
                            let changed =
                                left <= at_x && at_x < right && top <= at_y && at_y < bottom;
                            if on_the_screen && changed {
                                picture[(at_y * 5 + at_x) as usize]
                            } else {
                                GUARD
                            }
                        })
                        .collect();
                    assert_eq!(screen.words(), expected, "{x} {y} {w} {h}");
                    some += usize::from(expected.iter().any(|word| *word != GUARD));
                }
            }
        }
    }
    assert!(some > 1_000, "only {some} of them changed anything");
}

#[test]
fn nothing_is_written_past_the_memory() {
    // The program mapped less than the form says, and somebody else's memory comes right after it.
    let (mapped, others) = kept(vec![GUARD; 40]).split_at_mut(10);
    let form = Form::of(&REPORTED).unwrap();
    let mut screen = Screen::in_memory(mapped);
    screen.show(&form, &picture(20), EVERYTHING);
    assert_eq!(others, [GUARD; 30]);
    let expected = [&picture(5)[..], &[GUARD; 3], &picture(7)[5..]].concat();
    assert_eq!(screen.words(), expected);
    screen.write(usize::MAX, [0, 0].into_iter());
    assert_eq!(screen.words(), expected);
}

#[test]
fn both_orders_of_the_colours() {
    for (colours, expected) in [
        (Colours::BlueFirst, 0x4411_2233),
        (Colours::RedFirst, 0x4433_2211),
    ] {
        let one = ReportedScreen {
            width: 1,
            height: 1,
            stride: 4,
            length: 4,
            colours: Some(colours),
        };
        let mut screen = Screen::in_memory(kept(vec![GUARD]));
        screen.show(&Form::of(&one).unwrap(), &[0x4411_2233], EVERYTHING);
        assert_eq!(screen.words(), [expected], "{colours:?}");
    }
}

#[test]
fn a_screen_that_cannot_be_drawn_on_is_refused() {
    let form = Form::of(&REPORTED).unwrap();
    let found = (form.width(), form.height(), form.bytes(), form.words());
    assert_eq!(found, (5, 4, 128, 32));
    // The kernel maps whole pages, so there can be more memory than lines, and words are whole.
    let longer = ReportedScreen {
        length: 135,
        ..REPORTED
    };
    let form = Form::of(&longer).unwrap();
    assert_eq!((form.bytes(), form.words()), (135, 33));

    let huge = ReportedScreen {
        width: 1,
        stride: 4,
        length: u64::MAX,
        ..REPORTED
    };
    for (why, reported) in [
        (
            "no width",
            ReportedScreen {
                width: 0,
                ..REPORTED
            },
        ),
        (
            "no height",
            ReportedScreen {
                height: 0,
                ..REPORTED
            },
        ),
        (
            "a line that is too short",
            ReportedScreen {
                stride: 16,
                ..REPORTED
            },
        ),
        (
            "a line that isn't whole pixels",
            ReportedScreen {
                stride: 30,
                ..REPORTED
            },
        ),
        (
            "too little memory",
            ReportedScreen {
                length: 127,
                ..REPORTED
            },
        ),
        (
            "an order of colours that nobody knows",
            ReportedScreen {
                colours: None,
                ..REPORTED
            },
        ),
        (
            "lines whose length has more than 32 bits",
            ReportedScreen {
                stride: 1 << 16,
                height: 1 << 16,
                ..REPORTED
            },
        ),
        (
            "a height with more than 31 bits",
            ReportedScreen {
                height: 1 << 31,
                ..huge
            },
        ),
    ] {
        assert!(Form::of(&reported).is_none(), "{why}");
    }
    assert!(Form::of(&huge).is_some());
}

// 2. The kernel's stand-in.

/// How the kernel answers the next wait and the read after it.
#[derive(Clone, Debug)]
enum Answer {
    Keys(Vec<RawKey>),
    Nothing,
    LoanEnded,
    WaitFails,
    ReadFails,
}

/// What the kernel will say, and how often it was asked.
#[derive(Debug, Default)]
struct Desk {
    answers: VecDeque<Answer>,
    /// The clock, in nanoseconds. `None` if reading it fails.
    clock: Option<u64>,
    waits: usize,
    reads: usize,
    clocks: usize,
}

impl Desk {
    fn calls(&self) -> [usize; 3] {
        [self.waits, self.reads, self.clocks]
    }
}

#[derive(Clone, Debug)]
struct StandIn(Rc<RefCell<Desk>>);

impl StandIn {
    fn new(answers: impl IntoIterator<Item = Answer>) -> Self {
        Self(Rc::new(RefCell::new(Desk {
            answers: answers.into_iter().collect(),
            clock: Some(0),
            ..Desk::default()
        })))
    }
}

impl Kernel for StandIn {
    fn wait(&mut self) -> Result<(), CallFailed> {
        let mut desk = self.0.borrow_mut();
        desk.waits += 1;
        match desk.answers.front() {
            None => panic!("the program waits, and nothing will ever come"),
            Some(Answer::WaitFails) => {
                desk.answers.pop_front();
                Err(CallFailed)
            }
            Some(_) => Ok(()),
        }
    }

    fn read(&mut self, keys: &mut [RawKey; KEYS]) -> Result<Read, CallFailed> {
        let mut desk = self.0.borrow_mut();
        desk.reads += 1;
        match desk.answers.pop_front().expect("a read without a wait") {
            Answer::Keys(mut waiting) => {
                let count = waiting.len().min(KEYS);
                for (to, from) in keys.iter_mut().zip(waiting.drain(..count)) {
                    *to = from;
                }
                if !waiting.is_empty() {
                    desk.answers.push_front(Answer::Keys(waiting));
                }
                Ok(Read::Keys(count))
            }
            Answer::Nothing => Ok(Read::Nothing),
            Answer::LoanEnded => Ok(Read::LoanEnded),
            Answer::WaitFails => panic!("a read after a wait that failed"),
            Answer::ReadFails => Err(CallFailed),
        }
    }

    fn clock(&mut self) -> Result<u64, CallFailed> {
        let mut desk = self.0.borrow_mut();
        desk.clocks += 1;
        desk.clock.ok_or(CallFailed)
    }
}

fn key(time: u64, usage: u16, kind: u8) -> RawKey {
    RawKey {
        time,
        page: 0x07,
        usage,
        kind,
        ..RawKey::default()
    }
}

fn pressed(time: u64, usage: u16) -> RawKey {
    key(time, usage, 1)
}

fn lent(kernel: &StandIn) -> LentScreen<'static, StandIn> {
    let form = Form::of(&REPORTED).unwrap();
    let screen = Screen::in_memory(kept(vec![GUARD; form.words()]));
    let kernel = kernel.clone();
    LentScreen::new(kernel, screen, form, Scale::PLAIN, &US, kept(picture(20))).unwrap()
}

/// An event in words, so that two of them can be compared.
fn told(event: &Event) -> String {
    let what = match event.what {
        What::Key { key, keys_lost } => {
            let lost = if keys_lost { ", keys lost before" } else { "" };
            let (stroke, modifiers) = (key.stroke, key.modifiers);
            format!("key {:02x} {stroke:?} {modifiers}{lost}", key.usage)
        }
        What::Words(words) => format!("words {:?}", words.as_str()),
        What::KeyboardGained => "keyboard gained".to_owned(),
        What::KeyboardLost => "keyboard lost".to_owned(),
        What::Size {
            width,
            height,
            scale,
        } => format!("size {width} {height} {scale:?}"),
        other => panic!("{other:?}"),
    };
    format!("{}: {what}", event.time)
}

/// The next `count` events.
fn events(layer: &mut LentLayer<'_, StandIn>, count: usize) -> Vec<String> {
    let next = |_| told(&layer.next().expect("an event"));
    (0..count).map(next).collect()
}

/// Every event until the last, without the first two.
fn all_events(kernel: &StandIn) -> Vec<String> {
    let all = lent(kernel).run(|layer| {
        events(layer, 2);
        std::iter::from_fn(|| layer.next().map(|event| told(&event))).collect()
    });
    all.expect("no call failed")
}

// 3. The keys and the time.

#[test]
fn the_size_and_the_keyboard_come_first() {
    let kernel = StandIn::new([]);
    kernel.0.borrow_mut().clock = Some(7_999);
    let first = lent(&kernel).run(|layer| {
        let first = events(layer, 2);
        assert!(!layer.more());
        first
    });
    let expected = [
        format!("7: size 5 4 {:?}", Scale::PLAIN),
        "7: keyboard gained".to_owned(),
    ];
    assert_eq!(first, Ok(expected.to_vec()));
    assert_eq!(kernel.0.borrow().calls(), [0, 0, 1]);
}

#[test]
fn a_picture_that_is_too_small_is_refused() {
    let form = Form::of(&REPORTED).unwrap();
    for (pixels, fits) in [(19, false), (20, true)] {
        let screen = Screen::in_memory(kept(vec![GUARD; form.words()]));
        let mut picture = picture(pixels);
        let kernel = StandIn::new([]);
        let lent = LentScreen::new(kernel, screen, form, Scale::PLAIN, &US, &mut picture);
        assert_eq!(lent.is_some(), fits);
    }
}

#[test]
fn a_key_has_its_own_time_and_types_its_letter() {
    let capital = RawKey {
        modifiers: LEFT_SHIFT,
        ..pressed(30, A)
    };
    let kernel = StandIn::new([
        Answer::Keys(vec![pressed(10, A), key(20, A, 2), capital, key(40, A, 3)]),
        Answer::LoanEnded,
    ]);
    let expected = [
        "10: key 04 Pressed 0",
        "10: words \"a\"",
        "20: key 04 Released 0",
        "30: key 04 Pressed 2",
        "30: words \"A\"",
        "40: key 04 Repeated 0",
        "40: words \"a\"",
        "0: keyboard lost",
    ];
    assert_eq!(all_events(&kernel), expected);
}

#[test]
fn the_clock_has_the_unit_of_a_keys_time() {
    let kernel = StandIn::new([]);
    let done = lent(&kernel).run(|layer| {
        for (nanoseconds, microseconds) in
            [(0, 0), (999, 0), (1_000, 1), (1_234_567_899, 1_234_567)]
        {
            kernel.0.borrow_mut().clock = Some(nanoseconds);
            assert_eq!(layer.now(), microseconds);
        }
    });
    assert_eq!(done, Ok(()));
}

#[test]
fn a_key_that_was_taken_is_gone_from_the_memory() {
    // Released keys, since each of them is one event.
    let waiting = (1..=64).map(|time| key(time, A, 2)).collect();
    let kernel = StandIn::new([Answer::Keys(waiting)]);
    let done = lent(&kernel).run(|layer| {
        events(layer, 2);
        assert_eq!(layer.keys_in_memory(), 0);
        for taken in 1..=KEYS {
            events(layer, 1);
            assert_eq!(layer.keys_in_memory(), KEYS - taken);
        }
    });
    assert_eq!(done, Ok(()));
}

/// Runs a program that draws once for all the events that come together. Gives how many keys it had
/// before each picture.
fn pictures(kernel: &StandIn) -> Vec<usize> {
    let pictures = lent(kernel).run(|layer| {
        events(layer, 2);
        let (mut pictures, mut keys) = (Vec::new(), 0);
        while let Some(event) = layer.next() {
            keys += usize::from(matches!(event.what, What::Key { .. }));
            if !layer.more() {
                pictures.push(keys);
                keys = 0;
            }
        }
        pictures
    });
    pictures.expect("no call failed")
}

#[test]
fn up_to_sixty_four_keys_give_one_picture() {
    for (keys, expected) in [(1, vec![1]), (64, vec![64]), (65, vec![64, 1])] {
        let waiting = (0..keys).map(|time| pressed(time, A)).collect();
        let kernel = StandIn::new([Answer::Keys(waiting), Answer::LoanEnded]);
        let reads = expected.len() + 1;
        // The last picture is for the loan's end, which has no key.
        let expected = [expected, vec![0]].concat();
        assert_eq!(pictures(&kernel), expected);
        assert_eq!(kernel.0.borrow().calls(), [reads, reads, 2]);
    }
}

#[test]
fn a_wake_that_brings_nothing_waits_again() {
    let kernel = StandIn::new([
        Answer::Nothing,
        Answer::Nothing,
        Answer::Keys(vec![pressed(10, A)]),
        Answer::LoanEnded,
    ]);
    let expected = [
        "10: key 04 Pressed 0",
        "10: words \"a\"",
        "0: keyboard lost",
    ];
    assert_eq!(all_events(&kernel), expected);
    assert_eq!(kernel.0.borrow().calls(), [4, 4, 2]);
}

#[test]
fn a_loss_is_told_with_the_next_key() {
    let lost = |key| RawKey { flags: 1, ..key };
    // Pages other than the keyboard's: this version has no use for their keys.
    let of_another_page = |key| RawKey { page: 0x0C, ..key };
    let kernel = StandIn::new([
        Answer::Keys(vec![
            lost(key(10, A, 2)),
            key(20, A, 2),
            of_another_page(key(30, A, 1)),
            key(40, A, 2),
            lost(of_another_page(key(50, A, 1))),
        ]),
        Answer::Keys(vec![key(60, A, 2), key(70, A, 2)]),
        Answer::LoanEnded,
    ]);
    let expected = [
        "10: key 04 Released 0, keys lost before",
        "20: key 04 Released 0",
        "40: key 04 Released 0",
        "60: key 04 Released 0, keys lost before",
        "70: key 04 Released 0",
        "0: keyboard lost",
    ];
    assert_eq!(all_events(&kernel), expected);
}

#[test]
fn a_key_that_cannot_be_read_counts_as_lost() {
    let good = key(10, A, 1);
    for (why, wrong) in [
        ("no kind", RawKey { kind: 0, ..good }),
        ("a kind that nobody knows", RawKey { kind: 4, ..good }),
        ("a flag that nobody knows", RawKey { flags: 2, ..good }),
        (
            "something in the free byte",
            RawKey {
                reserved: 1,
                ..good
            },
        ),
    ] {
        let kernel = StandIn::new([
            Answer::Keys(vec![wrong, key(20, B, 2), key(30, B, 2)]),
            Answer::LoanEnded,
        ]);
        let expected = [
            "20: key 05 Released 0, keys lost before",
            "30: key 05 Released 0",
            "0: keyboard lost",
        ];
        assert_eq!(all_events(&kernel), expected, "{why}");
    }
}

// 4. The end.

/// Nothing works on `layer` any more, and the kernel isn't asked again.
fn check_that_it_is_over(layer: &mut LentLayer<'_, StandIn>, kernel: &StandIn) {
    let (calls, screen) = (kernel.0.borrow().calls(), layer.on_the_screen());
    let time = layer.now();
    kernel.0.borrow_mut().clock = Some(u64::MAX);
    assert_eq!(layer.now(), time);
    assert!(!layer.more());
    assert!(layer.next().is_none());
    assert!(layer.picture().is_none());
    layer.show(EVERYTHING);
    assert_eq!(layer.on_the_screen(), screen);
    assert_eq!(kernel.0.borrow().calls(), calls);
}

#[test]
fn the_loans_end_is_told_once_and_nothing_is_drawn_after_it() {
    let kernel = StandIn::new([Answer::LoanEnded]);
    kernel.0.borrow_mut().clock = Some(5_000);
    let done = lent(&kernel).run(|layer| {
        events(layer, 2);
        assert_eq!(events(layer, 1), ["5: keyboard lost"]);
        check_that_it_is_over(layer, &kernel);
        layer.on_the_screen()
    });
    assert_eq!(done, Ok(vec![GUARD; 32]));
}

#[test]
fn what_is_drawn_before_the_end_is_on_the_screen() {
    let kernel = StandIn::new([]);
    let shown = lent(&kernel).run(|layer| {
        assert!(layer.picture().is_some());
        layer.show(Rect::new(1, 2, 1, 1));
        layer.on_the_screen()
    });
    let mut expected = vec![GUARD; 32];
    expected[2 * 8 + 1] = picture(20)[2 * 5 + 1];
    assert_eq!(shown, Ok(expected));
}

#[test]
fn the_first_call_that_fails_is_the_end() {
    // The loan's end would come next each time, and it doesn't make the failure undone.
    for (why, answers) in [
        ("a wait", vec![Answer::WaitFails, Answer::LoanEnded]),
        ("a read", vec![Answer::ReadFails, Answer::LoanEnded]),
    ] {
        let kernel = StandIn::new(answers);
        let done = lent(&kernel).run(|layer| {
            events(layer, 2);
            assert!(layer.next().is_none(), "{why}");
            check_that_it_is_over(layer, &kernel);
        });
        assert_eq!(done, Err(CallFailed), "{why}");
    }
}

#[test]
fn a_clock_that_fails_is_the_end_too() {
    // At the start: not even the first two events.
    let kernel = StandIn::new([Answer::LoanEnded]);
    kernel.0.borrow_mut().clock = None;
    let done = lent(&kernel).run(|layer| {
        assert!(layer.next().is_none());
        check_that_it_is_over(layer, &kernel);
    });
    assert_eq!(done, Err(CallFailed));

    // Between the events of a read: none of the others come. The program had an Esc before that,
    // and says that all is well. The failure stays.
    let keys = vec![pressed(10, ESCAPE), pressed(20, A), pressed(30, B)];
    let kernel = StandIn::new([Answer::Keys(keys)]);
    let done = lent(&kernel).run(|layer| {
        events(layer, 4);
        kernel.0.borrow_mut().clock = None;
        layer.now();
        check_that_it_is_over(layer, &kernel);
        "ended by Esc"
    });
    assert_eq!(done, Err(CallFailed));

    // At the loan's end.
    let kernel = StandIn::new([Answer::LoanEnded]);
    let done = lent(&kernel).run(|layer| {
        events(layer, 2);
        kernel.0.borrow_mut().clock = None;
        assert!(layer.next().is_none());
        check_that_it_is_over(layer, &kernel);
    });
    assert_eq!(done, Err(CallFailed));
}

// 5. The memory that is given out once.

#[test]
fn the_memory_is_given_out_once() {
    static ONCE: GivenOnce<[u32; 3]> = GivenOnce::new([1, 2, 3]);
    let given = ONCE.take().unwrap();
    assert_eq!(given, &[1, 2, 3]);
    given[0] = 9;
    assert!(ONCE.take().is_none());
    assert!(ONCE.take().is_none());
    assert_eq!(given, &[9, 2, 3]);
}

/// It asks from many threads at once, and one gets it. This doesn't show that the flag is read and
/// set in one step: in two steps it could still pass by luck. That is for the reader of `take`.
#[test]
fn one_of_many_threads_gets_it() {
    const THREADS: usize = 8;
    for round in 0..500 {
        let once: &'static GivenOnce<usize> = Box::leak(Box::new(GivenOnce::new(round)));
        let start = Barrier::new(THREADS);
        let given: Vec<usize> = thread::scope(|scope| {
            let ask = || {
                start.wait();
                once.take().map(|given| *given)
            };
            let threads: Vec<_> = (0..THREADS).map(|_| scope.spawn(ask)).collect();
            let answers = threads.into_iter().map(|thread| thread.join().unwrap());
            answers.flatten().collect()
        });
        assert_eq!(given, [round]);
    }
}

// 6. The rest.

#[test]
fn nothing_typed_can_be_printed() {
    static ONCE: GivenOnce<u32> = GivenOnce::new(77);
    let kernel = StandIn::new([]);
    let lent = lent(&kernel);
    assert_eq!(format!("{lent:?}"), "LentScreen { .. }");
    let layer = lent.run(|layer| format!("{layer:?}"));
    assert_eq!(layer.unwrap(), "LentLayer { .. }");
    assert_eq!(format!("{:?}", pressed(1, A)), "RawKey { .. }");
    assert_eq!(format!("{ONCE:?}"), "GivenOnce { .. }");
    let screen = Screen::in_memory(kept(vec![1]));
    assert_eq!(format!("{screen:?}"), "Screen { .. }");
    // How many keys came together says something too.
    assert_eq!(format!("{:?}", Read::Keys(3)), "Keys(..)");
}

/// Every public type of the crate, by its source files. Whoever adds one has to decide what it can
/// tell of what was typed. If it is anything, the test above gets it as well.
#[test]
fn every_public_type_was_judged_by_what_it_tells() {
    let print_their_name_alone = vec!["GivenOnce", "LentLayer", "LentScreen", "RawKey", "Screen"];
    let leaves_its_number_out = vec!["Read"];
    // A screen's form, and that a call failed.
    let tell_nothing = vec!["CallFailed", "Colours", "Form", "ReportedScreen"];
    let mut judged = [print_their_name_alone, leaves_its_number_out, tell_nothing].concat();
    judged.sort_unstable();
    assert_eq!(public_types(), judged);
}

/// The probe for the no-panic check gets to its end, and is refused nothing. Whether it uses every
/// entry point is for the check itself: it looks for their names in the compiled code.
#[test]
fn the_probe_gets_to_its_end() {
    let mut picture = picture(20);
    // The size, the keyboard, and the loan's end.
    let events = no_panic_probe(&REPORTED, kept(vec![GUARD; 32]), &mut picture);
    assert_eq!(events, Some(3));
}
