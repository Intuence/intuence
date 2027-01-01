//! What the kernel does for the check "program from its file" (`crate::first_file`; TASKS item 247).
//!
//! In our own boots it runs the Loader Service twice, each time in a new process with a new place for one
//! program:
//!
//! 1. **Before the service runs,** the kernel compares it with what it has to be: its limits, one by one,
//!    and each handle that it has ([`AtRest`]). It gets its process, its thread, the one file that the boot
//!    loader verified, and the right to make one program ready. It has no channel and no argument.
//! 2. **The wait** ends when the service's process has gone, or when the time is over. There is one end for
//!    every way out of it, and that closes the place ([`Bench::run_service`]). So a service that is late can
//!    start nothing.
//! 3. **Before the program runs,** the kernel compares that as well, and looks at every page that it has
//!    ([`pages`]).
//! 4. The first program is started, and has to end with [`RIGHT`]. The second is given up, before anything
//!    has run in it. It has the same mappings at other places.
//!
//! Then heap, frames, stacks and the root's money are what they were before.
//!
//! After that the service is run once more for each of three files that have the same bytes and one thing
//! wrong (`refused.rs`; TASKS item 248).
//!
//! **The package's kernel (`--cfg intuence_alpha`) runs the service once** (TASKS items 275 and 444). Its program is
//! the one that a person types into, and the check doesn't start it. It leaves it ready, with what it holds counted
//! ([`prepare`]), and `typing.rs` starts it once the checks have ended (ADR-0021 Amendment 2, P1 to P4). That a program
//! from the file runs to its end, and that nothing is left of it, our own boots show with the program of their medium.
//! The package's kernel has no code for the second run or for those three. The build looks at its image for the
//! words of each, and refuses it if one is there (`cargo xtask`, `alpha::build_unsigned`).
//!
//! **What stays unsaid:** which of the program's pages hold what. The kernel has no second description of the
//! program, so it can't know that. It writes down how many mappings and pages allow what, and
//! `cargo xtask` compares that line with the plan that the build made from the same file.
#![forbid(unsafe_code)]

use core::fmt::{self, Write};
use core::ptr;

use intuence_abi::start::role;
use intuence_abi::{Error, Handle, rights};
use intuence_frame::objref::ObjectRef;
use intuence_frame::sealed::SealedImage;
use intuence_frame::sync::stage::Place;
use intuence_frame::userspace::MAX_TABLES;
use intuence_loader_outcome::{PROGRAM, SERVICE};

use super::{Differs, Mapped, NotRun, Service, Stop, Why, held_to, left};
use crate::bootproof::{self, Answer, Proof};
use crate::cit::{self, NoImage};
use crate::console::Console;
use crate::cpu::{self, CpuIndex, rdtsc, without_interrupts};
use crate::display;
#[cfg(intuence_alpha)]
use crate::freed::{Counts, Held};
use crate::handles::Need;
#[cfg(intuence_alpha)]
use crate::heap::HeapStats;
use crate::ipc::{self, Object};
use crate::launch::ready_child::{ReadyChild, open_place, wait_over};
use crate::launch::{self, Given, ProgramLimits};
use crate::mapping::Allow;
use crate::paging::PAGE;
use crate::pin::CallOrigin;
use crate::process::{
    self, BOOT_PROOF_PRINCIPAL, Ending, Launches, Limits, MemoryLimits, ObjectLimits, Placement,
    Process, ROOT, ThreadObject,
};
use crate::program::{Carried, FILE_LOADER, FILE_LOADER_STACK};
use crate::start_request::{RECORD_PAGES, paid_ahead};
use crate::{core_image, memory, sched};

// These runs show how the kernel refuses. A tester's kernel is built without them, and refuses the same.
#[cfg(not(intuence_alpha))]
mod refused;
// The place that starts the package's program, once the checks have ended. No other build has it.
#[cfg(intuence_alpha)]
mod typing;
#[cfg(intuence_alpha)]
pub(crate) use typing::{after_the_checks, not_started};

/// The check's name, as the boot's last lines have it.
const NAME: &str = Proof::FirstFile.name();

/// How long the kernel waits for the service, and for the program after it, in seconds. The longest of 124 runs of the
/// service took 17,941 µs, with 65 emulated processors in QEMU (TASKS item 247). No physical computer has run it yet.
const PATIENCE: u64 = 10;

/// What the program ends with if all that it was given is right (`RIGHT` in
/// `tests/kernel/file-program/src/main.rs`).
#[cfg(not(intuence_alpha))]
const RIGHT: u64 = 0x4649_4C45;

/// What the check says where a [`Bench`] can't be made.
const NOT_COUNTED: &str = "what the two processes cost could not be worked out";

/// What the creator of the service may hold. It never runs, and has nothing.
const CREATOR: Limits = Limits {
    handles: 0,
    channels: 0,
    message_bytes: 0,
    debug_calls: false,
    memory: MemoryLimits::NONE,
    objects: ObjectLimits::NONE,
    threads: 0,
    children: 0,
};

/// One line of the check. If what it says is not `right`, the check has failed, and the line says that too.
/// Those last words are written out, since `cargo xtask` looks for them in this source.
fn say(com1: &mut Console, right: bool, words: fmt::Arguments<'_>) {
    let _ = if right {
        writeln!(com1, "intuence-kernel: {NAME}: {words}")
    } else {
        writeln!(
            com1,
            "intuence-kernel: {NAME}: {words}: program from its file failed"
        )
    };
}

/// What the check goes by: the Loader Service that the kernel carries, and the one file that the boot loader verified.
///
/// A kernel that carries no Loader Service has nothing to test (ADR-0013 Amendment 6; TASKS item 430). Since TASKS item
/// 275 every build carries it, so none takes that way today. It stays because ADR-0013 names this check among those that
/// can have nothing to test.
///
/// # Errors
///
/// What the check comes to without one of the two, which a line has said.
fn service_and_file(
    com1: &mut Console,
) -> Result<(&'static Carried, &'static SealedImage), Answer> {
    let Some(service) = FILE_LOADER else {
        say(
            com1,
            true,
            format_args!(
                "this kernel carries no Loader Service yet, so nothing was started, and there is nothing to prove"
            ),
        );
        return Err(Answer::NothingToTest(bootproof::Why::Missing));
    };
    match the_file() {
        Ok(image) => Ok((service, image)),
        Err(why) => {
            say(com1, false, format_args!("{why}"));
            Err(Answer::Failed)
        }
    }
}

/// Runs the check on processor `cpu`, the caller's own.
#[cfg(not(intuence_alpha))]
pub(crate) fn prove(com1: &mut Console, cpu: CpuIndex, tsc_hz: u64) -> Answer {
    let (service, image) = match service_and_file(com1) {
        Ok(both) => both,
        Err(answer) => return answer,
    };
    let entry = leaving_nothing(com1, "both runs", tsc_hz, |com1| {
        good_runs(com1, (service, image), cpu, tsc_hz)
    });
    entry
        .is_some_and(|entry| refused::three_files(com1, service, (image, entry), cpu, tsc_hz))
        .into()
}

/// The package's program, ready and compared, until the checks have ended.
#[cfg(intuence_alpha)]
pub(crate) struct Waiting {
    child: ReadyChild,
    /// What it may hold, for the second comparison.
    limits: Limits,
    /// How much more the machine holds with it than it did before the check: what has to come free after its end.
    held: Held,
}

/// The check in the package's kernel, on processor `cpu`, the caller's own (ADR-0021 Amendment 2, P2 and P3): the
/// service makes the program ready, and the kernel compares it with what it has to be. It isn't started here. The check
/// has passed exactly if the program is there, which nobody but the kernel can reach any more.
///
/// The counts around it are settled ones, as in every check that compares them (TASKS item 67). If one of the two can't
/// be settled, what the program holds isn't known, and the check has failed.
#[cfg(intuence_alpha)]
pub(crate) fn prepare(com1: &mut Console, cpu: CpuIndex, tsc_hz: u64) -> (Answer, Option<Waiting>) {
    let both = match service_and_file(com1) {
        Ok(both) => both,
        Err(answer) => return (answer, None),
    };
    let settled_before = sched::settle(tsc_hz);
    let before = counts(memory::stats());
    let ready = {
        let Some(bench) = Bench::new(both, cpu, tsc_hz) else {
            say(com1, false, format_args!("{NOT_COUNTED}"));
            return (Answer::Failed, None);
        };
        made_ready(com1, &bench).map(|(made, _)| (made.child, bench.program))
        // The service's creator goes here, before the machine is counted again.
    };
    let Some((child, limits)) = ready else {
        return (Answer::Failed, None);
    };
    ipc::reap_closed();
    let settled_after = sched::settle(tsc_hz);
    let held = counts(memory::stats()).zip(before);
    let held = held.map(|(now, before)| now.more_than(before));
    // After the counts are read, so that the words' own allocation is not in them.
    let unsettled = sched::not_settled(settled_before, settled_after);
    let Some(held) = held.filter(|_| settled_before.is_ok() && settled_after.is_ok()) else {
        child.give_up();
        say(
            com1,
            false,
            format_args!("what the ready program holds could not be counted{unsettled}"),
        );
        return (Answer::Failed, None);
    };
    say(
        com1,
        true,
        format_args!("the program waits until the checks have ended, and holds {held}"),
    );
    let waiting = Waiting {
        child,
        limits,
        held,
    };
    (Answer::Passed, Some(waiting))
}

/// The four counts that decide whether the program's memory is free again, from what the caller read of the `memory`.
/// The caller settles the machine first. `None` before the heap exists.
#[cfg(intuence_alpha)]
fn counts(memory: Option<(HeapStats, u64)>) -> Option<Counts> {
    let (heap, free_frames) = memory?;
    let stacks = intuence_frame::stack::counts().live;
    Some(Counts::new(&heap, free_frames, stacks, ROOT.left()))
}

/// Has `work` make its `runs`, and compares heap, frames, stacks and the root's money with what they were
/// before. A line says whether all that the runs made is gone. What `work` came to, or `None` if something is
/// left.
///
/// `None` too if `work` came to nothing, and then nothing is counted: what a process still holds that has not
/// ended says nothing more.
///
/// Settled before the first count and again after the runs, so that only what they made moves the counts
/// (TASKS item 67). Both are here, so no caller can leave one out.
#[cfg(not(intuence_alpha))]
fn leaving_nothing<T>(
    com1: &mut Console,
    runs: &str,
    tsc_hz: u64,
    work: impl FnOnce(&mut Console) -> Option<T>,
) -> Option<T> {
    let settled_before = sched::settle(tsc_hz);
    let counts = || (sched::held(memory::stats()), ROOT.left());
    let (held, money) = counts();
    let came = work(com1)?;
    ipc::reap_closed();
    let settled_after = sched::settle(tsc_hz);
    let same = || {
        let (now, left) = counts();
        now.is_back_to(&held) && left == money
    };
    sched::yield_until(same, tsc_hz, 2);
    let back = same() && settled_before.is_ok() && settled_after.is_ok();
    let (now, left) = counts();
    // After the counts are read, so that the words' own allocation is not in them.
    let unsettled = sched::not_settled(settled_before, settled_after);
    say(
        com1,
        back,
        format_args!(
            "all that {runs} made is gone: {left} bytes left to pay for processes (was {money}){}{unsettled}",
            now.since(&held)
        ),
    );
    back.then_some(came)
}

/// The one file that the boot loader verified.
fn the_file() -> Result<&'static SealedImage, NoImage> {
    // The table is made long before this check runs, whatever the boot loader said.
    cit::table().ok_or(NoImage::NotThere)?.first()
}

/// The two runs of `service` for the good file `image`. Which page of the file has the program's first
/// instruction, or `None` if a run did not go as it has to.
#[cfg(not(intuence_alpha))]
fn good_runs(
    com1: &mut Console,
    (service, image): (&'static Carried, &'static SealedImage),
    cpu: CpuIndex,
    tsc_hz: u64,
) -> Option<u32> {
    let Some(bench) = Bench::new((service, image), cpu, tsc_hz) else {
        say(com1, false, format_args!("{NOT_COUNTED}"));
        return None;
    };
    let first = first_run(com1, &bench)?;
    second_run(com1, &bench, &first)?;
    let (entry, ..) = first;
    Some(entry)
}

/// What the first run shows of its program: which page of the file has the first instruction, how much is
/// mapped, and the places of its entry, its stack and its start record.
#[cfg(not(intuence_alpha))]
type First = (u32, Mapped, [u64; 3]);

/// The first run: the program that the service makes ready is looked at and started, and has to end with
/// [`RIGHT`]. `None` if anything did not go as it has to.
#[cfg(not(intuence_alpha))]
fn first_run(com1: &mut Console, bench: &Bench) -> Option<First> {
    let (first, entry) = made_ready(com1, bench)?;
    let shown = (entry, first.mapped, first.child.places());
    bench.runs(com1, first.child).then_some(shown)
}

/// The program that the service makes ready, once it is what it has to be, and which page of its file has its first
/// instruction. Three lines say what it is. `None` if anything did not go as it has to, and then a line has said
/// that, and nothing is left of the program.
fn made_ready(com1: &mut Console, bench: &Bench) -> Option<(Made, u32)> {
    let first = bench.make(com1)?;
    let Some(entry) = entry_page(&first.child) else {
        first.child.give_up();
        say(
            com1,
            false,
            format_args!("the program's first instruction is in no page of the file"),
        );
        return None;
    };
    say(
        com1,
        true,
        format_args!(
            "the Loader Service ended after {} us and left a program ready; each of the two had its limits and its handles and no others before anything ran in it",
            first.took
        ),
    );
    say(com1, true, format_args!("{}", first.mapped));
    say(
        com1,
        true,
        format_args!(
            "beside them the program has the pages of system.core and of its start record alone; page tables: {} of {MAX_TABLES}",
            first.tables
        ),
    );
    Some((first, entry))
}

/// The second run, after the `first`: its program has the same mappings at other places, and is given up before
/// anything has run in it. `None` if that did not go as it has to.
///
/// By now the first service's process has gone too, so no two of them are ever alive at once.
#[cfg(not(intuence_alpha))]
fn second_run(com1: &mut Console, bench: &Bench, first: &First) -> Option<()> {
    let (_, mapped, places) = first;
    let second = bench.make(com1)?;
    let same = second.mapped == *mapped;
    let elsewhere = second
        .child
        .places()
        .iter()
        .zip(places)
        .all(|(now, before)| now != before);
    let (given_up, giving) = bench.is_given_up(second.child);
    let right = same && elsewhere && given_up;
    say(
        com1,
        right,
        format_args!(
            "a second run took {} us: the program has the same mappings {same}, its entry, its stack and its start record are at other places {elsewhere}, and it was given up before anything ran in it {given_up}; giving this one up took {giving} us",
            second.took
        ),
    );
    right.then_some(())
}

/// Which page of its file has the first instruction of `child`.
fn entry_page(child: &ReadyChild) -> Option<u32> {
    let [entry, ..] = child.places();
    Some(child.process().memory()?.sealed_at(entry)?.page)
}

/// What the runs have in common.
struct Bench {
    /// The service's creator, through which the kernel's root pays for it.
    creator: Process,
    service: &'static Carried,
    image: &'static SealedImage,
    /// What the service may hold.
    service_run: ProgramLimits,
    /// What the program may hold.
    program: Limits,
    cpu: CpuIndex,
    tsc_hz: u64,
}

/// A program that the service has made ready, and that is what it has to be.
struct Made {
    child: ReadyChild,
    mapped: Mapped,
    /// How many page tables it has.
    tables: usize,
    /// How long the service took, in microseconds.
    took: u64,
}

impl Bench {
    /// `None` without memory, or if a figure can't be counted.
    ///
    /// **The service's purse is what one program costs, and no more.** The sum comes from the function that
    /// `process_create` charges by (`Limits::child_cost`), with the pages that `process_create` pays for
    /// (`paid_ahead`), so the two can't drift apart.
    fn new(
        (service, image): (&'static Carried, &'static SealedImage),
        cpu: CpuIndex,
        tsc_hz: u64,
    ) -> Option<Self> {
        let program = held_to(&PROGRAM, 0)?;
        let core = core_image::image().span / PAGE;
        let cost = program.child_cost(paid_ahead(core), &process::costs()?)?;
        Some(Self {
            creator: Process::proof(CREATOR, (0, 0), BOOT_PROOF_PRINCIPAL)?,
            service,
            image,
            service_run: ProgramLimits {
                limits: held_to(&SERVICE, cost.total)?,
                stack_pages: FILE_LOADER_STACK,
            },
            program,
            cpu,
            tsc_hz,
        })
    }

    /// Has the service make the program ready, and compares that with what it has to be. If either fails,
    /// the line says why, and nothing is left of the program.
    fn make(&self, com1: &mut Console) -> Option<Made> {
        let (child, took) = match self.run_service() {
            Ok(ready) => ready,
            Err((why, given_up)) => {
                let program = if given_up {
                    "; a program that was there all the same was given up"
                } else {
                    ""
                };
                say(
                    com1,
                    false,
                    format_args!("the Loader Service: {why}{program}"),
                );
                return None;
            }
        };
        match self.look(&child) {
            Ok((mapped, tables)) => Some(Made {
                child,
                mapped,
                tables,
                took,
            }),
            Err(what) => {
                child.give_up();
                say(com1, false, format_args!("the program: {what}"));
                None
            }
        }
    }

    /// One run of the service: the program that it made ready, and how long it took in microseconds.
    ///
    /// # Errors
    ///
    /// Why there is no program to go on with, and whether one was there all the same, which was given up.
    fn run_service(&self) -> Result<(ReadyChild, u64), (Why, bool)> {
        let place = open_place().map_err(|error| {
            let what = "make a place for its program";
            (Why::NotRun(NotRun::Refused(what, error)), false)
        })?;
        let (service, took) = self
            .serve(&place)
            .unwrap_or_else(|why| (Service::NotRun(why), 0));
        // The one end of the wait, whichever way `serve` came back.
        let program = wait_over(&place);
        match left(service, program) {
            Ok(child) => Ok((child, took)),
            Err((why, None)) => Err((why, false)),
            Err((why, Some(child))) => {
                child.give_up();
                Err((why, true))
            }
        }
    }

    /// Starts the service, with `place` for its program, and waits until its process has gone or the time is
    /// over. How it was then, and how long that took in microseconds.
    fn serve(&self, place: &ObjectRef<Place<ReadyChild>>) -> Result<(Service, u64), NotRun> {
        let refused = |what| move |error| NotRun::Refused(what, error);
        let mut loaded = launch::load_program(&self.creator, self.service, &self.service_run)
            .map_err(refused("load it"))?;
        if !loaded.process.let_launch(Launches::Ready(place.clone())) {
            return Err(NotRun::Refused(
                "let it start a program",
                Error::AccessDenied,
            ));
        }
        let given = Given {
            bootstrap: None,
            directory: None,
            display: None,
            keyboard: None,
            image: Some(self.image),
            args: &[],
            env: &[],
        };
        let placed = launch::place(&mut loaded.process, &given)
            .map_err(refused("find a place for its start record"))?;
        let ready = launch::prepare(loaded.process, placed, given)
            .map_err(refused("give it what it is to have"))?;
        let compared = AtRest {
            process: ready.process(),
            first_thread: ready.first_thread(),
            handles: ready.handles(),
        }
        .compare(&self.service_run.limits, true, Some(self.image), false);
        if let Err(what) = compared {
            ready.give_up();
            return Err(NotRun::Differs(what));
        }
        let start = rdtsc();
        let service = ready
            .begin(self.cpu, loaded.entry, loaded.stack_top, Placement::Movable)
            .map_err(refused("start it"))?
            .process;
        self.wait_for(&service);
        let took = rdtsc().wrapping_sub(start) / (self.tsc_hz / 1_000_000).max(1);
        let ended = match service.ending() {
            _ if !service.termination().raised() => Service::Runs,
            Some(Ending::Exited(code)) => Service::Ended(code),
            other => Service::Stopped(stop(other)),
        };
        Ok((ended, took))
    }

    /// Waits until `process` has gone, or the time is over.
    fn wait_for(&self, process: &Process) {
        sched::yield_until(|| process.termination().raised(), self.tsc_hz, PATIENCE);
    }

    /// Compares `child`, which the service has made ready, with what the program has to be: how much it has
    /// mapped, and how many page tables that takes.
    fn look(&self, child: &ReadyChild) -> Result<(Mapped, usize), Differs> {
        AtRest {
            process: child.process(),
            first_thread: child.first_thread(),
            handles: child.handles(),
        }
        .compare(&self.program, false, None, false)?;
        let [_, _, record] = child.places();
        pages(child.process(), record, self.image)
    }

    /// Starts `child` and waits for its end. Whether it ended by itself, in time, with [`RIGHT`].
    #[cfg(not(intuence_alpha))]
    fn runs(&self, com1: &mut Console, child: ReadyChild) -> bool {
        let program = match child.start(self.cpu, None, None) {
            Ok(program) => program,
            Err(error) => {
                let error = error.name();
                say(
                    com1,
                    false,
                    format_args!("the program could not be started: {error}"),
                );
                return false;
            }
        };
        self.wait_for(&program);
        if !program.termination().raised() {
            say(
                com1,
                false,
                format_args!("the program was not done in time"),
            );
            return false;
        }
        let ending = program.ending();
        let right = ending == Some(Ending::Exited(RIGHT));
        match ending {
            Some(Ending::Exited(code)) => say(
                com1,
                right,
                format_args!(
                    "the program ran from its file and ended with {code:#x}, and is to end with {RIGHT:#x}"
                ),
            ),
            other => say(
                com1,
                false,
                format_args!("the program: the kernel had to stop it: {}", stop(other)),
            ),
        }
        right
    }

    /// Gives `child` up. Whether it has gone in time, and nothing had ever run in it, and how long the call
    /// took in microseconds.
    ///
    /// The boot flow makes the call with the interrupts off, and its work grows with what the child has: its
    /// handles, its mappings, its pages and its page tables. The figure is what this one child took. It says
    /// nothing of a larger one, and it sets no limit. What is left of the process itself goes later, with
    /// `program`.
    #[cfg(not(intuence_alpha))]
    fn is_given_up(&self, child: ReadyChild) -> (bool, u64) {
        let program = child.process().clone();
        let start = rdtsc();
        child.give_up();
        let took = rdtsc().wrapping_sub(start) / (self.tsc_hz / 1_000_000).max(1);
        self.wait_for(&program);
        let gone = program.termination().raised() && program.ending().is_none();
        (gone, took)
    }
}

/// Why the kernel stopped a process that ended like this.
fn stop(ending: Option<Ending>) -> Stop {
    match ending {
        Some(Ending::Faulted {
            vector, address, ..
        }) => Stop::Fault(vector, address),
        Some(Ending::Refused { number, .. }) => Stop::Call(number),
        Some(Ending::Damaged(damaged)) => Stop::Page(damaged.page),
        Some(Ending::Exited(_)) | None => Stop::Unknown,
    }
}

/// A process in which nothing has run yet.
struct AtRest<'a> {
    process: &'a ObjectRef<Process>,
    first_thread: &'a ObjectRef<ThreadObject>,
    /// The handles that its start record has or will have, each with its role.
    handles: &'a [(Handle, u32)],
}

impl AtRest<'_> {
    /// Whether nothing has run in it, it is held to `limits` and to no others, it may start programs or not
    /// as `may_start` says, and it has the handles to itself, to its first thread, to the screen and the keyboard
    /// if both are `lent` to it, and to `image`, if that is there, and none besides.
    ///
    /// Both its table and the list are asked. The list is what its start record will name, and a handle that the
    /// table alone has would be one that nobody told it of.
    fn compare(
        &self,
        limits: &Limits,
        may_start: bool,
        image: Option<&'static SealedImage>,
        lent: bool,
    ) -> Result<(), Differs> {
        if !self.process.is_at_rest() {
            return Err(Differs::Ran);
        }
        self.process
            .is_held_to(limits, lent)
            .map_err(Differs::Limit)?;
        let may = self.process.may_launch();
        if may != may_start {
            return Err(Differs::MayStart(may));
        }
        let meant = [
            Some((role::SELF_PROCESS, rights::PROCESS)),
            Some((role::SELF_THREAD, rights::THREAD)),
            lent.then_some((role::DISPLAY, rights::DISPLAY)),
            lent.then_some((role::KEYBOARD, rights::KEYBOARD)),
            image.map(|_| (role::IMAGE, rights::SEALED_IMAGE)),
        ];
        let count = meant.iter().flatten().count();
        for has in [self.process.handle_count(), self.handles.len()] {
            if has != count {
                return Err(Differs::Handles(has, count));
            }
        }
        for (at, (&(handle, role), meant)) in
            self.handles.iter().zip(meant.iter().flatten()).enumerate()
        {
            if (role, self.rights_to(handle, role, image)) != (meant.0, Some(meant.1)) {
                return Err(Differs::Handle(at));
            }
        }
        Ok(())
    }

    /// The rights of `handle`, if its object is the very one that a handle with the role `role` has to have.
    fn rights_to(
        &self,
        handle: Handle,
        role: u32,
        image: Option<&'static SealedImage>,
    ) -> Option<u32> {
        without_interrupts(|| {
            let table = self.process.handles.lock();
            let (object, rights) = table.get(handle, Need::NOTHING).ok()?;
            let the_one = match object {
                Object::Process(process) => {
                    role == role::SELF_PROCESS && ObjectRef::same(process, self.process)
                }
                Object::Thread(thread) => {
                    role == role::SELF_THREAD && ObjectRef::same(thread, self.first_thread)
                }
                // The loan needn't be open any more: if the keys that take the screen back came since, that is what
                // ended the program, and no difference in it.
                Object::Memory(memory) if role == role::DISPLAY => {
                    memory.loan().is_some_and(display::is_last)
                }
                Object::Memory(memory) => {
                    let images = memory.sealed_image().zip(image);
                    role == role::IMAGE && images.is_some_and(|(has, meant)| ptr::eq(has, meant))
                }
                // Each loan of the keyboard goes to one process, and this one had no handle to it at the first
                // comparison. So it is the one that it has just been lent.
                Object::Keyboard(_) => role == role::KEYBOARD,
                _ => false,
            };
            the_one.then_some(rights)
        })
    }
}

/// Looks at every page that `process` has, whose start record is at `record`: how many mappings and pages
/// allow what, and how many page tables they take.
///
/// - Each page of a mapping allows what the mapping does, by the page tables. A page of the file is not in
///   them before its first touch, and what it will allow then stands in the space's own record.
/// - What it may execute is one mapping, and that is the file's listed pages, once and in order, and
///   `system.core`.
/// - Beside its mappings it has `system.core` and its start record, and no other page.
fn pages(
    process: &Process,
    record: u64,
    image: &'static SealedImage,
) -> Result<(Mapped, usize), Differs> {
    let space = process.memory().ok_or(Differs::NoSpace)?;
    let leaf = |at: u64, write: bool, execute: bool| {
        space
            .translate(at)
            .is_some_and(|leaf| leaf.user && (leaf.writable, leaf.executable) == (write, execute))
    };
    // No address of a process comes near the end of what a number can be, so nothing here saturates.
    let page_of = |base: u64, k: u64| base.saturating_add(k.saturating_mul(PAGE));
    let mut mapped = Mapped::default();
    let mut code = None;
    let mappings = without_interrupts(|| process.mappings.lock().len());
    for index in 0..mappings {
        let next = without_interrupts(|| process.mappings.lock().nth(index));
        let Some((base, count, allow)) = next else {
            // One has gone meanwhile, though nobody can change them. Its pages are missing below.
            break;
        };
        let (write, execute) = (allow == Allow::ReadWrite, allow == Allow::ReadExecute);
        let first = space.sealed_at(base).map(|page| u64::from(page.page));
        for k in 0..count {
            let at = page_of(base, k);
            let right = match space.sealed_at(at) {
                Some(page) => {
                    let number = Some(u64::from(page.page));
                    let in_order = number == first.map(|first| first.saturating_add(k));
                    let entered = space.translate(at).is_some();
                    ptr::eq(page.image.0, image)
                        && in_order
                        && !write
                        && page.execute == execute
                        && (!entered || leaf(at, false, execute))
                }
                // Memory of its own is never executable.
                None => !execute && leaf(at, write, false),
            };
            if !right {
                return Err(Differs::Page(at));
            }
        }
        if execute {
            let run = first.map(|first| (first, count));
            if run.is_none() || code.replace(run).is_some() {
                return Err(Differs::Code);
            }
        }
        mapped.add(allow, count);
        cpu::interrupt_window();
    }
    let listed = cit::table().and_then(|table| table.executable(image.root()));
    if listed.is_none() || code.flatten() != listed {
        return Err(Differs::Code);
    }

    let CallOrigin::Core { base: Some(core) } = process.call_origin() else {
        return Err(Differs::NoCore);
    };
    let core_pages = core_image::image().span / PAGE;
    for k in 0..core_pages {
        let at = page_of(core, k);
        if !leaf(at, false, true) {
            return Err(Differs::Page(at));
        }
    }
    if !leaf(record, false, false) {
        return Err(Differs::Page(record));
    }
    let extent = space.extent();
    let own = core_pages.saturating_add(RECORD_PAGES);
    let (has, meant) = (extent.pages as u64, mapped.pages().saturating_add(own));
    if has != meant {
        return Err(Differs::Pages(has, meant));
    }
    Ok((mapped, extent.tables))
}
