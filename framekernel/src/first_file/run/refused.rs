//! Three files that no program may run from to its end (TASKS item 248; ADR-0005 K6 and Amendment 13).
//!
//! Each has the bytes of the file that the boot loader verified, which the check has just started a program
//! from, and one thing is wrong with it ([`Wrong`]):
//!
//! 1. **The hashes are not its pages'.** The service touches the first page, and the kernel stops it there.
//! 2. **One hash is not its page's:** the page with the program's first instruction. The service never touches
//!    that page, so it leaves the program ready. The kernel stops the program at its first instruction.
//! 3. **The root is not listed,** and every page is what its hash says. The kernel maps none of it executable,
//!    so the service can't make the program. That root is the listed one with one bit changed, so it belongs
//!    to no list of hashes, these included. The kernel never compares the two: what refuses the file is its
//!    table alone. So this is no test of a well-formed file from elsewhere.
//!
//! No byte of the file is changed for that, since nothing may write it. What differs is what its pages are
//! compared with, and that is the same to the kernel: it only ever compares the two.
//!
//! The first and the third are images of the proof "sealed image", which has run by now. The second is made
//! here, because only a program that lies ready tells the kernel where it starts.
//!
//! The boot flow alone makes these runs, one after the other, and their number is fixed.
#![forbid(unsafe_code)]

use alloc::vec::Vec;

use intuence_frame::once::SetOnce;
use intuence_frame::sealed::SealedImage;

use super::{Bench, NOT_COUNTED, leaving_nothing, say, stop};
use crate::console::Console;
use crate::cpu::CpuIndex;
use crate::first_file::{Came, Wrong};
use crate::ipc_proof::lent;
use crate::process::Ending;
use crate::program::Carried;

/// The file's hashes, but for the one of the page with the first instruction. They stay for as long as the
/// machine runs, as the image that has them does.
static HASHES: SetOnce<Vec<[u8; 32]>> = SetOnce::new();
/// The file with those.
static ENTRY: SetOnce<SealedImage> = SetOnce::new();

/// `image` with another hash for page `entry`. `None` without memory for the hashes or a place for one more
/// image, or if one was made before.
fn with_a_wrong_hash(image: &SealedImage, entry: u32) -> Option<&'static SealedImage> {
    let right = image.page_hashes();
    let mut hashes = Vec::new();
    hashes.try_reserve_exact(right.len()).ok()?;
    hashes.extend_from_slice(right);
    let [first, ..] = hashes.get_mut(usize::try_from(entry).ok()?)?;
    *first ^= 1;
    HASHES.set(hashes).ok()?;
    let made = image
        .with_page_hashes(HASHES.get()?.as_slice(), *image.root())
        .ok()?;
    ENTRY.set(made).ok()?;
    ENTRY.get()
}

impl Bench {
    /// What comes of the file, from the service's start to the program's end. Nothing is left of the program,
    /// but for one that does not end in time.
    fn came(&self) -> Came {
        let child = match self.run_service() {
            Ok((child, _)) => child,
            Err((why, given_up)) => return Came::NoProgram(why, given_up),
        };
        if let Err(what) = self.look(&child) {
            child.give_up();
            return Came::Differs(what);
        }
        let program = match child.start(self.cpu, None, None) {
            Ok(program) => program,
            Err(error) => return Came::NotStarted(error),
        };
        self.wait_for(&program);
        match program.ending() {
            _ if !program.termination().raised() => Came::TooLate,
            Some(Ending::Exited(code)) => Came::Ended(code),
            other => Came::Stopped(stop(other)),
        }
    }
}

/// Has `service` load each of the three files, made from `image`, whose page `entry` has the program's first
/// instruction. Whether each came to the one end that it has to, and nothing is left of any.
pub(super) fn three_files(
    com1: &mut Console,
    service: &'static Carried,
    (image, entry): (&'static SealedImage, u32),
    cpu: CpuIndex,
    tsc_hz: u64,
) -> bool {
    let Some((lent, one)) = lent().zip(with_a_wrong_hash(image, entry)) else {
        say(
            com1,
            false,
            format_args!("the three files with something wrong could not be made"),
        );
        return false;
    };
    let files = [
        (Wrong::Hashes, lent.altered),
        (Wrong::EntryHash(entry), one),
        (Wrong::Root, lent.unlisted),
    ];
    // The hashes were made before this, and stay.
    let all = leaving_nothing(com1, "the three runs", tsc_hz, |com1| {
        each(com1, service, files, cpu, tsc_hz)
    });
    all == Some(true)
}

/// Has `service` load each of `files`. Whether each came to the one end that it has to, or `None` if what the
/// two processes cost could not be worked out.
fn each(
    com1: &mut Console,
    service: &'static Carried,
    files: [(Wrong, &'static SealedImage); 3],
    cpu: CpuIndex,
    tsc_hz: u64,
) -> Option<bool> {
    let mut all = true;
    for (wrong, file) in files {
        let Some(bench) = Bench::new((service, file), cpu, tsc_hz) else {
            say(com1, false, format_args!("{NOT_COUNTED}"));
            return None;
        };
        let came = bench.came();
        // Read once, so that the line has the very counts that were judged.
        let (right_pages, wrong_pages) = (file.right(), file.wrong());
        let met = wrong.is_met_by(came, right_pages, wrong_pages);
        all &= met;
        say(
            com1,
            met,
            format_args!(
                "{wrong}: {came}; pages found right {right_pages}, found wrong {wrong_pages}"
            ),
        );
    }
    Some(all)
}
