use super::*;

/// What the US layout never does: a key with two characters, a key that waits, and one layer more.
static MADE_UP: Layout = Layout {
    rows: &[
        Row {
            usage: 0x04,
            letter: true,
            layers: [
                Types::Words("e"),
                Types::Words("E"),
                Types::Words("@"),
                Types::Words("€"),
            ],
        },
        Row {
            usage: 0x05,
            letter: false,
            layers: [Types::Words("xy"), Types::Words("abcdefgh"), WAITS, WAITS],
        },
        Row {
            usage: 0x06,
            letter: false,
            layers: [WAITS; 4],
        },
    ],
    fits: &[
        Fit {
            waiting: '´',
            next: 'e',
            gives: 'é',
        },
        Fit {
            waiting: '´',
            next: 'E',
            gives: 'É',
        },
    ],
};

const WAITS: Types = Types::Waits('´');

/// The made-up layout's keys.
const E: u16 = 0x04;
const TWO: u16 = 0x05;
const ACCENT: u16 = 0x06;

fn press(usage: u16, modifiers: u8) -> Key {
    Key {
        usage,
        stroke: Stroke::Pressed,
        modifiers,
    }
}

fn words(typed: Typed) -> String {
    match typed {
        Typed::Words(words) => words.as_str().to_owned(),
        _ => String::new(),
    }
}

/// What the keys of `usages` type on `keyboard`, one after the other.
fn type_on(keyboard: &mut Keyboard, usages: &[u16], modifiers: u8) -> String {
    usages
        .iter()
        .map(|usage| words(keyboard.key(press(*usage, modifiers))))
        .collect()
}

fn typed(usages: &[u16], modifiers: u8, caps_lock: bool) -> String {
    let mut keyboard = Keyboard::new(&US);
    if caps_lock {
        assert_eq!(keyboard.key(press(CAPS_LOCK, 0)), Typed::Nothing);
    }
    type_on(&mut keyboard, usages, modifiers)
}

#[test]
fn every_letter_in_order() {
    let all: Vec<u16> = (0x04..=0x1D).collect();
    assert_eq!(typed(&all, 0, false), "abcdefghijklmnopqrstuvwxyz");
    assert_eq!(typed(&all, LEFT_SHIFT, false), "ABCDEFGHIJKLMNOPQRSTUVWXYZ");
    assert_eq!(typed(&all, 0, true), "ABCDEFGHIJKLMNOPQRSTUVWXYZ");
    assert_eq!(typed(&all, RIGHT_SHIFT, true), "abcdefghijklmnopqrstuvwxyz");
}

#[test]
fn digits_and_symbols_follow_shift_not_caps_lock() {
    let row: Vec<u16> = (0x1E..=0x27)
        .chain(0x2D..=0x31)
        .chain(0x33..=0x38)
        .collect();
    assert_eq!(typed(&row, 0, false), "1234567890-=[]\\;'`,./");
    assert_eq!(typed(&row, 0, true), "1234567890-=[]\\;'`,./");
    assert_eq!(typed(&row, LEFT_SHIFT, false), "!@#$%^&*()_+{}|:\"~<>?");
    assert_eq!(typed(&row, RIGHT_SHIFT, true), "!@#$%^&*()_+{}|:\"~<>?");
}

#[test]
fn enter_and_space_are_the_same_under_shift() {
    for modifiers in [0, LEFT_SHIFT] {
        assert_eq!(typed(&[0x28, 0x2C], modifiers, false), "\n ");
    }
}

/// The number pad, in the order of its usages: `/ * - + Enter 1 … 9 0 .`
const PAD: core::ops::RangeInclusive<u16> = 0x54..=0x63;

#[test]
fn the_number_pad_types_and_shift_changes_nothing_there() {
    let all: Vec<u16> = PAD.collect();
    for modifiers in [0, LEFT_SHIFT, RIGHT_SHIFT] {
        for caps_lock in [false, true] {
            assert_eq!(typed(&all, modifiers, caps_lock), "/*-+\n1234567890.");
        }
    }
}

#[test]
fn num_lock_turns_the_pads_digits_off_and_on() {
    let all: Vec<u16> = PAD.collect();
    let mut keyboard = Keyboard::new(&US);
    assert_eq!(keyboard.key(press(NUM_LOCK, 0)), Typed::Nothing);
    assert_eq!(type_on(&mut keyboard, &all, 0), "/*-+\n");
    for usage in PAD_DIGITS {
        assert_eq!(keyboard.key(press(usage, LEFT_SHIFT)), Typed::PadIsOff);
        assert_eq!(keyboard.key(press(usage, LEFT_CTRL)), Typed::Nothing);
    }
    // The digits above the letters are other keys.
    assert_eq!(type_on(&mut keyboard, &[0x1E], 0), "1");
    assert_eq!(keyboard.key(press(NUM_LOCK, 0)), Typed::Nothing);
    assert_eq!(type_on(&mut keyboard, &all, 0), "/*-+\n1234567890.");
}

#[test]
fn a_lock_switches_once_for_each_press() {
    for (lock, on, off) in [(CAPS_LOCK, "A", "a"), (NUM_LOCK, "", "1")] {
        let shown = if lock == CAPS_LOCK { 0x04 } else { 0x59 };
        let mut keyboard = Keyboard::new(&US);
        for expected in [on, off, on] {
            for stroke in [Stroke::Pressed, Stroke::Repeated, Stroke::Repeated] {
                let key = Key {
                    stroke,
                    ..press(lock, 0)
                };
                assert_eq!(keyboard.key(key), Typed::Nothing);
                assert_eq!(type_on(&mut keyboard, &[shown], 0), expected);
            }
            let key = Key {
                stroke: Stroke::Released,
                ..press(lock, 0)
            };
            assert_eq!(keyboard.key(key), Typed::Nothing);
            assert_eq!(type_on(&mut keyboard, &[shown], 0), expected);
        }
    }
}

#[test]
fn a_key_types_when_it_is_pressed_and_while_it_is_held() {
    let mut keyboard = Keyboard::new(&US);
    let mut did = |stroke| {
        words(keyboard.key(Key {
            stroke,
            ..press(0x04, 0)
        }))
    };
    assert_eq!(did(Stroke::Pressed), "a");
    assert_eq!(did(Stroke::Repeated), "a");
    assert_eq!(did(Stroke::Released), "");
}

#[test]
fn control_or_alt_types_nothing() {
    for modifiers in [
        LEFT_CTRL,
        RIGHT_CTRL,
        LEFT_ALT,
        RIGHT_ALT,
        LEFT_CTRL | LEFT_SHIFT,
        LEFT_CTRL | RIGHT_ALT,
    ] {
        let mut keyboard = Keyboard::new(&US);
        for usage in 0..=0xFF {
            let typed = keyboard.key(press(usage, modifiers));
            assert!(!matches!(typed, Typed::Words(_)), "{usage:#x}: {typed:?}");
        }
    }
}

#[test]
fn gui_alone_changes_nothing() {
    assert_eq!(typed(&[0x04, 0x1E], LEFT_GUI | RIGHT_GUI, false), "a1");
}

#[test]
fn keys_that_type_nothing() {
    // Escape, Backspace, Tab, the key beside Enter that a US keyboard does not have, Caps Lock, F1
    // to F12, Print Screen to Up, Num Lock, the non-US backslash, Application, and the modifiers.
    let none = [0x29, 0x2A, 0x2B, 0x32, 0x39]
        .into_iter()
        .chain(0x3A..=0x53)
        .chain([0x64, 0x65])
        .chain(0xE0..=0xE7)
        .chain([0x00, 0x01, 0x02, 0x03, 0x66, 0xFFFF]);
    for usage in none {
        for modifiers in [0, LEFT_SHIFT] {
            let mut keyboard = Keyboard::new(&US);
            assert_eq!(
                keyboard.key(press(usage, modifiers)),
                Typed::Nothing,
                "{usage:#x}"
            );
        }
    }
}

/// What a person types counts as words from outside (ADR-0024 T3 (d)). With this layout no hidden
/// character can be among them, whatever keys are held.
#[test]
fn the_us_layout_types_visible_signs_the_space_and_enter() {
    for modifiers in 0..=u8::MAX {
        for locks in [&[][..], &[CAPS_LOCK], &[NUM_LOCK], &[CAPS_LOCK, NUM_LOCK]] {
            for usage in 0..=0xFF {
                let mut keyboard = Keyboard::new(&US);
                type_on(&mut keyboard, locks, 0);
                let typed = type_on(&mut keyboard, &[usage], modifiers);
                let plain = |c: char| matches!(c, ' '..='~' | '\n');
                assert!(typed.chars().all(plain), "{usage:#x}: {typed:?}");
            }
        }
    }
}

#[test]
fn each_key_stands_once_and_types_at_most_eight_characters() {
    for layout in [&US, &MADE_UP] {
        for (at, row) in layout.rows.iter().enumerate() {
            let others = layout.rows.iter().skip(at + 1);
            assert!(
                others.into_iter().all(|other| other.usage != row.usage),
                "{:#x} twice",
                row.usage
            );
            for types in row.layers {
                if let Types::Words(words) = types {
                    let count = words.chars().count();
                    assert!((1..=MOST_CHARACTERS).contains(&count), "{:#x}", row.usage);
                }
            }
        }
    }
}

#[test]
fn a_key_of_several_characters_and_the_layers_of_the_right_alt_key() {
    let mut keyboard = Keyboard::new(&MADE_UP);
    assert_eq!(type_on(&mut keyboard, &[TWO], 0), "xy");
    assert_eq!(type_on(&mut keyboard, &[E], RIGHT_ALT), "@");
    assert_eq!(type_on(&mut keyboard, &[E], RIGHT_ALT | LEFT_SHIFT), "€");
    // The left Alt key is no layer.
    assert_eq!(type_on(&mut keyboard, &[E], LEFT_ALT), "");
    // Caps Lock acts on a key that is marked as a letter, on every layer, and on no other.
    assert_eq!(type_on(&mut keyboard, &[CAPS_LOCK, E, TWO], 0), "Exy");
}

#[test]
fn a_waiting_key_joins_the_letter_that_fits_and_loses_nothing() {
    for (keys, expected) in [
        (&[ACCENT, E][..], "é"),
        (&[ACCENT, CAPS_LOCK, E], "É"),
        // The next key does not fit: both come out.
        (&[ACCENT, TWO], "´xy"),
        // One that waits itself, after one that waits.
        (&[ACCENT, ACCENT], "´´"),
        (&[ACCENT, ACCENT, E], "´´e"),
        // A key that types nothing does not disturb it: a modifier, and F1.
        (&[ACCENT, 0xE1, 0x3A, E], "é"),
        // It is used once.
        (&[ACCENT, E, E], "ée"),
    ] {
        let mut keyboard = Keyboard::new(&MADE_UP);
        assert_eq!(type_on(&mut keyboard, keys, 0), expected, "{keys:x?}");
    }
    // The longest words there are: the accent, and then eight characters.
    let mut keyboard = Keyboard::new(&MADE_UP);
    assert_eq!(type_on(&mut keyboard, &[ACCENT], 0), "");
    assert_eq!(type_on(&mut keyboard, &[TWO], LEFT_SHIFT), "´abcdefgh");
}

/// No layout may hold so much, but if one did, the character without room is left out whole.
#[test]
fn a_character_without_room_is_never_cut() {
    let words = Words::new(Some('a'), &"𝄞".repeat(9));
    assert_eq!(words.as_str(), "a𝄞𝄞𝄞𝄞𝄞𝄞𝄞𝄞");
}

#[test]
fn a_held_waiting_key_waits_once() {
    let mut keyboard = Keyboard::new(&MADE_UP);
    assert_eq!(keyboard.key(press(ACCENT, 0)), Typed::Nothing);
    for _ in 0..3 {
        let held = Key {
            stroke: Stroke::Repeated,
            ..press(ACCENT, 0)
        };
        assert_eq!(keyboard.key(held), Typed::Nothing);
    }
    assert_eq!(type_on(&mut keyboard, &[E], 0), "é");
}

#[test]
fn what_clears_a_waiting_key() {
    // Esc and Backspace take it back, and nobody else may act on them. The next one is free.
    for usage in [ESCAPE, BACKSPACE] {
        let mut keyboard = Keyboard::new(&MADE_UP);
        keyboard.key(press(ACCENT, 0));
        assert_eq!(keyboard.key(press(usage, 0)), Typed::UsedUp);
        assert_eq!(keyboard.key(press(usage, 0)), Typed::Nothing);
        assert_eq!(type_on(&mut keyboard, &[E], 0), "e");
    }
    // Tab and the arrows clear it, and do their own work.
    for usage in ARROWS.chain([TAB]) {
        let mut keyboard = Keyboard::new(&MADE_UP);
        keyboard.key(press(ACCENT, 0));
        assert_eq!(keyboard.key(press(usage, 0)), Typed::Nothing);
        assert_eq!(type_on(&mut keyboard, &[E], 0), "e", "{usage:#x}");
    }
    // So does losing the keyboard.
    let mut keyboard = Keyboard::new(&MADE_UP);
    keyboard.key(press(ACCENT, 0));
    keyboard.forget();
    assert_eq!(type_on(&mut keyboard, &[E], 0), "e");
}

const fn with_words(usage: u16) -> Row {
    Row {
        usage,
        letter: false,
        layers: [Types::Words("x"); 4],
    }
}

/// A layout that has words where it can't have any: for Esc, Backspace, Tab, the arrows and the two
/// locks. The last row is an ordinary key's.
static WORDS_EVERYWHERE: Layout = Layout {
    rows: &[
        with_words(ESCAPE),
        with_words(BACKSPACE),
        with_words(TAB),
        with_words(0x4F),
        with_words(0x50),
        with_words(0x51),
        with_words(0x52),
        with_words(CAPS_LOCK),
        with_words(NUM_LOCK),
        with_words(E),
    ],
    fits: &[],
};

/// What these keys do is the same in every layout (ADR-0024 T7), so no layout can have them type.
#[test]
fn keys_that_act_type_nothing_in_any_layout() {
    let Some((letter, others)) = WORDS_EVERYWHERE.rows.split_last() else {
        panic!("rows");
    };
    for modifiers in [0, LEFT_SHIFT, RIGHT_ALT] {
        let typed = |usage: u16| Keyboard::new(&WORDS_EVERYWHERE).key(press(usage, modifiers));
        for row in others {
            assert_eq!(typed(row.usage), Typed::Nothing, "{:#x}", row.usage);
        }
        assert_eq!(words(typed(letter.usage)), "x");
    }
}

#[test]
fn nothing_typed_can_be_printed() {
    let mut keyboard = Keyboard::new(&MADE_UP);
    let key = press(E, 0);
    let typed = keyboard.key(key);
    assert_eq!(words(typed), "e");
    assert_eq!(format!("{typed:?}"), "Words(Words { .. })");
    assert_eq!(format!("{key:?}"), "Key { .. }");
    keyboard.key(press(ACCENT, 0));
    assert_eq!(format!("{keyboard:?}"), "Keyboard { .. }");
}

#[test]
fn a_kind_that_is_not_known_is_no_stroke() {
    for kind in 0..=u8::MAX {
        let expected = match kind {
            1 => Some(Stroke::Pressed),
            2 => Some(Stroke::Released),
            3 => Some(Stroke::Repeated),
            _ => None,
        };
        assert_eq!(Stroke::from_kind(kind), expected);
    }
}
