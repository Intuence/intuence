//! TASKS item 430: which checks have nothing to test on each of our own machines, and why (ADR-0013 Amendment 6, N2).
//!
//! The kernel's own list ([`bootproof::EXPECTED_EMPTY`]) is the same on every machine of a build. A test knows its
//! machine better: it takes parts away on purpose. So each start of ours is held to its own list, made here from what
//! its machine has ([`Machine`]). The verdict must name exactly those checks. One more or one less fails the start, and
//! the message names it. No name comes onto a list because a run said so: each has a part of the machine as its reason.
//!
//! **Where the reasons come from.** The verdict names the checks without their reasons. The alpha's last page and its
//! record have them. The tests draw the page again, and for a check on the machine's list they take the reason from that
//! list ([`Accepted::why`]). A record that alone is wrong passes that, so its own reasons are held against the list too
//! ([`Accepted::has_the_reasons_of`]).
//!
//! **IBPB** is the one name that the processor decides. QEMU's software processor of the version that the package is
//! tested with offers none. Under any other the kernel's own line says it ([`offered`]). Under KVM that line is held
//! against the flags of this computer's processor too ([`against_the_host`]), because the line and the check's answer
//! come from the same field of the kernel's: one misreading would turn both. That comparison only prints.

use framekernel::alpha_page::{self, RECORDED_EMPTY};
use framekernel::aml_proof;
use framekernel::bootproof::{self, NOTHING_TO_TEST, Proof, Why};

use crate::{Accel, BOOT_VERDICT, Result};

/// What is known of whether the machine's processor offers IBPB.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Guard {
    /// It never does: QEMU's software processor, of the version that the package is tested with.
    Never,
    /// The kernel's own line says it. The processor isn't this computer's own, so its flags say nothing about it.
    Said,
    /// The kernel's own line says it, and the processor is this computer's own, under KVM.
    OfThisComputer,
}

/// What is known of IBPB on the processor `cpu`, as QEMU is given it, with `accel`. `tested` says whether this QEMU is of
/// the version that the package is tested with. Under KVM only the model `host` is this computer's own processor: with
/// any other, a difference from its flags would come from the machine's settings.
pub(crate) fn guard(accel: Accel, cpu: &str, tested: bool) -> Guard {
    let mut parts = cpu.split(',');
    let own = parts.next() == Some("host") && !parts.any(|part| part.contains("ibpb"));
    match accel {
        Accel::Tcg if tested => Guard::Never,
        Accel::Kvm if own => Guard::OfThisComputer,
        Accel::Tcg | Accel::Kvm => Guard::Said,
    }
}

/// What a machine of ours has of the parts without which a check has nothing to test. Whoever starts it says so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each field is one part of the machine, which is there or is not"
)]
pub(crate) struct Machine {
    /// A second processor.
    pub(crate) second_processor: bool,
    /// An i8042, and with it a keyboard.
    pub(crate) i8042: bool,
    /// An 8254 whose interrupt can be routed.
    pub(crate) pit: bool,
    /// A screen that the kernel can lend.
    pub(crate) screen: bool,
    /// The virtio network card that the kernel knows.
    pub(crate) network_card: bool,
    /// The NVMe disk of the boot tests.
    pub(crate) disk: bool,
    /// An IOMMU.
    pub(crate) iommu: bool,
    /// A program that the boot loader hands over, and that the kernel does not refuse.
    pub(crate) program: bool,
    /// A Loader Service in the kernel's build. Every kernel has one since TASKS item 275.
    pub(crate) loader_service: bool,
    /// An instruction for random numbers.
    pub(crate) randomness: bool,
    /// Firmware tables that the kernel can read.
    pub(crate) tables: bool,
    /// What is known of IBPB.
    pub(crate) guard: Guard,
}

impl Machine {
    /// `boot-test`'s own machine: it has all that the checks need, but for IBPB.
    pub(crate) const WHOLE: Self = Self {
        second_processor: true,
        i8042: true,
        pit: true,
        screen: true,
        network_card: true,
        disk: true,
        iommu: true,
        program: true,
        loader_service: true,
        randomness: true,
        tables: true,
        guard: Guard::Never,
    };

    /// The package's machine and its kernel, on a medium that has a program, as `boot-alpha` starts them. It has a
    /// keyboard since TASKS item 444, and with it all that `boot-test`'s has.
    pub(crate) const ALPHA: Self = Self::WHOLE;

    /// The package as a tester has it: the same, since it has the program's file (TASKS item 275).
    pub(crate) const PACKAGE: Self = Self::ALPHA;

    /// Why the check `proof` has nothing to test on this machine, if it has nothing, where its processors offer IBPB or
    /// do not, as `ibpb` says. Where two parts are missing, the reason is the one that the check comes to first.
    fn why(&self, proof: Proof, ibpb: bool) -> Option<Why> {
        let missing = |there: bool| (!there).then_some(Why::Missing);
        let did_not_work = |there: bool| (!there).then_some(Why::DidNotWork);
        match proof {
            Proof::IoApic => did_not_work(self.pit),
            Proof::Iommu | Proof::BusMastering => missing(self.iommu),
            Proof::SealedImage => did_not_work(self.program),
            Proof::MigrationIntegrity
            | Proof::MigrationDelivery
            | Proof::LoadBalancing
            | Proof::Affinity
            | Proof::Classes => {
                missing(self.second_processor).or_else(|| did_not_work(self.tables))
            }
            Proof::Display | Proof::FirstFrame => did_not_work(self.screen),
            Proof::Ibpb => missing(ibpb),
            Proof::I8042 => missing(self.i8042),
            // The interrupt's way needs the tables, and the keyboard's program needs randomness and the screen.
            Proof::Keyboard => missing(self.i8042)
                .or_else(|| did_not_work(self.tables && self.randomness && self.screen)),
            Proof::FirstFile => missing(self.loader_service),
            Proof::Nvme => missing(self.disk),
            Proof::NetworkCard => missing(self.network_card),
            Proof::IommuDevices => missing(self.disk && self.iommu),
            Proof::IoApicRemapped => did_not_work(self.pit).or_else(|| missing(self.iommu)),
            // Every other check always has something to test on our machines. Of those that the kernel's table names,
            // they are the two of the NUMA tables and the AML interpreter: QEMU always gives its own tables.
            _ => None,
        }
    }

    /// The checks that have nothing to test on this machine, each with its reason, in the order of their table, which is
    /// the verdict's.
    fn list(&self, ibpb: bool) -> Vec<(Proof, Why)> {
        Proof::ALL
            .iter()
            .filter_map(|&proof| self.why(proof, ibpb).map(|why| (proof, why)))
            .collect()
    }
}

/// The checks that had nothing to test in one start, which are exactly those of its machine's list, with the list's
/// reasons. Only [`check`] makes one, so whoever asks for one has had the start judged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Accepted {
    list: Vec<(Proof, Why)>,
}

impl Accepted {
    /// The reason that the machine's list has for `proof`, if it names it.
    pub(crate) fn why(&self, proof: Proof) -> Option<Why> {
        let row = self.list.iter().find(|(one, _)| *one == proof);
        row.map(|&(_, why)| why)
    }

    /// Fails unless the verdict in `serial` names exactly these checks as having had nothing to test. An [`Accepted`]
    /// does not hold the record that it was made for, so whoever is handed the two together asks this.
    pub(crate) fn is_of(&self, serial: &str) -> Result {
        let accepted: Vec<&str> = self.list.iter().map(|(proof, _)| proof.name()).collect();
        let named = named(serial);
        if named == accepted {
            return Ok(());
        }
        Err(format!(
            "this record was not judged by the list that stands beside it (TASKS item 430): the verdict names {named:?} as having had nothing to test, and the list {accepted:?}"
        ))
    }

    /// Fails unless the record `serial` of the alpha's kernel gives for each of these checks the list's reason
    /// ([`recorded_why`]), and has as many rows for checks with nothing to test as the list has checks. The verdict has
    /// no reasons, and what is drawn again goes by the list's, so a record that is wrong in a reason alone, or that has
    /// a row too many, can pass all else.
    pub(crate) fn has_the_reasons_of(&self, serial: &str) -> Result {
        for &(proof, listed) in &self.list {
            let recorded = recorded_why(serial, proof)?;
            if recorded != listed {
                return Err(format!(
                    "the record's reason for {} is not the one of this machine's list (TASKS item 430): {}, and not {}",
                    proof.name(),
                    in_short(recorded),
                    in_short(listed)
                ));
            }
        }
        // Each check of the list has a row by now, so one more is a second one, or one for another check.
        let rows: Vec<&str> = serial
            .lines()
            .filter_map(|line| line.strip_prefix(RECORDED_EMPTY))
            .collect();
        if rows.len() == self.list.len() {
            return Ok(());
        }
        Err(format!(
            "the record's rows for checks with nothing to test are {}, and this machine's list has {} (TASKS item 430): {rows:?}",
            rows.len(),
            self.list.len()
        ))
    }
}

/// `why` in the short words of xtask's own lines. The kernel's record has others ([`recordable`]).
fn in_short(why: Why) -> &'static str {
    match why {
        Why::Missing => "missing",
        Why::DidNotWork => "did not work",
    }
}

/// The checks that the verdict in `serial` names as having had nothing to test, by their names, in its order.
pub(crate) fn named(serial: &str) -> Vec<&str> {
    crate::alpha::verdict_list(serial, NOTHING_TO_TEST)
}

/// Fails unless the verdict in `serial` names as empty exactly the checks that have nothing to test on `machine`.
pub(crate) fn check(serial: &str, machine: &Machine) -> Result<Accepted> {
    if !serial.lines().any(|line| line.starts_with(BOOT_VERDICT)) {
        return Err("there is no verdict to read the checks with nothing to test from".into());
    }
    let ibpb = offered(serial)?;
    if ibpb && machine.guard == Guard::Never {
        return Err(
            "the kernel says that QEMU's software processor offers IBPB, which the version that the package is tested with does not"
                .into(),
        );
    }
    let list = machine.list(ibpb);
    let wanted: Vec<&str> = list.iter().map(|(proof, _)| proof.name()).collect();
    let named = named(serial);
    if named == wanted {
        return Ok(Accepted { list });
    }
    let beyond = |some: &[&str], others: &[&str]| -> String {
        let names: Vec<&str> = some
            .iter()
            .filter(|name| !others.contains(name))
            .copied()
            .collect();
        if names.is_empty() {
            "none".into()
        } else {
            names.join(", ")
        }
    };
    Err(format!(
        "the checks with nothing to test are not this machine's (TASKS item 430): too many: {}; missing: {}; the verdict names {named:?}, and the machine's list {wanted:?}",
        beyond(&named, &wanted),
        beyond(&wanted, &named)
    ))
}

/// [`check`], after the lines that say what it judges by: the machine's list, what the kernel says of IBPB, and the
/// name of the firmware's table. A start that is refused has said them by then. Under KVM one more line holds the
/// kernel's word on IBPB against this computer's own flags.
pub(crate) fn judge(serial: &str, machine: &Machine) -> Result<Accepted> {
    println!("{}", said(serial, machine));
    if machine.guard == Guard::OfThisComputer {
        let flags = std::fs::read_to_string(CPUINFO).map_err(|e| format!("{CPUINFO}: {e}"));
        let flags = flags.map_or_else(Flags::Unread, |text| flags_of(&text));
        println!("{}", against_the_host(&flags, offered(serial).ok()));
    } else if machine.guard == Guard::Said {
        println!(
            "xtask: IBPB, not held against this computer's own flags: the machine's processor is another one"
        );
    }
    check(serial, machine)
}

/// What [`judge`] prints before it judges.
fn said(serial: &str, machine: &Machine) -> String {
    let ibpb = offered(serial);
    let list: Vec<String> = machine
        .list(ibpb.as_ref().is_ok_and(|&offered| offered))
        .iter()
        .map(|&(proof, why)| format!("{} ({})", proof.name(), in_short(why)))
        .collect();
    let list = if list.is_empty() {
        "no check".into()
    } else {
        list.join(", ")
    };
    let ibpb = match ibpb {
        Ok(true) => "offered".into(),
        Ok(false) => "not offered".into(),
        Err(e) => format!("not known: {e}"),
    };
    let table = serial
        .lines()
        .filter_map(|line| line.strip_prefix(aml_proof::LINE))
        .find(|line| line.contains("DSDT rev "))
        .unwrap_or("the record names no DSDT");
    format!(
        "xtask: nothing to test on this machine, by its list: {list}; IBPB, by the kernel's line: {ibpb}; the firmware's table: {table}"
    )
}

/// How each of the kernel's lines on the processors' controls begins.
const CONTROLS: &str = "intuence-kernel: speculation: ";

/// Whether the kernel's lines in `serial` say that a processor offers IBPB. Each line that has the controls of one
/// processor, or of all of them alike, must say one of the two: the kernel is ours, and the form of its line is fixed.
/// The check has nothing to test only if no processor offers it.
pub(crate) fn offered(serial: &str) -> Result<bool> {
    let mut lines = 0;
    let mut any = false;
    for line in serial.lines() {
        // "1 processor: on: …", "2 processors alike: on: …" or "processor 1: on: …".
        let Some((_, controls)) = line
            .strip_prefix(CONTROLS)
            .and_then(|line| line.split_once(": on: "))
        else {
            continue;
        };
        let unread =
            || format!("the kernel's line on the processors' controls has another form: {line:?}");
        let (on, rest) = controls.split_once("; lookups: ").ok_or_else(unread)?;
        let (_, rest) = rest.split_once("; not offered: ").ok_or_else(unread)?;
        let (lacks, _) = rest.split_once("; TSA: ").ok_or_else(unread)?;
        let has = |items: &str, name: &str| items.split(", ").any(|item| item == name);
        let on = has(on, Proof::Ibpb.name());
        if on == has(lacks, "IBPB") {
            return Err(format!(
                "the kernel's line says neither or both of that IBPB is on and that it is not offered: {line:?}"
            ));
        }
        any |= on;
        lines += 1;
    }
    if lines == 0 {
        return Err("the record has no line on the processors' controls".into());
    }
    Ok(any)
}

/// Where Linux says what this computer's processors have.
const CPUINFO: &str = "/proc/cpuinfo";

/// What this computer's own flags say of IBPB.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Flags {
    /// Each processor has it.
    InEach,
    /// None has it.
    InNone,
    /// They do not say, and why.
    Unread(String),
}

/// What `cpuinfo`, the text of [`CPUINFO`], says of IBPB: the word by itself in each processor's row of flags.
fn flags_of(cpuinfo: &str) -> Flags {
    let rows: Vec<bool> = cpuinfo
        .lines()
        .filter_map(|line| line.split_once(':'))
        .filter(|(name, _)| name.trim() == "flags")
        .map(|(_, flags)| flags.split_whitespace().any(|flag| flag == "ibpb"))
        .collect();
    let with = rows.iter().filter(|&&has| has).count();
    match (with, rows.len()) {
        (_, 0) => Flags::Unread(format!("{CPUINFO} has no row of flags")),
        (0, _) => Flags::InNone,
        (with, all) if with == all => Flags::InEach,
        (with, all) => Flags::Unread(format!("{with} of its {all} processors have the flag")),
    }
}

/// The line that holds the kernel's word on IBPB, `kernel`, against this computer's own `flags`. It names both sides
/// each time, and it fails nothing (the Founder session, 2026-12-26): a difference is a question to that session before
/// the merge, since the machine's list would then rest on a line that may be wrong.
fn against_the_host(flags: &Flags, kernel: Option<bool>) -> String {
    let host = match flags {
        Flags::InEach => "this computer's flags have ibpb",
        Flags::InNone => "this computer's flags have no ibpb",
        Flags::Unread(_) => "this computer's flags could not be read",
    };
    let said = match kernel {
        Some(true) => "the kernel says that it is offered",
        Some(false) => "the kernel says that it is not offered",
        None => "the kernel does not say whether it is offered",
    };
    let come_to = match (flags, kernel) {
        (Flags::Unread(why), _) => format!("left open: {why}"),
        (_, None) => "left open".into(),
        (Flags::InEach, Some(true)) | (Flags::InNone, Some(false)) => "they agree".into(),
        (Flags::InEach, Some(false)) | (Flags::InNone, Some(true)) => {
            "THEY DIFFER, which is a question to the Founder session before the merge".into()
        }
    };
    format!("xtask: IBPB, held against this computer's own flags: {host}, and {said}: {come_to}")
}

/// Every row that the record of the alpha's kernel can have for a check with nothing to test, behind [`RECORDED_EMPTY`]:
/// the check, a reason that the kernel's own table has for it, and the words in the brackets
/// ([`alpha_page::why_empty`]). No check has the same words for two reasons.
pub(crate) fn recordable() -> impl Iterator<Item = (Proof, Why, &'static str)> {
    bootproof::CAN_BE_EMPTY.iter().flat_map(|row| {
        [Why::Missing, Why::DidNotWork]
            .into_iter()
            .filter(move |&why| row.words(why).is_some())
            .map(move |why| (row.proof, why, alpha_page::why_empty(row.proof, why)))
    })
}

/// The reason that the record `serial` of the alpha's kernel has for `proof`, a check with nothing to test.
pub(crate) fn recorded_why(serial: &str, proof: Proof) -> Result<Why> {
    let name = proof.name();
    let words = serial
        .lines()
        .filter_map(|line| line.strip_prefix(RECORDED_EMPTY))
        .find_map(|row| {
            row.strip_prefix(name)?
                .strip_prefix(" (")?
                .strip_suffix(')')
        })
        .ok_or_else(|| format!("the record does not say why {name} had nothing to test"))?;
    recordable()
        .find(|&(one, _, said)| one == proof && said == words)
        .map(|(_, why, _)| why)
        .ok_or_else(|| {
            format!("the record's reason for {name} is none that it can have: {words:?}")
        })
}

/// The kernel's line of a processor that offers IBPB, for host tests.
#[cfg(test)]
pub(crate) const OFFERS: &str = "intuence-kernel: speculation: 2 processors alike: on: enhanced IBRS, IBPB at each change of process; lookups: mask; not offered: BHI_DIS_S, RRSBA_DIS_S; TSA: open to nothing";
/// The same line of one that does not.
#[cfg(test)]
pub(crate) const LACKS: &str = "intuence-kernel: speculation: 2 processors alike: on: nothing; lookups: mask; not offered: enhanced or automatic IBRS, IBPB, STIBP; TSA: open to nothing";

/// For a host test whose made-up verdict names no check with nothing to test: what [`check`] gives for a machine that
/// has everything, IBPB too.
#[cfg(test)]
pub(crate) fn none_empty() -> Accepted {
    let machine = Machine {
        guard: Guard::Said,
        ..Machine::WHOLE
    };
    check(&format!("{OFFERS}\n{BOOT_VERDICT}\n"), &machine).expect("a machine that has everything")
}

/// For a host test that makes a record from the tally `tally`: the checks that had nothing to test in it, with its own
/// reasons, as if a machine's list had them.
#[cfg(test)]
pub(crate) fn of_tally(tally: framekernel::bootproof::Tally) -> Accepted {
    let list = Proof::ALL
        .iter()
        .filter_map(|&proof| tally.empty(proof).map(|why| (proof, why)))
        .collect();
    Accepted { list }
}

/// For a host test of what two records are compared by: the checks that the verdict in `serial` names itself, as if a
/// machine's list had them. The verdict has no reasons, and [`Accepted::is_of`] asks for none, so each has the first.
#[cfg(test)]
pub(crate) fn of_record(serial: &str) -> Accepted {
    let named = named(serial);
    let list = Proof::ALL
        .iter()
        .filter(|proof| named.contains(&proof.name()))
        .map(|&proof| (proof, Why::Missing))
        .collect();
    Accepted { list }
}

#[cfg(test)]
mod tests {
    use framekernel::bootproof::{Answer, CAN_BE_EMPTY, EXPECTED_EMPTY_IN_THE_ALPHA, Tally};

    use super::*;

    /// Checks that have nothing to test, each with its reason.
    type List = Vec<(Proof, Why)>;

    /// The five checks that need a second processor.
    const FIVE: [Proof; 5] = [
        Proof::MigrationIntegrity,
        Proof::MigrationDelivery,
        Proof::LoadBalancing,
        Proof::Affinity,
        Proof::Classes,
    ];

    /// A machine without an i8042 and with all the rest, as the package's was until TASKS item 444.
    const WITHOUT_A_KEYBOARD: Machine = Machine {
        i8042: false,
        ..Machine::WHOLE
    };

    /// A record whose processors say `controls`, with the verdict of a kernel in which `empty` had nothing to test and
    /// every other check passed, by the kernel's own writer.
    fn record(controls: &str, empty: &[(Proof, Why)]) -> String {
        let mut tally = Tally::new();
        for &proof in Proof::ALL {
            let why = empty.iter().find(|(one, _)| *one == proof);
            tally.record(
                proof,
                why.map_or(Answer::Passed, |&(_, why)| Answer::NothingToTest(why)),
            );
        }
        let mut log = format!("before\n{controls}\n");
        tally.write_verdict(&mut log).expect("a String takes it");
        log
    }

    /// The list of each of our machines as the forecast has it, which was written before any of them was started with this
    /// check: written here once more, name by name.
    #[test]
    fn each_machine_s_list_is_the_forecast_s() {
        use Why::{DidNotWork, Missing};
        let all =
            |proofs: &[Proof], why| -> List { proofs.iter().map(|&proof| (proof, why)).collect() };
        let ibpb = (Proof::Ibpb, Missing);
        let no_disk = all(&[Proof::Nvme, Proof::IommuDevices], Missing);
        let no_iommu = all(
            &[Proof::Iommu, Proof::IoApicRemapped, Proof::BusMastering],
            Missing,
        );
        let service = (Proof::FirstFile, Missing);
        let program = (Proof::SealedImage, DidNotWork);
        let whole = Machine::WHOLE;
        let machines: [(&str, Machine, List); 13] = [
            ("boot-test", whole, vec![]),
            (
                "one processor",
                Machine {
                    second_processor: false,
                    ..whole
                },
                all(&FIVE, Missing),
            ),
            (
                "another network card, or none",
                Machine {
                    network_card: false,
                    ..whole
                },
                vec![(Proof::NetworkCard, Missing)],
            ),
            (
                "no legacy devices",
                Machine {
                    i8042: false,
                    pit: false,
                    ..whole
                },
                [
                    all(&[Proof::I8042, Proof::Keyboard], Missing),
                    all(&[Proof::IoApic, Proof::IoApicRemapped], DidNotWork),
                ]
                .concat(),
            ),
            (
                "no random numbers",
                Machine {
                    randomness: false,
                    ..whole
                },
                vec![(Proof::Keyboard, DidNotWork)],
            ),
            (
                "no display",
                Machine {
                    screen: false,
                    ..whole
                },
                all(
                    &[Proof::Display, Proof::FirstFrame, Proof::Keyboard],
                    DidNotWork,
                ),
            ),
            (
                "tables that the kernel refuses, and no program",
                Machine {
                    tables: false,
                    program: false,
                    ..whole
                },
                [
                    vec![program, (Proof::Keyboard, DidNotWork)],
                    all(&FIVE, DidNotWork),
                ]
                .concat(),
            ),
            (
                "no program",
                Machine {
                    program: false,
                    ..whole
                },
                vec![program],
            ),
            (
                "no Loader Service",
                Machine {
                    loader_service: false,
                    ..whole
                },
                vec![service],
            ),
            ("boot-alpha", Machine::ALPHA, vec![]),
            ("the package", Machine::PACKAGE, vec![]),
            (
                "the package without disk, IOMMU and second processor",
                Machine {
                    disk: false,
                    iommu: false,
                    second_processor: false,
                    ..Machine::PACKAGE
                },
                [no_disk, no_iommu, all(&FIVE, Missing)].concat(),
            ),
            (
                "the package on a processor with IBPB",
                Machine {
                    guard: Guard::Said,
                    ..Machine::PACKAGE
                },
                vec![],
            ),
        ];
        let counts = machines.each_ref().map(|(_, _, list)| list.len() + 1);
        // The package's own is IBPB alone since TASKS item 444, and eleven without the three parts.
        assert_eq!(counts, [1, 6, 2, 5, 2, 4, 8, 2, 2, 1, 1, 11, 1]);
        for (name, machine, list) in machines {
            // In the order of the table, which is the verdict's.
            let sorted = |mut list: List| {
                list.sort_by_key(|&(proof, _)| proof as usize);
                list
            };
            let with = sorted(list.clone());
            assert_eq!(machine.list(true), with, "{name}");
            let without = sorted([list, vec![ibpb]].concat());
            assert_eq!(machine.list(false), without, "{name}");
            let accepted = check(&record(LACKS, &without), &machine).expect(name);
            for &proof in Proof::ALL {
                let why = without.iter().find(|(one, _)| *one == proof);
                assert_eq!(accepted.why(proof), why.map(|&(_, why)| why), "{name}");
            }
            // A processor that offers it is accepted only where it can be one that does.
            let offers = check(&record(OFFERS, &with), &machine);
            assert_eq!(offers.is_ok(), machine.guard != Guard::Never, "{name}");
        }
    }

    /// Each reason that a list gives is one that the kernel's table has for that check, on every machine that there can
    /// be: no list can ask for what the kernel never says.
    #[test]
    fn no_list_has_a_reason_that_the_kernel_cannot_give() {
        for parts in 0..1u32 << 11 {
            let has = |part: u32| parts & (1 << part) != 0;
            let machine = Machine {
                second_processor: has(0),
                i8042: has(1),
                pit: has(2),
                screen: has(3),
                network_card: has(4),
                disk: has(5),
                iommu: has(6),
                program: has(7),
                loader_service: has(8),
                randomness: has(9),
                tables: has(10),
                guard: Guard::Said,
            };
            for ibpb in [true, false] {
                for (proof, why) in machine.list(ibpb) {
                    let row = CAN_BE_EMPTY.iter().find(|row| row.proof == proof);
                    let words = row.and_then(|row| row.words(why));
                    assert!(words.is_some(), "{proof:?}, {why:?}: {machine:?}");
                }
            }
        }
    }

    /// One name more or one less fails, and the message names it. So does a name of another check in its place, and a
    /// record that has no verdict.
    #[test]
    fn one_name_more_or_less_is_refused_and_named() {
        // The package's own list has one name since TASKS item 444, and without a keyboard it has three.
        for (machine, names) in [(Machine::PACKAGE, 1), (WITHOUT_A_KEYBOARD, 3)] {
            let list = machine.list(false);
            assert_eq!(list.len(), names);
            assert!(check(&record(LACKS, &list), &machine).is_ok());
            for at in 0..list.len() {
                let mut less = list.clone();
                let (gone, _) = less.remove(at);
                let refused = check(&record(LACKS, &less), &machine).unwrap_err();
                let says = format!("too many: none; missing: {};", gone.name());
                assert!(refused.contains(&says), "{refused}");
            }
            for row in CAN_BE_EMPTY {
                if list.iter().any(|(proof, _)| *proof == row.proof) {
                    continue;
                }
                let why = [Why::Missing, Why::DidNotWork]
                    .into_iter()
                    .find(|&why| row.words(why).is_some())
                    .expect("each row has a reason");
                let more = [list.clone(), vec![(row.proof, why)]].concat();
                let refused = check(&record(LACKS, &more), &machine).unwrap_err();
                let says = format!("too many: {}; missing: none;", row.proof.name());
                assert!(refused.contains(&says), "{refused}");
            }
        }
        assert!(check(LACKS, &Machine::PACKAGE).is_err());
        assert!(check("", &Machine::WHOLE).is_err());
    }

    /// The kernel's line on IBPB: exactly one of the two, as a whole item, for every processor that has a line.
    #[test]
    fn the_kernel_s_line_says_one_of_the_two_for_every_processor() {
        assert_eq!(offered(OFFERS), Ok(true));
        assert_eq!(offered(LACKS), Ok(false));
        // An item that only has the word in it is another control.
        let returns = LACKS.replace(
            "IBPB, STIBP",
            "IBPB, an IBPB that clears return predictions",
        );
        assert_eq!(offered(&returns), Ok(false));
        let one = |cpu: usize, line: &str| {
            line.replace("2 processors alike", &format!("processor {cpu}"))
        };
        let mixed = format!("{}\n{}\n", one(0, LACKS), one(1, OFFERS));
        assert_eq!(offered(&mixed), Ok(true));
        let neither = OFFERS.replace(", IBPB at each change of process", "");
        let both = OFFERS.replace("BHI_DIS_S, ", "IBPB, ");
        let other_form = OFFERS.replace("; not offered: ", "; lacks: ");
        for wrong in [
            neither.clone(),
            both,
            other_form,
            format!("{OFFERS}\n{neither}"),
            String::new(),
            // A line of this kind that has no controls is none.
            "intuence-kernel: speculation: processor 1 left no record of its controls".into(),
        ] {
            assert!(offered(&wrong).is_err(), "{wrong}");
        }
    }

    /// Made-up flags in both directions (the Founder session's third condition), each beside each word of the kernel's:
    /// the line names both sides every time, and only two of the pairs differ.
    #[test]
    fn the_host_s_flags_are_held_against_the_kernel_s_line() {
        let cpus = |rows: &[&str]| -> String {
            let rows = rows.iter().enumerate();
            rows.map(|(cpu, flags)| {
                format!("processor\t: {cpu}\nmodel name\t: made up\nflags\t\t: {flags}\nbugs\t\t: ibpb_no_ret\n\n")
            })
            .collect()
        };
        let has = "fpu vme ibrs ibpb stibp";
        // The word as a part of another one does not count.
        let lacks = "fpu vme ibrs ibpb_exit amd_ibpb stibp";
        for (text, flags) in [
            (cpus(&[has, has]), Flags::InEach),
            (cpus(&[lacks, lacks]), Flags::InNone),
            (
                cpus(&[has, lacks]),
                Flags::Unread("1 of its 2 processors have the flag".into()),
            ),
            (
                "processor\t: 0\n".into(),
                Flags::Unread("/proc/cpuinfo has no row of flags".into()),
            ),
            (
                String::new(),
                Flags::Unread("/proc/cpuinfo has no row of flags".into()),
            ),
        ] {
            assert_eq!(flags_of(&text), flags, "{text}");
        }
        let unread = Flags::Unread("no such file".into());
        for (flags, kernel, ends) in [
            (&Flags::InEach, Some(true), "they agree"),
            (&Flags::InNone, Some(false), "they agree"),
            (
                &Flags::InEach,
                Some(false),
                "THEY DIFFER, which is a question to the Founder session before the merge",
            ),
            (
                &Flags::InNone,
                Some(true),
                "THEY DIFFER, which is a question to the Founder session before the merge",
            ),
            (&unread, Some(true), "left open: no such file"),
            (&unread, Some(false), "left open: no such file"),
            (&Flags::InEach, None, "left open"),
        ] {
            let line = against_the_host(flags, kernel);
            assert!(line.ends_with(&format!(": {ends}")), "{line}");
            assert!(line.contains("this computer's flags "), "{line}");
            assert!(line.contains(", and the kernel "), "{line}");
        }
    }

    /// What each processor says of IBPB before the start: only the tested software processor is sure to lack it, and only
    /// `host` under KVM is this computer's own.
    #[test]
    fn only_this_computer_s_own_processor_is_held_against_its_flags() {
        for (accel, cpu, tested, guard_is) in [
            (Accel::Tcg, "max", true, Guard::Never),
            (Accel::Tcg, "max,tcg-cpuid=off", true, Guard::Never),
            (Accel::Tcg, "max", false, Guard::Said),
            (Accel::Kvm, "host", true, Guard::OfThisComputer),
            (Accel::Kvm, "host,kvm=off", false, Guard::OfThisComputer),
            (Accel::Kvm, "host,-ibpb", true, Guard::Said),
            (Accel::Kvm, "Skylake-Server", true, Guard::Said),
        ] {
            assert_eq!(guard(accel, cpu, tested), guard_is, "{cpu}, {tested}");
        }
    }

    /// What is printed before a start is judged: the list with its reasons, the kernel's word on IBPB and the
    /// firmware's table by its name, also where the start is refused. That QEMU 8.2.2, which Ubuntu 24.04 has, gives its
    /// table the same name is a guess until its first record is there: no saved one has the line.
    #[test]
    fn what_a_start_is_judged_by_is_said_first() {
        let dsdt = "intuence-kernel: aml: DSDT rev 1, 8341 bytes, OEM \"BOCHS \", \"BXPC    \"";
        let log = format!("{dsdt}\n{}", record(LACKS, &[]));
        assert!(check(&log, &Machine::PACKAGE).is_err());
        assert_eq!(
            said(&log, &Machine::PACKAGE),
            "xtask: nothing to test on this machine, by its list: IBPB at each change of process (missing); IBPB, by the kernel's line: not offered; the firmware's table: DSDT rev 1, 8341 bytes, OEM \"BOCHS \", \"BXPC    \""
        );
        // The other reason, on a machine of the package's kernel without a program.
        let no_program = Machine {
            program: false,
            ..Machine::PACKAGE
        };
        let other = said(&log, &no_program);
        assert!(
            other.contains(
                "by its list: sealed image (did not work), IBPB at each change of process (missing); "
            ),
            "{other}"
        );
        // And one with three names, two of them without a word of the package's.
        let no_keyboard = said(&log, &WITHOUT_A_KEYBOARD);
        assert!(
            no_keyboard.contains("by its list: IBPB at each change of process (missing), i8042 (missing), keyboard (missing); "),
            "{no_keyboard}"
        );
        let offers = said(OFFERS, &Machine::WHOLE);
        assert!(
            offers.contains("by its list: no check; IBPB, by the kernel's line: offered; "),
            "{offers}"
        );
        assert!(offers.ends_with("the record names no DSDT"), "{offers}");
        assert!(said("", &Machine::WHOLE).contains("not known: the record has no line"));
    }

    /// TASKS item 430: each reason of the record is held against the list's, for `boot-alpha`'s machine, the package's, and
    /// the package's without three of its parts, without a program and without a Loader Service. One that is turned into
    /// the other reason is refused: with both reasons where the check can have that one, and as none where it can't. So is
    /// a record without one of the rows, one with a row twice, and one with a row for a check that the machine's list does
    /// not have. The checks whose reason was turned stand at the end by name, so that none of them drops out unseen.
    #[test]
    fn each_reason_of_the_record_is_held_against_the_list_s() {
        let less = Machine {
            disk: false,
            iommu: false,
            second_processor: false,
            ..Machine::PACKAGE
        };
        // `boot-test` really starts our own kernel without the program's file.
        let no_program = Machine {
            program: false,
            ..Machine::PACKAGE
        };
        // No kernel of ours is without a Loader Service any more (TASKS item 275). This one is here for its reason alone.
        let no_service = Machine {
            loader_service: false,
            ..Machine::PACKAGE
        };
        let mut with_both = 0;
        let mut checks: Vec<Proof> = Vec::new();
        for (machine, rows) in [
            (Machine::ALPHA, 1),
            (Machine::PACKAGE, 1),
            (less, 11),
            (no_program, 2),
            (no_service, 2),
            // The package's until TASKS item 444, and `boot-legacy-free`'s still.
            (WITHOUT_A_KEYBOARD, 3),
        ] {
            let verdict = record(LACKS, &machine.list(false));
            let empty = check(&verdict, &machine).expect("the machine's own list");
            assert_eq!(empty.list.len(), rows);
            let written = crate::alpha::record(&verdict, Accel::Tcg, crate::alpha::WORKED, &empty);
            let log = verdict + &written.expect("the kernel's own writer");
            assert_eq!(empty.has_the_reasons_of(&log), Ok(()));
            for &(proof, listed) in &empty.list {
                let name = proof.name();
                let row = |why| {
                    let words = alpha_page::why_empty(proof, why);
                    format!("{RECORDED_EMPTY}{name} ({words})\n")
                };
                let other = match listed {
                    Why::Missing => Why::DidNotWork,
                    Why::DidNotWork => Why::Missing,
                };
                assert_eq!(log.matches(&row(listed)).count(), 1, "{log}");
                let refused = |by: &str| {
                    let wrong = log.replace(&row(listed), by);
                    empty.has_the_reasons_of(&wrong).unwrap_err()
                };
                let can_have = recordable().any(|(one, why, _)| one == proof && why == other);
                let says = if can_have {
                    with_both += 1;
                    let (other, listed) = (in_short(other), in_short(listed));
                    format!(
                        "the record's reason for {name} is not the one of this machine's list (TASKS item 430): {other}, and not {listed}"
                    )
                } else {
                    format!("the record's reason for {name} is none that it can have: ")
                };
                let turned = refused(&row(other));
                assert!(turned.starts_with(&says), "{turned}");
                if !checks.contains(&proof) {
                    checks.push(proof);
                }
                let says = format!("the record does not say why {name} had nothing to test");
                assert_eq!(refused(""), says);
                // This row twice, and behind it one that the kernel can write, for a check that is not on the list.
                let beyond = recordable().find(|(one, ..)| empty.why(*one).is_none());
                let (beyond, _, words) = beyond.expect("a check that has something to test here");
                let beyond = format!("{RECORDED_EMPTY}{} ({words})\n", beyond.name());
                let says = format!(
                    "the record's rows for checks with nothing to test are {}, and this machine's list has {rows} (TASKS item 430): ",
                    rows + 1
                );
                for more in [row(listed), beyond] {
                    let more = refused(&(row(listed) + &more));
                    assert!(more.starts_with(&says), "{more}");
                }
            }
        }
        // IBPB on each, and without the three parts also the five checks that need a second processor, the IOMMU's through
        // NVMe and the remapped I/O APIC. Without a keyboard, its own check as well. "Sealed image", "program from its
        // file" and "i8042" have one reason.
        assert_eq!(with_both, 1 + 1 + 8 + 1 + 1 + 2);
        // Written by hand, in the order of the kernel's table.
        checks.sort_by_key(|&proof| proof as usize);
        assert_eq!(
            checks,
            [
                Proof::Iommu,
                Proof::SealedImage,
                Proof::MigrationIntegrity,
                Proof::MigrationDelivery,
                Proof::LoadBalancing,
                Proof::Affinity,
                Proof::Classes,
                Proof::Ibpb,
                Proof::I8042,
                Proof::Keyboard,
                Proof::FirstFile,
                Proof::Nvme,
                Proof::IommuDevices,
                Proof::IoApicRemapped,
                Proof::BusMastering,
            ]
        );
    }

    /// The record's own reason, which the look at the last page during a start goes by, and which is held against the
    /// machine's list after it: the kernel's list's words are that list's reason, and each other reason has words of its
    /// own. A reason that the kernel's table does not have for a check is none, and neither is the list's own reason in
    /// other words than the list's.
    #[test]
    fn the_record_s_reason_is_read_back() {
        let row = |proof: Proof, words: &str| {
            format!(
                "before\n{RECORDED_EMPTY}{} ({words})\nafter\n",
                proof.name()
            )
        };
        for expected in EXPECTED_EMPTY_IN_THE_ALPHA {
            let log = row(expected.proof, expected.words);
            assert_eq!(recorded_why(&log, expected.proof), Ok(expected.why));
        }
        let missing = "something it needs is missing";
        let did_not_work = "something it needs did not work";
        for (proof, words, why) in [
            (Proof::Nvme, missing, Why::Missing),
            (Proof::IoApic, missing, Why::Missing),
            (Proof::IoApic, did_not_work, Why::DidNotWork),
            (Proof::Display, did_not_work, Why::DidNotWork),
            (Proof::Ibpb, did_not_work, Why::DidNotWork),
            (Proof::Keyboard, did_not_work, Why::DidNotWork),
            // On the alpha's list until TASKS item 275, with words of their own.
            (Proof::SealedImage, did_not_work, Why::DidNotWork),
            (Proof::FirstFile, missing, Why::Missing),
            // And these two until TASKS item 444.
            (Proof::I8042, missing, Why::Missing),
            (Proof::Keyboard, missing, Why::Missing),
        ] {
            let log = row(proof, words);
            assert_eq!(recorded_why(&log, proof), Ok(why), "{proof:?}");
        }
        // The controls: the list's own reason in other words, a reason that the check never has, other words, another
        // check's row, and no row.
        for (log, proof) in [
            (row(Proof::Ibpb, missing), Proof::Ibpb),
            (row(Proof::I8042, did_not_work), Proof::I8042),
            // The words that these two had until TASKS item 444.
            (row(Proof::I8042, "not in this package yet"), Proof::I8042),
            (
                row(Proof::Keyboard, "not in this package yet"),
                Proof::Keyboard,
            ),
            (row(Proof::SealedImage, missing), Proof::SealedImage),
            (row(Proof::Nvme, did_not_work), Proof::Nvme),
            (row(Proof::Display, missing), Proof::Display),
            (row(Proof::Nvme, "no such guard here"), Proof::Nvme),
            (row(Proof::Nvme, missing), Proof::Display),
            (String::new(), Proof::Nvme),
        ] {
            assert!(recorded_why(&log, proof).is_err(), "{log}");
        }
    }
}
