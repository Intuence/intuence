//! The rules of UAX #14, revision 57, one after the other and with no change.
//!
//! They speak of units: a character with the marks that follow it (rule LB9). A place is judged
//! from a past of fixed size and from the three units after it, so a text is read once.

use core::iter::FusedIterator;

use super::LineEnd;
use crate::chars::{Characters, Placed, characters};
use crate::tables::line_value;
use crate::tables::lines::{
    AK, AL, AP, AS, B2, BA, BB, BK, CB, CL, CLASS_BITS, CM, CP, CR, DOTTED_CIRCLE, EAST_ASIAN, EB,
    EM, EMOJI_RESERVED, EMOJI_RESERVED_AL, EX, GL, H2, H3, HH, HL, HY, ID, IN, IS, JL, JT, JV, LF,
    NL, NS, NU, OP, PO, PR, QU, QU_FINAL, QU_INITIAL, RI, SP, SY, VF, VI, WJ, ZW, ZWJ,
};

/// A character and the marks on it.
#[derive(Clone, Copy, Debug)]
struct Unit {
    start: usize,
    class: u8,
    /// Fullwidth, Wide or Halfwidth.
    east_asian: bool,
    /// Its last character is the zero width joiner.
    joiner: bool,
}

/// The units of a text.
#[derive(Clone, Debug)]
struct Units<'a> {
    characters: Characters<'a>,
    /// The first character of the next unit, if it has been read, and its value.
    held: Option<(Placed, u8)>,
}

impl Units<'_> {
    fn read(&mut self) -> Option<(Placed, u8)> {
        let placed = self.characters.next()?;
        Some((placed, line_value(placed.character)))
    }
}

impl Iterator for Units<'_> {
    type Item = Unit;

    fn next(&mut self) -> Option<Unit> {
        let (first, value) = match self.held.take() {
            Some(held) => held,
            None => self.read()?,
        };
        let mut unit = Unit {
            start: first.start,
            class: value & CLASS_BITS,
            east_asian: value & EAST_ASIAN != 0,
            joiner: value & CLASS_BITS == ZWJ,
        };
        // LB10: a mark with nothing to stand on counts as an ordinary letter.
        if matches!(unit.class, CM | ZWJ) {
            unit.class = AL;
            unit.east_asian = false;
        }
        // LB9: the marks after a character belong to it, but not after these.
        if !matches!(unit.class, BK | CR | LF | NL | SP | ZW) {
            while let Some((placed, value)) = self.read() {
                let class = value & CLASS_BITS;
                if !matches!(class, CM | ZWJ) {
                    self.held = Some((placed, value));
                    break;
                }
                unit.joiner = class == ZWJ;
            }
        }
        Some(unit)
    }
}

/// How far the units before a place match a number (rule LB25).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Number {
    #[default]
    No,
    /// A digit, then only digits and the signs inside numbers.
    Open,
    /// The same, and then one closing bracket.
    Closed,
}

/// What the rules need to know of the units before a place. Its size is fixed, and it goes forward
/// with the text, so no rule looks back. Marks are no unit of their own: a unit takes those behind
/// it once, as it is read (rule LB9).
///
/// | Rules | What they ask about the units before | Field |
/// |---|---|---|
/// | every rule about the unit just before | that unit | `last` |
/// | LB8a | whether that unit ends with a joiner | `last.joiner` |
/// | LB19a, LB20a, LB21a, LB28a | the unit before the last one | `before_last` |
/// | LB8, LB14, LB16, LB17 | the last unit that is no space, however many spaces follow | `solid` |
/// | LB15a | whether that one is a quotation mark that opens | `opens` |
/// | LB25 | whether a number is going on, however long it is | `number` |
/// | LB30a | whether the flag halves in a row are an odd number | `odd_flag` |
///
/// Forward, a rule sees the unit after the place and at most two behind that one. They are kept as
/// well ([`Places`]), and so nothing is read twice.
#[derive(Clone, Copy, Debug, Default)]
struct Past {
    last: Option<Unit>,
    before_last: Option<Unit>,
    /// The class of the last unit that is not a space.
    solid: Option<u8>,
    /// That unit is an initial quotation mark that opens something (rule LB15a).
    opens: bool,
    number: Number,
    /// The run of flag halves that ends here has an odd number of them (rule LB30a).
    odd_flag: bool,
}

fn is_quote(class: u8) -> bool {
    matches!(class, QU | QU_INITIAL | QU_FINAL)
}

fn is_letter(class: u8) -> bool {
    matches!(class, AL | EMOJI_RESERVED_AL | DOTTED_CIRCLE | HL)
}

fn is_ideograph(class: u8) -> bool {
    matches!(class, ID | EMOJI_RESERVED | EB | EM)
}

fn is_korean(class: u8) -> bool {
    matches!(class, JL | JV | JT | H2 | H3)
}

/// The sign that a syllable of a Brahmic script is built on.
fn is_syllable_base(class: u8) -> bool {
    matches!(class, AK | DOTTED_CIRCLE | AS)
}

impl Past {
    /// Takes `unit` into the past.
    fn take(&mut self, unit: Unit) {
        if unit.class != SP {
            self.opens = unit.class == QU_INITIAL
                && self.last.is_none_or(|last| {
                    is_quote(last.class)
                        || matches!(last.class, BK | CR | LF | NL | OP | GL | SP | ZW)
                });
            self.solid = Some(unit.class);
        }
        self.number = match (self.number, unit.class) {
            (_, NU) | (Number::Open, SY | IS) => Number::Open,
            (Number::Open, CL | CP) => Number::Closed,
            _ => Number::No,
        };
        self.odd_flag = unit.class == RI && !self.odd_flag;
        self.before_last = self.last.replace(unit);
    }

    /// What holds between the past and `next`, which `second` and `third` follow. The rules are
    /// asked in the annex's order, and the first that fits decides.
    fn end_before(
        &self,
        next: &Unit,
        second: Option<&Unit>,
        third: Option<&Unit>,
    ) -> Option<LineEnd> {
        // LB2: not before the first unit.
        let last = self.last?;
        let (before, after) = (last.class, next.class);

        // LB4 and LB5: after the end of a line.
        if matches!(before, BK | LF | NL) || (before == CR && after != LF) {
            return Some(LineEnd::Must);
        }
        // LB5 to LB7: not before one, a space or a zero width space.
        if matches!(after, BK | CR | LF | NL | SP | ZW) {
            return None;
        }
        // LB8: after a zero width space, with spaces behind it or not.
        if self.solid == Some(ZW) {
            return Some(LineEnd::May);
        }
        if self.holds_across_spaces(&last, next, second) {
            return None;
        }
        // LB15c: a decimal sign that begins a number after a space.
        if before == SP && after == IS && second.is_some_and(|unit| unit.class == NU) {
            return Some(LineEnd::May);
        }
        // LB15d to LB17
        if after == IS
            || (matches!(self.solid, Some(CL | CP)) && after == NS)
            || (self.solid == Some(B2) && after == B2)
        {
            return None;
        }
        // LB18: after spaces.
        if before == SP {
            return Some(LineEnd::May);
        }
        if self.holds_a_quote(&last, next, second) {
            return None;
        }
        // LB20: around an object whose own rules nobody gave.
        if before == CB || after == CB {
            return Some(LineEnd::May);
        }
        if self.holds_a_word(&last, next) || self.holds_a_number(&last, next, second, third) {
            return None;
        }
        if self.holds_a_syllable(&last, next, second) || self.holds_a_picture(&last, next) {
            return None;
        }
        // LB31: anywhere else.
        Some(LineEnd::May)
    }

    /// LB8a to LB15b.
    fn holds_across_spaces(&self, last: &Unit, next: &Unit, second: Option<&Unit>) -> bool {
        let (before, after) = (last.class, next.class);
        // LB8a
        last.joiner
            // LB11
            || before == WJ
            || after == WJ
            // LB12 and LB12a
            || before == GL
            || (after == GL && !matches!(before, SP | HY | HH))
            // LB13
            || matches!(after, CL | CP | EX | SY)
            // LB14
            || self.solid == Some(OP)
            // LB15a
            || self.opens
            // LB15b
            || (after == QU_FINAL
                && second.is_none_or(|unit| {
                    is_quote(unit.class)
                        || matches!(
                            unit.class,
                            SP | GL | WJ | CL | CP | EX | IS | SY | BK | CR | LF | NL | ZW
                        )
                }))
    }

    /// LB19 and LB19a.
    fn holds_a_quote(&self, last: &Unit, next: &Unit, second: Option<&Unit>) -> bool {
        let (before, after) = (last.class, next.class);
        matches!(after, QU | QU_FINAL)
            || matches!(before, QU | QU_INITIAL)
            || (is_quote(after) && (!last.east_asian || second.is_none_or(|unit| !unit.east_asian)))
            || (is_quote(before)
                && (!next.east_asian || self.before_last.is_none_or(|unit| !unit.east_asian)))
    }

    /// LB20a to LB22.
    fn holds_a_word(&self, last: &Unit, next: &Unit) -> bool {
        let (before, after) = (last.class, next.class);
        let hyphen = matches!(before, HY | HH);
        // LB20a
        let begins = self
            .before_last
            .is_none_or(|unit| matches!(unit.class, BK | CR | LF | NL | SP | ZW | CB | GL));
        (begins && hyphen && is_letter(after))
            // LB21
            || matches!(after, BA | HH | HY | NS)
            || before == BB
            // LB21a
            || (self.before_last.is_some_and(|unit| unit.class == HL) && hyphen && after != HL)
            // LB21b
            || (before == SY && after == HL)
            // LB22
            || after == IN
    }

    /// LB23 to LB25.
    fn holds_a_number(
        &self,
        last: &Unit,
        next: &Unit,
        second: Option<&Unit>,
        third: Option<&Unit>,
    ) -> bool {
        let (before, after) = (last.class, next.class);
        let is = |unit: Option<&Unit>, class| unit.is_some_and(|unit| unit.class == class);
        let sign = matches!(before, PR | PO);
        // LB23
        (is_letter(before) && after == NU)
            || (before == NU && is_letter(after))
            // LB23a
            || (before == PR && is_ideograph(after))
            || (is_ideograph(before) && after == PO)
            // LB24
            || (sign && is_letter(after))
            || (is_letter(before) && matches!(after, PR | PO))
            // LB25
            || (self.number != Number::No && matches!(after, PO | PR))
            || (self.number == Number::Open && after == NU)
            || (sign && after == OP && (is(second, NU) || (is(second, IS) && is(third, NU))))
            || (matches!(before, PO | PR | HY | IS) && after == NU)
    }

    /// LB26 to LB28a.
    fn holds_a_syllable(&self, last: &Unit, next: &Unit, second: Option<&Unit>) -> bool {
        let (before, after) = (last.class, next.class);
        // LB26
        let korean = match before {
            JL => matches!(after, JL | JV | H2 | H3),
            JV | H2 => matches!(after, JV | JT),
            JT | H3 => after == JT,
            _ => false,
        };
        korean
            // LB27
            || (is_korean(before) && after == PO)
            || (before == PR && is_korean(after))
            // LB28
            || (is_letter(before) && is_letter(after))
            // LB28a
            || (before == AP && is_syllable_base(after))
            || (is_syllable_base(before) && matches!(after, VF | VI))
            || (before == VI
                && matches!(after, AK | DOTTED_CIRCLE)
                && self.before_last.is_some_and(|unit| is_syllable_base(unit.class)))
            || (is_syllable_base(before)
                && is_syllable_base(after)
                && second.is_some_and(|unit| unit.class == VF))
    }

    /// LB29 to LB30b.
    fn holds_a_picture(&self, last: &Unit, next: &Unit) -> bool {
        let (before, after) = (last.class, next.class);
        // LB29
        (before == IS && is_letter(after))
            // LB30
            || ((is_letter(before) || before == NU) && after == OP && !next.east_asian)
            || (before == CP && !last.east_asian && (is_letter(after) || after == NU))
            // LB30a
            || (self.odd_flag && after == RI)
            // LB30b
            || (matches!(before, EB | EMOJI_RESERVED | EMOJI_RESERVED_AL) && after == EM)
    }
}

/// Every place the annex's rules give, in order. The last is the text's end (rule LB3).
#[derive(Clone, Debug)]
pub(super) struct Places<'a> {
    units: Units<'a>,
    past: Past,
    /// The three units after the past.
    next: Option<Unit>,
    second: Option<Unit>,
    third: Option<Unit>,
    /// The text's end, until it has been given.
    end: Option<usize>,
}

impl<'a> Places<'a> {
    pub(super) fn new(text: &'a [u8]) -> Self {
        let mut units = Units {
            characters: characters(text),
            held: None,
        };
        Self {
            next: units.next(),
            second: units.next(),
            third: units.next(),
            units,
            past: Past::default(),
            end: Some(text.len()),
        }
    }
}

impl Iterator for Places<'_> {
    type Item = (usize, LineEnd);

    fn next(&mut self) -> Option<(usize, LineEnd)> {
        while let Some(unit) = self.next {
            let end = self
                .past
                .end_before(&unit, self.second.as_ref(), self.third.as_ref());
            self.past.take(unit);
            self.next = self.second;
            self.second = self.third;
            self.third = self.units.next();
            if let Some(end) = end {
                return Some((unit.start, end));
            }
        }
        // LB3
        Some((self.end.take()?, LineEnd::Must))
    }
}

impl FusedIterator for Places<'_> {}
