//! J9 by the typing program's test twin, whose strip of small squares tells of each key event (TASKS items
//! 258, 425 and 444).
//!
//! With words on the page the first Esc asks, and the second ends the program only if it was pressed at least
//! 300 ms after the question was drawn. The published program can't show that a second Esc arrived: one that
//! never came looks like one that rightly did nothing. The twin can, since it counts the events and gives the
//! kernel's own time of the last one, beside the time of the question's picture.
//!
//! **This file only judges.** How the strip is read from a picture comes with the twin itself.

use std::time::Duration;

use crate::Result;
use crate::report::Outcome;
use crate::typed_start::TOO_EARLY;

/// Esc's number on the keyboard page of the USB HID Usage Tables.
pub(crate) const ESC: u8 = 0x29;
/// How long the question must have stood, in the kernel's microseconds, before an Esc ends the program.
pub(crate) const COUNTS_FROM: i32 = 300_000;
/// How often two Esc are pressed if they show nothing, before the row is "not run".
const TRIES: usize = 3;

/// What a key event was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// The key went down.
    Pressed,
    /// It went up.
    Released,
    /// It was still down, and counts once more.
    Held,
}

/// What the strip said at one moment, as far as J9 and J22 (c) need it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Strip {
    /// How many key events have arrived. After 65,535 comes 0.
    pub count: u16,
    /// The last event's key, by its number on the same page.
    pub key: u8,
    /// What the last event was.
    pub event: Event,
    /// Which of the eight modifier keys were down after it: bit n for the key 0xE0 + n (ADR-0022, I3).
    pub down: u8,
    /// Whether keys were lost before it.
    pub lost: bool,
    /// When it happened: the low 32 bits of the kernel's microseconds.
    pub at: u32,
    /// The time that the program noted for the picture with the question, in the same way. `None` if no
    /// question stands.
    pub asked: Option<u32>,
}

/// What two Esc right after each other showed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shown {
    /// The second one came too early to count, and the program went on.
    WentOn,
    /// The program did what it must not.
    Wrong(String),
    /// Nothing about the second one's time, as on a slow machine. The two are pressed again.
    Nothing(String),
    /// This isn't what was to be shown, so another try is of no use.
    NotRun(String),
}

/// The microseconds from the question's picture to the event. Below 0 the event came first. Both times start
/// again after about 71 minutes, so their difference is taken in 32 bits too.
pub(crate) fn after_the_question(at: u32, asked: u32) -> i32 {
    at.wrapping_sub(asked).cast_signed()
}

/// What the strip shows about two Esc without a look between them: `before` the first one, and `after` the
/// second had been let go, or the last strip if the program `ended`. `took` is the tool's own time for both,
/// from before the first press until the second one was let go.
///
/// **If the program went on, four more events are pressed, let go, pressed, let go.** The kernel tells nobody of
/// a release of a key that isn't down, so an Esc that came while the first was still down gives three. Two
/// repeats would make four too, but a key repeats only after about half a second, and `took` is below that.
/// The last event is the second Esc let go, which came after it was pressed.
///
/// **If it ended,** its last strip has three more, and the last is the second Esc pressed.
#[must_use]
pub fn two_esc(before: &Strip, after: &Strip, ended: bool, took: Duration) -> Shown {
    let new = after.count.wrapping_sub(before.count);
    let since = after.asked.map(|asked| after_the_question(after.at, asked));
    if ended {
        if (new, after.key, after.event) != (3, ESC, Event::Pressed) {
            return Shown::NotRun(format!(
                "the program ended, and its last strip does not show the second Esc: {new} new events"
            ));
        }
        return match since {
            _ if after.lost => Shown::Wrong(
                "the second Esc ended the program though keys were lost before it".into(),
            ),
            None => Shown::Wrong("the second Esc ended the program before a question stood".into()),
            Some(since) if since < COUNTS_FROM => Shown::Wrong(format!(
                "the second Esc ended the program {since} microseconds after the question was drawn"
            )),
            Some(since) => Shown::Nothing(format!(
                "the second Esc came {since} microseconds after the question was drawn, so it was right to end"
            )),
        };
    }
    if after.lost {
        return Shown::NotRun("keys were lost".into());
    }
    if (new, after.key, after.event) != (4, ESC, Event::Released) {
        return Shown::NotRun(format!(
            "the strip does not show both Esc pressed and let go: {new} new events"
        ));
    }
    let Some(since) = since else {
        return Shown::Wrong("the program went on, and no question stands".into());
    };
    if took >= TOO_EARLY {
        return Shown::Nothing(format!(
            "both Esc took {} ms, and four events are the two of them only under {} ms",
            took.as_millis(),
            TOO_EARLY.as_millis()
        ));
    }
    if since < COUNTS_FROM {
        Shown::WentOn
    } else {
        Shown::Nothing(format!(
            "the second Esc was let go {since} microseconds after the question was drawn, and nobody knows \
             when it was pressed"
        ))
    }
}

/// The twin's part of J9. `once` presses the two Esc on a page with words, and says what they showed. It's called
/// again only where they showed nothing, and three times at most.
pub fn j9(mut once: impl FnMut() -> Result<Shown>) -> Result<(Outcome, String)> {
    let mut last = String::new();
    for _ in 0..TRIES {
        match once()? {
            Shown::WentOn => {
                let words = "the second Esc was let go before the question had stood for 300 ms, and the \
                             program went on";
                return Ok((Outcome::Passed, words.to_owned()));
            }
            Shown::Wrong(why) => return Ok((Outcome::Failed, why)),
            Shown::NotRun(why) => return Ok((Outcome::NotRun, why)),
            Shown::Nothing(why) => last = why,
        }
    }
    Ok((
        Outcome::NotRun,
        format!("{TRIES} tries showed nothing. The last one: {last}"),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::Press;

    const QUICK: Duration = Duration::from_millis(249);

    /// Before the first Esc. The count and the time are both about to start again.
    const BEFORE: Strip = Strip {
        count: 65_534,
        key: 0x08,
        event: Event::Released,
        down: 0,
        lost: false,
        at: u32::MAX - 400_000,
        asked: None,
    };
    /// Both Esc pressed and let go, and the program went on.
    const FOUR: Strip = Strip {
        count: 2,
        key: ESC,
        event: Event::Released,
        down: 0,
        lost: false,
        at: 0,
        asked: Some(u32::MAX - 99_999),
    };
    /// The second Esc ended the program.
    const THREE: Strip = Strip {
        count: 1,
        event: Event::Pressed,
        ..FOUR
    };

    #[test]
    fn a_time_before_the_question_is_below_nothing() {
        assert_eq!(after_the_question(1_000, 1_001), -1);
        assert_eq!(after_the_question(700_000, 400_000), 300_000);
        // The question's time is 100,000 below the end of the 32 bits.
        assert_eq!(after_the_question(200_000, u32::MAX - 99_999), 300_000);
        assert_eq!(after_the_question(u32::MAX - 99_999, 200_000), -300_000);
        assert_eq!(Press::of("esc").unwrap().usages(), [ESC]);
    }

    #[test]
    fn only_a_release_before_the_time_shows_that_the_press_was_too_early() {
        let not_ended = |at, asked| two_esc(&BEFORE, &Strip { at, asked, ..FOUR }, false, QUICK);
        let went_on = |at, asked| not_ended(at, Some(asked));
        assert_eq!(went_on(699_999, 400_000), Shown::WentOn);
        assert!(matches!(went_on(700_000, 400_000), Shown::Nothing(_)));
        assert_eq!(went_on(1_000, 1_001), Shown::WentOn);
        let late = u32::MAX - 99_999;
        assert_eq!(went_on(199_999, late), Shown::WentOn);
        assert!(matches!(went_on(200_000, late), Shown::Nothing(_)));
        // The same strip, and the two took too long to be only two.
        assert_eq!(two_esc(&BEFORE, &FOUR, false, QUICK), Shown::WentOn);
        let slow = two_esc(&BEFORE, &FOUR, false, TOO_EARLY);
        assert!(matches!(slow, Shown::Nothing(_)));
        assert!(matches!(not_ended(1_000, None), Shown::Wrong(_)));
    }

    #[test]
    fn an_end_is_wrong_before_the_time_and_shows_nothing_after_it() {
        let ended = |at, asked| {
            let after = Strip { at, asked, ..THREE };
            two_esc(&BEFORE, &after, true, QUICK)
        };
        assert!(matches!(ended(699_999, Some(400_000)), Shown::Wrong(_)));
        assert!(matches!(ended(1_000, Some(1_001)), Shown::Wrong(_)));
        assert!(matches!(ended(1_000, None), Shown::Wrong(_)));
        assert!(matches!(ended(700_000, Some(400_000)), Shown::Nothing(_)));
        // With lost keys the second Esc must not end it, whenever it came.
        let mut lost = THREE;
        (lost.at, lost.asked, lost.lost) = (900_000, Some(0), true);
        let shown = two_esc(&BEFORE, &lost, true, QUICK);
        assert!(matches!(shown, Shown::Wrong(_)));
    }

    #[test]
    fn a_strip_that_does_not_show_both_esc_is_not_run() {
        let event = Event::Held;
        for (what, after) in [
            // The second came while the first was still down.
            ("three events", Strip { count: 1, ..FOUR }),
            ("five events", Strip { count: 3, ..FOUR }),
            ("nothing arrived", BEFORE),
            ("another key", Strip { key: 0x28, ..FOUR }),
            ("still down", Strip { event, ..FOUR }),
            ("lost keys", Strip { lost: true, ..FOUR }),
        ] {
            let shown = two_esc(&BEFORE, &after, false, QUICK);
            assert!(matches!(shown, Shown::NotRun(_)), "{what}: {shown:?}");
        }
        // An end that no strip explains isn't told as the second Esc's.
        let two = Strip { count: 0, ..THREE };
        let other = Strip { key: 0x28, ..THREE };
        for after in [BEFORE, FOUR, two, other] {
            let shown = two_esc(&BEFORE, &after, true, QUICK);
            assert!(matches!(shown, Shown::NotRun(_)), "{after:?}: {shown:?}");
        }
    }

    #[test]
    fn two_esc_that_show_nothing_are_pressed_three_times_at_most() {
        let tries = |shown: &[Shown]| {
            let mut left = shown.iter().cloned();
            let mut calls = 0;
            let result = j9(|| {
                calls += 1;
                Ok(left.next().unwrap())
            });
            (result.unwrap().0, calls)
        };
        let nothing = || Shown::Nothing("slow".into());
        assert_eq!(tries(&[Shown::WentOn]), (Outcome::Passed, 1));
        assert_eq!(tries(&[Shown::Wrong("ended".into())]), (Outcome::Failed, 1));
        assert_eq!(tries(&[Shown::NotRun("lost".into())]), (Outcome::NotRun, 1));
        let last = [nothing(), nothing(), Shown::WentOn];
        assert_eq!(tries(&last), (Outcome::Passed, 3));
        let last = [nothing(), nothing(), Shown::Wrong("ended".into())];
        assert_eq!(tries(&last), (Outcome::Failed, 3));
        let four = [nothing(), nothing(), nothing(), Shown::WentOn];
        assert_eq!(tries(&four), (Outcome::NotRun, 3));
    }
}
