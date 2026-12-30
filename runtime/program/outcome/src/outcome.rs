//! The number that the service ends with.
//!
//! | Bits | What |
//! |---|---|
//! | 0 to 15 | The kernel's status for [`Outcome::Failed`], without its sign |
//! | 16 to 23 | Which [`Refusal`] or which [`Step`] |
//! | 24 to 31 | The kind |
//! | 32 to 63 | Zero |
//!
//! No kind is 0, so a service that ends with a plain 0 has not said "ready".

/// Why the program's file is refused, though it is the one that the service knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Refusal {
    /// It breaks a rule of the container.
    Image = 1,
    /// Its manifest breaks a rule, or does not fit the image.
    Manifest = 2,
    /// It was built for a userspace ABI that this release does not have.
    Abi = 3,
    /// It needs processor features beyond the baseline, which nobody has checked.
    CpuFeatures = 4,
    /// Its imports were bound against another `system.core`.
    Core = 5,
    /// Its code does not have pages of the file to itself.
    Code = 6,
    /// Its relocations break a rule, or one can overflow.
    Relocations = 7,
    /// The table of its import slots does not fit it.
    Imports = 8,
    /// It needs more mappings than a program may have.
    Mappings = 9,
    /// It has more writable pages than the service makes.
    Writable = 10,
    /// Its stack is larger than the service makes.
    Stack = 11,
    /// It has more pages that are read-only after relocation than the service makes.
    AfterRelocation = 12,
    /// More of its read-only pages would have to be copied than the service copies.
    Copied = 13,
    /// It could need more page tables than a process may have.
    PageTables = 14,
    /// Unmapping could cost the service more than its budget, until the program runs.
    Unmapping = 15,
}

impl Refusal {
    /// Every one of them, in the order of their numbers.
    pub const ALL: [Self; 15] = [
        Self::Image,
        Self::Manifest,
        Self::Abi,
        Self::CpuFeatures,
        Self::Core,
        Self::Code,
        Self::Relocations,
        Self::Imports,
        Self::Mappings,
        Self::Writable,
        Self::Stack,
        Self::AfterRelocation,
        Self::Copied,
        Self::PageTables,
        Self::Unmapping,
    ];

    /// For the kernel's line: what is wrong with the file.
    pub const fn words(self) -> &'static str {
        match self {
            Self::Image => "its container breaks a rule",
            Self::Manifest => "its manifest breaks a rule",
            Self::Abi => "it was built for another userspace ABI",
            Self::CpuFeatures => "it needs processor features beyond the baseline",
            Self::Core => "it was bound against another system.core",
            Self::Code => "its code shares pages of the file",
            Self::Relocations => "its relocations break a rule",
            Self::Imports => "its import slots don't fit it",
            Self::Mappings => "it needs too many mappings",
            Self::Writable => "it has too many writable pages",
            Self::Stack => "its stack is too large",
            Self::AfterRelocation => "it has too many pages that are read-only after relocation",
            Self::Copied => "too many of its read-only pages would have to be copied",
            Self::PageTables => "it could need too many page tables",
            Self::Unmapping => "its start could need too much unmapping",
        }
    }
}

/// A call to the kernel that the service makes, by what it is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Step {
    /// Mapping the first page of the file, to compare the digest.
    MapHeader = 1,
    /// Unmapping it.
    UnmapHeader = 2,
    /// Mapping the whole file.
    MapFile = 3,
    /// Making the program's process.
    CreateProcess = 4,
    /// Mapping the program's lowest part anywhere, to learn the place.
    DrawPlace = 5,
    /// Unmapping that part or the stack from a place without room, to draw again.
    DropPlace = 6,
    /// Mapping pages of the file into the program.
    MapFromFile = 7,
    /// Making the memory for a part that is filled.
    MakeMemory = 8,
    /// Mapping that memory, to fill it.
    MapToFill = 9,
    /// Unmapping it when it is filled.
    UnmapFilled = 10,
    /// Mapping that memory into the program.
    MapMemory = 11,
    /// Making the memory for the stack.
    MakeStack = 12,
    /// Mapping the stack into the program.
    MapStack = 13,
    /// Closing a handle that is not needed any more.
    CloseHandle = 14,
    /// Starting the program.
    StartProcess = 15,
}

impl Step {
    /// Every one of them, in the order of their numbers.
    pub const ALL: [Self; 15] = [
        Self::MapHeader,
        Self::UnmapHeader,
        Self::MapFile,
        Self::CreateProcess,
        Self::DrawPlace,
        Self::DropPlace,
        Self::MapFromFile,
        Self::MakeMemory,
        Self::MapToFill,
        Self::UnmapFilled,
        Self::MapMemory,
        Self::MakeStack,
        Self::MapStack,
        Self::CloseHandle,
        Self::StartProcess,
    ];

    /// For the kernel's line: what the service could not do.
    pub const fn words(self) -> &'static str {
        match self {
            Self::MapHeader => "map the file's first page",
            Self::UnmapHeader => "unmap the file's first page",
            Self::MapFile => "map the file",
            Self::CreateProcess => "make the program's process",
            Self::DrawPlace => "map the program's lowest part",
            Self::DropPlace => "unmap a part from a place without room",
            Self::MapFromFile => "map pages of the file into the program",
            Self::MakeMemory => "make memory for the program",
            Self::MapToFill => "map new memory to fill it",
            Self::UnmapFilled => "unmap the filled memory",
            Self::MapMemory => "map new memory into the program",
            Self::MakeStack => "make the program's stack",
            Self::MapStack => "map the stack into the program",
            Self::CloseHandle => "close a handle",
            Self::StartProcess => "start the program",
        }
    }
}

/// How the service ended, as far as it could say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The program is ready, and the kernel has it.
    Ready,
    /// The kernel gave it no handle to a file.
    NoImage,
    /// The file is another program than the one that the service was built for.
    Another,
    /// What the build wrote into the service about its program can't be read.
    Block,
    /// No place that was drawn had room for the program.
    NoPlace,
    /// The file is the right one, and the service doesn't start it.
    Refused(Refusal),
    /// The kernel refused a call.
    Failed {
        /// Which one.
        step: Step,
        /// The kernel's status without its sign: 1 to 15 today. 0 is none, and `u16::MAX` stands for
        /// each that doesn't fit.
        status: u16,
    },
}

const READY: u8 = 1;
const NO_IMAGE: u8 = 2;
const ANOTHER: u8 = 3;
const BLOCK: u8 = 4;
const NO_PLACE: u8 = 5;
const REFUSED: u8 = 6;
const FAILED: u8 = 7;

impl Outcome {
    /// The call of `step` was refused with `status`, as the C ABI returns it: below zero.
    pub fn failed(step: Step, status: i64) -> Self {
        Self::Failed {
            step,
            status: u16::try_from(status.unsigned_abs()).unwrap_or(u16::MAX),
        }
    }

    /// The number that the service ends its thread with.
    pub const fn code(self) -> u64 {
        let (kind, which, status) = match self {
            Self::Ready => (READY, 0, 0),
            Self::NoImage => (NO_IMAGE, 0, 0),
            Self::Another => (ANOTHER, 0, 0),
            Self::Block => (BLOCK, 0, 0),
            Self::NoPlace => (NO_PLACE, 0, 0),
            Self::Refused(refusal) => (REFUSED, refusal as u8, 0),
            Self::Failed { step, status } => (FAILED, step as u8, status),
        };
        let [low, high] = status.to_le_bytes();
        u64::from_le_bytes([low, high, which, kind, 0, 0, 0, 0])
    }

    /// The outcome whose number is `code`. `None` for every other number: the service ended for
    /// another reason.
    pub fn from_code(code: u64) -> Option<Self> {
        let [low, high, which, kind, ..] = code.to_le_bytes();
        let outcome = match kind {
            READY => Self::Ready,
            NO_IMAGE => Self::NoImage,
            ANOTHER => Self::Another,
            BLOCK => Self::Block,
            NO_PLACE => Self::NoPlace,
            REFUSED => Self::Refused(Refusal::ALL.into_iter().find(|r| *r as u8 == which)?),
            FAILED => Self::Failed {
                step: Step::ALL.into_iter().find(|s| *s as u8 == which)?,
                status: u16::from_le_bytes([low, high]),
            },
            _ => return None,
        };
        // What an outcome doesn't use is zero, so each has one number.
        (outcome.code() == code).then_some(outcome)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every outcome, with each status that a call has today and the two at the ends.
    fn all() -> Vec<Outcome> {
        let mut all = vec![
            Outcome::Ready,
            Outcome::NoImage,
            Outcome::Another,
            Outcome::Block,
            Outcome::NoPlace,
        ];
        all.extend(Refusal::ALL.map(Outcome::Refused));
        for step in Step::ALL {
            let statuses = (0..=15).chain([u16::MAX]);
            all.extend(statuses.map(|status| Outcome::Failed { step, status }));
        }
        all
    }

    #[test]
    fn each_outcome_has_one_number_and_comes_back() {
        let all = all();
        assert_eq!(all.len(), 5 + 15 + 15 * 17);
        let mut codes: Vec<u64> = all.iter().map(|o| o.code()).collect();
        for (outcome, code) in all.iter().zip(&codes) {
            assert_eq!(Outcome::from_code(*code), Some(*outcome), "{code:#x}");
        }
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), all.len(), "two outcomes have one number");
    }

    /// The numbers are written out: the kernel and the service are one release, and a number in a
    /// record that somebody sends has to mean the same in the next.
    #[test]
    fn the_numbers_are_these() {
        let step = |step, status| Outcome::Failed { step, status };
        for (outcome, code) in [
            (Outcome::Ready, 0x0100_0000),
            (Outcome::NoImage, 0x0200_0000),
            (Outcome::Another, 0x0300_0000),
            (Outcome::Block, 0x0400_0000),
            (Outcome::NoPlace, 0x0500_0000),
            (Outcome::Refused(Refusal::Image), 0x0601_0000),
            (Outcome::Refused(Refusal::Unmapping), 0x060F_0000),
            (step(Step::MapHeader, 4), 0x0701_0004),
            (step(Step::StartProcess, 12), 0x070F_000C),
        ] {
            assert_eq!(outcome.code(), code, "{outcome:?}");
        }
        for (i, refusal) in Refusal::ALL.into_iter().enumerate() {
            assert_eq!(usize::from(refusal as u8), i + 1);
        }
        for (i, step) in Step::ALL.into_iter().enumerate() {
            assert_eq!(usize::from(step as u8), i + 1);
        }
    }

    #[test]
    fn any_other_number_is_another_reason() {
        // A plain 0 and 1, and the runtime's own three: a panic, a bad start record, an unwinding.
        for code in [0, 1, u64::MAX, u64::MAX - 1, u64::MAX - 2] {
            assert_eq!(Outcome::from_code(code), None, "{code:#x}");
        }
        // Every kind with every number below it, and a status where only a failed call has one.
        let mut known = 0;
        for kind in 0..=u8::MAX {
            for which in 0..=u8::MAX {
                for status in [0, 1] {
                    let code = u64::from_le_bytes([status, 0, which, kind, 0, 0, 0, 0]);
                    known += usize::from(Outcome::from_code(code).is_some());
                    // Nothing above the low half belongs to a number.
                    for bit in 32..64 {
                        assert_eq!(Outcome::from_code(code | 1 << bit), None);
                    }
                }
            }
        }
        assert_eq!(known, 5 + 15 + 15 * 2);
    }

    #[test]
    fn a_status_loses_its_sign_and_nothing_else() {
        for raw in -15i64..=-1 {
            let outcome = Outcome::failed(Step::MapFile, raw);
            let status = u16::try_from(-raw).unwrap();
            let step = Step::MapFile;
            assert_eq!(outcome, Outcome::Failed { step, status });
        }
        for raw in [-65_536, i64::MIN] {
            let Outcome::Failed { status, .. } = Outcome::failed(Step::MapFile, raw) else {
                panic!("a failed call");
            };
            assert_eq!(status, u16::MAX, "{raw}");
        }
    }

    #[test]
    fn no_two_have_the_same_words() {
        let mut words: Vec<&str> = Refusal::ALL.map(Refusal::words).to_vec();
        words.extend(Step::ALL.map(Step::words));
        let count = words.len();
        words.sort_unstable();
        words.dedup();
        assert_eq!(words.len(), count);
    }
}
