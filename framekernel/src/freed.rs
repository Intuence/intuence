//! Whether all that the typing program had is free again once it has ended (ADR-0021 Amendment 2, P5's note of
//! 2026-12-31; TASKS item 444): the counts and the judgement, as plain data tested on the host.
//!
//! **Two differences in place of one.** Today's proofs count before and after what they do. The typing program is made
//! ready before the result and runs after it, and the rest of the start lies in between: the result, the picture, the
//! pages. So the kernel counts twice around the preparation, which gives what the ready program holds. Then it counts
//! right before the loans, and once more after the end. The machine has to hold less by exactly as much ([`Held`]).
//!
//! **The first of the last two counts comes before the loans,** since a loan has objects of its own. Counted after
//! them, they would be in the second difference and not in the first.
//!
//! **What was typed doesn't change the counts.** Nothing that is typed takes memory from the kernel that outlives the
//! program. Which pages of its file are entered does depend on the letters, but that takes none.
//!
//! **Three answers** ([`Memory`]). "Not in time" is only for what more time could still settle. Everything else that is
//! wrong is "not accounted for", also where both are true: otherwise a fault of the kernel's own would read as a slow
//! computer.
#![forbid(unsafe_code)]

use core::fmt;

use crate::alpha_page::Memory;
use crate::heap::HeapStats;
use crate::lending::State;
use crate::settled::Unsettled;

/// What the whole machine holds at one moment, in the four counts that decide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counts {
    /// The heap's bytes in use.
    heap: u64,
    /// The free frames, with the frames that the heap has for its small blocks.
    frames: u64,
    /// The kernel stacks held.
    stacks: u64,
    /// What the root has left to pay for processes.
    money: u64,
}

impl Counts {
    /// The counts from what the heap says, how many frames are free, how many kernel stacks are held and what the root
    /// has left.
    ///
    /// **Why the heap's slabs count as free frames here:** the heap takes a frame for small blocks of one size, and
    /// gives it back when the last of them is free. If the kernel keeps one small block in a frame that the ready
    /// program opened, that frame stays, although all of the program's blocks are gone. The sum of the two doesn't
    /// depend on how the blocks lie, and the heap's bytes are compared by themselves.
    #[must_use]
    pub const fn new(heap: &HeapStats, free_frames: u64, stacks: usize, money: u64) -> Self {
        Self {
            heap: heap.bytes_in_use,
            frames: free_frames.wrapping_add(heap.slabs),
            stacks: stacks as u64,
            money,
        }
    }

    /// How much more the machine holds now than it did at `before`.
    #[must_use]
    pub const fn more_than(self, before: Self) -> Held {
        Held {
            heap: self.heap.wrapping_sub(before.heap),
            frames: before.frames.wrapping_sub(self.frames),
            stacks: self.stacks.wrapping_sub(before.stacks),
            money: before.money.wrapping_sub(self.money),
        }
    }
}

/// How much more the machine holds at one moment than at another, by each count. Two of them are the same only if each
/// count is. A count that went down wraps, which keeps that true and can't stop the kernel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Held {
    heap: u64,
    frames: u64,
    stacks: u64,
    money: u64,
}

/// For the kernel's line on a program that lies ready, before anybody can have typed. Once the program has run, in the
/// package's kernel no line has a number ([`Memory`]). The figures depend on the kernel and on the places that it draws,
/// too, so no test asks for the same ones in every start. A count that went down is shown as below zero.
impl fmt::Display for Held {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            heap,
            frames,
            stacks,
            money,
        } = self;
        write!(
            f,
            "{} bytes of the heap, {} frames, {} kernel stacks and {} bytes that pay for processes",
            heap.cast_signed(),
            frames.cast_signed(),
            stacks.cast_signed(),
            money.cast_signed()
        )
    }
}

/// Where the screen is after the program's end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    /// The console has it.
    Back,
    /// It is on its way: a processor has not answered yet. The loan holds the program's address space until then.
    OnItsWay,
    /// Nobody will have it in this boot.
    Never,
}

impl Screen {
    /// Where the screen is once the program has ended, by who has it (`state`) and by whether its way back still goes on
    /// (`returning`). The caller asks for the way back first: the console has the screen before that counts as over.
    ///
    /// **`Lent` and `Returning` count as on their way, also where no way back goes on.** Whoever ends the loan does it in
    /// one section: the loan is closed, the state changes, and only then the way back begins. If a host stops that
    /// processor in between, more time settles it.
    ///
    /// **Accepted by name** (the Chief Security Architect, 2026-12-31): if the kernel ever left the screen in one of those
    /// two for good, each start would say "not in time". The start file asks for a report the second time.
    #[must_use]
    pub const fn of(state: State, returning: bool) -> Self {
        match state {
            State::Console => Self::Back,
            State::Lent | State::Returning => Self::OnItsWay,
            State::Stranded if returning => Self::OnItsWay,
            State::Stranded | State::Clearing | State::Kept | State::Seized | State::Withdrawn => {
                Self::Never
            }
        }
    }
}

/// What the kernel found when it looked whether the program's memory is free again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seen {
    /// Whether the machine was settled before the count that comes before the loans.
    pub before: Result<(), Unsettled>,
    /// Whether it was settled before the count after the end.
    pub after: Result<(), Unsettled>,
    /// The keyboard's thread has given its object back. It does so in a round of its own, which no settle waits for.
    pub keyboard_is_back: bool,
    /// Where the screen is, for which no settle waits either.
    pub screen: Screen,
    /// What the ready program held: the machine with it, against the machine before its preparation.
    pub held: Held,
    /// What came free: the machine right before the loans, against the machine after the end.
    pub freed: Held,
}

/// What the line on the program's memory says.
#[must_use]
pub fn judge(seen: &Seen) -> Memory {
    let settles = [seen.before, seen.after];
    let unsettled = || settles.iter().filter_map(|settle| settle.err());
    if seen.screen == Screen::Never || unsettled().any(|left| left.is_beyond_waiting()) {
        return Memory::NotAccountedFor;
    }
    if unsettled().next().is_some() || !seen.keyboard_is_back || seen.screen == Screen::OnItsWay {
        return Memory::NotInTime;
    }
    if seen.freed == seen.held {
        Memory::Free
    } else {
        Memory::NotAccountedFor
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a machine holds before the program is made ready.
    const HEAP: HeapStats = HeapStats {
        bytes_in_use: 54_304,
        slabs: 40,
        large_pages: 3,
    };
    const BEFORE: Counts = Counts::new(&HEAP, 128_035, 3, 400_000_000);

    /// With the program ready, which has opened five slabs.
    const READY: Counts = Counts::new(
        &HeapStats {
            bytes_in_use: 54_304 + 9_024,
            slabs: 45,
            large_pages: 3,
        },
        128_035 - 1_300,
        4,
        400_000_000 - 5_700_000,
    );

    /// Everything as it has to be. The two last counts are the same machine later in the start, which holds something
    /// more by then: the difference decides, and not the counts.
    fn good() -> Seen {
        let held = READY.more_than(BEFORE);
        let later = |of: Counts| Counts {
            heap: of.heap + 640,
            frames: of.frames - 2,
            ..of
        };
        Seen {
            before: Ok(()),
            after: Ok(()),
            keyboard_is_back: true,
            screen: Screen::Back,
            held,
            freed: later(READY).more_than(later(BEFORE)),
        }
    }

    /// One of the things that a settle can leave, at a time.
    fn left() -> [(Unsettled, bool); 7] {
        let none = Unsettled::default();
        [
            (Unsettled { ending: 1, ..none }, false),
            (Unsettled { zombies: 1, ..none }, false),
            (Unsettled { retired: 1, ..none }, false),
            (Unsettled { closed: 1, ..none }, false),
            (Unsettled { lost: 1, ..none }, true),
            (
                Unsettled {
                    followed: 1,
                    ..none
                },
                true,
            ),
            (Unsettled { records: 1, ..none }, true),
        ]
    }

    /// The line on a ready program has each count once, and one that went down is below zero there.
    #[test]
    fn what_a_ready_program_holds_is_told_count_by_count() {
        assert_eq!(
            std::format!("{}", READY.more_than(BEFORE)),
            "9024 bytes of the heap, 1295 frames, 1 kernel stacks and 5700000 bytes that pay for processes"
        );
        assert_eq!(
            std::format!("{}", BEFORE.more_than(READY)),
            "-9024 bytes of the heap, -1295 frames, -1 kernel stacks and -5700000 bytes that pay for processes"
        );
    }

    /// The one good answer comes, and without it every start would say that something is wrong.
    #[test]
    fn all_is_free_if_everything_is_settled_and_as_much_came_free_as_was_held() {
        assert_eq!(judge(&good()), Memory::Free);
        assert_ne!(good().held, BEFORE.more_than(BEFORE), "it holds something");
    }

    /// Each count decides alone, one too few and one too many.
    #[test]
    fn one_count_that_differs_is_enough() {
        let good = good();
        for off in [1, u64::MAX] {
            let held = good.held;
            for freed in [
                Held {
                    heap: held.heap.wrapping_add(off),
                    ..held
                },
                Held {
                    frames: held.frames.wrapping_add(off),
                    ..held
                },
                Held {
                    stacks: held.stacks.wrapping_add(off),
                    ..held
                },
                Held {
                    money: held.money.wrapping_add(off),
                    ..held
                },
            ] {
                assert_eq!(
                    judge(&Seen { freed, ..good }),
                    Memory::NotAccountedFor,
                    "{freed:?}"
                );
            }
        }
    }

    /// Each count is taken the right way round: a program that holds something makes all four differences grow.
    #[test]
    fn a_program_that_holds_something_shows_in_every_count() {
        assert_eq!(
            READY.more_than(BEFORE),
            Held {
                heap: 9_024,
                frames: 1_295,
                stacks: 1,
                money: 5_700_000,
            }
        );
    }

    /// What more time could settle is said to be late, whichever of the two settles left it, and also where the counts
    /// differ by it. What no time settles is a fault.
    #[test]
    fn only_what_time_could_settle_is_late() {
        let good = good();
        let differs = BEFORE.more_than(BEFORE);
        for (left, beyond) in left() {
            let answer = if beyond {
                Memory::NotAccountedFor
            } else {
                Memory::NotInTime
            };
            for freed in [good.freed, differs] {
                for seen in [
                    Seen {
                        before: Err(left),
                        freed,
                        ..good
                    },
                    Seen {
                        after: Err(left),
                        freed,
                        ..good
                    },
                ] {
                    assert_eq!(judge(&seen), answer, "{left:?}");
                }
            }
        }
    }

    /// The two that no settle waits for: without a look of their own, a slow computer would read as a fault, since the
    /// counts differ by what they hold.
    /// All eight states, each without a way back and with one. While somebody ends the loan the state is still `Lent` for a
    /// moment. And a processor that hasn't answered keeps the screen away for good only if no way back goes on.
    #[test]
    fn where_the_screen_is_follows_from_who_has_it_and_from_its_way_back() {
        use Screen::{Back, Never, OnItsWay};
        for (state, without, with) in [
            (State::Console, Back, Back),
            (State::Lent, OnItsWay, OnItsWay),
            (State::Returning, OnItsWay, OnItsWay),
            (State::Stranded, Never, OnItsWay),
            (State::Clearing, Never, Never),
            (State::Kept, Never, Never),
            (State::Seized, Never, Never),
            (State::Withdrawn, Never, Never),
        ] {
            for (returning, meant) in [(false, without), (true, with)] {
                assert_eq!(
                    Screen::of(state, returning),
                    meant,
                    "{state:?}, its way back goes on: {returning}"
                );
            }
        }
    }

    #[test]
    fn the_keyboard_and_the_screen_on_their_way_are_late() {
        let good = good();
        for freed in [good.freed, BEFORE.more_than(BEFORE)] {
            for seen in [
                Seen {
                    keyboard_is_back: false,
                    freed,
                    ..good
                },
                Seen {
                    screen: Screen::OnItsWay,
                    freed,
                    ..good
                },
            ] {
                assert_eq!(judge(&seen), Memory::NotInTime, "{seen:?}");
            }
        }
        assert_eq!(
            judge(&Seen {
                screen: Screen::Never,
                ..good
            }),
            Memory::NotAccountedFor
        );
    }

    /// Something late beside something wrong: the wrong wins, in one settle, over the two, and beside the other looks.
    #[test]
    fn what_is_wrong_wins_over_what_is_late() {
        let good = good();
        let both = Unsettled {
            retired: 1,
            lost: 1,
            ..Unsettled::default()
        };
        let (late, wrong) = (
            Unsettled {
                retired: 1,
                ..Unsettled::default()
            },
            Unsettled {
                records: 1,
                ..Unsettled::default()
            },
        );
        for seen in [
            Seen {
                after: Err(both),
                ..good
            },
            Seen {
                before: Err(late),
                after: Err(wrong),
                ..good
            },
            Seen {
                before: Err(wrong),
                after: Err(late),
                ..good
            },
            Seen {
                after: Err(wrong),
                keyboard_is_back: false,
                screen: Screen::OnItsWay,
                ..good
            },
            Seen {
                after: Err(late),
                screen: Screen::Never,
                ..good
            },
        ] {
            assert_eq!(judge(&seen), Memory::NotAccountedFor, "{seen:?}");
        }
    }

    /// A small block of the kernel's own keeps a slab open that the ready program had opened. One frame less is free,
    /// one slab more is there, and nothing of the program's is left.
    #[test]
    fn a_slab_that_another_block_keeps_open_is_no_lost_frame() {
        let with = |slabs, free| {
            Counts::new(
                &HeapStats {
                    bytes_in_use: HEAP.bytes_in_use,
                    slabs,
                    ..HEAP
                },
                free,
                3,
                400_000_000,
            )
        };
        assert_eq!(with(40, 128_035), with(41, 128_034));
        assert_ne!(with(40, 128_035), with(40, 128_034), "a frame that is lost");
    }
}
