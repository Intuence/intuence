//! Reads one font file with TrueType outlines (CLAUDE.md §51; ADR-0024 T2, T4 steps 6 and 7, T9):
//! which drawing a character has, how far each drawing moves the line on, kerning and accents, and
//! the outline of a drawing. It is the only code in the tree that knows the format's bytes, so it
//! can be replaced as a whole (owner item 628).
//!
//! **Sources:** Microsoft's OpenType specification 1.9.1, read 2026-12-23 page by page; and Apple's
//! TrueType Reference Manual, chapter 1, for one thing the first leaves out: between two control
//! points in a row the curve has a point halfway (`drawing.rs`). No font code of any project was
//! read.
//!
//! **A font is untrusted input.** Every byte is read through one checked function, every place,
//! count and depth is checked before it is used, every loop runs over a bounded count, no function
//! calls itself, nothing here can panic, and there is no `unsafe`. A font that cannot be used is
//! refused with a [`Refusal`]. One wrong drawing in a font that is otherwise good gives a [`Flaw`]
//! when it is asked for, and the font stays usable. A flawed drawing never comes out in part.
//!
//! **Work is counted, never timed.** [`Font::place`] and [`Font::outline`] take their steps from a
//! counter of the caller's, and refuse when it is used up. ADR-0024 T9 has one count for the layout
//! of a text and another for drawing it, which goes from the outlines on into the filler.
//! [`Font::open`] is not counted: it reads each table's fixed fields and the list of characters
//! once, and no more of the file. [`Font::glyph`] is one search by halving, and
//! [`Font::draws_nothing`] reads three numbers at most.
//!
//! **What is not read:** hinting instructions (ADR-0024 T2 (d)), ligatures and other exchanged
//! drawings (`GSUB`), variations, colours, bitmaps, the old `kern` table, placing rules that look
//! at more than two drawings, and the tables' own checksums, which stop no attacker.
//!
//! The caller gives all working memory. There is no global state.
#![cfg_attr(not(test), no_std)]
#![cfg_attr(
    not(test),
    deny(
        clippy::panic,
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects,
        clippy::unreachable,
        clippy::todo,
        clippy::unimplemented,
        clippy::cast_possible_truncation
    )
)]
#![forbid(unsafe_code)]

/// For a type that tells a letter: by the number of its drawing, by its shape, or by a length of
/// it. Whoever has the font can read typed words back from those. So it prints its name and nothing
/// that it holds (ADR-0024's table of threats). In this crate's own tests such a type prints
/// everything, since a failure there has to say what was wrong. `tests/printed.rs` sees it as a
/// program does.
macro_rules! prints_its_name_alone {
    ($name:ident $(<$life:lifetime>)?) => {
        #[cfg(not(test))]
        impl core::fmt::Debug for $name $(<$life>)? {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str(stringify!($name))
            }
        }
    };
}

mod bytes;
mod characters;
mod drawing;
mod placing;
#[cfg(kani)]
mod proofs;
#[cfg(test)]
mod tests;

use bytes::{Bytes, entry};
use characters::Characters;
use core::fmt;
use placing::Rules;

pub use drawing::{Extent, Flaw, Outline, Piece, Point, Spot, UNIT};
pub use placing::{Placed, Placing};

/// The largest font file that is read (ADR-0024 T9).
pub const MAX_FILE: usize = 4 * 1024 * 1024;
/// The most tables a font may have.
pub const MAX_TABLES: u16 = 64;
/// How deep parts may stand inside parts (ADR-0024 T9).
pub const MAX_DEPTH: usize = 8;
/// The most parts in one drawing, counted over all its depths.
pub const MAX_PARTS: usize = 256;
/// The most points in one drawing (ADR-0024 T9).
pub const MAX_POINTS: usize = 10_000;

/// The name of a table: four letters.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Tag(pub [u8; 4]);

/// The name, if all of it can be printed. A [`Refusal`] can carry a name out of the font's own list of
/// tables, and there a font can put any four bytes: nothing else of it reaches whoever prints one.
impl fmt::Debug for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `write!` would bring in code that can panic, as far as the compiler can tell.
        let name = core::str::from_utf8(&self.0)
            .ok()
            .filter(|name| name.bytes().all(|byte| matches!(byte, b' '..=b'~')));
        f.write_str(name.unwrap_or("????"))
    }
}

pub(crate) const HEAD: Tag = Tag(*b"head");
pub(crate) const MAXP: Tag = Tag(*b"maxp");
pub(crate) const HHEA: Tag = Tag(*b"hhea");
pub(crate) const HMTX: Tag = Tag(*b"hmtx");
pub(crate) const CMAP: Tag = Tag(*b"cmap");
pub(crate) const LOCA: Tag = Tag(*b"loca");
pub(crate) const GLYF: Tag = Tag(*b"glyf");
pub(crate) const OS2: Tag = Tag(*b"OS/2");
pub(crate) const GPOS: Tag = Tag(*b"GPOS");
pub(crate) const GDEF: Tag = Tag(*b"GDEF");

/// Why a font is refused, or, in [`Placing`], why its placing rules are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The file is larger than [`MAX_FILE`].
    TooLarge,
    /// Not one font with TrueType outlines: another kind of outline, a collection of fonts, or no
    /// font at all.
    NotThisKind,
    /// The list of tables is longer than [`MAX_TABLES`], or the file cuts it short.
    Directory,
    /// This table's name does not come after the one before it, so it may be there twice.
    DirectoryNotInOrder(Tag),
    /// This table is not wholly in the file.
    OutsideFile(Tag),
    /// The font has no such table, and cannot be used without it.
    Missing(Tag),
    /// This table is too small for what it says it holds.
    TooSmall(Tag),
    /// A field of this table has a value that the format does not allow, or that is past a limit
    /// of this reader.
    WrongField(Tag),
    /// The em square has fewer than 16 units or more than 16,384.
    Units,
    /// The font has no drawing at all.
    NoDrawings,
    /// No drawing has a width of its own, or more have one than there are drawings.
    Widths,
    /// The places of the drawings are in neither of the two forms.
    FormOfPlaces,
    /// No list of characters in Unicode, in one of the two forms this reader knows.
    NoCharacters,
    /// The list of characters is not in order, so it cannot be searched.
    CharactersNotInOrder,
    /// A placing rule says that it stands elsewhere, and the one there says so again.
    RuleLeadsOn,
}

/// The steps that a call was given are used up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooMuchWork;

/// Takes `count` from `steps`. If there are not so many left, none are, so that every later call
/// with the same counter refuses at once.
pub(crate) fn pay(steps: &mut u32, count: usize) -> Result<(), TooMuchWork> {
    let left = u32::try_from(count)
        .ok()
        .and_then(|count| steps.checked_sub(count));
    *steps = left.unwrap_or(0);
    left.map(|_| ()).ok_or(TooMuchWork)
}

/// One of the font's drawings. Only [`Font::glyph`] makes one, and only for a drawing the font has.
/// Beside those there is the one in [`Placed::EMPTY`], number 0, which it never gives and
/// [`Font::outline`] refuses.
#[derive(Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
pub struct Glyph(u16);

prints_its_name_alone!(Glyph);

/// The font's own measures, in its units.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Measures {
    /// How many units make the em square, whose side is the font's size: 16 to 16,384.
    pub units: u16,
    /// How far a line reaches above the line the letters stand on.
    pub above: i32,
    /// How far it reaches below, as a positive number.
    pub below: i32,
    /// The gap that the font asks for between two lines.
    pub gap: i32,
}

/// A font that can be read. It borrows the file's bytes and copies none of them.
#[derive(Clone, Copy, Debug)]
pub struct Font<'a> {
    measures: Measures,
    /// How many drawings the font has: 1 or more.
    glyphs: u16,
    characters: Characters<'a>,
    /// `hmtx`, and how many of its entries have a width of their own: 1 or more.
    widths: Bytes<'a>,
    own_widths: u16,
    /// `loca`, and whether its entries have 4 bytes in place of 2.
    places: Bytes<'a>,
    long_places: bool,
    outlines: Bytes<'a>,
    /// The font says that each drawing's left edge is where its outline has it.
    edges_agree: bool,
    rules: Result<Rules<'a>, Refusal>,
}

/// The tables that the reader uses, as the directory names them.
#[derive(Clone, Copy, Debug, Default)]
struct Tables<'a> {
    head: Option<Bytes<'a>>,
    maxp: Option<Bytes<'a>>,
    hhea: Option<Bytes<'a>>,
    hmtx: Option<Bytes<'a>>,
    cmap: Option<Bytes<'a>>,
    loca: Option<Bytes<'a>>,
    glyf: Option<Bytes<'a>>,
    os2: Option<Bytes<'a>>,
    gpos: Option<Bytes<'a>>,
    gdef: Option<Bytes<'a>>,
}

impl<'a> Tables<'a> {
    fn read(file: Bytes<'a>) -> Result<Self, Refusal> {
        // Version 1.0 is the one with TrueType outlines.
        if file.u32(0) != Some(0x0001_0000) {
            return Err(Refusal::NotThisKind);
        }
        let count = file
            .u16(4)
            .filter(|&count| count <= MAX_TABLES)
            .ok_or(Refusal::Directory)?;
        let mut tables = Self::default();
        let mut before: Option<Tag> = None;
        for index in 0..usize::from(count) {
            // The three fields after the count help a search and can lie, so they are not read.
            let record = entry(12, index, 16)
                .and_then(|at| file.part(at, 16))
                .ok_or(Refusal::Directory)?;
            let name = record.u32(0).ok_or(Refusal::Directory)?;
            let tag = Tag(name.to_be_bytes());
            if before.is_some_and(|before| tag <= before) {
                return Err(Refusal::DirectoryNotInOrder(tag));
            }
            before = Some(tag);
            let field = |at| record.u32(at).and_then(|value| usize::try_from(value).ok());
            let table = field(8)
                .zip(field(12))
                .and_then(|(at, length)| file.part(at, length))
                .ok_or(Refusal::OutsideFile(tag))?;
            let slot = match tag {
                HEAD => &mut tables.head,
                MAXP => &mut tables.maxp,
                HHEA => &mut tables.hhea,
                HMTX => &mut tables.hmtx,
                CMAP => &mut tables.cmap,
                LOCA => &mut tables.loca,
                GLYF => &mut tables.glyf,
                OS2 => &mut tables.os2,
                GPOS => &mut tables.gpos,
                GDEF => &mut tables.gdef,
                _ => continue,
            };
            *slot = Some(table);
        }
        Ok(tables)
    }
}

impl<'a> Font<'a> {
    /// Opens a font from a file's bytes: an *opened font* in ADR-0024's words (T2 (c)). That it is
    /// one of the release's own fonts is for the text engine to say, not for this crate.
    ///
    /// **The bytes must not change while the font is in use.** What is checked here is relied on
    /// later. Safe Rust holds a program to that for its own memory. A font that several programs
    /// share must therefore lie in memory that none of them, and nobody else, can write.
    pub fn open(file: &'a [u8]) -> Result<Self, Refusal> {
        if file.len() > MAX_FILE {
            return Err(Refusal::TooLarge);
        }
        let tables = Tables::read(Bytes::new(file))?;

        let head = needed(HEAD, tables.head, 54)?;
        let wrong = Refusal::WrongField(HEAD);
        check(HEAD, head.u16(0), |major| major == 1, wrong)?;
        check(HEAD, head.u32(12), |magic| magic == 0x5F0F_3CF5, wrong)?;
        // Bit 1: the left edge in `hmtx` is the outline's own.
        let edges_agree = check(HEAD, head.u16(16), |_| true, wrong)? & 2 != 0;
        let units = check(
            HEAD,
            head.u16(18),
            |units| (16..=16_384).contains(&units),
            Refusal::Units,
        )?;
        let form = check(HEAD, head.u16(50), |form| form <= 1, Refusal::FormOfPlaces)?;
        let long_places = form == 1;
        check(HEAD, head.u16(52), |form| form == 0, wrong)?;

        let maxp = needed(MAXP, tables.maxp, 32)?;
        let wrong = Refusal::WrongField(MAXP);
        check(MAXP, maxp.u32(0), |version| version == 0x0001_0000, wrong)?;
        let glyphs = check(MAXP, maxp.u16(4), |count| count > 0, Refusal::NoDrawings)?;

        let hhea = needed(HHEA, tables.hhea, 36)?;
        let wrong = Refusal::WrongField(HHEA);
        check(HHEA, hhea.u16(0), |major| major == 1, wrong)?;
        check(HHEA, hhea.u16(32), |form| form == 0, wrong)?;
        let own_widths = check(
            HHEA,
            hhea.u16(34),
            |own| (1..=glyphs).contains(&own),
            Refusal::Widths,
        )?;

        // Four bytes for each drawing with a width of its own, and two for each other one.
        let others = glyphs.saturating_sub(own_widths);
        let size = entry(0, own_widths.into(), 4)
            .and_then(|own| entry(own, others.into(), 2))
            .ok_or(Refusal::TooSmall(HMTX))?;
        let widths = needed(HMTX, tables.hmtx, size)?;

        // One place for each drawing, and one more for the end of the last.
        let each = if long_places { 4 } else { 2 };
        let size = entry(each, glyphs.into(), each).ok_or(Refusal::TooSmall(LOCA))?;
        let places = needed(LOCA, tables.loca, size)?;

        Ok(Self {
            measures: measures(units, hhea, tables.os2)?,
            glyphs,
            characters: Characters::open(needed(CMAP, tables.cmap, 4)?)?,
            widths,
            own_widths,
            places,
            long_places,
            outlines: needed(GLYF, tables.glyf, 0)?,
            edges_agree,
            rules: Rules::open(tables.gpos, tables.gdef),
        })
    }

    pub const fn measures(&self) -> Measures {
        self.measures
    }

    /// The font's drawing for a character, or `None`: the caller then draws a box of its own
    /// (ADR-0024 T2 (f)). The font's own "missing" drawing, number 0, is never given, because a
    /// font could make it look like a letter.
    pub fn glyph(&self, character: char) -> Option<Glyph> {
        self.characters
            .drawing(character)
            .filter(|&number| number < self.glyphs)
            .map(Glyph)
    }

    /// How far drawing `number` moves the line on, and where its left edge is.
    fn width(&self, number: u16) -> Option<(u16, i16)> {
        // Every drawing past the last one with a width of its own has that one's width.
        let last = self.own_widths.saturating_sub(1);
        let width = self.widths.u16(entry(0, number.min(last).into(), 4)?)?;
        let edge = match number.checked_sub(self.own_widths) {
            None => entry(2, number.into(), 4)?,
            Some(other) => entry(entry(0, self.own_widths.into(), 4)?, other.into(), 2)?,
        };
        Some((width, self.widths.i16(edge)?))
    }
}

/// A table that the font must have, with at least `size` bytes.
fn needed(tag: Tag, table: Option<Bytes<'_>>, size: usize) -> Result<Bytes<'_>, Refusal> {
    let table = table.ok_or(Refusal::Missing(tag))?;
    if table.len() < size {
        return Err(Refusal::TooSmall(tag));
    }
    Ok(table)
}

/// The value of a field of table `tag`, if it is one that is allowed.
fn check<T: Copy>(
    tag: Tag,
    value: Option<T>,
    allowed: impl Fn(T) -> bool,
    refusal: Refusal,
) -> Result<T, Refusal> {
    let value = value.ok_or(Refusal::TooSmall(tag))?;
    if allowed(value) {
        Ok(value)
    } else {
        Err(refusal)
    }
}

/// The line's heights: those of `OS/2` if the font has them and asks for them, else `hhea`'s.
fn measures(units: u16, hhea: Bytes<'_>, os2: Option<Bytes<'_>>) -> Result<Measures, Refusal> {
    let mut from = (hhea, HHEA, 4);
    if let Some(os2) = os2 {
        let version = os2.u16(0).ok_or(Refusal::TooSmall(OS2))?;
        // From version 4 on, bit 7 of the field at 62 asks for the heights at 68.
        if version >= 4 {
            let os2 = needed(OS2, Some(os2), 78)?;
            if os2.u16(62).ok_or(Refusal::TooSmall(OS2))? & 0x80 != 0 {
                from = (os2, OS2, 68);
            }
        }
    }
    let (table, tag, start) = from;
    let height = |index| {
        entry(start, index, 2)
            .and_then(|at| table.i16(at))
            .map(i32::from)
            .ok_or(Refusal::TooSmall(tag))
    };
    Ok(Measures {
        units,
        above: height(0)?,
        // In the file, down is negative.
        below: 0_i32.saturating_sub(height(1)?),
        gap: height(2)?,
    })
}
