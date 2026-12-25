//! A boot of its own in which the last processor takes no interrupt while a proof takes its pages off every
//! processor: once in the TLB proof, and once in the kernel-half proof. A processor that takes no interrupt
//! does not answer the request to drop a translation. The boot passes only if each proof then fails in its
//! own words, keeps what the processor may still reach, and the machine goes on to the refusal that two
//! failed proofs of this kind end in.
//!
//! **The build.** This module is in the kernel only with `--cfg intuence_silent_cpu`, which `cargo xtask
//! boot-silent-cpu` gives into a target directory of its own. No other image holds it: the bench gate's F1
//! keeps the flag's name to its listed files, and F2 refuses this module's text, "silent processor boot",
//! in every image a normal build makes.
//!
//! **What happens,** on two processors, the same way in both proofs:
//!
//! - [`hold`] starts a thread on the last processor, which turns its interrupts off and says so.
//! - The proof takes its first page out of the tables, asks the processors, and gives up in time.
//! - The page is asked for once more ([`ask_further`]). It has left the tables, and the processor has still
//!   not answered, so that request must stall as well. After the TLB proof two pages of this module's own
//!   are asked for in the same way, with the full flush ([`ask_for_two`]).
//! - Once the proof has given its verdict, the thread is let go on, and the next proof begins only when it
//!   has ended ([`after_shootdown`], [`after_kernel_half`]). So the silence lasts as long as the proof
//!   does, however slow the machine is, and no other proof is measured beside it.
//!
//! **What is judged.** This module says how many of the stack region's slots the TLB proof has kept, that
//! the proof's own thread read all its pages after the verdict, how many further requests stalled, how many
//! slots of this module's own two pages were kept, and that a second probe page is refused. xtask judges
//! those lines, the two proofs' own, and the refusal.
#![forbid(unsafe_code)]

use core::fmt::Write as _;
use core::sync::atomic::{AtomicU64, Ordering};

use intuence_frame::stack::GuardablePage;

use crate::console::Console;
use crate::cpu::{self, CpuIndex};
use crate::vm::{KernelProbe, UnmapError};

/// The start of every line this build prints, which F2 looks for in every other image.
const LINE: &str = "intuence-kernel: silent processor boot";

/// What ends a line of this module that isn't as it must be.
const FAILED: &str = "; silent processor boot failed";

/// The two times that the processor is silent, in order.
pub(crate) const SHOOTDOWN: u64 = 1;
pub(crate) const KERNEL_HALF: u64 = 2;

/// How long the processor stays silent at most, if it is never let go on. Far above what either proof
/// needs to give up, which is its patience twice, and about a second for each further request.
const LIMIT_SECONDS: u64 = 60;

/// The pages of the TLB proof, each in a slot of its own, and its threads on two processors.
const PAGES: u64 = 3;
const THREADS: u64 = 1;

/// The further requests ([`ask_further`]) after the TLB proof has given up, one for its page and two for this
/// module's two pages, and after the kernel-half proof has, one for its page.
const FURTHER_SHOOTDOWN: u64 = 3;
const FURTHER_KERNEL_HALF: u64 = 1;

/// This module's own pages ([`ask_for_two`]), each in a slot of its own. They are dropped while no request for
/// them has completed, so their slots must be kept.
const OWN: usize = 2;

/// The last time ([`SHOOTDOWN`], [`KERNEL_HALF`]) for which the thread has turned its interrupts off, for
/// which it was let go on, for which it has turned them on again, and which the limit ended.
static SILENT: AtomicU64 = AtomicU64::new(0);
static LET_GO: AtomicU64 = AtomicU64::new(0);
static BACK: AtomicU64 = AtomicU64::new(0);
static LIMITED: AtomicU64 = AtomicU64::new(0);

/// How many further requests have stalled since the last line that said so.
static STALLED: AtomicU64 = AtomicU64::new(0);

/// The last processor's thread: takes no interrupt until it is let go on, or until the limit.
extern "sysv64" fn silent(time: u64) -> ! {
    let limit = crate::time::tsc_hz().saturating_mul(LIMIT_SECONDS);
    cpu::without_interrupts(|| {
        let start = cpu::rdtsc();
        SILENT.store(time, Ordering::Release);
        while LET_GO.load(Ordering::Acquire) < time {
            if cpu::rdtsc().wrapping_sub(start) >= limit {
                LIMITED.store(time, Ordering::Relaxed);
                break;
            }
            core::hint::spin_loop();
        }
    });
    crate::sched::finish(|| BACK.store(time, Ordering::Release))
}

/// Makes the last processor silent for the `time` given, and returns once it is.
pub(crate) fn hold(com1: &mut Console, cpus: &[CpuIndex], bsp: CpuIndex, tsc_hz: u64, time: u64) {
    let last = cpus
        .iter()
        .copied()
        .rfind(|&cpu| cpu != bsp)
        .filter(|&cpu| crate::sched::spawn(cpu, silent, time).is_ok());
    let is_silent = last.is_some()
        && crate::sched::wait_for_others(
            "the last processor to turn its interrupts off",
            || SILENT.load(Ordering::Acquire) >= time,
            tsc_hz,
            2000,
        );
    let _ = match last {
        Some(cpu) if is_silent => writeln!(
            com1,
            "{LINE}: CPU {cpu} takes no interrupt from here on, until this proof has given its verdict"
        ),
        _ => writeln!(
            com1,
            "{LINE}: no processor turned its interrupts off{FAILED}"
        ),
    };
}

/// Sends one more request with `unmap` while the processor is silent, and counts it if it stalls. Any other
/// answer would be wrong: a page that has left the tables is not gone before every processor has answered.
pub(crate) fn ask_further<T>(unmap: impl FnOnce() -> Result<T, UnmapError>) {
    if let Err(UnmapError::Stalled(_)) = unmap() {
        STALLED.fetch_add(1, Ordering::Relaxed);
    }
}

/// Asks twice for two pages of this module's own, with one full flush each time. The first request takes
/// them out of the tables, and the second finds them out. Both must stall, so both slots are kept for good.
fn ask_for_two() {
    let (Some(mut one), Some(mut two)) = (GuardablePage::new(), GuardablePage::new()) else {
        return;
    };
    let both = &mut [&mut one, &mut two];
    for _ in 0..2 {
        ask_further(|| GuardablePage::unmap_all(both));
    }
}

/// Lets the processor go on, and waits until its thread has ended. `false`, with a line that says why, if it
/// has not, or if the limit ended its silence, so that it may have answered before the verdict.
fn let_go(com1: &mut Console, tsc_hz: u64, time: u64) -> bool {
    LET_GO.store(time, Ordering::Release);
    let back = crate::sched::wait_for_others(
        "the last processor to turn its interrupts on again",
        || BACK.load(Ordering::Acquire) >= time,
        tsc_hz,
        2000,
    );
    if !back {
        let _ = writeln!(com1, "{LINE}: the processor did not come back{FAILED}");
        return false;
    }
    if LIMITED.load(Ordering::Relaxed) == time {
        let _ = writeln!(
            com1,
            "{LINE}: the limit of {LIMIT_SECONDS} s ended the silence, not the verdict: this machine is too slow for this boot{FAILED}"
        );
        return false;
    }
    true
}

/// After the TLB proof's verdict: its thread, which had not finished, now reads all its pages, and their slots
/// have been kept. So have those of this module's own pages.
pub(crate) fn after_shootdown(com1: &mut Console, tsc_hz: u64) {
    let kept = intuence_frame::stack::counts().lost;
    let (_, before) = crate::tlb::probed();
    ask_for_two();
    let own = intuence_frame::stack::counts().lost.saturating_sub(kept);
    let stalled = STALLED.swap(0, Ordering::Relaxed);
    let mut right = let_go(com1, tsc_hz, SHOOTDOWN);
    right &= crate::sched::wait_for_others(
        "the TLB proof's thread to read its pages",
        || crate::tlb::probed().0 == THREADS,
        tsc_hz,
        2000,
    );
    let (finished, reads) = crate::tlb::probed();
    right &= kept as u64 == PAGES && before == 0 && reads == PAGES;
    right &= stalled == FURTHER_SHOOTDOWN && own == OWN;
    let _ = writeln!(
        com1,
        "{LINE}: the TLB proof has given its verdict: {kept} stack slots kept for good; its threads had read {before} pages by then, and have read {reads} now that the processor is back; {finished} of {THREADS} finished; further requests that stalled: {stalled} of {FURTHER_SHOOTDOWN}; this boot's own slots kept for good: {own} of {OWN}{}",
        if right { "" } else { FAILED }
    );
}

/// After the kernel-half proof's verdict: its page is kept, so no other probe page can be made.
pub(crate) fn after_kernel_half(com1: &mut Console, tsc_hz: u64) {
    let stalled = STALLED.swap(0, Ordering::Relaxed);
    let back = let_go(com1, tsc_hz, KERNEL_HALF);
    let refused = KernelProbe::new().is_none();
    let right = back && refused && stalled == FURTHER_KERNEL_HALF;
    let _ = writeln!(
        com1,
        "{LINE}: the kernel-half proof has given its verdict: the processor is back: {back}; further requests that stalled: {stalled} of {FURTHER_KERNEL_HALF}; a second probe page is refused: {refused}{}",
        if right { "" } else { FAILED }
    );
}
