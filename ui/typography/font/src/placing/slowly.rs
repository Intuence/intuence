//! The slow way to set accents, which was the reader's own at first (TASKS item 442): from each
//! accent it walks back to what the accent stands on, and it adds up anew what lies between the
//! two. That costs steps by the square of the accents on one letter.
//!
//! It is the judge of the quick way, and only the tests have it. The two read the rules and place
//! the pairs with the same code, so this says nothing about those.

use super::{
    ACCENT_ON_ACCENT, ACCENT_ON_LETTER, KEPT, PAIR, Passes, Placed, form, meet, next, pairs, search,
};
use crate::bytes::Bytes;
use crate::{Font, TooMuchWork, pay};

/// What [`Font::place`] does, the slow way, and with as many steps as a counter can hold.
pub(crate) fn place(font: &Font<'_>, line: &mut [Placed]) -> Result<(), TooMuchWork> {
    let mut steps = u32::MAX;
    font.plain(line);
    let Ok(rules) = &font.rules else {
        return Ok(());
    };
    let mut chosen = rules.chosen;
    let numbers = &mut chosen[..rules.count];
    numbers.sort_unstable();
    for &mut number in numbers {
        let Some(rule) = rules.rule(number) else {
            continue;
        };
        let Some(passes) = rules.passes(rule) else {
            continue;
        };
        match form(rule) {
            Some(PAIR) => pairs(rule, passes, line, &mut steps)?,
            Some(form @ (ACCENT_ON_LETTER | ACCENT_ON_ACCENT)) => {
                accents(rule, form, passes, line, &mut steps)?;
            }
            _ => {}
        }
    }
    settle(line, &mut steps)
}

pub(super) fn accents(
    rule: Bytes<'_>,
    form: u16,
    passes: Passes<'_>,
    line: &mut [Placed],
    steps: &mut u32,
) -> Result<(), TooMuchWork> {
    let mut from = 1;
    while let Some(index) = next(line, from, passes, steps)? {
        from = index.saturating_add(1);
        let Some((before, [this, ..])) = line.split_at_mut_checked(index) else {
            break;
        };
        if !this.accent {
            continue;
        }
        let mut back: usize = 0;
        let mut under = None;
        for placed in before.iter().rev() {
            pay(steps, 1)?;
            back = back.saturating_add(1);
            // A letter carries all the accents after it, so a rule for letters passes over the other
            // accents, and a rule for accents over those that it does not see.
            let seen = form == ACCENT_ON_ACCENT && !passes.over(placed.glyph);
            if seen || !placed.accent {
                under = Some(placed.glyph);
                break;
            }
        }
        let Some(under) = under else {
            continue;
        };
        let glyph = this.glyph;
        if let Some((x, y)) = search(rule, form, steps, |table| meet(table, glyph, under))? {
            this.x = x;
            this.y = y;
            this.back = back;
        }
    }
    Ok(())
}

pub(super) fn settle(line: &mut [Placed], steps: &mut u32) -> Result<(), TooMuchWork> {
    for placed in line.iter_mut() {
        let least = placed.width.div_ceil(KEPT);
        placed.advance = placed.advance.max(least.into());
    }
    for index in 0..line.len() {
        let Some((before, [accent, ..])) = line.split_at_mut_checked(index) else {
            break;
        };
        if accent.back == 0 {
            continue;
        }
        let between = index
            .checked_sub(accent.back)
            .and_then(|under| before.get(under..));
        let Some(between @ [under, ..]) = between else {
            continue;
        };
        // The one under it comes first in the line, so its own place is settled.
        accent.x = accent.x.saturating_add(under.x);
        accent.y = accent.y.saturating_add(under.y);
        for placed in between {
            pay(steps, 1)?;
            accent.x = accent.x.saturating_sub(placed.advance);
        }
    }
    Ok(())
}
