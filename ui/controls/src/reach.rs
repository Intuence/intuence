//! How much room the words of a control have (ADR-0024 T8 and T10). Drawing and laying out both ask
//! here, so they can't disagree.
//!
//! **A letter can reach a little past its own place.** In many fonts an f or a j does, and so does
//! an accent on a narrow letter. But nothing that is drawn leaves a control's box. So the box in
//! which letters are drawn is longer than the one in which lines are laid out, at both ends. It is
//! also the one that is cleared, that moves, and that the layer is told of. Otherwise the end of a
//! letter would stay behind.

use crate::look;
use crate::units::{Length, Place};

#[derive(Clone, Copy)]
pub(crate) struct Reach {
    /// Lines are laid out in here, and begin at its start.
    pub(crate) words: Place,
    /// Letters are cut at its two ends. It is as high as the box for the words.
    pub(crate) letters: Place,
}

impl Reach {
    /// For a field whose box is `place`. Letters end just within the thicker of its two lines.
    pub(crate) const fn of_a_field(place: Place) -> Self {
        let words = place.inside(look::PADDING);
        let room = look::PADDING.minus(look::KEYBOARD_LINE);
        Self {
            words,
            letters: words.longer(room),
        }
    }

    /// For a label whose box is `place`.
    pub(crate) const fn of_a_label(place: Place) -> Self {
        Self {
            words: place.longer(Length::ZERO.minus(look::LABEL_ROOM)),
            letters: place,
        }
    }
}
