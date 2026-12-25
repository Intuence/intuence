//! The rules on line breaks a second time, for the tests alone. They stand one after the other, as
//! section 6 of UAX #14 (revision 57) orders them. Each looks at the text itself, and nothing is
//! carried from one place to the next. LB1 is in the table.

use super::LineEnd;
use crate::tables::line_value;
use crate::tables::lines::{
    AK, AL, AP, AS, B2, BA, BB, BK, CB, CL, CLASS_BITS, CM, CP, CR, DOTTED_CIRCLE, EAST_ASIAN, EB,
    EM, EMOJI_RESERVED, EMOJI_RESERVED_AL, EX, GL, H2, H3, HH, HL, HY, ID, IN, IS, JL, JT, JV, LF,
    NL, NS, NU, OP, PO, PR, QU, QU_FINAL, QU_INITIAL, RI, SP, SY, VF, VI, WJ, ZW, ZWJ,
};

/// A character that carries its marks, or a mark with nothing to stand on.
#[derive(Clone, Copy)]
struct Unit {
    /// Where it begins, counted in characters.
    start: usize,
    class: u8,
    east_asian: bool,
}

const NO_MARKS_AFTER: [u8; 6] = [BK, CR, LF, NL, SP, ZW];
const QUOTES: [u8; 3] = [QU, QU_INITIAL, QU_FINAL];
const LETTERS: [u8; 4] = [AL, EMOJI_RESERVED_AL, DOTTED_CIRCLE, HL];
const PICTURES: [u8; 4] = [ID, EMOJI_RESERVED, EB, EM];
const KOREAN: [u8; 5] = [JL, JV, JT, H2, H3];
const BASES: [u8; 3] = [AK, DOTTED_CIRCLE, AS];

/// Whether the character at `at` is a mark that LB9 gives to one before it.
fn is_carried(classes: &[u8], at: usize) -> bool {
    [CM, ZWJ].contains(&classes[at])
        && classes[..at]
            .iter()
            .rev()
            .find(|class| ![CM, ZWJ].contains(class))
            .is_some_and(|class| !NO_MARKS_AFTER.contains(class))
}

/// Every place where a line of `text` may or must end, counted in characters.
pub(super) fn places(text: &[char]) -> Vec<(usize, LineEnd)> {
    let values: Vec<u8> = text
        .iter()
        .map(|character| line_value(*character))
        .collect();
    let classes: Vec<u8> = values.iter().map(|value| value & CLASS_BITS).collect();
    let units: Vec<Unit> = (0..text.len())
        .filter(|at| !is_carried(&classes, *at))
        .map(|start| {
            // LB10: a mark that is left counts as an ordinary letter.
            let left_over = [CM, ZWJ].contains(&classes[start]);
            Unit {
                start,
                class: if left_over { AL } else { classes[start] },
                east_asian: !left_over && values[start] & EAST_ASIAN != 0,
            }
        })
        .collect();
    // LB2: nothing at the start.
    let mut places: Vec<(usize, LineEnd)> = (1..text.len())
        .filter_map(|at| Some((at, end_at(&classes, &units, at)?)))
        .collect();
    // LB3
    places.push((text.len(), LineEnd::Must));
    places
}

/// What holds before the character at `at`, which is neither the first nor past the last.
fn end_at(classes: &[u8], units: &[Unit], at: usize) -> Option<LineEnd> {
    let (before, after) = (classes[at - 1], classes[at]);
    // LB4
    if before == BK {
        return Some(LineEnd::Must);
    }
    // LB5
    if before == CR && after == LF {
        return None;
    }
    if [CR, LF, NL].contains(&before) {
        return Some(LineEnd::Must);
    }
    // LB6
    if [BK, CR, LF, NL].contains(&after) {
        return None;
    }
    // LB7
    if [SP, ZW].contains(&after) {
        return None;
    }
    // LB8
    if classes[..at].iter().rev().find(|class| **class != SP) == Some(&ZW) {
        return Some(LineEnd::May);
    }
    // LB8a
    if before == ZWJ {
        return None;
    }
    // LB9
    if is_carried(classes, at) {
        return None;
    }

    // From here on the rules speak of units.
    let here = units
        .iter()
        .position(|unit| unit.start == at)
        .expect("a unit");
    let (left, right) = units.split_at(here);
    let (last, next) = (left[here - 1], right[0]);
    let (before, after) = (last.class, next.class);
    let earlier = left[..here - 1].last();
    let follows =
        |ahead: usize, class: u8| right.get(ahead).is_some_and(|unit| unit.class == class);
    // The last unit that is not a space, and the one before that.
    let solid = left.iter().rposition(|unit| unit.class != SP);
    let across = solid.map(|at| left[at].class);

    // LB11
    if after == WJ || before == WJ {
        return None;
    }
    // LB12
    if before == GL {
        return None;
    }
    // LB12a
    if after == GL && ![SP, HY, HH].contains(&before) {
        return None;
    }
    // LB13
    if [CL, CP, EX, SY].contains(&after) {
        return None;
    }
    // LB14
    if across == Some(OP) {
        return None;
    }
    // LB15a
    let opens_after = [BK, CR, LF, NL, OP, QU, QU_INITIAL, QU_FINAL, GL, SP, ZW];
    if across == Some(QU_INITIAL)
        && solid.is_some_and(|at| at == 0 || opens_after.contains(&left[at - 1].class))
    {
        return None;
    }
    // LB15b
    let closes_before = [
        SP, GL, WJ, CL, QU, QU_INITIAL, QU_FINAL, CP, EX, IS, SY, BK, CR, LF, NL, ZW,
    ];
    if after == QU_FINAL
        && right
            .get(1)
            .is_none_or(|unit| closes_before.contains(&unit.class))
    {
        return None;
    }
    // LB15c
    if before == SP && after == IS && follows(1, NU) {
        return Some(LineEnd::May);
    }
    // LB15d
    if after == IS {
        return None;
    }
    // LB16
    if [Some(CL), Some(CP)].contains(&across) && after == NS {
        return None;
    }
    // LB17
    if across == Some(B2) && after == B2 {
        return None;
    }
    // LB18
    if before == SP {
        return Some(LineEnd::May);
    }
    // LB19
    if [QU, QU_FINAL].contains(&after) || [QU, QU_INITIAL].contains(&before) {
        return None;
    }
    // LB19a, its four lines
    if QUOTES.contains(&after) && !last.east_asian {
        return None;
    }
    if QUOTES.contains(&after) && right.get(1).is_none_or(|unit| !unit.east_asian) {
        return None;
    }
    if QUOTES.contains(&before) && !next.east_asian {
        return None;
    }
    if QUOTES.contains(&before) && earlier.is_none_or(|unit| !unit.east_asian) {
        return None;
    }
    // LB20
    if after == CB || before == CB {
        return Some(LineEnd::May);
    }
    // LB20a
    let begins_after = [BK, CR, LF, NL, SP, ZW, CB, GL];
    if earlier.is_none_or(|unit| begins_after.contains(&unit.class))
        && [HY, HH].contains(&before)
        && LETTERS.contains(&after)
    {
        return None;
    }
    // LB21
    if [BA, HH, HY, NS].contains(&after) || before == BB {
        return None;
    }
    // LB21a
    if earlier.is_some_and(|unit| unit.class == HL) && [HY, HH].contains(&before) && after != HL {
        return None;
    }
    // LB21b
    if before == SY && after == HL {
        return None;
    }
    // LB22
    if after == IN {
        return None;
    }
    // LB23
    if LETTERS.contains(&before) && after == NU || before == NU && LETTERS.contains(&after) {
        return None;
    }
    // LB23a
    if before == PR && PICTURES.contains(&after) || PICTURES.contains(&before) && after == PO {
        return None;
    }
    // LB24
    if [PR, PO].contains(&before) && LETTERS.contains(&after) {
        return None;
    }
    if LETTERS.contains(&before) && [PR, PO].contains(&after) {
        return None;
    }
    // LB25: a number is a digit, and then only digits' signs.
    let is_number = |units: &[Unit]| {
        units
            .iter()
            .rev()
            .find(|unit| ![SY, IS].contains(&unit.class))
            .is_some_and(|unit| unit.class == NU)
    };
    if [CL, CP].contains(&before) && is_number(&left[..here - 1]) && [PO, PR].contains(&after) {
        return None;
    }
    if is_number(left) && [PO, PR, NU].contains(&after) {
        return None;
    }
    if [PO, PR].contains(&before) && after == OP && follows(1, NU) {
        return None;
    }
    if [PO, PR].contains(&before) && after == OP && follows(1, IS) && follows(2, NU) {
        return None;
    }
    if [PO, PR, HY, IS].contains(&before) && after == NU {
        return None;
    }
    // LB26
    if before == JL && [JL, JV, H2, H3].contains(&after) {
        return None;
    }
    if [JV, H2].contains(&before) && [JV, JT].contains(&after) {
        return None;
    }
    if [JT, H3].contains(&before) && after == JT {
        return None;
    }
    // LB27
    if KOREAN.contains(&before) && after == PO || before == PR && KOREAN.contains(&after) {
        return None;
    }
    // LB28
    if LETTERS.contains(&before) && LETTERS.contains(&after) {
        return None;
    }
    // LB28a, its four lines
    if before == AP && BASES.contains(&after) {
        return None;
    }
    if BASES.contains(&before) && [VF, VI].contains(&after) {
        return None;
    }
    if earlier.is_some_and(|unit| BASES.contains(&unit.class))
        && before == VI
        && [AK, DOTTED_CIRCLE].contains(&after)
    {
        return None;
    }
    if BASES.contains(&before) && BASES.contains(&after) && follows(1, VF) {
        return None;
    }
    // LB29
    if before == IS && LETTERS.contains(&after) {
        return None;
    }
    // LB30
    if (LETTERS.contains(&before) || before == NU) && after == OP && !next.east_asian {
        return None;
    }
    if before == CP && !last.east_asian && (LETTERS.contains(&after) || after == NU) {
        return None;
    }
    // LB30a
    let halves = left
        .iter()
        .rev()
        .take_while(|unit| unit.class == RI)
        .count();
    if after == RI && halves % 2 == 1 {
        return None;
    }
    // LB30b
    if [EB, EMOJI_RESERVED, EMOJI_RESERVED_AL].contains(&before) && after == EM {
        return None;
    }
    // LB31
    Some(LineEnd::May)
}
