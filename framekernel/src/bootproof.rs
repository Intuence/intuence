//! What a failed boot proof means for the boot (ADR-0013).
//!
//! Every proof the kernel runs at boot has a row in the table below, which says what its
//! failure means on a real machine:
//!
//! - [`Consequence::Refuse`]: the kernel stops. Nothing can run without what the proof covers,
//!   or it covers a P0 property and a correct kernel cannot fail it through timing, load or a
//!   difference between machines.
//! - [`Consequence::Withdraw`]: the boot goes on without one capability, which is withheld at
//!   the point where it would be used (`DeviceDma::attach`, for instance).
//! - [`Consequence::Report`]: the boot goes on and says so. Nothing relies on the result yet,
//!   or the proof can fail on a correct kernel.
//!
//! The table is the policy, and a test pins it: changing a row means changing the ADR.
//! `kernel_main` records each result in a [`Tally`], stops when the tally says to, and prints
//! the tally's verdict before it halts.

use core::fmt::{self, Write};

use crate::pci::IommuStatus;
use crate::quota::{NeverEnough, Shortfall};
use crate::report::PREFIX;

/// What failing a proof means for the rest of the boot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Consequence {
    /// The kernel stops: the proof covers something it must not run without.
    Refuse,
    /// The boot goes on without a capability; the text says what is gone.
    Withdraw(&'static str),
    /// The boot goes on; nothing relies on the proof's result.
    Report,
}

use Consequence::{Refuse, Report, Withdraw};

/// Generates [`Proof`] from one table, so a new proof cannot be added without saying what its
/// failure means, and [`Proof::ALL`] cannot leave one out.
macro_rules! proofs {
    ($($variant:ident $name:literal => $consequence:expr;)+) => {
        /// The proofs a boot runs, in the order it runs them.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Proof {
            $($variant,)+
        }

        impl Proof {
            /// Every proof, in boot order.
            pub const ALL: &'static [Proof] = &[$(Proof::$variant,)+];

            /// The proof's name, as the boot's last lines give it.
            #[must_use]
            pub const fn name(self) -> &'static str {
                match self {
                    $(Proof::$variant => $name,)+
                }
            }

            /// What its failure means for the rest of the boot (ADR-0013).
            #[must_use]
            pub const fn consequence(self) -> Consequence {
                match self {
                    $(Proof::$variant => $consequence,)+
                }
            }
        }
    };
}

proofs! {
    // The kernel's own memory: everything after them runs on these.
    Backtrace "frame-pointer backtrace" => Report;
    PageTables "kernel page tables" => Refuse;
    FrameAllocator "frame allocator" => Refuse;
    BusMasterQuiesce "bus-master quiesce" => Withdraw("no device drivers");
    Heap "kernel heap" => Refuse;
    // The time base and interrupts.
    ApicTimer "APIC timer" => Refuse;
    BusMastersSettled "bus transactions settled" => Report;
    NmiDelivery "NMI delivery" => Report;
    NmiStack "NMI stack" => Refuse;
    Clocks "clock sources" => Report;
    IoApic "I/O APIC routing" => Report;
    // Processors and what the firmware says about them.
    Iommu "IOMMU bring-up" => Withdraw("no device drivers");
    Processors "application processors" => Withdraw("fewer processors");
    CpuState "per-processor control state" => Refuse;
    FpuFormat "FPU format" => Withdraw("thread moves to or from that processor");
    SpeculationControls "speculation controls" => Report;
    Nospec "index and address clamps" => Refuse;
    BootSteps "boot steps run once" => Refuse;
    Topology "CPU topology" => Report;
    Numa "NUMA affinities" => Report;
    NumaDistances "NUMA distances" => Report;
    Domains "scheduling domains" => Report;
    AcpiTables "ACPI tables" => Report;
    MeasuredStackBoot "measured stack at boot" => Report;
    AmlInterpreter "AML interpreter" => Report;
    Random "random-number generator" => Withdraw("no randomness");
    // Threads, and what runs in ring 3.
    Preemption "preemption" => Refuse;
    Fairness "scheduler fairness" => Report;
    Weights "scheduler weights" => Report;
    SimdState "SIMD state across switches" => Refuse;
    ThreadLifecycle "thread lifecycle" => Report;
    SpawnRefusal "refused spawns" => Report;
    UserIsolation "ring-3 isolation" => Refuse;
    TscConsistency "TSC consistency" => Report;
    ClockMonotonic "monotonic clock" => Report;
    ConsoleLines "concurrent console" => Report;
    Tlb "TLB shootdown" => Refuse;
    WaitQueues "wait queues" => Refuse;
    WaitTiming "wait timing" => Report;
    Ipc "IPC and handles" => Refuse;
    Objects "process and thread objects" => Refuse;
    KernelHalf "kernel half fixed at boot" => Refuse;
    AddressSpaces "live address spaces" => Refuse;
    Identity "a message's writer" => Refuse;
    Launch "process start" => Refuse;
    RustProgram "a Rust program in ring 3" => Refuse;
    CorePin "system.core and the call pin" => Refuse;
    EntryFlags "the flags at a thread's entry" => Refuse;
    Directory "the service directory" => Refuse;
    Memory "memory objects" => Refuse;
    // `process_create` and `process_start` (ADR-0005 K1 to K4; TASKS item 246).
    LaunchByProgram "programs started by programs" => Refuse;
    EventsPorts "events and ports" => Refuse;
    UserClock "the clock as ring 3 reads it" => Report;
    // The image the boot loader verified, mapped page by page (ADR-0005 K5, K6; TASKS items 244, 245).
    SealedImage "sealed image" => Withdraw("no image is executable");
    Stacks "kernel stacks" => Refuse;
    ThreadsReaped "thread reaping" => Report;
    MeasuredStackThread "measured stack in a thread" => Report;
    KernelBound "the kernel-wide bound" => Refuse;
    // Moves between processors (ADR-0020 S6, S20, S23; TASKS item 96), after every proof above.
    // Since TASKS item 100 those proofs' user threads may move too, but for the ones each names
    // pinned.
    MigrationIntegrity "thread migration: integrity" => Refuse;
    MigrationDelivery "thread migration: delivery" => Withdraw("no thread moves");
    // What the idle pull, the idle kick and the ask do with threads declared for balancing
    // (ADR-0020 S7, Amendment 1; TASKS item 98, the ruling R2): after the migration proofs.
    LoadBalancing "load balancing" => Report;
    // Hard affinity (ADR-0020 S11, S23; TASKS item 100): no thread of the proof switched in outside
    // its hard affinity, directed moves into a new one, the movers' refusals.
    Affinity "affinity" => Refuse;
    // Classes and levels (ADR-0020 S12, S13; TASKS item 102): B23's case by its structure, a
    // Background thread's share, a move, and a class above the ceiling refused.
    Classes "scheduling classes" => Report;
    // CPU accounting (ADR-0020 S14; TASKS item 103): every processor's stretches charged once, a
    // thread's wait the other's run, switches by their kind, moves counted; B25 as a trend.
    CpuAccounting "CPU accounting" => Report;
    // The display, lent to programs in ring 3 (ADR-0021 G1 to G3; TASKS item 239): after the proofs
    // above, whose lines the screen loses when it is lent.
    Display "display" => Withdraw("the display is never lent");
    // The first frame a program draws on the screen (ADR-0021 G2, G4, G5; TASKS item 240): it needs
    // a display that can be lent, and a generator to be launched.
    FirstFrame "first frame" => Withdraw("the display is never lent");
    Ibpb "IBPB at each change of process" => Refuse;
    // The example programs of `sdk/examples/` (TASKS item 256): what they show is refused a boot
    // for by "ring-3 isolation" and "IPC and handles".
    IsolationExample "the isolation example" => Report;
    MessagesExample "the messages example" => Report;
    HardwareCapacity "hardware capacity" => Report;
    // The keyboard (ADR-0022; TASKS item 289, K3): the controller's bring-up, then its interrupt,
    // its thread and a program that reads its keys, while the boot processor still runs threads.
    I8042 "i8042" => Report;
    Keyboard "keyboard" => Withdraw("the keyboard is never lent");
    // The Loader Service makes the medium's program ready, the kernel looks at it, and the program runs
    // (VNBF §8.3; ADR-0005 Amendment 13; TASKS item 247): after the keyboard, since from TASKS item 248 on
    // the program that it makes ready gets the screen and the keys.
    FirstFile "program from its file" => Report;
    // Devices.
    Pcie "PCIe enumeration" => Withdraw("no device drivers");
    BusMastersQuiet "bus masters quiet" => Withdraw("no device drivers");
    Nvme "NVMe" => Withdraw("no storage");
    NetworkCard "network card" => Report;
    IommuDevices "IOMMU proofs through NVMe" => Report;
    IoApicRemapped "remapped I/O APIC" => Report;
    BusMastering "bus mastering after the drivers" => Report;
    // Libraries, on the heap.
    Vfs "VFS" => Report;
    Initramfs "initramfs" => Report;
    Raster "rasterizer" => Report;
    Net "network packets" => Report;
    Tcp "TCP" => Report;
    TimerQueue "timer queue" => Report;
    Sysfs "/sys" => Report;
    ConsoleUartSections "console UART sections" => Report;
    ConsoleSections "console screen sections" => Report;
}

// A proof's bit in the tally's two words: 128 proofs at most.
const _: () = assert!(Proof::ALL.len() <= u128::BITS as usize);

/// The words that say a proof ran and could not be measured (TASKS item 278): the boot verdict's list of such
/// proofs, the timed waits' line and the alpha's record have them. Only the timed-wait proof can come to it,
/// under a hypervisor, in a boot that showed by another measure that its host was slow. It is never a pass.
/// `cargo xtask`'s gating boots fail on these words; only its `package-test` lets them pass, and only where the
/// record has such a sign as well.
pub const NOT_MEASURED: &str = "not measured";

/// The words that say a proof ran and could not check what it is for (TASKS item 288; ADR-0013 Amendment 5, owner
/// item 496): the boot verdict's list of such proofs and the proof's own line have them. Two proofs can come to it: the
/// network card's, when a DHCP reply showed that the network is not QEMU's own, and the keyboard's, when somebody
/// pressed keys in every one of its tries (TASKS item 429; ADR-0013 Amendment 7). It is never a pass, and never
/// a failure. `cargo xtask` fails every boot of its default scenario on these words; only the boots that put the card
/// on another network, or that type during the keyboard's proof, expect them.
pub const NOT_CHECKED: &str = "not checked";

/// The words that say a proof ran and had nothing to test (ADR-0013 Amendment 6; TASKS item 430): the boot verdict's
/// list of such proofs and the alpha's record have them. It is never a pass, and never a failure. `cargo xtask` holds
/// each boot's list against the one that its machine must have.
pub const NOTHING_TO_TEST: &str = "nothing to test";

/// Why a proof that ran had nothing to test (ADR-0013 Amendment 6; TASKS item 430).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// Something it needs is missing: the kernel has read that it is not there.
    Missing,
    /// Something it needs did not work, or the kernel cannot know which of the two it was.
    DidNotWork,
}

/// What a proof hands back (ADR-0013 Amendment 6; TASKS item 430). One that knows only the first two hands back a
/// `bool`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// It tested something, and all of that holds. A part that it left out is named on its line.
    Passed,
    /// Something does not hold.
    Failed,
    /// It ran, and had nothing to test.
    NothingToTest(Why),
}

impl From<bool> for Answer {
    fn from(passed: bool) -> Self {
        if passed { Self::Passed } else { Self::Failed }
    }
}

impl Answer {
    /// Why the proof that needs what this one was to show has nothing to test either, where it did not get it: what
    /// was missing for this one is missing for that one too, and in every other case something did not work.
    #[must_use]
    pub const fn handed_on(self) -> Why {
        match self {
            Self::NothingToTest(why) => why,
            Self::Passed | Self::Failed => Why::DidNotWork,
        }
    }
}

/// Why fewer than two processors take part in moves, for the five proofs that need two. `complete` is whether every
/// processor that the firmware lists as enabled came online ("application processors"), and `online` how many did. Only
/// a machine that has one processor lacks the second. Elsewhere one did not start, or may not take part, or the kernel
/// could not read how many there are.
#[must_use]
pub const fn no_second_processor(complete: bool, online: usize) -> Why {
    if complete && online == 1 {
        Why::Missing
    } else {
        Why::DidNotWork
    }
}

/// Why a proof that needs an IOMMU has nothing to test, by what the kernel knows of the platform's: only a firmware
/// that describes none lacks one.
#[must_use]
pub const fn no_iommu(status: IommuStatus) -> Why {
    match status {
        IommuStatus::Absent => Why::Missing,
        IommuStatus::NotRun | IommuStatus::Translating | IommuStatus::Failed => Why::DidNotWork,
    }
}

/// A proof that can have nothing to test, and what it then lacks, in words, for each [`Why`] that it can give.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CanBeEmpty {
    /// The proof.
    pub proof: Proof,
    /// What is missing, or `None` if this proof never says that something is.
    pub missing: Option<&'static str>,
    /// What did not work, or `None` if this proof never says that something did not.
    pub did_not_work: Option<&'static str>,
}

impl CanBeEmpty {
    /// The words for `why`, or `None` if this proof never gives that reason.
    #[must_use]
    pub const fn words(&self, why: Why) -> Option<&'static str> {
        match why {
            Why::Missing => self.missing,
            Why::DidNotWork => self.did_not_work,
        }
    }
}

/// What the machine lacks where [`no_second_processor`] says [`Why::Missing`].
const ONE_PROCESSOR: Option<&str> = Some("the machine has one processor");

/// Every proof that can have nothing to test, in boot order, with its reasons (ADR-0013 Amendment 6; TASKS item 430).
/// [`Tally::record`] takes such an answer from no other proof, and with no other reason: a new one is a row here.
pub const CAN_BE_EMPTY: &[CanBeEmpty] = &[
    CanBeEmpty {
        proof: Proof::IoApic,
        missing: Some("the firmware lists no I/O APIC"),
        did_not_work: Some("the 8254 timer is not counting, and it may be absent or gated"),
    },
    CanBeEmpty {
        proof: Proof::Iommu,
        missing: Some("the firmware lists no IOMMU"),
        did_not_work: None,
    },
    CanBeEmpty {
        proof: Proof::Numa,
        missing: Some("the firmware lists no SRAT"),
        did_not_work: None,
    },
    CanBeEmpty {
        proof: Proof::NumaDistances,
        missing: Some("the firmware lists no SLIT"),
        did_not_work: None,
    },
    CanBeEmpty {
        proof: Proof::AmlInterpreter,
        missing: Some(
            "the firmware's DSDT is not QEMU's, the only one that this proof is made for",
        ),
        did_not_work: None,
    },
    CanBeEmpty {
        proof: Proof::SealedImage,
        missing: None,
        did_not_work: Some("the boot loader handed over no program, or the kernel refused it"),
    },
    CanBeEmpty {
        proof: Proof::MigrationIntegrity,
        missing: ONE_PROCESSOR,
        did_not_work: Some("no second processor takes part in moves"),
    },
    CanBeEmpty {
        proof: Proof::MigrationDelivery,
        missing: ONE_PROCESSOR,
        did_not_work: Some("no second processor takes part in moves"),
    },
    CanBeEmpty {
        proof: Proof::LoadBalancing,
        missing: ONE_PROCESSOR,
        did_not_work: Some("no second processor takes part in moves"),
    },
    CanBeEmpty {
        proof: Proof::Affinity,
        missing: ONE_PROCESSOR,
        did_not_work: Some("no second processor takes part in moves, or moves are withdrawn"),
    },
    CanBeEmpty {
        proof: Proof::Classes,
        missing: ONE_PROCESSOR,
        did_not_work: Some("no second processor takes part in moves"),
    },
    CanBeEmpty {
        proof: Proof::Display,
        missing: None,
        did_not_work: Some("there is no screen that can be lent"),
    },
    CanBeEmpty {
        proof: Proof::FirstFrame,
        missing: Some("the screen is larger than this proof is made for"),
        did_not_work: Some("there is no screen that can be lent"),
    },
    CanBeEmpty {
        proof: Proof::Ibpb,
        missing: Some("no processor offers IBPB"),
        did_not_work: Some("a processor left no record of what it offers"),
    },
    CanBeEmpty {
        proof: Proof::I8042,
        missing: Some("the firmware says that there is no such controller"),
        did_not_work: None,
    },
    CanBeEmpty {
        proof: Proof::Keyboard,
        missing: Some("the firmware says that there is no keyboard controller"),
        did_not_work: Some(
            "the controller did not answer, or its interrupt has no way to a processor, or randomness is withheld, or there is no screen that can be lent",
        ),
    },
    CanBeEmpty {
        proof: Proof::FirstFile,
        missing: Some("this kernel carries no Loader Service"),
        did_not_work: None,
    },
    CanBeEmpty {
        proof: Proof::Nvme,
        missing: Some("there is no NVMe controller"),
        did_not_work: None,
    },
    CanBeEmpty {
        proof: Proof::NetworkCard,
        missing: Some("there is no virtio network card"),
        did_not_work: None,
    },
    CanBeEmpty {
        proof: Proof::IommuDevices,
        missing: Some(
            "there is no NVMe controller, or no IOMMU, or the disk is not the boot test's",
        ),
        did_not_work: Some("no NVMe controller is bound, or the IOMMU does not translate"),
    },
    CanBeEmpty {
        proof: Proof::IoApicRemapped,
        missing: Some("the firmware lists no I/O APIC, or no IOMMU"),
        did_not_work: Some(
            "no I/O APIC pin was found, or the 8254 timer is not counting, or the IOMMU does not remap interrupts",
        ),
    },
    CanBeEmpty {
        proof: Proof::BusMastering,
        missing: Some("the firmware lists no IOMMU"),
        did_not_work: None,
    },
];

/// Whether [`CAN_BE_EMPTY`] says that `proof` can have nothing to test for the reason `why`.
fn can_say(proof: Proof, why: Why) -> bool {
    CAN_BE_EMPTY
        .iter()
        .any(|row| row.proof == proof && row.words(why).is_some())
}

/// A proof that may have nothing to test without a fault, for one reason alone (ADR-0013 Amendment 6, E2; TASKS item
/// 430). For any other reason it is as little expected as a proof that no list names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExpectedEmpty {
    /// The proof.
    pub proof: Proof,
    /// The one reason.
    pub why: Why,
    /// The reason in the words of the alpha's last page and its record, without the brackets.
    pub words: &'static str,
    /// The TASKS item that takes it off the list, or `None` if it stays.
    pub until: Option<u16>,
}

/// The one proof that every build's list has. Its reason is every online processor's own record, and never the proof's
/// result.
const IBPB: ExpectedEmpty = ExpectedEmpty {
    proof: Proof::Ibpb,
    why: Why::Missing,
    words: "no such guard here",
    until: None,
};

/// What the alpha's page says of a proof that is on its list for a time.
pub const NOT_YET: &str = "not in this package yet";

/// The proofs that may have nothing to test in every build but the alpha's (ADR-0013 Amendment 6, E2).
pub const EXPECTED_EMPTY: &[ExpectedEmpty] = &[IBPB];

/// The same for the alpha's kernel, in the order that its page names them. Four more for a time, as long as its package
/// lacks what they test (Amendment 6, N4's dated note; owner items 440 and 615). The command that builds a package for
/// testers refuses while there is more than the one.
pub const EXPECTED_EMPTY_IN_THE_ALPHA: &[ExpectedEmpty] = &[
    IBPB,
    ExpectedEmpty {
        proof: Proof::I8042,
        why: Why::Missing,
        words: NOT_YET,
        until: Some(444),
    },
    ExpectedEmpty {
        proof: Proof::Keyboard,
        why: Why::Missing,
        words: NOT_YET,
        until: Some(444),
    },
    ExpectedEmpty {
        proof: Proof::SealedImage,
        why: Why::DidNotWork,
        words: NOT_YET,
        until: Some(275),
    },
    ExpectedEmpty {
        proof: Proof::FirstFile,
        why: Why::Missing,
        words: NOT_YET,
        until: Some(275),
    },
];

/// This build's list, which its verdict goes by. The alpha's pages name [`EXPECTED_EMPTY_IN_THE_ALPHA`] themselves,
/// since `cargo xtask` draws them again in a build that is not the alpha's.
#[cfg(intuence_alpha)]
const EXPECTED_HERE: &[ExpectedEmpty] = EXPECTED_EMPTY_IN_THE_ALPHA;
#[cfg(not(intuence_alpha))]
const EXPECTED_HERE: &[ExpectedEmpty] = EXPECTED_EMPTY;

/// How the line begins that a run of checks writes before it starts (TASKS item 264). The names of the checks that the
/// run decides follow, as the verdict and the alpha's last page give them, in the table's order and joined by
/// [`BEGINS_BETWEEN`].
pub const BEGINS: &str = "intuence-kernel: begins: ";

/// What stands between two names of one begin line ([`BEGINS`]). No check's name has it.
pub const BEGINS_BETWEEN: &str = "; ";

/// Writes the line that says `proofs` begin, which one run decides together (TASKS item 264). It is written before the
/// run's work, and so before any clock of it starts, which leaves every figure the run measures as it was. A check
/// that never ends is then the last one that the record names.
pub fn begins(out: &mut impl Write, proofs: &[Proof]) {
    let _ = writeln!(out, "{BEGINS}{}", Names(proofs));
}

/// Names of checks, joined by [`BEGINS_BETWEEN`].
struct Names<'a>(&'a [Proof]);

impl fmt::Display for Names<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut between = "";
        for proof in self.0 {
            write!(f, "{between}{}", proof.name())?;
            between = BEGINS_BETWEEN;
        }
        Ok(())
    }
}

/// How the line begins that says, as the root is sized, that the checks will have too little memory (TASKS item 264).
/// The start files look for it.
pub const SHORT_MEMORY: &str = "intuence-kernel: memory: too little for the checks: ";

/// How the boot's last word on memory begins, where it had too little for its checks ([`write_short_memory`],
/// [`write_never_enough`]).
pub const TOO_LITTLE_MEMORY: &str = "intuence-kernel: too little memory: ";

/// What stands between that line's two figures where the boot stopped before it had sized its root: the first is all the
/// memory it could ever use ([`write_never_enough`]; TASKS item 424). The start files tell the line's two forms apart by
/// it.
pub const TOO_LITTLE_AT_MOST: &str = " MiB at most, and the checks need ";

/// What stands between them where the root was sized: the first is what was free as the checks began
/// ([`write_short_memory`]; TASKS item 424).
pub const TOO_LITTLE_FREE: &str = " MiB free as the checks began, and they need ";

/// Writes the line that says, as the root is sized, that the checks will have too little memory: what was free, and what
/// they need.
///
/// # Errors
///
/// What `out` returns.
pub fn write_short_memory_early(out: &mut impl Write, short: Shortfall) -> fmt::Result {
    writeln!(
        out,
        "{SHORT_MEMORY}{} MiB free as they begin, and they need {} MiB",
        short.free_mib(),
        Shortfall::need_mib()
    )
}

/// Writes the boot's last word on memory, after its refusal or its verdict: only where it had too little for its checks
/// (`short`) and `failed`, which is that the boot stopped, or that a check failed that this machine does not expect, a
/// failure without the alpha's mark "(expected here)" (TASKS item 264; the coordinating session's ruling on M2,
/// 2026-12-11). Where every check passed, or only expected ones failed, the line written as the root was sized says it
/// alone.
///
/// # Errors
///
/// What `out` returns.
pub fn write_short_memory(
    out: &mut impl Write,
    short: Option<Shortfall>,
    failed: bool,
) -> fmt::Result {
    match short {
        Some(short) if failed => writeln!(
            out,
            "{TOO_LITTLE_MEMORY}{}{TOO_LITTLE_FREE}{} MiB",
            short.free_mib(),
            Shortfall::need_mib()
        ),
        _ => Ok(()),
    }
}

/// Writes the last word on memory of a boot that stopped before its root was sized, on a machine that can never have
/// enough for the checks: the most it could use, and what they need (TASKS item 424).
///
/// # Errors
///
/// What `out` returns.
pub fn write_never_enough(out: &mut impl Write, never: NeverEnough) -> fmt::Result {
    writeln!(
        out,
        "{TOO_LITTLE_MEMORY}{}{TOO_LITTLE_AT_MOST}{} MiB",
        never.most_mib(),
        Shortfall::need_mib()
    )
}

/// Writes the last word on memory of a boot that stops, after its refusal: one line at most (TASKS item 424). What was
/// free as the checks began comes first, where the root was sized with too little (`short`). Before then nobody knows
/// that figure, and the line says what the machine could have at most, if that is never enough (`never`). A root that
/// was sized with enough leaves neither, since what is free is never more than the most there can be.
///
/// # Errors
///
/// What `out` returns.
pub fn write_memory_at_a_stop(
    out: &mut impl Write,
    short: Option<Shortfall>,
    never: Option<NeverEnough>,
) -> fmt::Result {
    match (short, never) {
        (Some(_), _) => write_short_memory(out, short, true),
        (None, Some(never)) => write_never_enough(out, never),
        (None, None) => Ok(()),
    }
}

/// Which proofs have run, which of them failed, which could not be measured, which could not check what they are for,
/// and which had nothing to test, for either reason.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    ran: u128,
    failed: u128,
    unmeasured: u128,
    unchecked: u128,
    missing: u128,
    did_not_work: u128,
}

impl Tally {
    /// A boot that has run no proof yet.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            ran: 0,
            failed: 0,
            unmeasured: 0,
            unchecked: 0,
            missing: 0,
            did_not_work: 0,
        }
    }

    /// Records that `proof` ran, and its answer: an [`Answer`], or a `bool` from a proof that passes or fails. A
    /// failure stays recorded.
    ///
    /// A proof that had nothing to test has neither passed nor failed, and why it had nothing is kept
    /// ([`Tally::empty`]; ADR-0013 Amendment 6; TASKS item 430). It is a failure if [`CAN_BE_EMPTY`] does not name the
    /// proof with that reason: that can only be a mistake of the kernel's own, and it shows at the first boot.
    pub fn record(&mut self, proof: Proof, answer: impl Into<Answer>) {
        let bit = 1u128 << (proof as u32);
        self.ran |= bit;
        match answer.into() {
            Answer::Passed => {}
            Answer::NothingToTest(Why::Missing) if can_say(proof, Why::Missing) => {
                self.missing |= bit;
            }
            Answer::NothingToTest(Why::DidNotWork) if can_say(proof, Why::DidNotWork) => {
                self.did_not_work |= bit;
            }
            Answer::Failed | Answer::NothingToTest(_) => self.failed |= bit,
        }
        // The alpha's first page has a mark for it (TASKS items 255 and 430).
        #[cfg(intuence_alpha)]
        crate::alpha::recorded(*self);
    }

    /// Records that `proof` ran and could not be measured ([`NOT_MEASURED`]): neither a pass nor a failure. A
    /// failure recorded for it stays one.
    pub fn record_unmeasured(&mut self, proof: Proof) {
        let bit = 1u128 << (proof as u32);
        self.ran |= bit;
        self.unmeasured |= bit;
        // The alpha's first page has a mark of its own for it (TASKS item 278).
        #[cfg(intuence_alpha)]
        crate::alpha::recorded(*self);
    }

    /// Records that `proof` ran and could not check what it is for ([`NOT_CHECKED`]): neither a pass nor a failure.
    /// A failure recorded for it stays one.
    pub fn record_unchecked(&mut self, proof: Proof) {
        let bit = 1u128 << (proof as u32);
        self.ran |= bit;
        self.unchecked |= bit;
        #[cfg(intuence_alpha)]
        crate::alpha::recorded(*self);
    }

    /// Whether `proof` ran, and passed: it tested something, and that holds. One that had nothing to test has not
    /// (ADR-0013 Amendment 6; TASKS item 430).
    #[must_use]
    pub const fn passed(self, proof: Proof) -> bool {
        let bit = 1u128 << (proof as u32);
        let otherwise =
            self.failed | self.unmeasured | self.unchecked | self.missing | self.did_not_work;
        self.ran & bit != 0 && otherwise & bit == 0
    }

    /// Whether `proof` ran and could not be measured, and did not fail.
    #[must_use]
    pub const fn unmeasured(self, proof: Proof) -> bool {
        let bit = 1u128 << (proof as u32);
        self.unmeasured & !self.failed & bit != 0
    }

    /// The proofs that could not be measured, in boot order.
    pub(crate) fn unmeasured_ones(self) -> impl Iterator<Item = Proof> {
        Proof::ALL
            .iter()
            .copied()
            .filter(move |&p| self.unmeasured(p))
    }

    /// Whether `proof` ran and could not check what it is for, and neither failed nor was left not measured.
    #[must_use]
    pub const fn unchecked(self, proof: Proof) -> bool {
        let bit = 1u128 << (proof as u32);
        self.unchecked & !self.unmeasured & !self.failed & bit != 0
    }

    /// The proofs that could not check what they are for, in boot order.
    pub(crate) fn unchecked_ones(self) -> impl Iterator<Item = Proof> {
        Proof::ALL
            .iter()
            .copied()
            .filter(move |&p| self.unchecked(p))
    }

    /// Why `proof` had nothing to test, if it ran and that is all it came to. One recorded with both reasons is one for
    /// which something did not work.
    #[must_use]
    pub const fn empty(self, proof: Proof) -> Option<Why> {
        let bit = 1u128 << (proof as u32);
        if (self.failed | self.unmeasured | self.unchecked) & bit != 0 {
            None
        } else if self.did_not_work & bit != 0 {
            Some(Why::DidNotWork)
        } else if self.missing & bit != 0 {
            Some(Why::Missing)
        } else {
            None
        }
    }

    /// The proofs that had nothing to test, in boot order, each with its reason.
    pub(crate) fn empty_ones(self) -> impl Iterator<Item = (Proof, Why)> {
        Proof::ALL
            .iter()
            .filter_map(move |&p| self.empty(p).map(|why| (p, why)))
    }

    /// The row of `list` by which it is expected that `proof` had nothing to test, if that is what it came to and the
    /// list has it with this very reason.
    #[must_use]
    pub fn expected_empty(self, proof: Proof, list: &[ExpectedEmpty]) -> Option<&ExpectedEmpty> {
        let why = self.empty(proof)?;
        list.iter().find(|row| row.proof == proof && row.why == why)
    }

    /// The proofs that had nothing to test and should have had something, by `list`: in boot order, each with its
    /// reason.
    pub(crate) fn unexpected_empty_ones(
        self,
        list: &[ExpectedEmpty],
    ) -> impl Iterator<Item = (Proof, Why)> {
        self.empty_ones()
            .filter(move |&(p, _)| self.expected_empty(p, list).is_none())
    }

    /// Whether `proof` ran, whatever it found.
    #[must_use]
    pub const fn ran(self, proof: Proof) -> bool {
        self.ran & (1u128 << (proof as u32)) != 0
    }

    /// The proofs that have failed, in boot order.
    pub(crate) fn failures(self) -> impl Iterator<Item = Proof> {
        Proof::ALL
            .iter()
            .copied()
            .filter(move |&p| self.failed & (1u128 << (p as u32)) != 0)
    }

    /// The failed proofs whose failure stops the boot, in boot order.
    fn refusals(self) -> impl Iterator<Item = Proof> {
        self.failures()
            .filter(|p| p.consequence() == Consequence::Refuse)
    }

    /// Whether a recorded failure means the kernel must stop.
    #[must_use]
    pub fn must_stop(self) -> bool {
        self.refusals().next().is_some()
    }

    /// Prints why the kernel is stopping: the line a real machine's operator reads last.
    pub fn write_refusal<W: Write>(self, out: &mut W) -> fmt::Result {
        write!(out, "{PREFIX}boot refused: ")?;
        let mut count = 0;
        for proof in self.refusals() {
            if count != 0 {
                out.write_str(", ")?;
            }
            out.write_str(proof.name())?;
            count += 1;
        }
        let what = if count == 1 { "it" } else { "them" };
        writeln!(
            out,
            " failed; the kernel stops rather than run without {what} (ADR-0013)"
        )
    }

    /// Whether the verdict says "degraded": a proof did not run, or came to anything but a pass, but for one that had
    /// nothing to test and is expected to, by `list`. The alpha's last page asks this too.
    #[must_use]
    pub fn is_degraded(self, list: &[ExpectedEmpty]) -> bool {
        Proof::ALL
            .iter()
            .any(|&p| !self.passed(p) && self.expected_empty(p, list).is_none())
    }

    /// Prints what the boot's proofs found, after the last of them. It claims only what the
    /// tally recorded.
    ///
    /// The proofs that could not be measured are listed before the failed ones, and those that could not check what
    /// they are for and those that had nothing to test between the two, so that the failed are still all that follows
    /// "failed: ". A proof recorded as both of the first two is counted once, as not measured.
    ///
    /// Every proof that had nothing to test is named. "Degraded" is said for one that this build's list does not
    /// expect, and never for one that it does (ADR-0013 Amendment 6; TASKS item 430).
    pub fn write_verdict<W: Write>(self, out: &mut W) -> fmt::Result {
        self.write_verdict_by(out, EXPECTED_HERE)
    }

    /// [`Tally::write_verdict`] by `list`: a host test asks it with both builds' lists.
    fn write_verdict_by<W: Write>(self, out: &mut W, list: &[ExpectedEmpty]) -> fmt::Result {
        let ran = self.ran.count_ones();
        let failed = self.failed.count_ones();
        // Counted one by one, and never as what the others leave, so that no proof counts as passed because a list
        // forgot it.
        let passed = Proof::ALL.iter().filter(|&&p| self.passed(p)).count();
        let skipped = Proof::ALL.len() as u32 - ran;
        write!(out, "{PREFIX}boot verdict: ")?;
        if self.is_degraded(list) {
            out.write_str("degraded: ")?;
        }
        write!(out, "{passed} of {ran} proofs passed")?;
        if skipped != 0 {
            write!(out, "; {skipped} did not run")?;
        }
        write_list(out, NOT_MEASURED, self.unmeasured_ones())?;
        write_list(out, NOT_CHECKED, self.unchecked_ones())?;
        write_list(out, NOTHING_TO_TEST, self.empty_ones().map(|(p, _)| p))?;
        if failed != 0 {
            out.write_str("; failed: ")?;
            for (i, proof) in self.failures().enumerate() {
                if i != 0 {
                    out.write_str(", ")?;
                }
                out.write_str(proof.name())?;
                if let Consequence::Withdraw(what) = proof.consequence() {
                    write!(out, " ({what})")?;
                }
            }
        }
        writeln!(out)
    }
}

/// "; `words`: " and the names of `proofs`, if there is any.
fn write_list<W: Write>(
    out: &mut W,
    words: &str,
    proofs: impl Iterator<Item = Proof>,
) -> fmt::Result {
    for (i, proof) in proofs.enumerate() {
        if i == 0 {
            write!(out, "; {words}: ")?;
        } else {
            out.write_str(", ")?;
        }
        out.write_str(proof.name())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;

    #[test]
    fn a_begin_line_names_its_checks_in_the_order_given() {
        let mut out = String::new();
        begins(&mut out, &[Proof::Nvme]);
        begins(&mut out, &[Proof::Preemption, Proof::Fairness]);
        assert_eq!(
            out,
            "intuence-kernel: begins: NVMe\nintuence-kernel: begins: preemption; scheduler fairness\n"
        );
        assert!(
            Proof::ALL
                .iter()
                .all(|proof| !proof.name().contains(BEGINS_BETWEEN))
        );
    }

    /// M2 of TASKS item 264: the last word on memory comes only where the boot had too little and it stopped or a check
    /// failed that is not expected. Below the need otherwise, the early line says it alone.
    #[test]
    fn the_last_word_on_memory_comes_only_with_a_failure() {
        let short = Shortfall::of(79 << 20);
        let last = |short, failed| {
            let mut out = String::new();
            write_short_memory(&mut out, short, failed).unwrap();
            out
        };
        let need = Shortfall::need_mib();
        assert_eq!(
            last(short, true),
            alloc::format!(
                "intuence-kernel: too little memory: 79 MiB free as the checks began, and they need {need} MiB\n"
            )
        );
        assert_eq!(last(short, false), "");
        assert_eq!(last(None, true), "");
        assert_eq!(last(Shortfall::of(crate::quota::CHECKS_NEED), true), "");
        let mut early = String::new();
        write_short_memory_early(&mut early, short.unwrap()).unwrap();
        assert_eq!(
            early,
            alloc::format!(
                "intuence-kernel: memory: too little for the checks: 79 MiB free as they begin, and they need {need} MiB\n"
            )
        );
    }

    /// TASKS item 424: a boot that stops says one thing of its memory at most. The later figure comes first, and the
    /// most there can be where nobody knows the later one yet. The start files read both lines, so each is pinned
    /// letter for letter, and neither has the words that they know the other by.
    #[test]
    fn a_boot_that_stops_says_one_thing_of_its_memory_at_most() {
        let last = |short, never| {
            let mut out = String::new();
            write_memory_at_a_stop(&mut out, short, never).unwrap();
            out
        };
        let (short, never) = (Shortfall::of(47 << 20), NeverEnough::of((50 << 20) + 4096));
        assert!(short.is_some() && never.is_some());
        let need = Shortfall::need_mib();
        let later = alloc::format!(
            "intuence-kernel: too little memory: 47 MiB free as the checks began, and they need {need} MiB\n"
        );
        let early = alloc::format!(
            "intuence-kernel: too little memory: 50 MiB at most, and the checks need {need} MiB\n"
        );
        assert_eq!(last(short, never), later);
        assert_eq!(last(short, None), later);
        assert_eq!(last(None, never), early);
        assert_eq!(last(None, None), "");
        for (line, own, other) in [
            (&later, TOO_LITTLE_FREE, TOO_LITTLE_AT_MOST),
            (&early, TOO_LITTLE_AT_MOST, TOO_LITTLE_FREE),
        ] {
            assert!(line.starts_with(TOO_LITTLE_MEMORY), "{line}");
            assert!(line.contains(own) && !line.contains(other), "{line}");
        }
    }

    /// Every proof whose failure stops the boot (ADR-0013 R1). Changing this list changes
    /// what a real machine does: change the ADR with it.
    const REFUSING: [Proof; 31] = [
        Proof::PageTables,
        Proof::FrameAllocator,
        Proof::Heap,
        Proof::ApicTimer,
        Proof::NmiStack,
        Proof::CpuState,
        Proof::Nospec,
        Proof::BootSteps,
        Proof::Preemption,
        Proof::SimdState,
        Proof::UserIsolation,
        Proof::Tlb,
        Proof::WaitQueues,
        Proof::Ipc,
        Proof::Objects,
        Proof::KernelHalf,
        Proof::AddressSpaces,
        Proof::Identity,
        Proof::Launch,
        Proof::RustProgram,
        Proof::CorePin,
        Proof::EntryFlags,
        Proof::Directory,
        Proof::Memory,
        Proof::LaunchByProgram,
        Proof::EventsPorts,
        Proof::Stacks,
        Proof::KernelBound,
        Proof::MigrationIntegrity,
        Proof::Affinity,
        Proof::Ibpb,
    ];

    /// Every proof whose failure withholds a capability (ADR-0013 R2, Amendment 1).
    const WITHDRAWING: [Proof; 13] = [
        Proof::BusMasterQuiesce,
        Proof::Iommu,
        Proof::Processors,
        Proof::FpuFormat,
        Proof::Random,
        Proof::SealedImage,
        Proof::MigrationDelivery,
        Proof::Display,
        Proof::Keyboard,
        Proof::FirstFrame,
        Proof::Pcie,
        Proof::BusMastersQuiet,
        Proof::Nvme,
    ];

    fn passed_all() -> Tally {
        let mut tally = Tally::new();
        for &proof in Proof::ALL {
            tally.record(proof, true);
        }
        tally
    }

    fn verdict(tally: Tally) -> String {
        let mut out = String::new();
        tally.write_verdict(&mut out).unwrap();
        out
    }

    /// The two builds' lists.
    const LISTS: [&[ExpectedEmpty]; 2] = [EXPECTED_EMPTY, EXPECTED_EMPTY_IN_THE_ALPHA];

    fn verdict_by(tally: Tally, list: &[ExpectedEmpty]) -> String {
        let mut out = String::new();
        tally.write_verdict_by(&mut out, list).unwrap();
        out
    }

    fn refusal(tally: Tally) -> String {
        let mut out = String::new();
        tally.write_refusal(&mut out).unwrap();
        out
    }

    #[test]
    fn the_table_has_one_row_per_proof_in_order() {
        assert_eq!(Proof::ALL.len(), 89);
        for (i, &proof) in Proof::ALL.iter().enumerate() {
            assert_eq!(proof as usize, i, "{proof:?} is out of order");
            assert!(!proof.name().is_empty(), "{proof:?} has no name");
        }
        let names: std::collections::BTreeSet<_> = Proof::ALL.iter().map(|p| p.name()).collect();
        assert_eq!(names.len(), Proof::ALL.len(), "two proofs share a name");
        // ADR-0022 I4 (TASKS item 427): the two checks that lend the screen without the keyboard come before the
        // keyboard starts, so no secure attention key can end one of their loans.
        for lends in [Proof::Display, Proof::FirstFrame] {
            assert!(
                (lends as usize) < Proof::I8042 as usize,
                "{lends:?} lends the screen once the keyboard is up"
            );
        }
    }

    #[test]
    fn the_policy_is_exactly_the_adr() {
        for &proof in Proof::ALL {
            let refuses = proof.consequence() == Consequence::Refuse;
            assert_eq!(refuses, REFUSING.contains(&proof), "{proof:?}");
            let withdraws = matches!(proof.consequence(), Consequence::Withdraw(_));
            assert_eq!(withdraws, WITHDRAWING.contains(&proof), "{proof:?}");
        }
        for p in [
            Proof::BusMasterQuiesce,
            Proof::Iommu,
            Proof::Pcie,
            Proof::BusMastersQuiet,
        ] {
            assert_eq!(p.consequence(), Consequence::Withdraw("no device drivers"));
        }
        assert_eq!(
            Proof::Nvme.consequence(),
            Consequence::Withdraw("no storage")
        );
        assert_eq!(
            Proof::Processors.consequence(),
            Consequence::Withdraw("fewer processors")
        );
        // ADR-0013 Amendment 1 and ADR-0016 R8: with no generator, randomness is withheld.
        assert_eq!(
            Proof::Random.consequence(),
            Consequence::Withdraw("no randomness")
        );
        assert_eq!(Proof::Random.name(), "random-number generator");
        // ADR-0020 S20 (TASKS item 96): a failed delivery withdraws moves, and the boot goes on.
        assert_eq!(
            Proof::MigrationDelivery.consequence(),
            Consequence::Withdraw("no thread moves")
        );
        assert_eq!(Proof::MigrationIntegrity.consequence(), Consequence::Refuse);
        // ADR-0021 G1, G2 (TASKS item 239): the console keeps the screen, and the boot goes on.
        for p in [Proof::Display, Proof::FirstFrame] {
            assert_eq!(
                p.consequence(),
                Consequence::Withdraw("the display is never lent")
            );
        }
        // ADR-0005 K5 and K6 (TASKS item 244): the table then lists nothing to a map, and the boot goes on.
        assert_eq!(
            Proof::SealedImage.consequence(),
            Consequence::Withdraw("no image is executable")
        );
        // ADR-0020 S6 (TASKS items 94 and 96): the mover withholds a processor whose FPU format
        // differs (`sched::Unmoved::FpuFormat`), so a failure withdraws moves to and from it, as
        // ADR-0013's row foresaw (the review of TASKS item 96, R96-14).
        assert_eq!(
            Proof::FpuFormat.consequence(),
            Consequence::Withdraw("thread moves to or from that processor")
        );
        assert_eq!(Proof::FpuFormat.name(), "FPU format");
        // ADR-0013 Amendment 4 (TASKS item 255): nothing relies on the network yet.
        assert_eq!(Proof::NetworkCard.consequence(), Consequence::Report);
        assert_eq!(Proof::NetworkCard as u32, Proof::Nvme as u32 + 1);
    }

    #[test]
    fn a_machine_with_no_generator_reaches_a_verdict_that_names_it() {
        // ADR-0016 R8: the boot goes on, the ten proofs that launch a process and the one
        // that maps memory objects at addresses chosen at random do not run, and the verdict
        // names the generator.
        let mut tally = Tally::new();
        for &proof in Proof::ALL {
            if !matches!(
                proof,
                Proof::Launch
                    | Proof::RustProgram
                    | Proof::CorePin
                    | Proof::EntryFlags
                    | Proof::Directory
                    | Proof::Memory
                    | Proof::LaunchByProgram
                    | Proof::IsolationExample
                    | Proof::MessagesExample
                    | Proof::FirstFrame
                    | Proof::FirstFile
            ) {
                tally.record(proof, proof != Proof::Random);
            }
        }
        assert!(!tally.must_stop());
        assert_eq!(
            verdict(tally),
            "intuence-kernel: boot verdict: degraded: 77 of 78 proofs passed; 11 did not run; failed: random-number generator (no randomness)\n"
        );
    }

    #[test]
    fn only_a_refusing_proof_stops_the_boot() {
        for &proof in Proof::ALL {
            let mut tally = passed_all();
            assert!(!tally.must_stop());
            tally.record(proof, false);
            assert_eq!(tally.must_stop(), REFUSING.contains(&proof), "{proof:?}");
        }
    }

    #[test]
    fn a_passing_or_absent_proof_stops_nothing() {
        let mut tally = Tally::new();
        assert!(!tally.must_stop());
        tally.record(Proof::PageTables, true);
        assert!(!tally.must_stop());
    }

    #[test]
    fn a_proof_that_did_not_run_has_not_passed() {
        let mut tally = Tally::new();
        assert!(!tally.passed(Proof::FirstFrame));
        tally.record(Proof::FirstFrame, true);
        assert!(tally.passed(Proof::FirstFrame));
        assert!(!tally.passed(Proof::Display));
        tally.record(Proof::FirstFrame, false);
        tally.record(Proof::FirstFrame, true);
        assert!(!tally.passed(Proof::FirstFrame));
    }

    #[test]
    fn a_failure_cannot_be_recorded_away() {
        let mut tally = Tally::new();
        tally.record(Proof::Tlb, false);
        tally.record(Proof::Tlb, true);
        assert!(tally.must_stop());
        assert_eq!(
            refusal(tally),
            "intuence-kernel: boot refused: TLB shootdown failed; the kernel stops rather than run without it (ADR-0013)\n"
        );
    }

    #[test]
    fn a_refusal_names_every_refusing_failure_and_no_other() {
        let mut tally = passed_all();
        tally.record(Proof::Heap, false);
        tally.record(Proof::I8042, false);
        tally.record(Proof::Iommu, false);
        tally.record(Proof::Tlb, false);
        assert_eq!(
            refusal(tally),
            "intuence-kernel: boot refused: kernel heap, TLB shootdown failed; the kernel stops rather than run without them (ADR-0013)\n"
        );
    }

    #[test]
    fn the_verdict_of_a_clean_boot_is_exact() {
        assert_eq!(
            verdict(passed_all()),
            "intuence-kernel: boot verdict: 89 of 89 proofs passed\n"
        );
    }

    #[test]
    fn the_verdict_says_what_failed_and_what_is_withdrawn() {
        let mut tally = passed_all();
        tally.record(Proof::Iommu, false);
        tally.record(Proof::I8042, false);
        tally.record(Proof::Nvme, false);
        assert_eq!(
            verdict(tally),
            "intuence-kernel: boot verdict: degraded: 86 of 89 proofs passed; failed: IOMMU bring-up (no device drivers), i8042, NVMe (no storage)\n"
        );
    }

    #[test]
    fn the_verdict_says_how_many_proofs_never_ran() {
        let mut tally = Tally::new();
        tally.record(Proof::Backtrace, true);
        tally.record(Proof::PageTables, true);
        assert_eq!(
            verdict(tally),
            "intuence-kernel: boot verdict: degraded: 2 of 2 proofs passed; 87 did not run\n"
        );
    }

    #[test]
    fn the_verdict_counts_a_failure_once() {
        let mut tally = passed_all();
        tally.record(Proof::Raster, false);
        tally.record(Proof::Raster, false);
        assert_eq!(
            verdict(tally),
            "intuence-kernel: boot verdict: degraded: 88 of 89 proofs passed; failed: rasterizer\n"
        );
    }

    #[test]
    fn a_proof_not_measured_is_listed_apart_and_never_passed() {
        // TASKS item 278: the verdict's three lists, the one not measured before the failed ones.
        let mut tally = Tally::new();
        for &proof in Proof::ALL {
            if proof == Proof::WaitTiming {
                tally.record_unmeasured(proof);
            } else {
                tally.record(proof, true);
            }
        }
        assert!(tally.ran(Proof::WaitTiming));
        assert!(!tally.passed(Proof::WaitTiming));
        assert!(tally.unmeasured(Proof::WaitTiming));
        assert_eq!(tally.failures().count(), 0);
        assert!(!tally.must_stop());
        assert_eq!(
            verdict(tally),
            "intuence-kernel: boot verdict: degraded: 88 of 89 proofs passed; not measured: wait timing\n"
        );
        tally.record(Proof::SpeculationControls, false);
        tally.record(Proof::IoApicRemapped, false);
        assert_eq!(
            verdict(tally),
            "intuence-kernel: boot verdict: degraded: 86 of 89 proofs passed; not measured: wait timing; failed: speculation controls, remapped I/O APIC\n"
        );
        // A failure recorded for it stays one, and it is counted once.
        tally.record(Proof::WaitTiming, false);
        assert!(!tally.unmeasured(Proof::WaitTiming));
        assert_eq!(
            verdict(tally),
            "intuence-kernel: boot verdict: degraded: 86 of 89 proofs passed; failed: speculation controls, wait timing, remapped I/O APIC\n"
        );
    }

    #[test]
    fn a_proof_not_checked_is_listed_apart_and_never_passed() {
        // TASKS item 288 (ADR-0013 Amendment 5): between "not measured" and "failed", never a pass or a failure.
        let mut tally = Tally::new();
        for &proof in Proof::ALL {
            if proof == Proof::NetworkCard {
                tally.record_unchecked(proof);
            } else {
                tally.record(proof, true);
            }
        }
        assert!(tally.ran(Proof::NetworkCard));
        assert!(!tally.passed(Proof::NetworkCard));
        assert!(tally.unchecked(Proof::NetworkCard));
        assert!(!tally.unmeasured(Proof::NetworkCard));
        assert_eq!(
            tally.unchecked_ones().collect::<Vec<_>>(),
            [Proof::NetworkCard]
        );
        assert_eq!(tally.failures().count(), 0);
        assert!(!tally.must_stop());
        assert_eq!(
            verdict(tally),
            "intuence-kernel: boot verdict: degraded: 88 of 89 proofs passed; not checked: network card\n"
        );
        tally.record_unmeasured(Proof::WaitTiming);
        tally.record(Proof::SpeculationControls, false);
        assert_eq!(
            verdict(tally),
            "intuence-kernel: boot verdict: degraded: 86 of 89 proofs passed; not measured: wait timing; not checked: network card; failed: speculation controls\n"
        );
        // A failure recorded for it stays one, and it is counted once.
        tally.record(Proof::NetworkCard, false);
        assert!(!tally.unchecked(Proof::NetworkCard));
        assert_eq!(tally.unchecked_ones().count(), 0);
        assert_eq!(
            verdict(tally),
            "intuence-kernel: boot verdict: degraded: 86 of 89 proofs passed; not measured: wait timing; failed: speculation controls, network card\n"
        );
        // A proof recorded as not measured and as not checked is counted once, as not measured.
        let mut both = Tally::new();
        both.record_unmeasured(Proof::WaitTiming);
        both.record_unchecked(Proof::WaitTiming);
        assert!(both.unmeasured(Proof::WaitTiming) && !both.unchecked(Proof::WaitTiming));
        assert_eq!(
            verdict(both),
            "intuence-kernel: boot verdict: degraded: 0 of 1 proofs passed; 88 did not run; not measured: wait timing\n"
        );
    }

    /// The 22 proofs that can have nothing to test, and which of the two reasons each can give: written here again, so
    /// that a row that changes has to change in both places (ADR-0013 Amendment 6; TASKS item 430).
    const EMPTY: &[(Proof, bool, bool)] = &[
        (Proof::IoApic, true, true),
        (Proof::Iommu, true, false),
        (Proof::Numa, true, false),
        (Proof::NumaDistances, true, false),
        (Proof::AmlInterpreter, true, false),
        (Proof::SealedImage, false, true),
        (Proof::MigrationIntegrity, true, true),
        (Proof::MigrationDelivery, true, true),
        (Proof::LoadBalancing, true, true),
        (Proof::Affinity, true, true),
        (Proof::Classes, true, true),
        (Proof::Display, false, true),
        (Proof::FirstFrame, true, true),
        (Proof::Ibpb, true, true),
        (Proof::I8042, true, false),
        (Proof::Keyboard, true, true),
        (Proof::FirstFile, true, false),
        (Proof::Nvme, true, false),
        (Proof::NetworkCard, true, false),
        (Proof::IommuDevices, true, true),
        (Proof::IoApicRemapped, true, true),
        (Proof::BusMastering, true, false),
    ];

    const REASONS: [Why; 2] = [Why::Missing, Why::DidNotWork];

    #[test]
    fn the_proofs_that_can_have_nothing_to_test_are_listed_once_in_order_each_with_a_reason() {
        let rows: Vec<_> = CAN_BE_EMPTY
            .iter()
            .map(|row| (row.proof, row.missing.is_some(), row.did_not_work.is_some()))
            .collect();
        assert_eq!(rows, EMPTY);
        for pair in CAN_BE_EMPTY.windows(2) {
            assert!(
                (pair[0].proof as usize) < pair[1].proof as usize,
                "{:?} stands before {:?}",
                pair[0].proof,
                pair[1].proof
            );
        }
        for row in CAN_BE_EMPTY {
            assert!(
                row.missing.is_some() || row.did_not_work.is_some(),
                "{:?} has no reason",
                row.proof
            );
            for words in REASONS.iter().filter_map(|&why| row.words(why)) {
                assert!(!words.is_empty() && !words.contains('\n'), "{words}");
                assert!(!words.contains(BEGINS_BETWEEN), "{words}");
            }
            assert_eq!(row.words(Why::Missing), row.missing);
            assert_eq!(row.words(Why::DidNotWork), row.did_not_work);
        }
    }

    #[test]
    fn a_proof_with_nothing_to_test_has_neither_passed_nor_failed_and_keeps_its_reason() {
        for &proof in Proof::ALL {
            let row = EMPTY.iter().find(|row| row.0 == proof);
            for why in REASONS {
                let listed = row.is_some_and(|&(_, missing, did_not_work)| match why {
                    Why::Missing => missing,
                    Why::DidNotWork => did_not_work,
                });
                let mut tally = passed_all();
                assert_eq!(tally.empty(proof), None);
                tally.record(proof, Answer::NothingToTest(why));
                if listed {
                    assert!(tally.ran(proof), "{proof:?}, {why:?}");
                    assert!(!tally.passed(proof), "{proof:?}, {why:?}");
                    assert_eq!(tally.empty(proof), Some(why), "{proof:?}");
                    assert_eq!(tally.failures().count(), 0);
                    assert!(!tally.must_stop());
                    // The verdict names it with one pass less, and says "degraded" unless the list expects it.
                    for list in LISTS {
                        let expected = list.iter().any(|row| row.proof == proof && row.why == why);
                        assert_eq!(tally.expected_empty(proof, list).is_some(), expected);
                        assert_eq!(
                            verdict_by(tally, list),
                            format!(
                                "intuence-kernel: boot verdict: {}88 of 89 proofs passed; nothing to test: {}\n",
                                if expected { "" } else { "degraded: " },
                                proof.name()
                            )
                        );
                    }
                    // No other proof has one, and a failure recorded for this one stays one.
                    assert_eq!(tally.empty_ones().collect::<Vec<_>>(), [(proof, why)]);
                    tally.record(proof, false);
                    assert_eq!(tally.empty(proof), None, "{proof:?}");
                    assert!(!tally.passed(proof), "{proof:?}");
                    tally.record(proof, Answer::NothingToTest(why));
                    assert!(!tally.passed(proof), "{proof:?}");
                } else {
                    // A reason that the table does not have: a mistake of the kernel's own.
                    assert_eq!(tally.failures().collect::<Vec<_>>(), [proof], "{why:?}");
                    assert_eq!(tally.empty(proof), None);
                    assert_eq!(tally.must_stop(), REFUSING.contains(&proof));
                }
            }
        }
    }

    #[test]
    fn each_build_s_list_of_expected_empty_proofs_is_exactly_this() {
        // Written here again, so that no name, reason or item gets onto a list or off it in one place alone (ADR-0013
        // Amendment 6, E2; owner items 440 and 615; TASKS item 430).
        let rows = |list: &[ExpectedEmpty]| -> Vec<_> {
            list.iter()
                .map(|row| (row.proof, row.why, row.words, row.until))
                .collect()
        };
        let guard = (Proof::Ibpb, Why::Missing, "no such guard here", None);
        assert_eq!(rows(EXPECTED_EMPTY), [guard]);
        let not_yet = "not in this package yet";
        assert_eq!(
            rows(EXPECTED_EMPTY_IN_THE_ALPHA),
            [
                guard,
                (Proof::I8042, Why::Missing, not_yet, Some(444)),
                (Proof::Keyboard, Why::Missing, not_yet, Some(444)),
                (Proof::SealedImage, Why::DidNotWork, not_yet, Some(275)),
                (Proof::FirstFile, Why::Missing, not_yet, Some(275)),
            ]
        );
        // This host's build isn't the alpha's.
        assert_eq!(EXPECTED_HERE, EXPECTED_EMPTY);
        for row in LISTS.into_iter().flatten() {
            assert!(can_say(row.proof, row.why), "{:?} never says so", row.proof);
        }
    }

    #[test]
    fn a_proof_on_a_list_is_expected_for_its_one_reason_alone() {
        // The keyboard's proof can give both reasons, and only one is on the alpha's list.
        let mut tally = passed_all();
        tally.record(Proof::Keyboard, Answer::NothingToTest(Why::DidNotWork));
        for list in LISTS {
            assert_eq!(tally.expected_empty(Proof::Keyboard, list), None);
            assert_eq!(
                tally.unexpected_empty_ones(list).collect::<Vec<_>>(),
                [(Proof::Keyboard, Why::DidNotWork)]
            );
        }
        // One that passed, or did not run, is on no list's account.
        for list in LISTS {
            assert_eq!(passed_all().expected_empty(Proof::Ibpb, list), None);
            assert_eq!(Tally::new().expected_empty(Proof::Ibpb, list), None);
        }
    }

    #[test]
    fn the_verdict_names_what_had_nothing_to_test_right_before_what_failed() {
        // The start files take all that follows "; failed: " as the names of failed proofs.
        let mut tally = passed_all();
        for row in EXPECTED_EMPTY_IN_THE_ALPHA {
            tally.record(row.proof, Answer::NothingToTest(row.why));
        }
        assert_eq!(
            verdict_by(tally, EXPECTED_EMPTY_IN_THE_ALPHA),
            "intuence-kernel: boot verdict: 84 of 89 proofs passed; nothing to test: sealed image, IBPB at each change of process, i8042, keyboard, program from its file\n"
        );
        assert_eq!(
            verdict_by(tally, EXPECTED_EMPTY),
            "intuence-kernel: boot verdict: degraded: 84 of 89 proofs passed; nothing to test: sealed image, IBPB at each change of process, i8042, keyboard, program from its file\n"
        );
        tally.record_unmeasured(Proof::WaitTiming);
        tally.record_unchecked(Proof::NetworkCard);
        tally.record(Proof::SpeculationControls, false);
        assert_eq!(
            verdict_by(tally, EXPECTED_EMPTY_IN_THE_ALPHA),
            "intuence-kernel: boot verdict: degraded: 81 of 89 proofs passed; not measured: wait timing; not checked: network card; nothing to test: sealed image, IBPB at each change of process, i8042, keyboard, program from its file; failed: speculation controls\n"
        );
        // A failure recorded for one of them stays one, and the verdict has it once.
        tally.record(Proof::I8042, false);
        assert_eq!(
            verdict_by(tally, EXPECTED_EMPTY_IN_THE_ALPHA),
            "intuence-kernel: boot verdict: degraded: 81 of 89 proofs passed; not measured: wait timing; not checked: network card; nothing to test: sealed image, IBPB at each change of process, keyboard, program from its file; failed: speculation controls, i8042\n"
        );
    }

    #[test]
    fn no_word_for_nothing_to_test_is_one_that_fails_a_boot() {
        // `cargo xtask` fails a gating boot on these two wherever they stand in the verdict.
        let fails = |words: &str| words.contains(NOT_MEASURED) || words.contains(NOT_CHECKED);
        assert!(fails("degraded: 0 of 1 proofs passed; not measured: x"));
        assert!(!fails(NOTHING_TO_TEST));
        for row in CAN_BE_EMPTY {
            assert!(!fails(row.proof.name()), "{:?}", row.proof);
            for words in REASONS.iter().filter_map(|&why| row.words(why)) {
                assert!(!fails(words), "{words}");
            }
        }
        for row in LISTS.into_iter().flatten() {
            assert!(!fails(row.words), "{}", row.words);
        }
    }

    #[test]
    fn a_proof_not_run_not_measured_or_not_checked_has_no_reason_for_being_empty() {
        let mut tally = Tally::new();
        assert_eq!(tally.empty(Proof::Keyboard), None);
        tally.record(Proof::Keyboard, Answer::NothingToTest(Why::Missing));
        assert_eq!(tally.empty(Proof::Keyboard), Some(Why::Missing));
        // Where it is recorded with both, something did not work, whichever came first.
        tally.record(Proof::Keyboard, Answer::NothingToTest(Why::DidNotWork));
        assert_eq!(tally.empty(Proof::Keyboard), Some(Why::DidNotWork));
        tally.record(Proof::Keyboard, Answer::NothingToTest(Why::Missing));
        assert_eq!(tally.empty(Proof::Keyboard), Some(Why::DidNotWork));
        tally.record_unchecked(Proof::Keyboard);
        assert_eq!(tally.empty(Proof::Keyboard), None);
        tally.record(Proof::Numa, Answer::NothingToTest(Why::Missing));
        tally.record_unmeasured(Proof::Numa);
        assert_eq!(tally.empty(Proof::Numa), None);
    }

    #[test]
    fn an_answer_is_a_bool_s_or_its_own() {
        for passed in [true, false] {
            let (mut plain, mut own) = (Tally::new(), Tally::new());
            plain.record(Proof::Vfs, passed);
            own.record(
                Proof::Vfs,
                if passed {
                    Answer::Passed
                } else {
                    Answer::Failed
                },
            );
            assert_eq!(plain, own);
            assert_eq!(plain.passed(Proof::Vfs), passed);
        }
    }

    #[test]
    fn only_a_missing_subject_is_handed_on_as_missing() {
        assert_eq!(
            Answer::NothingToTest(Why::Missing).handed_on(),
            Why::Missing
        );
        for other in [
            Answer::Passed,
            Answer::Failed,
            Answer::NothingToTest(Why::DidNotWork),
        ] {
            assert_eq!(other.handed_on(), Why::DidNotWork, "{other:?}");
        }
    }

    #[test]
    fn only_a_firmware_that_describes_no_iommu_lacks_one() {
        assert_eq!(no_iommu(IommuStatus::Absent), Why::Missing);
        for status in [
            IommuStatus::NotRun,
            IommuStatus::Translating,
            IommuStatus::Failed,
        ] {
            assert_eq!(no_iommu(status), Why::DidNotWork, "{status:?}");
        }
    }

    #[test]
    fn only_a_machine_with_one_processor_lacks_the_second() {
        assert_eq!(no_second_processor(true, 1), Why::Missing);
        for (complete, online) in [(false, 1), (true, 2), (false, 2), (true, 0), (false, 0)] {
            assert_eq!(
                no_second_processor(complete, online),
                Why::DidNotWork,
                "complete {complete}, {online} online"
            );
        }
    }

    #[test]
    fn the_verdict_and_the_refusal_are_kernel_lines() {
        let mut tally = passed_all();
        tally.record(Proof::PageTables, false);
        for line in [verdict(tally), refusal(tally)] {
            assert!(line.starts_with(PREFIX), "{line}");
            assert!(line.ends_with('\n'), "{line}");
            assert_eq!(line.matches('\n').count(), 1, "{line}");
        }
    }
}
