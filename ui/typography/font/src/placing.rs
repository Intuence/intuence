//! Where the drawings of a line go: their widths, kerning, and accents over their letters. The
//! tables are `hmtx`, `GPOS` and `GDEF` (OpenType 1.9.1, with "OpenType Layout Common Table
//! Formats").
//!
//! The rules are those the font gives for Latin letters, or for any script if it has none for
//! Latin: its `kern`, `mark` and `mkmk` features, and the one feature it may require. This version
//! knows three forms of rule: the distance between a pair of drawings, an accent on a letter, and
//! an accent on an accent. A rule of another form is left out, and [`Placing`] counts it.
//!
//! A wrong table of rules does not refuse the font: the text is then set without kerning and
//! accents, and [`Placing`] says why. A rule that turns out to be wrong only when it is used moves
//! nothing.

use crate::bytes::{Bytes, entry, first};
use crate::{Font, GDEF, GPOS, Glyph, Refusal, Tag, TooMuchWork, pay};

#[cfg(test)]
mod release;
#[cfg(test)]
pub(crate) mod slowly;

/// The most rules that are used.
const MAX_RULES: usize = 32;
/// The most scripts, and the most features of one script, that are looked at.
const MAX_LISTED: u16 = 256;
/// Every drawing keeps at least one part in this many of its own width, whatever a rule for pairs
/// says (ADR-0024 T9). So the line never moves back, and no letter's place lies on the one before
/// it. That holds for the places alone: a drawing can still reach past its own width.
const KEPT: u16 = 2;
/// "No feature" in the place of a feature's number.
const NONE: u16 = 0xFFFF;

const LATIN: Tag = Tag(*b"latn");
const ANY_SCRIPT: Tag = Tag(*b"DFLT");
const KERN: Tag = Tag(*b"kern");
const MARK: Tag = Tag(*b"mark");
const MARK_ON_MARK: Tag = Tag(*b"mkmk");

// The forms of rule.
const PAIR: u16 = 2;
const ACCENT_ON_LETTER: u16 = 4;
const ACCENT_ON_ACCENT: u16 = 6;
const ELSEWHERE: u16 = 9;

// Which numbers a pair table has for a drawing: shifts to the side and up, and the distance.
const SHIFTS: u16 = 0x0003;
const DISTANCE: u16 = 0x0004;

// What kind of drawing `GDEF` says one is.
const LETTER: u16 = 1;
const JOINED_LETTERS: u16 = 2;
const ACCENT: u16 = 3;

// Which drawings a rule passes over.
const PASS_LETTERS: u16 = 0x0002;
const PASS_JOINED: u16 = 0x0004;
const PASS_ACCENTS: u16 = 0x0008;
const ONLY_THIS_SET: u16 = 0x0010;
const ONLY_THIS_CLASS: u16 = 0xFF00;

/// One drawing in a line, and where it goes. All lengths are in font units.
///
/// What is an accent is the caller's to say, from the character, and never the font's: a font can
/// call any letter an accent. Only an accent is drawn away from its place in the line, so for every
/// other drawing `x` and `y` are 0 (ADR-0024 T9).
///
/// A character that the caller leaves undrawn on purpose, such as a joiner, does not belong in the
/// line: an accent after it would find it, and not the letter before it.
#[derive(Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
pub struct Placed {
    pub glyph: Glyph,
    /// Whether its character is an accent: of the general category `Mn` or `Me`.
    pub accent: bool,
    /// Its own width, before any rule. If that is 0, the next letter would lie on this one, so the
    /// caller draws a box, unless this one is an accent (ADR-0024 T9).
    pub width: u16,
    /// How far the line moves on after it: at least half of its own width.
    pub advance: i32,
    /// How far to the right of its place in the line it is drawn.
    pub x: i32,
    /// How far above the line.
    pub y: i32,
    /// How many drawings before this one the one is that it sits on. 0: on none.
    back: usize,
    /// How far its place in the line is from that of the last letter: 0 for a letter itself.
    along: i32,
}

// A width and a place tell a letter nearly as well as its drawing's number does.
prints_its_name_alone!(Placed);

/// A program keeps one for each drawing of the lines that it places, so its size is part of the
/// program's memory.
const _: () = assert!(size_of::<Placed>() == 32);

impl Placed {
    /// Room for a drawing, with nothing in it yet. Each of its fields is 0, so a static that holds
    /// only these takes no room in the program's file.
    ///
    /// It stands for no letter: its drawing is the font's own "missing" one, number 0, which
    /// [`Font::glyph`] never gives. [`Font::outline`] refuses it, so the caller draws a box there and
    /// never the font's drawing. [`Font::place`] does not ask, and gives it that drawing's width. So
    /// the program still counts the places it has filled, and hands on no more.
    pub const EMPTY: Self = Self::new(Glyph(0), false);

    /// A drawing that [`Font::place`] has not placed yet. `accent` says whether its character is
    /// one: of the general category `Mn` or `Me`.
    pub const fn new(glyph: Glyph, accent: bool) -> Self {
        Self {
            glyph,
            accent,
            width: 0,
            advance: 0,
            x: 0,
            y: 0,
            back: 0,
            along: 0,
        }
    }
}

/// What the font's placing rules are to this reader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placing {
    /// How many rules are used.
    pub used: usize,
    /// How many the font has beside them: of a form that this reader does not know, or wrong in
    /// themselves, such as one that names a set of accents which is not there.
    pub left_out: usize,
    /// Why none is used, if the tables are wrong.
    pub wrong: Option<Refusal>,
}

/// The placing rules of a font.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Rules<'a> {
    /// The font's list of rules.
    list: Bytes<'a>,
    /// The numbers of the ones to use, in the order of that list, each once.
    chosen: [u16; MAX_RULES],
    count: usize,
    /// From `GDEF`: the kind of each drawing, the class of each accent, and sets of accents.
    kinds: Option<Bytes<'a>>,
    accent_classes: Option<Bytes<'a>>,
    accent_sets: Option<Bytes<'a>>,
}

impl Font<'_> {
    /// Whether the font's rules for kerning and accents are used.
    pub fn placing(&self) -> Placing {
        match &self.rules {
            Ok(rules) => {
                let used = rules
                    .numbers()
                    .iter()
                    .filter(|&&number| {
                        rules.rule(number).is_some_and(|rule| {
                            let known = [PAIR, ACCENT_ON_LETTER, ACCENT_ON_ACCENT];
                            form(rule).is_some_and(|form| known.contains(&form))
                                && rules.passes(rule).is_some()
                        })
                    })
                    // `count` would check for 2^64 of them, and panic.
                    .fold(0_usize, |used, _| used.saturating_add(1));
                Placing {
                    used,
                    left_out: rules.count.saturating_sub(used),
                    wrong: None,
                }
            }
            Err(wrong) => Placing {
                used: 0,
                left_out: 0,
                wrong: Some(*wrong),
            },
        }
    }

    /// Places the drawings of one line, which runs from left to right. The line never moves back:
    /// kerning changes how far away the next drawing stands and nothing else, and it can take at
    /// most half of a drawing's own width away.
    ///
    /// It takes one from `steps` for each drawing or table of rules that it looks at, and at least
    /// one for each call, so no text can cause calls that its limit does not see. With one font, the
    /// steps grow no faster than the line, whatever is in it. If they run out, the drawings stand
    /// side by side by their own widths, without kerning and without the font's places for accents,
    /// and the counter is empty. They can still be drawn, from the count for drawing (ADR-0024 T9).
    /// So a counter of 0 asks for just that, also for a line that was placed before.
    pub fn place(&self, line: &mut [Placed], steps: &mut u32) -> Result<(), TooMuchWork> {
        self.plain(line);
        pay(steps, line.len().max(1))?;
        let Ok(rules) = &self.rules else {
            return Ok(());
        };
        let done = rules.place(line, steps);
        if done.is_err() {
            self.plain(line);
        }
        done
    }

    fn plain(&self, line: &mut [Placed]) {
        for placed in line {
            let width = self.width(placed.glyph.0).map_or(0, |(width, _)| width);
            *placed = Placed {
                width,
                advance: width.into(),
                ..Placed::new(placed.glyph, placed.accent)
            };
        }
    }
}

impl<'a> Rules<'a> {
    pub(crate) fn open(gpos: Option<Bytes<'a>>, gdef: Option<Bytes<'a>>) -> Result<Self, Refusal> {
        let mut rules = Self {
            list: Bytes::NONE,
            chosen: [0; MAX_RULES],
            count: 0,
            kinds: None,
            accent_classes: None,
            accent_sets: None,
        };
        if let Some(gdef) = gdef {
            if gdef.u16(0) != Some(1) {
                return Err(Refusal::WrongField(GDEF));
            }
            rules.kinds = gdef.follow(4);
            rules.accent_classes = gdef.follow(10);
            // The sets came with version 1.2.
            if gdef.u16(2).is_some_and(|minor| minor >= 2) {
                rules.accent_sets = gdef.follow(12);
            }
        }
        if let Some(gpos) = gpos {
            if gpos.u16(0) != Some(1) {
                return Err(Refusal::WrongField(GPOS));
            }
            rules.choose(gpos).ok_or(Refusal::WrongField(GPOS))?;
            // "Elsewhere" is followed once. A rule that says it twice is wrong.
            let mut forms = rules
                .numbers()
                .iter()
                .map(|&number| rules.rule(number).and_then(form));
            if forms.any(|form| form == Some(ELSEWHERE)) {
                return Err(Refusal::RuleLeadsOn);
            }
        }
        Ok(rules)
    }

    /// Finds the numbers of the rules to use, or `None` if the way to them is wrong.
    fn choose(&mut self, gpos: Bytes<'a>) -> Option<()> {
        let scripts = gpos.follow(4)?;
        let features = gpos.follow(6)?;
        self.list = gpos.follow(8)?;

        let mut script = None;
        for index in 0..usize::from(listed(scripts.u16(0)?)?) {
            let at = entry(2, index, 6)?;
            let name = Tag(scripts.u32(at)?.to_be_bytes());
            if name == LATIN || (name == ANY_SCRIPT && script.is_none()) {
                script = Some(scripts.follow(at.checked_add(4)?)?);
            }
            if name == LATIN {
                break;
            }
        }
        let Some(script) = script else {
            return Some(());
        };
        if script.u16(0)? == 0 {
            // Nothing for a language that the script does not name.
            return Some(());
        }
        let language = script.follow(0)?;
        match language.u16(2)? {
            NONE => {}
            required => self.take(features, required, true)?,
        }
        for index in 0..usize::from(listed(language.u16(4)?)?) {
            self.take(features, language.u16(entry(6, index, 2)?)?, false)?;
        }
        Some(())
    }

    /// Takes the rules of feature `number`, if it is required or one of the three this reader uses.
    fn take(&mut self, features: Bytes<'a>, number: u16, required: bool) -> Option<()> {
        if number >= features.u16(0)? {
            return None;
        }
        let at = entry(2, number.into(), 6)?;
        let name = Tag(features.u32(at)?.to_be_bytes());
        if !required && !matches!(name, KERN | MARK | MARK_ON_MARK) {
            return Some(());
        }
        let feature = features.follow(at.checked_add(4)?)?;
        let count = usize::from(feature.u16(2)?);
        if count > MAX_RULES {
            return None;
        }
        for index in 0..count {
            let rule = feature.u16(entry(4, index, 2)?)?;
            if rule >= self.list.u16(0)? {
                return None;
            }
            if !self.numbers().contains(&rule) {
                // It goes to its place in the order, and those after it each move on by one. So no line
                // has to put them in order.
                let mut next = rule;
                for place in self.chosen.get_mut(..self.count)? {
                    if next < *place {
                        core::mem::swap(place, &mut next);
                    }
                }
                *self.chosen.get_mut(self.count)? = next;
                self.count = self.count.checked_add(1)?;
            }
        }
        Some(())
    }

    fn numbers(&self) -> &[u16] {
        self.chosen.get(..self.count).unwrap_or_default()
    }

    fn rule(&self, number: u16) -> Option<Bytes<'a>> {
        self.list.follow(entry(2, number.into(), 2)?)
    }

    fn place(&self, line: &mut [Placed], steps: &mut u32) -> Result<(), TooMuchWork> {
        // The format has the rules used in the order of the font's list, each over the whole line,
        // whatever feature they came from. They are kept in that order.
        for &number in self.numbers() {
            let Some(rule) = self.rule(number) else {
                continue;
            };
            let Some(passes) = self.passes(rule) else {
                continue;
            };
            match form(rule) {
                Some(PAIR) => pairs(rule, passes, line, steps)?,
                Some(form @ (ACCENT_ON_LETTER | ACCENT_ON_ACCENT)) => {
                    accents(rule, form, passes, line, steps)?;
                }
                _ => {}
            }
        }
        settle(line, steps)
    }

    /// Which drawings `rule` passes over.
    fn passes(&self, rule: Bytes<'a>) -> Option<Passes<'a>> {
        let flags = rule.u16(2)?;
        let only = if flags & ONLY_THIS_SET == 0 {
            None
        } else {
            // The set's number stands after the rule's tables, and the sets' places have 4 bytes.
            let number = rule.u16(entry(6, rule.u16(4)?.into(), 2)?)?;
            let sets = self.accent_sets?;
            if sets.u16(0)? != 1 || number >= sets.u16(2)? {
                return None;
            }
            Some(sets.follow_far(entry(4, number.into(), 4)?)?)
        };
        Some(Passes {
            flags,
            only,
            kinds: self.kinds,
            accent_classes: self.accent_classes,
        })
    }
}

/// `count`, if this reader looks at that many.
fn listed(count: u16) -> Option<u16> {
    (count <= MAX_LISTED).then_some(count)
}

/// The form of a rule, seen through "elsewhere", which only says that the rule's tables are
/// further away than a short place can tell.
fn form(rule: Bytes<'_>) -> Option<u16> {
    match rule.u16(0)? {
        ELSEWHERE => table(rule, 0).map(|(form, _)| form),
        form => Some(form),
    }
}

/// Table `index` of a rule, with its form.
fn table(rule: Bytes<'_>, index: usize) -> Option<(u16, Bytes<'_>)> {
    let table = rule.follow(entry(6, index, 2)?)?;
    match rule.u16(0)? {
        ELSEWHERE if table.u16(0)? == 1 => Some((table.u16(2)?, table.follow_far(4)?)),
        ELSEWHERE => None,
        form => Some((form, table)),
    }
}

/// What the first table of `rule` that has something for it says.
fn search<'a, T>(
    rule: Bytes<'a>,
    form: u16,
    steps: &mut u32,
    read: impl Fn(Bytes<'a>) -> Option<T>,
) -> Result<Option<T>, TooMuchWork> {
    for index in 0..usize::from(rule.u16(4).unwrap_or(0)) {
        pay(steps, 1)?;
        let found = table(rule, index)
            .filter(|&(its, _)| its == form)
            .and_then(|(_, table)| read(table));
        if found.is_some() {
            return Ok(found);
        }
    }
    Ok(None)
}

/// The drawings that a rule does not see.
#[derive(Clone, Copy, Debug)]
struct Passes<'a> {
    flags: u16,
    /// The only accents it sees, if it names them.
    only: Option<Bytes<'a>>,
    kinds: Option<Bytes<'a>>,
    accent_classes: Option<Bytes<'a>>,
}

impl Passes<'_> {
    /// Without a table of kinds, every drawing is of none.
    fn kind(self, glyph: Glyph) -> u16 {
        self.kinds
            .and_then(|kinds| class(kinds, glyph))
            .unwrap_or(0)
    }

    fn over(self, glyph: Glyph) -> bool {
        let has = |flag: u16| self.flags & flag != 0;
        match self.kind(glyph) {
            LETTER => has(PASS_LETTERS),
            JOINED_LETTERS => has(PASS_JOINED),
            // The first of the three that the font asks for is the one that holds.
            ACCENT if has(PASS_ACCENTS) => true,
            ACCENT if has(ONLY_THIS_SET) => {
                self.only.and_then(|only| covered(only, glyph)).is_none()
            }
            ACCENT if has(ONLY_THIS_CLASS) => {
                let its = self
                    .accent_classes
                    .and_then(|classes| class(classes, glyph))
                    .unwrap_or(0);
                its != self.flags >> 8
            }
            _ => false,
        }
    }
}

/// The first drawing from `from` on that a rule sees.
fn next(
    line: &[Placed],
    from: usize,
    passes: Passes<'_>,
    steps: &mut u32,
) -> Result<Option<usize>, TooMuchWork> {
    // `enumerate` would check for 2^64 of them, and panic. The numbers begin at `from` themselves, so
    // that nothing is walked over that is not paid for.
    let rest = line.get(from..).unwrap_or_default();
    for (index, placed) in (from..line.len()).zip(rest) {
        pay(steps, 1)?;
        if !passes.over(placed.glyph) {
            return Ok(Some(index));
        }
    }
    Ok(None)
}

/// A pair rule, over the whole line.
fn pairs(
    rule: Bytes<'_>,
    passes: Passes<'_>,
    line: &mut [Placed],
    steps: &mut u32,
) -> Result<(), TooMuchWork> {
    let mut from = 0;
    while let Some(left) = next(line, from, passes, steps)? {
        let Some(right) = next(line, left.saturating_add(1), passes, steps)? else {
            break;
        };
        from = right;
        let glyph = |index: usize| line.get(index).map(|placed| placed.glyph);
        let Some((a, b)) = glyph(left).zip(glyph(right)) else {
            break;
        };
        if let Some((change, second)) = search(rule, PAIR, steps, |table| pair(table, a, b))? {
            for (index, change) in [(left, change), (right, second.unwrap_or(0))] {
                if let Some(placed) = line.get_mut(index) {
                    placed.advance = placed.advance.saturating_add(change);
                }
            }
            if second.is_some() {
                // A pair that also says something of its second drawing has used it up.
                from = right.saturating_add(1);
            }
        }
    }
    Ok(())
}

/// How many numbers a pair table has for one drawing, if they are of `form`: one for each bit.
fn numbers(form: u16) -> Option<usize> {
    // The upper byte is reserved.
    (form & 0xFF00 == 0)
        .then_some(form.count_ones())?
        .try_into()
        .ok()
}

/// How the numbers of `form` change the distance from one drawing to the next.
///
/// They stand in the order of their bits. The shifts to the side and up come first, and are passed
/// over: they would draw a letter away from its place, and so over another one (ADR-0024 T9). What
/// comes after the distance is not looked at: the height of a column, and corrections for single
/// sizes.
fn distance(change: Bytes<'_>, form: u16) -> Option<i32> {
    if form & DISTANCE == 0 {
        return Some(0);
    }
    let shifts = numbers(form & SHIFTS)?;
    change.i16(entry(0, shifts, 2)?).map(i32::from)
}

/// What a pair table says about `left` and `right`: the change of the first one's distance, and
/// that of the second one's, if the table says anything of the second.
fn pair(table: Bytes<'_>, left: Glyph, right: Glyph) -> Option<(i32, Option<i32>)> {
    let place = covered(table.follow(2)?, left)?;
    let (form_a, form_b) = (table.u16(4)?, table.u16(6)?);
    let (a, b) = (numbers(form_a)?, numbers(form_b)?);
    let size = entry(0, a.checked_add(b)?, 2)?;
    let changes = match table.u16(0)? {
        // For each left drawing, a list of right ones.
        1 => {
            if place >= usize::from(table.u16(8)?) {
                return None;
            }
            let list = table.follow(entry(10, place, 2)?)?;
            let size = size.checked_add(2)?;
            let at = first(list.u16(0)?.into(), |index| {
                Some(list.u16(entry(2, index, size)?)? >= right.0)
            })??;
            let record = list.part(entry(2, at, size)?, size)?;
            if record.u16(0)? != right.0 {
                return None;
            }
            record.from(2)?
        }
        // For each class of left drawings, one change for each class of right ones. A right
        // drawing in no class is in class 0, so this table always has something for a left one
        // that it covers, though it may be nothing but zeros.
        2 => {
            let row = class(table.follow(8)?, left)?;
            let column = class(table.follow(10)?, right)?;
            let (rows, columns) = (table.u16(12)?, table.u16(14)?);
            if row >= rows || column >= columns {
                return None;
            }
            let row = entry(16, row.into(), size.checked_mul(columns.into())?)?;
            table.part(entry(row, column.into(), size)?, size)?
        }
        _ => return None,
    };
    let second = match form_b {
        0 => None,
        form => Some(distance(changes.from(entry(0, a, 2)?)?, form)?),
    };
    Some((distance(changes, form_a)?, second))
}

/// A rule for accents, over the whole line: each is set on the letter before it, or on the accent
/// before it. Whatever the font says of a letter, it is not moved, and no accent passes over it to
/// one further back (ADR-0024 T9).
///
/// The line is walked once, and what the next accent can stand on is kept on the way. To look for it
/// backwards from each accent would cost steps by the square of the accents on one letter, and a
/// text can have as many of those as it likes.
fn accents(
    rule: Bytes<'_>,
    form: u16,
    passes: Passes<'_>,
    line: &mut [Placed],
    steps: &mut u32,
) -> Result<(), TooMuchWork> {
    let mut under: Option<(usize, Glyph)> = None;
    // The numbers come from a range, since `enumerate` could panic, as in `next`.
    for (index, this) in (0..line.len()).zip(line) {
        pay(steps, 1)?;
        let glyph = this.glyph;
        let seen = !passes.over(glyph);
        if seen
            && this.accent
            && let Some((at, below)) = under
            && let Some((x, y)) = search(rule, form, steps, |table| meet(table, glyph, below))?
        {
            this.x = x;
            this.y = y;
            this.back = index.saturating_sub(at);
        }
        // A letter carries all the accents after it, so a rule for letters passes over the other
        // accents, and a rule for accents over those that it does not see.
        if !this.accent || (seen && form == ACCENT_ON_ACCENT) {
            under = Some((index, glyph));
        }
    }
    Ok(())
}

/// How far an accent moves, from the place of the drawing under it, so that the two meet at the
/// points that the table gives for them.
fn meet(table: Bytes<'_>, accent: Glyph, under: Glyph) -> Option<(i32, i32)> {
    if table.u16(0)? != 1 {
        return None;
    }
    let accent = covered(table.follow(2)?, accent)?;
    let under = covered(table.follow(4)?, under)?;
    let classes = table.u16(6)?;
    let accents = table.follow(8)?;
    let unders = table.follow(10)?;
    if accent >= usize::from(accents.u16(0)?) || under >= usize::from(unders.u16(0)?) {
        return None;
    }
    let record = entry(2, accent, 4)?;
    let class = accents.u16(record)?;
    if class >= classes {
        return None;
    }
    let (x, y) = point(accents.follow(record.checked_add(2)?)?)?;
    // One place for each class. A letter can have none for a class.
    let row = entry(2, under, entry(0, classes.into(), 2)?)?;
    let (to_x, to_y) = point(unders.follow(entry(row, class.into(), 2)?)?)?;
    Some((to_x.saturating_sub(x), to_y.saturating_sub(y)))
}

/// A point that a table of accents names. The second and third forms add corrections that need
/// hinting, which this reader does not do.
fn point(anchor: Bytes<'_>) -> Option<(i32, i32)> {
    if !(1..=3).contains(&anchor.u16(0)?) {
        return None;
    }
    Some((anchor.i16(2)?.into(), anchor.i16(4)?.into()))
}

/// Leaves every drawing the least part of its own width, so that no letter's place lies on the one
/// before it. Then every width in the line is known, and each accent goes where it belongs: from its
/// own place, back over all that lies between, to the place of the drawing it sits on.
///
/// What lies between is not added up for each accent, for the same reason as in [`accents`]. Each
/// drawing keeps how far it stands from the last letter, and the difference of two is what lies
/// between them. The one that an accent sits on is never before that letter.
///
/// At 2³¹ units from the letter that sum stands still, and an accent past there can land elsewhere.
/// It takes nearly 2,000 accents on one letter to come so far, in a font that gives them the greatest
/// width there is and moves them apart as far as it can.
fn settle(line: &mut [Placed], steps: &mut u32) -> Result<(), TooMuchWork> {
    let mut along: i32 = 0;
    for index in 0..line.len() {
        pay(steps, 1)?;
        let Some((before, [placed, ..])) = line.split_at_mut_checked(index) else {
            break;
        };
        if !placed.accent {
            along = 0;
        }
        placed.along = along;
        let least = placed.width.div_ceil(KEPT);
        placed.advance = placed.advance.max(least.into());
        along = along.saturating_add(placed.advance);
        // With a `back` of 0 there is none: the drawing itself is not among those before it.
        let under = index
            .checked_sub(placed.back)
            .and_then(|under| before.get(under));
        if let Some(under) = under {
            // It comes first in the line, so its own place is settled.
            let between = placed.along.saturating_sub(under.along);
            placed.x = placed.x.saturating_add(under.x).saturating_sub(between);
            placed.y = placed.y.saturating_add(under.y);
        }
    }
    Ok(())
}

/// The place of `glyph` in a list of drawings that a table is about.
fn covered(list: Bytes<'_>, glyph: Glyph) -> Option<usize> {
    let count = list.u16(2)?.into();
    match list.u16(0)? {
        1 => {
            let at = first(count, |index| {
                Some(list.u16(entry(4, index, 2)?)? >= glyph.0)
            })??;
            (list.u16(entry(4, at, 2)?)? == glyph.0).then_some(at)
        }
        2 => {
            let (along, place) = range(list, count, glyph)?;
            usize::from(place).checked_add(along.into())
        }
        _ => None,
    }
}

/// The class of `glyph`, which is 0 if the table does not name it.
fn class(table: Bytes<'_>, glyph: Glyph) -> Option<u16> {
    match table.u16(0)? {
        1 => {
            let along = glyph.0.checked_sub(table.u16(2)?);
            match along.filter(|&along| table.u16(4).is_some_and(|count| along < count)) {
                Some(along) => table.u16(entry(6, along.into(), 2)?),
                None => Some(0),
            }
        }
        2 => {
            let count = table.u16(2)?.into();
            Some(range(table, count, glyph).map_or(0, |(_, class)| class))
        }
        _ => None,
    }
}

/// How far `glyph` is along the range that holds it, and that range's number. Each range has a
/// first drawing, a last one and a number.
fn range(table: Bytes<'_>, count: usize, glyph: Glyph) -> Option<(u16, u16)> {
    let field = |index, field: usize| table.u16(entry(entry(4, index, 6)?, field, 2)?);
    let index = first(count, |index| Some(field(index, 1)? >= glyph.0))??;
    let along = glyph.0.checked_sub(field(index, 0)?)?;
    Some((along, field(index, 2)?))
}
