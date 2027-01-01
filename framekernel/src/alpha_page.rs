//! What the developer alpha's screen says (TASKS item 255), as text: the page with the limits and the
//! progress under them, and the page with the result.
//!
//! The words are those of `docs/design/ALPHA_SCREENS.md`: this module's tests compare them with two files that
//! hold that document's two pages, and `cargo xtask limits-gate` the files with the document. A page is 80 columns by 25 rows of printable ASCII ([`Page`]), of which the
//! text takes 24 at most. Everything a page says of a boot comes from the boot's own [`Tally`] and from what
//! its disk, network card and picture came to ([`Found`]): nothing here is a fact of its own.
//!
//! Only the alpha's kernel draws these pages (`alpha.rs`). The module is compiled everywhere, so that the host
//! tests it, and so that the boot test writes the page it expects with it.
#![forbid(unsafe_code)]

use core::fmt::{self, Write};

use intuence_version::{PUBLIC_NAME, STAGE, Stage, VERSION};

use crate::bootproof::{
    Consequence, EXPECTED_EMPTY_IN_THE_ALPHA, ExpectedEmpty, NOT_CHECKED, NOT_MEASURED,
    NOTHING_TO_TEST, Proof, Tally, Why,
};
use crate::quota::Shortfall;

mod known;
pub use known::{Controls, Filter, Host, Known, Stopped};
mod typing_program;
pub use typing_program::{
    BEGINS as TYPING_PROGRAM, Became, End, Exception, Kind, Memory, PAGE_WAITS_MS, Row, page_is_due,
};

/// A page's columns.
pub const COLUMNS: usize = 80;
/// A page's rows.
pub const ROWS: usize = 25;

/// Seconds the first page stays after its last mark, before the picture or the last page takes its place, so that a person
/// can see how the last checks ended (TASKS item 426).
pub const PAGE_STAYS_SECONDS: u64 = 1;

/// Seconds the test program's picture stays before the last page: "about 8 seconds" on the first page.
pub const PICTURE_SECONDS: u64 = 8;

/// The full record's file, in the folder a tester unpacked: the launcher has QEMU write it.
pub const LOG_FILE: &str = "intuence-log.txt";

/// The limits, with the requirement rows they rest on.
pub const LIMITS: &str = include_str!("alpha_limits.txt");

/// The sentences of [`LIMITS`], in the order they are shown.
pub fn limits() -> impl Iterator<Item = &'static str> {
    LIMITS
        .lines()
        .filter(|line| !line.starts_with([' ', '#']) && !line.is_empty())
}

/// The text of a page, a cell for each character.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    cells: [[u8; COLUMNS]; ROWS],
    row: usize,
    column: usize,
    lost: bool,
}

impl Page {
    /// An empty page.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            cells: [[b' '; COLUMNS]; ROWS],
            row: 0,
            column: 0,
            lost: false,
        }
    }

    /// Its cells, row by row.
    #[must_use]
    pub const fn cells(&self) -> &[[u8; COLUMNS]; ROWS] {
        &self.cells
    }

    /// The rows something was written in.
    #[must_use]
    pub const fn rows(&self) -> usize {
        self.row + (self.column > 0) as usize
    }

    /// Whether something did not fit, or was no printable ASCII character: the tests show that no page of any
    /// boot is like that.
    #[must_use]
    pub const fn lost(&self) -> bool {
        self.lost
    }

    /// Empty again, in place: a page drawn again ([`write_last`]) takes no second page on the kernel's stack.
    fn clear(&mut self) {
        for row in &mut self.cells {
            row.fill(b' ');
        }
        self.row = 0;
        self.column = 0;
        self.lost = false;
    }
}

impl Default for Page {
    fn default() -> Self {
        Self::new()
    }
}

impl Write for Page {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for byte in s.bytes() {
            if byte == b'\n' {
                self.row += 1;
                self.column = 0;
                continue;
            }
            let cell = self
                .cells
                .get_mut(self.row)
                .and_then(|row| row.get_mut(self.column));
            match cell {
                Some(cell) if matches!(byte, b' '..=b'~') => *cell = byte,
                _ => self.lost = true,
            }
            self.column += 1;
        }
        Ok(())
    }
}

/// The most columns a limit's row takes.
const WRAP: usize = 76;

/// Writes the limit `text`, with a new row whenever the next word would not fit.
fn write_limit(page: &mut Page, text: &str) -> fmt::Result {
    page.write_str("  *")?;
    for word in text.split(' ') {
        if page.column + 1 + word.len() > WRAP {
            page.write_str("\n   ")?;
        }
        write!(page, " {word}")?;
    }
    page.write_str("\n")
}

/// What stands for [`PUBLIC_NAME`] in a fixed text.
const NAME: &str = "<name>";

/// Writes the rows of `text`, the first with `first` in front of it and every other with `next`.
fn write_rows(page: &mut Page, first: &str, next: &str, text: &str) -> fmt::Result {
    for (at, row) in text.lines().enumerate() {
        page.write_str(if at == 0 { first } else { next })?;
        for (at, part) in row.split(NAME).enumerate() {
            if at != 0 {
                page.write_str(PUBLIC_NAME)?;
            }
            page.write_str(part)?;
        }
        page.write_str("\n")?;
    }
    Ok(())
}

/// A sentence, written whole before it goes on a page ([`write_wrapped`]): at most two rows of it.
struct Sentence {
    bytes: [u8; 2 * COLUMNS],
    len: usize,
    lost: bool,
}

impl Sentence {
    const fn new() -> Self {
        Self {
            bytes: [0; 2 * COLUMNS],
            len: 0,
            lost: false,
        }
    }
}

impl Write for Sentence {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for byte in s.bytes() {
            match self.bytes.get_mut(self.len) {
                Some(cell) => {
                    *cell = byte;
                    self.len += 1;
                }
                None => self.lost = true,
            }
        }
        Ok(())
    }
}

/// Writes `sentence` after what the row already has, going on in a row that starts with `next` wherever its next
/// word would pass the page's edge. A sentence that fits is written as it is.
fn write_wrapped(page: &mut Page, next: &str, sentence: &Sentence) -> fmt::Result {
    page.lost |= sentence.lost;
    let text = sentence
        .bytes
        .get(..sentence.len)
        .and_then(|bytes| core::str::from_utf8(bytes).ok())
        .unwrap_or_default();
    for (at, word) in text.split(' ').enumerate() {
        if at != 0 {
            if page.column + 1 + word.len() > COLUMNS {
                write!(page, "\n{next}")?;
            } else {
                page.write_str(" ")?;
            }
        }
        page.write_str(word)?;
    }
    Ok(())
}

/// Writes `names` after `first`, which ends without a blank, with commas between them. A row breaks only after a comma,
/// never inside a name, and goes on in a row that is set in (the HCI Architect's words for TASKS item 430).
fn write_names<'a>(
    page: &mut Page,
    first: &str,
    names: impl Iterator<Item = &'a str>,
) -> fmt::Result {
    page.write_str(first)?;
    let mut names = names.peekable();
    while let Some(name) = names.next() {
        let comma = if names.peek().is_some() { "," } else { "" };
        let gap = if with_name(page.column, name, comma).is_some() {
            " "
        } else {
            "\n    "
        };
        write!(page, "{gap}{name}{comma}")?;
    }
    page.write_str("\n")
}

/// Where a row that has come to `column` ends with a blank, `name` and `comma` behind that, or `None` if it has no room
/// for them.
const fn with_name(column: usize, name: &str, comma: &str) -> Option<usize> {
    let end = column
        .saturating_add(1)
        .saturating_add(name.len())
        .saturating_add(comma.len());
    if end > COLUMNS { None } else { Some(end) }
}

/// How many rows [`write_names`] takes for `names` after `first`.
fn rows_of_names<'a>(first: &str, names: impl Iterator<Item = &'a str>) -> usize {
    /// Where a row that is set in stands before the last of its four blanks, which is the one before the name.
    const SET_IN: usize = 3;
    let mut names = names.peekable();
    let mut rows = 1_usize;
    let mut column = first.len();
    while let Some(name) = names.next() {
        let comma = if names.peek().is_some() { "," } else { "" };
        column = with_name(column, name, comma).unwrap_or_else(|| {
            rows = rows.saturating_add(1);
            with_name(SET_IN, name, comma).unwrap_or(COLUMNS)
        });
    }
    rows
}

/// The longest version that the first row has room for in a build that is no alpha, with two blanks before it. The
/// alpha's kernel is not compiled with a longer one (`crate::alpha`).
pub const LONGEST_VERSION: usize = 33;

/// The first row of both pages, in a build that is `stage`, of the version `version`: which alpha it is, or that it is
/// none and its version (TASKS item 403).
fn title(page: &mut Page, stage: Stage, version: &str) -> fmt::Result {
    /// Where its second part ends.
    const END: usize = 76;
    write!(page, "  {PUBLIC_NAME}")?;
    if let Some(words) = stage.title() {
        write!(page, ", {words}")?;
    }
    let what = match stage {
        Stage::Alpha(_) => "A development snapshot",
        Stage::NotAnAlpha | Stage::Release => version,
    };
    let gap = END.saturating_sub(page.column + what.len());
    writeln!(page, "{:gap$}{what}\n", "")
}

/// The rows of the progress, each with the proof it starts at.
const PARTS: [(Proof, &str); 6] = [
    (Proof::Backtrace, "Memory"),
    (Proof::ApicTimer, "Clocks"),
    (Proof::Iommu, "Processors"),
    (Proof::Preemption, "Programs"),
    (Proof::Pcie, "Disk and network"),
    (Proof::Vfs, "Other parts"),
];

/// The row of the progress that `proof` is in.
fn part(proof: Proof) -> usize {
    PARTS
        .iter()
        .rposition(|&(first, _)| proof as usize >= first as usize)
        .unwrap_or(0)
}

/// How to leave a Mac's full screen, below "close this window" on both pages. A Mac hides the window's buttons
/// there, and the kernel cannot know whether QEMU's window fills the screen: the start files give QEMU nothing that
/// says so. So the row stands on every page, and speaks only of that case (TASKS item 269).
const FULL_SCREEN: &str =
    "  In a Mac's full screen: press Command+Tab, then Control+C in the terminal.";

/// The first page's last row while the keyboard's check waits for the keys to be let go, once it has waited for a few
/// seconds (TASKS item 429, in the HCI Architect's words). It is written behind [`write_first`], whose text leaves that
/// row empty, and it goes when the wait ends.
pub const LET_GO: &str = "  Please let go of all keys for a moment. The start goes on by itself.";

/// The checks that may have nothing to test in the alpha, which both pages and the record go by. They name the alpha's
/// own list, whatever build this is, since `cargo xtask` and the host tests draw the pages in one that is not the
/// alpha's (TASKS item 430).
const LISTED: &[ExpectedEmpty] = EXPECTED_EMPTY_IN_THE_ALPHA;

/// The mark of `proof`, which ran: a dot if it passed, [`EMPTY_MARK`] if it had nothing to test and is expected to
/// (TASKS item 430), [`UNMEASURED_MARK`] if it had nothing to test and is not, or could not be measured (TASKS item
/// 278), or could not check what it is for (TASKS items 288 and 429), and an X if it failed.
fn mark(tally: Tally, proof: Proof) -> &'static str {
    if tally.passed(proof) {
        "."
    } else if tally.expected_empty(proof, LISTED).is_some() {
        EMPTY_MARK
    } else if tally.empty(proof).is_some() || tally.unmeasured(proof) || tally.unchecked(proof) {
        UNMEASURED_MARK
    } else {
        "X"
    }
}

/// The first page's mark of a check that could not be measured, or could not check what it is for, or had nothing to
/// test where it should have had something: neither a dot nor an X. The page has no row for the legend of another mark
/// (the HCI Architect's words for TASKS item 288), and all of them send the person to the result.
pub const UNMEASURED_MARK: &str = "?";

/// The first page's mark of a check that is expected to have nothing to test, and had nothing: no fault (the HCI
/// Architect's words for TASKS item 430).
pub const EMPTY_MARK: &str = "-";

/// Where a row's marks begin, and the column that the note beside them has.
const MARKS: usize = 23;
const NOTE: usize = 41;

/// The first page, as it is once `tally` holds what it holds: the limits, a mark for each check that has
/// ended, and a note beside each row in which `known` says that one fails here without a fault, as long as no
/// other has failed there, no check has ended not checked (owner item 513), and none had nothing to test that should
/// have had something (TASKS item 430).
///
/// # Errors
///
/// None: a page takes whatever is written to it, and says so if it had no room ([`Page::lost`]).
pub fn write_first(page: &mut Page, tally: Tally, known: Known) -> fmt::Result {
    title(page, STAGE, VERSION)?;
    page.write_str("  This is an early test version of a new operating system, not a product.\n")?;
    for limit in limits() {
        write_limit(page, limit)?;
    }
    writeln!(
        page,
        "
  It will start, check itself and draw a picture for about {PICTURE_SECONDS} seconds. Then a
  small test program lets you type: click in this window first. Esc ends it,
  and then the result comes. Its network check runs only on QEMU's own network.
  The full record is in {LOG_FILE}, in the folder you unpacked.
  To leave at any time, close this window.
{FULL_SCREEN}

  Running {} checks. A dot means passed. A dash means nothing to test.
  An X means FAILED. A {UNMEASURED_MARK} means not measured or not checked. See the result.",
        Proof::ALL.len()
    )?;
    // Once a check has ended not checked, or without a thing to test that it should have had, the note goes from every
    // row and the X stays: the start was not on the machine that the note speaks of (owner item 513; TASKS item 430).
    let unlike = tally.unchecked_ones().next().is_some()
        || tally.unexpected_empty_ones(LISTED).next().is_some();
    for (at, &(_, name)) in PARTS.iter().enumerate() {
        write!(page, "  {} {name:<width$}", at + 1, width = MARKS - 4)?;
        let of_row = || {
            Proof::ALL
                .iter()
                .copied()
                .filter(|&proof| part(proof) == at)
        };
        for proof in of_row().filter(|&proof| tally.ran(proof)) {
            page.write_str(mark(tally, proof))?;
        }
        if !unlike && known.expects_in(of_row(), tally) {
            let gap = NOTE.saturating_sub(page.column);
            write!(page, "{:gap$}One X is expected in this row.", "")?;
        }
        page.write_str("\n")?;
    }
    Ok(())
}

/// What a boot's disk came to, if its check passed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disk {
    /// The boot test's disk, with a part the checks may write: they did, and read it back.
    Written,
    /// Another disk, which nothing is written to.
    ReadOnly,
    /// No disk of a kind the kernel knows.
    None,
}

/// What became of the picture a program draws, after the verdict (TASKS item 240).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picture {
    /// A program drew it, every pixel of it was read back from the screen, and it stayed.
    Worked,
    /// It was not tried, since an earlier check failed or could not run.
    NotRun,
    /// This machine has no screen that it can be drawn on.
    NotTested,
    /// The program was not launched, or drew something else, or did not do what it must.
    Failed,
    /// The secure attention key took the screen back, and nothing else went wrong (TASKS item 427;
    /// `crate::picture`). It is no fault, and no part that did not work.
    TakenBack,
}

impl fmt::Display for Picture {
    /// As the kernel's log says it.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Worked => "worked",
            Self::NotRun => "not run, because the first-frame proof did not pass",
            Self::NotTested => "not tested",
            Self::Failed => "failed",
            Self::TakenBack => "taken back",
        })
    }
}

/// What the last page says that the tally does not hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Found {
    /// The disk, if its check passed.
    pub disk: Disk,
    /// Whether there was a network card to test.
    pub network_card: bool,
    /// The picture.
    pub picture: Picture,
    /// What the page has no row for.
    pub others: Others,
    /// Too little memory for the checks, if the machine had (TASKS item 264).
    pub memory: Option<Shortfall>,
}

/// What the package's machine always has beside what the last page has rows for. On a machine without one of them, a
/// check that needs it has nothing to test, or leaves out a part and passes with the rest (ADR-0013 R6). The list of
/// those checks, and what became of each, is in TASKS item 253's entry, its sixth part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Others {
    /// An IOMMU holds every device to the memory it was given, and their interrupts go through its filter, those of
    /// the I/O APIC too.
    pub protection: bool,
    /// Two processors at least have started.
    pub second_processor: bool,
    /// The I/O APIC has a pin for the timer chip's interrupts, and that chip counts.
    pub device_interrupts: bool,
    /// The disk has interrupted every processor, each of which has a queue of its own. Where the disk itself is to be
    /// reported, this says nothing more, and is `true`.
    pub disk_interrupts: bool,
    /// The firmware's tables name the two nodes of memory and the three clocks, and its code ran in the interpreter.
    pub firmware_tables: bool,
    /// The loader handed over the random value by which the kernel places its stacks.
    pub loader_value: bool,
    /// The record is still being written: the console has not given up its serial port.
    pub record: bool,
}

impl Others {
    /// A machine that has them all.
    pub const ALL: Self = Self {
        protection: true,
        second_processor: true,
        device_interrupts: true,
        disk_interrupts: true,
        firmware_tables: true,
        loader_value: true,
        record: true,
    };

    /// Each with its name in the record.
    const fn named(self) -> [(&'static str, bool); 7] {
        [
            ("device protection", self.protection),
            ("second processor", self.second_processor),
            ("device interrupts", self.device_interrupts),
            ("disk interrupts", self.disk_interrupts),
            ("firmware tables", self.firmware_tables),
            ("random value from the loader", self.loader_value),
            ("full record", self.record),
        ]
    }
}

const NOT_RUN: &str = "Not run, because an earlier check failed.";
/// The row Network where its check ran on a network that is not QEMU's own (TASKS item 288, the HCI Architect's
/// words): the kernel sent nothing after the first DHCP offer, and the check was not counted as passed.
const NOT_QEMUS_NETWORK: &str = "Not checked. Not QEMU's own network, so it sent nothing more.";
const WENT_ON_WITHOUT: &str = "FAILED. <name> went on without it.";
const SHOWED_WRONG: &str = "FAILED. It did not show what it should. The system went on.";

/// What `proof` came to: its text if it passed, `failed`, or that it did not run. The disk's and the network card's
/// texts say themselves that there was none, so a check that had nothing to test has its text too (TASKS item 430).
fn answer(tally: Tally, proof: Proof, worked: &'static str, failed: &'static str) -> &'static str {
    if tally.passed(proof) || tally.empty(proof).is_some() {
        worked
    } else if tally.ran(proof) {
        failed
    } else {
        NOT_RUN
    }
}

/// The most rows the failed checks take.
const FAILURES: usize = 6;

/// What gives way on a last page that would pass [`LAST_ROWS`], first to last, and only as far as the page needs
/// (TASKS item 269; owner item 497; the HCI Architect's words in `docs/design/ALPHA_SCREENS.md`). The result, the six
/// rows of what worked, the marks, what to do after keys kept coming ([`AGAIN_TEXT`]), the record's row, the row on
/// reporting, the rows on leaving and "NEVER" never give way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct GiveWay {
    /// 1. The empty row between the failure list and the record's row.
    gap: bool,
    /// 2. The rows under NOT MEASURED and the one under NOTHING TO TEST, which the start files say anyway.
    unmeasured_text: bool,
    /// 3. The row of the check that is expected to have nothing to test, which the start files name too.
    expected_empty: bool,
    /// 4. The text under a failure marked "(expected here)". The mark stays.
    expected_texts: bool,
    /// 5. The text under a failure that is not expected.
    other_texts: bool,
    /// 6. The most checks named under NOTHING TO TEST, the others folded into "and N more". Only a machine that lacks
    ///    many things comes to this, and there the rows on leaving and "NEVER" would be lost without it. It comes
    ///    before the failures' names, since a failure says more than the tenth thing that such a machine lacks.
    empty_names: usize,
    /// 7. The most failures named, the others folded into "And N more FAILED".
    names: usize,
}

impl GiveWay {
    /// A page as it is where it fits.
    const NOTHING: Self = Self {
        gap: false,
        unmeasured_text: false,
        expected_empty: false,
        expected_texts: false,
        other_texts: false,
        empty_names: usize::MAX,
        names: usize::MAX,
    };

    /// One more step of giving way, on the last page of `tally`; `None` once nothing more can.
    fn next(self, tally: Tally) -> Option<Self> {
        let mut next = self;
        if !self.gap {
            next.gap = true;
        } else if !self.unmeasured_text {
            next.unmeasured_text = true;
        } else if !self.expected_empty {
            next.expected_empty = true;
        } else if !self.expected_texts {
            next.expected_texts = true;
        } else if !self.other_texts {
            next.other_texts = true;
        } else if let Some(fewer) = self.fewer_empty_names(tally) {
            next.empty_names = fewer;
        } else {
            next.names = named(tally, self).checked_sub(1)?;
        }
        Some(next)
    }

    /// One name less under NOTHING TO TEST, or `None` where no more of them fold: one stays, whatever else goes. The row
    /// that counts the others takes a row itself, so names that need no more than two rows never fold: the page would
    /// lose them and win nothing.
    fn fewer_empty_names(self, tally: Tally) -> Option<usize> {
        if rows_of_names(EMPTY_NAMES, unexpected_empty_names(tally)) <= 2 {
            return None;
        }
        unexpected_empty_names(tally)
            .count()
            .min(self.empty_names)
            .checked_sub(1)
            .filter(|&left| left != 0)
    }
}

/// What the row begins with that names the checks which should have had something to test (TASKS item 430).
const EMPTY_NAMES: &str = "  NOTHING TO TEST:";

/// The names on that row, in boot order.
fn unexpected_empty_names(tally: Tally) -> impl Iterator<Item = &'static str> {
    tally
        .unexpected_empty_ones(LISTED)
        .map(|(proof, _)| proof.name())
}

/// The rows that a last page's text may take: all but the screen's last, as on the first page.
const LAST_ROWS: usize = ROWS - 1;

/// How many of `tally`'s failed checks the failure list names, with `give` as far as it goes.
fn named(tally: Tally, give: GiveWay) -> usize {
    let count = tally.failures().count();
    // The rows of those not measured and of those not checked, if there are any.
    let unmeasured_row = usize::from(tally.unmeasured_ones().next().is_some())
        + usize::from(tally.unchecked_ones().next().is_some());
    // The last row of the failed names how many more there are, if they do not fit.
    let named = if count + unmeasured_row > FAILURES {
        FAILURES - 1 - unmeasured_row
    } else {
        count
    };
    named.min(give.names)
}

/// What "speculation controls" is about (ADR-0017), where its failure is not expected: true of every way it can
/// fail.
const SPECULATION: &str = "\
These guards keep one program from learning another's secrets by timing.
At least one is missing here, or could not be confirmed, so programs are
not fully protected from each other.";

/// The same, on AMD's family 1AH or later with every guard but VERW_CLEAR and no hypervisor
/// ([`Controls::AllButVerwClear`]): the processor does not report it, and an update of the computer's firmware may
/// add it. The rows name firmware alone, since the system loads no microcode itself (ADR-0017 Amendment 3, condition F;
/// the Founder session's words under owner item 472, 2026-12-07).
const SPECULATION_1AH: &str = "\
These guards keep one program from learning another's secrets by timing.
One is not confirmed: the processor does not report it. An update of the
computer's firmware may add it.";

/// The same, on AMD's family 19H with every guard but VERW_CLEAR and no hypervisor
/// ([`Controls::AllButVerwClearNever`]): AMD says that family never reports it, even after an update, so whether its
/// VERW clears anything cannot be confirmed, and the family is outside the declared scope (ADR-0017 Amendment 3,
/// condition G; the review of TASKS item 272, its sixth finding; the Founder session's words under owner item 472).
const SPECULATION_19H: &str = "\
These guards keep one program from learning another's secrets by timing.
One cannot be confirmed: this family of processors never reports it,
even after an update. This system is not made for this family.";

/// The same, and why it fails on QEMU's software processor.
const SPECULATION_SOFTWARE: &str = "\
QEMU's software processor has none of the guards that keep one program
from learning another's secrets by timing. So this check always fails on
it, and programs are not fully protected from each other.";

/// The same, and why it fails under KVM or another hypervisor.
const SPECULATION_KVM: &str = "\
At least one guard that keeps a program from learning another's secrets
by timing is missing here, so programs are not fully protected.";

/// What "remapped I/O APIC" is about (`irq::prove_remapped`), where its failure is not expected: true of every
/// way it can fail.
const REMAPPED: &str = "The filter for one kind of device signal did not show all that it must.";

/// The same, and why it fails at every start under KVM (ADR-0013's table).
const REMAPPED_KVM: &str = "\
With KVM, QEMU's filter for one kind of device signal lets through what
it should stop. So this check always fails with KVM.";

/// The text under `proof`, which failed, for the two checks that have one. With `expected_by`, the failure is
/// expected on the machine that it says this is; `controls` is what its processors have.
fn explanation(
    proof: Proof,
    expected_by: Option<Host>,
    controls: Controls,
) -> Option<&'static str> {
    match (proof, expected_by) {
        (Proof::SpeculationControls, None) if controls == Controls::AllButVerwClear => {
            Some(SPECULATION_1AH)
        }
        (Proof::SpeculationControls, None) if controls == Controls::AllButVerwClearNever => {
            Some(SPECULATION_19H)
        }
        (Proof::SpeculationControls, None) => Some(SPECULATION),
        (Proof::SpeculationControls, Some(Host::Software)) => Some(SPECULATION_SOFTWARE),
        (Proof::SpeculationControls, Some(_)) => Some(SPECULATION_KVM),
        (Proof::IoApicRemapped, None) => Some(REMAPPED),
        (Proof::IoApicRemapped, Some(_)) => Some(REMAPPED_KVM),
        _ => None,
    }
}

/// The failed checks, in boot order with the speculation controls last: the order of the last page and the record.
fn in_page_order(tally: Tally) -> impl Iterator<Item = Proof> {
    let others = tally
        .failures()
        .filter(|&p| p != Proof::SpeculationControls);
    let speculation = tally
        .failures()
        .filter(|&p| p == Proof::SpeculationControls);
    others.chain(speculation)
}

/// Whether a check failed that this machine does not expect: one without the mark "(expected here)" (owner item 500's
/// marks). Only then do the last page and the record say that the memory was too little (TASKS item 264; the
/// coordinating session's ruling on M2, 2026-12-11).
#[must_use]
pub fn fails_unexpectedly(tally: Tally, found: Found, known: Known) -> bool {
    in_page_order(tally).any(|proof| expected_here(proof, tally, found, known).is_none())
}

/// A failed check's row, after "FAILED: ", as the last page and the record have it: its name, what is withheld, and the
/// mark where this machine expects the failure (TASKS item 282), `by` being the machine by which it does.
fn failure_row(out: &mut impl Write, proof: Proof, by: Option<Host>) -> fmt::Result {
    out.write_str(proof.name())?;
    if let Consequence::Withdraw(what) = proof.consequence() {
        write!(out, " ({what})")?;
    }
    if by.is_some() {
        out.write_str(" (expected here)")?;
    }
    Ok(())
}

/// Why `proof` could not check what it is for, for the two checks that can come to that: a DHCP reply showed that the
/// network was not QEMU's own (TASKS item 288), or keys came in every try of the keyboard's check (TASKS item 429).
/// The start files know the keyboard's line of the record by these words too.
#[must_use]
pub const fn why_unchecked(proof: Proof) -> Option<&'static str> {
    match proof {
        Proof::NetworkCard => Some("not QEMU's own network"),
        Proof::Keyboard => Some("keys kept coming"),
        _ => None,
    }
}

/// The failed checks, in boot order with the speculation controls last, then those that could not be measured
/// (TASKS item 278) in a row of their own, and those that could not check what they are for in another. The row Network
/// says why that was so for the network card's (TASKS item 288). The keyboard's has no row above, so its reason stands
/// beside its name, and what to do stands under it where the result asks for a new start ([`AGAIN_TEXT`]; TASKS item
/// 429). In [`FAILURES`] rows at most, beside those two. Two failed checks have a text
/// ([`explanation`]), and so does a check not measured ([`UNMEASURED_TEXT`]); each is left out when more than two
/// checks failed or could not be measured, and where `give` says it gives way.
fn failures(
    page: &mut Page,
    tally: Tally,
    found: Found,
    known: Known,
    give: GiveWay,
) -> fmt::Result {
    let count = tally.failures().count();
    let unmeasured = tally.unmeasured_ones().count();
    let texts = count + unmeasured <= 2;
    let named = named(tally, give);
    for proof in in_page_order(tally).take(named) {
        // Each failure that this machine expects keeps its mark and its machine's text (TASKS item 282).
        let by = expected_here(proof, tally, found, known);
        page.write_str("  FAILED: ")?;
        failure_row(page, proof, by)?;
        page.write_str("\n")?;
        let gives_way = if by.is_some() {
            give.expected_texts
        } else {
            give.other_texts
        };
        if texts
            && !gives_way
            && let Some(text) = explanation(proof, by, known.controls)
        {
            write_rows(page, "    ", "    ", text)?;
        }
    }
    if named < count {
        writeln!(
            page,
            "  And {} more FAILED. The end of the full record names them all.",
            count - named
        )?;
    }
    nothing_to_test(page, tally, give)?;
    if unmeasured != 0 {
        page.write_str("  NOT MEASURED: ")?;
        for (at, proof) in tally.unmeasured_ones().enumerate() {
            if at != 0 {
                page.write_str(", ")?;
            }
            page.write_str(proof.name())?;
        }
        page.write_str("\n")?;
        if texts && !give.unmeasured_text {
            write_rows(page, "    ", "    ", UNMEASURED_TEXT)?;
        }
    }
    let mut before = "  NOT CHECKED: ";
    for proof in tally.unchecked_ones() {
        write!(page, "{before}{}", proof.name())?;
        if proof == Proof::Keyboard
            && let Some(why) = why_unchecked(proof)
        {
            write!(page, " ({why})")?;
        }
        before = ", ";
    }
    if before != "  NOT CHECKED: " {
        page.write_str("\n")?;
    }
    if starts_again(tally, found, known) {
        write_rows(page, "    ", "    ", AGAIN_TEXT)?;
    }
    Ok(())
}

/// The checks that had nothing to test, in the HCI Architect's words (TASKS item 430): first those that should have had
/// something, in capitals, since they need attention, then the expected ones, a row each with its reason.
fn nothing_to_test(page: &mut Page, tally: Tally, give: GiveWay) -> fmt::Result {
    let unexpected = unexpected_empty_names(tally).count();
    if unexpected != 0 {
        let names = unexpected_empty_names(tally).take(give.empty_names);
        write_names(page, EMPTY_NAMES, names)?;
        if give.empty_names < unexpected {
            let more = unexpected - give.empty_names;
            writeln!(
                page,
                "    and {more} more. The end of the full record names them all."
            )?;
        }
        if !give.unmeasured_text {
            write_rows(page, "    ", "    ", MISSING_TEXT)?;
        }
    }
    if !give.expected_empty {
        for row in LISTED {
            if tally.expected_empty(row.proof, LISTED).is_some() {
                writeln!(
                    page,
                    "  Nothing to test: {} ({})",
                    row.proof.name(),
                    row.words
                )?;
            }
        }
    }
    Ok(())
}

/// What the last page says under the checks that had nothing to test where they should have had something (TASKS item
/// 430, in the HCI Architect's words). One row serves all the names, so it speaks of both reasons. The record tells them
/// apart ([`why_empty`]).
pub const MISSING_TEXT: &str =
    "What this needs is missing or did not work. This machine should have it.";

/// How the record's line begins that has the last page's result ([`write_recorded`]).
pub const RECORDED: &str = "intuence-kernel: alpha: RESULT: ";

/// How the record's line begins that has one of the last page's failure rows, with its text where it has one (TASKS item
/// 264), one line for each failed check ([`write_recorded`]). Above the largest screen that shows the pages, the
/// kernel's lines are the screen, and these lines say there why the result is what it is.
pub const RECORDED_FAILED: &str = "intuence-kernel: alpha: FAILED: ";

/// How the record's line begins that names each part of the machine that did not work or was not tested: the disk, the
/// network, the picture and [`Others`]. The record has it only if there is one ([`write_recorded`]).
pub const RECORDED_PARTS: &str = "intuence-kernel: alpha: did not work, or was not tested: ";

/// How the record's line begins that names each check that could not be measured (TASKS item 278). The record has it
/// only if there is one ([`write_recorded`]).
pub const RECORDED_UNMEASURED: &str = "intuence-kernel: alpha: not measured: ";

/// How the record's line begins that names a check that could not check what it is for, and says why
/// ([`why_unchecked`]): a line for each ([`write_recorded`]; TASKS item 429). The start files print them.
pub const RECORDED_UNCHECKED: &str = "intuence-kernel: alpha: not checked: ";

/// How the record's line begins that names a check that had nothing to test, and says why in brackets: a line for each,
/// with one beginning for the expected ones and the others ([`write_recorded`]; TASKS item 430). The start files print
/// them.
pub const RECORDED_EMPTY: &str = "intuence-kernel: alpha: nothing to test: ";

/// What stands in those brackets for a check that should have had something to test, where the kernel has read that a
/// thing is not there.
pub const SOMETHING_MISSING: &str = "something it needs is missing";

/// The same where the thing is there and did not work, or the kernel cannot know which of the two it was.
pub const SOMETHING_DID_NOT_WORK: &str = "something it needs did not work";

/// What stands in those brackets for `proof`, which had nothing to test because of `why` (ADR-0013 Amendment 6 asks for
/// both reasons, word for word). One that the list expects for this very reason has the words of its row there
/// (`bootproof::EXPECTED_EMPTY_IN_THE_ALPHA`).
#[must_use]
pub fn why_empty(proof: Proof, why: Why) -> &'static str {
    LISTED
        .iter()
        .find(|row| row.proof == proof && row.why == why)
        .map_or(
            match why {
                Why::Missing => SOMETHING_MISSING,
                Why::DidNotWork => SOMETHING_DID_NOT_WORK,
            },
            |row| row.words,
        )
}

/// The record's line for a person who may have pressed a key, where the result ends with [`AGAIN`] (TASKS item 429, in
/// the HCI Architect's words). It begins with "if" because the kernel does not know who sent the keys, nor whether this
/// start has a window.
pub const RECORDED_AGAIN: &str = "intuence-kernel: alpha: if a key was pressed, that is no fault: please start it again, and press no key until the typing program comes";

/// What the last page and the start files say under the keyboard's check where the result ends with [`AGAIN`] (TASKS
/// items 429 and 444, in the HCI Architect's words). The program that a person types into rests on that check, so it
/// did not start then ([`Became::kept_from_starting`]).
pub const AGAIN_TEXT: &str = "\
If you pressed keys, that is no fault. The typing program did not start.
Please start again, and press no key until that program comes.";

/// What the last page and the start files say under the checks that could not be measured (TASKS item 278). Only
/// what is true (the Founder session's amendment A, owner item 478): why it was not measured, that it is not
/// counted as passed, and what may measure it.
pub const UNMEASURED_TEXT: &str = "\
The computer had too much else to do at the time to measure this check.
It is not counted as passed. A start on an idle computer may measure it.";

/// [`REPORT`] for the texts that end with it, which are whole ones: then every other build of the kernel keeps its
/// bytes.
macro_rules! report {
    () => {
        "Please report it."
    };
}

/// How a result ends that the person is asked to report.
pub const REPORT: &str = report!();

/// [`AGAIN`] for the text that ends with it, as [`REPORT`] has it.
macro_rules! again {
    () => {
        "Please start it again."
    };
}

/// How a result ends after keys kept coming while the keyboard was checked, where nothing else is wrong
/// ([`starts_again`]). No other result ends so.
pub const AGAIN: &str = again!();

/// How a result ends whose every failure is expected on the machine that this is.
pub const EXPECTED: &str = "as expected here.";

/// Whether `result` is one of the two that ask for nothing, no report and no new start: "all 84 checks passed.", and one
/// that ends with [`EXPECTED`]. A cut one is neither, not even one that is cut behind "83 of 84 checks passed."
#[must_use]
pub fn is_good(result: &str) -> bool {
    let all = result.strip_prefix("all ");
    result.ends_with(EXPECTED) || all.is_some_and(|rest| rest.ends_with(" checks passed."))
}

/// The last page's result as a line of the record: the same sentence, by the same function, for a person who has no
/// window to read it in, or none any more. Under it each failure's row ([`RECORDED_FAILED`]), each check that had
/// nothing to test ([`RECORDED_EMPTY`]), the parts that did not work ([`RECORDED_PARTS`]), and the checks not measured
/// and not checked. The start files print the result, the parts, the checks that had nothing to test and those not
/// checked.
///
/// # Errors
///
/// What `out` returns.
pub fn write_recorded(
    out: &mut impl Write,
    tally: Tally,
    found: Found,
    known: Known,
) -> fmt::Result {
    out.write_str(RECORDED)?;
    result(out, tally, found, known)?;
    out.write_str("\n")?;
    // Every failure's row, with its text, which the record has room for wherever the page gave way (TASKS item 264).
    for proof in in_page_order(tally) {
        let by = expected_here(proof, tally, found, known);
        out.write_str(RECORDED_FAILED)?;
        failure_row(out, proof, by)?;
        if let Some(text) = explanation(proof, by, known.controls) {
            out.write_str(".")?;
            for row in text.lines() {
                out.write_str(" ")?;
                for (at, part) in row.split(NAME).enumerate() {
                    if at != 0 {
                        out.write_str(PUBLIC_NAME)?;
                    }
                    out.write_str(part)?;
                }
            }
        }
        out.write_str("\n")?;
    }
    for (proof, why) in tally.empty_ones() {
        let words = why_empty(proof, why);
        writeln!(out, "{RECORDED_EMPTY}{} ({words})", proof.name())?;
    }
    let mut before = RECORDED_PARTS;
    for part in not_worked(tally, found) {
        write!(out, "{before}{part}")?;
        before = ", ";
    }
    if before != RECORDED_PARTS {
        out.write_str("\n")?;
    }
    let mut before = RECORDED_UNMEASURED;
    for proof in tally.unmeasured_ones() {
        write!(out, "{before}{}", proof.name())?;
        before = ", ";
    }
    if before != RECORDED_UNMEASURED {
        out.write_str("\n")?;
    }
    for proof in tally.unchecked_ones() {
        write!(out, "{RECORDED_UNCHECKED}{}", proof.name())?;
        if let Some(why) = why_unchecked(proof) {
            write!(out, " ({why})")?;
        }
        out.write_str("\n")?;
    }
    if starts_again(tally, found, known) {
        writeln!(out, "{RECORDED_AGAIN}")?;
    }
    Ok(())
}

/// The parts that failed or were not tested. The tally alone does not say it: the disk can be one that nothing may be
/// written to, some of the parts are no check's own, and the picture comes after the verdict. The package's machine has
/// them all, so there it is a fault.
fn not_worked(tally: Tally, found: Found) -> impl Iterator<Item = &'static str> {
    [
        (
            "disk",
            tally.passed(Proof::Nvme) && found.disk == Disk::Written,
        ),
        (
            "network",
            tally.passed(Proof::NetworkCard) && found.network_card,
        ),
        // A person took the screen back with the keys: that is no fault.
        (
            "picture",
            matches!(found.picture, Picture::Worked | Picture::TakenBack),
        ),
    ]
    .into_iter()
    .chain(found.others.named())
    .filter_map(|(name, worked)| (!worked).then_some(name))
}

/// The machine by which a failure may be called expected here, unless something takes every mark away (TASKS items 253
/// and 282): a part that did not work, among them those of the package's whole machine, or a check that did not run.
/// A fact that was never collected leaves `known` expecting nothing. Another failure, or a check that could not be
/// measured, takes no mark away. A check that could not check what it is for does: the network card's comes to that on a
/// network that is not QEMU's own, and then the package's whole machine was not there (TASKS item 288). The keyboard's
/// does not, where it is all that is wrong ([`starts_again`]; TASKS item 429). A check that had nothing to test, and
/// should have had something, takes them away too: the whole machine was not there either (TASKS item 430).
fn marked_by(tally: Tally, found: Found, known: Known) -> Option<Host> {
    let whole = not_worked(tally, found).next().is_none()
        && tally.unchecked_ones().next().is_none()
        && tally.unexpected_empty_ones(LISTED).next().is_none()
        && Proof::ALL.iter().all(|&proof| tally.ran(proof));
    (whole || starts_again(tally, found, known)).then_some(known.host)
}

/// Whether the keyboard's check, in whose every try keys came, is all that keeps the result from being a good one
/// (TASKS item 429, the HCI Architect's rule). Then the person is asked to start the system again, and not to report
/// it. Beside anything else, that check asks for a report, as the network card's does.
fn starts_again(tally: Tally, found: Found, known: Known) -> bool {
    let mut unchecked = tally.unchecked_ones();
    unchecked.next() == Some(Proof::Keyboard)
        && unchecked.next().is_none()
        && tally.unmeasured_ones().next().is_none()
        && tally.unexpected_empty_ones(LISTED).next().is_none()
        && not_worked(tally, found).next().is_none()
        && Proof::ALL.iter().all(|&proof| tally.ran(proof))
        && tally.failures().all(|proof| known.expects(proof))
}

/// The machine by which `proof`, which failed, is expected here, if it is (TASKS item 282).
fn expected_here(proof: Proof, tally: Tally, found: Found, known: Known) -> Option<Host> {
    marked_by(tally, found, known).filter(|_| known.expects(proof))
}

/// Whether every check ran, and whatever did not pass is expected here: each failure by the machine that this is, and
/// each check that had nothing to test by the list (TASKS item 430). Everything else worked: a check that could not be
/// measured did not (TASKS item 278), nor one that could not check what it is for (TASKS item 288). Only then is the
/// result a good one.
fn as_expected(tally: Tally, found: Found, known: Known) -> bool {
    let nothing_failed =
        tally.failures().next().is_none() && Proof::ALL.iter().all(|&proof| tally.ran(proof));
    not_worked(tally, found).next().is_none()
        && tally.unmeasured_ones().next().is_none()
        && tally.unchecked_ones().next().is_none()
        && tally.unexpected_empty_ones(LISTED).next().is_none()
        && (nothing_failed || known.explains(tally))
}

/// Whether the result says in brackets which of the checks with nothing to test are expected here. Beside a check not
/// checked, or one that did not run, it does not, as for the failures, since the sentence would take a third row (the
/// HCI Architect's words for TASKS item 430).
fn names_the_expected_empty(tally: Tally, found: Found, known: Known) -> bool {
    Proof::ALL.iter().all(|&proof| tally.ran(proof))
        && (tally.unchecked_ones().next().is_none() || starts_again(tally, found, known))
}

/// The result in one sentence: how many checks passed, and what a person is to think of the others, or of the parts
/// that did not work where every check passed.
///
/// A check that could not be measured is counted apart, never as passed, and asks for a report (TASKS item 278). So is
/// one that could not check what it is for, after those, and before those that did not run (TASKS item 288). If that is
/// the keyboard's, and nothing else is wrong, the result asks for a new start instead (TASKS item 429).
///
/// A check that had nothing to test is counted apart too, after the failed ones and never as passed (TASKS item 430). It
/// asks for a report unless the list expects it.
fn result(out: &mut impl Write, tally: Tally, found: Found, known: Known) -> fmt::Result {
    let total = Proof::ALL.len();
    let ran = Proof::ALL.iter().filter(|&&p| tally.ran(p)).count();
    // Counted one by one, and never as what the others leave.
    let passed = Proof::ALL.iter().filter(|&&p| tally.passed(p)).count();
    let failed = tally.failures().count();
    let empty = tally.empty_ones().count();
    let unexpected = tally.unexpected_empty_ones(LISTED).count();
    let unmeasured = tally.unmeasured_ones().count();
    let unchecked = tally.unchecked_ones().count();
    // How it ends if a part did not work, where no check is a reason to report.
    let but = if found.picture == Picture::Failed {
        Some(concat!(", but the picture FAILED. ", report!()))
    } else if not_worked(tally, found).next().is_some() {
        Some(concat!(", but a part was not tested. ", report!()))
    } else {
        None
    };
    if passed == total {
        write!(out, "all {total} checks passed")?;
        return out.write_str(but.unwrap_or("."));
    }
    write!(out, "{passed} of {total} checks passed. ")?;
    let good = as_expected(tally, found, known);
    // The failures that this machine expects, named in brackets where the result asks for a report (TASKS item 282).
    let expected = tally
        .failures()
        .filter(|&proof| expected_here(proof, tally, found, known).is_some())
        .count();
    let mut comma = "";
    if failed != 0 {
        write!(out, "{failed} FAILED")?;
        if !good && expected == failed {
            out.write_str(" (expected here)")?;
        } else if !good && expected != 0 {
            write!(out, " ({expected} of them expected here)")?;
        }
        comma = ", ";
    }
    if empty != 0 {
        let joined = if good && failed != 0 { " and " } else { comma };
        write!(out, "{joined}{empty} had {NOTHING_TO_TEST}")?;
        if !good && names_the_expected_empty(tally, found, known) {
            if unexpected == 0 {
                out.write_str(" (expected here)")?;
            } else if unexpected != empty {
                write!(out, " ({} of them expected here)", empty - unexpected)?;
            }
        }
        comma = ", ";
    }
    if unmeasured != 0 {
        write!(out, "{comma}{unmeasured} {NOT_MEASURED}")?;
        comma = ", ";
    }
    if unchecked != 0 {
        write!(out, "{comma}{unchecked} {NOT_CHECKED}")?;
        comma = ", ";
    }
    if ran != total {
        write!(out, "{comma}{} did not run", total - ran)?;
    }
    // Every check that did not pass had nothing to test, as expected.
    let only_expected_empty = passed + empty == total && unexpected == 0;
    out.write_str(if good {
        ", as expected here."
    } else if starts_again(tally, found, known) {
        concat!(". ", again!())
    } else {
        but.filter(|_| only_expected_empty)
            .unwrap_or(concat!(". ", report!()))
    })
}

/// How the last page's row on the picture begins. The program that a person types into has its row right under it.
const PICTURE_ROW: &str = "  Picture    ";

/// The last page: what the checks came to, what worked, what failed and whether that is expected on the machine
/// that is `known`, and how to leave.
///
/// Where it would pass [`LAST_ROWS`], it is drawn again with more given way ([`GiveWay`]), until it fits.
///
/// # Errors
///
/// None, as for [`write_first`].
pub fn write_last(page: &mut Page, tally: Tally, found: Found, known: Known) -> fmt::Result {
    write_last_with(page, tally, found, known, None)
}

/// [`write_last`] of a start in which the program that a person types into has a row (TASKS item 444): `row` stands
/// right under the one on the picture.
///
/// # Errors
///
/// None, as for [`write_first`].
pub fn write_last_with(
    page: &mut Page,
    tally: Tally,
    found: Found,
    known: Known,
    row: Option<Row>,
) -> fmt::Result {
    write_last_within(page, tally, found, known, row, LAST_ROWS).map(|_| ())
}

/// Writes `row` on a last page that stands already: into the empty row right under the rows of what worked, and no
/// other row moves for it (TASKS item 444; the HCI Architect's condition). Whether it did: a page that has a row on the
/// program keeps that one, since the first that comes stays.
///
/// The kernel can need longer for its count of the program's memory than the page may wait.
pub fn write_late(page: &mut Page, row: Row) -> bool {
    let below = (0..ROWS)
        .zip(&page.cells)
        .skip_while(|(_, cells)| !cells.starts_with(PICTURE_ROW.as_bytes()));
    let mut empty = None;
    for (at, cells) in below {
        if cells.starts_with(Row::NAME.as_bytes()) {
            return false;
        }
        if cells.iter().all(|&cell| cell == b' ') {
            empty = Some(at);
            break;
        }
    }
    let Some(empty) = empty else {
        return false;
    };
    let end = (page.row, page.column);
    (page.row, page.column) = (empty, 0);
    let written = write_rows(page, Row::NAME, "", row.text());
    (page.row, page.column) = end;
    written.is_ok()
}

/// [`write_last_with`] in `rows` rows at most, as far as giving way can make it fit; with what gave way.
fn write_last_within(
    page: &mut Page,
    tally: Tally,
    found: Found,
    known: Known,
    row: Option<Row>,
    rows: usize,
) -> Result<GiveWay, fmt::Error> {
    let mut give = GiveWay::NOTHING;
    loop {
        page.clear();
        write_last_as(page, tally, found, known, row, give)?;
        if page.rows() <= rows && !page.lost() {
            return Ok(give);
        }
        match give.next(tally) {
            Some(next) => give = next,
            None => return Ok(give),
        }
    }
}

/// The last page with `give` as far as it goes.
fn write_last_as(
    page: &mut Page,
    tally: Tally,
    found: Found,
    known: Known,
    row: Option<Row>,
    give: GiveWay,
) -> fmt::Result {
    title(page, STAGE, VERSION)?;
    page.write_str("  RESULT: ")?;
    let mut sentence = Sentence::new();
    result(&mut sentence, tally, found, known)?;
    write_wrapped(page, "          ", &sentence)?;
    writeln!(
        page,
        "\n\n  {PUBLIC_NAME} has started, checked itself and finished."
    )?;
    // A check that had nothing to test found no such device, whatever else is said of it (TASKS item 430).
    let had_one = |proof| tally.empty(proof).is_none();
    let disk = if had_one(Proof::Nvme) {
        found.disk
    } else {
        Disk::None
    };
    let disk = match disk {
        Disk::Written => "Worked. Test data was written to a virtual disk and read back.",
        Disk::ReadOnly => "Read only. It is not a prepared test disk, so nothing was written.",
        Disk::None => "Not tested. No disk of a kind it knows was found.",
    };
    let network = if found.network_card && had_one(Proof::NetworkCard) {
        "Worked. It got a small file, from QEMU and not the internet."
    } else {
        "Not tested. No network card of a kind it knows was found."
    };
    let picture = match found.picture {
        Picture::Worked => "Worked. A test program drew the picture you saw.",
        Picture::NotRun => NOT_RUN,
        Picture::NotTested => "Not tested. It has no screen that this picture can be drawn on.",
        Picture::Failed => WENT_ON_WITHOUT,
        Picture::TakenBack => "Ended early from the keyboard. That is no fault.",
    };
    let programs = answer(
        tally,
        Proof::RustProgram,
        "Worked. Programs that broke a memory rule on purpose were ended.",
        WENT_ON_WITHOUT,
    );
    let isolation = answer(
        tally,
        Proof::IsolationExample,
        "Worked. One example program could not change another's memory.",
        SHOWED_WRONG,
    );
    let messages = answer(
        tally,
        Proof::MessagesExample,
        "Worked. Two example programs talked, and every answer was right.",
        SHOWED_WRONG,
    );
    let disk = answer(tally, Proof::Nvme, disk, WENT_ON_WITHOUT);
    let network = if tally.unchecked(Proof::NetworkCard) {
        NOT_QEMUS_NETWORK
    } else {
        answer(tally, Proof::NetworkCard, network, WENT_ON_WITHOUT)
    };
    for (name, text) in [
        ("  Programs   ", programs),
        ("  Isolation  ", isolation),
        ("  Messages   ", messages),
        ("  Disk       ", disk),
        ("  Network    ", network),
        (PICTURE_ROW, picture),
    ] {
        write_rows(page, name, "             ", text)?;
    }
    // The program that a person types into has a row only where something went wrong (TASKS item 444).
    if let Some(row) = row {
        write_rows(page, Row::NAME, "             ", row.text())?;
    }
    // Too little memory for the checks, where a check failed that this machine does not expect (TASKS item 264): the
    // boot's last word on memory, as the record's own line on it has it (`bootproof::write_short_memory`).
    if let Some(short) = found.memory
        && fails_unexpectedly(tally, found, known)
    {
        let mut sentence = Sentence::new();
        write!(
            sentence,
            "Too little: {} MiB free as the checks began, and they need {} MiB.",
            short.free_mib(),
            Shortfall::need_mib()
        )?;
        page.write_str("  Memory     ")?;
        write_wrapped(page, "             ", &sentence)?;
        page.write_str("\n")?;
    }
    let list = tally.failures().next().is_some()
        || tally.empty_ones().next().is_some()
        || tally.unmeasured_ones().next().is_some()
        || tally.unchecked_ones().next().is_some();
    if list {
        page.write_str("\n")?;
        failures(page, tally, found, known, give)?;
    }
    if !(list && give.gap) {
        page.write_str("\n")?;
    }
    writeln!(
        page,
        "  The full record is in {LOG_FILE}, in the folder you unpacked."
    )?;
    // Whether the record says so is the verdict's own rule. An expected check with nothing to test is no reason for it
    // (TASKS item 430).
    let degraded = tally.is_degraded(LISTED);
    if degraded && (as_expected(tally, found, known) || starts_again(tally, found, known)) {
        page.write_str("  It calls this result \"degraded\", because not every check passed.\n")?;
    } else if degraded {
        page.write_str(
            "  It calls this result \"degraded\". START-HERE.txt says how to report it.\n",
        )?;
    } else if not_worked(tally, found).next().is_some() {
        page.write_str("  START-HERE.txt says how to report it.\n")?;
    }
    write!(
        page,
        "  To leave, close this window. If you are asked whether to quit, say yes.
{FULL_SCREEN}
  NEVER use this version for real data.
"
    )
}

#[cfg(test)]
mod tests;
