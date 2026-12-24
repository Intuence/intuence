//! From an outline's own units to steps of a pixel.

use crate::{Point, nearest};

/// A place that [`crate::Filler`] refuses.
const TOO_FAR: Point = Point {
    x: i32::MAX,
    y: i32::MAX,
};

/// Makes an outline as large as it is drawn, and puts it in its place on the mask.
#[derive(Clone, Copy)]
#[cfg_attr(test, derive(Debug))]
pub struct Scale {
    steps: i64,
    units: i64,
    zero: Point,
}

// Whoever makes a mask just as large as a letter puts `zero` where that letter begins.
prints_its_name_alone!(Scale);

impl Scale {
    /// `units` of the outline become `steps` of a pixel, and the outline's own zero point goes to
    /// `zero`. `None` if `units` is 0.
    pub fn new(steps: u32, units: u32, zero: Point) -> Option<Self> {
        (units != 0).then_some(Self {
            steps: steps.into(),
            units: units.into(),
            zero,
        })
    }

    /// Where a place in the outline goes, to the nearest step. In an outline `y` grows upwards, and
    /// on a mask downwards.
    ///
    /// For a place that 32 bits cannot hold this gives one that [`crate::Filler`] refuses. So the
    /// filler's first stop is the only thing that a caller has to look at.
    ///
    /// The place it gives then is [`i32::MAX`] in both directions. So whoever works out a mask's
    /// size or an outline's box from these places uses checked sums.
    pub fn point(self, x: i32, y: i32) -> Point {
        let scaled = |value: i32| {
            nearest(i64::from(value).checked_mul(self.steps)?, self.units)
                .and_then(|value| i32::try_from(value).ok())
        };
        let x = scaled(x).and_then(|x| self.zero.x.checked_add(x));
        let y = scaled(y).and_then(|y| self.zero.y.checked_sub(y));
        x.zip(y).map_or(TOO_FAR, |(x, y)| Point { x, y })
    }
}
