//! The boot proof of TLB shootdown and global kernel pages (CLAUDE.md §28, ADR-0004 H5). The
//! mechanism is the framework's (`intuence_frame::tlb`).
#![forbid(unsafe_code)]

use core::fmt::Write;
use core::sync::atomic::{AtomicU64, Ordering};

use intuence_frame::stack::{Completed, GuardablePage};
pub(crate) use intuence_frame::tlb::{GLOBAL_PAGES, mark_online};

use crate::console::Console;
use crate::cpu::{self, CpuIndex};
use crate::vm::UnmapError;

/// The pages the proof unmaps: one with a single-page shootdown, two with a full flush.
static PAGES: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];
/// 1: cache the pages; 2: probe them.
static STAGE: AtomicU64 = AtomicU64::new(0);
static CACHED: AtomicU64 = AtomicU64::new(0);
static PROBED: AtomicU64 = AtomicU64::new(0);
/// Probes, after the shootdowns, that faulted as they must, and that read a stale
/// translation instead.
static FAULTED: AtomicU64 = AtomicU64::new(0);
static STALE: AtomicU64 = AtomicU64::new(0);

/// An application processor's thread: reads the proof pages (`probe_read` both reads a byte
/// and proves it mapped), so its TLB holds their translations; stops touching them; then, once
/// they are unmapped, probes each.
extern "sysv64" fn toucher(_: u64) -> ! {
    let mut touched = 0u64;
    for _ in 0..64 {
        for page in &PAGES {
            if cpu::probe_read(page.load(Ordering::Acquire)) == cpu::Probe::Completed {
                touched += 1;
            }
        }
    }
    core::hint::black_box(touched);
    CACHED.fetch_add(1, Ordering::AcqRel);
    while STAGE.load(Ordering::Acquire) < 2 {
        core::hint::spin_loop();
    }
    for page in &PAGES {
        let addr = page.load(Ordering::Acquire);
        match cpu::probe_read(addr) {
            cpu::Probe::Faulted { error: 0, address } if address == addr => {
                FAULTED.fetch_add(1, Ordering::Relaxed);
            }
            _ => {
                STALE.fetch_add(1, Ordering::Relaxed);
            }
        }
    }
    crate::sched::finish(|| {
        PROBED.fetch_add(1, Ordering::AcqRel);
    })
}

/// How many of the proof's threads have finished, and how many reads they have made since the pages
/// were taken out, whatever came of them.
#[cfg(intuence_silent_cpu)]
pub(crate) fn probed() -> (u64, u64) {
    let finished = PROBED.load(Ordering::Acquire);
    let reads = FAULTED.load(Ordering::Relaxed) + STALE.load(Ordering::Relaxed);
    (finished, reads)
}

/// Why a boot proof gave up taking a page off every processor.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GivenUp {
    why: UnmapError,
    /// How many requests followed the first.
    again: u32,
    /// From the first request until it gave up.
    waited_ms: u64,
}

impl core::fmt::Display for GivenUp {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self.why {
            UnmapError::Stalled(stall) => write!(
                f,
                "CPU {} had not answered after {} ms (requests sent again: {})",
                stall.cpu, self.waited_ms, self.again
            ),
            UnmapError::Map(refused) => write!(f, "the page tables refused: {refused:?}"),
        }
    }
}

/// Takes a boot proof's `page` off every processor with `unmap`, on the boot flow. If a processor
/// does not answer in time, asks again as soon as `worth_asking` says that it has served something
/// since, until [`OTHERS_PATIENCE`](crate::sched::OTHERS_PATIENCE) seconds have passed. Only an
/// `unmap` that succeeds is a pass. Returns what it returned, and how many requests followed the
/// first.
pub(crate) fn until_answered<P, T>(
    page: &mut P,
    unmap: impl Fn(&mut P) -> Result<T, UnmapError>,
    worth_asking: impl Fn(&P) -> bool,
    tsc_hz: u64,
) -> Result<(T, u32), GivenUp> {
    let start = cpu::rdtsc();
    let waited = || cpu::rdtsc().wrapping_sub(start);
    let patience = tsc_hz.saturating_mul(crate::sched::OTHERS_PATIENCE);
    let mut again = 0u32;
    loop {
        let why = match unmap(page) {
            Ok(done) => return Ok((done, again)),
            Err(why) => why,
        };
        if let UnmapError::Stalled(_) = why {
            let left = patience.saturating_sub(waited());
            let _ = crate::sched::yield_until_away_for(|| worth_asking(page), tsc_hz, left);
            if worth_asking(page) && waited() < patience {
                again = again.saturating_add(1);
                continue;
            }
        }
        let given_up = GivenUp {
            why,
            again,
            waited_ms: waited() / (tsc_hz / 1000).max(1),
        };
        // Only in the silent processor's build: that processor has still not answered, so one more
        // request must stall too.
        #[cfg(intuence_silent_cpu)]
        crate::silent_cpu::ask_further(|| unmap(page));
        return Err(given_up);
    }
}

/// The words for requests that were sent again before every processor had answered: none in the
/// usual case.
struct SentAgain(u32);

impl core::fmt::Display for SentAgain {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if self.0 == 0 {
            return Ok(());
        }
        write!(
            f,
            "; a processor answered late (requests sent again: {})",
            self.0
        )
    }
}

/// The words for pages that are kept for good: none in the usual case.
struct Kept(usize);

impl core::fmt::Display for Kept {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if self.0 == 0 {
            return Ok(());
        }
        write!(
            f,
            "; {} of the 3 pages kept for good, since a processor may still read there",
            self.0
        )
    }
}

/// Takes the proof's pages off every processor: the first with a single-page shootdown, then the
/// other two with one full flush. The full flush isn't asked for if the shootdown fails. Returns
/// both, and how many requests were sent again, or which of the two failed, and why.
fn unmap(
    pages: &mut [GuardablePage; 3],
    tsc_hz: u64,
) -> Result<(Completed, Completed, SentAgain), (&'static str, GivenUp)> {
    let [one, two, three] = pages;
    let (single, first) = until_answered(
        one,
        GuardablePage::unmap,
        GuardablePage::worth_asking,
        tsc_hz,
    )
    .map_err(|given_up| ("single-page shootdown", given_up))?;
    let (batch, second) = until_answered(
        &mut [two, three],
        |both| GuardablePage::unmap_all(both),
        |both| both.iter().all(|page| page.worth_asking()),
        tsc_hz,
    )
    .map_err(|given_up| ("full flush of two pages", given_up))?;
    Ok((single, batch, SentAgain(first.saturating_add(second))))
}

/// Ends the proof, whatever came of it: lets its `started` threads read the pages, waits for them
/// to finish, and gives the pages up. A thread that has not finished may read all three at any
/// time, so all three are then kept for good. Returns how many were.
fn end(pages: [GuardablePage; 3], started: u64, tsc_hz: u64) -> Kept {
    STAGE.store(2, Ordering::Release);
    let finished = crate::sched::wait_for_others(
        "the TLB proof's threads to probe their pages",
        || PROBED.load(Ordering::Acquire) == started,
        tsc_hz,
        2000,
    );
    // Counted by the stacks' region, which is where the pages are.
    let before = intuence_frame::stack::counts().lost;
    for page in pages {
        if finished {
            drop(page);
        } else {
            page.keep();
        }
    }
    Kept(intuence_frame::stack::counts().lost.saturating_sub(before))
}

/// Proves cross-processor invalidation and global pages:
/// - every processor turned on global pages, and the kernel's tables mark the whole kernel
///   half global and nothing in the lower half;
/// - every application processor caches three pages; the boot processor unmaps one with a
///   single-page shootdown and two with one full flush; every processor's next read of
///   each page must fault.
///
/// A processor that answers late is asked again ([`until_answered`]). If it never answers, the proof
/// fails, and what it may still reach is kept for good.
pub(crate) fn prove(com1: &mut Console, cpus: &[CpuIndex], bsp: CpuIndex, tsc_hz: u64) -> bool {
    let mut ok = true;
    let census = crate::vm::leaf_census();
    let global = cpus
        .iter()
        .filter(|c| {
            GLOBAL_PAGES
                .get(c.get())
                .is_some_and(|g| g.load(Ordering::Relaxed))
        })
        .count();
    let census_ok =
        census.is_some_and(|c| c.upper_local == 0 && c.lower_global == 0 && c.upper_global > 0);
    ok &= census_ok && global == cpus.len();
    let _ = writeln!(
        com1,
        "intuence-kernel: TLB: global pages on {global} of {} processors; kernel's tables: {:?}{}",
        cpus.len(),
        census,
        if ok { "" } else { ": TLB failed" }
    );
    let (Some(one), Some(two), Some(three)) = (
        GuardablePage::new(),
        GuardablePage::new(),
        GuardablePage::new(),
    ) else {
        return false;
    };
    let mut pages = [one, two, three];
    for (slot, page) in PAGES.iter().zip(&pages) {
        slot.store(page.addr(), Ordering::Release);
    }
    let mut aps = 0u64;
    for &id in cpus.iter().filter(|&&id| id != bsp) {
        if crate::sched::spawn(id, toucher, 0).is_err() {
            let kept = end(pages, aps, tsc_hz);
            let _ = writeln!(
                com1,
                "intuence-kernel: TLB: cannot spawn on CPU {id}{kept}: TLB failed"
            );
            return false;
        }
        aps += 1;
    }
    STAGE.store(1, Ordering::Release);
    let _ = crate::sched::wait_for_others(
        "the TLB proof's threads to cache their pages",
        || CACHED.load(Ordering::Acquire) == aps,
        tsc_hz,
        2000,
    );
    // Only in the silent processor's build: the last processor takes no interrupt until the verdict.
    #[cfg(intuence_silent_cpu)]
    crate::silent_cpu::hold(com1, cpus, bsp, tsc_hz, crate::silent_cpu::SHOOTDOWN);
    let unmapped = unmap(&mut pages, tsc_hz);
    let kept = end(pages, aps, tsc_hz);
    let (single, batch, again) = match unmapped {
        Ok(done) => done,
        Err((request, given_up)) => {
            let _ = writeln!(
                com1,
                "intuence-kernel: TLB: {request}: {given_up}{kept}: TLB failed"
            );
            return false;
        }
    };
    let (faulted, stale) = (
        FAULTED.load(Ordering::Relaxed),
        STALE.load(Ordering::Relaxed),
    );
    let probes_ok =
        kept.0 == 0 && PROBED.load(Ordering::Acquire) == aps && faulted == 3 * aps && stale == 0;
    ok &= probes_ok;
    let _ = writeln!(
        com1,
        "intuence-kernel: TLB: {aps} other processors cached 3 pages; after one single-page shootdown ({} TSC cycles) and one full flush of two pages ({} cycles), {faulted} of their {} reads faulted and {stale} saw a stale translation{again}{kept}{}",
        single.ticks,
        batch.ticks,
        3 * aps,
        if probes_ok { "" } else { ": TLB failed" }
    );
    ok
}
