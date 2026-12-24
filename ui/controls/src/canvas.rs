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

    /// Copies the pixels of `rect` in the row `from` to the row `to` above it.
    fn copy_up(&mut self, rect: Rect, from: i32, to: i32) {
        let (Some(from), Some(to), Ok(length)) = (
            pixel_index(self.width, rect.x, from),
            pixel_index(self.width, rect.x, to),
            usize::try_from(rect.w),
        ) else {
            return;
        };
        let Some((above, below)) = self.pixels.split_at_mut_checked(from) else {
            return;
        };
        let (Some(to), Some(from)) = (
            above.get_mut(to..to.saturating_add(length)),
            below.get(..length),
        ) else {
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
        let rect = meet(self.view.pixels(place), self.cut);
        self.picture.fill(rect, colour);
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
            self.picture.copy_up(rect, to.saturating_add(by), to);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::{Canvas, Picture};
    use crate::{Direction, Length, Place, Scale, View};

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

    #[test]
    fn a_picture_needs_room_for_its_pixels() {
        let mut pixels = numbered();
        assert!(Picture::new(&mut pixels, 8, 8).is_some());
        assert!(Picture::new(&mut pixels, 8, 9).is_none());
        assert!(Picture::new(&mut pixels, 0, 8).is_none());
        assert!(Picture::new(&mut pixels, 8, -1).is_none());
    }
}
