//! Writes small made-up fonts for the tests of `intuence-font` and for its fuzz target (ADR-0024 X3
//! and X4; TASKS item 442). **Test only, never shipped.** It needs no font from outside, and it
//! shares no code with the reader. One session wrote both from the same pages, though, so a mistake
//! in reading those pages can be in both, and no test with these fonts would show it.
//!
//! [`Made::good`] is a font of nine simple drawings whose every number can be worked out by hand. A
//! test makes a bad font from it by changing one field: [`Made::set16`], or [`Made::table`] for
//! more.
//!
//! The layouts are those of Microsoft's OpenType specification 1.9.1, read 2026-12-23.
#![forbid(unsafe_code)]

use std::collections::BTreeMap;

/// How many units make the em square of [`Made::good`].
pub const UNITS: u16 = 1_000;

// The drawings of `Made::good`, by number.
pub const MISSING: u16 = 0;
pub const SPACE: u16 = 1;
pub const A: u16 = 2;
pub const V: u16 = 3;
pub const O: u16 = 4;
pub const E: u16 = 5;
pub const ACUTE: u16 = 6;
pub const E_ACUTE: u16 = 7;
pub const GRAVE: u16 = 8;

/// A font that is being made: its tables by name.
#[derive(Clone, Debug)]
pub struct Made {
    tables: BTreeMap<[u8; 4], Vec<u8>>,
}

/// One drawing, with its width and the left edge that `hmtx` gives it.
#[derive(Clone, Debug)]
pub struct Drawing {
    pub bytes: Vec<u8>,
    pub width: u16,
    pub edge: i16,
}

/// A point of a contour: x, y, and whether the outline passes through it.
pub type Dot = (i16, i16, bool);

impl Made {
    /// A font with these drawings and characters, and no placing rules. `list` is its list of
    /// characters: [`segments`] or [`groups`].
    pub fn new(drawings: &[Drawing], list: Vec<u8>, long_places: bool) -> Self {
        let mut outlines = Vec::new();
        let mut places = vec![0_usize];
        for drawing in drawings {
            outlines.extend(&drawing.bytes);
            // The short form of the places counts in twos, so each drawing is made even.
            outlines.resize(outlines.len().next_multiple_of(2), 0);
            places.push(outlines.len());
        }
        let count = u16::try_from(drawings.len()).expect("few drawings");

        let mut head = vec![0; 54];
        put16(&mut head, 0, 1);
        put16(&mut head, 12, 0x5F0F);
        put16(&mut head, 14, 0x3CF5);
        put16(&mut head, 18, UNITS);
        put16(&mut head, 50, long_places.into());
        let mut maxp = vec![0; 32];
        put16(&mut maxp, 0, 1);
        put16(&mut maxp, 4, count);
        let mut hhea = vec![0; 36];
        put16(&mut hhea, 0, 1);
        put16(&mut hhea, 4, 900);
        put16(&mut hhea, 6, (-250_i16).cast_unsigned());
        put16(&mut hhea, 8, 40);
        put16(&mut hhea, 34, count);
        let widths = drawings
            .iter()
            .flat_map(|drawing| [drawing.width, drawing.edge.cast_unsigned()]);
        let places: Vec<u8> = if long_places {
            places
                .iter()
                .flat_map(|&place| u32::try_from(place).expect("a small font").to_be_bytes())
                .collect()
        } else {
            words(
                places
                    .iter()
                    .map(|&place| u16::try_from(place / 2).expect("a small font")),
            )
        };
        // The Windows platform's number for all of Unicode, or for its first 65,536 characters.
        let encoding = if list.starts_with(&[0, 12]) { 10 } else { 1 };
        let mut cmap = words([0, 1, 3, encoding, 0, 12]);
        cmap.extend(list);

        let tables = [
            (*b"head", head),
            (*b"maxp", maxp),
            (*b"hhea", hhea),
            (*b"hmtx", words(widths)),
            (*b"loca", places),
            (*b"glyf", outlines),
            (*b"cmap", cmap),
        ];
        Self {
            tables: tables.into(),
        }
    }

    /// The good font.
    ///
    /// | Drawing | Character | What it is | Width |
    /// |---|---|---|---|
    /// | [`MISSING`] | none | a box | 500 |
    /// | [`SPACE`] | space | nothing | 250 |
    /// | [`A`], [`V`] | A, V | triangles | 600 |
    /// | [`O`] | o | four control points and no other; its left edge moves by 20 | 440 |
    /// | [`E`] | e | two straight sides and a curve | 440 |
    /// | [`ACUTE`], [`GRAVE`] | U+0301, U+0300 | small boxes | 0 |
    /// | [`E_ACUTE`] | é | [`E`] and [`ACUTE`], the second moved by (150, −50) | 440 |
    ///
    /// Its rules bring A and V together by 80, V and A by 70, and V and o by 40; and they set an
    /// acute on e, and a grave on an acute.
    pub fn good() -> Self {
        let mut font = Self::new(&drawings(), segments(&characters()), false);
        font.tables.insert(
            *b"GDEF",
            kinds(&[(2, 5, 1), (6, 6, 3), (7, 7, 1), (8, 8, 3)]),
        );
        font.tables.insert(*b"GPOS", good_rules());
        font
    }

    /// One table, to change it. It is made if the font has none of this name.
    pub fn table(&mut self, name: &[u8; 4]) -> &mut Vec<u8> {
        self.tables.entry(*name).or_default()
    }

    pub fn remove(&mut self, name: &[u8; 4]) {
        self.tables.remove(name);
    }

    /// Changes one 16-bit field of a table.
    #[must_use]
    pub fn set16(mut self, name: &[u8; 4], at: usize, value: u16) -> Self {
        put16(self.table(name), at, value);
        self
    }

    /// The font as a file. The tables stand in the order of their names, each from a place that 4
    /// divides. Their checksums are 0: the reader does not look at them.
    pub fn write(&self) -> Vec<u8> {
        let count = u16::try_from(self.tables.len()).expect("few tables");
        let mut file = words([1, 0, count, 0, 0, 0]);
        let mut place = 12 + 16 * self.tables.len();
        let mut bodies = Vec::new();
        for (name, table) in &self.tables {
            file.extend(name);
            for number in [0, place, table.len()] {
                file.extend(u32::try_from(number).expect("a small font").to_be_bytes());
            }
            bodies.extend(table);
            bodies.resize(bodies.len().next_multiple_of(4), 0);
            place = 12 + 16 * self.tables.len() + bodies.len();
        }
        file.extend(bodies);
        file
    }
}

/// The drawings of [`Made::good`].
pub fn drawings() -> Vec<Drawing> {
    let drawing = |bytes: Vec<u8>, width: u16, edge: i16| Drawing { bytes, width, edge };
    let accent = square(0, 500, 100);
    vec![
        drawing(square(50, 0, 400), 500, 50),
        drawing(Vec::new(), 250, 0),
        drawing(
            contours(&[&[(0, 0, true), (300, 700, true), (600, 0, true)]]),
            600,
            0,
        ),
        drawing(
            contours(&[&[(0, 700, true), (600, 700, true), (300, 0, true)]]),
            600,
            0,
        ),
        drawing(
            contours(&[&[
                (0, 0, false),
                (0, 400, false),
                (400, 400, false),
                (400, 0, false),
            ]]),
            440,
            20,
        ),
        drawing(
            contours(&[&[
                (0, 0, true),
                (0, 400, true),
                (400, 400, false),
                (400, 0, true),
            ]]),
            440,
            0,
        ),
        drawing(accent.clone(), 0, 0),
        drawing(
            parts(&[Part::moved(E, 0, 0), Part::moved(ACUTE, 150, -50)]),
            440,
            0,
        ),
        drawing(accent, 0, 0),
    ]
}

/// The characters of [`Made::good`], in order, with their drawings.
pub fn characters() -> Vec<(char, u16)> {
    vec![
        (' ', SPACE),
        ('A', A),
        ('V', V),
        ('e', E),
        ('o', O),
        ('é', E_ACUTE),
        ('\u{300}', GRAVE),
        ('\u{301}', ACUTE),
    ]
}

fn good_rules() -> Vec<u8> {
    let kerning = rule(
        2,
        // Accents are passed over.
        0x0008,
        &[
            pairs_by_list(&[(A, &[(V, -80)]), (V, &[(A, -70)])]),
            // The first table covers V too, but has nothing for V and o, so this one is asked.
            pairs_by_class(&[V], &[(O, O, 1)], &[&[0, -40]]),
        ],
    );
    let on_letters = rule(
        4,
        0,
        &[accents(
            &[(ACUTE, 0, 50, 500), (GRAVE, 0, 50, 500)],
            &[(E, &[Some((200, 450))])],
            1,
        )],
    );
    let on_accents = rule(
        6,
        0,
        &[accents(
            &[(ACUTE, 0, 50, 500), (GRAVE, 0, 50, 500)],
            &[(ACUTE, &[Some((50, 650))]), (GRAVE, &[Some((50, 650))])],
            1,
        )],
    );
    rules(
        *b"latn",
        &[(*b"kern", &[0]), (*b"mark", &[1]), (*b"mkmk", &[2])],
        &[kerning, on_letters, on_accents],
    )
}

/// Writes 16 bits.
pub fn put16(bytes: &mut [u8], at: usize, value: u16) {
    bytes[at..at + 2].copy_from_slice(&value.to_be_bytes());
}

/// 16-bit numbers as bytes.
pub fn words(numbers: impl IntoIterator<Item = u16>) -> Vec<u8> {
    numbers.into_iter().flat_map(u16::to_be_bytes).collect()
}

/// A structure and those it names. Each child goes to the end, and its place, counted from the
/// start of the structure, into the 16-bit field at the child's number.
pub fn with(
    mut structure: Vec<u8>,
    children: impl IntoIterator<Item = (usize, Vec<u8>)>,
) -> Vec<u8> {
    for (field, child) in children {
        let place = u16::try_from(structure.len()).expect("a small table");
        put16(&mut structure, field, place);
        structure.extend(child);
    }
    structure
}

fn length(count: usize) -> u16 {
    u16::try_from(count).expect("a short list")
}

/// A drawing with contours of its own. Every coordinate takes two bytes, unless it is the one
/// before it, which takes none.
pub fn contours(contours: &[&[Dot]]) -> Vec<u8> {
    let dots = || contours.iter().copied().flatten().copied();
    let range = |values: &mut dyn Iterator<Item = i16>| {
        values.fold(None, |range: Option<(i16, i16)>, value| {
            let (least, most) = range.unwrap_or((value, value));
            Some((least.min(value), most.max(value)))
        })
    };
    let (left, right) = range(&mut dots().map(|dot| dot.0)).unwrap_or_default();
    let (low, high) = range(&mut dots().map(|dot| dot.1)).unwrap_or_default();
    let mut bytes = words([length(contours.len())]);
    bytes.extend(words([left, low, right, high].map(i16::cast_unsigned)));
    let mut end = 0;
    for contour in contours {
        end += contour.len();
        bytes.extend(words([length(end - 1)]));
    }
    // No hinting instructions.
    bytes.extend([0, 0]);
    let (mut flags, mut across, mut up) = (Vec::new(), Vec::new(), Vec::new());
    let mut before = (0, 0);
    for (x, y, on) in dots() {
        let mut flag = u8::from(on);
        if x == before.0 {
            flag |= 0x10;
        } else {
            across.extend((x - before.0).to_be_bytes());
        }
        if y == before.1 {
            flag |= 0x20;
        } else {
            up.extend((y - before.1).to_be_bytes());
        }
        flags.push(flag);
        before = (x, y);
    }
    bytes.extend(flags);
    bytes.extend(across);
    bytes.extend(up);
    bytes
}

/// A box of `side` units, from its lower left corner.
pub fn square(x: i16, y: i16, side: i16) -> Vec<u8> {
    contours(&[&[
        (x, y, true),
        (x, y + side, true),
        (x + side, y + side, true),
        (x + side, y, true),
    ]])
}

/// One entry of a drawing that is made of parts.
#[derive(Clone, Debug)]
pub struct Part {
    pub number: u16,
    /// The flags beside "there are more", which [`parts`] sets.
    pub flags: u16,
    /// All that stands after the drawing's number.
    pub rest: Vec<u8>,
}

impl Part {
    /// A part that is moved, by two-byte distances.
    pub fn moved(number: u16, x: i16, y: i16) -> Self {
        Self {
            number,
            flags: 0x0003,
            rest: words([x, y].map(i16::cast_unsigned)),
        }
    }

    /// The same part, turned or scaled: `flag` says by how many numbers. They have 14 bits after
    /// the point.
    #[must_use]
    pub fn turned(mut self, flag: u16, numbers: &[i16]) -> Self {
        self.flags |= flag;
        self.rest
            .extend(words(numbers.iter().map(|n| n.cast_unsigned())));
        self
    }
}

/// A drawing that is made of parts.
pub fn parts(parts: &[Part]) -> Vec<u8> {
    let mut bytes = words([0xFFFF, 0, 0, 0, 0]);
    for (index, part) in parts.iter().enumerate() {
        let more = if index + 1 < parts.len() { 0x0020 } else { 0 };
        bytes.extend(words([part.flags | more, part.number]));
        bytes.extend(&part.rest);
    }
    bytes
}

/// A list of characters in form 4. Neighbours whose drawings are neighbours too share a segment.
pub fn segments(characters: &[(char, u16)]) -> Vec<u8> {
    let mut runs: Vec<(u16, u16, u16)> = Vec::new();
    for &(character, drawing) in characters {
        let code = u16::try_from(u32::from(character)).expect("one of the first 65,536");
        match runs.last_mut() {
            Some((start, end, first))
                if *end + 1 == code && *first + (code - *start) == drawing =>
            {
                *end = code;
            }
            _ => runs.push((code, code, drawing)),
        }
    }
    // The format ends the list with U+FFFF, which has no drawing.
    runs.push((0xFFFF, 0xFFFF, 0));
    let count = length(runs.len());
    let mut bytes = words([4, 16 + 8 * count, 0, 2 * count, 0, 0, 0]);
    bytes.extend(words(runs.iter().map(|run| run.1)));
    bytes.extend([0, 0]);
    bytes.extend(words(runs.iter().map(|run| run.0)));
    bytes.extend(words(runs.iter().map(|run| run.2.wrapping_sub(run.0))));
    bytes.extend(words(runs.iter().map(|_| 0)));
    bytes
}

/// A list of characters in form 4 with one segment that takes its drawings from a second table: the
/// characters from `start` on, with `drawings`, each raised by `more`.
pub fn segment_with_table(start: u16, drawings: &[u16], more: u16) -> Vec<u8> {
    let count = length(drawings.len());
    let mut bytes = words([4, 32 + 2 * count, 0, 4, 0, 0, 0]);
    bytes.extend(words([
        start + count - 1,
        0xFFFF,
        0,
        start,
        0xFFFF,
        more,
        1,
    ]));
    // The table begins right after the two segments' places: 4 bytes after the first of them.
    bytes.extend(words([4, 0]));
    bytes.extend(words(drawings.iter().copied()));
    bytes
}

/// A list of characters in form 12: groups of a first character, a last one and the first's
/// drawing.
pub fn groups(groups: &[(u32, u32, u32)]) -> Vec<u8> {
    let count = u32::try_from(groups.len()).expect("few groups");
    let mut bytes = words([12, 0]);
    for number in [16 + 12 * count, 0, count] {
        bytes.extend(number.to_be_bytes());
    }
    for &(start, end, drawing) in groups {
        for number in [start, end, drawing] {
            bytes.extend(number.to_be_bytes());
        }
    }
    bytes
}

/// A list of the drawings that a table is about, in order, one by one.
pub fn covers(drawings: &[u16]) -> Vec<u8> {
    words(
        [1, length(drawings.len())]
            .into_iter()
            .chain(drawings.iter().copied()),
    )
}

/// The same as ranges: a first drawing, a last one, and the first's place in the list.
pub fn covers_ranges(ranges: &[(u16, u16, u16)]) -> Vec<u8> {
    ranged(ranges)
}

/// Classes of drawings, as ranges: a first drawing, a last one, and their class.
pub fn classes(ranges: &[(u16, u16, u16)]) -> Vec<u8> {
    ranged(ranges)
}

fn ranged(ranges: &[(u16, u16, u16)]) -> Vec<u8> {
    let numbers = ranges
        .iter()
        .flat_map(|&(first, last, number)| [first, last, number]);
    words([2, length(ranges.len())].into_iter().chain(numbers))
}

/// Classes of drawings, one by one from drawing `first` on.
pub fn classes_from(first: u16, classes: &[u16]) -> Vec<u8> {
    words(
        [1, first, length(classes.len())]
            .into_iter()
            .chain(classes.iter().copied()),
    )
}

/// A table of kinds, `GDEF`: 1 for a letter, 3 for an accent.
pub fn kinds(ranges: &[(u16, u16, u16)]) -> Vec<u8> {
    with(words([1, 0, 0, 0, 0, 0]), [(4, classes(ranges))])
}

/// A pair table in form 1: for each left drawing, in order, the right ones, in order, and by how
/// much the left one's width changes.
pub fn pairs_by_list(pairs: &[(u16, &[(u16, i16)])]) -> Vec<u8> {
    let count = length(pairs.len());
    let mut head = words([1, 0, 0x0004, 0, count]);
    head.resize(10 + 2 * pairs.len(), 0);
    let left: Vec<u16> = pairs.iter().map(|pair| pair.0).collect();
    let lists = pairs.iter().enumerate().map(|(index, (_, right))| {
        let records = right
            .iter()
            .flat_map(|&(drawing, by)| [drawing, by.cast_unsigned()]);
        let list = words([length(right.len())].into_iter().chain(records));
        (10 + 2 * index, list)
    });
    with(head, [(2, covers(&left))].into_iter().chain(lists))
}

/// A pair table in form 2. All of `left` are in class 0. `by` has one row for each class of left
/// drawings, with one change of the width for each class of right ones.
pub fn pairs_by_class(left: &[u16], right: &[(u16, u16, u16)], by: &[&[i16]]) -> Vec<u8> {
    let columns = length(by[0].len());
    let mut head = words([2, 0, 0x0004, 0, 0, 0, length(by.len()), columns]);
    head.extend(words(
        by.iter().copied().flatten().map(|by| by.cast_unsigned()),
    ));
    with(
        head,
        [
            (2, covers(left)),
            (8, classes_from(left[0], &[0])),
            (10, classes(right)),
        ],
    )
}

/// The point at which two drawings meet.
fn point(x: i16, y: i16) -> Vec<u8> {
    words([1, x.cast_unsigned(), y.cast_unsigned()])
}

/// A drawing that carries accents, with a point, or none, for each class of accents.
pub type Under<'a> = (u16, &'a [Option<(i16, i16)>]);

/// A table of accents: each with its class and its point; and the drawings they go on, in order.
pub fn accents(marks: &[(u16, u16, i16, i16)], under: &[Under<'_>], classes: u16) -> Vec<u8> {
    let mut list = words([length(marks.len())]);
    list.extend(words(marks.iter().flat_map(|mark| [mark.1, 0])));
    let points = marks
        .iter()
        .enumerate()
        .map(|(index, mark)| (4 + 4 * index, point(mark.2, mark.3)));
    let list = with(list, points);

    let mut unders = words([length(under.len())]);
    unders.resize(2 + 2 * usize::from(classes) * under.len(), 0);
    let points = under
        .iter()
        .flat_map(|(_, points)| points.iter())
        .enumerate()
        .filter_map(|(index, at)| at.map(|(x, y)| (2 + 2 * index, point(x, y))));
    let unders = with(unders, points);

    let accents: Vec<u16> = marks.iter().map(|mark| mark.0).collect();
    let letters: Vec<u16> = under.iter().map(|under| under.0).collect();
    with(
        words([1, 0, 0, classes, 0, 0]),
        [
            (2, covers(&accents)),
            (4, covers(&letters)),
            (8, list),
            (10, unders),
        ],
    )
}

/// One rule: its form, which drawings it passes over, and its tables.
pub fn rule(form: u16, flags: u16, tables: &[Vec<u8>]) -> Vec<u8> {
    let mut head = words([form, flags, length(tables.len())]);
    head.resize(6 + 2 * tables.len(), 0);
    let tables = tables.iter().cloned().enumerate();
    with(head, tables.map(|(index, table)| (6 + 2 * index, table)))
}

/// The same rule, by way of form 9: "it stands elsewhere".
pub fn rule_elsewhere(form: u16, flags: u16, tables: &[Vec<u8>]) -> Vec<u8> {
    let tables: Vec<_> = tables
        .iter()
        .map(|table| {
            // The table begins right after the 8 bytes that say so.
            let mut elsewhere = words([1, form, 0, 8]);
            elsewhere.extend(table);
            elsewhere
        })
        .collect();
    rule(9, flags, &tables)
}

/// Structures with names: how many there are, then for each its name and its place.
fn by_name(list: impl Iterator<Item = ([u8; 4], Vec<u8>)>) -> Vec<u8> {
    let (names, bodies): (Vec<_>, Vec<_>) = list.unzip();
    let mut head = words([length(names.len())]);
    for name in names {
        head.extend(name);
        head.extend([0, 0]);
    }
    let bodies = bodies.into_iter().enumerate();
    with(head, bodies.map(|(index, body)| (6 + 6 * index, body)))
}

/// A feature: its name, and the numbers of its rules.
pub type Feature<'a> = ([u8; 4], &'a [u16]);

/// A script: its name, and the numbers of the features it uses.
pub type Script<'a> = ([u8; 4], &'a [u16]);

/// A table of rules, `GPOS`, with one script that uses all of the features.
pub fn rules(script: [u8; 4], features: &[Feature<'_>], list: &[Vec<u8>]) -> Vec<u8> {
    let all: Vec<u16> = (0..length(features.len())).collect();
    rules_by_script(&[(script, &all)], features, list)
}

/// A table of rules, `GPOS`, for several scripts, in the order of their names.
pub fn rules_by_script(
    scripts: &[Script<'_>],
    features: &[Feature<'_>],
    list: &[Vec<u8>],
) -> Vec<u8> {
    let counted = |head: &[u16], numbers: &[u16]| {
        let count = [length(numbers.len())];
        words([head, &count, numbers].concat())
    };
    let scripts = by_name(scripts.iter().map(|&(name, uses)| {
        // Language 0 of the script: no feature that is required, and then these.
        let language = counted(&[0, 0xFFFF], uses);
        (name, with(words([0, 0]), [(0, language)]))
    }));
    let named = by_name(
        features
            .iter()
            .map(|&(name, rules)| (name, counted(&[0], rules))),
    );

    let mut rules = words([length(list.len())]);
    rules.resize(2 + 2 * list.len(), 0);
    let bodies = list.iter().cloned().enumerate();
    let rules = with(rules, bodies.map(|(index, rule)| (2 + 2 * index, rule)));
    with(
        words([1, 0, 0, 0, 0]),
        [(4, scripts), (6, named), (8, rules)],
    )
}
