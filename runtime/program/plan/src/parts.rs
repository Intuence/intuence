//! The parts of a program: what the service maps, each with one call.

use intuence_loader_outcome::{PAGE, PROGRAM};
use vnbf_format::{Flags, Image, Kind as SectionKind, Section};

/// How many of a program's mappings are not its parts: its stack, and the screen, which the program
/// maps itself.
const OTHERS: u32 = 2;

/// The most parts that a program may have.
pub const MAX_PARTS: usize = (PROGRAM.mappings - OTHERS) as usize;

/// What the program may do with a part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    /// Read it.
    Read,
    /// Read and execute it: its code.
    ReadExecute,
    /// Read and write it.
    ReadWrite,
}

/// Where a part's pages come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// They are the file's own pages, from this offset on. Nothing is copied, and nobody can write
    /// them.
    File {
        /// A whole number of pages from the beginning of the file.
        offset: u64,
    },
    /// They are new memory, zeros at first.
    Made {
        /// How many of its pages, from the first one on, [`crate::Plan::fill`] fills before the
        /// program gets the part. The others stay zero, so nobody has to map them for that. It can be
        /// none at all.
        filled: u64,
    },
}

/// One part: pages next to each other that are mapped with one call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    /// Where it starts, from the program's base. A whole number of pages.
    pub at: u64,
    /// How many pages it has. At least one.
    pub pages: u64,
    /// What the program may do with it.
    pub access: Access,
    /// Where its pages come from.
    pub kind: Kind,
}

impl Part {
    /// How many bytes it has.
    pub const fn bytes(&self) -> u64 {
        // A part lies inside an image of at most 2 GiB, so this never clamps.
        self.pages.saturating_mul(PAGE)
    }

    /// The first byte behind it, from the program's base.
    pub const fn end(&self) -> u64 {
        self.at.saturating_add(self.bytes())
    }
}

/// The parts of one program, lowest first, and what they add up to.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Parts {
    list: [Option<Part>; MAX_PARTS],
    /// How many there are, those among them that the list has no room for.
    pub(crate) count: u64,
    /// Pages of parts that the program may write.
    pub(crate) writable: u64,
    /// Pages of parts that are read-only once they are filled, with relocations in them.
    pub(crate) after_relocation: u64,
    /// Pages of read-only segments that are copied.
    pub(crate) copied: u64,
}

impl Parts {
    /// The parts of `image`, whose executable pages have passed
    /// [`vnbf_format::executable_pages`].
    ///
    /// - **Code** comes straight from the file.
    /// - **Read-only data** comes straight from the file as far as whole pages of the file are its
    ///   own. If anything is left, a last page with something else of the file behind it, or pages of
    ///   zeros, that is copied.
    /// - **Data, and what is read-only after relocation,** is made.
    pub(crate) fn of(image: &Image<'_>) -> Self {
        let mut parts = Self {
            list: [None; MAX_PARTS],
            count: 0,
            writable: 0,
            after_relocation: 0,
            copied: 0,
        };
        for segment in image.sections().filter(is_segment) {
            let entry = &segment.entry;
            let (at, offset) = (entry.mem_offset, entry.file_offset);
            let pages = entry.mem_size.div_ceil(PAGE);
            let filled = entry.content_size.div_ceil(PAGE);
            let part = |access, kind| Part {
                at,
                pages,
                access,
                kind,
            };
            if entry.flags.has(Flags::EXECUTE) {
                parts.push(part(Access::ReadExecute, Kind::File { offset }));
            } else if entry.flags.has(Flags::RELRO) {
                parts.after_relocation = parts.after_relocation.saturating_add(pages);
                parts.push(part(Access::Read, Kind::Made { filled }));
            } else if entry.flags.has(Flags::WRITE) {
                parts.writable = parts.writable.saturating_add(pages);
                parts.push(part(Access::ReadWrite, Kind::Made { filled }));
            } else {
                let whole = entry.content_size.checked_div(PAGE).unwrap_or(0);
                let left = pages.saturating_sub(whole);
                if whole != 0 {
                    parts.push(Part {
                        pages: whole,
                        ..part(Access::Read, Kind::File { offset })
                    });
                }
                if left != 0 {
                    // The page that is partly full, if there is one: the others hold zeros alone.
                    let filled = filled.saturating_sub(whole);
                    parts.copied = parts.copied.saturating_add(left);
                    parts.push(Part {
                        at: at.saturating_add(whole.saturating_mul(PAGE)),
                        pages: left,
                        ..part(Access::Read, Kind::Made { filled })
                    });
                }
            }
        }
        parts
    }

    fn push(&mut self, part: Part) {
        self.count = self.count.saturating_add(1);
        if let Some(free) = self.list.iter_mut().find(|place| place.is_none()) {
            *free = Some(part);
        }
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = &Part> + Clone {
        self.list.iter().flatten()
    }
}

/// Whether `section` is one of the program's segments.
pub(crate) fn is_segment(section: &Section<'_>) -> bool {
    section.entry.kind() == SectionKind::Segment
}
