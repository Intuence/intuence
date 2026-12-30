//! Host tests of what the alpha's picture came to (ADR-0022 I4, Amendment 2; TASKS item 427): every combination of
//! what can be seen of the program, of the screen's way back and of the secure attention key, against the four rows of
//! the module's table, written down here one by one.

use super::*;
use crate::bootproof::{Answer, Why};
extern crate std;
use std::vec::Vec;

/// All seven ways in which the check "first frame" can end, and in which of them the picture is tried (TASKS item 430):
/// after a pass, and where that check had nothing to test, for either reason. The try then says "not tested".
#[test]
fn the_picture_is_tried_after_a_pass_and_where_there_was_nothing_to_test() {
    let frame = Proof::FirstFrame;
    let answered = |answer: Answer| {
        let mut tally = Tally::new();
        tally.record(frame, answer);
        tally
    };
    let mut unmeasured = Tally::new();
    unmeasured.record_unmeasured(frame);
    let mut unchecked = Tally::new();
    unchecked.record_unchecked(frame);
    for (tally, tried) in [
        (answered(Answer::Passed), true),
        (answered(Answer::NothingToTest(Why::Missing)), true),
        (answered(Answer::NothingToTest(Why::DidNotWork)), true),
        (answered(Answer::Failed), false),
        (unmeasured, false),
        (unchecked, false),
        (Tally::new(), false),
    ] {
        assert_eq!(is_tried(tally), tried, "{tally:?}");
    }
    // No other check decides it.
    let mut others = Tally::new();
    for &proof in Proof::ALL.iter().filter(|&&proof| proof != frame) {
        others.record(proof, true);
    }
    assert!(!is_tried(others));
}

/// Where the screen was mapped, and its pages: 1280 by 800, four bytes each.
const AT: u64 = 0x7000_0000;
const PAGES: u64 = 1000;

/// A page fault on `address`, with `error`.
const fn touched(address: u64, error: u64) -> End {
    End::Faulted {
        vector: PAGE_FAULT,
        error,
        address,
    }
}

/// Every end that differs in anything the judgement asks: the exit codes; a page fault on the first and the last byte
/// of the screen and on the byte before and after it, by a write and by a read, on a page that was missing and on one
/// that was there; the same with another vector; and a program that never ended.
fn ends() -> Vec<End> {
    let mut ends = std::vec![
        End::Exited(DRAWN),
        End::Exited(NOT_MAPPED),
        End::Exited(0),
        End::Other,
    ];
    for address in [0, AT - 1, AT, AT + PAGES * PAGE - 1, AT + PAGES * PAGE] {
        // A write, and a read, by a program (bits 1 and 2 of the error code).
        for error in [0b110, 0b100] {
            for error in [error, error | PRESENT] {
                ends.push(touched(address, error));
                ends.push(End::Faulted {
                    vector: 13,
                    error,
                    address,
                });
            }
        }
    }
    ends
}

/// Every [`Seen`] there is, from [`ends`].
fn every() -> Vec<Seen> {
    let mut came: Vec<Came> = [true, false]
        .map(|by_key| Came::NotLaunched { by_key })
        .to_vec();
    for end in ends() {
        came.push(Came::Silent(end));
        for right in [Some(true), Some(false), None] {
            for stayed in [true, false] {
                came.push(Came::Drew { right, stayed, end });
            }
        }
    }
    let mut every = Vec::new();
    for came in came {
        for (at, pages) in [(0, 0), (AT, PAGES)] {
            for taken in [0, 1, PAGES - 1, PAGES] {
                for refused in [true, false] {
                    for marked in [true, false] {
                        for back in [true, false] {
                            every.push(Seen {
                                came,
                                marked,
                                screen: Screen {
                                    at,
                                    pages,
                                    taken,
                                    refused,
                                },
                                back,
                            });
                        }
                    }
                }
            }
        }
    }
    every
}

/// The module's table, row by row, and what a picture that worked is.
fn by_the_table(seen: &Seen) -> Picture {
    let Seen {
        came,
        marked,
        screen,
        back,
    } = *seen;
    let all_taken = screen.at == AT && screen.pages == PAGES && screen.taken == PAGES;
    let own = |address| (AT..AT + PAGES * PAGE).contains(&address);
    match came {
        _ if !back => Picture::Failed,
        // It stayed, every pixel was right, and it ended as it must: whatever came after that.
        Came::Drew {
            right: Some(true),
            stayed: true,
            end: End::Exited(DRAWN),
        } => Picture::Worked,
        // During the hand-over.
        Came::NotLaunched { by_key: true } => Picture::TakenBack,
        // Before the program mapped the screen.
        Came::Silent(End::Exited(NOT_MAPPED)) if marked && screen.refused => Picture::TakenBack,
        // While it drew.
        Came::Silent(End::Faulted {
            vector: 14,
            error: 0b110 | 0b100,
            address,
        }) if marked && own(address) && all_taken => Picture::TakenBack,
        // After it had drawn.
        Came::Drew {
            right: Some(true) | None,
            end: End::Exited(DRAWN),
            ..
        } if marked => Picture::TakenBack,
        _ => Picture::Failed,
    }
}

/// The judgement is the table's in every combination, and each of the three answers is reached.
#[test]
fn every_combination_is_judged_as_the_table_says() {
    let every = every();
    let mut each = [0_usize; 3];
    for seen in &every {
        let (is, want) = (judge(seen), by_the_table(seen));
        assert_eq!(is, want, "{seen:?}");
        let at = match is {
            Picture::Worked => 0,
            Picture::TakenBack => 1,
            Picture::Failed => 2,
            other => panic!("{other:?} is not for a program that was started"),
        };
        *each.get_mut(at).expect("one of three") += 1;
    }
    assert!(each.iter().all(|&count| count > 0), "{each:?}");
    assert_eq!(each.iter().sum::<usize>(), every.len());
}

/// Without the key nothing is "taken back", and no answer but the lender's own stands for the key.
#[test]
fn without_the_key_nothing_is_taken_back() {
    for seen in every() {
        if !seen.marked && seen.came != (Came::NotLaunched { by_key: true }) {
            let is = judge(&seen);
            assert_ne!(is, Picture::TakenBack, "without the key: {seen:?}");
        }
    }
}

/// A key that came does not hide a fault: each part that a row asks for beside the key, taken away alone, makes
/// the picture one that failed.
#[test]
fn the_key_hides_no_fault() {
    let screen = Screen {
        at: AT,
        pages: PAGES,
        taken: PAGES,
        refused: false,
    };
    let drawing = Seen {
        came: Came::Silent(touched(AT + 5 * PAGE, 0b110)),
        marked: true,
        screen,
        back: true,
    };
    let before = Seen {
        came: Came::Silent(End::Exited(NOT_MAPPED)),
        screen: Screen {
            refused: true,
            ..Screen::default()
        },
        ..drawing
    };
    let drew = |right, end| Seen {
        came: Came::Drew {
            right,
            stayed: false,
            end,
        },
        ..drawing
    };
    let after = drew(None, End::Exited(DRAWN));
    for seen in [drawing, before, after] {
        assert_eq!(judge(&seen), Picture::TakenBack, "{seen:?}");
        for (what, without) in [
            (
                "the key",
                Seen {
                    marked: false,
                    ..seen
                },
            ),
            (
                "the screen's way back",
                Seen {
                    back: false,
                    ..seen
                },
            ),
        ] {
            assert_eq!(judge(&without), Picture::Failed, "without {what}: {seen:?}");
        }
    }
    let with = |came, screen| Seen {
        came,
        screen,
        ..drawing
    };
    let silent = |end, screen| with(Came::Silent(end), screen);
    for (what, seen) in [
        (
            "a page of its own that it unmapped",
            silent(
                touched(AT, 0b110),
                Screen {
                    taken: PAGES - 1,
                    ..screen
                },
            ),
        ),
        ("a page that was there", silent(touched(AT, 0b111), screen)),
        (
            "a page beside its screen",
            silent(touched(AT + PAGES * PAGE, 0b110), screen),
        ),
        (
            "a mapping that failed for another reason",
            silent(End::Exited(NOT_MAPPED), Screen::default()),
        ),
        (
            "another call that failed",
            silent(End::Exited(NOT_MAPPED - 1), before.screen),
        ),
        ("no end", silent(End::Other, screen)),
        ("a wrong pixel", drew(Some(false), End::Exited(DRAWN))),
        ("another end once it had drawn", drew(None, End::Exited(0))),
        (
            "a step of the hand-over that failed by itself",
            with(Came::NotLaunched { by_key: false }, screen),
        ),
    ] {
        assert_eq!(judge(&seen), Picture::Failed, "{what}: {seen:?}");
    }
}
