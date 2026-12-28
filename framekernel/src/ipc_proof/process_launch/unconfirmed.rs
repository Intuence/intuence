//! The panic boot's part on a start whose child has an object that a processor may still write (ADR-0005
//! K4 (6) and K9 (14); TASKS item 246). The last mapping of the object outside the child is gone, but a
//! processor in that address space never confirmed it. No count holds that processor, so the object itself
//! is marked, and a process that has it mapped isn't started.
//!
//! It is in that boot and no other because it keeps a processor out of reach for seconds ([`keep_away`]),
//! which every other proof would feel. There are two launchers, each with one child, whose stack is the
//! object. Each loses its own mapping of that object in another way ([`Way`]):
//!
//! - **By its own unmap,** which is told `timed_out`.
//! - **By the kernel,** which made the mapping and couldn't tell its address. Ring 3 can't make that happen
//!   at will, so the kernel makes the map in the launcher's name.
//!
//! The launcher closes its handle too. Then the child's mapping is the only thing that names the object, so
//! nothing but the mark can refuse the start. It is refused while the processor stays in the launcher's
//! space, and also once it has left: the mark is for good.
//!
//! **The control:** the launcher gives the same child a new object for its stack, and loses its own mapping
//! of it in the same way, but now every processor answers. That start is done, and the child runs.
#![forbid(unsafe_code)]

use core::fmt::Write;
use core::ops::Range;

use intuence_abi::{Error, OK};

use super::super::display::unreached::{keep_away, let_go};
use super::super::memory_objects::{
    FIXED, OBJECT_1, PLENTY, READ_WRITE, create_object, limits, map_object, out, unmap_mapping,
};
use super::super::ready::{kernel_channel, tell};
use super::super::{Script, close, h, slot_addr};
use super::races::{child_in, has_run, start_bare};
use super::{
    A, ASKED_LIMITS, CHILD, CHILD_STACK, CORE, GO, Guarded, INTO_CHILD, INTO_OWN, ITSELF, MAPPED,
    O, OWN_AT, aim, costs, outfit, pinned, process_create, reached, until_told,
};
use crate::console::Console;
use crate::cpu::CpuIndex;
use crate::handles::Need;
use crate::mapping::{PAGE, Request};
use crate::memory_object::{self, object_of};
use crate::process::{Ending, Launches, Limits, Process};
use crate::sched;

/// How each line of it begins.
const LINE: &str = "intuence-kernel: panic boot: unconfirmed";

/// How the launcher's own mapping of its child's stack goes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Way {
    /// By its own unmap.
    Unmapped,
    /// By the kernel, which made it and couldn't tell its address.
    TakenBack,
}

impl Way {
    /// The launcher's steps that give its child a new object for its stack. It keeps its handle.
    fn offer(self, s: &mut Script) {
        s.call(create_object(OBJECT_1, O, OK));
        s.call(map_object(h(A), h(O), INTO_CHILD, out(MAPPED), OK));
        if self == Self::Unmapped {
            s.call(map_object(h(ITSELF), h(O), INTO_OWN, out(MAPPED), OK));
        }
    }

    /// Its steps that give up all that it has of the object. If one is an unmap, it must return `want`.
    fn give_up(self, s: &mut Script, want: i64) {
        s.call(close("", h(O), OK));
        if self == Self::Unmapped {
            s.call(unmap_mapping(h(ITSELF), OWN_AT, PAGE, want));
        }
    }

    /// The kernel's part, before the launcher's handle goes: whether it went as it must.
    fn take_back(self, launcher: &Process) -> bool {
        self == Self::Unmapped || untold(launcher) == Some(Err(Error::Fault))
    }

    /// What was done, for the line.
    const fn done(self) -> &'static str {
        match self {
            Self::Unmapped => "a launcher unmapped its child's stack from its own space",
            Self::TakenBack => {
                "the kernel took back a launcher's own mapping of its child's stack, whose address it could not tell"
            }
        }
    }
}

/// A map of the object in the launcher's slot [`O`] into its own space, in its name, whose address can't be
/// told. The kernel's own reference to the object is gone again on return.
fn untold(launcher: &Process) -> Option<Result<u64, Error>> {
    let handle = launcher.memory()?.read_u64(slot_addr(O))?;
    let (object, held) = object_of(launcher, handle, Need::NOTHING).ok()?;
    let request = Request {
        access: READ_WRITE,
        flags: FIXED,
        offset: 0,
        length: PAGE,
        address: OWN_AT,
    };
    let report = |_: u64| -> Result<(), Error> { Err(Error::Fault) };
    Some(memory_object::map(
        launcher, launcher, &object, held, &request, &report,
    ))
}

/// One launcher on `on`, whose own mapping goes in `way` while `away` is in its space and answers nothing.
/// `None` if something of it could not be set up. The processor may still be kept away then.
fn one(com1: &mut Console, way: Way, [on, away]: [CpuIndex; 2], tsc_hz: u64) -> Option<bool> {
    let (cost, _) = costs(CHILD)?;
    let bound = Limits {
        children: cost,
        ..limits(1, 1, PLENTY)
    };
    let mut program = outfit(bound, Launches::Start, CHILD.handles)?;
    let s = &mut program.script;
    let refused = Error::InvalidArgs.raw();
    s.call(process_create(ASKED_LIMITS, A, out(CORE), OK));
    way.offer(s);
    let made = 0..s.reported();
    until_told(s);
    way.give_up(s, Error::TimedOut.raw());
    let given_up = made.end..s.reported();
    s.call(start_bare(h(A), refused));
    let while_it_stays = given_up.end..s.reported();
    until_told(s);
    s.call(start_bare(h(A), refused));
    let once_it_left = while_it_stays.end..s.reported();
    s.call(unmap_mapping(h(A), CHILD_STACK, PAGE, OK));
    way.offer(s);
    let made_again = once_it_left.end..s.reported();
    until_told(s);
    way.give_up(s, OK);
    s.call(start_bare(h(A), OK));
    let control = made_again.end..s.reported();

    let ready = Guarded::new(program)?;
    let (holder, go) = kernel_channel(&ready, GO)?;
    let launcher = &ready.process;
    pinned(&ready, on)?;
    let there = |part: &Range<usize>| reached(launcher, part.end, tsc_hz);
    let on_to = |part: &Range<usize>| tell(&holder, go) && there(part);
    if !there(&made) {
        ready.explain(com1, "panic boot", "process.launch");
        return None;
    }
    let child = child_in(launcher, A)?;
    let space = launcher.memory()?;
    aim(launcher, &space)?;

    keep_away(&ready, away, tsc_hz)?;
    let taken = way.take_back(launcher);
    let tried = on_to(&while_it_stays);
    let unconfirmed = space.change_unconfirmed();
    let left = let_go(tsc_hz);

    let tried_again = on_to(&made_again);
    let taken_again = way.take_back(launcher);
    let done = on_to(&control);
    let confirmed = !space.change_unconfirmed();
    drop(space);
    let ran = has_run(&child, tsc_hz);
    let gone =
        ready.gone(tsc_hz, sched::OTHERS_PATIENCE) && launcher.ending() == Some(Ending::Exited(0));

    let unanswered = taken && tried && unconfirmed && ready.right_in(&given_up);
    let refused = tried && ready.right_in(&while_it_stays);
    let for_good = left && tried_again && ready.right_in(&once_it_left);
    let again = ready.right_in(&made_again) && taken_again && ready.right_in(&control);
    let control = again && done && confirmed && ran && gone;
    let ok = unanswered && refused && for_good && control;
    let _ = writeln!(
        com1,
        "{LINE}: {}, while CPU {} there answered nothing: {unanswered}; a start of the child was refused: {refused}, and once that processor had left: {for_good}; with a new stack and every processor's answer it was started and ran: {control}{}",
        way.done(),
        away.get(),
        if ok { "" } else { ": panic boot failed" }
    );
    ready.explain(com1, "panic boot", "process.launch");
    Some(ok)
}

/// Both ways, on a machine with the two processors they need besides the boot processor. `false` if a part
/// of it did not hold, or could not be set up, which it says.
pub(crate) fn prove(com1: &mut Console, cpus: [CpuIndex; 2], tsc_hz: u64) -> bool {
    let mut held = true;
    for way in [Way::Unmapped, Way::TakenBack] {
        held &= one(com1, way, cpus, tsc_hz).unwrap_or_else(|| {
            let_go(tsc_hz);
            let _ = writeln!(com1, "{LINE}: it could not be set up: panic boot failed");
            false
        });
    }
    held
}
