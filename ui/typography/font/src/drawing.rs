//! The outline of one drawing: the `loca` and `glyf` tables (OpenType 1.9.1).
//!
//! A drawing is made of closed contours of points, or of parts, which are other drawings, each
//! moved and perhaps turned or scaled. All its points are read into the caller's memory first, and
//! only then are its lines and curves given out, so a flawed drawing never comes out in part.
//!
//! Three things are the reader's own choice, because nothing here is fitted to a grid of pixels:
//! a part's place is not rounded to whole pixels where the font asks for that; the imaginary
//! points that the format adds for hinting place nothing; and a part cannot lend its width to the
//! whole, which always has the one in `hmtx`.
//!
//! Parts are walked with a fixed list of [`MAX_DEPTH`] places. No function here calls itself.

use crate::bytes::{Bytes, Cursor, entry};
use crate::{Font, Glyph, MAX_DEPTH, MAX_PARTS, MAX_POINTS, Placed, TooMuchWork, pay};
use core::ops::RangeInclusive;

/// Places in an outline are whole numbers of this fraction of a font unit (ADR-0024 T8).
pub const UNIT: i32 = 64;
/// Where a point may be: as far out as the format's own 16-bit numbers reach. It is asked again
/// after every part, so no later sum can leave 32 bits.
const REACH: RangeInclusive<i32> = -32_768 * UNIT..=32_767 * UNIT;

/// Where the box of a drawing has its left edge.
const BOX_LEFT: usize = 2;
/// The points begin after the number of contours and the drawing's box.
const AFTER_HEADER: usize = 10;

// A point's flags.
const ON_CURVE: u8 = 0x01;
const X_SHORT: u8 = 0x02;
const Y_SHORT: u8 = 0x04;
const REPEAT: u8 = 0x08;
const X_SAME: u8 = 0x10;
const Y_SAME: u8 = 0x20;

// A part's flags.
const WORDS: u16 = 0x0001;
const BY_DISTANCE: u16 = 0x0002;
const ONE_SCALE: u16 = 0x0008;
const MORE: u16 = 0x0020;
const TWO_SCALES: u16 = 0x0040;
const FOUR_NUMBERS: u16 = 0x0080;
const DISTANCE_SCALED: u16 = 0x0800;
const DISTANCE_NOT_SCALED: u16 = 0x1000;

/// What is wrong with one drawing. The font around it can still be used, and the caller draws a
/// box in this one's place (ADR-0024 T2 (f)).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flaw {
    /// Its bytes are not wholly in the font, or end before the drawing does.
    CutShort,
    /// Its contours do not follow one another.
    ContoursNotInOrder,
    /// More points than [`MAX_POINTS`].
    TooManyPoints,
    /// More points than the caller has room for.
    NoRoom,
    /// More parts than [`MAX_PARTS`], counted over all depths.
    TooManyParts,
    /// Parts inside parts, deeper than [`MAX_DEPTH`]. A drawing that contains itself ends here.
    TooDeep,
    /// A part is a drawing that the font does not have.
    PartMissing,
    /// A part's place is given by a point that is not there.
    PartNotPlaced,
    /// A part is turned in two ways at once.
    PartTurnedTwice,
    /// A point is further out than the format can say.
    TooFar,
    /// The steps it was given are used up.
    TooMuchWork,
    /// Drawing 0, the font's own "missing" one. No character has it, so it comes from a place that
    /// nobody filled: [`Placed::EMPTY`].
    Unfilled,
}

impl From<TooMuchWork> for Flaw {
    fn from(_: TooMuchWork) -> Self {
        Self::TooMuchWork
    }
}

/// A place in an outline, in 64ths of a font unit. `y` grows upwards.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

prints_its_name_alone!(Point);

/// One piece of a closed contour. Each begins where the one before it ended.
#[derive(Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
pub enum Piece {
    /// A straight line: from, to.
    Line(Point, Point),
    /// A quadratic curve: from, its control point, to.
    Curve(Point, Point, Point),
}

prints_its_name_alone!(Piece);

/// A box that holds the whole of an outline.
#[derive(Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
pub struct Extent {
    pub least: Point,
    pub most: Point,
}

prints_its_name_alone!(Extent);

/// Room for one point of an outline.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
pub struct Spot {
    at: Point,
    flags: u8,
    /// The contour ends here.
    last: bool,
}

prints_its_name_alone!(Spot);

/// The caller's memory for the most points is 120,000 bytes (ADR-0024 T9).
const _: () = assert!(size_of::<Spot>() == 12);

impl Spot {
    /// Room for a point, with nothing in it yet. Each of its fields is 0, so a static that holds
    /// only these takes no room in the program's file.
    pub const EMPTY: Self = Self {
        at: Point { x: 0, y: 0 },
        flags: 0,
        last: false,
    };

    const fn on_curve(self) -> bool {
        self.flags & ON_CURVE != 0
    }
}

/// The outline of one drawing, read whole.
#[derive(Clone, Copy)]
#[cfg_attr(test, derive(Debug))]
pub struct Outline<'r> {
    spots: &'r [Spot],
}

prints_its_name_alone!(Outline<'_>);

impl Outline<'_> {
    /// The box around all its points, control points too, or `None` if the drawing is empty. That
    /// is right for a space, and for a character that the text engine leaves undrawn on purpose.
    /// For any other the caller draws a box, so that no letter is left out silently (ADR-0024 T9).
    pub fn extent(&self) -> Option<Extent> {
        let start = self.spots.first()?.at;
        let start = Extent {
            least: start,
            most: start,
        };
        Some(self.spots.iter().fold(start, |so_far, spot| Extent {
            least: Point {
                x: so_far.least.x.min(spot.at.x),
                y: so_far.least.y.min(spot.at.y),
            },
            most: Point {
                x: so_far.most.x.max(spot.at.x),
                y: so_far.most.y.max(spot.at.y),
            },
        }))
    }

    /// Its points as the font has them, contour by contour: each place, and whether the point is on
    /// the curve or a control point. For a tool that compares this reader with another one.
    pub fn contours(&self) -> impl Iterator<Item = impl Iterator<Item = (Point, bool)>> {
        self.spots
            .split_inclusive(|spot| spot.last)
            .map(|contour| contour.iter().map(|spot| (spot.at, spot.on_curve())))
    }

    /// Gives out its lines and curves, contour by contour: at most one for each point, and one
    /// more for each contour.
    pub fn pieces(&self, mut each: impl FnMut(Piece)) {
        for contour in self.spots.split_inclusive(|spot| spot.last) {
            pieces(contour, &mut each);
        }
    }
}

impl Font<'_> {
    /// Whether the font has nothing at all to draw for `glyph`: no bytes, or no contour of its own. A
    /// layout can ask that before anything is drawn. It reads three numbers at most, so it needs
    /// neither steps nor room.
    ///
    /// **`false` promises nothing.** Two kinds of drawing show only when [`Font::outline`] reads them:
    /// one whose parts are all empty, and a flawed one. So whoever draws still needs a box for an
    /// outline that is empty, and for a [`Flaw`] (ADR-0024 T9).
    ///
    /// The font's own "missing" drawing counts as nothing, whatever the font has there, since
    /// [`Font::outline`] refuses it.
    pub fn draws_nothing(&self, glyph: Glyph) -> bool {
        if glyph == Placed::EMPTY.glyph {
            return true;
        }
        match self.drawing(glyph.0) {
            Ok(Some(drawing)) => drawing.i16(0) == Some(0),
            Ok(None) => true,
            Err(_) => false,
        }
    }

    /// Reads the outline of `glyph` into `room`, or says what is wrong with it. With
    /// [`MAX_POINTS`] places in `room`, no drawing is refused for want of it.
    ///
    /// It takes one from `steps` for each drawing it looks up, for each point it reads, and for
    /// each point that a part moves.
    ///
    /// The font's own "missing" drawing is refused before anything is read or paid for: a font could
    /// make it look like a letter, and a place that nobody filled has to show as a box.
    pub fn outline<'r>(
        &self,
        glyph: Glyph,
        room: &'r mut [Spot],
        steps: &mut u32,
    ) -> Result<Outline<'r>, Flaw> {
        if glyph == Placed::EMPTY.glyph {
            return Err(Flaw::Unfilled);
        }
        self.numbered(glyph.0, room, steps)
    }

    /// The outline of drawing `number`, whichever it is.
    pub(crate) fn numbered<'r>(
        &self,
        number: u16,
        room: &'r mut [Spot],
        steps: &mut u32,
    ) -> Result<Outline<'r>, Flaw> {
        let mut points = Points {
            font: self,
            spots: room,
            used: 0,
            parts: 0,
            steps,
        };
        points.read(number)?;
        let Points { spots, used, .. } = points;
        let spots = spots.get_mut(..used).ok_or(Flaw::NoRoom)?;
        if !self.edges_agree && !spots.is_empty() {
            // The left edge stands where `hmtx` has it, and the outline's own is in its box.
            let (_, edge) = self.width(number).ok_or(Flaw::CutShort)?;
            let own = self
                .drawing(number)?
                .and_then(|drawing| drawing.i16(BOX_LEFT))
                .ok_or(Flaw::CutShort)?;
            let aside = i32::from(edge).saturating_sub(own.into());
            shift(spots, aside.saturating_mul(UNIT), 0)?;
        }
        Ok(Outline { spots })
    }

    /// The bytes of drawing `number`, or `None` if it is empty.
    fn drawing(&self, number: u16) -> Result<Option<Bytes<'_>>, Flaw> {
        if number >= self.glyphs {
            return Err(Flaw::PartMissing);
        }
        let place = |index: usize| {
            if self.long_places {
                usize::try_from(self.places.u32(entry(0, index, 4)?)?).ok()
            } else {
                // The short form counts in twos.
                usize::from(self.places.u16(entry(0, index, 2)?)?).checked_mul(2)
            }
        };
        let index = usize::from(number);
        let start = place(index).ok_or(Flaw::CutShort)?;
        let end = index.checked_add(1).and_then(place).ok_or(Flaw::CutShort)?;
        if start == end {
            return Ok(None);
        }
        end.checked_sub(start)
            .and_then(|length| self.outlines.part(start, length))
            .ok_or(Flaw::CutShort)
            .map(Some)
    }
}

/// The points read so far.
struct Points<'f, 'a, 'r, 's> {
    font: &'f Font<'a>,
    spots: &'r mut [Spot],
    used: usize,
    parts: usize,
    steps: &'s mut u32,
}

/// A drawing made of parts, of which one is being read.
struct Level<'f> {
    /// Where its entries go on.
    cursor: Cursor<'f>,
    /// Where its own points begin.
    own: usize,
    /// The part that is being read, and where that one's points begin.
    part: Part,
    new: usize,
}

impl<'f> Points<'f, '_, '_, '_> {
    /// Reads the points of drawing `number`, and of all its parts.
    fn read(&mut self, mut number: u16) -> Result<(), Flaw> {
        let mut levels: [Option<Level<'f>>; MAX_DEPTH] = [const { None }; MAX_DEPTH];
        let mut depth: usize = 0;
        loop {
            if let Some(mut cursor) = self.begin(number)? {
                // Made of parts: the first of them comes next, one level deeper.
                let level = levels.get_mut(depth).ok_or(Flaw::TooDeep)?;
                let part = self.part(&mut cursor)?;
                number = part.number;
                *level = Some(Level {
                    cursor,
                    own: self.used,
                    part,
                    new: self.used,
                });
                depth = depth.saturating_add(1);
                continue;
            }
            // The drawing is whole. If it is a part, it goes to its place, and the next part comes.
            // If it was the last one, the drawing around it is whole too.
            loop {
                let Some(above) = depth.checked_sub(1) else {
                    return Ok(());
                };
                let level = levels
                    .get_mut(above)
                    .and_then(Option::as_mut)
                    .ok_or(Flaw::TooDeep)?;
                self.set(level)?;
                if level.part.more {
                    level.part = self.part(&mut level.cursor)?;
                    level.new = self.used;
                    number = level.part.number;
                    break;
                }
                depth = above;
            }
        }
    }

    /// Reads the points of drawing `number`, if it has contours of its own. If it is made of
    /// parts, gives back where they begin.
    fn begin(&mut self, number: u16) -> Result<Option<Cursor<'f>>, Flaw> {
        pay(self.steps, 1)?;
        let Some(drawing) = self.font.drawing(number)? else {
            return Ok(None);
        };
        // Less than 0 says that it is made of parts.
        let contours = drawing.i16(0).ok_or(Flaw::CutShort)?;
        let Ok(contours) = usize::try_from(contours) else {
            return Ok(Some(Cursor::new(drawing, AFTER_HEADER)));
        };
        let Some(before_last) = contours.checked_sub(1) else {
            return Ok(None);
        };
        // The last contour's end says how many points there are.
        let count = entry(AFTER_HEADER, before_last, 2)
            .and_then(|at| drawing.u16(at))
            .and_then(|last| usize::from(last).checked_add(1))
            .ok_or(Flaw::CutShort)?;
        let end = self
            .used
            .checked_add(count)
            .filter(|&end| end <= MAX_POINTS)
            .ok_or(Flaw::TooManyPoints)?;
        pay(self.steps, count)?;
        let spots = self.spots.get_mut(self.used..end).ok_or(Flaw::NoRoom)?;
        spots.fill(Spot::default());
        read_points(drawing, contours, spots)?;
        self.used = end;
        Ok(None)
    }

    /// Reads the next entry of a drawing that is made of parts.
    fn part(&mut self, cursor: &mut Cursor<'f>) -> Result<Part, Flaw> {
        self.parts = self
            .parts
            .checked_add(1)
            .filter(|&parts| parts <= MAX_PARTS)
            .ok_or(Flaw::TooManyParts)?;
        Part::read(cursor).ok_or(Flaw::CutShort)?
    }

    /// Turns and moves the points of the part that was just read.
    fn set(&mut self, level: &Level<'_>) -> Result<(), Flaw> {
        let spots = self
            .spots
            .get_mut(level.own..self.used)
            .ok_or(Flaw::NoRoom)?;
        let (before, added) = level
            .new
            .checked_sub(level.own)
            .and_then(|count| spots.split_at_mut_checked(count))
            .ok_or(Flaw::NoRoom)?;
        pay(self.steps, added.len())?;
        let part = &level.part;
        if let Some(turn) = part.turn {
            for spot in added.iter_mut() {
                spot.at = turn.point(spot.at)?;
            }
        }
        let way = match (part.place, part.turn) {
            (Place::Distance(way), Some(turn)) if part.distance_scaled => turn.point(way)?,
            (Place::Distance(way), _) => way,
            (Place::Points { whole, part }, _) => {
                let to = before.get(whole).ok_or(Flaw::PartNotPlaced)?.at;
                let from = added.get(part).ok_or(Flaw::PartNotPlaced)?.at;
                Point {
                    x: to.x.saturating_sub(from.x),
                    y: to.y.saturating_sub(from.y),
                }
            }
        };
        shift(added, way.x, way.y)
    }
}

/// Reads the points of a drawing with contours of its own into `spots`, which has exactly as many
/// as the last contour's end says.
fn read_points(drawing: Bytes<'_>, contours: usize, spots: &mut [Spot]) -> Result<(), Flaw> {
    let mut cursor = Cursor::new(drawing, AFTER_HEADER);
    let mut before: Option<u16> = None;
    // The ends grow, so this runs at most once for each point before it stops.
    for _ in 0..contours {
        let end = cursor.u16().ok_or(Flaw::CutShort)?;
        if before.is_some_and(|before| end <= before) {
            return Err(Flaw::ContoursNotInOrder);
        }
        before = Some(end);
        spots
            .get_mut(usize::from(end))
            .ok_or(Flaw::ContoursNotInOrder)?
            .last = true;
    }
    // The hinting instructions are passed over (ADR-0024 T2 (d)).
    let instructions = cursor.u16().ok_or(Flaw::CutShort)?;
    cursor.skip(instructions.into()).ok_or(Flaw::CutShort)?;

    let mut flags: u8 = 0;
    let mut again: u8 = 0;
    for spot in spots.iter_mut() {
        if let Some(less) = again.checked_sub(1) {
            again = less;
        } else {
            flags = cursor.u8().ok_or(Flaw::CutShort)?;
            if flags & REPEAT != 0 {
                again = cursor.u8().ok_or(Flaw::CutShort)?;
            }
        }
        spot.flags = flags;
    }
    // Every x, then every y, each as the distance from the point before it.
    let mut x: i32 = 0;
    for spot in spots.iter_mut() {
        let step = distance(&mut cursor, spot.flags, X_SHORT, X_SAME).ok_or(Flaw::CutShort)?;
        x = near(x.saturating_add(step))?;
        spot.at.x = x;
    }
    let mut y: i32 = 0;
    for spot in spots.iter_mut() {
        let step = distance(&mut cursor, spot.flags, Y_SHORT, Y_SAME).ok_or(Flaw::CutShort)?;
        y = near(y.saturating_add(step))?;
        spot.at.y = y;
    }
    Ok(())
}

/// One step along one axis: a byte whose sign stands in the flags, nothing at all, or two bytes.
fn distance(cursor: &mut Cursor<'_>, flags: u8, short: u8, same: u8) -> Option<i32> {
    let step = match (flags & short != 0, flags & same != 0) {
        (true, true) => i32::from(cursor.u8()?),
        (true, false) => 0_i32.saturating_sub(cursor.u8()?.into()),
        (false, true) => 0,
        (false, false) => i32::from(cursor.i16()?),
    };
    step.checked_mul(UNIT)
}

/// `value`, if a point can be there.
fn near(value: i32) -> Result<i32, Flaw> {
    if REACH.contains(&value) {
        Ok(value)
    } else {
        Err(Flaw::TooFar)
    }
}

/// Moves points.
fn shift(spots: &mut [Spot], x: i32, y: i32) -> Result<(), Flaw> {
    for spot in spots {
        spot.at = Point {
            x: near(spot.at.x.saturating_add(x))?,
            y: near(spot.at.y.saturating_add(y))?,
        };
    }
    Ok(())
}

/// How a part is scaled and turned: four numbers with 14 bits after the point.
#[derive(Clone, Copy)]
struct Turn {
    x_from_x: i16,
    y_from_x: i16,
    x_from_y: i16,
    y_from_y: i16,
}

impl Turn {
    fn point(self, at: Point) -> Result<Point, Flaw> {
        // Each product is below 2³⁷, so nothing here reaches the end of 64 bits.
        let along = |from_x: i16, from_y: i16| {
            let x = i64::from(from_x).saturating_mul(at.x.into());
            let y = i64::from(from_y).saturating_mul(at.y.into());
            // The nearest whole number, and the higher one of two that are as near.
            let sum = x.saturating_add(y).saturating_add(1 << 13) >> 14;
            near(i32::try_from(sum).map_err(|_| Flaw::TooFar)?)
        };
        Ok(Point {
            x: along(self.x_from_x, self.x_from_y)?,
            y: along(self.y_from_x, self.y_from_y)?,
        })
    }
}

/// Where a part goes.
#[derive(Clone, Copy)]
enum Place {
    /// So far from where it would be by itself.
    Distance(Point),
    /// So that one of its points meets one of the points that the whole has already.
    Points { whole: usize, part: usize },
}

/// One entry of a drawing that is made of parts. It holds a drawing's number, so nothing prints it.
#[derive(Clone, Copy)]
struct Part {
    number: u16,
    place: Place,
    turn: Option<Turn>,
    distance_scaled: bool,
    more: bool,
}

impl Part {
    /// Reads one entry, or `None` if the drawing's bytes end first.
    fn read(cursor: &mut Cursor<'_>) -> Option<Result<Self, Flaw>> {
        let flags = cursor.u16()?;
        let has = |flag: u16| flags & flag != 0;
        let number = cursor.u16()?;
        let place = match (has(BY_DISTANCE), has(WORDS)) {
            (true, true) => Place::Distance(whole_units(cursor.i16()?, cursor.i16()?)),
            (true, false) => Place::Distance(whole_units(
                cursor.u8()?.cast_signed().into(),
                cursor.u8()?.cast_signed().into(),
            )),
            (false, true) => Place::Points {
                whole: cursor.u16()?.into(),
                part: cursor.u16()?.into(),
            },
            (false, false) => Place::Points {
                whole: cursor.u8()?.into(),
                part: cursor.u8()?.into(),
            },
        };
        let turn = match flags & (ONE_SCALE | TWO_SCALES | FOUR_NUMBERS) {
            0 => None,
            ONE_SCALE => {
                let both = cursor.i16()?;
                Some(Turn {
                    x_from_x: both,
                    y_from_x: 0,
                    x_from_y: 0,
                    y_from_y: both,
                })
            }
            TWO_SCALES => Some(Turn {
                x_from_x: cursor.i16()?,
                y_from_x: 0,
                x_from_y: 0,
                y_from_y: cursor.i16()?,
            }),
            FOUR_NUMBERS => Some(Turn {
                x_from_x: cursor.i16()?,
                y_from_x: cursor.i16()?,
                x_from_y: cursor.i16()?,
                y_from_y: cursor.i16()?,
            }),
            _ => return Some(Err(Flaw::PartTurnedTwice)),
        };
        Some(Ok(Self {
            number,
            place,
            turn,
            // With both flags the font is wrong, and the format says to do as with neither.
            distance_scaled: has(DISTANCE_SCALED) && !has(DISTANCE_NOT_SCALED),
            more: has(MORE),
        }))
    }
}

/// A place given in whole font units.
fn whole_units(x: i16, y: i16) -> Point {
    Point {
        x: i32::from(x).saturating_mul(UNIT),
        y: i32::from(y).saturating_mul(UNIT),
    }
}

/// Gives out the pieces of one closed contour.
fn pieces(contour: &[Spot], each: &mut impl FnMut(Piece)) {
    let (Some(first), Some(last)) = (contour.first(), contour.last()) else {
        return;
    };
    // Between two control points in a row, the curve has a point halfway (Apple's TrueType
    // Reference Manual, chapter 1). The contour is closed, so its last and first points are in a
    // row too.
    let start = if last.on_curve() {
        last.at
    } else if first.on_curve() {
        first.at
    } else {
        halfway(last.at, first.at)
    };
    let mut from = start;
    let mut control: Option<Point> = None;
    let mut give = |from: Point, control: Option<Point>, to: Point| match control {
        Some(control) => each(Piece::Curve(from, control, to)),
        None if from != to => each(Piece::Line(from, to)),
        None => {}
    };
    for spot in contour {
        if spot.on_curve() {
            give(from, control.take(), spot.at);
            from = spot.at;
        } else if let Some(before) = control.replace(spot.at) {
            let middle = halfway(before, spot.at);
            give(from, Some(before), middle);
            from = middle;
        }
    }
    if control.is_some() {
        give(from, control, start);
    }
}

fn halfway(a: Point, b: Point) -> Point {
    Point {
        x: i32::midpoint(a.x, b.x),
        y: i32::midpoint(a.y, b.y),
    }
}
