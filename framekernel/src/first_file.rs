//! The program that the boot medium has as a file: the kernel has the Loader Service make it ready, looks
//! at what was made, and only then lets it run (VNBF §8.3; ADR-0005 Amendment 13; TASKS item 247).
//!
//! The service has no channel to the kernel. What the kernel learns of a run is how the service's process
//! ended, whether that was in time, and whether a program lies in the place that was made for it. What
//! follows from the three is [`judge`], a plain function, tested on the host for every pair.
//!
//! **A program runs only if the service has ended by itself, in time, with "ready", and a program is
//! there.** In every other case the check has failed, and a program that is there all the same is given up.
//!
//! What the two processes may hold is in `intuence_loader_outcome`, where the service has it from as well.
//! The kernel compares each of them with that before anything runs in it. What it can find there is
//! [`Differs`].
//!
//! **In the package's kernel the program is the one that a person types into** (ADR-0021 Amendment 2; TASKS item 444).
//! There the check ends with the program ready and compared, and it is started once every check has ended. What the
//! record says of it then is in `alpha_page/typing_program.rs`.
//!
//! This file has the words and the decisions, and `run` does the work.
#![forbid(unsafe_code)]

use core::fmt;

use intuence_abi::Error;
use intuence_loader_outcome::{self as outcome, Outcome, Step};

use crate::mapping::{Allow, Rate};
use crate::quota::{Limits, MemoryLimits, ObjectLimits};

#[cfg(target_os = "none")]
mod run;
#[cfg(all(target_os = "none", not(intuence_alpha)))]
pub(crate) use run::prove;
#[cfg(all(target_os = "none", intuence_alpha))]
pub(crate) use run::{Waiting, after_the_checks, not_started, prepare};

/// How the service was when the kernel stopped waiting for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Service {
    /// It never ran.
    NotRun(NotRun),
    /// It had ended by itself, with this number.
    Ended(u64),
    /// The kernel had stopped it.
    Stopped(Stop),
    /// It had not ended.
    Runs,
}

/// Why the kernel did not let the service run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotRun {
    /// The kernel could not do this, for this reason.
    Refused(&'static str, Error),
    /// It is not what it has to be.
    Differs(Differs),
}

/// Why the kernel stopped a process.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// It ran into the exception with this number, and a page fault names an address too.
    Fault(u64, u64),
    /// It made the call with this number from a place where it may not.
    Call(u64),
    /// It touched this page of the file, which is not what its hash says.
    Page(u32),
    /// The kernel knows no reason.
    Unknown,
}

/// Why there is no program to start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// The service never ran.
    NotRun(NotRun),
    /// The service gave this reason, which is not [`Outcome::Ready`].
    Said(Outcome),
    /// It said that the program is ready, and there is none.
    Nothing,
    /// It ended with a number that says nothing: a panic of its own is one.
    Unknown(u64),
    /// The kernel had to stop it.
    Stopped(Stop),
    /// It was still running when the time was over.
    TooLate,
}

/// Whether the program that lies ready, if one does, may be compared and started. `there` is whether one
/// does.
///
/// # Errors
///
/// Why not. A program that is there has to be given up then.
pub fn judge(service: Service, there: bool) -> Result<(), Why> {
    let code = match service {
        Service::NotRun(why) => return Err(Why::NotRun(why)),
        Service::Ended(code) => code,
        Service::Stopped(why) => return Err(Why::Stopped(why)),
        Service::Runs => return Err(Why::TooLate),
    };
    match Outcome::from_code(code) {
        Some(Outcome::Ready) if there => Ok(()),
        Some(Outcome::Ready) => Err(Why::Nothing),
        Some(reason) => Err(Why::Said(reason)),
        None => Err(Why::Unknown(code)),
    }
}

/// What a run of the service leaves: the program to go on with, or why there is none. `program` is what lay
/// in the place when the kernel closed it.
///
/// # Errors
///
/// Why there is none, and the program, if one was there all the same. The caller gives it up.
pub fn left<P>(service: Service, program: Option<P>) -> Result<P, (Why, Option<P>)> {
    match (judge(service, program.is_some()), program) {
        (Ok(()), Some(program)) => Ok(program),
        // `judge` never says that of no program.
        (Ok(()), None) => Err((Why::Nothing, None)),
        (Err(why), program) => Err((why, program)),
    }
}

/// `limits` in the kernel's own form, with `children` bytes for processes of its own. `None` for a figure
/// that this processor can't count to, which none of the two processes has.
///
/// `limits` is taken apart field by field, so a new one doesn't compile here until somebody has said what it
/// is.
#[must_use]
pub fn held_to(limits: &outcome::Limits, children: u64) -> Option<Limits> {
    let outcome::Limits {
        handles,
        message_bytes,
        committed_bytes,
        channels,
        events,
        ports,
        bindings,
        bindings_per_port,
        mappings,
        change_burst,
        changes_per_second,
        threads,
    } = *limits;
    let count = |figure: u32| usize::try_from(figure).ok();
    let bytes = |figure: u64| usize::try_from(figure).ok();
    Some(Limits {
        handles: count(handles)?,
        channels: count(channels)?,
        message_bytes: bytes(message_bytes)?,
        debug_calls: false,
        memory: MemoryLimits {
            committed: bytes(committed_bytes)?,
            mappings: count(mappings)?,
            changes: Rate {
                burst: change_burst,
                per_second: changes_per_second,
            },
        },
        objects: ObjectLimits {
            events: count(events)?,
            ports: count(ports)?,
            bindings: count(bindings)?,
            bindings_per_port: count(bindings_per_port)?,
        },
        threads: count(threads)?,
        children,
    })
}

/// What is not as it has to be in a process in which nothing has run yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Differs {
    /// A thread has been started in it, or it has ended.
    Ran,
    /// What it may hold of this.
    Limit(&'static str),
    /// It may start programs (`true`), or it may not.
    MayStart(bool),
    /// It has this many handles, and is to have that many.
    Handles(usize, usize),
    /// The handle at this place of its start record, counted from 0: its object, its rights or its role.
    Handle(usize),
    /// It has no address space.
    NoSpace,
    /// Its calls are tied to no `system.core`.
    NoCore,
    /// The page at this address: whether there is one, and what it allows.
    Page(u64),
    /// Which pages it may execute.
    Code,
    /// It has this many pages, and is to have that many.
    Pages(u64, u64),
}

/// For the kernel's line, behind "the program: " or "the Loader Service: ".
impl fmt::Display for Differs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ran => f.write_str("something has run in it"),
            Self::Limit(what) => write!(f, "its limit for {what} is not the one that was meant"),
            Self::MayStart(true) => f.write_str("it may start programs"),
            Self::MayStart(false) => f.write_str("it may not start a program"),
            Self::Handles(has, meant) => write!(f, "it has {has} handles, not {meant}"),
            Self::Handle(at) => write!(
                f,
                "the entry {at} of its start record is not what was meant"
            ),
            Self::NoSpace => f.write_str("it has no address space"),
            Self::NoCore => f.write_str("its calls are tied to no system.core"),
            Self::Page(at) => write!(f, "its page at {at:#x} is not what was meant"),
            Self::Code => {
                f.write_str("what it may execute is not the file's listed pages, once and in order")
            }
            Self::Pages(has, meant) => write!(f, "it has {has} pages, not {meant}"),
        }
    }
}

/// The mappings of a process and their pages, by what they allow. The build has the same figures from its own
/// plan for the program, and `cargo xtask` compares the line that they stand in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mapped {
    read: Share,
    write: Share,
    execute: Share,
}

/// Mappings that allow the same, and their pages.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Share {
    mappings: u64,
    pages: u64,
}

impl Mapped {
    /// One mapping more, of `pages` pages, which allows `allow`.
    pub fn add(&mut self, allow: Allow, pages: u64) {
        let share = match allow {
            Allow::Read => &mut self.read,
            Allow::ReadWrite => &mut self.write,
            Allow::ReadExecute => &mut self.execute,
        };
        share.mappings = share.mappings.saturating_add(1);
        share.pages = share.pages.saturating_add(pages);
    }

    /// The pages of all of them.
    #[must_use]
    pub fn pages(&self) -> u64 {
        [self.read, self.write, self.execute]
            .iter()
            .fold(0, |sum, share| sum.saturating_add(share.pages))
    }
}

/// A whole line behind the check's name. Its end is fixed, so that the last figure can be compared too: no
/// mapping allows to write and to execute ([`Allow`]).
impl fmt::Display for Mapped {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            read,
            write,
            execute,
        } = self;
        write!(
            f,
            "mappings and pages: read {} and {}, read and write {} and {}, read and execute {} and {}; none to write and to execute",
            read.mappings, read.pages, write.mappings, write.pages, execute.mappings, execute.pages
        )
    }
}

/// For the kernel's line, behind "the Loader Service: ".
impl fmt::Display for NotRun {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(what, error) => {
                write!(f, "the kernel could not {what}: {}", error.name())
            }
            Self::Differs(what) => write!(f, "it was not started, because {what}"),
        }
    }
}

/// For the kernel's line, behind "the kernel had to stop it: ".
impl fmt::Display for Stop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fault(vector, address) => write!(f, "exception {vector}, address {address:#x}"),
            Self::Call(number) => write!(f, "it made the call {number} where it may not"),
            Self::Page(page) => write!(f, "page {page} of the file is not what its hash says"),
            Self::Unknown => f.write_str("for no reason that the kernel knows"),
        }
    }
}

/// For the kernel's line, behind "the Loader Service: ".
impl fmt::Display for Why {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotRun(why) => write!(f, "{why}"),
            Self::Said(reason) => said(*reason, f),
            Self::Nothing => f.write_str("it said that the program is ready, and there is none"),
            Self::Unknown(code) => write!(f, "it ended for another reason, with {code:#x}"),
            Self::Stopped(why) => write!(f, "the kernel had to stop it: {why}"),
            Self::TooLate => f.write_str("it was not done in time"),
        }
    }
}

/// What came of a file that the service was given, up to the end of its program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Came {
    /// There was no program to start, for this reason. `true`: one was there all the same, and was given up.
    NoProgram(Why, bool),
    /// The program that lay ready was not what it has to be, and was given up.
    Differs(Differs),
    /// The program lay ready, and the kernel could not start it.
    NotStarted(Error),
    /// The program ran and ended by itself, with this number.
    Ended(u64),
    /// The program was started, and the kernel stopped it.
    Stopped(Stop),
    /// The program was started, and had not ended when the time was over.
    TooLate,
}

/// What is wrong with a file that has the bytes of the one that the boot loader verified (TASKS item 248).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wrong {
    /// No page is what its hash says.
    Hashes,
    /// This page is not what its hash says, and it has the program's first instruction. Every other one is.
    EntryHash(u32),
    /// The kernel's table does not list its root. Every page is what its hash says.
    Root,
}

impl Wrong {
    /// The one end that a file with this has to come to. Every other is a failure, a refusal for another
    /// reason among them.
    #[must_use]
    pub fn has_to_come_to(self) -> Came {
        match self {
            // The service reads the first page first.
            Self::Hashes => Came::NoProgram(Why::Stopped(Stop::Page(0)), false),
            Self::EntryHash(page) => Came::Stopped(Stop::Page(page)),
            Self::Root => {
                let answer = Error::AccessDenied.raw();
                Came::NoProgram(Why::Said(Outcome::failed(Step::MapFromFile, answer)), false)
            }
        }
    }

    /// Whether a run went as it has to with this file: `came` is its one end, and of its pages `right` were
    /// found to be what their hash says, and `wrong` not to be.
    ///
    /// Both are counted since the file's image was made. The proof "sealed image" has touched pages of the
    /// first and the third by then. So there may be more than one wrong page of the first before its run, and
    /// right ones of the third.
    ///
    /// Once the kernel has found a page of an image right or wrong, a later touch doesn't compare it again. In a
    /// boot that proof has compared the first page of the first file already, so its run shows that the service
    /// is stopped at a page that the kernel knows to be wrong, and compares none itself. The second file has an
    /// image of its own, and its page is compared in its run.
    #[must_use]
    pub fn is_met_by(self, came: Came, right: u64, wrong: u64) -> bool {
        let pages = match self {
            Self::Hashes => right == 0 && wrong > 0,
            Self::EntryHash(_) => right > 0 && wrong == 1,
            Self::Root => right > 0 && wrong == 0,
        };
        came == self.has_to_come_to() && pages
    }
}

/// For the kernel's line, in front of what came of the file.
impl fmt::Display for Wrong {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Hashes => f.write_str("the same file with other hashes for its pages"),
            Self::EntryHash(page) => write!(
                f,
                "the same file with another hash for page {page} alone, where the program starts"
            ),
            Self::Root => f.write_str("the same file under a root that is not listed"),
        }
    }
}

/// For the kernel's line, behind what is wrong with the file.
impl fmt::Display for Came {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoProgram(why, false) => write!(f, "no program; the Loader Service: {why}"),
            Self::NoProgram(why, true) => write!(
                f,
                "a program that was there all the same was given up; the Loader Service: {why}"
            ),
            Self::Differs(what) => write!(f, "a program that was given up: {what}"),
            Self::NotStarted(error) => {
                write!(f, "a program that could not be started: {}", error.name())
            }
            Self::Ended(code) => write!(f, "a program that ran and ended with {code:#x}"),
            Self::Stopped(why) => {
                write!(
                    f,
                    "a program that was started, and the kernel had to stop it: {why}"
                )
            }
            Self::TooLate => f.write_str("a program that was not done in time"),
        }
    }
}

/// The words for a reason that the service gave.
fn said(reason: Outcome, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match reason {
        Outcome::Ready => f.write_str("the program is ready"),
        Outcome::NoImage => f.write_str("it was given no file"),
        Outcome::Another => {
            f.write_str("the file is another program than the one that this kernel was built for")
        }
        Outcome::Block => f.write_str("what the build told it of the program can't be read"),
        Outcome::NoPlace => f.write_str("no place that was drawn had room for the program"),
        Outcome::Refused(refusal) => write!(f, "it refused the file: {}", refusal.words()),
        Outcome::Failed { step, status: 0 } => {
            write!(f, "it could not {}: the call was not made", step.words())
        }
        Outcome::Failed { step, status } => {
            // The service gives the status without its sign.
            let answer =
                Error::from_raw(-i64::from(status)).map_or("no status of a call", Error::name);
            write!(
                f,
                "it could not {}: the kernel's answer was {answer}",
                step.words()
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use std::format;
    use std::vec::Vec;

    use intuence_loader_outcome::{PROGRAM, Refusal, SERVICE, Step};
    use intuence_syscalls::system_kernel::types as vidl;

    use super::*;

    /// Every reason that the service can give, "ready" first, with a status in the middle and the two at
    /// the ends.
    fn reasons() -> Vec<Outcome> {
        let mut all = Vec::from([
            Outcome::Ready,
            Outcome::NoImage,
            Outcome::Another,
            Outcome::Block,
            Outcome::NoPlace,
        ]);
        all.extend(Refusal::ALL.map(Outcome::Refused));
        for step in Step::ALL {
            all.extend([0, 7, u16::MAX].map(|status| Outcome::Failed { step, status }));
        }
        all
    }

    /// Every way in which a run ends without a number of the service's own.
    fn ends() -> [(Service, Why); 7] {
        let refused = NotRun::Refused("load it", Error::Limit);
        let differs = NotRun::Differs(Differs::Handles(4, 3));
        let stops = [
            Stop::Fault(14, 0x1000),
            Stop::Call(9),
            Stop::Page(3),
            Stop::Unknown,
        ];
        let [fault, call, page, unknown] =
            stops.map(|stop| (Service::Stopped(stop), Why::Stopped(stop)));
        [
            (Service::NotRun(refused), Why::NotRun(refused)),
            (Service::NotRun(differs), Why::NotRun(differs)),
            fault,
            call,
            page,
            unknown,
            (Service::Runs, Why::TooLate),
        ]
    }

    /// Of all that can come of a run, one case alone goes on to a start.
    #[test]
    fn a_program_starts_in_one_case_alone() {
        let mut runs: Vec<_> = ends().map(|(service, _)| service).into();
        runs.extend(reasons().iter().map(|reason| Service::Ended(reason.code())));
        // Numbers that say nothing: a plain 0, the runtime's own, and "ready" with one bit more.
        let ready = Outcome::Ready.code();
        runs.extend([0, u64::MAX, u64::MAX - 1, ready | 1, ready | 1 << 40].map(Service::Ended));
        let mut started = Vec::new();
        for service in runs {
            for there in [false, true] {
                if judge(service, there).is_ok() {
                    started.push((service, there));
                }
            }
        }
        assert_eq!(started, [(Service::Ended(ready), true)]);
    }

    /// Whether a program is there changes the answer in the case of "ready" and in no other, and each reason
    /// is told as it was given.
    #[test]
    fn each_reason_is_the_one_that_was_given() {
        for there in [false, true] {
            for (service, why) in ends() {
                assert_eq!(judge(service, there), Err(why));
            }
            assert_eq!(judge(Service::Ended(0), there), Err(Why::Unknown(0)));
            for reason in reasons().into_iter().skip(1) {
                let ended = Service::Ended(reason.code());
                assert_eq!(judge(ended, there), Err(Why::Said(reason)));
            }
        }
        let ready = Service::Ended(Outcome::Ready.code());
        assert_eq!(judge(ready, false), Err(Why::Nothing));
    }

    /// A program that lay in the place comes back to the caller in every case, to be started or to be given
    /// up. None is lost on the way, whatever ended the wait.
    #[test]
    fn a_program_that_was_there_always_comes_back() {
        let mut runs: Vec<_> = ends().map(|(service, _)| service).into();
        runs.extend(reasons().iter().map(|reason| Service::Ended(reason.code())));
        let ready = Service::Ended(Outcome::Ready.code());
        for service in runs {
            match left(service, Some("the program")) {
                Ok(program) => assert_eq!((service, program), (ready, "the program")),
                Err((why, program)) => {
                    assert_eq!(program, Some("the program"));
                    assert_eq!(judge(service, true), Err(why));
                }
            }
            assert!(matches!(left::<&str>(service, None), Err((_, None))));
        }
        assert_eq!(left(ready, Some(1)), Ok(1));
    }

    /// The kernel holds a process to the same figures that it would take from the service's own request for
    /// it, which has another way to them.
    #[test]
    fn the_limits_are_those_of_a_request() {
        for limits in [PROGRAM, SERVICE] {
            let asked = vidl::ProcessLimits {
                handles: Some(limits.handles),
                message_bytes: Some(limits.message_bytes),
                committed_bytes: Some(limits.committed_bytes),
                channels: Some(limits.channels),
                events: Some(limits.events),
                ports: Some(limits.ports),
                bindings: Some(limits.bindings),
                bindings_per_port: Some(limits.bindings_per_port),
                mappings: Some(limits.mappings),
                change_burst: Some(limits.change_burst),
                changes_per_second: Some(limits.changes_per_second),
                threads: Some(limits.threads),
            };
            let of_a_request = crate::start_request::limits_of(&asked).unwrap();
            assert_eq!(held_to(&limits, 0), Some(of_a_request));
            let purse = held_to(&limits, 77).unwrap();
            assert_eq!(purse.children, 77);
            assert_eq!(
                Limits {
                    children: 0,
                    ..purse
                },
                of_a_request
            );
        }
    }

    /// Each figure lands in its own place: with twelve different ones, no two can stand for each other.
    #[test]
    fn each_limit_lands_in_its_own_place() {
        let twelve = outcome::Limits {
            handles: 1,
            message_bytes: 2,
            committed_bytes: 3,
            channels: 4,
            events: 5,
            ports: 6,
            bindings: 7,
            bindings_per_port: 8,
            mappings: 9,
            change_burst: 10,
            changes_per_second: 11,
            threads: 12,
        };
        let held = held_to(&twelve, 13).unwrap();
        assert_eq!((held.handles, held.message_bytes, held.channels), (1, 2, 4));
        let memory = held.memory;
        assert_eq!((memory.committed, memory.mappings), (3, 9));
        assert_eq!((memory.changes.burst, memory.changes.per_second), (10, 11));
        let objects = held.objects;
        assert_eq!((objects.events, objects.ports), (5, 6));
        assert_eq!((objects.bindings, objects.bindings_per_port), (7, 8));
        assert_eq!((held.threads, held.children), (12, 13));
        assert!(!held.debug_calls);
    }

    /// Each mapping counts under what it allows, and the line has all six figures.
    #[test]
    fn the_mappings_are_counted_by_what_they_allow() {
        let mut mapped = Mapped::default();
        for (allow, pages) in [
            (Allow::Read, 5),
            (Allow::ReadExecute, 3),
            (Allow::Read, 4),
            (Allow::ReadWrite, 32),
            (Allow::Read, 1),
            (Allow::ReadWrite, 2),
        ] {
            mapped.add(allow, pages);
        }
        assert_eq!(mapped.pages(), 47);
        assert_eq!(
            format!("{mapped}"),
            "mappings and pages: read 3 and 10, read and write 2 and 34, read and execute 1 and 3; none to write and to execute"
        );
    }

    /// No two reasons read the same, but for a status that differs.
    #[test]
    fn each_reason_has_words_of_its_own() {
        let differs = [
            Differs::Ran,
            Differs::Limit("handles"),
            Differs::MayStart(true),
            Differs::MayStart(false),
            Differs::Handles(4, 3),
            Differs::Handle(1),
            Differs::NoSpace,
            Differs::NoCore,
            Differs::Page(0x1000),
            Differs::Code,
            Differs::Pages(9, 8),
        ];
        let mut words: Vec<_> = reasons()
            .into_iter()
            .map(Why::Said)
            .chain(ends().map(|(_, why)| why))
            .chain(differs.map(|what| Why::NotRun(NotRun::Differs(what))))
            .chain([Why::Nothing, Why::Unknown(9)])
            .map(|why| format!("{why}"))
            .collect();
        let all = words.len();
        words.sort_unstable();
        words.dedup();
        // `ends` has one of `differs`.
        assert_eq!(words.len() + 1, all);
        assert!(words.iter().all(|line| !line.is_empty() && line.is_ascii()));
    }

    /// Everything that can come of a file: each reason and each end of the service, with and without a
    /// program, and every way in which a program goes on.
    fn all_that_can_come() -> Vec<Came> {
        let whys: Vec<_> = reasons()
            .into_iter()
            .map(Why::Said)
            .chain(ends().map(|(_, why)| why))
            .chain([0, 1].map(|page| Why::Stopped(Stop::Page(page))))
            .chain(
                [Error::AccessDenied, Error::InvalidArgs]
                    .map(|error| Why::Said(Outcome::failed(Step::MapFromFile, error.raw()))),
            )
            .chain([Why::Nothing, Why::Unknown(9)])
            .collect();
        let mut all: Vec<_> = whys
            .iter()
            .flat_map(|&why| [false, true].map(|there| Came::NoProgram(why, there)))
            .collect();
        all.extend([
            Came::Differs(Differs::Code),
            Came::NotStarted(Error::Limit),
            Came::Ended(0x4649_4C45),
            Came::Stopped(Stop::Page(0)),
            Came::Stopped(Stop::Page(4)),
            Came::Stopped(Stop::Page(5)),
            Came::Stopped(Stop::Fault(14, 0x5000)),
            Came::Stopped(Stop::Unknown),
            Came::TooLate,
        ]);
        all
    }

    /// Of all that can come of a file with something wrong, one end is right, and each kind has its own. A
    /// program that runs to its end, one that was there and was given up, and a refusal of another page or by
    /// another step are never right.
    #[test]
    fn each_wrong_file_has_one_right_end() {
        let wrongs = [Wrong::Hashes, Wrong::EntryHash(5), Wrong::Root];
        let mut ends = Vec::new();
        for wrong in wrongs {
            let right: Vec<_> = all_that_can_come()
                .into_iter()
                .filter(|&came| came == wrong.has_to_come_to())
                .collect();
            assert_eq!(right.len(), 1, "{wrong:?}: {right:?}");
            assert!(!matches!(
                right[0],
                Came::Ended(_) | Came::TooLate | Came::NoProgram(_, true)
            ));
            ends.extend(right);
        }
        assert!(ends[0] != ends[1] && ends[1] != ends[2] && ends[0] != ends[2]);
    }

    /// A run is judged by its end and by both counts. With its one end, each file is refused as soon as one
    /// count is not what it has to be. With counts that are right for it, every other end is refused.
    #[test]
    fn a_run_is_judged_by_its_end_and_both_counts() {
        const ENTRY: Wrong = Wrong::EntryHash(5);
        for (wrong, right_pages, wrong_pages, met) in [
            (Wrong::Hashes, 0, 1, true),
            (Wrong::Hashes, 0, 2, true),
            (Wrong::Hashes, 1, 1, false),
            (Wrong::Hashes, 0, 0, false),
            (ENTRY, 1, 1, true),
            (ENTRY, 2, 1, true),
            (ENTRY, 1, 2, false),
            (ENTRY, 1, 0, false),
            (ENTRY, 0, 1, false),
            (Wrong::Root, 1, 0, true),
            (Wrong::Root, 2, 0, true),
            (Wrong::Root, 1, 1, false),
            (Wrong::Root, 0, 0, false),
        ] {
            assert_eq!(
                wrong.is_met_by(wrong.has_to_come_to(), right_pages, wrong_pages),
                met,
                "{wrong:?}: {right_pages} right, {wrong_pages} wrong"
            );
        }
        for (wrong, right_pages, wrong_pages) in
            [(Wrong::Hashes, 0, 1), (ENTRY, 1, 1), (Wrong::Root, 1, 0)]
        {
            let met: Vec<_> = all_that_can_come()
                .into_iter()
                .filter(|&came| wrong.is_met_by(came, right_pages, wrong_pages))
                .collect();
            assert_eq!(met, [wrong.has_to_come_to()], "{wrong:?}: the ends");
        }
    }

    /// The lines of the three files, as a good boot's record has them. `cargo xtask` asks for these words.
    #[test]
    fn the_words_for_a_wrong_file_are_these() {
        let line = |wrong: Wrong| format!("{wrong}: {}", wrong.has_to_come_to());
        assert_eq!(
            line(Wrong::Hashes),
            "the same file with other hashes for its pages: no program; the Loader Service: the kernel had to stop it: page 0 of the file is not what its hash says"
        );
        assert_eq!(
            line(Wrong::EntryHash(5)),
            "the same file with another hash for page 5 alone, where the program starts: a program that was started, and the kernel had to stop it: page 5 of the file is not what its hash says"
        );
        assert_eq!(
            line(Wrong::Root),
            "the same file under a root that is not listed: no program; the Loader Service: it could not map pages of the file into the program: the kernel's answer was ACCESS_DENIED"
        );
    }

    /// Some of the lines, as a boot's record has them.
    #[test]
    fn the_words_are_these() {
        let step = Step::CreateProcess;
        for (why, words) in [
            (
                Why::Said(Outcome::Another),
                "the file is another program than the one that this kernel was built for",
            ),
            (
                Why::Said(Outcome::Refused(Refusal::Stack)),
                "it refused the file: its stack is too large",
            ),
            (
                // As the service makes it of what the call returned.
                Why::Said(Outcome::failed(step, Error::Limit.raw())),
                "it could not make the program's process: the kernel's answer was LIMIT",
            ),
            (
                Why::Unknown(u64::MAX),
                "it ended for another reason, with 0xffffffffffffffff",
            ),
            (
                Why::Stopped(Stop::Fault(14, 0x40)),
                "the kernel had to stop it: exception 14, address 0x40",
            ),
            (
                Why::NotRun(NotRun::Refused("load it", Error::NoMemory)),
                "the kernel could not load it: NO_MEMORY",
            ),
            (
                Why::NotRun(NotRun::Differs(Differs::Limit("handles"))),
                "it was not started, because its limit for handles is not the one that was meant",
            ),
        ] {
            assert_eq!(format!("{why}"), words);
        }
    }
}
