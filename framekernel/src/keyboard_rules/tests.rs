//! Host tests of the rules that the keyboard's boot check goes by (ADR-0013 Amendment 7, N4; TASKS item 429): every
//! combination of what a try showed, and each rule for a key turned round once, with good lists beside it. That the
//! core breaks none of them is shown in `keyboard/tests.rs`, over every short sequence of keys and loans.

use super::*;
use crate::keyboard::Cause;
extern crate std;
use std::string::ToString;
use std::vec::Vec;

const A: u16 = 0x04;
const LEFT_CTRL: u16 = 0xE0;
const LEFT_ALT: u16 = 0xE2;
const RIGHT_CTRL: u16 = 0xE4;
const RIGHT_ALT: u16 = 0xE6;
const KEYPAD_DELETE: u16 = 0x63;
const PROGRAM: u64 = 101;
const OTHER: u64 = 102;
/// When the program's loan ended.
const END: u64 = 1_000;

/// The end of the loan of `holder`, at [`END`].
const fn end_of(holder: u64) -> Option<Over> {
    Some(Over {
        loan: 7,
        holder,
        cause: Cause::KernelTookIt,
        at: END,
    })
}

/// An event's bytes, written here by ADR-0022's I3 and not with the core's own function.
fn key(time: u64, usage: u16, kind: u8, modifiers: u8) -> [u8; EVENT_BYTES] {
    let mut bytes = [0; EVENT_BYTES];
    let (at, rest) = bytes.split_at_mut(8);
    at.copy_from_slice(&time.to_le_bytes());
    let (page, rest) = rest.split_at_mut(2);
    page.copy_from_slice(&7u16.to_le_bytes());
    let (code, rest) = rest.split_at_mut(2);
    code.copy_from_slice(&usage.to_le_bytes());
    rest.copy_from_slice(&[kind, modifiers, 0, 0]);
    bytes
}

fn judged(keys: &[[u8; EVENT_BYTES]]) -> Option<Broken> {
    broken(PROGRAM, keys, end_of(PROGRAM))
}

/// F1 to F4, row by row: a fault fails whatever came with it; without a byte nothing is excused; a case in which a
/// byte came is never a pass; and when the tries are used up it is not checked, and neither passed nor failed.
#[test]
fn a_try_is_judged_by_every_row_of_the_table() {
    for left in 0..=NEW_TRIES {
        let once_more = if left == 0 {
            Judged::NotChecked
        } else {
            Judged::Again
        };
        for (fault, by_a_key, byte_came, want) in [
            (false, false, false, Judged::Passed),
            (false, false, true, once_more),
            (false, true, false, Judged::Failed),
            (false, true, true, once_more),
            (true, false, false, Judged::Failed),
            (true, false, true, Judged::Failed),
            (true, true, false, Judged::Failed),
            (true, true, true, Judged::Failed),
        ] {
            let seen = Seen {
                fault,
                by_a_key,
                byte_came,
            };
            assert_eq!(judge(seen, left), want, "{seen:?}, {left} left");
        }
    }
}

/// A key in every try: four runs of one case, and then it is not checked.
#[test]
fn keys_in_every_try_use_up_three_new_ones() {
    let seen = Seen {
        fault: false,
        by_a_key: true,
        byte_came: true,
    };
    let mut left = NEW_TRIES;
    let mut runs = 1;
    while judge(seen, left) == Judged::Again {
        left -= 1;
        runs += 1;
    }
    assert_eq!((runs, left), (4, 0));
    assert_eq!(judge(seen, left), Judged::NotChecked);
}

/// A failure stands over a case that could not be checked, and that over a pass.
#[test]
fn a_failure_is_never_hidden() {
    use Came::{Failed, NotChecked, Passed};
    assert_eq!((Came::of(true), Came::of(false)), (Passed, Failed));
    assert_eq!(Passed.max(NotChecked), NotChecked);
    assert_eq!(Failed.max(NotChecked), Failed);
    assert_eq!(Passed.max(Failed), Failed);
}

/// What the boot's tally records of the check, for everything that it and the controller's own check can come to
/// (ADR-0013 Amendment 6; TASKS item 430): only a machine that has no controller lacks one.
#[test]
fn nothing_to_test_says_missing_only_where_there_is_no_controller() {
    let empty = |why| Some(Answer::NothingToTest(why));
    for controller in [
        Answer::Passed,
        Answer::Failed,
        Answer::NothingToTest(Why::Missing),
        Answer::NothingToTest(Why::DidNotWork),
    ] {
        assert_eq!(answer(Ok(Came::Passed), controller), Some(Answer::Passed));
        assert_eq!(answer(Ok(Came::Failed), controller), Some(Answer::Failed));
        assert_eq!(answer(Ok(Came::NotChecked), controller), None);
        assert_eq!(
            answer(Err(Nothing::NotWorking), controller),
            empty(Why::DidNotWork)
        );
        let none = controller == Answer::NothingToTest(Why::Missing);
        assert_eq!(
            answer(Err(Nothing::NoController), controller),
            empty(if none { Why::Missing } else { Why::DidNotWork }),
            "{controller:?}"
        );
    }
}

/// What a correct kernel can give a program, also when keys were lost or the loan ended in the middle: no rule is
/// broken.
#[test]
fn a_programs_own_keys_break_no_rule() {
    let mut dropped_before = key(3, A, PRESSED, 0);
    if let Some(flags) = dropped_before.get_mut(14) {
        *flags = 1;
    }
    let good: [(&str, Vec<[u8; EVENT_BYTES]>); 9] = [
        ("no key", std::vec![]),
        (
            "a key pressed, held and released",
            std::vec![
                key(1, A, PRESSED, 0),
                key(2, A, REPEATED, 0),
                key(3, A, REPEATED, 0),
                key(4, A, RELEASED, 0),
            ],
        ),
        (
            "a key dropped before this one",
            std::vec![dropped_before, key(4, A, RELEASED, 0)],
        ),
        (
            "a second press, since the byte of the release was lost",
            std::vec![
                key(1, A, PRESSED, 0),
                key(2, A, PRESSED, 0),
                key(3, A, RELEASED, 0),
            ],
        ),
        (
            "a loan that ends while a key is down",
            std::vec![key(1, LEFT_CTRL, PRESSED, 1), key(2, A, PRESSED, 1)],
        ),
        (
            "a key in the loan's last microsecond",
            std::vec![key(END, A, PRESSED, 0)],
        ),
        (
            "Control, Alt and the keypad's Delete, which is a key like any other",
            std::vec![
                key(1, LEFT_CTRL, PRESSED, 0b1),
                key(2, RIGHT_ALT, PRESSED, 0b0100_0001),
                key(3, KEYPAD_DELETE, PRESSED, 0b0100_0001),
                key(4, KEYPAD_DELETE, REPEATED, 0b0100_0001),
                key(5, KEYPAD_DELETE, RELEASED, 0b0100_0001),
            ],
        ),
        (
            "Delete with a Control, and Delete with an Alt",
            std::vec![
                key(1, RIGHT_CTRL, PRESSED, 0b0001_0000),
                key(2, DELETE, PRESSED, 0b0001_0000),
                key(3, DELETE, RELEASED, 0b0001_0000),
                key(4, RIGHT_CTRL, RELEASED, 0),
                key(5, LEFT_ALT, PRESSED, 0b0100),
                key(6, DELETE, PRESSED, 0b0100),
                key(7, DELETE, RELEASED, 0b0100),
            ],
        ),
        (
            "two keys of one microsecond, and a clock that stands still",
            std::vec![key(5, A, PRESSED, 0), key(5, A, RELEASED, 0)],
        ),
    ];
    for (what, keys) in good {
        assert_eq!(judged(&keys), None, "{what}");
    }
}

/// Each rule turned round once: the shortest list that breaks it.
#[test]
fn each_rule_is_broken_by_the_shortest_list_that_can() {
    let bad: [(&str, Vec<[u8; EVENT_BYTES]>, Broken); 9] = [
        (
            "one microsecond after the end",
            std::vec![key(END + 1, A, PRESSED, 0)],
            Broken::AfterItsEnd,
        ),
        (
            "the second of two keys is late",
            std::vec![key(END, A, PRESSED, 0), key(END + 1, A, RELEASED, 0)],
            Broken::AfterItsEnd,
        ),
        (
            "a release alone, of a key held before the loan",
            std::vec![key(1, A, RELEASED, 0)],
            Broken::NoPress,
        ),
        (
            "a repeat alone, of a key held before the loan",
            std::vec![key(1, A, REPEATED, 0)],
            Broken::NoPress,
        ),
        (
            "a second release",
            std::vec![
                key(1, A, PRESSED, 0),
                key(2, A, RELEASED, 0),
                key(3, A, RELEASED, 0),
            ],
            Broken::NoPress,
        ),
        (
            "a modifier that this program did not hear pressed",
            std::vec![key(1, A, PRESSED, 0b10)],
            Broken::Modifiers,
        ),
        (
            "a modifier missing that it did hear pressed",
            std::vec![key(1, LEFT_CTRL, PRESSED, 0b1), key(2, A, PRESSED, 0)],
            Broken::Modifiers,
        ),
        (
            "a modifier's release that still counts itself",
            std::vec![
                key(1, LEFT_CTRL, PRESSED, 0b1),
                key(2, LEFT_CTRL, RELEASED, 0b1),
            ],
            Broken::Modifiers,
        ),
        (
            "a modifier's press that doesn't count itself",
            std::vec![key(1, LEFT_CTRL, PRESSED, 0)],
            Broken::Modifiers,
        ),
    ];
    for (what, keys, rule) in bad {
        assert_eq!(judged(&keys), Some(rule), "{what}");
    }
}

/// The secure attention key's Delete, by each Control with each Alt and in each of its three kinds, is never a
/// program's.
#[test]
fn no_program_gets_a_delete_with_a_control_and_an_alt() {
    for (control, control_bit) in [(LEFT_CTRL, 0b1), (RIGHT_CTRL, 0b1_0000)] {
        for (alt, alt_bit) in [(LEFT_ALT, 0b100), (RIGHT_ALT, 0b100_0000)] {
            let both = control_bit | alt_bit;
            let held = [
                key(1, control, PRESSED, control_bit),
                key(2, alt, PRESSED, both),
            ];
            for kind in [PRESSED, RELEASED, REPEATED] {
                let mut keys = held.to_vec();
                keys.push(key(3, DELETE, kind, both));
                assert_eq!(judged(&keys), Some(Broken::SecureAttention), "kind {kind}");
            }
        }
    }
}

/// Every field, with every value that I3 doesn't allow in it, alone in a key that is right otherwise.
#[test]
fn every_field_holds_only_what_the_layout_allows() {
    let right = key(1, A, PRESSED, 0);
    assert_eq!(judged(&[right]), None);
    // Which byte, and the values that are right there.
    for (at, allowed) in [
        (8, &[7u8][..]),
        (9, &[0]),
        (12, &[1]),
        (14, &[0, 1]),
        (15, &[0]),
    ] {
        for value in 0..=u8::MAX {
            let mut bytes = right;
            if let Some(byte) = bytes.get_mut(at) {
                *byte = value;
            }
            // The two other kinds are well formed, but this program heard no press.
            let want = if allowed.contains(&value) {
                None
            } else if at == 12 && matches!(value, RELEASED | REPEATED) {
                Some(Broken::NoPress)
            } else {
                Some(Broken::NotWellFormed)
            };
            assert_eq!(judged(&[bytes]), want, "byte {at} is {value}");
        }
    }
    for usage in 0..=u16::MAX {
        // A modifier's own press counts itself, and `A`'s value is not one.
        let modifiers = match usage {
            0xE0..=0xE7 => 1 << (usage - 0xE0),
            _ => 0,
        };
        let want = if (0x04..=0xE7).contains(&usage) {
            None
        } else {
            Some(Broken::NotWellFormed)
        };
        let got = judged(&[key(1, usage, PRESSED, modifiers)]);
        assert_eq!(got, want, "usage {usage:#x}");
    }
}

/// Each of the eight modifier keys has its own bit, and any other byte beside it is wrong.
#[test]
fn a_modifiers_byte_fits_one_set_of_keys_alone() {
    for (n, usage) in (0xE0..=0xE7u16).enumerate() {
        let own = 1u8 << n;
        for byte in 0..=u8::MAX {
            let keys = [
                key(1, usage, PRESSED, own),
                key(2, A, PRESSED, byte),
                key(3, usage, RELEASED, 0),
                key(4, A, RELEASED, 0),
            ];
            let want = (byte != own).then_some(Broken::Modifiers);
            assert_eq!(judged(&keys), want, "{usage:#x} held, {byte:#010b}");
        }
    }
}

/// A program whose loan has no end, or whose end is another program's, fails also if it heard nothing.
#[test]
fn a_loan_without_an_end_fails() {
    for keys in [&[][..], &[key(1, A, PRESSED, 0)]] {
        assert_eq!(broken(PROGRAM, keys, None), Some(Broken::NoEnd));
        assert_eq!(broken(PROGRAM, keys, end_of(OTHER)), Some(Broken::NoEnd));
        assert_eq!(broken(PROGRAM, keys, end_of(PROGRAM)), None);
    }
}

/// The record says which rule was broken, each in words of its own, and nothing of the key.
#[test]
fn the_words_name_the_rule_and_no_key() {
    let every = [
        Broken::NoEnd,
        Broken::NotWellFormed,
        Broken::AfterItsEnd,
        Broken::SecureAttention,
        Broken::NoPress,
        Broken::Modifiers,
    ]
    .map(|rule| rule.to_string());
    for (n, words) in every.iter().enumerate() {
        assert!(!words.contains(|c: char| c.is_ascii_digit()), "{words}");
        assert!(every.iter().skip(n + 1).all(|other| other != words));
    }
}

/// The next try begins a second after the last byte once every key is up, and after three while one counts as down.
#[test]
fn the_check_rests_until_nothing_comes() {
    for (quiet, a_key_is_down, want) in [
        (0, false, false),
        (999_999, false, false),
        (1_000_000, false, true),
        (1_000_000, true, false),
        (2_999_999, true, false),
        (3_000_000, true, true),
    ] {
        assert_eq!(
            at_rest(quiet, a_key_is_down),
            want,
            "{quiet}, {a_key_is_down}"
        );
    }
    // The wait for one lost release is over by the time that the page would ask for the keys to be let go, and the
    // whole wait is longer than that.
    assert_eq!(ASK_SECONDS * 1_000_000, QUIET_WITH_A_KEY_DOWN);
    const { assert!(ASK_SECONDS < REST_SECONDS) };
}
