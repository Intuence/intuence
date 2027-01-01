//! A layer with a kernel of its own, for `cargo xtask check`'s no-panic check (TASKS item 444).
//!
//! The layer is generic over its kernel, and [`GivenOnce`] over what it holds. So this library's
//! release object has their code only if something here uses it. The probe does, in the same way
//! and for the same reason as the one of `intuence-controls`. Nothing else calls it but one test.

use core::fmt;
use core::hint::black_box;

use intuence_controls::{Layer, Scale};
use intuence_keys::US;
use intuence_rendering::Rect;

use crate::layer::{CallFailed, KEYS, Kernel, LentLayer, LentScreen, RawKey, Read};
use crate::memory::{GivenOnce, Screen};
use crate::screen::{Form, ReportedScreen};

/// The kernel, for the no-panic check only. It takes the loan back at the first read, and the
/// compiler can't tell.
#[derive(Debug)]
struct Opaque;

impl Kernel for Opaque {
    fn wait(&mut self) -> Result<(), CallFailed> {
        black_box(Ok(()))
    }

    fn read(&mut self, keys: &mut [RawKey; KEYS]) -> Result<Read, CallFailed> {
        black_box(keys);
        black_box(Ok(Read::LoanEnded))
    }

    fn clock(&mut self) -> Result<u64, CallFailed> {
        black_box(Ok(0))
    }
}

static GIVEN: GivenOnce<[u32; 4]> = GivenOnce::new([0; 4]);

type Shown<'m> = LentLayer<'m, Opaque>;

/// Uses each call of a layer until its events end. Gives how many there were.
fn program(layer: &mut Shown<'_>) -> usize {
    let mut events = 0_usize;
    loop {
        let next = black_box::<fn(_) -> _>(<Shown<'_> as Layer>::next);
        if next(layer).is_none() {
            return events;
        }
        events = events.saturating_add(1);
        let picture = black_box::<fn(_) -> _>(<Shown<'_> as Layer>::picture);
        black_box(picture(layer).is_some());
        let show = black_box::<fn(_, _)>(<Shown<'_> as Layer>::show);
        show(layer, black_box(Rect::new(0, 0, 1, 1)));
        let more = black_box::<fn(_) -> _>(<Shown<'_> as Layer>::more);
        black_box(more(layer));
        let now = black_box::<fn(_) -> _>(<Shown<'_> as Layer>::now);
        black_box(now(layer));
    }
}

/// Calls every entry point of this library, for the no-panic check only. Gives how many events
/// there were, and `None` if the screen or the picture was refused or a call failed.
#[doc(hidden)]
pub fn no_panic_probe(
    reported: &ReportedScreen,
    memory: &'static mut [u32],
    picture: &mut [u32],
) -> Option<usize> {
    let of = black_box::<fn(_) -> _>(Form::of);
    let form = of(reported)?;
    black_box((form.width(), form.height(), form.bytes(), form.words()));
    let take = black_box::<fn(_) -> _>(GivenOnce::take);
    black_box(take(&GIVEN));
    black_box(&GIVEN as &dyn fmt::Debug);

    let in_memory = black_box::<fn(_) -> _>(Screen::in_memory);
    let mut screen = in_memory(memory);
    let show = black_box::<fn(_, _, _, _)>(Screen::show);
    show(
        &mut screen,
        &form,
        picture,
        black_box(Rect::new(0, 0, 1, 1)),
    );

    let new = black_box::<fn(_, _, _, _, _, _) -> _>(LentScreen::new);
    let lent = new(Opaque, screen, form, Scale::PLAIN, &US, picture)?;
    black_box(&lent as &dyn fmt::Debug);
    let run = black_box::<fn(_, fn(&mut Shown<'_>) -> usize) -> _>(LentScreen::run);
    run(lent, program).ok()
}
