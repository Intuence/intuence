//! The checks, in their order, and what comes out of them.

use crate::known::{Known, Slot};
use crate::parts::{MAX_PARTS, Part, Parts, is_segment};
use crate::tables;
use crate::units::Units;
use intuence_loader_outcome::{
    CORE_PAGES, MAX_COPIED_PAGES, MAX_PAGE_TABLES, MAX_RELRO_PAGES, MAX_STACK_PAGES,
    MAX_WRITABLE_PAGES, Outcome, PAGE, Refusal, SERVICE, USER_END,
};
use vnbf_format::{
    Error, ExeManifest, ExecutableError, Flags, Image, Kind as SectionKind, ManifestError,
    ParseOptions, RelocsError, Section, executable_pages, read_relocs,
};

/// The userspace ABI that this release has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Abi {
    /// A program has to be built against this one.
    pub major: u16,
    /// And against this minor at least (`intuence_abi::start::ABI_MIN_MINOR`),
    pub oldest_minor: u16,
    /// and this one at most.
    pub newest_minor: u16,
}

/// What a program has more of than it may have. The value in [`PlanError::TooMany`] says how many.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limit {
    /// Parts: at most [`MAX_PARTS`].
    Parts,
    /// Pages that it may write: at most [`MAX_WRITABLE_PAGES`].
    Writable,
    /// Pages of stack: at most [`MAX_STACK_PAGES`].
    Stack,
    /// Pages that are read-only after relocation: at most [`MAX_RELRO_PAGES`].
    AfterRelocation,
    /// Pages of read-only segments that are copied: at most [`MAX_COPIED_PAGES`].
    Copied,
    /// Page tables, where its pieces lie at the worst: at most [`MAX_PAGE_TABLES`].
    PageTables,
}

/// What is wrong with an import slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportFault {
    /// It isn't behind the one before it.
    Order,
    /// It isn't a multiple of 8.
    Misaligned,
    /// Its eight bytes aren't all in the content of a segment that is read-only after relocation. In
    /// any other one the program could write them, and its calls go through them.
    Place,
    /// Its eight bytes aren't zero in the file.
    NotZero,
    /// A relocation writes there too.
    Relocated,
    /// Its export isn't inside `system.core`.
    Export,
}

/// Why the service doesn't start the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanError {
    /// The file is another program. Nothing else of it was read.
    Another,
    /// The file breaks a rule of the container.
    Image(Error),
    /// The manifest breaks a rule, or doesn't fit the image.
    Manifest(ManifestError),
    /// It was built against this userspace ABI, which the release doesn't have.
    Abi((u16, u16)),
    /// It needs these processor features beyond the baseline. No program may yet: the release has no
    /// check of them.
    CpuFeatures(u64),
    /// Its imports were bound against another `system.core`.
    Core,
    /// Its code doesn't have pages of the file to itself.
    Code(ExecutableError),
    /// Its relocations break a rule.
    Relocations(RelocsError),
    /// The value that this slot of its relocations starts with is so large that a base could make it
    /// run over.
    Addend(u64),
    /// Something is wrong with the import slot at this place.
    Import(u64, ImportFault),
    /// It has more of something than it may have.
    TooMany(Limit, u64),
    /// Unmapping could cost the service this much for it, and its budget is
    /// [`SERVICE`]`.change_burst`.
    Unmapping(Units),
}

impl PlanError {
    /// The number that the service ends with.
    pub const fn outcome(self) -> Outcome {
        Outcome::Refused(match self {
            Self::Another => return Outcome::Another,
            Self::Image(_) => Refusal::Image,
            Self::Manifest(_) => Refusal::Manifest,
            Self::Abi(_) => Refusal::Abi,
            Self::CpuFeatures(_) => Refusal::CpuFeatures,
            Self::Core => Refusal::Core,
            Self::Code(_) => Refusal::Code,
            Self::Relocations(_) | Self::Addend(_) => Refusal::Relocations,
            Self::Import(..) => Refusal::Imports,
            Self::TooMany(limit, _) => match limit {
                Limit::Parts => Refusal::Mappings,
                Limit::Writable => Refusal::Writable,
                Limit::Stack => Refusal::Stack,
                Limit::AfterRelocation => Refusal::AfterRelocation,
                Limit::Copied => Refusal::Copied,
                Limit::PageTables => Refusal::PageTables,
            },
            Self::Unmapping(_) => Refusal::Unmapping,
        })
    }
}

/// A program that the service can start: its parts, and what they are filled with.
#[derive(Clone, Copy, Debug)]
pub struct Plan<'a> {
    pub(crate) image: Image<'a>,
    pub(crate) relocations: Option<Section<'a>>,
    pub(crate) slots: &'a [Slot],
    parts: Parts,
    lowest: Part,
    entry: u64,
    span: u64,
    stack_pages: u64,
    page_tables: u64,
    unmapping: Units,
}

impl<'a> Plan<'a> {
    /// Checks `file`, the whole signed file, against what is `known` of it, and lays it out.
    ///
    /// `core` is the release fingerprint of the `system.core` that the service itself runs with, and
    /// `abi` what the release has.
    ///
    /// The digest comes first, before anything else of the file is read.
    ///
    /// # Errors
    ///
    /// [`PlanError`], at the first check that fails, in the order of its variants.
    pub fn new(
        file: &'a [u8],
        known: &'a Known,
        core: &[u8; 32],
        abi: Abi,
    ) -> Result<Self, PlanError> {
        let first = file
            .first_chunk::<128>()
            .ok_or(PlanError::Image(Error::Truncated))?;
        known.header(first)?;
        // The default refuses an unsigned file.
        let image = Image::parse(file, ParseOptions::default()).map_err(PlanError::Image)?;

        let manifest = image
            .manifest()
            .ok_or(PlanError::Image(Error::ManifestCount))?;
        let manifest = ExeManifest::decode(manifest.stored).map_err(PlanError::Manifest)?;
        manifest
            .check_against(&image)
            .map_err(PlanError::Manifest)?;
        let (major, minor) = manifest.abi;
        if major != abi.major || minor < abi.oldest_minor || minor > abi.newest_minor {
            return Err(PlanError::Abi(manifest.abi));
        }
        if manifest.cpu_features.0 != 0 {
            return Err(PlanError::CpuFeatures(manifest.cpu_features.0));
        }
        if known.core != *core {
            return Err(PlanError::Core);
        }
        executable_pages(&image).map_err(PlanError::Code)?;

        let relocations = image
            .sections()
            .find(|section| section.entry.kind() == SectionKind::Relocs);
        let slots = known.slots();
        let relocated = check_relocations(&image, relocations.as_ref(), slots)?;
        check_imports(&image, slots, relocated)?;

        let parts = Parts::of(&image);
        let stack_pages = manifest.stack.reserve.div_ceil(PAGE);
        for (limit, has, most) in [
            (Limit::Parts, parts.count, MAX_PARTS as u64),
            (Limit::Writable, parts.writable, MAX_WRITABLE_PAGES),
            (Limit::Stack, stack_pages, MAX_STACK_PAGES),
            (
                Limit::AfterRelocation,
                parts.after_relocation,
                MAX_RELRO_PAGES,
            ),
            (Limit::Copied, parts.copied, MAX_COPIED_PAGES),
        ] {
            if has > most {
                return Err(PlanError::TooMany(limit, has));
            }
        }
        let runs = parts.iter().map(|part| tables::run(part.at, part.pages));
        let page_tables = tables::at_most(runs, stack_pages);
        if page_tables > MAX_PAGE_TABLES {
            return Err(PlanError::TooMany(Limit::PageTables, page_tables));
        }
        // An image with code has a part, so there is always one.
        let lowest = *parts
            .iter()
            .next()
            .ok_or(PlanError::Image(Error::NoSegment))?;
        let unmapping = Units::of(parts.iter(), &lowest, stack_pages);
        if unmapping.most > u64::from(SERVICE.change_burst) {
            return Err(PlanError::Unmapping(unmapping));
        }
        Ok(Self {
            image,
            relocations,
            slots,
            parts,
            lowest,
            entry: manifest.entry,
            span: manifest.image_span,
            stack_pages,
            page_tables,
            unmapping,
        })
    }

    /// Its parts, lowest first.
    pub fn parts(&self) -> impl Iterator<Item = &Part> {
        self.parts.iter()
    }

    /// Its lowest part, by which its place is drawn.
    pub const fn lowest(&self) -> &Part {
        &self.lowest
    }

    /// Where its first thread starts, from its base.
    pub const fn entry(&self) -> u64 {
        self.entry
    }

    /// How many bytes it takes from its base on, its gaps included.
    pub const fn span(&self) -> u64 {
        self.span
    }

    /// How many pages its stack has. All of it is made at once: pages can't be added later yet
    /// (VNBF errata EX3).
    pub const fn stack_pages(&self) -> u64 {
        self.stack_pages
    }

    /// How many page tables it needs at the worst, the ones for the screen among them.
    pub const fn page_tables(&self) -> u64 {
        self.page_tables
    }

    /// What unmapping can cost the service at the most until the program runs.
    pub const fn unmapping(&self) -> &Units {
        &self.unmapping
    }
}

/// Reads the relocations once and writes nothing. Afterwards none of them can fail, at any base that
/// a program can have.
///
/// The result is the first of `slots` that is a relocation's too, if there is one. It is right if the
/// slots ascend, which [`check_imports`] looks at before it uses it.
fn check_relocations(
    image: &Image<'_>,
    relocations: Option<&Section<'_>>,
    slots: &[Slot],
) -> Result<Option<u64>, PlanError> {
    let Some(relocations) = relocations else {
        return Ok(None);
    };
    let mut addend = None;
    let mut both = None;
    let mut slots = slots.iter().map(|slot| slot.at).peekable();
    read_relocs(image, relocations, |at| {
        // Every base is below the end of the user half.
        let fits = word_at(image, at)
            .is_some_and(|value| u64::from_le_bytes(value).checked_add(USER_END).is_some());
        if !fits {
            addend = addend.or(Some(at));
        }
        while slots.next_if(|slot| *slot < at).is_some() {}
        if slots.peek() == Some(&at) {
            both = both.or(Some(at));
        }
    })
    .map_err(PlanError::Relocations)?;
    addend.map_or(Ok(both), |at| Err(PlanError::Addend(at)))
}

/// Checks each import slot. `relocated` is the first one that a relocation writes too.
fn check_imports(
    image: &Image<'_>,
    slots: &[Slot],
    relocated: Option<u64>,
) -> Result<(), PlanError> {
    let mut before = None;
    for slot in slots {
        let fault = |fault| Err(PlanError::Import(slot.at, fault));
        if before.is_some_and(|before| slot.at <= before) {
            return fault(ImportFault::Order);
        }
        before = Some(slot.at);
        if !slot.at.is_multiple_of(8) {
            return fault(ImportFault::Misaligned);
        }
        let home = segment_at(image, slot.at);
        if home.is_none_or(|home| !home.entry.flags.has(Flags::RELRO)) {
            return fault(ImportFault::Place);
        }
        if word_at(image, slot.at) != Some([0; 8]) {
            return fault(ImportFault::NotZero);
        }
        if relocated == Some(slot.at) {
            return fault(ImportFault::Relocated);
        }
        // The service has no list of the exports: the build checks that this is where one starts.
        if slot.export >= CORE_PAGES.saturating_mul(PAGE) {
            return fault(ImportFault::Export);
        }
    }
    Ok(())
}

/// The segment whose content has all of the eight bytes at `at`.
fn segment_at<'a>(image: &Image<'a>, at: u64) -> Option<Section<'a>> {
    image.sections().filter(is_segment).find(|segment| {
        at.checked_sub(segment.entry.mem_offset)
            .and_then(|into| into.checked_add(8))
            .is_some_and(|end| end <= segment.entry.content_size)
    })
}

/// The eight bytes at `at` as the file has them, if they are the content of a segment.
fn word_at(image: &Image<'_>, at: u64) -> Option<[u8; 8]> {
    let segment = segment_at(image, at)?;
    let into = usize::try_from(at.checked_sub(segment.entry.mem_offset)?).ok()?;
    segment.stored.get(into..)?.first_chunk::<8>().copied()
}
