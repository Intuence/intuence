//! What a control draws on: the program's own picture, in units, cut to the control's box
//! (ADR-0024 T10).

use core::fmt;

use intuence_rendering::{Rect, Surface};

use crate::units::{Length, Place, View};

/// The program's own memory for one picture, `width` by `height` pixels without a gap.
pub struct Picture<'p> {
    pixels: &'p mut [u32],
    width: i32,
    height: i32,
}

impl<'p> Picture<'p> {
    /// `None` if a side isn't positive or the memory is too small.
    pub fn new(pixels: &'p mut [u32], width: i32, height: i32) -> Option<Self> {
        Surface::new(pixels, width, height, width)?;
        Some(Self {
            pixels,
            width,
            height,
        })
    }

    pub const fn width(&self) -> i32 {
        self.width
    }

    pub const fn height(&self) -> i32 {
        self.height
    }

    fn fill(&mut self, rect: Rect, colour: u32) {
        if let Some(mut surface) = Surface::new(self.pixels, self.width, self.height, self.width) {
            surface.fill_rect(rect, colour);
        }
    }

    /// Draws `colour` through `shades`, one byte for each pixel of `rect`, row by row, as far as
    /// they are in `cut`. The renderer cuts at the whole picture alone, so it gets one row after
    /// the other, each already cut.
    fn shades(&mut self, rect: Rect, cut: Rect, shades: &[u8], colour: u32) {
        let Some(mut surface) = Surface::new(self.pixels, self.width, self.height, self.width)
        else {
            return;
        };
        let part = meet(rect, cut);
        let length = usize::try_from(part.w).unwrap_or(0);
        for y in part.y..part.y.saturating_add(part.h) {
            let (column, row) = (part.x.saturating_sub(rect.x), y.saturating_sub(rect.y));
            let row = pixel_index(rect.w, column, row)
                .and_then(|first| shades.get(first..first.saturating_add(length)));
            if let Some(row) = row {
                surface.blend_shades(row, part.w, 1, part.x, y, colour);
            }
        }
    }

    /// Copies the pixels of `rect` in the row `from` to the row `to`, above it or below it.
    fn copy_row(&mut self, rect: Rect, from: i32, to: i32) {
        let (Some(from), Some(to), Ok(length)) = (
            pixel_index(self.width, rect.x, from),
            pixel_index(self.width, rect.x, to),
            usize::try_from(rect.w),
        ) else {
            return;
        };
        let Some((above, below)) = self.pixels.split_at_mut_checked(from.max(to)) else {
            return;
        };
        let (to, from) = if to < from {
            (
                above.get_mut(to..to.saturating_add(length)),
                below.get(..length),
            )
        } else {
            (
                below.get_mut(..length),
                above.get(from..from.saturating_add(length)),
            )
        };
        let (Some(to), Some(from)) = (to, from) else {
            return;
        };
        for (to, from) in to.iter_mut().zip(from) {
            *to = *from;
        }
    }
}

/// Its name alone: the picture shows what was typed.
impl fmt::Debug for Picture<'_> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Picture { .. }")
    }
}

/// Where the pixel in column `x` of row `y` stands in a picture's memory.
pub(crate) fn pixel_index(width: i32, x: i32, y: i32) -> Option<usize> {
    let row = usize::try_from(y).ok()?;
    let width = usize::try_from(width).ok()?;
    row.checked_mul(width)?
        .checked_add(usize::try_from(x).ok()?)
}

/// The pixels that both have.
pub(crate) fn meet(one: Rect, other: Rect) -> Rect {
    let left = one.x.max(other.x);
    let top = one.y.max(other.y);
    let right = one
        .x
        .saturating_add(one.w)
        .min(other.x.saturating_add(other.w));
    let bottom = one
        .y
        .saturating_add(one.h)
        .min(other.y.saturating_add(other.h));
    Rect::new(
        left,
        top,
        right.saturating_sub(left).max(0),
        bottom.saturating_sub(top).max(0),
    )
}

/// A part of the picture. Nothing that is drawn on it leaves that part.
pub struct Canvas<'c, 'p> {
    picture: &'c mut Picture<'p>,
    view: View,
    cut: Rect,
}

/// Its name alone: whoever draws one letter can cut it to that letter's box (ADR-0024, its
/// threats).
impl fmt::Debug for Canvas<'_, '_> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Canvas { .. }")
    }
}

impl<'c, 'p> Canvas<'c, 'p> {
    /// The part of `picture` that `place` covers.
    pub fn new(picture: &'c mut Picture<'p>, view: View, place: Place) -> Self {
        let whole = Rect::new(0, 0, picture.width, picture.height);
        Self {
            cut: meet(view.pixels(place), whole),
            picture,
            view,
        }
    }

    /// The part of this one that `place` covers.
    pub fn cut_to(&mut self, place: Place) -> Canvas<'_, 'p> {
        Canvas {
            cut: meet(self.view.pixels(place), self.cut),
            picture: self.picture,
            view: self.view,
        }
    }

    /// Fills `place`, as far as it is on the canvas.
    pub fn fill(&mut self, place: Place, colour: u32) {
        self.fill_pixels(self.view.pixels(place), colour);
    }

    /// The same for what is in pixels already.
    pub(crate) fn fill_pixels(&mut self, rect: Rect, colour: u32) {
        self.picture.fill(meet(rect, self.cut), colour);
    }

    /// Draws `colour` through `shades`, one byte for each pixel of `rect`, row by row, as far as
    /// `rect` is on the canvas.
    pub(crate) fn shades(&mut self, rect: Rect, shades: &[u8], colour: u32) {
        self.picture.shades(rect, self.cut, shades, colour);
    }

    /// How units lie on its pixels.
    pub(crate) const fn view(&self) -> View {
        self.view
    }

    /// Moves what is in `place` up by `by`, and leaves the strip below it as it was. `false`, and
    /// nothing done, if `by` isn't a whole number of pixels: the rows would then be rounded
    /// differently, and have to be drawn anew.
    pub(crate) fn move_up(&mut self, place: Place, by: Length) -> bool {
        let Some(by) = self.view.whole_pixels(by) else {
            return false;
        };
        let rect = meet(self.view.pixels(place), self.cut);
        let last = rect.y.saturating_add(rect.h).saturating_sub(by);
        for to in rect.y..last {
            self.picture.copy_row(rect, to.saturating_add(by), to);
        }
        true
    }

    /// The same downwards: the strip above it stays as it was. The lowest row goes first, since
    /// what moves can lie over the place that it goes to.
    pub(crate) fn move_down(&mut self, place: Place, by: Length) -> bool {
        let Some(by) = self.view.whole_pixels(by) else {
            return false;
        };
        let rect = meet(self.view.pixels(place), self.cut);
        let first = rect.y.saturating_add(by);
        for to in (first..rect.y.saturating_add(rect.h)).rev() {
            self.picture.copy_row(rect, to.saturating_sub(by), to);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::{Canvas, Picture, Rect};
    use crate::{Direction, Length, Place, Scale, View, look};

    fn place(start: i16, top: i16, length: i16, height: i16) -> Place {
        let [start, top, length, height] = [start, top, length, height].map(Length::units);
        Place {
            start,
            top,
            length,
            height,
        }
    }

    /// A picture of 8 by 8 pixels, each with its own number.
    fn numbered() -> Vec<u32> {
        (0..64).collect()
    }

    const VIEW: View = View::new(8, 8, Scale::PLAIN, Direction::LeftToRight);

    #[test]
    fn a_canvas_is_cut_to_its_place() {
        let everything = place(-100, -100, 200, 200);
        let filled =
            |pixels: &[u32]| -> Vec<usize> { (0..64).filter(|at| pixels[*at] == 99).collect() };
        let mut pixels = numbered();
        let mut picture = Picture::new(&mut pixels, 8, 8).unwrap();
        Canvas::new(&mut picture, VIEW, place(2, 1, 3, 2)).fill(everything, 99);
        assert_eq!(filled(&pixels), [10, 11, 12, 18, 19, 20]);

        // A smaller part of it, and one that asks for more than there is.
        let mut pixels = numbered();
        let mut picture = Picture::new(&mut pixels, 8, 8).unwrap();
        let mut canvas = Canvas::new(&mut picture, VIEW, place(2, 1, 3, 2));
        canvas.cut_to(place(4, 0, 4, 2)).fill(everything, 99);
        assert_eq!(filled(&pixels), [12]);
    }

    /// Shades reach no pixel outside the canvas. This picture of shades is larger than the canvas
    /// on all four sides, and lies over the whole picture's edge.
    #[test]
    fn shades_are_cut_to_the_canvas() {
        let mut pixels = vec![look::GROUND; 64];
        let mut picture = Picture::new(&mut pixels, 8, 8).unwrap();
        let mut canvas = Canvas::new(&mut picture, VIEW, place(1, 2, 3, 2));
        // Nine columns by eight rows, from one to the left of the picture. One shade is 0.
        let mut shades = [255; 72];
        shades[3 * 9 + 3] = 0;
        canvas.shades(Rect::new(-1, 0, 9, 8), &shades, 0xFF00_0000);
        let dark: Vec<usize> = (0..64).filter(|at| pixels[*at] == 0xFF00_0000).collect();
        // The columns 1 to 3 of the rows 2 and 3, without the one in column 2 of row 3.
        assert_eq!(dark, [17, 18, 19, 25, 27]);
        let changed = pixels.iter().filter(|pixel| **pixel != look::GROUND);
        assert_eq!(changed.count(), 5);
    }

    #[test]
    fn moving_up_stays_inside_its_place() {
        let mut pixels = numbered();
        let mut picture = Picture::new(&mut pixels, 8, 8).unwrap();
        let mut canvas = Canvas::new(&mut picture, VIEW, place(0, 0, 8, 8));
        assert!(canvas.move_up(place(1, 2, 2, 4), Length::units(3)));
        assert!(!canvas.move_up(place(0, 0, 8, 8), Length::parts(65)));
        let mut expected = numbered();
        expected[17] = 41;
        expected[18] = 42;
        assert_eq!(pixels, expected);
    }

    /// The two strips lie over each other, so the order of the rows counts.
    #[test]
    fn moving_down_stays_inside_its_place() {
        let mut pixels = numbered();
        let mut picture = Picture::new(&mut pixels, 8, 8).unwrap();
        let mut canvas = Canvas::new(&mut picture, VIEW, place(0, 0, 8, 8));
        assert!(canvas.move_down(place(1, 2, 2, 4), Length::units(1)));
        assert!(!canvas.move_down(place(0, 0, 8, 8), Length::parts(65)));
        let mut expected = numbered();
        for (to, from) in [(25, 17), (33, 25), (41, 33)] {
            expected[to] = from;
            expected[to + 1] = from + 1;
        }
        assert_eq!(pixels, expected);
    }

    #[test]
    fn a_picture_needs_room_for_its_pixels() {
        let mut pixels = numbered();
        assert!(Picture::new(&mut pixels, 8, 8).is_some());
        assert!(Picture::new(&mut pixels, 8, 9).is_none());
        assert!(Picture::new(&mut pixels, 0, 8).is_none());
        assert!(Picture::new(&mut pixels, 8, -1).is_none());
    }
}
