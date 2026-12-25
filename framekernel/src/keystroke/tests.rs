//! The keyboard interrupt step's host tests (ADR-0022; TASKS item 289, K3): T1, from the bytes a
//! keyboard sends in set 1, and the secure attention key after a lost byte (TASKS item 313).

use super::*;
extern crate std;
use crate::keyboard::{CAPACITY, Event, Kind, Loan, Read};
use std::vec::Vec;

type Kernel = Keyboard<CAPACITY>;

const LEFT_CTRL: [u8; 1] = [0x1D];
const LEFT_ALT: [u8; 1] = [0x38];
const RIGHT_CTRL: [u8; 2] = [0xE0, 0x1D];
const RIGHT_CTRL_UP: [u8; 2] = [0xE0, 0x9D];
const RIGHT_ALT: [u8; 2] = [0xE0, 0x38];
const GREY_DELETE: [u8; 2] = [0xE0, 0x53];
const GREY_DELETE_UP: [u8; 2] = [0xE0, 0xD3];
const A: [u8; 1] = [0x1E];
const A_UP: [u8; 1] = [0x9E];
/// Pause's six bytes, which a keyboard sends together when the key goes down.
const PAUSE: [u8; 6] = [0xE1, 0x1D, 0x45, 0xE1, 0x9D, 0xC5];
/// The processes that are lent the keyboard.
const P1: u64 = 7;
const P2: u64 = 8;

/// Feeds every byte; what the core did with the last key completed.
fn bytes(d: &mut Decoder, k: &mut Kernel, all: &[&[u8]]) -> Option<Write> {
    let mut last = None;
    for byte in all.iter().flat_map(|b| b.iter()) {
        if let Some(write) = write_byte(d, k, *byte, 0) {
            last = Some(write);
        }
    }
    last
}

/// The kinds of the events queued for `loan`, oldest first, each with its key's usage.
fn kinds(k: &mut Kernel, loan: Loan) -> Vec<(u16, Kind)> {
    let mut out = [Event {
        time: 0,
        usage: 0,
        kind: Kind::Released,
        modifiers: 0,
        dropped_before: false,
    }; CAPACITY];
    match k.read(loan.number, &mut out) {
        Read::Events(n) => out.iter().take(n).map(|e| (e.usage, e.kind)).collect(),
        Read::ShouldWait => Vec::new(),
        Read::LoanEnded => panic!("the loan has ended"),
    }
}

/// The break of a key whose make is `make`: every byte but a prefix with bit 7 set.
fn break_of(make: &[u8]) -> Vec<u8> {
    make.iter()
        .map(|&b| if PREFIXES.contains(&b) { b } else { b | 0x80 })
        .collect()
}

/// `all` without its byte number `lost`.
fn without(all: &[u8], lost: usize) -> Vec<u8> {
    all.iter()
        .enumerate()
        .filter(|&(at, _)| at != lost)
        .map(|(_, &b)| b)
        .collect()
}

/// The six orders of three keys.
fn orders([a, b, c]: [&[u8]; 3]) -> [[&[u8]; 3]; 6] {
    [
        [a, b, c],
        [a, c, b],
        [b, a, c],
        [b, c, a],
        [c, a, b],
        [c, b, a],
    ]
}

/// One way to press and release the secure attention key's three keys.
struct Chord {
    presses: Vec<u8>,
    releases: Vec<u8>,
    /// Control and Alt are both held when Delete goes down. If not, they are when it comes up.
    at_press: bool,
}

/// The secure attention key in every way that a person can make it: each Control with each Alt, and
/// each order of the presses and of the releases in which both are held when Delete goes down or
/// when it comes up.
fn chords() -> Vec<Chord> {
    let mut all = Vec::new();
    for control in [&LEFT_CTRL[..], &RIGHT_CTRL[..]] {
        for alt in [&LEFT_ALT[..], &RIGHT_ALT[..]] {
            let keys = [control, alt, &GREY_DELETE[..]];
            for pressed in orders(keys) {
                for released in orders(keys) {
                    let at_press = pressed.last() == keys.last();
                    if at_press || released.first() == keys.last() {
                        all.push(Chord {
                            presses: pressed.concat(),
                            releases: released.iter().flat_map(|key| break_of(key)).collect(),
                            at_press,
                        });
                    }
                }
            }
        }
    }
    // For each Control and Alt: Delete goes down last in two orders of six, with any order of the
    // releases, and in the other four it has to come up first, which it does in two of six.
    assert_eq!(all.len(), 4 * (2 * 6 + 4 * 2));
    all
}

/// Every key's make code of one byte, or of `E0` and one, as the decoder knows them. Its own tests
/// hold that list against one that is written a second time.
fn makes() -> Vec<Vec<u8>> {
    let mut all = Vec::new();
    for code in 0u8..0x80 {
        for make in [&[code][..], &[0xE0, code][..]] {
            let mut d = Decoder::new();
            if make.iter().filter_map(|&b| d.feed(b)).count() == 1 {
                all.push(make.to_vec());
            }
        }
    }
    assert_eq!(all.len(), 106, "every key but Pause as `E1` begins it");
    all
}

/// For each byte of `key` that is lost, and for every way to make the secure attention key after
/// it: the loan outlives the key, and the secure attention key ends it.
fn the_chord_ends_the_loan_after(key: &[u8]) {
    let chords = chords();
    for lost in 0..key.len() {
        for chord in &chords {
            let (mut d, mut k) = (Decoder::new(), Kernel::new());
            let loan = k.begin_loan(P1, false).expect("the lend");
            bytes(&mut d, &mut k, &[&without(key, lost)]);
            assert_eq!(k.present(), Some(loan), "{key:02x?} alone, byte {lost}");
            bytes(&mut d, &mut k, &[&chord.presses, &chord.releases]);
            assert_eq!(
                (k.present(), k.mark()),
                (None, Some(P1)),
                "byte {lost} of {key:02x?} lost, then {:02x?} and {:02x?}: the loan goes on",
                chord.presses,
                chord.releases
            );
        }
    }
}

/// Amendment 2 (TASKS item 313): one byte is lost from any key's press or release, and the next
/// Control, Alt and Delete end the loan.
#[test]
fn after_any_one_lost_byte_the_chord_ends_the_loan() {
    for make in makes() {
        the_chord_ends_the_loan_after(&[make.clone(), break_of(&make)].concat());
    }
}

/// The same for Pause, whose release sends nothing of its own.
#[test]
fn after_a_lost_byte_of_pause_the_chord_ends_the_loan() {
    the_chord_ends_the_loan_after(&PAUSE);
}

/// A byte of the chord's own is lost. The keys may not be seen then, and the next time that a
/// person presses them they end the loan.
#[test]
fn if_the_chord_loses_a_byte_the_next_one_ends_the_loan() {
    let mut unseen = 0;
    for chord in chords() {
        let once = [&chord.presses[..], &chord.releases[..]].concat();
        for lost in 0..once.len() {
            let (mut d, mut k) = (Decoder::new(), Kernel::new());
            k.begin_loan(P1, false).expect("the lend");
            bytes(&mut d, &mut k, &[&without(&once, lost)]);
            if k.present().is_some() {
                unseen += 1;
                bytes(&mut d, &mut k, &[&once]);
            }
            assert_eq!(
                (k.present(), k.mark()),
                (None, Some(P1)),
                "byte {lost} of {once:02x?} lost, then all of it: the loan goes on"
            );
        }
    }
    assert!(unseen > 0, "no lost byte hid the keys");
}

/// The chord ends a loan, and a byte of its releases is lost. Another process is lent the keyboard,
/// and the chord ends that loan too, whatever the core still takes for held.
#[test]
fn after_a_lost_byte_of_its_releases_the_chord_ends_the_next_loan() {
    for chord in chords().iter().filter(|chord| chord.at_press) {
        for lost in 0..chord.releases.len() {
            let (mut d, mut k) = (Decoder::new(), Kernel::new());
            k.begin_loan(P1, false).expect("the lend");
            bytes(&mut d, &mut k, &[&chord.presses]);
            assert_eq!((k.present(), k.mark()), (None, Some(P1)));
            bytes(&mut d, &mut k, &[&without(&chord.releases, lost)]);
            // The keyboard's thread, and then the next holder.
            assert_eq!(k.take_notice(), Some(Some(P1)));
            assert!(k.move_mark(P1, || ()));
            k.begin_loan(P2, false).expect("the next lend");
            bytes(&mut d, &mut k, &[&chord.presses, &chord.releases]);
            assert_eq!(
                (k.present(), k.mark()),
                (None, Some(P2)),
                "{:02x?} released without byte {lost}: the next loan goes on",
                chord.releases
            );
        }
    }
}

/// Right Control's break loses its last byte, and the next key's prefix arrives inside it. The keys
/// down are forgotten, so a key that was down is pressed again and not repeated. The chord's filter
/// forgets nothing: Right Control still counts there, and Delete with Alt alone ends the loan
/// (KB13: accepted by name).
#[test]
fn a_break_lost_inside_a_sequence_forgets_the_keys_down_and_not_the_chords() {
    let (mut d, mut k) = (Decoder::new(), Kernel::new());
    let loan = k.begin_loan(P1, false).expect("the lend");
    bytes(&mut d, &mut k, &[&A, &A, &RIGHT_CTRL]);
    // The break without its last byte, then a whole key, then A again without a break.
    bytes(&mut d, &mut k, &[&[0xE0], &RIGHT_ALT, &A]);
    assert_eq!(
        kinds(&mut k, loan),
        [
            (0x04, Kind::Pressed),
            (0x04, Kind::Repeated),
            (0xE4, Kind::Pressed),
            (0xE6, Kind::Pressed),
            (0x04, Kind::Pressed)
        ],
        "after the loss the held A is a press again"
    );
    assert_eq!(
        bytes(&mut d, &mut k, &[&GREY_DELETE]),
        Some(Write::Chord(Some(loan)))
    );
    assert_eq!(
        bytes(&mut d, &mut k, &[&GREY_DELETE_UP]),
        Some(Write::ChordKey)
    );
}

/// The bytes some keyboards send around the grey keys under Num Lock name no key and are not a
/// loss: Control, Alt and the grey Delete still make the chord.
#[test]
fn the_grey_keys_extra_bytes_do_not_clear() {
    let (mut d, mut k) = (Decoder::new(), Kernel::new());
    let loan = k.begin_loan(7, false).expect("the lend");
    bytes(&mut d, &mut k, &[&LEFT_CTRL, &LEFT_ALT]);
    assert_eq!(
        bytes(&mut d, &mut k, &[&[0xE0, 0x2A], &GREY_DELETE]),
        Some(Write::Chord(Some(loan)))
    );
}

/// A prefix inside Pause's sequence is a loss too. Whole sequences are none, and neither is another
/// byte that breaks Pause off: the byte that is missing there is Pause's own.
#[test]
fn only_a_prefix_inside_a_key_clears() {
    let whole = [&RIGHT_CTRL[..], &RIGHT_CTRL_UP[..], &PAUSE[..]].concat();
    let broken_by_a_key = [&without(&PAUSE, 5)[..], &LEFT_CTRL[..]].concat();
    let broken_by_a_prefix = [&PAUSE[..2], &RIGHT_CTRL[..]].concat();
    for (between, kind) in [
        (whole, Kind::Repeated),
        (broken_by_a_key, Kind::Repeated),
        (broken_by_a_prefix, Kind::Pressed),
    ] {
        let (mut d, mut k) = (Decoder::new(), Kernel::new());
        let loan = k.begin_loan(P1, false).expect("the lend");
        bytes(&mut d, &mut k, &[&A, &between, &A]);
        let found = kinds(&mut k, loan);
        assert_eq!(found.last(), Some(&(0x04, kind)), "{between:02x?}");
        // Whatever was forgotten, the chord ends the loan.
        bytes(&mut d, &mut k, &[&LEFT_CTRL, &LEFT_ALT, &A_UP]);
        assert_eq!(
            bytes(&mut d, &mut k, &[&GREY_DELETE]),
            Some(Write::Chord(Some(loan))),
            "{between:02x?}"
        );
    }
}

/// A prefix completes nothing; a byte that names no key reaches the core not at all.
#[test]
fn a_prefix_and_an_unknown_byte_give_nothing() {
    let (mut d, mut k) = (Decoder::new(), Kernel::new());
    let _ = k.begin_loan(7, false).expect("the lend");
    assert_eq!(write_byte(&mut d, &mut k, 0xE0, 0), None);
    assert_eq!(write_byte(&mut d, &mut k, 0x2A, 0), None);
    assert_eq!(k.queued(), 0);
    assert_eq!(d.unknown(), 1);
}
