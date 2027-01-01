//! A page with an engine of its own, for `cargo xtask check`'s no-panic check (TASKS item 444).
//!
//! A [`Page`] is generic over its engine, so this library's release object holds its code only if
//! something here uses it. The probe does, in the same way and for the same reason as the one of
//! `intuence-controls`, whose engine it borrows. Nothing else calls it but one test.

use core::fmt;
use core::hint::black_box;

use intuence_controls::{Direction, Event, MemoryLayer, Opaque, Refused};

use crate::{Memory, Next, Page};

type Shown<'a> = Page<'a, Opaque>;

/// Calls every entry point of a page, for the no-panic check only: `first`, one turn, and the rest
/// of what the layer has. Gives whether the page went on after `first` and after the turn.
#[doc(hidden)]
pub fn no_panic_probe<'a>(
    first: &Event,
    memory: Memory<'a, usize>,
    layer: &mut MemoryLayer<'_>,
) -> Result<[Next; 2], Refused> {
    let mut engine = Opaque;
    let new = black_box::<fn(_, _) -> _>(Shown::new);
    let mut page = new(Direction::LeftToRight, memory)?;
    let event = black_box::<fn(_, _, _) -> _>(Shown::event);
    let after_first = event(&mut page, &mut engine, first)?;
    let show = black_box::<fn(_, _, _) -> _>(Shown::show::<MemoryLayer<'_>>);
    show(&mut page, &mut engine, layer)?;
    let turn = black_box::<fn(_, _, _) -> _>(Shown::turn::<MemoryLayer<'_>>);
    let after_turn = turn(&mut page, &mut engine, layer)?;
    let run = black_box::<fn(_, _, _) -> _>(Shown::run::<MemoryLayer<'_>>);
    run(&mut page, &mut engine, layer)?;
    let question_since = black_box::<fn(_) -> _>(Shown::question_since);
    black_box(question_since(&page));
    black_box(&page as &dyn fmt::Debug);
    Ok([after_first, after_turn])
}
