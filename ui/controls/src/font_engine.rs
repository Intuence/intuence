//! The text engine with a font, behind the calls that a control knows (ADR-0024 T5).
//!
//! This is the one file that knows both sides: units and a canvas on one, and the engine's whole
//! pixels on the other. Where units become pixels is still decided in one place, the canvas's own
//! [`View`] (T8).

use core::fmt;

use intuence_font::Font;
use intuence_rendering::Rect;
use intuence_typography as typography;
use intuence_typography::{DrawingRoom, Drawn, LinePlace, PixelBox, PixelSize, Words};

use crate::canvas::{Canvas, meet};
use crate::engine::{Caret, Engine, Position, Side, Text};
use crate::look;
use crate::units::{Length, Place, View};

/// The text engine with one font, in memory that the program gives. The program makes it once, and
/// hands it to its [`Window`](crate::Window) with each call. No control ever sees the font (T2
/// (c)).
///
/// **`PLACES` is how many bytes a text can have,** up to the engine's own limit. It stands in the
/// type. So a window knows it before anything is laid out, and refuses a text that is longer.
///
/// It sets every line from left to right, so it belongs in a window with that direction. The other
/// comes with the first writing that needs it.
pub struct FontEngine<'a, const PLACES: usize> {
    layout: typography::Layout<'a>,
    pen: typography::Pen<'a>,
}

/// Its name alone: its memory holds the letters that were set last, and it counts steps.
impl<const PLACES: usize> fmt::Debug for FontEngine<'_, PLACES> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("FontEngine { .. }")
    }
}

impl<'a, const PLACES: usize> FontEngine<'a, PLACES> {
    pub fn new(
        font: Font<'a>,
        places: &'a mut typography::Room<PLACES>,
        drawing: &'a mut DrawingRoom,
    ) -> Self {
        Self {
            layout: typography::Layout::new(font, places),
            pen: typography::Pen::new(drawing),
        }
    }

    /// The steps for drawing since this was last asked, for all lines together: for measuring and
    /// for tests. A program asks once for a whole picture at most, and never prints or passes on
    /// the number for words that somebody typed.
    pub const fn steps_since(&mut self) -> u64 {
        self.pen.steps_since()
    }
}

/// **None of these calls is ever refused by the engine below.** Every text of a window has
/// [`Engine::MOST_BYTES`] at most, and the engine lays out each one that is no longer. The ways out
/// are for a fault of ours alone. They stop nothing and remove nothing, but the text would be gone
/// from the picture without a word.
impl<const PLACES: usize> Engine for FontEngine<'_, PLACES> {
    type Line = typography::Line;

    const MOST_BYTES: usize = if PLACES < typography::MAX_BYTES {
        PLACES
    } else {
        typography::MAX_BYTES
    };

    const MOST_PIXELS: u32 = PixelSize::MOST;

    fn line_height(&self, size: Length) -> Length {
        Length::parts(self.layout.line_height(size.in_parts()))
    }

    fn lay_out(
        &mut self,
        text: Text<'_>,
        from: usize,
        size: Length,
        length: Length,
        each: &mut dyn FnMut(Self::Line),
    ) {
        let (size, length) = (size.in_parts(), length.in_parts());
        let mut given = false;
        let mut noted = |line: Self::Line| {
            given = true;
            each(line);
        };
        let words = words_of(text);
        let _ = self.layout.lay_out(words, from, size, length, &mut noted);
        // A text has at least one line, whatever happens. This one is empty.
        if !given {
            each(typography::Line::default());
        }
    }

    fn starts_at(line: &Self::Line) -> usize {
        line.starts_at()
    }

    /// The left edge of `place` is where the line's first letter stands.
    fn draw(
        &mut self,
        text: Text<'_>,
        size: Length,
        line: &Self::Line,
        place: Place,
        colour: u32,
        canvas: &mut Canvas<'_, '_>,
    ) {
        let view = canvas.view();
        // A window lets no larger letters in.
        let Some(size) = pixel_size(view, size) else {
            return;
        };
        let place = view.pixels(place);
        let place = LinePlace {
            left: place.x,
            top: place.y,
            rows: place.h,
        };
        let thick = view.thickness(look::BOX_LINE);
        let mut each = |drawn: Drawn<'_>| match drawn {
            Drawn::Shades(at, shades) => canvas.shades(rect(at), shades, colour),
            Drawn::Sign(at) => canvas.fill_pixels(rect(at), colour),
            Drawn::Frame(at) => frame(canvas, rect(at), thick, colour),
        };
        let words = words_of(text);
        let _ = self
            .pen
            .draw(&mut self.layout, words, line, size, place, &mut each);
    }

    fn find(
        &mut self,
        text: Text<'_>,
        size: Length,
        lines: &[Self::Line],
        position: Position,
    ) -> Caret {
        let side = match position.side {
            Side::Before => typography::Side::Before,
            Side::After => typography::Side::After,
        };
        let (words, size) = (words_of(text), size.in_parts());
        let found = self.layout.find(words, size, lines, position.at, side);
        let found = found.unwrap_or_default();
        Caret {
            line: found.line,
            along: Length::parts(found.along),
        }
    }

    fn letter_start(&self, text: Text<'_>, at: usize) -> usize {
        typography::letter_start(words_of(text), at).unwrap_or(text.words().len())
    }

    fn before(&self, text: Text<'_>, at: usize) -> usize {
        let letter = typography::backspace(words_of(text), at).ok().flatten();
        letter.map_or(at, |letter| letter.start)
    }

    /// It has it for every text: a sign stands for each character that nobody sees, and nothing but
    /// a line feed in a field of many lines ends a line.
    fn can_treat(&self, _words: &str) -> bool {
        true
    }
}

/// The engine has no kind for the program's own words. They count as words from outside there.
fn words_of(text: Text<'_>) -> Words<'_> {
    let bytes = text.words().as_bytes();
    if text.line_feed_ends_a_line() {
        Words::in_many_lines(bytes)
    } else {
        Words::new(bytes)
    }
}

fn pixel_size(view: View, size: Length) -> Option<PixelSize> {
    let (pixels, of) = view.letters(size);
    PixelSize::new(u32::try_from(pixels).ok()?, u32::try_from(of).ok()?)
}

fn rect(at: PixelBox) -> Rect {
    Rect::new(at.left, at.top, at.width, at.height)
}

/// Draws the four sides of `outer`, each `thick` pixels wide and inside of it. What the frame holds
/// stays as it is.
fn frame(canvas: &mut Canvas<'_, '_>, outer: Rect, thick: i32, colour: u32) {
    let right = outer.x.saturating_add(outer.w).saturating_sub(thick);
    let bottom = outer.y.saturating_add(outer.h).saturating_sub(thick);
    for side in [
        Rect::new(outer.x, outer.y, outer.w, thick),
        Rect::new(outer.x, bottom, outer.w, thick),
        Rect::new(outer.x, outer.y, thick, outer.h),
        Rect::new(right, outer.y, thick, outer.h),
    ] {
        // The frame of a narrow letter can be thinner than one of its own sides.
        canvas.fill_pixels(meet(side, outer), colour);
    }
}
