//! Draws one line that is laid out: each letter as a small picture of shades (ADR-0024 T4 step 9
//! and T9). It knows pixels, and no control, no canvas and no colour.
//!
//! - **All drawings of a letter go into one picture.** What lies over each other counts once, and
//!   two that only touch show no seam.
//! - **A letter is handed out whole, or it is a box.** If it holds a sign, it is one sign instead,
//!   so that a hidden character never looks like one that the font lacks.
//! - **What drawing may cost is fixed:** 50,000 steps for a letter, and [`LINE_STEPS`] for a line.
//!   Past the line's, every letter that is left in it is a box, a cheap one too. So a line looks
//!   the same each time that it is drawn.
//! - **The baseline is a whole pixel,** and it is rounded up, so that nothing is cut above a letter
//!   that stays within the font's own line. What the rounding leaves, and the font's gap between
//!   two lines, are below.
//! - **Sideways a drawing stands at the nearest quarter of a pixel (A).** Its place is worked out
//!   from the line's start in the font's units and rounded once, so no rounding adds up.

use core::fmt;

use intuence_font::{Extent, Font, Glyph, MAX_POINTS, Outline, Piece as Stroke, Spot};
use intuence_outline::{Crossing, Filler, PIXEL, Point, Scale};

use crate::words::Words;

use super::row::{Mark, SetLetter};
use super::{Layout, Line, NotLaidOut};

/// The steps for reading and filling one letter (T9).
const LETTER_STEPS: u32 = 50_000;

/// The steps for all letters of one line (T9). It has to be at least twice what the most costly
/// line of the release's font takes.
const LINE_STEPS: u32 = 2_000_000;

/// The largest picture of one letter, in pixels.
const WIDEST: u16 = 192;
const TALLEST: u16 = 128;
const SHADES: usize = WIDEST as usize * TALLEST as usize;

/// Places for the filler (T9).
const CROSSINGS: usize = 10_000;

/// A drawing's place is a whole number of these parts of a pixel.
const PARTS: i64 = 4;
/// How many of the filler's steps one of them is.
const STEPS_OF_A_PART: i64 = PIXEL as i64 / PARTS;

/// How tall letters are drawn: the font's size in pixels, as a fraction, so that nothing is rounded
/// before a letter's place is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PixelSize {
    pixels: u32,
    of: u32,
}

impl PixelSize {
    /// The largest one, in pixels.
    pub const MOST: u32 = 64;

    /// `pixels / of` pixels. `None` if that is nothing or more than [`PixelSize::MOST`], or if `of`
    /// is more than 65,536.
    #[must_use]
    pub const fn new(pixels: u32, of: u32) -> Option<Self> {
        if of > 1 << 16 || pixels == 0 || pixels > Self::MOST.saturating_mul(of) {
            return None;
        }
        Some(Self { pixels, of })
    }
}

/// Where a line lies in the picture, in whole pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinePlace {
    /// Where its first letter stands. Letters go to the right from here.
    pub left: i32,
    pub top: i32,
    /// How many rows it has: as many as the line is high, or more. Nothing above or below them is
    /// handed out. So in a line without a row a letter shows nothing, and only there: it is a sign
    /// or a frame with a height of 0.
    pub rows: i32,
}

/// Pixels that belong together: a letter's picture, a sign or a frame.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct PixelBox {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
}

/// Its name alone: how wide a letter is, and where it stands, can tell which one it is.
impl fmt::Debug for PixelBox {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("PixelBox { .. }")
    }
}

/// What there is to put into the picture.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Drawn<'s> {
    /// A letter: one byte for each pixel, row by row, from 0 for nothing to 255 for all of it.
    Shades(PixelBox, &'s [u8]),
    /// A filled block, for what nobody would see (T3 (d)).
    Sign(PixelBox),
    /// An empty frame, for what can't be drawn. How thick its line is, whoever draws it decides.
    Frame(PixelBox),
}

/// Its name alone: it is a letter.
impl fmt::Debug for Drawn<'_> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Drawn { .. }")
    }
}

/// The program's memory for drawing one letter. Whoever makes one gets it empty, which is all
/// zeros, so a static that holds it takes no room in the program's file.
pub struct DrawingRoom {
    points: [Spot; MAX_POINTS],
    crossings: [Crossing; CROSSINGS],
    shades: [u8; SHADES],
}

const _: () = assert!(size_of::<DrawingRoom>() == 264_576);

impl DrawingRoom {
    pub const EMPTY: Self = Self {
        points: [Spot::EMPTY; MAX_POINTS],
        crossings: [Crossing::EMPTY; CROSSINGS],
        shades: [0; SHADES],
    };

    /// All of it, whatever was used. A count of what was used could be wrong.
    fn empty(&mut self) {
        self.points.fill(Spot::EMPTY);
        self.crossings.fill(Crossing::EMPTY);
        self.shades.fill(0);
    }
}

/// Its name alone: while a line is drawn, one of its letters is in there.
impl fmt::Debug for DrawingRoom {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("DrawingRoom { .. }")
    }
}

/// Draws lines, in memory that the program gave.
///
/// After each call that draws a line, the drawing memory is empty: no point, no crossing and no
/// shade of any letter is left in it. This says nothing of the stack.
pub struct Pen<'a> {
    room: &'a mut DrawingRoom,
    steps: u64,
}

/// Its name alone. It counts steps, and they can tell what was drawn.
impl fmt::Debug for Pen<'_> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Pen { .. }")
    }
}

impl<'a> Pen<'a> {
    #[must_use]
    pub const fn new(room: &'a mut DrawingRoom) -> Self {
        Self { room, steps: 0 }
    }

    /// The steps since this was last asked, for all lines together: for measuring and for tests. A
    /// program asks once for a whole picture at most, and never prints or passes on the number for
    /// words that somebody typed. Whoever knows it for one letter can tell which one it was.
    pub const fn steps_since(&mut self) -> u64 {
        core::mem::replace(&mut self.steps, 0)
    }

    /// Draws `line`, one of the lines of `words`, and hands over each letter in order. `layout` is
    /// the one that laid it out.
    ///
    /// Spaces have nothing to draw. Every other letter hands over something, whatever the font says
    /// and whatever the steps are.
    pub fn draw(
        &mut self,
        layout: &mut Layout<'_>,
        words: Words<'_>,
        line: &Line,
        size: PixelSize,
        place: LinePlace,
        each: &mut dyn FnMut(Drawn<'_>),
    ) -> Result<(), NotLaidOut> {
        let done = self.draw_letters(layout, words, line, size, place, each);
        // On every way out, whatever the answer is.
        self.room.empty();
        done
    }

    fn draw_letters(
        &mut self,
        layout: &mut Layout<'_>,
        words: Words<'_>,
        line: &Line,
        size: PixelSize,
        place: LinePlace,
        each: &mut dyn FnMut(Drawn<'_>),
    ) -> Result<(), NotLaidOut> {
        let words = crate::within_limit(words).map_err(|_| NotLaidOut::TooLong)?;
        let font = layout.0.face;
        let grid = Grid::new(&font, size, place);
        let (letters, _) = layout.0.set_again(words, line, line.shown_bytes())?;
        let mut left = LINE_STEPS;
        let mut along = 0_i64;
        for letter in letters {
            draw_letter(self.room, &font, &grid, &letter, along, &mut left, each);
            along = along.saturating_add(letter.advance());
        }
        let taken = LINE_STEPS.saturating_sub(left);
        self.steps = self.steps.saturating_add(u64::from(taken));
        Ok(())
    }
}

/// Hands over one letter, which stands `along` from the line's start, and takes its steps from
/// `left`.
fn draw_letter(
    room: &mut DrawingRoom,
    font: &Font<'_>,
    grid: &Grid,
    letter: &SetLetter<'_, '_>,
    along: i64,
    left: &mut u32,
    each: &mut dyn FnMut(Drawn<'_>),
) {
    // How wide the letter's sign is, if it has one.
    let sign = letter.places().find_map(|(place, _)| {
        let is_sign = Mark::of(place) == Some(Mark::Sign);
        is_sign.then_some(i64::from(place.width))
    });
    if drawings(letter, along, grid).next().is_some() {
        let budget = LETTER_STEPS.min(*left);
        let mut steps = budget;
        let filled = fill(room, font, grid, letter, along, &mut steps);
        // Whoever runs out of steps leaves the counter at 0. So a letter that did takes all that it
        // had, and if that was the line's rest, nothing is left for the next one either.
        *left = left.saturating_sub(budget.saturating_sub(steps));
        let Some((place, shades)) = filled else {
            each(match sign {
                Some(width) => Drawn::Sign(grid.mark(along, width, 1)),
                None => Drawn::Frame(grid.mark(along, letter.width(), LEAST_FRAME)),
            });
            return;
        };
        each(Drawn::Shades(place, shades));
    }
    for (place, along) in standing(letter, along) {
        let width = i64::from(place.width);
        match Mark::of(place) {
            Some(Mark::Sign) => each(Drawn::Sign(grid.mark(along, width, 1))),
            Some(Mark::Box) => each(Drawn::Frame(grid.mark(along, width, LEAST_FRAME))),
            Some(Mark::Nothing) | None => {}
        }
    }
}

/// A frame that is narrower than this has no pixel inside.
const LEAST_FRAME: i64 = 3;

/// What there is to draw of a letter, each with how far its place is from the line's start.
fn standing<'r>(
    letter: &SetLetter<'_, 'r>,
    along: i64,
) -> impl Iterator<Item = (&'r intuence_font::Placed, i64)> {
    letter
        .places()
        .scan(along, |next, (place, drawn)| {
            let along = *next;
            *next = next.saturating_add(i64::from(place.advance));
            Some(drawn.then_some((place, along)))
        })
        .flatten()
}

/// One of the font's drawings, and where its own zero point goes: in quarters of a pixel, to the
/// right of the line's start and above the baseline.
struct Stand {
    glyph: Glyph,
    along: i64,
    up: i64,
}

/// The font's drawings in a letter. Only an accent is ever moved away from its place in the line.
fn drawings(letter: &SetLetter<'_, '_>, along: i64, grid: &Grid) -> impl Iterator<Item = Stand> {
    standing(letter, along)
        .filter(|(place, _)| Mark::of(place).is_none())
        .map(move |(place, along)| Stand {
            glyph: place.glyph,
            along: grid.parts(along.saturating_add(i64::from(place.x))),
            up: grid.parts(i64::from(place.y)),
        })
}

/// Reads the drawings of a letter and fills them into one picture. `None` if that can't be done,
/// and then nothing of what lies in `room` may be handed out: it can still be the letter before.
fn fill<'r>(
    room: &'r mut DrawingRoom,
    font: &Font<'_>,
    grid: &Grid,
    letter: &SetLetter<'_, '_>,
    along: i64,
    steps: &mut u32,
) -> Option<(PixelBox, &'r [u8])> {
    let DrawingRoom {
        points,
        crossings,
        shades,
    } = room;
    // Places in the letter's picture count from the pixel in which the letter starts. So they are
    // small numbers, however long the line is.
    let start = grid.parts(along).div_euclid(PARTS);
    let mut stands = drawings(letter, along, grid);
    let first = stands.next()?;
    let (inside, whole) = if stands.next().is_none() {
        // One drawing is read once.
        let outline = font.outline(first.glyph, points, steps).ok()?;
        let zero = zero_of(&first, start)?;
        let inside = grid.rows(corners(outline.extent()?, grid.scale(zero)?)?)?;
        let mut filler = inside.filler(crossings, steps)?;
        add(&outline, grid.scale(inside.on_mask(zero)?)?, &mut filler);
        (inside, filler.finish(shades).ok()?)
    } else {
        // There is room for one drawing's points alone. So each is read for its box, and again to
        // be filled.
        let before = *steps;
        let mut both: Option<Corners> = None;
        for stand in drawings(letter, along, grid) {
            let outline = font.outline(stand.glyph, points, steps).ok()?;
            let zero = zero_of(&stand, start)?;
            let one = corners(outline.extent()?, grid.scale(zero)?)?;
            both = Some(both.map_or(one, |both| both.with(one)));
        }
        let inside = grid.rows(both?)?;
        // Reading again costs what reading did. That is set aside before the filler gets the rest.
        let mut again = before.saturating_sub(*steps);
        *steps = steps.saturating_sub(again);
        let mut filler = inside.filler(crossings, steps)?;
        for stand in drawings(letter, along, grid) {
            // This can't fail after a first reading that went well: it reads the same bytes, with
            // just the steps that they took. The way out is for a fault of ours alone, and no test
            // reaches it.
            let outline = font.outline(stand.glyph, points, &mut again).ok()?;
            let zero = inside.on_mask(zero_of(&stand, start)?)?;
            add(&outline, grid.scale(zero)?, &mut filler);
        }
        (inside, filler.finish(shades).ok()?)
    };
    // A letter that leaves no shade at all is a box too.
    let shades = shades.get(..inside.pixels()).filter(|_| whole)?;
    Some((grid.in_the_picture(&inside, start), shades))
}

/// Where a drawing's zero point is, in the filler's steps, from the pixel `start` on the baseline.
/// Downwards is more.
fn zero_of(stand: &Stand, start: i64) -> Option<Point> {
    let along = stand.along.checked_sub(start.checked_mul(PARTS)?)?;
    let steps = |parts: i64| i32::try_from(parts.checked_mul(STEPS_OF_A_PART)?).ok();
    Some(Point {
        x: steps(along)?,
        y: steps(stand.up.checked_neg()?)?,
    })
}

/// A drawing's box in the filler's steps: its upper left and its lower right corner. The filler
/// rounds the drawing's points in the same way, so none of them is outside.
#[derive(Clone, Copy)]
struct Corners {
    least: Point,
    most: Point,
}

fn corners(extent: Extent, scale: Scale) -> Option<Corners> {
    // In an outline `y` grows upwards.
    let least = scale.point(extent.least.x, extent.most.y);
    let most = scale.point(extent.most.x, extent.least.y);
    // A place that is too far away comes out as the largest number.
    let near = |point: Point| point.x != i32::MAX && point.y != i32::MAX;
    (near(least) && near(most)).then_some(Corners { least, most })
}

impl Corners {
    fn with(self, other: Self) -> Self {
        Self {
            least: Point {
                x: self.least.x.min(other.least.x),
                y: self.least.y.min(other.least.y),
            },
            most: Point {
                x: self.most.x.max(other.most.x),
                y: self.most.y.max(other.most.y),
            },
        }
    }
}

/// The pixels of one letter's picture: from the pixel in which the letter starts, and from the
/// baseline. It never has a side of 0, nor one that is too long.
struct Inside {
    left: i32,
    top: i32,
    width: u16,
    height: u16,
}

impl Inside {
    fn filler<'r, 's>(
        &self,
        crossings: &'r mut [Crossing],
        steps: &'s mut u32,
    ) -> Option<Filler<'r, 's>> {
        Filler::new(self.width, self.height, crossings, steps).ok()
    }

    /// A place, counted from this picture's corner.
    fn on_mask(&self, zero: Point) -> Option<Point> {
        Some(Point {
            x: zero.x.checked_sub(self.left.checked_mul(PIXEL)?)?,
            y: zero.y.checked_sub(self.top.checked_mul(PIXEL)?)?,
        })
    }

    fn pixels(&self) -> usize {
        usize::from(self.width).saturating_mul(self.height.into())
    }
}

/// Hands an outline to the filler. What stops it, [`Filler::finish`] tells.
fn add(outline: &Outline<'_>, scale: Scale, filler: &mut Filler<'_, '_>) {
    let at = |point: intuence_font::Point| scale.point(point.x, point.y);
    outline.pieces(|stroke| {
        let _ = match stroke {
            Stroke::Line(from, to) => filler.line(at(from), at(to)),
            Stroke::Curve(from, control, to) => filler.curve(at(from), at(control), at(to)),
        };
    });
}

/// From the font's units to the pixels of one line.
struct Grid {
    /// `pixels / of` pixels are one of the font's units. `pixels` is at most 2 to the power of 22,
    /// and `of` at most 2 to the power of 30.
    pixels: i64,
    of: i64,
    place: LinePlace,
    /// How many rows of the line are above the baseline.
    above: i32,
    /// How tall a sign and a frame are, and the gap on each side of them, in pixels (A).
    tall: i32,
    gap: i64,
}

impl Grid {
    fn new(font: &Font<'_>, size: PixelSize, place: LinePlace) -> Self {
        let measures = font.measures();
        let pixels = i64::from(size.pixels);
        let of = i64::from(size.of).saturating_mul(i64::from(measures.units));
        let em = i64::from(measures.units);
        let mut grid = Self {
            pixels,
            of,
            place,
            above: 0,
            tall: 0,
            gap: 0,
        };
        // The reader doesn't check the sign.
        let above = i64::from(measures.above.max(0)).saturating_mul(pixels);
        let above = above.saturating_add(of.saturating_sub(1));
        grid.above = to_i32(above.checked_div(of).unwrap_or(0));
        // Seven tenths and a sixteenth of the letters' size.
        let tall = nearest(
            em.saturating_mul(pixels).saturating_mul(7),
            of.saturating_mul(10),
        );
        grid.tall = to_i32(tall).max(1);
        grid.gap = nearest(em.saturating_mul(pixels), of.saturating_mul(16)).max(1);
        grid
    }

    /// A length in quarters of a pixel, to the nearest.
    fn parts(&self, length: i64) -> i64 {
        nearest(
            length.saturating_mul(self.pixels).saturating_mul(PARTS),
            self.of,
        )
    }

    /// An outline counts 64ths of the font's unit, and the filler 256ths of a pixel.
    fn scale(&self, zero: Point) -> Option<Scale> {
        const MORE: i64 = PIXEL as i64 / intuence_font::UNIT as i64;
        let steps = u32::try_from(self.pixels.checked_mul(MORE)?).ok()?;
        Scale::new(steps, u32::try_from(self.of).ok()?, zero)
    }

    /// The whole pixels of a letter's box, as far as they are in the line's rows. `None` if none
    /// is, or if there are too many for one picture.
    fn rows(&self, both: Corners) -> Option<Inside> {
        let up = |steps: i32| Some(steps.checked_add(PIXEL - 1)?.div_euclid(PIXEL));
        let left = both.least.x.div_euclid(PIXEL);
        let right = up(both.most.x)?;
        let first = self.above.checked_neg()?;
        let top = both.least.y.div_euclid(PIXEL).max(first);
        let bottom = up(both.most.y)?.min(first.checked_add(self.place.rows)?);
        let side = |from: i32, to: i32, most: u16| {
            let side = u16::try_from(to.checked_sub(from)?).ok()?;
            (1..=most).contains(&side).then_some(side)
        };
        Some(Inside {
            left,
            top,
            width: side(left, right, WIDEST)?,
            height: side(top, bottom, TALLEST)?,
        })
    }

    fn in_the_picture(&self, inside: &Inside, start: i64) -> PixelBox {
        let left = start
            .saturating_add(i64::from(inside.left))
            .saturating_add(i64::from(self.place.left));
        PixelBox {
            left: to_i32(left),
            top: self
                .place
                .top
                .saturating_add(self.above)
                .saturating_add(inside.top),
            width: inside.width.into(),
            height: inside.height.into(),
        }
    }

    /// A sign or a frame in the place of a letter that starts at `along` and is `width` wide. Its
    /// two edges are rounded, and never its width, so two that touch keep both of their gaps. If
    /// fewer than `least` pixels are left between the gaps, the gaps go, and one pixel always
    /// stays.
    fn mark(&self, along: i64, width: i64, least: i64) -> PixelBox {
        let edge = |along: i64| nearest(along.saturating_mul(self.pixels), self.of);
        let (from, to) = (edge(along), edge(along.saturating_add(width)));
        let (inner_from, inner_to) = (from.saturating_add(self.gap), to.saturating_sub(self.gap));
        let (from, to) = if inner_to.saturating_sub(inner_from) >= least {
            (inner_from, inner_to)
        } else {
            (from, to.max(from.saturating_add(1)))
        };
        // It stands on the baseline, inside the line's rows.
        let last = self.place.top.saturating_add(self.place.rows);
        let bottom = self.place.top.saturating_add(self.above.max(1)).min(last);
        let top = bottom.saturating_sub(self.tall).max(self.place.top);
        PixelBox {
            left: to_i32(from.saturating_add(i64::from(self.place.left))),
            top,
            width: to_i32(to.saturating_sub(from)),
            height: bottom.saturating_sub(top).max(0),
        }
    }
}

/// `value / by` to the nearest whole number, and to the higher one of two that are as near. `by` is
/// 1 or more.
fn nearest(value: i64, by: i64) -> i64 {
    let twice = value.saturating_mul(2).saturating_add(by);
    twice.checked_div_euclid(by.saturating_mul(2)).unwrap_or(0)
}

/// Past the largest number a place is far outside every picture, wherever it is.
fn to_i32(value: i64) -> i32 {
    i32::try_from(value).unwrap_or(if value < 0 { i32::MIN } else { i32::MAX })
}

#[cfg(test)]
mod tests;
