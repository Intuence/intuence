//! The program that a person types into (ADR-0021 Amendment 2; TASKS item 444), as the record and the last page tell of
//! it: the lines of P5, how its end is judged, and its row.
//!
//! Pure: the place that starts the program gathers what it saw and asks here. The host tests ask for every combination.
//!
//! **What no line can have:** an address, a register, a fault's error code, the number of a refused call or the exit
//! code. The program chooses all of these, so they could hold what was typed. [`Became`] has no place for one. [`End`]
//! has the exit code and the vector until [`Became::after`] has judged them, and it prints neither.
//!
//! **One line about its end,** by the cause that came first, and nothing that the program does later makes another. One
//! ending counts whatever came first: a page of its file that does not match its hash. Nothing that a person or the
//! program does can cause that.
//!
//! **One line more, on its memory** ([`Memory`]), once the kernel has recorded that it ended. [`crate::freed`] decides
//! which.
#![forbid(unsafe_code)]

use core::fmt;

use super::WENT_ON_WITHOUT;
use crate::bootproof::{Proof, Tally};
use crate::descriptors::exception_name;
use crate::keyboard::Cause;

/// How every line of the record about the program begins. The start files read the first one behind [`Became::Started`]
/// as its end.
pub const BEGINS: &str = "intuence-kernel: alpha: typing program: ";

/// What became of the program, each with a line of its own in the record, behind [`BEGINS`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Became {
    /// It is not started: the check on its file did not pass. That one `failed`, or it did not run, as without
    /// randomness. This and the next two are said before the record's last line.
    CheckNotPassed {
        /// The check ran, and failed.
        failed: bool,
    },
    /// It is not started: a check that it rests on did not pass. That one failed, had nothing to test, could not be
    /// measured, was not checked, or did not run. Its own line says which.
    RestsOnOneNotPassed,
    /// It is not started: the screen, of this width and height in pixels, is too small or too large for it. That is no
    /// failure.
    NotOnThisScreen(u32, u32),
    /// Its first thread has just been queued. It may have run by the time that this is said.
    Started,
    /// A loan failed, or it held something else than it has to right before its start, and not because of the keys that
    /// take the screen back.
    DidNotStart,
    /// It asked to end, with exit code 0.
    EndedByItself,
    /// Anything else ended it.
    EndedByAFault(Kind),
    /// It closed its handle to the screen, and may still run.
    GaveTheScreenBack,
    /// A person pressed the keys that take the screen back. It may still run.
    TakenBack,
}

/// The checks that the program rests on, beside its own (P1): it is lent the screen and the keyboard, and its pages are a
/// sealed image's.
const RESTS_ON: [Proof; 4] = [
    Proof::Display,
    Proof::FirstFrame,
    Proof::Keyboard,
    Proof::SealedImage,
];

impl Became {
    /// [`Self::Started`], as the record has it. The start files look for this line and the next two, and take them from
    /// here.
    pub const STARTED: &'static str = "started";
    /// [`Self::DidNotStart`], as the record has it.
    pub const DID_NOT_START: &'static str = "did not start";
    /// How [`Self::EndedByAFault`]'s line begins. Its [`Kind`] follows.
    pub const BY_A_FAULT: &'static str = "ended by a fault: ";

    /// Why the program isn't started after checks that came to `tally`, or `None` if it is. Asked before the record's
    /// last line. `no_pages_on` is the size of the screen in pixels, where there is one that shows no pages, since it is
    /// too small or too large for them.
    ///
    /// The first of these that fits is the line:
    ///
    /// 1. **Its own check.** Without that there is no program.
    /// 2. **The screen's size,** which is no failure. A check that the program rests on can have nothing to test for that
    ///    very reason ("first frame", on a screen that is larger still). The size says more than "did not pass".
    /// 3. **The four that it rests on.** Without a screen, or with one that can't be lent, "display" has nothing to test.
    #[must_use]
    pub fn kept_from_starting(tally: Tally, no_pages_on: Option<(u32, u32)>) -> Option<Self> {
        if !tally.passed(Proof::FirstFile) {
            let failed = tally.failures().any(|proof| proof == Proof::FirstFile);
            return Some(Self::CheckNotPassed { failed });
        }
        if let Some((width, height)) = no_pages_on {
            return Some(Self::NotOnThisScreen(width, height));
        }
        let passed = RESTS_ON.iter().all(|&proof| tally.passed(proof));
        (!passed).then_some(Self::RestsOnOneNotPassed)
    }

    /// What the line about the program's end says, or `None` while its loan of the screen is on. `cause` is what the
    /// keyboard's core has for what ended that loan first, or `None` if it knows nothing of one. `end` is how the
    /// kernel recorded the end, or `None` if it had recorded none in the time that this may take.
    #[must_use]
    pub fn after(cause: Option<Cause>, end: Option<End>) -> Option<Self> {
        if cause == Some(Cause::Running) {
            return None;
        }
        if end == Some(End::DamagedPage) {
            return Some(Self::EndedByAFault(Kind::DamagedPage));
        }
        Some(match cause {
            Some(Cause::KeysCame) => Self::TakenBack,
            Some(Cause::GaveItBack) => Self::GaveTheScreenBack,
            Some(Cause::ProgramEnded) => end.map_or(Self::EndedByAFault(Kind::LostSight), Self::of),
            Some(Cause::KernelTookIt | Cause::Running) | None => {
                Self::EndedByAFault(Kind::LostSight)
            }
        })
    }

    /// What `end` is for this one program. It ends with 0, all 64 bits of it, only if it ended as it was meant to. That
    /// is a promise of its own, and no rule for others (ADR-0011's L14).
    fn of(end: End) -> Self {
        Self::EndedByAFault(match end {
            End::Exited(0) => return Self::EndedByItself,
            End::Exited(_) => Kind::ItsOwnError,
            End::Exception(vector) => {
                Exception::of(vector).map_or(Kind::OtherException, Kind::Exception)
            }
            End::RefusedCall => Kind::RefusedCall,
            End::DamagedPage => Kind::DamagedPage,
        })
    }

    /// Whether the kernel has recorded that the program ended. Only then is its memory counted: in every other case it
    /// may still run.
    #[must_use]
    pub const fn has_ended(self) -> bool {
        match self {
            Self::EndedByItself => true,
            Self::EndedByAFault(kind) => !matches!(kind, Kind::LostSight),
            _ => false,
        }
    }

    /// Whether the start asks for a report because of it, and ends with status 1. A failed check asks by itself.
    #[must_use]
    pub const fn is_to_be_reported(self) -> bool {
        matches!(self, Self::DidNotStart | Self::EndedByAFault(_))
    }

    /// The program's row on the last page, if this makes one.
    #[must_use]
    pub const fn row(self) -> Option<Row> {
        match self {
            Self::CheckNotPassed { failed: true } => Some(Row::WentOnWithout),
            Self::DidNotStart => Some(Row::DidNotStart),
            Self::EndedByAFault(_) => Some(Row::ErrorEndedIt),
            // The check that it rests on has a row of its own, one that did not run has not failed, and another screen
            // is no failure.
            _ => None,
        }
    }
}

impl fmt::Display for Became {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CheckNotPassed { .. } => {
                f.write_str("not started, because its check did not pass")
            }
            Self::RestsOnOneNotPassed => {
                f.write_str("not started, because a check that it rests on did not pass")
            }
            Self::NotOnThisScreen(width, height) => {
                write!(f, "not on this screen: {width}x{height}")
            }
            Self::Started => f.write_str(Self::STARTED),
            Self::DidNotStart => f.write_str(Self::DID_NOT_START),
            Self::EndedByItself => f.write_str("ended by itself"),
            Self::EndedByAFault(kind) => write!(f, "{}{kind}", Self::BY_A_FAULT),
            Self::GaveTheScreenBack => f.write_str("gave the screen back"),
            Self::TakenBack => f.write_str("taken back"),
        }
    }
}

/// How the kernel recorded the program's end, for [`Became::after`] to judge.
///
/// It prints its name alone, since the program chooses the code and can make one of what was typed.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// It asked to end, with this exit code.
    Exited(u64),
    /// By an exception with this vector.
    Exception(u64),
    /// By a system call that the kernel refused.
    RefusedCall,
    /// By a page of its file that is not what its hash says.
    DamagedPage,
}

impl fmt::Debug for End {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("End")
    }
}

/// What the fault was: a name from the kernel's own list. A program chooses how it ends, so the list is short: with 23
/// kinds at the most it tells about one letter, once in a start (P5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// One of the exceptions that a program can raise.
    Exception(Exception),
    /// An exception that no program should be able to raise.
    OtherException,
    /// A system call that the kernel refused.
    RefusedCall,
    /// A page of its file that is not what its hash says.
    DamagedPage,
    /// It asked to end, with a code other than 0.
    ItsOwnError,
    /// A fault of the kernel's own, and not of the program: the kernel took the screen back by itself, or knows nothing
    /// of the loan, or recorded no end in time. The program may still run.
    LostSight,
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Exception(exception) => f.write_str(exception_name(exception.0)),
            Self::OtherException => f.write_str("another exception"),
            Self::RefusedCall => f.write_str("a refused system call"),
            Self::DamagedPage => f.write_str("a page of its file that does not match its hash"),
            Self::ItsOwnError => f.write_str("an error of its own"),
            Self::LostSight => f.write_str("the kernel lost sight of it"),
        }
    }
}

/// The vector of an exception that an instruction in ring 3 can raise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Exception(u8);

impl Exception {
    /// Those exceptions, by what the manual says of each (Intel SDM 325384-093, Vol. 3A §7.15), and not by what the
    /// kernel has switched on today: #DE, #DB, #BP, #UD, #NM, #NP, #SS, #GP, #PF, #MF, #AC, #XM and #CP. The two
    /// instructions for #OF and #BR, INTO and BOUND, are invalid in 64-bit mode (325383-093, Vol. 2).
    const RAISED: [u8; 13] = [0, 1, 3, 6, 7, 11, 12, 13, 14, 16, 17, 19, 21];

    /// The exception with this vector, if it is one of those.
    fn of(vector: u64) -> Option<Self> {
        let vector = u8::try_from(vector).ok()?;
        Self::RAISED.contains(&vector).then_some(Self(vector))
    }
}

/// What the count of the program's memory came to once it had ended, each with a line of its own in the record, behind
/// [`BEGINS`] (P5's note of 2026-12-31). No line has a number.
///
/// "Free again" says that the kernel can use the memory again, and not that what was typed is gone from it. The
/// program's file isn't counted: it stays in the memory for the whole start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Memory {
    /// All that it had is free.
    Free,
    /// The kernel's sums don't come out, or something is wrong that no waiting mends.
    NotAccountedFor,
    /// Something was still on its way back when the kernel had waited as long as it waits.
    NotInTime,
}

impl Memory {
    /// [`Self::NotAccountedFor`], as the record has it, for the start files, which look for it and the next one.
    pub const NOT_ACCOUNTED_FOR: &'static str = "its memory could not be fully accounted for";
    /// [`Self::NotInTime`], as the record has it.
    pub const NOT_IN_TIME: &'static str = "its memory could not be counted in time";

    /// Whether the start ends with status 1 because of it. For [`Self::NotInTime`] the start file asks for a new start,
    /// and for a report only if it happens twice.
    #[must_use]
    pub const fn is_good(self) -> bool {
        matches!(self, Self::Free)
    }

    /// The program's row on the last page, if this makes one. [`Self::NotInTime`] has none: what a person should do
    /// then is start it again, and the terminal says so.
    #[must_use]
    pub const fn row(self) -> Option<Row> {
        match self {
            Self::NotAccountedFor => Some(Row::MemoryNotFree),
            Self::Free | Self::NotInTime => None,
        }
    }
}

impl fmt::Display for Memory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Free => "all its memory is free again",
            Self::NotAccountedFor => Self::NOT_ACCOUNTED_FOR,
            Self::NotInTime => Self::NOT_IN_TIME,
        })
    }
}

/// The program's row on the last page, in the HCI Architect's words. A page has one at the most: the first that comes
/// stays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    /// The check on its file ran, and failed.
    WentOnWithout,
    /// It should have started after the checks, and didn't.
    DidNotStart,
    /// An error ended it.
    ErrorEndedIt,
    /// The kernel could not show that its memory is free again.
    MemoryNotFree,
}

impl Row {
    /// How the row begins, as wide as the other rows of what worked.
    pub(super) const NAME: &'static str = "  Typing     ";

    /// What stands behind that.
    pub(super) const fn text(self) -> &'static str {
        match self {
            Self::WentOnWithout => WENT_ON_WITHOUT,
            Self::DidNotStart => "FAILED. It did not start. START-HERE.txt says how to report it.",
            Self::ErrorEndedIt => {
                "FAILED. An error ended it. START-HERE.txt says how to report it."
            }
            Self::MemoryNotFree => {
                "Memory not shown to be free. START-HERE.txt says how to report it."
            }
        }
    }
}

/// How long the last page waits to hear how the program ended, in milliseconds. It has to stand two seconds after the
/// end at the latest (the Founder session, 2026-12-31), and the other second is for drawing it.
pub const PAGE_WAITS_MS: u64 = 1_000;

/// Whether the last page is drawn now: nobody draws before the screen is back, and the page waits for the way in which
/// the program ended for [`PAGE_WAITS_MS`] alone. It never waits for the count of the memory: that row comes later
/// ([`super::write_late`]).
#[must_use]
pub const fn page_is_due(screen_is_back: bool, end_is_known: bool, waited_ms: u64) -> bool {
    screen_is_back && (end_is_known || waited_ms >= PAGE_WAITS_MS)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::format;
    use std::string::{String, ToString};
    use std::vec::Vec;

    use super::*;
    use crate::bootproof::{Answer, Why};

    /// Everything that the keyboard's core can say of the loan, but that it is still on.
    const OVER: [Option<Cause>; 5] = [
        Some(Cause::KeysCame),
        Some(Cause::ProgramEnded),
        Some(Cause::GaveItBack),
        Some(Cause::KernelTookIt),
        None,
    ];

    /// Exit codes that are errors: the first, one whose low 32 bits are 0, the highest bit alone, and eight letters.
    const ERRORS: [u64; 4] = [1, 1 << 32, 1 << 63, u64::from_le_bytes(*b"password")];

    /// Every end that the kernel can record, with every vector that fits in a byte and two that don't.
    fn ends() -> Vec<Option<End>> {
        let mut all = Vec::from([None, Some(End::RefusedCall), Some(End::DamagedPage)]);
        all.extend(
            [0].iter()
                .chain(&ERRORS)
                .map(|&code| Some(End::Exited(code))),
        );
        let vectors = (0..=255).chain([256 + 14, u64::MAX]);
        all.extend(vectors.map(|vector| Some(End::Exception(vector))));
        all
    }

    /// The line about the end, where there is one.
    fn line(cause: Option<Cause>, end: Option<End>) -> String {
        Became::after(cause, end).expect("a line").to_string()
    }

    /// P5's nine lines, word for word, and what the start file and the page do with each. The first has two cases: only a
    /// check that ran can be said to have failed on the page.
    #[test]
    fn the_nine_lines_are_p5s_and_two_are_to_be_reported() {
        let fault = Became::EndedByAFault(Kind::ItsOwnError);
        for (became, words, reported, row) in [
            (
                Became::CheckNotPassed { failed: true },
                "not started, because its check did not pass",
                false,
                Some(Row::WentOnWithout),
            ),
            (
                Became::CheckNotPassed { failed: false },
                "not started, because its check did not pass",
                false,
                None,
            ),
            (
                Became::RestsOnOneNotPassed,
                "not started, because a check that it rests on did not pass",
                false,
                None,
            ),
            (
                Became::NotOnThisScreen(1920, 1080),
                "not on this screen: 1920x1080",
                false,
                None,
            ),
            (Became::Started, "started", false, None),
            (
                Became::DidNotStart,
                "did not start",
                true,
                Some(Row::DidNotStart),
            ),
            (Became::EndedByItself, "ended by itself", false, None),
            (
                fault,
                "ended by a fault: an error of its own",
                true,
                Some(Row::ErrorEndedIt),
            ),
            (
                Became::GaveTheScreenBack,
                "gave the screen back",
                false,
                None,
            ),
            (Became::TakenBack, "taken back", false, None),
        ] {
            assert_eq!(became.to_string(), words);
            assert_eq!(became.is_to_be_reported(), reported, "{words}");
            assert_eq!(became.row(), row, "{words}");
        }
    }

    /// Every check passed but `left_out`, which did not run.
    fn without(left_out: Option<Proof>) -> Tally {
        let mut tally = Tally::new();
        for &proof in Proof::ALL {
            if left_out != Some(proof) {
                tally.record(proof, true);
            }
        }
        tally
    }

    /// What `proof` can come to beside "passed", each in a start whose other checks all passed: it did not run, failed,
    /// was not measured, or was not checked.
    fn not_passed(proof: Proof) -> [Tally; 4] {
        [
            |_: &mut Tally, _| (),
            |tally: &mut Tally, proof| tally.record(proof, false),
            Tally::record_unmeasured,
            Tally::record_unchecked,
        ]
        .map(|record: fn(&mut Tally, Proof)| {
            let mut tally = without(Some(proof));
            record(&mut tally, proof);
            assert!(!tally.passed(proof));
            tally
        })
    }

    /// The size of a screen that is too large for the pages.
    const LARGE: Option<(u32, u32)> = Some((1920, 1080));

    /// The good start, without which no program would ever start, and any other check that fails beside it.
    #[test]
    fn it_starts_if_its_own_check_and_the_four_passed_on_a_screen_with_pages() {
        assert_eq!(Became::kept_from_starting(without(None), None), None);
        let mut other = without(Some(Proof::SpeculationControls));
        other.record(Proof::SpeculationControls, false);
        assert_eq!(Became::kept_from_starting(other, None), None);
    }

    #[test]
    fn each_of_the_four_that_did_not_pass_keeps_it_from_starting() {
        let rests = Some(Became::RestsOnOneNotPassed);
        let four = [
            Proof::Display,
            Proof::FirstFrame,
            Proof::Keyboard,
            Proof::SealedImage,
        ];
        for proof in four {
            for tally in not_passed(proof) {
                assert_eq!(Became::kept_from_starting(tally, None), rests, "{proof:?}");
            }
        }
        // One that had nothing to test has not passed either.
        let mut empty = without(Some(Proof::Display));
        empty.record(Proof::Display, Answer::NothingToTest(Why::DidNotWork));
        assert_eq!(Became::kept_from_starting(empty, None), rests);
    }

    /// Its own check is asked first, whatever else is wrong, and only one that ran has failed.
    #[test]
    fn without_its_own_check_nothing_else_is_said() {
        let [not_run, failed, unmeasured, unchecked] = not_passed(Proof::FirstFile);
        for (mut tally, failed) in [
            (not_run, false),
            (failed, true),
            (unmeasured, false),
            (unchecked, false),
        ] {
            let kept = Some(Became::CheckNotPassed { failed });
            assert_eq!(Became::kept_from_starting(tally, None), kept);
            tally.record(Proof::Keyboard, false);
            assert_eq!(Became::kept_from_starting(tally, LARGE), kept);
        }
    }

    /// Another screen is no failure. Its size comes before a check that had nothing to test because of it, and before one
    /// that failed. So of two reasons at once the line has one, and always the same.
    #[test]
    fn on_another_screen_the_line_has_its_size() {
        let size = Some(Became::NotOnThisScreen(1920, 1080));
        assert_eq!(Became::kept_from_starting(without(None), LARGE), size);
        let mut larger = without(Some(Proof::FirstFrame));
        larger.record(Proof::FirstFrame, Answer::NothingToTest(Why::Missing));
        assert_eq!(Became::kept_from_starting(larger, LARGE), size);
        for tally in not_passed(Proof::Keyboard) {
            assert_eq!(Became::kept_from_starting(tally, LARGE), size);
        }
    }

    #[test]
    fn exit_code_0_alone_is_an_ordinary_end() {
        let ended = Some(Cause::ProgramEnded);
        assert_eq!(line(ended, Some(End::Exited(0))), "ended by itself");
        for code in ERRORS {
            assert_eq!(
                line(ended, Some(End::Exited(code))),
                "ended by a fault: an error of its own"
            );
        }
    }

    /// The keys, or the program's own giving back, came first: whatever it did afterwards makes no other line.
    #[test]
    fn what_came_first_is_the_line_whatever_the_program_did_afterwards() {
        for end in ends() {
            if end == Some(End::DamagedPage) {
                continue;
            }
            assert_eq!(line(Some(Cause::KeysCame), end), "taken back");
            assert_eq!(line(Some(Cause::GaveItBack), end), "gave the screen back");
        }
    }

    #[test]
    fn a_page_that_does_not_match_its_hash_counts_whatever_came_first() {
        for cause in OVER {
            assert_eq!(
                line(cause, Some(End::DamagedPage)),
                "ended by a fault: a page of its file that does not match its hash"
            );
        }
    }

    /// Three cases in which the kernel can't say what happened: it never reads as a good end, nor as the keys.
    #[test]
    fn what_the_kernel_cannot_explain_is_a_fault_and_no_good_end() {
        let lost = "ended by a fault: the kernel lost sight of it";
        assert_eq!(line(Some(Cause::ProgramEnded), None), lost);
        for end in ends() {
            if end == Some(End::DamagedPage) {
                continue;
            }
            assert_eq!(line(Some(Cause::KernelTookIt), end), lost);
            assert_eq!(line(None, end), lost);
        }
    }

    #[test]
    fn no_line_is_written_while_the_loan_is_on() {
        for end in ends() {
            assert_eq!(Became::after(Some(Cause::Running), end), None);
        }
    }

    /// The thirteen by the kernel's own names, and one text for every other vector. A vector isn't cut to a byte.
    #[test]
    fn an_exception_has_the_kernels_name_if_a_program_can_raise_it() {
        let named = [
            (0, "#DE divide error"),
            (1, "#DB debug"),
            (3, "#BP breakpoint"),
            (6, "#UD invalid opcode"),
            (7, "#NM device not available"),
            (11, "#NP segment not present"),
            (12, "#SS stack-segment fault"),
            (13, "#GP general protection"),
            (14, "#PF page fault"),
            (16, "#MF x87 floating-point error"),
            (17, "#AC alignment check"),
            (19, "#XM SIMD floating-point exception"),
            (21, "#CP control protection"),
        ];
        for vector in (0..=255).chain([256 + 14, u64::MAX]) {
            let name = named
                .iter()
                .find(|(of, _)| *of == vector)
                .map_or("another exception", |(_, name)| *name);
            assert_eq!(
                line(Some(Cause::ProgramEnded), Some(End::Exception(vector))),
                format!("ended by a fault: {name}")
            );
        }
    }

    /// P5 rests its "about one letter" on this number.
    #[test]
    fn the_program_chooses_among_23_kinds_at_the_most() {
        let mut faults = BTreeSet::new();
        for cause in OVER {
            for end in ends() {
                let line = line(cause, end);
                if let Some(kind) = line.strip_prefix("ended by a fault: ") {
                    faults.insert(String::from(kind));
                }
            }
        }
        assert_eq!(faults.len(), 18, "{faults:?}");
        assert!(faults.len() <= 23);
    }

    /// Whoever looks for one of the lines in a record finds that one and no other. That holds with [`BEGINS`] in front
    /// alone: "started" stands in "not started, because its check did not pass".
    #[test]
    fn no_line_is_a_part_of_another() {
        let mut lines: Vec<String> = [
            Became::CheckNotPassed { failed: true },
            Became::RestsOnOneNotPassed,
            Became::NotOnThisScreen(1920, 1080),
            Became::Started,
            Became::DidNotStart,
            Became::EndedByItself,
            Became::GaveTheScreenBack,
            Became::TakenBack,
        ]
        .iter()
        .map(|became| format!("{BEGINS}{became}"))
        .collect();
        lines.extend(
            [Memory::Free, Memory::NotAccountedFor, Memory::NotInTime]
                .iter()
                .map(|memory| format!("{BEGINS}{memory}")),
        );
        // The words that every fault begins with, whatever its kind.
        lines.push(format!("{BEGINS}ended by a fault: "));
        for (at, one) in lines.iter().enumerate() {
            for (of, other) in lines.iter().enumerate() {
                assert!(at == of || !other.contains(one.as_str()), "{one}: {other}");
            }
        }
    }

    /// The three texts, word for word. Only the first is good, and only the second has a row.
    #[test]
    fn the_memory_has_three_texts_and_one_of_them_a_row() {
        for (memory, words, good, row) in [
            (Memory::Free, "all its memory is free again", true, None),
            (
                Memory::NotAccountedFor,
                "its memory could not be fully accounted for",
                false,
                Some(Row::MemoryNotFree),
            ),
            (
                Memory::NotInTime,
                "its memory could not be counted in time",
                false,
                None,
            ),
        ] {
            assert_eq!(memory.to_string(), words);
            assert_eq!(memory.is_good(), good, "{words}");
            assert_eq!(memory.row(), row, "{words}");
        }
    }

    /// Its memory is counted only once the kernel has recorded that it ended: never after the keys, after it gave the
    /// screen back, or where the kernel lost sight of it.
    #[test]
    fn the_memory_is_counted_only_after_an_end_that_the_kernel_recorded() {
        for cause in OVER {
            for end in ends() {
                let became = Became::after(cause, end).expect("a line");
                let recorded = end == Some(End::DamagedPage)
                    || (cause == Some(Cause::ProgramEnded) && end.is_some());
                assert_eq!(became.has_ended(), recorded, "{became}");
            }
        }
        for became in [
            Became::CheckNotPassed { failed: true },
            Became::RestsOnOneNotPassed,
            Became::NotOnThisScreen(640, 399),
            Became::Started,
            Became::DidNotStart,
        ] {
            assert!(!became.has_ended(), "{became}");
        }
    }

    /// What was typed can be in the exit code, and the program chooses the vector.
    #[test]
    fn the_recorded_end_prints_neither_its_code_nor_its_vector() {
        for end in ends().into_iter().flatten() {
            assert_eq!(format!("{end:?}"), "End");
        }
    }

    #[test]
    fn the_last_page_waits_a_second_for_the_end_and_never_for_the_count() {
        assert!(page_is_due(true, true, 0));
        assert!(!page_is_due(true, false, 0));
        assert!(!page_is_due(true, false, 999));
        assert!(page_is_due(true, false, 1_000));
        // Nobody draws before the screen is back, however long that takes.
        for waited in [0, 1_000, u64::MAX] {
            assert!(!page_is_due(false, true, waited));
            assert!(!page_is_due(false, false, waited));
        }
    }
}
