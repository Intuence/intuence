//! A window with an engine of its own, for `cargo xtask check`'s no-panic check (TASKS item 445).
//!
//! A [`Window`] is generic over its engine, and a library compiled alone holds no code of a generic
//! type until something uses it. The check reads the library's release object, so without this
//! module it would pass over most of the controls' code and say nothing. Two things bring the whole
//! of it into the object:
//! - **The engine's answers go through [`black_box`].** The compiler can't work them out, so the code
//!   after each answer stays: for words that the engine treats, and for words that it doesn't.
//! - **Each entry point is called through a pointer that goes through it too.** So each stands in the
//!   object whole and under its own name, with every [`Refused`] that it can give.
//!
//! The check asks for these names as well. So a change that drops one of the calls fails, and does
//! not pass unseen. Nothing else calls this module but one test.

use core::fmt;
use core::hint::black_box;

use crate::canvas::Canvas;
use crate::engine::{Caret, Engine, Position, Text};
use crate::events::Event;
use crate::field::FieldMemory;
use crate::layer::MemoryLayer;
use crate::node::Action;
use crate::units::{Direction, Length, Place};
use crate::window::{FieldKind, LabelKind, Refused, Window};

/// The engine. A line of it is the byte that it starts at.
struct Opaque;

impl Engine for Opaque {
    type Line = usize;
    const MOST_BYTES: usize = 65_536;

    fn line_height(&self, size: Length) -> Length {
        black_box(size)
    }

    fn lay_out(
        &mut self,
        text: Text<'_>,
        from: usize,
        size: Length,
        length: Length,
        each: &mut dyn FnMut(usize),
    ) {
        black_box((text, size, length));
        each(black_box(from));
        while black_box(false) {
            each(black_box(from));
        }
    }

    fn starts_at(line: &usize) -> usize {
        black_box(*line)
    }

    fn draw(
        &mut self,
        text: Text<'_>,
        size: Length,
        line: &usize,
        place: Place,
        colour: u32,
        canvas: &mut Canvas<'_, '_>,
    ) {
        black_box((text, size, line));
        canvas.fill(black_box(place), black_box(colour));
    }

    fn find(&mut self, text: Text<'_>, size: Length, lines: &[usize], position: Position) -> Caret {
        black_box((text, size, lines, position));
        black_box(Caret::default())
    }

    fn letter_start(&self, text: Text<'_>, at: usize) -> usize {
        black_box(text);
        black_box(at)
    }

    fn before(&self, text: Text<'_>, at: usize) -> usize {
        black_box(text);
        black_box(at)
    }

    fn can_treat(&self, words: &str) -> bool {
        black_box(words);
        black_box(true)
    }
}

type Shown<'a> = Window<'a, Opaque, 16>;

/// Calls every entry point of a window, for the no-panic check only. Gives how many of the calls
/// were not refused, and one more for each node of the tree.
#[doc(hidden)]
pub fn no_panic_probe<'a>(
    events: &[Event],
    memory: FieldMemory<'a, usize>,
    lines: &'a mut [usize],
    layer: &mut MemoryLayer<'_>,
) -> Result<usize, Refused> {
    let words = crate::own!("Probe");
    let mut engine = Opaque;
    let mut done = 0_usize;
    black_box(&memory as &dyn fmt::Debug);

    let new = black_box::<fn(_, _, _) -> _>(Shown::new);
    let mut window = new(words, Direction::LeftToRight, lines);
    let add_label = black_box::<fn(_, _, _) -> _>(Shown::add_label);
    let label = add_label(&mut window, words, LabelKind::Text)?;
    let add_status = black_box::<fn(_, _) -> _>(Shown::add_status);
    let rank = add_status(&mut window, &[words])?;
    let add_field = black_box::<fn(_, _, _, _, _) -> _>(Shown::add_field);
    let field = add_field(
        &mut window,
        FieldKind::ManyLines,
        label,
        Some(words),
        memory,
    )?;
    let status = black_box::<fn(_, _, _, _) -> _>(Shown::status);
    done = done.saturating_add(usize::from(status(&mut window, rank, 0, true).is_ok()));

    for event in events {
        let give = black_box::<fn(_, _, _) -> _>(Shown::event);
        done = done.saturating_add(usize::from(give(&mut window, &mut engine, event).is_ok()));
    }
    // In the tree the window is 1, the label 2 and the field 3.
    let act = black_box::<fn(_, _, _, _) -> _>(Shown::act);
    let acted = act(&mut window, &mut engine, 3, Action::TakeTheKeyboard);
    done = done.saturating_add(usize::from(acted.is_ok()));
    let show = black_box::<fn(_, _, _)>(Shown::show);
    show(&mut window, &mut engine, layer);

    let lines_above = black_box::<fn(_, _) -> _>(Shown::lines_above);
    done = done.saturating_add(usize::from(lines_above(&window, field).is_ok()));
    let root = black_box::<fn(_) -> _>(Shown::root);
    black_box(root(&window));
    let children = black_box::<fn(_) -> _>(Shown::children);
    for node in children(&window) {
        black_box(node);
        done = done.saturating_add(1);
    }
    black_box(&window as &dyn fmt::Debug);
    let changes = black_box::<fn(_) -> _>(Shown::changes);
    black_box(changes(&mut window));
    Ok(done)
}
