//! What the pages of a part hold when the program gets them.

use crate::Plan;
use crate::parts::{Kind, Part, is_segment};
use intuence_loader_outcome::PAGE;
use vnbf_format::{RelocsError, read_relocs};

/// Why a part isn't filled. None of these can happen to a part of the plan that is asked, with as many
/// bytes as it wants, at a base that [`Plan::draw_image`] gave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FillError {
    /// The part comes from the file as it is, or isn't one of the plan's.
    Part,
    /// There are more or fewer bytes than the pages that are to be filled.
    Length,
    /// The relocations break a rule.
    Relocations(RelocsError),
    /// The value for the slot at this place runs over, or the place isn't in the part.
    Slot(u64),
}

impl Plan<'_> {
    /// Fills the pages of `part` that have contents: `out` is all of them, as many as
    /// [`Kind::Made`] says. The program will be at `base`, and `system.core` at `core`.
    ///
    /// They get the contents that the file has, and zeros behind those. Then the base is added in
    /// each slot of the relocations, and each import slot gets its export's address.
    ///
    /// The part is filled as a whole. The relocations are one stream, which has to be read from its
    /// beginning for each part.
    ///
    /// # Errors
    ///
    /// [`FillError`]. Then nothing says what `out` holds.
    pub fn fill(&self, part: &Part, base: u64, core: u64, out: &mut [u8]) -> Result<(), FillError> {
        let Kind::Made { filled } = part.kind else {
            return Err(FillError::Part);
        };
        let bytes = filled.saturating_mul(PAGE);
        if u64::try_from(out.len()) != Ok(bytes) {
            return Err(FillError::Length);
        }
        let content = self.content(part).ok_or(FillError::Part)?;
        let (head, tail) = out
            .split_at_mut_checked(content.len())
            .ok_or(FillError::Length)?;
        // Both have one length, by the split. `copy_from_slice` would bring a panic for two lengths.
        for (to, from) in head.iter_mut().zip(content) {
            *to = *from;
        }
        tail.fill(0);

        // Where a place in the program is in `out`, if it is there.
        let inside = |at: u64| at.checked_sub(part.at).filter(|into| *into < bytes);
        if let Some(relocations) = &self.relocations {
            let mut failed = None;
            read_relocs(&self.image, relocations, |at| {
                let Some(into) = inside(at) else {
                    return;
                };
                if change(out, into, |addend| addend.checked_add(base)).is_none() {
                    failed = failed.or(Some(at));
                }
            })
            .map_err(FillError::Relocations)?;
            if let Some(at) = failed {
                return Err(FillError::Slot(at));
            }
        }
        for slot in self.slots {
            if let Some(into) = inside(slot.at) {
                change(out, into, |_| core.checked_add(slot.export))
                    .ok_or(FillError::Slot(slot.at))?;
            }
        }
        Ok(())
    }

    /// What the file has for `part`, from its first byte on: less than its pages hold, or as much.
    fn content(&self, part: &Part) -> Option<&[u8]> {
        let segment = self.image.sections().filter(is_segment).find(|segment| {
            part.at
                .checked_sub(segment.entry.mem_offset)
                .is_some_and(|into| into < segment.entry.mem_size)
        })?;
        let into = part.at.checked_sub(segment.entry.mem_offset)?;
        // Behind the segment's contents there is nothing, and so nothing to copy.
        Some(
            usize::try_from(into)
                .ok()
                .and_then(|into| segment.stored.get(into..))
                .unwrap_or(&[]),
        )
    }
}

/// Puts `new` of the number at `into` there. `None` if there is no such number, or it isn't in `out`.
fn change(out: &mut [u8], into: u64, new: impl FnOnce(u64) -> Option<u64>) -> Option<()> {
    let word = out
        .get_mut(usize::try_from(into).ok()?..)?
        .first_chunk_mut::<8>()?;
    *word = new(u64::from_le_bytes(*word))?.to_le_bytes();
    Some(())
}
