//! Sizes in units, the two scales, and the one place where units become pixels (ADR-0024 T8).

use intuence_rendering::Rect;

/// How many parts of a unit a [`Length`] counts.
const PARTS: i32 = 64;
/// Parts of a unit in one pixel, times the scale in percent.
const PARTS_OF_A_PIXEL: i64 = 6_400;

/// A length: a whole number of 64ths of a unit, so that no sum depends on how a processor rounds.
/// A sum that is too large stops at the largest length.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Length(i32);

impl Length {
    pub const ZERO: Self = Self(0);

    pub const fn units(units: i16) -> Self {
        Self((units as i32).saturating_mul(PARTS))
    }

    pub const fn parts(parts: i32) -> Self {
        Self(parts)
    }

    pub const fn in_parts(self) -> i32 {
        self.0
    }

    pub const fn plus(self, other: Self) -> Self {
        Self(self.0.saturating_add(other.0))
    }

    pub const fn minus(self, other: Self) -> Self {
        Self(self.0.saturating_sub(other.0))
    }

    pub fn times(self, count: usize) -> Self {
        let count = i32::try_from(count).unwrap_or(i32::MAX);
        Self(self.0.saturating_mul(count))
    }

    /// How many times `part` fits in it.
    pub(crate) fn fits(self, part: Self) -> usize {
        let times = self.0.checked_div(part.0).unwrap_or(0);
        usize::try_from(times).unwrap_or(0)
    }

    /// One of `count` equal shares of it.
    pub(crate) fn share(self, count: usize) -> Self {
        let count = i32::try_from(count).unwrap_or(i32::MAX);
        Self(self.0.checked_div(count).unwrap_or(0))
    }
}

/// Which side of the screen a line starts on. "Start" and "end" are the control's words, and left
/// and right are the screen's: [`View`] alone knows both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    LeftToRight,
    RightToLeft,
}

/// A box, from the start and the top of the picture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Place {
    pub start: Length,
    pub top: Length,
    pub length: Length,
    pub height: Length,
}

impl Place {
    pub const fn end(self) -> Length {
        self.start.plus(self.length)
    }

    pub const fn bottom(self) -> Length {
        self.top.plus(self.height)
    }

    /// The box that is smaller by `edge` on each side.
    pub const fn inside(self, edge: Length) -> Self {
        Self {
            start: self.start.plus(edge),
            top: self.top.plus(edge),
            length: self.length.minus(edge).minus(edge),
            height: self.height.minus(edge).minus(edge),
        }
    }

    /// The box that is longer by `by` at each of its two ends, and as high as this one.
    pub(crate) const fn longer(self, by: Length) -> Self {
        Self {
            start: self.start.minus(by),
            length: self.length.plus(by).plus(by),
            ..self
        }
    }
}

/// The two scales, in whole percent: one for everything, and one for words only (T8 (b)).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scale {
    all: u16,
    words: u16,
}

impl Scale {
    /// One unit is one pixel, and words have their plain size (T8 (c)).
    pub const PLAIN: Self = Self {
        all: 100,
        words: 100,
    };

    /// `None` for a scale of everything outside 100 to 400, or of words outside 100 to 200. From
    /// 100 up, a line that is one unit thick is never thinner than a pixel.
    pub const fn new(all: u16, words: u16) -> Option<Self> {
        if all < 100 || all > 400 || words < 100 || words > 200 {
            return None;
        }
        Some(Self { all, words })
    }

    /// The size that words of `size` have at this scale of words, still in units.
    pub(crate) fn words(self, size: Length) -> Length {
        let grown = i64::from(size.0).saturating_mul(i64::from(self.words));
        Length(nearest(grown, 100))
    }

    /// The edge of a pixel that is nearest to `edge`.
    fn pixel(self, edge: Length) -> i32 {
        let grown = i64::from(edge.0).saturating_mul(i64::from(self.all));
        nearest(grown, PARTS_OF_A_PIXEL)
    }
}

/// `count / of`, to the nearest whole number. A half goes up. `of` is never 0 here.
fn nearest(count: i64, of: i64) -> i32 {
    let doubled = count.saturating_mul(2).saturating_add(of);
    let whole = doubled
        .checked_div_euclid(of.saturating_mul(2))
        .unwrap_or(0);
    let near = whole.clamp(i64::from(i32::MIN), i64::from(i32::MAX));
    i32::try_from(near).unwrap_or(0)
}

/// How units lie on the picture's pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct View {
    width: i32,
    height: i32,
    scale: Scale,
    direction: Direction,
}

impl View {
    /// A picture of `width` by `height` pixels.
    pub const fn new(width: i32, height: i32, scale: Scale, direction: Direction) -> Self {
        Self {
            width,
            height,
            scale,
            direction,
        }
    }

    pub const fn scale(&self) -> Scale {
        self.scale
    }

    /// The whole picture in units, without a part of a unit that no longer fits.
    pub fn whole(&self) -> Place {
        let units = |pixels: i32| {
            let parts = i64::from(pixels).saturating_mul(PARTS_OF_A_PIXEL);
            let parts = parts.checked_div(i64::from(self.scale.all)).unwrap_or(0);
            Length(i32::try_from(parts).unwrap_or(i32::MAX))
        };
        Place {
            start: Length::ZERO,
            top: Length::ZERO,
            length: units(self.width),
            height: units(self.height),
        }
    }

    /// The pixels of `place`. Its edges are rounded, and never its length (T8 (d)): so two boxes
    /// that touch still touch. This is the one place where a start becomes a left or a right.
    pub(crate) fn pixels(&self, place: Place) -> Rect {
        let (start, end) = (self.scale.pixel(place.start), self.scale.pixel(place.end()));
        let (top, bottom) = (
            self.scale.pixel(place.top),
            self.scale.pixel(place.bottom()),
        );
        let left = match self.direction {
            Direction::LeftToRight => start,
            Direction::RightToLeft => self.width.saturating_sub(end),
        };
        Rect::new(
            left,
            top,
            end.saturating_sub(start),
            bottom.saturating_sub(top),
        )
    }

    pub(crate) const fn every_pixel(&self) -> Rect {
        Rect::new(0, 0, self.width, self.height)
    }

    /// How tall letters of `size` are in pixels, as a fraction, so that nothing is rounded here.
    /// The scale for words is in `size` already.
    pub(crate) fn letters(&self, size: Length) -> (i64, i64) {
        let grown = i64::from(size.0).saturating_mul(i64::from(self.scale.all));
        (grown, PARTS_OF_A_PIXEL)
    }

    /// How many pixels thick a `line` is, wherever it lies. One of a whole unit has one at least
    /// ([`Scale::new`]).
    pub(crate) fn thickness(&self, line: Length) -> i32 {
        self.scale.pixel(line)
    }

    /// `length` in pixels, if it is a whole number of them. Boxes that are apart by such a length
    /// are rounded alike.
    pub(crate) fn whole_pixels(&self, length: Length) -> Option<i32> {
        let grown = i64::from(length.0).saturating_mul(i64::from(self.scale.all));
        let whole = grown.checked_rem(PARTS_OF_A_PIXEL) == Some(0);
        whole.then(|| self.scale.pixel(length))
    }
}
