//! From a character to the font's drawing for it: the `cmap` table (OpenType 1.9.1, "cmap").
//!
//! A font may hold several of these lists. The reader takes one, the best that is in Unicode:
//! first form 12, which reaches every character, then form 4, which ends at U+FFFF. All other
//! forms are left alone. The list's segments are checked for order once, when the font is opened,
//! so that a search by halving is right afterwards.

use crate::bytes::{Bytes, entry, first};
use crate::{CMAP, Refusal};

/// The most lists that are looked at.
const MAX_LISTS: u16 = 64;
/// Where form 4's first array begins.
const FORM_4_ENDS: usize = 14;
/// Where its other three would begin if the first had no entries.
const FORM_4_OTHERS: usize = 16;
/// Where form 12's groups begin, and the bytes of each.
const FORM_12_GROUPS: usize = 16;
const GROUP: usize = 12;

/// The font's list of characters.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Characters<'a> {
    /// Form 4: four arrays with one entry for each segment.
    Segments { list: Bytes<'a>, count: usize },
    /// Form 12: groups of characters whose drawings follow one another.
    Groups { list: Bytes<'a>, count: usize },
}

impl<'a> Characters<'a> {
    pub(crate) fn open(table: Bytes<'a>) -> Result<Self, Refusal> {
        let short = Refusal::TooSmall(CMAP);
        if table.u16(0).ok_or(short)? != 0 {
            return Err(Refusal::WrongField(CMAP));
        }
        let lists = table.u16(2).ok_or(short)?;
        if lists > MAX_LISTS {
            return Err(Refusal::WrongField(CMAP));
        }
        // The best so far, with its rank: a higher one is better.
        let mut best: Option<(u8, Bytes<'a>)> = None;
        for index in 0..usize::from(lists) {
            let record = entry(4, index, 8)
                .and_then(|at| table.part(at, 8))
                .ok_or(short)?;
            let platform = record.u16(0).ok_or(short)?;
            let encoding = record.u16(2).ok_or(short)?;
            let (rank, form) = match (platform, encoding) {
                (3, 10) => (4, 12),
                (0, 4) => (3, 12),
                (3, 1) => (2, 4),
                (0, 3) => (1, 4),
                _ => continue,
            };
            let list = record
                .u32(4)
                .and_then(|place| usize::try_from(place).ok())
                .and_then(|place| table.from(place))
                .ok_or(short)?;
            let better = best.is_none_or(|(before, _)| rank > before);
            if better && list.u16(0).ok_or(short)? == form {
                best = Some((rank, list));
            }
        }
        match best {
            None => Err(Refusal::NoCharacters),
            Some((3.., list)) => Self::groups(list),
            Some((_, list)) => Self::segments(list),
        }
    }

    fn segments(list: Bytes<'a>) -> Result<Self, Refusal> {
        let short = Refusal::TooSmall(CMAP);
        let length = usize::from(list.u16(2).ok_or(short)?);
        let list = list.part(0, length).ok_or(short)?;
        let twice = usize::from(list.u16(6).ok_or(short)?);
        let count = twice / 2;
        if count == 0 || twice % 2 != 0 {
            return Err(Refusal::WrongField(CMAP));
        }
        // The four arrays, with two bytes between the first and the second.
        let arrays = entry(FORM_4_OTHERS, twice, 4).ok_or(short)?;
        if list.len() < arrays {
            return Err(short);
        }
        let mut before: Option<u16> = None;
        for index in 0..count {
            let (start, end) = segment(list, count, index).ok_or(short)?;
            if start > end || before.is_some_and(|before| start <= before) {
                return Err(Refusal::CharactersNotInOrder);
            }
            before = Some(end);
        }
        if before != Some(u16::MAX) {
            return Err(Refusal::CharactersNotInOrder);
        }
        Ok(Self::Segments { list, count })
    }

    fn groups(list: Bytes<'a>) -> Result<Self, Refusal> {
        let short = Refusal::TooSmall(CMAP);
        let size = |at| list.u32(at).and_then(|value| usize::try_from(value).ok());
        let length = size(4).ok_or(short)?;
        let count = size(12).ok_or(short)?;
        let list = list.part(0, length).ok_or(short)?;
        if entry(FORM_12_GROUPS, count, GROUP).is_none_or(|end| list.len() < end) {
            return Err(short);
        }
        let mut before: Option<u32> = None;
        for index in 0..count {
            let (start, end, _) = group(list, index).ok_or(short)?;
            if start > end
                || end > u32::from(char::MAX)
                || before.is_some_and(|before| start <= before)
            {
                return Err(Refusal::CharactersNotInOrder);
            }
            before = Some(end);
        }
        Ok(Self::Groups { list, count })
    }

    /// The number of the drawing for `character`, if the list names one other than 0. The caller
    /// checks that the font has it.
    pub(crate) fn drawing(self, character: char) -> Option<u16> {
        let code = u32::from(character);
        let number = match self {
            Self::Groups { list, count } => {
                let index = first(count, |i| Some(group(list, i)?.1 >= code))??;
                let (start, _, drawing) = group(list, index)?;
                drawing.checked_add(code.checked_sub(start)?)?
            }
            Self::Segments { list, count } => {
                let code = u16::try_from(code).ok()?;
                let index = first(count, |i| Some(segment(list, count, i)?.1 >= code))??;
                let (start, _) = segment(list, count, index)?;
                let along = code.checked_sub(start)?;
                u32::from(in_segment(list, count, index, code, along)?)
            }
        };
        u16::try_from(number).ok().filter(|&number| number != 0)
    }
}

/// Where form 4's array `array` (0: ends, 1: starts, 2: differences, 3: places) has the entry of
/// segment `index`. Two unused bytes stand after the first array.
fn array(count: usize, array: usize, index: usize) -> Option<usize> {
    let start = match array {
        0 => FORM_4_ENDS,
        _ => FORM_4_OTHERS,
    };
    let before = count.checked_mul(array)?.checked_add(index)?;
    entry(start, before, 2)
}

/// The first and the last character of segment `index`.
fn segment(list: Bytes<'_>, count: usize, index: usize) -> Option<(u16, u16)> {
    let end = list.u16(array(count, 0, index)?)?;
    let start = list.u16(array(count, 1, index)?)?;
    Some((start, end))
}

/// The drawing of the character `code`, which is the one `along` its segment.
fn in_segment(list: Bytes<'_>, count: usize, index: usize, code: u16, along: u16) -> Option<u16> {
    let difference = list.u16(array(count, 2, index)?)?;
    let here = array(count, 3, index)?;
    match list.u16(here)? {
        0 => Some(code.wrapping_add(difference)),
        // The place is counted from the entry that holds it.
        place => {
            let at = entry(here.checked_add(usize::from(place))?, usize::from(along), 2)?;
            match list.u16(at)? {
                0 => None,
                drawing => Some(drawing.wrapping_add(difference)),
            }
        }
    }
}

/// The first and the last character of group `index`, and the first one's drawing.
fn group(list: Bytes<'_>, index: usize) -> Option<(u32, u32, u32)> {
    let group = list.part(entry(FORM_12_GROUPS, index, GROUP)?, GROUP)?;
    Some((group.u32(0)?, group.u32(4)?, group.u32(8)?))
}
