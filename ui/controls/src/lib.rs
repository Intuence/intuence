//! The first controls of Intuence UI and the thin layer under them (CLAUDE.md §50; ADR-0024 T5 to
//! T10): a label, a label for the status, and a text field of many lines.
//!
//! - **A control is a node first, and a picture second** (T6). Its name, its state and what can be
//!   done with it stand in one tree. The picture, a test and later a screen reader read the same.
//! - **A key and an action run the same code.** Typing, Enter, Backspace and the action "replace
//!   words" all end in one function of the field.
//! - **A control knows two things about the world:** a [`Canvas`] cut to its own box, and
//!   [`Event`]s in order (T10). Where both come from is the [`Layer`]'s affair. [`MemoryLayer`] is
//!   the one for tests: it draws into memory and shows nothing.
//! - **A control knows the text engine by its calls alone** ([`Engine`], T5). It adds up no letter
//!   widths, and says "start" and "end" where others say left and right. The engine with a font is
//!   [`FontEngine`], which the program makes. The tests have two false ones beside it.
//!
//! **What a person typed can't be printed for debugging** (ADR-0024, its threats), and what was
//! removed from a field is wiped from its memory at once.
//!
//! **Not here yet, by name:** the button, Tab between controls, moving, selecting, a pointer, a
//! field of one line, and groups (Alpha 3); a field for a secret (T6 (e)); and labels for words
//! from outside, which wait for their careful treatment (T3 (d)). A label takes only [`Own`] words.
//!
//! A plain library: no SDK interface, no `alloc`, no `unsafe`, no global state, and nothing here
//! depends on the kernel. Its memory comes from the program.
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

mod canvas;
mod engine;
mod events;
mod field;
mod font_engine;
mod layer;
pub mod look;
mod node;
mod own;
mod probe;
mod reach;
#[cfg(test)]
mod tests;
mod units;
mod window;

pub use canvas::{Canvas, Picture};
pub use engine::{Caret, Engine, Position, Side, Text};
pub use events::{Event, Typing, What};
pub use field::FieldMemory;
pub use font_engine::FontEngine;
pub use layer::{Input, Layer, MemoryLayer};
pub use node::{Action, Actions, Change, Node, Part, Role, States, Turn, Value};
pub use own::{Own, Written};
pub use probe::{Opaque, font_engine_probe, no_panic_probe};
pub use units::{Direction, Length, Place, Scale, View};
pub use window::{Answer, FieldKind, Handle, LabelKind, Refused, Window};
