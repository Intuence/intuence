//! The Loader Service (VNBF §8.3; ADR-0005 Amendment 13; TASKS item 247): it starts one program from its
//! file, the program that the build made it for.
//!
//! The kernel carries it, as it carries `system.core`. It gives it the handle of the file that the boot
//! loader verified and the right to start a program that then waits, and nothing else: no channel, no
//! argument, no developer's call. All that the service has to say is the number that it ends with
//! ([`Outcome`]). The kernel prints words for it, and looks for itself at what was made.
//!
//! 1. It maps the file's first page and compares the content digest there with the one that the build
//!    wrote into it ([`window::block`]). Of another file it reads nothing more.
//! 2. It maps the whole file and lays the program out ([`Plan`]).
//! 3. It makes a process with limits that don't depend on the program ([`PROGRAM`]).
//! 4. It maps each part into it, lowest first. The kernel draws the place of the first one, and the others
//!    follow at their distances. Code and whole pages of read-only data are the file's own pages. The other
//!    parts are new memory, which it fills through a mapping of its own. A part has its final access from
//!    the beginning, so what is read-only after relocation is never writable in the program.
//! 5. It maps a stack, with a free page on each side as far as it knows.
//! 6. It starts the program, whose first instruction runs when the kernel lets it.
//!
//! By then it has closed the handle of each object that it made and unmapped each one from its own space:
//! the kernel starts no process that isn't alone with its memory.
//!
//! **No call is made a second time,** but to draw another place where one has no room. If one fails, the
//! service ends with its number, and all that it made goes with its handles.
//!
//! What can be decided without the kernel is in `intuence-loader-plan`, which runs on the host too: in
//! tests, under a fuzzer, and in the build, on the very file that this is for. Here are the calls.
#![no_std]
#![no_main]
#![deny(unsafe_code)]

#[allow(unsafe_code)]
mod window;

use intuence_kernel_client::system_kernel::kernel::client;
use intuence_kernel_client::system_kernel::kernel::server::RELEASE_FINGERPRINT;
use intuence_kernel_client::system_kernel::types::{
    MapAccess, MapFlags, MapRequest, ProcessLimits, StartRequest,
};
use intuence_kernel_client::vidl_rt::{CallError, Handle, MethodError};
use intuence_loader_outcome::{Limits, Outcome, PAGE, PROGRAM, Refusal, Step};
use intuence_loader_plan::{Abi, Access, DrawError, Kind, Known, Part, Plan, PlanError};
use intuence_rt::Start;

use crate::window::{File, Memory, Own};

intuence_rt::main!(main);

fn main(start: &Start) -> u64 {
    // The kernel names the process in every start record. One without it is as good as none.
    let Some(own) = Own::of(start) else {
        return intuence_rt::BAD_RECORD_EXIT;
    };
    let outcome = load(start, &own).map_or_else(|outcome| outcome, |()| Outcome::Ready);
    outcome.code()
}

/// Starts the program, or says why not.
fn load(start: &Start, own: &Own) -> Result<(), Outcome> {
    let file = File::of(start).ok_or(Outcome::NoImage)?;
    let known = Known::read(&window::block()).map_err(|_| Outcome::Block)?;
    let length = file.first_page(own, |page| {
        let first = page.first_chunk().ok_or(Outcome::Refused(Refusal::Image))?;
        known.file_length(first).map_err(PlanError::outcome)
    })??;
    let bytes = file.whole(own, length)?;
    let abi = Abi {
        major: start.record.abi.0,
        oldest_minor: start.record.abi_min_minor,
        newest_minor: start.record.abi.1,
    };
    let plan = Plan::new(bytes, &known, &RELEASE_FINGERPRINT, abi).map_err(PlanError::outcome)?;

    let program = Program::new()?;
    let base = program.map_parts(own, &file, &plan)?;
    let stack = program.map_stack(&plan, base)?;
    program.start(base.saturating_add(plan.entry()), stack)
}

/// The program's process, before it is started.
struct Program {
    process: Handle,
    /// Where its `system.core` starts.
    core: u64,
}

/// Pages of an object, which one call maps into the program.
struct Pages {
    object: Handle,
    /// Where they start in the object, in bytes.
    offset: u64,
    bytes: u64,
    access: MapAccess,
}

impl Program {
    fn new() -> Result<Self, Outcome> {
        client::process_create(&asked(&PROGRAM))
            .map(|made| Self {
                process: made.process,
                core: made.core,
            })
            .map_err(|error| failed(Step::CreateProcess, error))
    }

    /// Maps every part of `plan`, and fills those that are new memory. The result is the program's base.
    fn map_parts(&self, own: &Own, file: &File, plan: &Plan<'_>) -> Result<u64, Outcome> {
        let mut base = None;
        for part in plan.parts() {
            let access = match part.access {
                Access::Read => MapAccess::READ,
                Access::ReadExecute => MapAccess::READ.union(MapAccess::EXECUTE),
                Access::ReadWrite => MapAccess::READ.union(MapAccess::WRITE),
            };
            let bytes = part.bytes();
            match part.kind {
                Kind::File { offset } => {
                    let pages = Pages {
                        object: file.object(),
                        offset,
                        bytes,
                        access,
                    };
                    self.map_part(plan, part, &pages, &mut base, Step::MapFromFile)?;
                }
                Kind::Made { filled } => {
                    let mut memory = Memory::new(part.pages, Step::MakeMemory)?;
                    let pages = Pages {
                        object: memory.object(),
                        offset: 0,
                        bytes,
                        access,
                    };
                    // The program gets it first, since the lowest part's place is the base, and the
                    // relocations need that. It can't see it yet: it has no thread.
                    let base = self.map_part(plan, part, &pages, &mut base, Step::MapMemory)?;
                    if filled != 0 {
                        // The plan has read every relocation, so none fails now.
                        memory
                            .fill(own, filled, |out| plan.fill(part, base, self.core, out))?
                            .map_err(|_| Outcome::Refused(Refusal::Relocations))?;
                    }
                    memory.close()?;
                }
            }
        }
        // An image with code has a part.
        base.ok_or(Outcome::Refused(Refusal::Image))
    }

    /// Maps `part`, whose pages are `pages`, where it belongs. With no `base` yet, `part` is the lowest
    /// one, and its place is drawn. The result is the base.
    fn map_part(
        &self,
        plan: &Plan<'_>,
        part: &Part,
        pages: &Pages,
        base: &mut Option<u64>,
        step: Step,
    ) -> Result<u64, Outcome> {
        if let Some(base) = *base {
            self.map(pages, Some(base.saturating_add(part.at)), step)?;
            return Ok(base);
        }
        let drawn = plan
            .draw_image(
                self.core,
                |_| self.map(pages, None, Step::DrawPlace),
                |at, _| self.drop_place(pages, at),
            )
            .map_err(no_place)?;
        *base = Some(drawn);
        Ok(drawn)
    }

    /// Maps the stack. The result is where the stack pointer starts: at the stack's end.
    fn map_stack(&self, plan: &Plan<'_>, base: u64) -> Result<u64, Outcome> {
        let memory = Memory::new(plan.stack_pages(), Step::MakeStack)?;
        let pages = Pages {
            object: memory.object(),
            offset: 0,
            bytes: plan.stack_pages().saturating_mul(PAGE),
            access: MapAccess::READ.union(MapAccess::WRITE),
        };
        let lowest = plan
            .draw_stack(
                base,
                self.core,
                || self.map(&pages, None, Step::MapStack),
                |at| self.drop_place(&pages, at),
            )
            .map_err(no_place)?;
        memory.close()?;
        Ok(lowest.saturating_add(pages.bytes))
    }

    /// Maps `pages` at `at`, or where the kernel draws a place. The result is where they are.
    fn map(&self, pages: &Pages, at: Option<u64>, step: Step) -> Result<u64, Outcome> {
        let request = MapRequest {
            access: Some(pages.access),
            flags: Some(if at.is_some() {
                MapFlags::FIXED
            } else {
                MapFlags::NONE
            }),
            offset: Some(pages.offset),
            length: Some(pages.bytes),
            address: Some(at.unwrap_or(0)),
        };
        client::memory_map(self.process, pages.object, &request)
            .map_err(|error| failed(step, error))
    }

    /// Takes `pages` away from `at`, where not everything has room.
    fn drop_place(&self, pages: &Pages, at: u64) -> Result<(), Outcome> {
        client::memory_unmap(self.process, at, pages.bytes)
            .map_err(|error| failed(Step::DropPlace, error))
    }

    /// Starts it at `entry` with the stack pointer `stack`. It gets no handle from the service.
    fn start(&self, entry: u64, stack: u64) -> Result<(), Outcome> {
        let request = StartRequest {
            entry: Some(entry),
            stack: Some(stack),
            thread_pointer: Some(0),
        };
        client::process_start(self.process, &request, &[], &[])
            .map_err(|error| failed(Step::StartProcess, error))
    }
}

/// `limits` as `process_create` takes them. A limit that is new doesn't compile here until somebody has
/// said what it is.
fn asked(limits: &Limits) -> ProcessLimits {
    let Limits {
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
    ProcessLimits {
        handles: Some(handles),
        message_bytes: Some(message_bytes),
        committed_bytes: Some(committed_bytes),
        channels: Some(channels),
        events: Some(events),
        ports: Some(ports),
        bindings: Some(bindings),
        bindings_per_port: Some(bindings_per_port),
        mappings: Some(mappings),
        change_burst: Some(change_burst),
        changes_per_second: Some(changes_per_second),
        threads: Some(threads),
    }
}

/// Why no place was found.
fn no_place(error: DrawError<Outcome>) -> Outcome {
    match error {
        DrawError::Map(outcome) | DrawError::Unmap(outcome) => outcome,
        DrawError::NoPlace => Outcome::NoPlace,
    }
}

/// The kernel refused the call of `step`.
fn failed<E: MethodError>(step: Step, error: CallError<E>) -> Outcome {
    let status = match error {
        CallError::Method(error) => error.status(),
        CallError::Refused(status)
        | CallError::Undeclared(status)
        | CallError::Transport(status) => status,
        // The request could not be written down, so there was no call, and no status.
        _ => 0,
    };
    Outcome::failed(step, status)
}
