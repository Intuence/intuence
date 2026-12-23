//! A control as a node of the tree (ADR-0024 T6): what the picture, a test and later a screen
//! reader all read. And the list of what changed, told once a turn.

use core::fmt;

use crate::engine::Position;
use crate::units::Place;

/// What a control is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Role {
    Window,
    Label,
    TextField,
}

/// What holds for a control.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct States(u8);

impl States {
    pub const NONE: Self = Self(0);
    pub const CAN_HAVE_THE_KEYBOARD: Self = Self(1 << 0);
    pub const HAS_THE_KEYBOARD: Self = Self(1 << 1);
    pub const MANY_LINES: Self = Self(1 << 2);
    /// Its new words are for somebody who can't see them, too (T6 (d)).
    pub const SAY_CHANGES_ALOUD: Self = Self(1 << 3);

    pub const fn and(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub const fn has(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}

/// What a control offers to do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Actions(u8);

impl Actions {
    pub const NONE: Self = Self(0);
    pub const TAKE_THE_KEYBOARD: Self = Self(1 << 0);
    /// In this version only up to the end of the text.
    pub const REPLACE_WORDS: Self = Self(1 << 1);

    pub const fn and(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub const fn has(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}

/// Something to do, asked of a control by a test or, later, by a screen reader. A control refuses
/// what its node does not offer.
#[derive(Clone, Copy)]
#[non_exhaustive]
pub enum Action<'w> {
    /// No control of this version offers it.
    Press,
    TakeTheKeyboard,
    /// Puts `words` where the words between the two positions are.
    ReplaceWords {
        from: Position,
        to: Position,
        words: &'w str,
    },
    /// No control of this version offers it.
    Select {
        from: Position,
        to: Position,
    },
    /// No control of this version offers it: the line with the cursor is always in view.
    BringIntoView,
}

/// Which action it is, and none of its words.
impl fmt::Debug for Action<'_> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str(match self {
            Self::Press => "Press",
            Self::TakeTheKeyboard => "TakeTheKeyboard",
            Self::ReplaceWords { .. } => "ReplaceWords",
            Self::Select { .. } => "Select",
            Self::BringIntoView => "BringIntoView",
        })
    }
}

/// A field's words and its cursor.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Value<'t> {
    pub words: &'t str,
    /// What is selected. Both are the cursor's position, since nothing can be selected yet.
    pub selection: (Position, Position),
}

/// Its name alone.
impl fmt::Debug for Value<'_> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Value { .. }")
    }
}

/// One control, as others see it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Node<'t> {
    /// Its own for as long as the program runs, and never used again.
    pub number: u64,
    pub role: Role,
    /// Never empty. For a control that a label names, it is that label's words.
    pub name: &'t str,
    /// The label that names it.
    pub named_by: Option<u64>,
    pub help: Option<&'t str>,
    pub value: Option<Value<'t>>,
    pub states: States,
    pub actions: Actions,
    pub place: Place,
}

/// What changed about a control that stays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Part {
    Name,
    Place,
}

/// One change in the tree. It names controls by their numbers and holds no words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Change {
    Added(u64),
    Removed(u64),
    Changed(u64, Part),
    /// The control that has the keyboard now, if any.
    KeyboardMoved(Option<u64>),
    /// At the byte `at` of a field's words, `went` bytes went and `came` bytes came.
    Words {
        number: u64,
        at: usize,
        went: usize,
        came: usize,
    },
}

/// How many changes one turn's list holds.
const MOST_CHANGES: usize = 16;

/// What changed in one turn. Turns are numbered from 1. Whoever sees a number that isn't the next
/// one reads the whole tree again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Turn {
    pub number: u64,
    changes: [Option<Change>; MOST_CHANGES],
}

impl Turn {
    pub fn changes(&self) -> impl Iterator<Item = Change> + '_ {
        self.changes.iter().flatten().copied()
    }
}

/// The changes since the last turn that was told.
#[derive(Debug)]
pub(crate) struct Changes {
    /// The number of the last turn that was told.
    told: u64,
    list: [Option<Change>; MOST_CHANGES],
    /// More changed than the list holds.
    missed: bool,
}

impl Changes {
    pub(crate) const fn new() -> Self {
        Self {
            told: 0,
            list: [None; MOST_CHANGES],
            missed: false,
        }
    }

    pub(crate) fn add(&mut self, change: Change) {
        match self.list.iter_mut().find(|room| room.is_none()) {
            Some(room) => *room = Some(change),
            None => self.missed = true,
        }
    }

    /// The turn's list, once. If it could not hold everything, a number is left out, so that every
    /// reader notices.
    pub(crate) fn tell(&mut self) -> Option<Turn> {
        self.list.first()?.as_ref()?;
        let step = if self.missed { 2 } else { 1 };
        self.told = self.told.saturating_add(step);
        self.missed = false;
        Some(Turn {
            number: self.told,
            changes: core::mem::replace(&mut self.list, [None; MOST_CHANGES]),
        })
    }
}
