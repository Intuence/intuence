//! Colours, sizes and spacing, all in one place.
//!
//! **Each is a first choice that nobody has tried with people.** The words' colour has a contrast
//! of 17.2 to 1 on the ground, and the quiet line one of 5.1 to 1. `INTERACTION.md` §5 asks for 4.5
//! for words. Words are dark on a light ground, because the renderer mixes a letter's shades in the
//! screen's own numbers: light words on a dark ground come out thinner than they should.

use crate::units::Length;

/// Behind everything.
pub const GROUND: u32 = 0xFFFF_FFFF;
/// Words, the cursor, and the line around the control that has the keyboard.
pub const INK: u32 = 0xFF1B_1B1B;
/// The line around a field that does not have the keyboard.
pub const QUIET_LINE: u32 = 0xFF6E_6E6E;

/// The size of ordinary words.
pub const TEXT: Length = Length::units(16);
/// The size of a heading.
pub const HEADING: Length = Length::units(28);

/// The space around the controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Space {
    /// Between the picture's edge and the controls. The box of a label reaches into it
    /// ([`LABEL_ROOM`]).
    pub margin: Length,
    /// Between one control and the next.
    pub gap: Length,
}

/// The space in most pictures.
pub const SPACE: Space = Space {
    margin: Length::units(24),
    gap: Length::units(8),
};
/// Half of it, for a low picture, where the lines of a field need the room more.
pub const LITTLE_SPACE: Space = Space {
    margin: Length::units(12),
    gap: Length::units(4),
};
/// A picture that is lower than this counts as low.
pub const LOW: Length = Length::units(480);

/// The space for a picture of this height.
pub fn space(height: Length) -> Space {
    if height < LOW { LITTLE_SPACE } else { SPACE }
}

/// How thick the line around a field is without the keyboard, and with it. The keyboard is so shown
/// by more than a colour (ADR-0024 T7).
pub const LINE: Length = Length::units(1);
pub const KEYBOARD_LINE: Length = Length::units(3);
/// Between a field's outer edge and its words. It holds the thicker line too, so no word moves when
/// the keyboard comes. What is left beside that line is for letters that reach past their place.
pub const PADDING: Length = Length::units(8);
/// By how much a label's box is longer than its words, at each end. It is for such letters as well.
pub const LABEL_ROOM: Length = Length::units(8);
/// How thick the cursor is. It is steady (T7).
pub const CURSOR: Length = Length::units(2);
/// How thick the line is around the empty box that stands for a letter which can't be drawn.
pub const BOX_LINE: Length = Length::units(1);
