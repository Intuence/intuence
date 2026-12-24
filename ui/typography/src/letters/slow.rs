//! The rules on letters a second time, for the tests alone. They stand one after the other, as
//! section 3.1.1 of UAX #29 (revision 49) orders them. Each looks at the text itself, and nothing
//! is carried from one place to the next.

use crate::tables::letter_value;
use crate::tables::letters::{
    CLUSTER_BITS, CONJUNCT_BITS, CONJUNCT_CONSONANT, CONJUNCT_EXTEND, CONJUNCT_LINKER, CONTROL, CR,
    EXTEND, HANGUL_L, HANGUL_LV, HANGUL_LVT, HANGUL_T, HANGUL_V, LF, PICTOGRAPHIC, PREPEND,
    REGIONAL_INDICATOR, SPACING_MARK, ZWJ,
};

fn cluster(value: u8) -> u8 {
    value & CLUSTER_BITS
}

fn conjunct(value: u8) -> u8 {
    value & CONJUNCT_BITS
}

fn pictographic(value: u8) -> bool {
    value & PICTOGRAPHIC != 0
}

/// Where each letter of `text` ends, counted in characters.
pub(super) fn ends(text: &[char]) -> Vec<usize> {
    let values: Vec<u8> = text
        .iter()
        .map(|character| letter_value(*character))
        .collect();
    // GB1 and GB2: there is an edge at the start and at the end.
    (1..=values.len())
        .filter(|at| *at == values.len() || !joined(&values[..*at], values[*at]))
        .collect()
}

/// Whether no letter ends between `before`, which is not empty, and `after`.
fn joined(before: &[u8], after: u8) -> bool {
    let last = cluster(before[before.len() - 1]);
    let next = cluster(after);
    let backwards = || before.iter().rev().copied();

    // GB3
    if last == CR && next == LF {
        return true;
    }
    // GB4
    if [CONTROL, CR, LF].contains(&last) {
        return false;
    }
    // GB5
    if [CONTROL, CR, LF].contains(&next) {
        return false;
    }
    // GB6
    if last == HANGUL_L && [HANGUL_L, HANGUL_V, HANGUL_LV, HANGUL_LVT].contains(&next) {
        return true;
    }
    // GB7
    if [HANGUL_LV, HANGUL_V].contains(&last) && [HANGUL_V, HANGUL_T].contains(&next) {
        return true;
    }
    // GB8
    if [HANGUL_LVT, HANGUL_T].contains(&last) && next == HANGUL_T {
        return true;
    }
    // GB9
    if [EXTEND, ZWJ].contains(&next) {
        return true;
    }
    // GB9a
    if next == SPACING_MARK {
        return true;
    }
    // GB9b
    if last == PREPEND {
        return true;
    }
    // GB9c: back over the signs that only extend, to one that joins.
    let sign = backwards().find(|value| conjunct(*value) != CONJUNCT_EXTEND);
    if conjunct(after) == CONJUNCT_CONSONANT
        && sign.is_some_and(|value| conjunct(value) == CONJUNCT_LINKER)
    {
        return true;
    }
    // GB11: a joiner, and back over the marks before it, to an emoji.
    let base = backwards()
        .skip(1)
        .find(|value| pictographic(*value) || cluster(*value) != EXTEND);
    if last == ZWJ && pictographic(after) && base.is_some_and(pictographic) {
        return true;
    }
    // GB12 and GB13: an odd number of flag halves in a row.
    let halves = backwards()
        .take_while(|value| cluster(*value) == REGIONAL_INDICATOR)
        .count();
    if next == REGIONAL_INDICATOR && halves % 2 == 1 {
        return true;
    }
    // GB999
    false
}
