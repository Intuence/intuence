//! What this process's calls have cost so far, on all its threads. It's for the fuzz target
//! `text_engine` alone (`tests/fuzz`): it asks no clock, and holds each call to what T9 allows. The
//! engine as it ships has no such file.

use core::sync::atomic::{AtomicUsize, Ordering};

static CHARACTERS: AtomicUsize = AtomicUsize::new(0);
static LOOK_UPS: AtomicUsize = AtomicUsize::new(0);

pub(crate) fn one_character() {
    CHARACTERS.fetch_add(1, Ordering::Relaxed);
}

pub(crate) fn one_look_up() {
    LOOK_UPS.fetch_add(1, Ordering::Relaxed);
}

/// How many characters the calls have read. One that is read twice counts twice.
#[must_use]
pub fn characters_read() -> usize {
    CHARACTERS.load(Ordering::Relaxed)
}

/// How often the calls have looked a character up in the table for letters or the one for lines.
/// The list of hidden characters isn't counted: it is asked once for each character that is read.
#[must_use]
pub fn look_ups() -> usize {
    LOOK_UPS.load(Ordering::Relaxed)
}
