//! The developer alpha's screen (`--cfg intuence_alpha`; TASKS item 255): its pages are what a person sees, and
//! the boot log is drawn as ever, into memory nobody sees, until something ends the boot.
//!
//! **Two pictures.** The console draws the log where every other build draws it, at the same size and by the
//! same code, but into [`LOG`] and not on the screen. So each of its checks runs as it does in every build, and
//! the log on the serial port is the same. The pages (`crate::alpha_page`) are drawn on the screen itself by
//! the boot flow alone, a cell at a time and only the cells that changed: as a check ends
//! ([`recorded`], from `Tally::record`), while the keyboard's check waits for a person to let go of the keys
//! ([`first_page`]; TASKS item 429), and once the boot has ended ([`finished`]).
//!
//! **After the checks the boot goes on** (ADR-0021 Amendment 2; TASKS item 444): the program that a person types into
//! starts behind the record's last line about them, and the last page comes once it has ended ([`LastPage`]).
//!
//! **The log is there from its first line.** [`LOG`] is in the kernel's image, not allocated, so the console
//! draws into it as soon as it has a screen, and none of the kernel's lines is ever seen under a page.
//!
//! **A failure is never hidden** ([`reveal`]). A panic, an exception that ends the boot, a refused boot, and
//! every other end that comes before the last page copy the log to the screen: the person sees what any other
//! build shows there, and every line after that goes to the screen. The last report stopped the other processors
//! first and went out on the serial port first (`crate::last_report`). The copy takes no lock and allocates
//! nothing, and is begun once in a boot: a fault inside it ends as a fault in any report does. One case leaves the
//! page, with no X for it: a report that fails in its turn on a processor that has no number yet, since the
//! second failure ends in the framework (`intuence_frame::stop::claim`). The record on the serial port has what it
//! had said.
//!
//! **While a process has the display,** or may still reach it, nothing here touches it, as the console does not
//! ([`crate::console::LENDING`]). Its picture is gone from the screen with the page drawn next, which is then
//! drawn whole. Only the boot flow lends the display in this kernel, and only the boot flow draws a page, so none
//! is lent while a page is drawn. A second lender would need a lock here.
//!
//! **What the log says of drawing** is of memory in this build, not of a screen: the times and sections in the
//! lines of `console::prove_sections` are [`LOG`]'s.
//!
//! **Which screens.** One of at most [`LARGEST`] pixels on which a page fits. Any other shows the log, as every
//! other build does.
#![forbid(unsafe_code)]

use core::fmt::Write;
use core::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, Ordering};

use intuence_frame::cpu::{self, CpuIndex};
use intuence_frame::display::{Drawing, FramebufferMemory};
use intuence_frame::once::SetOnce;
use intuence_frame::random::StackValue;
use intuence_frame::speculation;
use intuence_frame::trap::Pinned;
use intuence_version::{STAGE, Stage, VERSION};

use crate::alpha_page::{
    self, Became, COLUMNS, Controls, Disk, Filter, Found, Host, Known, Others, PAGE_STAYS_SECONDS,
    Page, ROWS, Row, Stopped,
};
use crate::bootproof::Tally;
use crate::console::{self, Console, Held, LENDING};
use crate::fbconsole::{PixelSink, Screen};
use crate::first_file::{self, Waiting};
use crate::virtionet::Network;
use crate::{acpi, firmware};

/// What the kernel that is built for tests alone says before its first check (`--cfg intuence_open_record`; TASKS item
/// 444). It is the package's kernel in everything but two things: its record stays open behind the last line about the
/// checks ([`Console::end_the_record`]), and it says how long and how deep its last steps went. No package holds it,
/// and the build looks for `open record build` in what it packs.
#[cfg(intuence_open_record)]
pub(crate) const OPEN_RECORD: &str = "intuence-kernel: alpha: open record build: for tests alone";

/// The pages' first row has words for an alpha and for a build that is none, and room for a version of at most
/// [`alpha_page::LONGEST_VERSION`] characters (TASKS item 403). Any other build is refused here, when it is compiled.
const _: () = {
    assert!(
        !matches!(STAGE, Stage::Release),
        "a release has no words for the pages' first row yet: the owner decides them first (TASKS item 403)"
    );
    assert!(
        matches!(STAGE, Stage::Alpha(_)) || VERSION.len() <= alpha_page::LONGEST_VERSION,
        "the version is too long for the pages' first row (TASKS item 403)"
    );
};

/// The largest screen that shows the pages: its width and its height. [`LOG`] has a word for each pixel.
const LARGEST: (u32, u32) = (1280, 800);
/// The pixels of the largest screen.
const PIXELS: usize = LARGEST.0 as usize * LARGEST.1 as usize;

/// The log's picture: 4 MB, in this build alone.
static LOG: [AtomicU32; PIXELS] = [const { AtomicU32::new(0) }; PIXELS];

/// What the screen shows: the log, and there are no pages in this boot.
const TODAYS: u8 = 0;
/// The pages.
const PAGES: u8 = 1;
/// The log, since something ended the boot ([`reveal`]).
const REVEALED: u8 = 2;
/// One of these three.
static SHOWS: AtomicU8 = AtomicU8::new(TODAYS);

/// The screen as the pages use it, if it shows them.
static PAGE: SetOnce<(Screen, FramebufferMemory)> = SetOnce::new();
/// What each cell of the pages shows.
static CELLS: [AtomicU8; COLUMNS * ROWS] = [const { AtomicU8::new(0) }; COLUMNS * ROWS];
/// The loans of the display there had been when a page was last drawn whole, and one; 0 before that.
static WHOLE_AT: AtomicU64 = AtomicU64::new(0);
/// Whether there was a network card to test.
static NETWORK_CARD: AtomicBool = AtomicBool::new(false);
/// Who runs this machine.
static HOST: SetOnce<Host> = SetOnce::new();
/// What its processors have of the speculation controls, once all have started.
static CONTROLS: SetOnce<Controls> = SetOnce::new();
/// Whether a second processor has started.
static SECOND: AtomicBool = AtomicBool::new(false);
/// What its filter for the I/O APIC's interrupts did.
static FILTER: SetOnce<Filter> = SetOnce::new();

/// Pixels written to the screen in one stretch with interrupts off: what the console writes in one.
const SECTION: u32 = 256;

/// What the console draws on.
#[derive(Debug)]
pub(crate) enum Surface<'d, 'a> {
    /// The screen itself, through a drawing that is fenced when it ends.
    Screen(&'d mut Drawing<'a>),
    /// [`LOG`].
    Log,
}

impl PixelSink for Surface<'_, '_> {
    fn write32(&mut self, offset: usize, value: u32) {
        match self {
            Self::Screen(drawing) => drawing.write32(offset, value),
            Self::Log => {
                if let Some(word) = LOG.get(offset / 4) {
                    word.store(value, Ordering::Relaxed);
                }
            }
        }
    }
}

/// The console has found that it can draw on `screen`: from here on it draws the log elsewhere, and the first
/// page is on the screen, if it can be. Called once, by the boot flow, before the console's first line on it.
pub(crate) fn begin(screen: Screen, memory: FramebufferMemory) {
    // Who runs this machine, on every screen: the result names a failure that this machine expects whether or not the
    // pages are shown (TASKS item 264; QA's test D9 at 1920 by 1080, where it did not).
    let _ = HOST.set(Host::of(cpu::cpuid));
    if screen.width() <= LARGEST.0
        && screen.height() <= LARGEST.1
        && let Some(page) = screen.for_page(COLUMNS as u32, ROWS as u32)
        && PAGE.set((page, memory)).is_ok()
    {
        SHOWS.store(PAGES, Ordering::Release);
        recorded(Tally::new());
    }
}

/// Runs `draw` on what the console draws on now, in place of the screen: the screen through a
/// drawing that borrows `held` and is fenced when `draw` returns, or the log.
pub(crate) fn drawn_on<H: ?Sized, R>(
    (screen, memory): (Screen, FramebufferMemory),
    held: &mut H,
    draw: impl FnOnce(&Screen, &mut Surface<'_, '_>) -> R,
) -> R {
    if SHOWS.load(Ordering::Acquire) == PAGES {
        draw(&screen.packed(), &mut Surface::Log)
    } else {
        memory.drawing_while(held, |drawing| draw(&screen, &mut Surface::Screen(drawing)))
    }
}

/// What is known of this machine by now, with what its processors have of the `controls`.
fn known(controls: Option<Controls>) -> Known {
    Known::of(HOST.get().copied(), controls, FILTER.get().copied())
}

/// The processors `cpus` have started, and each has recorded what it has of the speculation controls: it must be
/// every processor that the kernel has a place for.
pub(crate) fn started(cpus: &[CpuIndex]) {
    SECOND.store(cpus.len() >= 2, Ordering::Relaxed);
    let each = cpus.iter().map(|cpu| speculation::recorded(cpu.get()));
    let _ = CONTROLS.set(Controls::of_all(each, cpu::count()));
}

/// The check of the filter for the I/O APIC's interrupts has ended, and what it saw ([`Filter::of`]).
pub(crate) fn filter(other: bool, stopped: [Stopped; 2]) {
    let _ = FILTER.set(Filter::of(other, stopped));
}

/// A check has ended, and `tally` holds what it came to: its mark is on the first page. Until all processors have
/// started, the boot processor stands for them: it has recorded its controls before the first check ends.
pub(crate) fn recorded(tally: Tally) {
    first_page(tally, false);
}

/// Draws the first page as it is with `tally`, and with the row that asks for all keys to be let go
/// ([`alpha_page::LET_GO`]) if `let_go`. The keyboard's check calls it too while it waits for the keys between two of
/// its tries, since the program that it had lent the screen left it black (TASKS item 429).
pub(crate) fn first_page(tally: Tally, let_go: bool) {
    let boot = || Controls::of(speculation::recorded(CpuIndex::BOOT.get()));
    let controls = CONTROLS.get().copied().unwrap_or_else(boot);
    let mut page = Page::new();
    let _ = alpha_page::write_first(&mut page, tally, known(Some(controls)));
    if let_go {
        let _ = page.write_str(alpha_page::LET_GO);
    }
    draw(&page);
}

/// What the network card's check came to, for the last page.
pub(crate) fn network(found: Network) {
    NETWORK_CARD.store(found != Network::NothingToTest, Ordering::Relaxed);
}

/// What else of the package's machine was there for the checks, once they have all ended, on a machine whose disk came
/// to `disk`. Each is asked of what the check itself went by, since a check that leaves out a part passes with the
/// others, and the tally doesn't say which part that was.
fn others(disk: Disk, rsdp: u64) -> Others {
    let interrupted = |cpu| {
        let taken = crate::storage::CPU_INTERRUPTS.get(cpu);
        taken.is_some_and(|taken| taken.load(Ordering::Relaxed) != 0)
    };
    Others {
        protection: crate::iommu::translating() && crate::iommu::routes_ioapic_pins(),
        second_processor: SECOND.load(Ordering::Relaxed),
        device_interrupts: crate::irq::had_a_pin_to_route(),
        disk_interrupts: disk != Disk::Written || (0..cpu::count()).all(interrupted),
        firmware_tables: firmware_tables(rsdp),
        loader_value: intuence_frame::random::stack_value() == StackValue::Taken,
        record: console::uart_is_on(),
    }
}

/// Whether the firmware at `rsdp` gives every table without which a check has nothing to test, or leaves out a part, and
/// which the package's machine has: SRAT and SLIT with its two nodes of memory, the HPET's, an ACPI PM timer and a CMOS
/// clock in the FADT, and code that the interpreter ran.
fn firmware_tables(rsdp: u64) -> bool {
    let table = |signature| firmware::acpi_table(rsdp, signature);
    let fadt = table(b"FACP").ok().and_then(|t| acpi::parse_fadt(t).ok());
    let slit = table(b"SLIT").ok().and_then(|t| acpi::parse_slit(t).ok());
    table(b"SRAT").is_ok()
        && slit.is_some_and(|slit| slit.localities() == 2)
        && table(b"HPET").is_ok()
        && fadt.is_some_and(|fadt| fadt.pm_timer_port.is_some() && !fadt.cmos_rtc_absent)
        && crate::cpc::FOUND.get().is_some()
}

/// The first page has its last mark: it stays as it is for [`PAGE_STAYS_SECONDS`], where a person can see it (TASKS item
/// 426). The boot processor's scheduler has stopped, so there is nobody to yield to: this looks at the processor's time
/// counter alone, and takes the interrupts that wait, as between two sections of a page.
fn first_page_stays() {
    if !ours() {
        return;
    }
    let console = Console::boot_flow();
    let start = cpu::rdtsc();
    let ticks = crate::time::tsc_hz().wrapping_mul(PAGE_STAYS_SECONDS);
    while cpu::rdtsc().wrapping_sub(start) < ticks {
        console.pause();
    }
}

/// The last page, which stays. It is drawn from what the checks came to, and its row on the program that a person types
/// into can come later than the rest.
///
/// Drawing it takes no heap and no frame, so it changes nothing of the count of the program's memory.
pub(crate) struct LastPage {
    tally: Tally,
    found: Found,
    known: Known,
    page: Page,
    /// It is on the screen.
    stands: bool,
    /// The first row on the program that came. No other takes its place.
    row: Option<Row>,
}

impl LastPage {
    /// Whether it is on the screen.
    pub(crate) const fn stands(&self) -> bool {
        self.stands
    }

    /// Draws it, if the screen is the kernel's and shows the pages, with `row` or the row that came before. If it stands
    /// already, only a first row is added, and no other row moves.
    pub(crate) fn show(&mut self, row: Option<Row>) {
        let first = self.row.is_none() && row.is_some();
        self.row = self.row.or(row);
        if !ours() {
            return;
        }
        if !self.stands {
            let _ = alpha_page::write_last_with(
                &mut self.page,
                self.tally,
                self.found,
                self.known,
                self.row,
            );
            self.stands = true;
        } else if !first
            || !self
                .row
                .is_some_and(|row| alpha_page::write_late(&mut self.page, row))
        {
            return;
        }
        draw(&self.page);
    }
}

/// The size of the screen, if there is one that can be lent and that shows no pages: it is too small or too large for
/// them, and so for the program that a person types into (ADR-0021 Amendment 2, P1).
fn no_pages_on() -> Option<(u32, u32)> {
    let memory = crate::display::memory().ok()?;
    let pages = SHOWS.load(Ordering::Acquire) == PAGES;
    (!pages).then(|| (memory.width(), memory.height()))
}

/// Every check has ended: the first page stays a moment longer, then the picture is shown. The result goes into the
/// record, and then the record's last line about the checks ([`Console::end_the_record`]). `rsdp` is where the
/// firmware's tables are.
///
/// `program` is the one that a person types into, ready since its own check. It is started right after that line. Until
/// it draws, the first page stands again, and the last page comes once it has ended. If it isn't started, the record
/// says why before that line, the last page stands before it too, and a kernel thread gives the program up after it.
pub(crate) fn finished(
    flow: Pinned<'_>,
    com1: &mut Console,
    tally: Tally,
    rsdp: u64,
    program: Option<Waiting>,
) {
    first_page_stays();
    let picture = crate::frame_proof::show(flow, com1, tally);
    let disk = if crate::storage::geometry().is_none() {
        Disk::None
    } else if crate::storage::on_pattern_disk() && crate::storage::writable().is_some() {
        Disk::Written
    } else {
        Disk::ReadOnly
    };
    let found = Found {
        disk,
        network_card: NETWORK_CARD.load(Ordering::Relaxed),
        picture,
        others: others(disk, rsdp),
        memory: crate::kernel::shortfall(),
    };
    // Here the boot processor stands for no other.
    let known = known(CONTROLS.get().copied());
    let mut last = LastPage {
        tally,
        found,
        known,
        page: Page::new(),
        stands: false,
        row: None,
    };
    let kept = Became::kept_from_starting(tally, no_pages_on());
    match kept {
        Some(became) => last.show(became.row()),
        // The picture is over, and the program hasn't drawn yet.
        None => first_page(tally, false),
    }
    let _ = alpha_page::write_recorded(com1, tally, found, known);
    // Too little memory, where a check failed that this machine does not expect (TASKS item 264): never for the software
    // processor's expected X alone.
    let failed = alpha_page::fails_unexpectedly(tally, found, known);
    let _ = crate::bootproof::write_short_memory(com1, found.memory, failed);
    if let Some(became) = kept {
        let _ = writeln!(com1, "{}{became}", alpha_page::TYPING_PROGRAM);
    }
    com1.end_the_record();
    let Some(program) = program else {
        return;
    };
    if kept.is_none() {
        first_file::after_the_checks(flow, com1, program, &mut last);
    } else {
        first_file::not_started(flow, program);
    }
}

/// Whether the screen shows the pages, and nobody else has it.
fn ours() -> bool {
    SHOWS.load(Ordering::Acquire) == PAGES && LENDING.state().console_draws()
}

/// Draws what `page` has and the screen does not. The boot flow takes the interrupts that wait between two
/// sections, as between two sections of a line of the console's.
fn draw(page: &Page) {
    let Some(&(screen, memory)) = PAGE.get() else {
        return;
    };
    let console = Console::boot_flow();
    let mut go_on = || {
        console.pause();
        ours()
    };
    if !ours() {
        return;
    }
    let loans = crate::display::loans() + 1;
    // The fence rule (ADR-0021 Amendment 1): what was drawn is fenced when the closure returns, on
    // every way out of it, before the boot flow lets anything else draw.
    memory.drawing_while(&mut Held, |drawing| {
        if WHOLE_AT.load(Ordering::Relaxed) != loans {
            if !screen.blank(drawing, SECTION, &mut go_on) {
                return;
            }
            for cell in &CELLS {
                cell.store(b' ', Ordering::Relaxed);
            }
            WHOLE_AT.store(loans, Ordering::Relaxed);
        }
        let cells = (0..).zip(page.cells()).flat_map(|(row, cells)| {
            (0..)
                .zip(cells)
                .map(move |(column, &byte)| (column, row, byte))
        });
        for (shown, (column, row, byte)) in CELLS.iter().zip(cells) {
            if shown.load(Ordering::Relaxed) == byte {
                continue;
            }
            if !screen.put(drawing, (column, row), byte, SECTION, &mut go_on) {
                return;
            }
            shown.store(byte, Ordering::Relaxed);
        }
    });
}

/// Copies the log to the screen in place of the page, once in a boot, and has every later line drawn there.
/// The caller has said on the serial port, and so in the log, why the boot ends. Nothing happens if the screen
/// shows no pages, or if a process has it or may still reach it.
pub(crate) fn reveal() {
    // First, so that a fault in here does not begin it again.
    if SHOWS
        .compare_exchange(PAGES, REVEALED, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
        || !LENDING.state().console_draws()
    {
        return;
    }
    if let Some(&(screen, memory)) = PAGE.get() {
        // The copy is fenced when the closure returns (ADR-0021 Amendment 1, the fence rule).
        memory.drawing_while(&mut Held, |drawing| {
            screen.copy(drawing, |pixel| {
                LOG.get(pixel)
                    .map_or(0, |word| word.load(Ordering::Relaxed))
            });
        });
    }
}

/// For a refused boot, which says why and then calls [`reveal`]: the other processors are stopped, so that none
/// draws or goes on, without a word that another build does not say. `com1` waits for no lock for long from here.
pub(crate) fn stop_the_others(com1: &mut Console) {
    crate::cpu::without_interrupts_here(|here| {
        if let Ok(claim) = intuence_frame::stop::claim(here) {
            let _ = console::stop_for_report(claim);
        }
    });
    *com1 = Console::urgent();
}
