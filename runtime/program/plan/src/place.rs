//! Where a program goes: at random, as the kernel draws it, and never on something else.
//!
//! The service can't draw a random number, and needs none: a mapping that asks for no place gets one
//! that the kernel draws. So the service maps the program's lowest part that way, and the other parts
//! follow at their distances from it. The stack is drawn the same way.
//!
//! The kernel draws a place that is free for what it maps then. Whether the whole program fits there is
//! looked at here. If it doesn't, the part is unmapped and drawn again, [`MAX_PLACE_DRAWS`] times at
//! the most.

use crate::Plan;
use crate::parts::Part;
use intuence_loader_outcome::{CORE_PAGES, LOWEST, MAX_PLACE_DRAWS, PAGE, USER_END};

/// Why there is no place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawError<E> {
    /// The kernel didn't map it.
    Map(E),
    /// The kernel didn't unmap it, so it can't be drawn again.
    Unmap(E),
    /// None of the places had room for all of it.
    NoPlace,
}

impl Plan<'_> {
    /// Draws a place for the program, whose lowest part is then mapped. The result is the program's
    /// base.
    ///
    /// `core` is where `system.core` starts in the program's process. `map` maps the part anywhere and
    /// gives its address, and `unmap` takes the mapping at that address away again.
    ///
    /// A place is taken if the whole image, its gaps included, lies above the low addresses, inside the
    /// user half, and apart from `system.core`.
    ///
    /// # Errors
    ///
    /// [`DrawError`]. After [`DrawError::NoPlace`] nothing is mapped that wasn't before.
    pub fn draw_image<E>(
        &self,
        core: u64,
        mut map: impl FnMut(&Part) -> Result<u64, E>,
        mut unmap: impl FnMut(u64, &Part) -> Result<(), E>,
    ) -> Result<u64, DrawError<E>> {
        let lowest = self.lowest();
        draw(
            || map(lowest),
            |at| unmap(at, lowest),
            |at| {
                let base = at.checked_sub(lowest.at)?;
                let image = usable(base, self.span())?;
                apart(image, core_at(core)).then_some(base)
            },
        )
    }

    /// Draws a place for the stack of a program at `base`. The result is the address of its lowest
    /// byte; the stack pointer starts [`stack_pages`](Plan::stack_pages) pages above it.
    ///
    /// `map` maps the whole stack anywhere, and `unmap` takes it away again. A place is taken if the
    /// stack with a page on each side of it lies apart from the program and from `system.core`, so that
    /// a stack that runs over meets a page that isn't there.
    ///
    /// The start record isn't there yet, and neither is the screen, which the program maps itself. The
    /// kernel puts each into a place that is free then, which can be beside the stack.
    ///
    /// # Errors
    ///
    /// [`DrawError`]. After [`DrawError::NoPlace`] nothing is mapped that wasn't before.
    pub fn draw_stack<E>(
        &self,
        base: u64,
        core: u64,
        map: impl FnMut() -> Result<u64, E>,
        unmap: impl FnMut(u64) -> Result<(), E>,
    ) -> Result<u64, DrawError<E>> {
        let image = (base, base.saturating_add(self.span()));
        draw(map, unmap, |at| {
            let pages = self.stack_pages().checked_add(2)?;
            let room = usable(at.checked_sub(PAGE)?, pages.checked_mul(PAGE)?)?;
            (apart(room, image) && apart(room, core_at(core))).then_some(at)
        })
    }
}

/// Maps until `fits` takes the address.
fn draw<E>(
    mut map: impl FnMut() -> Result<u64, E>,
    mut unmap: impl FnMut(u64) -> Result<(), E>,
    fits: impl Fn(u64) -> Option<u64>,
) -> Result<u64, DrawError<E>> {
    for _ in 0..MAX_PLACE_DRAWS {
        let at = map().map_err(DrawError::Map)?;
        if let Some(place) = fits(at) {
            return Ok(place);
        }
        unmap(at).map_err(DrawError::Unmap)?;
    }
    Err(DrawError::NoPlace)
}

/// The `bytes` bytes from `at` as a beginning and an end, if a program may have them: whole pages from
/// [`LOWEST`] on, and inside the user half.
fn usable(at: u64, bytes: u64) -> Option<(u64, u64)> {
    let end = at.checked_add(bytes)?;
    (at.is_multiple_of(PAGE) && at >= LOWEST && end <= USER_END).then_some((at, end))
}

/// Where `system.core` is, if it starts at `core`.
const fn core_at(core: u64) -> (u64, u64) {
    (core, core.saturating_add(CORE_PAGES.saturating_mul(PAGE)))
}

/// Whether the two have no byte in common, each given by its beginning and its end.
const fn apart(one: (u64, u64), other: (u64, u64)) -> bool {
    one.1 <= other.0 || other.1 <= one.0
}
