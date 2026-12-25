//! Fills an outline in shades of grey (CLAUDE.md §50 and §51; ADR-0024 T4 step 9 and T9). It knows
//! lines, curves and pixels, and no font. It works in whole numbers with one written way of
//! rounding, so the same outline gives the same pixels on every computer.
//!
//! **The method.** A pixel is [`PIXEL`] steps wide and high. Curves are cut into straight lines
//! that stay within 1/64 pixel of the curve. Each row of pixels is crossed by 16 lines at fixed
//! heights. On each, the places where the outline crosses are worked out exactly, rounded to the
//! nearest step and sorted. Between them, what is inside is what the outline goes around: a place
//! is inside if the crossings to its left, counted down as +1 and up as −1, do not add up to 0.
//! That is the rule that TrueType outlines are made for, and shapes that overlap count once. The
//! covered widths of the 16 lines, added up, are the pixel's shade.
//!
//! **How far a shade can be from the true one,** in shades of 255:
//! - *The 16 lines: at most 8 for each edge that passes the pixel.* The covered width is taken at the
//!   middle of each sixteenth of the pixel's height, in place of its mean there. That is wrong by at
//!   most half of what the width changes inside that sixteenth. One edge changes it by no more than
//!   the pixel's whole width over the whole height, so by all sixteenths together it adds at most
//!   1/16 · 1/2.
//! - *Rounding: at most 1/2 for each edge,* since a crossing moves by at most half a step, *and 1/2*
//!   for the sum.
//! - *Curves: at most 4 for each pixel's width that a curve runs through the pixel,* since its cuts
//!   are within 1/64 pixel of it.
//!
//! **It trusts nobody.** Any lines, in any order and at any place, any size of mask and any count
//! of steps give a mask or a [`Stop`]. No arithmetic can overflow, nothing here can panic, and
//! there is no `unsafe`. The caller gives all memory but 2 KiB.
//!
//! No source was read for this method. It follows from the definition of a winding number and the
//! arithmetic above (TASKS item 442).
#![cfg_attr(not(test), no_std)]
#![cfg_attr(
    not(test),
    deny(
        clippy::panic,
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects,
        clippy::unreachable,
        clippy::todo,
        clippy::unimplemented,
        clippy::cast_possible_truncation
    )
)]
#![forbid(unsafe_code)]

/// For a type that tells what is drawn, which may be a letter that somebody typed: by its shape, by
/// where it crosses a line, or by a length of it. So it prints its name and nothing that it holds
/// (ADR-0024's table of threats). In this crate's own tests such a type prints everything, since a
/// failure there has to say what was wrong. `tests/printed.rs` sees it as a program does.
macro_rules! prints_its_name_alone {
    ($name:ident $(<$($life:lifetime),+>)?) => {
        #[cfg(not(test))]
        impl core::fmt::Debug for $name $(<$($life),+>)? {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str(stringify!($name))
            }
        }
    };
}

#[cfg(kani)]
mod proofs;
mod scale;
#[cfg(test)]
mod tests;

use core::mem::take;
use core::ops::RangeInclusive;

pub use scale::Scale;

/// How many steps a pixel is wide and high.
pub const PIXEL: i32 = 256;
/// The lines that cross each row of pixels.
const LINES: u16 = 16;
/// How far apart they are, and how far the first is below the row's upper edge, in steps.
const GAP: i32 = 1 << GAP_BITS;
const GAP_BITS: u32 = 4;
const FIRST: i32 = GAP / 2;

/// The largest width and height of a mask, in pixels.
pub const MAX_SIDE: u16 = 1_024;
/// The most straight lines in one drawing, after its curves are cut. They take no memory, since only
/// their crossings are kept. The limit bounds the work, beside the count of steps.
pub const MAX_LINES: u32 = 65_536;
/// Where a point may be: up to 32,768 pixels to each side.
const REACH: RangeInclusive<i32> = -(1 << 23)..=1 << 23;
/// A curve is cut into at most 2⁷ parts.
const MAX_HALVINGS: u32 = 7;
/// How far a cut may be from its curve, in steps, before its ends are rounded. With the rounding,
/// which adds less than 1, it stays below 4 steps: 1/64 pixel.
const MAX_BEND: i64 = 3;

/// Why an outline is not filled. The caller draws a box in its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// The mask has no pixels, a side longer than [`MAX_SIDE`], or fewer bytes than pixels.
    Mask,
    /// The caller's room is full.
    NoRoom,
    /// More straight lines than [`MAX_LINES`].
    TooManyLines,
    /// A point is more than 32,768 pixels away.
    TooFar,
    /// A curve is so large that 128 lines cannot follow it closely.
    TooCurved,
    /// The lines do not close.
    NotClosed,
    /// The steps it was given are used up.
    TooMuchWork,
}

/// A place in a drawing, in steps from the mask's upper left corner. `y` grows downwards.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

prints_its_name_alone!(Point);

/// Room for one place where the outline crosses one of the lines. See [`room`].
#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
pub struct Crossing {
    x: i32,
    /// Where the next crossing of the same line is, or 0 after the last.
    next: u32,
    /// The outline goes down here.
    down: bool,
}

prints_its_name_alone!(Crossing);

/// The caller's memory for 10,000 crossings is 120,000 bytes (ADR-0024 T9).
const _: () = assert!(size_of::<Crossing>() == 12);

impl Crossing {
    /// Room for a crossing, with nothing in it yet. Each of its fields is 0, so a static that holds
    /// only these takes no room in the program's file.
    pub const EMPTY: Self = Self {
        x: 0,
        next: 0,
        down: false,
    };
}

/// How much room a mask of `height` pixels takes before the first crossing. Each time that the
/// outline crosses one of the 16 lines in a row of pixels takes one place more: a letter that is
/// 16 pixels high and crossed 6 times on each line takes 256 and 1,536.
pub const fn room(height: u16) -> usize {
    (height as usize).saturating_mul(LINES as usize)
}

/// Fills one outline.
#[cfg_attr(test, derive(Debug))]
pub struct Filler<'r, 's> {
    /// First one place for each line, from the top down, whose `next` leads to the line's first
    /// crossing. Then the crossings, as they came. Those of one line are in order from the left.
    room: &'r mut [Crossing],
    used: usize,
    width: u16,
    height: u16,
    /// Straight lines so far.
    lines: u32,
    /// Why this drawing has stopped, if it has.
    stopped: Option<Stop>,
    steps: &'s mut u32,
}

prints_its_name_alone!(Filler<'_, '_>);

impl<'r, 's> Filler<'r, 's> {
    /// Begins a drawing for a mask of `width` by `height` pixels.
    ///
    /// `steps` is a counter that can go through many calls. This one takes one for each of the 16
    /// lines in a row, each straight line, each crossing it makes or looks at, and each pixel.
    pub fn new(
        width: u16,
        height: u16,
        room: &'r mut [Crossing],
        steps: &'s mut u32,
    ) -> Result<Self, Stop> {
        if !(1..=MAX_SIDE).contains(&width) || !(1..=MAX_SIDE).contains(&height) {
            return Err(Stop::Mask);
        }
        let used = self::room(height);
        pay(steps, used)?;
        room.get_mut(..used)
            .ok_or(Stop::NoRoom)?
            .fill(Crossing::default());
        Ok(Self {
            room,
            used,
            width,
            height,
            lines: 0,
            stopped: None,
            steps,
        })
    }

    /// Adds a straight line of the outline. A [`Stop`] ends the drawing: every later call gives the
    /// same one back, so a caller that goes on gets no drawing that lacks a part.
    pub fn line(&mut self, from: Point, to: Point) -> Result<(), Stop> {
        self.unless_stopped(|filler| filler.straight(from, to))
    }

    /// Adds a quadratic curve of the outline, cut into straight lines. A [`Stop`] ends the drawing,
    /// as one of [`Filler::line`] does.
    pub fn curve(&mut self, from: Point, control: Point, to: Point) -> Result<(), Stop> {
        self.unless_stopped(|filler| filler.cut(from, control, to))
    }

    fn unless_stopped(
        &mut self,
        add: impl FnOnce(&mut Self) -> Result<(), Stop>,
    ) -> Result<(), Stop> {
        let done = match self.stopped {
            Some(stop) => Err(stop),
            None => add(self),
        };
        self.stopped = done.err();
        done
    }

    fn straight(&mut self, from: Point, to: Point) -> Result<(), Stop> {
        self.lines = self
            .lines
            .checked_add(1)
            .filter(|&lines| lines <= MAX_LINES)
            .ok_or(Stop::TooManyLines)?;
        pay(self.steps, 1)?;
        near(from)?;
        near(to)?;
        // Always worked out from the upper end, so that a line gives the same places whichever way
        // it runs.
        let (upper, lower, down) = if from.y <= to.y {
            (from, to, true)
        } else {
            (to, from, false)
        };
        // A line that begins at one of the heights crosses it, and one that ends there does not.
        // So where two lines of the outline meet, just one of them crosses.
        let last = i32::from(self.height).saturating_mul(LINES.into());
        let start = first_below(upper.y).max(0);
        let end = first_below(lower.y).min(last);
        let width = i32::from(self.width).saturating_mul(PIXEL);
        for index in start..end {
            let y = index.saturating_mul(GAP).saturating_add(FIRST);
            let x = crossing(upper, lower, y).ok_or(Stop::TooFar)?;
            // Left of the mask counts as its left edge, and right of it as its right one.
            self.cross(index, x.max(0).min(width), down)?;
        }
        Ok(())
    }

    fn cut(&mut self, from: Point, control: Point, to: Point) -> Result<(), Stop> {
        near(from)?;
        near(control)?;
        near(to)?;
        // Cut into n equal parts, a quadratic curve is nowhere further from its cuts than a
        // quarter of |from − 2·control + to| / n². Adding the two directions gives no less than
        // that length.
        let bend = |from: i32, control: i32, to: i32| {
            i64::from(from)
                .saturating_sub(i64::from(control).saturating_mul(2))
                .saturating_add(to.into())
                .saturating_abs()
        };
        let bend = bend(from.x, control.x, to.x).saturating_add(bend(from.y, control.y, to.y));
        let halvings = (0..=MAX_HALVINGS)
            .find(|&halvings| {
                // 4 · MAX_BEND · n², with n² = 4^halvings.
                let most = MAX_BEND.checked_shl(halvings.saturating_mul(2).saturating_add(2));
                most.is_some_and(|most| bend <= most)
            })
            .ok_or(Stop::TooCurved)?;
        let parts = 1_i64.checked_shl(halvings).ok_or(Stop::TooCurved)?;
        let mut before = from;
        for index in 1..parts {
            let along = |from: i32, control: i32, to: i32| {
                on_curve(index, parts, from.into(), control.into(), to.into()).ok_or(Stop::TooFar)
            };
            let next = Point {
                x: along(from.x, control.x, to.x)?,
                y: along(from.y, control.y, to.y)?,
            };
            self.straight(before, next)?;
            before = next;
        }
        self.straight(before, to)
    }

    /// Puts a crossing in its place among those of its line. It looks at them from the left, so the
    /// cost of a line grows by the square of its crossings. The font alone decides how many there
    /// are, within one letter, and each one looked at is paid for.
    fn cross(&mut self, line: i32, x: i32, down: bool) -> Result<(), Stop> {
        let mut before = usize::try_from(line).map_err(|_| Stop::NoRoom)?;
        let next = loop {
            pay(self.steps, 1)?;
            let next = self.room.get(before).ok_or(Stop::NoRoom)?.next;
            if next == 0 {
                break next;
            }
            let at = usize::try_from(next).map_err(|_| Stop::NoRoom)?;
            if self.room.get(at).ok_or(Stop::NoRoom)?.x >= x {
                break next;
            }
            before = at;
        };
        let new = u32::try_from(self.used).map_err(|_| Stop::NoRoom)?;
        *self.room.get_mut(self.used).ok_or(Stop::NoRoom)? = Crossing { x, next, down };
        self.room.get_mut(before).ok_or(Stop::NoRoom)?.next = new;
        self.used = self.used.saturating_add(1);
        Ok(())
    }

    /// Writes the drawing's shades into `mask`, one byte for each pixel, row by row, from 0 for
    /// nothing to 255 for all of it. Says whether any pixel has a shade. If none has, though a
    /// letter was asked for, the caller draws a box, so that no letter is left out silently.
    ///
    /// If the drawing has stopped, this gives the first [`Stop`] back. Whenever it gives one, the
    /// mask's bytes are 0, unless the mask is too small. Before this call nobody writes to the mask,
    /// so after a stop in [`Filler::line`] or [`Filler::curve`] it still has what was in it.
    pub fn finish(self, mask: &mut [u8]) -> Result<bool, Stop> {
        let size = usize::from(self.width).saturating_mul(self.height.into());
        let mask = mask.get_mut(..size).ok_or(Stop::Mask)?;
        mask.fill(0);
        if let Some(stop) = self.stopped {
            return Err(stop);
        }
        pay(self.steps, size)?;
        let done = shades(self.room, self.width, self.height, mask);
        if done.is_err() {
            mask.fill(0);
        }
        done
    }
}

/// Takes `count` from `steps`. If there are not so many left, none are, so that every later call
/// with the same counter refuses at once.
fn pay(steps: &mut u32, count: usize) -> Result<(), Stop> {
    let left = u32::try_from(count)
        .ok()
        .and_then(|count| steps.checked_sub(count));
    *steps = left.unwrap_or(0);
    left.map(|_| ()).ok_or(Stop::TooMuchWork)
}

fn near(point: Point) -> Result<(), Stop> {
    if REACH.contains(&point.x) && REACH.contains(&point.y) {
        Ok(())
    } else {
        Err(Stop::TooFar)
    }
}

/// The number of the first of the lines that is at `y` or below it. Line n is at 16·n + 8.
const fn first_below(y: i32) -> i32 {
    const UP: i32 = GAP - FIRST - 1;
    y.saturating_add(UP) >> GAP_BITS
}

/// Where the line from `upper` to `lower` is at the height `y`, to the nearest step, and to the
/// right one of two that are as near. `lower` is below `upper`.
fn crossing(upper: Point, lower: Point, y: i32) -> Option<i32> {
    let across = i64::from(lower.x).checked_sub(upper.x.into())?;
    let height = i64::from(lower.y).checked_sub(upper.y.into())?;
    let down = i64::from(y).checked_sub(upper.y.into())?;
    let way = nearest(across.checked_mul(down)?, height)?;
    i32::try_from(way.checked_add(upper.x.into())?).ok()
}

/// `value / by` to the nearest whole number, and to the higher one of two that are as near. This is
/// the one way in which this crate rounds a quotient. `by` is 1 or more.
fn nearest(value: i64, by: i64) -> Option<i64> {
    let twice = value.checked_mul(2)?.checked_add(by)?;
    twice.checked_div_euclid(by.checked_mul(2)?)
}

/// One coordinate of the point that is `index` of `parts` along a quadratic curve.
fn on_curve(index: i64, parts: i64, from: i64, control: i64, to: i64) -> Option<i32> {
    let rest = parts.checked_sub(index)?;
    let first = rest.checked_mul(rest)?.checked_mul(from)?;
    let second = rest
        .checked_mul(index)?
        .checked_mul(2)?
        .checked_mul(control)?;
    let third = index.checked_mul(index)?.checked_mul(to)?;
    let sum = first.checked_add(second)?.checked_add(third)?;
    i32::try_from(nearest(sum, parts.checked_mul(parts)?)?).ok()
}

/// The shades of a drawing whose crossings are all in `room`.
fn shades(room: &[Crossing], width: u16, height: u16, mut mask: &mut [u8]) -> Result<bool, Stop> {
    let mut covers = [0_u16; MAX_SIDE as usize];
    let covers = covers.get_mut(..usize::from(width)).ok_or(Stop::Mask)?;
    let mut lines = room.iter();
    let mut any = false;
    for _ in 0..height {
        covers.fill(0);
        for start in lines.by_ref().take(LINES.into()) {
            cover(room, start, covers)?;
        }
        let (row, below) = take(&mut mask)
            .split_at_mut_checked(width.into())
            .ok_or(Stop::Mask)?;
        for (pixel, &cover) in row.iter_mut().zip(covers.iter()) {
            *pixel = shade(cover);
            any |= *pixel != 0;
        }
        mask = below;
    }
    Ok(any)
}

/// Adds what lies inside the outline on one line to the row's covers.
fn cover(room: &[Crossing], start: &Crossing, covers: &mut [u16]) -> Result<(), Stop> {
    let mut winding: i32 = 0;
    let mut from = 0;
    let mut next = start.next;
    // Each crossing leads to one that was put in before or after it, but never to itself, and each
    // is on one line only, so this ends.
    while next != 0 {
        let at = usize::try_from(next).map_err(|_| Stop::NoRoom)?;
        let crossing = room.get(at).ok_or(Stop::NoRoom)?;
        let outside = winding == 0;
        winding = winding.saturating_add(if crossing.down { 1 } else { -1 });
        if outside {
            from = crossing.x;
        } else if winding == 0 {
            span(covers, from, crossing.x);
        }
        next = crossing.next;
    }
    if winding == 0 {
        Ok(())
    } else {
        Err(Stop::NotClosed)
    }
}

/// Adds the steps from `from` to `to` to the pixels they lie in, as far as there are pixels.
fn span(covers: &mut [u16], from: i32, to: i32) {
    let index = |x: i32| usize::try_from(x / PIXEL).unwrap_or(0);
    let mut left = (from / PIXEL).saturating_mul(PIXEL);
    let pixels = covers
        .iter_mut()
        .take(index(to).saturating_add(1))
        .skip(index(from));
    for cover in pixels {
        let right = left.saturating_add(PIXEL);
        let covered = to.min(right).saturating_sub(from.max(left));
        *cover = cover.saturating_add(u16::try_from(covered).unwrap_or(0));
        left = right;
    }
}

/// The shade for a cover of 0 to 4,096 steps: 16 lines of 256. It is the nearest of 0 to 255.
fn shade(cover: u16) -> u8 {
    const ALL: u32 = LINES as u32 * PIXEL.unsigned_abs();
    let shade = u32::from(cover).saturating_mul(255).saturating_add(ALL / 2) / ALL;
    u8::try_from(shade).unwrap_or(u8::MAX)
}
