//! Checked reading. A font is untrusted input: a read that is not wholly inside its bytes gives
//! nothing, and no place is worked out with arithmetic that could wrap. All numbers in a font are
//! big-endian (OpenType 1.9.1, "The OpenType Font File", "Data Types").
//!
//! Every byte of a font is read through [`Bytes::part`], and through nothing else.

use core::fmt;

/// Some bytes of the font: a table, or a part of one.
#[derive(Clone, Copy)]
pub(crate) struct Bytes<'a>(&'a [u8]);

/// Not what they are: a font has several hundred thousand. Nor how many, since printing a number would
/// bring in code that can panic, as far as the compiler can tell.
impl fmt::Debug for Bytes<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Bytes { .. }")
    }
}

impl<'a> Bytes<'a> {
    pub(crate) const NONE: Self = Self(&[]);

    pub(crate) const fn new(bytes: &'a [u8]) -> Self {
        Self(bytes)
    }

    pub(crate) const fn len(self) -> usize {
        self.0.len()
    }

    /// The `len` bytes from `at` on, if all of them are there.
    pub(crate) fn part(self, at: usize, len: usize) -> Option<Self> {
        self.0.get(at..at.checked_add(len)?).map(Self)
    }

    /// The bytes from `at` on. A place in a font is measured from the start of the structure that
    /// names it, so this is how one is followed.
    pub(crate) fn from(self, at: usize) -> Option<Self> {
        self.part(at, self.len().checked_sub(at)?)
    }

    fn number<const N: usize>(self, at: usize) -> Option<[u8; N]> {
        self.part(at, N)?.0.try_into().ok()
    }

    pub(crate) fn u8(self, at: usize) -> Option<u8> {
        self.number(at).map(u8::from_be_bytes)
    }

    pub(crate) fn u16(self, at: usize) -> Option<u16> {
        self.number(at).map(u16::from_be_bytes)
    }

    pub(crate) fn i16(self, at: usize) -> Option<i16> {
        self.number(at).map(i16::from_be_bytes)
    }

    pub(crate) fn u32(self, at: usize) -> Option<u32> {
        self.number(at).map(u32::from_be_bytes)
    }

    /// The structure that a 16-bit place at `at` names, measured from the start of these bytes.
    /// A place of 0 names nothing.
    pub(crate) fn follow(self, at: usize) -> Option<Self> {
        match self.u16(at)? {
            0 => None,
            place => self.from(usize::from(place)),
        }
    }

    /// The same for a 32-bit place.
    pub(crate) fn follow_far(self, at: usize) -> Option<Self> {
        match self.u32(at)? {
            0 => None,
            place => self.from(usize::try_from(place).ok()?),
        }
    }
}

/// Where entry `index` of a list is that begins at `start` and has entries of `size` bytes.
pub(crate) fn entry(start: usize, index: usize, size: usize) -> Option<usize> {
    index.checked_mul(size)?.checked_add(start)
}

/// Reads one number after another.
#[derive(Debug)]
pub(crate) struct Cursor<'a> {
    bytes: Bytes<'a>,
    at: usize,
}

impl<'a> Cursor<'a> {
    pub(crate) const fn new(bytes: Bytes<'a>, at: usize) -> Self {
        Self { bytes, at }
    }

    pub(crate) fn skip(&mut self, count: usize) -> Option<()> {
        self.at = self.at.checked_add(count)?;
        Some(())
    }

    pub(crate) fn u8(&mut self) -> Option<u8> {
        let value = self.bytes.u8(self.at)?;
        self.skip(1)?;
        Some(value)
    }

    pub(crate) fn u16(&mut self) -> Option<u16> {
        let value = self.bytes.u16(self.at)?;
        self.skip(2)?;
        Some(value)
    }

    pub(crate) fn i16(&mut self) -> Option<i16> {
        self.u16().map(u16::cast_signed)
    }
}

/// The first of `count` entries for which `reached` says yes, by halving. `reached` says no for
/// some entries and then yes for all that follow; if a font breaks that order, the answer is some
/// entry or none, and never outside the list. `None` from `reached` is a read outside the font.
///
/// At most 32 steps for any count a font can hold (its file has at most 2²² bytes).
pub(crate) fn first(
    count: usize,
    mut reached: impl FnMut(usize) -> Option<bool>,
) -> Option<Option<usize>> {
    let (mut low, mut high) = (0, count);
    while low < high {
        // Between the two, and below `high`.
        let middle = low.checked_add(high.checked_sub(low)? / 2)?;
        if reached(middle)? {
            high = middle;
        } else {
            low = middle.checked_add(1)?;
        }
    }
    Some((low < count).then_some(low))
}
