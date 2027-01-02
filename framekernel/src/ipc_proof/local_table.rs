//! A case of "IPC and handles": no processor has a local descriptor table.
//!
//! On every processor that is online, one after the other, two programs each set RFLAGS.AC and then load ES with a
//! selector of such a table ([`crate::local_table`]): the first entry's, and the one of a data descriptor that the
//! program has in a page of its own. Each must end by a general protection fault that names its selector.

use core::fmt::{self, Write};

use intuence_frame::proof_programs::{self, SCRIPT};

use super::Arg::Imm;
use super::{Image, LIMITS, Step, Want, await_end, start_program_placed, value_at};
use crate::console::Console;
use crate::cpu::CpuIndex;
use crate::local_table::{AC, AT, Case, DESCRIPTOR, FIRST, Fault, OWN};
use crate::paging::Access;
use crate::process::{Ending, Placement};

/// The interpreter's step that sets RFLAGS.AC, reports it, and loads ES.
const PSEUDO_LOAD_ES: u64 = -15i64 as u64;

const _: () = assert!(AC == proof_programs::AC as u64);

/// The image of `case`'s program.
fn image(case: &Case) -> Option<Image> {
    let mut image = Image::new(LIMITS, proof_programs::script())?;
    let load = Step {
        name: "",
        number: PSEUDO_LOAD_ES,
        args: [Imm(case.selector), Imm(0), Imm(0), Imm(0), Imm(0), Imm(0)],
        want: Want::Value(AC),
    };
    if *case == OWN {
        image.map(AT, 1, Access::ReadWrite)?;
        image.write(AT, &DESCRIPTOR.to_le_bytes())?;
        image.script(&[
            value_at("", AT, DESCRIPTOR & 0xFFFF_FFFF),
            value_at("", AT + 4, DESCRIPTOR >> 32),
            load,
        ])?;
    } else {
        image.script(&[load])?;
    }
    Some(image)
}

/// How a case's program ended on one processor.
struct End {
    selector: u64,
    /// Whether it did as it must.
    right: bool,
    /// Whether its reports before its last step are the ones that it must make.
    came_to_it: bool,
    ending: Option<Ending>,
}

impl fmt::Display for End {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the one with {:#x} ", self.selector)?;
        if !self.came_to_it {
            f.write_str("reported something else first and ")?;
        }
        match self.ending {
            Some(Ending::Faulted {
                vector,
                error,
                address,
            }) => write!(
                f,
                "ended by vector {vector} with error code {error:#x}, address {address:#x}"
            ),
            Some(Ending::Exited(_)) => f.write_str("went on"),
            Some(_) => f.write_str("had a call refused"),
            None => f.write_str("had not ended"),
        }
    }
}

/// Runs `case`'s program on `cpu`, pinned there. `None` once the step that refused it is printed.
fn run(com1: &mut Console, cpu: CpuIndex, tsc_hz: u64, case: &Case) -> Option<End> {
    let process = start_program_placed(
        com1,
        cpu,
        "local descriptor table",
        image(case),
        SCRIPT,
        Placement::Pinned,
    )?;
    await_end(&process, tsc_hz, 5);
    let reports = process.reports();
    let ending = process.ending();
    let fault = match ending {
        Some(Ending::Faulted {
            vector,
            error,
            address,
        }) => Some(Fault {
            vector,
            error,
            address,
        }),
        _ => None,
    };
    Some(End {
        selector: case.selector,
        right: case.as_it_must(&reports, fault),
        came_to_it: reports == case.reports,
        ending,
    })
}

/// Runs both programs on each of `cpus`, and says on how many both did as they must. Each other processor has a line of
/// its own before that, with how both ended there.
pub(super) fn prove(com1: &mut Console, cpus: &[CpuIndex], tsc_hz: u64) -> bool {
    let mut as_they_must = 0_usize;
    for &cpu in cpus {
        let Some(first) = run(com1, cpu, tsc_hz, &FIRST) else {
            return false;
        };
        let Some(own) = run(com1, cpu, tsc_hz, &OWN) else {
            return false;
        };
        if first.right && own.right {
            as_they_must = as_they_must.saturating_add(1);
        } else {
            let _ = writeln!(
                com1,
                "intuence-kernel: ipc: local descriptor table: CPU {}: {first}; {own}",
                cpu.get()
            );
        }
    }
    let right = as_they_must == cpus.len() && as_they_must != 0;
    let _ = writeln!(
        com1,
        "intuence-kernel: ipc: local descriptor table: programs that loaded ES with {:#x}, its first entry, and with {:#x}, for a data descriptor of their own, ended by vector 13 with error codes {:#x} and {:#x} on {as_they_must} of {} processors{}",
        FIRST.selector,
        OWN.selector,
        FIRST.error,
        OWN.error,
        cpus.len(),
        if right { "" } else { ": ipc failed" }
    );
    right
}
