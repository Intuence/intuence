//! The font's reader (`intuence-font`) and the filler (`intuence-outline`), each fed directly
//! (ADR-0024 X4; TASKS item 442).
//!
//! **The font target.** Any bytes are opened as a font. If they are one, a fixed text is set in it
//! and its drawings are filled at 16 pixels, as the text engine will do it. Each run is judged:
//!
//! - **T1:** nothing panics, and no run takes more steps than [`STEPS`], by the counter that goes
//!   through every call. T4's second drawing and what T5, T6 and T7 ask have counters of their own.
//!   libFuzzer's time limit catches a loop that does not count.
//! - **T2:** each drawing keeps half of its own width, so the line never moves back, and only an
//!   accent is drawn away from its place in the line.
//! - **T3:** what a drawing's lines and curves reach lies in its box, and each contour is closed.
//! - **T4:** nothing is written past a mask, and the same drawing gives the same mask again.
//! - **T5:** the steps for setting a line grow no faster than the line. One twice as long may take
//!   two and a half times as many: twice, and the rest for how a line begins and ends.
//! - **T6:** no call goes past its limit. With just the steps that it took, a call does the same
//!   again and leaves none. With one fewer it refuses and leaves none, and the drawings of a line
//!   then stand side by side by their own widths.
//! - **T7:** a drawing of which the font says that it draws nothing has an empty outline, for one
//!   step and without any room. Drawing 0 is the exception: it counts as nothing, and its outline is
//!   refused.
//!
//! **The filler target.** Any lines and curves, on any mask, with any room and any count of steps:
//!
//! - **O1:** nothing panics, and nothing is written past the mask.
//! - **O2:** after a refusal the mask is empty, whatever is added later, and with too few steps none
//!   is left.
//! - **O3:** the same outline drawn backwards gives the same mask.

use arbitrary::Unstructured;
use intuence_font::{Flaw, Font, Glyph, MAX_POINTS, Outline, Piece, Placed, Spot, UNIT};
use intuence_outline::{Crossing, Filler, PIXEL, Point, Scale, Stop};
use made_fonts::{self as made, Made, Part};

/// The steps of one run. The good made-up font takes far fewer.
const STEPS: u32 = 400_000;
/// Every mask of the font target is this many pixels wide and high.
const SIDE: u16 = 32;
/// Bytes after a mask, which nobody may write.
const GUARD: usize = 16;
const GUARD_BYTE: u8 = 0xA5;

/// Pairs, accents and accents on accents, and characters of one, two, three and four bytes.
const TEXT: &str = "AVA Vo e\u{301}\u{300}\u{e9}A\u{300}V\u{a0}\u{20ac}\u{1f600}";
/// The lines of T5: how each begins, what then comes again and again, and its name.
const GROWING: [(&str, &str, &str); 2] = [
    ("", TEXT, "the text"),
    ("e", "\u{301}\u{300}\u{301}", "a pile of accents"),
];
/// How often it comes in the shorter line. In the longer one it comes twice as often.
const TIMES: usize = 16;
/// The most steps for one of T5's lines. A font that needs more says nothing about how they grow.
const GROWING_STEPS: u32 = 50_000;

/// The `font` target.
pub fn raw(data: &[u8]) {
    let _ = exercise(data);
}

/// The control of `font`: the same target with a planted failure behind a kerning rule, so behind
/// the directory, the fixed tables, the list of characters, and the scripts, features and rules. No
/// seed reaches it: in every one of them a pair brings two letters together, and none apart.
pub fn raw_planted(data: &[u8]) {
    let apart = exercise(data).is_some_and(|line| {
        line.iter()
            .take(3)
            .any(|one| one.advance > i32::from(one.width))
    });
    assert!(
        !apart,
        "planted (font_finds): a pair rule moved two letters apart"
    );
}

/// Opens `data`, sets [`TEXT`] in it and draws it. Gives back the line, if the steps sufficed.
fn exercise(data: &[u8]) -> Option<Vec<Placed>> {
    let font = Font::open(data).ok()?;
    let _ = std::hint::black_box((font.measures(), font.placing()));
    judge_growth(&font);
    let mut line = unplaced(&font, TEXT);
    let mut steps = STEPS;
    let placed = font.place(&mut line, &mut steps);
    for one in &line {
        assert!(
            one.advance.saturating_mul(2) >= i32::from(one.width),
            "T2: {one:?} has lost more than half of its width"
        );
        assert!(
            one.accent || (one.x, one.y) == (0, 0),
            "T2: {one:?} is no accent and was moved"
        );
    }
    placed.ok()?;
    judge_limit_of_a_line(&font, &line, STEPS - steps);
    judge_nothing(&font, &line);
    let mut room = vec![Spot::default(); MAX_POINTS];
    let mut other_room = room.clone();
    for one in &line {
        let before = steps;
        match font.outline(one.glyph, &mut room, &mut steps) {
            Ok(outline) => {
                judge_limit_of_an_outline(&font, one.glyph, &mut other_room, before - steps);
                judge_outline(&outline);
                let mask = draw(&font, &outline, &mut steps);
                let mut again = STEPS;
                if mask.is_ok() {
                    assert_eq!(
                        mask,
                        draw(&font, &outline, &mut again),
                        "T4: not the same twice"
                    );
                }
            }
            Err(Flaw::TooMuchWork) => assert_eq!(steps, 0, "T1: steps were left"),
            Err(_) => {}
        }
    }
    Some(line)
}

/// T6, for a line that took `taken` steps to place. Each call takes at least one.
fn judge_limit_of_a_line(font: &Font<'_>, line: &[Placed], taken: u32) {
    let mut again = line.to_vec();
    let mut steps = taken;
    let done = font.place(&mut again, &mut steps);
    assert!(
        done.is_ok() && steps == 0 && again == line,
        "T6: with just its steps a line comes out otherwise"
    );
    let mut steps = taken - 1;
    let done = font.place(&mut again, &mut steps);
    assert!(
        done.is_err() && steps == 0,
        "T6: a line is placed with one step fewer than it takes"
    );
    let plain = |one: &Placed| (one.advance, one.x, one.y) == (i32::from(one.width), 0, 0);
    assert!(
        again.iter().all(plain),
        "T6: past its steps a line does not stand by its plain widths"
    );
}

/// T6, for an outline that took `taken` steps to read. A drawing takes at least one.
fn judge_limit_of_an_outline(font: &Font<'_>, glyph: Glyph, room: &mut [Spot], taken: u32) {
    let mut steps = taken;
    let done = font.outline(glyph, room, &mut steps);
    assert!(
        done.is_ok() && steps == 0,
        "T6: with just its steps an outline is not read"
    );
    let mut steps = taken - 1;
    let done = font.outline(glyph, room, &mut steps);
    assert!(
        matches!(done, Err(Flaw::TooMuchWork)) && steps == 0,
        "T6: an outline is read with one step fewer than it takes"
    );
}

/// T7, for the drawings of a line and for drawing 0.
fn judge_nothing(font: &Font<'_>, line: &[Placed]) {
    for one in line.iter().filter(|one| font.draws_nothing(one.glyph)) {
        let empty = font
            .outline(one.glyph, &mut [], &mut 1)
            .is_ok_and(|outline| outline.extent().is_none());
        assert!(empty, "T7: a drawing of nothing has an outline");
    }
    let unfilled = Placed::EMPTY.glyph;
    assert!(
        font.draws_nothing(unfilled),
        "T7: drawing 0 does not count as nothing"
    );
    assert!(
        matches!(font.outline(unfilled, &mut [], &mut 1), Err(Flaw::Unfilled)),
        "T7: drawing 0 has an outline"
    );
}

/// The drawings that the font has for `text`, not placed yet.
fn unplaced(font: &Font<'_>, text: &str) -> Vec<Placed> {
    text.chars()
        .filter_map(|character| {
            // The accents of these texts are all from this one block.
            let accent = matches!(character, '\u{300}'..='\u{36f}');
            Some(Placed::new(font.glyph(character)?, accent))
        })
        .collect()
}

/// T5.
fn judge_growth(font: &Font<'_>) {
    for (start, again, name) in GROWING {
        let steps = |times| {
            let mut line = unplaced(font, &(start.to_owned() + &again.repeat(times)));
            let mut steps = GROWING_STEPS;
            font.place(&mut line, &mut steps).ok()?;
            Some(GROWING_STEPS - steps)
        };
        if let Some((once, twice)) = steps(TIMES).zip(steps(2 * TIMES)) {
            assert!(
                2 * twice <= 5 * once,
                "T5: {name}: {once} steps, and {twice} for twice as much"
            );
        }
    }
}

/// T3.
fn judge_outline(outline: &Outline<'_>) {
    let extent = outline.extent();
    let mut start = None;
    let mut at = None;
    outline.pieces(|piece| {
        let (from, through, to) = match piece {
            Piece::Line(from, to) => (from, to, to),
            Piece::Curve(from, control, to) => (from, control, to),
        };
        if at != Some(from) {
            // A new contour. The one before it ended where it began.
            assert_eq!(start, at, "T3: a contour is open");
            start = Some(from);
        }
        at = Some(to);
        let extent = extent.expect("T3: an empty drawing has a piece");
        for point in [from, through, to] {
            assert!(
                (extent.least.x..=extent.most.x).contains(&point.x)
                    && (extent.least.y..=extent.most.y).contains(&point.y),
                "T3: {point:?} is outside {extent:?}"
            );
        }
    });
    assert_eq!(start, at, "T3: the last contour is open");
}

/// Fills a drawing at 16 pixels, with its origin 4 pixels from the left and 24 from the top. This
/// is how the two crates are joined: the reader gives font units, the scale turns them into steps
/// of a pixel, and the filler takes those.
fn draw(font: &Font<'_>, outline: &Outline<'_>, steps: &mut u32) -> Result<Vec<u8>, Stop> {
    let units = u32::from(font.measures().units) * UNIT.unsigned_abs();
    let origin = Point {
        x: 4 * PIXEL,
        y: 24 * PIXEL,
    };
    let scale = Scale::new(16 * PIXEL.unsigned_abs(), units, origin).expect("a font has units");
    let mut room = vec![Crossing::default(); intuence_outline::room(SIDE) + 8_192];
    let mut filler = Filler::new(SIDE, SIDE, &mut room, steps)?;
    let point = |at: intuence_font::Point| scale.point(at.x, at.y);
    outline.pieces(|piece| {
        // The filler keeps its first stop, and `finish` gives it back.
        let _ = match piece {
            Piece::Line(from, to) => filler.line(point(from), point(to)),
            Piece::Curve(from, control, to) => filler.curve(point(from), point(control), point(to)),
        };
    });
    let size = usize::from(SIDE) * usize::from(SIDE);
    let mut mask = vec![GUARD_BYTE; size + GUARD];
    let drawn = filler.finish(&mut mask);
    assert_eq!(
        mask[size..],
        [GUARD_BYTE; GUARD],
        "T4: written past the mask"
    );
    assert_ne!(drawn, Err(Stop::NotClosed), "T3: the filler found it open");
    drawn?;
    Ok(mask)
}

/// One piece of an outline for the filler target.
#[derive(Clone, Copy)]
enum Stroke {
    Line(Point, Point),
    Curve(Point, Point, Point),
}

/// The `outline` target.
pub fn outline(data: &[u8]) {
    let _ = strokes(&mut Unstructured::new(data));
}

fn strokes(u: &mut Unstructured<'_>) -> arbitrary::Result<()> {
    // Mostly small masks, and now and then any size at all.
    let side = |u: &mut Unstructured<'_>| {
        Ok::<u16, arbitrary::Error>(if u.ratio(1, 32)? {
            u.arbitrary()?
        } else {
            u.int_in_range(1..=48)?
        })
    };
    let (width, height) = (side(u)?, side(u)?);
    let places = usize::from(u.arbitrary::<u16>()?);
    let steps = if u.ratio(1, 4)? {
        u.int_in_range(0..=20_000)?
    } else {
        STEPS
    };
    let left_open = u.ratio(1, 16)?;
    let mut all = Vec::new();
    for _ in 0..u.int_in_range(1..=4)? {
        let start = point(u)?;
        let mut from = start;
        for _ in 0..u.int_in_range(1..=12)? {
            let to = point(u)?;
            all.push(if u.arbitrary()? {
                Stroke::Curve(from, point(u)?, to)
            } else {
                Stroke::Line(from, to)
            });
            from = to;
        }
        if !left_open {
            all.push(Stroke::Line(from, start));
        }
    }
    let there = fill(&all, width, height, places, steps);
    let back: Vec<_> = all
        .iter()
        .rev()
        .map(|&stroke| match stroke {
            Stroke::Line(from, to) => Stroke::Line(to, from),
            Stroke::Curve(from, control, to) => Stroke::Curve(to, control, from),
        })
        .collect();
    let back = fill(&back, width, height, places, steps);
    // How many steps a crossing takes depends on the order they come in, so one way can run out
    // where the other does not.
    if let (Ok(there), Ok(back)) = (&there, &back) {
        assert_eq!(there, back, "O3: backwards it is not the same");
    }
    if !left_open {
        for done in [there, back] {
            assert_ne!(
                done,
                Err(Stop::NotClosed),
                "O3: a closed outline was found open"
            );
        }
    }
    Ok(())
}

/// Mostly near the mask, and now and then anywhere.
fn point(u: &mut Unstructured<'_>) -> arbitrary::Result<Point> {
    let mut one = || {
        if u.ratio(1, 32)? {
            u.arbitrary()
        } else {
            u.int_in_range(-2_048..=14_335)
        }
    };
    Ok(Point {
        x: one()?,
        y: one()?,
    })
}

fn fill(
    strokes: &[Stroke],
    width: u16,
    height: u16,
    places: usize,
    mut steps: u32,
) -> Result<Vec<u8>, Stop> {
    let mut room = vec![Crossing::default(); places];
    let size = usize::from(width) * usize::from(height);
    // A refusal can come before the mask is looked at, so it begins empty.
    let mut mask = vec![0; size.min(1 << 20) + GUARD];
    let start = mask.len() - GUARD;
    mask[start..].fill(GUARD_BYTE);
    let mut run = |steps: &mut u32, mask: &mut [u8]| {
        let mut filler = Filler::new(width, height, &mut room, steps)?;
        // It goes on after a stop, as a caller would that forgets to look.
        let mut first = None;
        for &stroke in strokes {
            let done = match stroke {
                Stroke::Line(from, to) => filler.line(from, to),
                Stroke::Curve(from, control, to) => filler.curve(from, control, to),
            };
            first = first.or(done.err());
        }
        let done = filler.finish(mask);
        if let Some(stop) = first {
            assert_eq!(done, Err(stop), "O2: it went on after a stop");
        }
        done
    };
    let done = run(&mut steps, &mut mask);
    assert_eq!(
        mask[start..],
        [GUARD_BYTE; GUARD],
        "O1: written past the mask"
    );
    let empty = mask[..start].iter().all(|&shade| shade == 0);
    match done {
        Ok(any) => assert_eq!(any, !empty, "O2: it says the wrong thing about its mask"),
        Err(stop) => {
            assert!(empty, "O2: {stop:?} left a drawing behind");
            assert!(
                stop != Stop::TooMuchWork || steps == 0,
                "O2: steps were left"
            );
        }
    }
    done.map(|_| mask)
}

/// The `font` target's seeds: the good made-up font with its variations, so that a change of a few
/// bytes reaches every table and both forms of each.
pub fn font_seeds() -> Vec<Vec<u8>> {
    let good = Made::good();
    // The same drawings with long places and the list of characters in form 12.
    let groups: Vec<_> = made::characters()
        .iter()
        .map(|&(character, number)| {
            (
                u32::from(character),
                u32::from(character),
                u32::from(number),
            )
        })
        .chain([(0x1_F600, 0x1_F600, u32::from(made::O))])
        .collect();
    let mut long = Made::new(&made::drawings(), made::groups(&groups), true);
    long.table(b"GDEF").clone_from(good.clone().table(b"GDEF"));
    // Rules seen through "elsewhere", with ranges in the place of lists.
    let class_pairs = made::with(
        made::words([
            2,
            0,
            0x0004,
            0,
            0,
            0,
            2,
            2,
            0,
            0,
            0,
            (-30_i16).cast_unsigned(),
        ]),
        [
            (2, made::covers_ranges(&[(made::A, made::O, 0)])),
            (8, made::classes_from(made::A, &[1, 0, 1])),
            (10, made::classes(&[(made::V, made::V, 1)])),
        ],
    );
    *long.table(b"GPOS") = made::rules(
        *b"DFLT",
        &[(*b"kern", &[0])],
        &[made::rule_elsewhere(2, 0x0008, &[class_pairs])],
    );
    // Parts inside parts, turned and scaled.
    let mut drawings = made::drawings();
    drawings[usize::from(made::A)].bytes = made::parts(&[
        Part::moved(made::E_ACUTE, 10, 20).turned(0x0008, &[0x2000]),
        Part::moved(made::V, 0, 0).turned(0x0080, &[0, 0x4000, -0x4000, 0]),
    ]);
    let turned = Made::new(&drawings, made::segments(&made::characters()), false);
    let mut os2 = good.clone();
    let mut heights = vec![0; 96];
    made::put16(&mut heights, 0, 4);
    made::put16(&mut heights, 62, 0x80);
    made::put16(&mut heights, 68, 1_069);
    *os2.table(b"OS/2") = heights;
    [good, long, turned, os2].iter().map(Made::write).collect()
}

/// The `outline` target's seeds: fixed bytes of a few lengths, which its writer turns into shapes.
pub fn outline_seeds() -> Vec<Vec<u8>> {
    (0..12)
        .map(|n| crate::fixed_bytes(442 + n, 64 << (n % 4)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_seed_is_a_font_that_draws() {
        for (n, seed) in font_seeds().iter().enumerate() {
            let line = exercise(seed).expect("a font, within its steps");
            // The text has 14 characters that the good font has, and one more that seed 1 has.
            assert_eq!(line.len(), 14 + usize::from(n == 1), "seed {n}");
            raw_planted(seed);
        }
        for seed in outline_seeds() {
            outline(&seed);
        }
    }

    /// The control's own check: a pair rule that moves two letters apart is what the fuzzer has to
    /// make.
    #[test]
    #[should_panic(expected = "planted")]
    fn a_pair_that_moves_letters_apart_is_the_planted_failure() {
        let mut font = Made::good();
        let table = made::pairs_by_list(&[(made::A, &[(made::V, 5)])]);
        *font.table(b"GPOS") =
            made::rules(*b"latn", &[(*b"kern", &[0])], &[made::rule(2, 0, &[table])]);
        raw_planted(&font.write());
    }

    /// O2's own check: what is added after a stop changes nothing.
    #[test]
    fn a_stop_is_kept_to_the_end() {
        let at = |x, y| Point { x, y };
        let strokes = [
            Stroke::Line(at(0, 0), at(i32::MAX, 0)),
            Stroke::Line(at(0, 0), at(0, 256)),
        ];
        assert_eq!(fill(&strokes, 1, 1, 100, STEPS), Err(Stop::TooFar));
    }

    #[test]
    fn the_committed_seeds_are_current() {
        for (target, seeds) in [("font", font_seeds()), ("outline", outline_seeds())] {
            let dir = crate::seeds_dir().join(target);
            let mut names: Vec<_> = std::fs::read_dir(&dir)
                .unwrap()
                .map(|e| e.unwrap().file_name().into_string().unwrap())
                .collect();
            names.sort();
            let expected: Vec<String> = (0..seeds.len()).map(|n| format!("seed-{n:02}")).collect();
            assert_eq!(names, expected, "{target}: run the seeds_fonts example");
            for (name, seed) in expected.iter().zip(&seeds) {
                assert_eq!(
                    &std::fs::read(dir.join(name)).unwrap(),
                    seed,
                    "{target}/{name}"
                );
            }
        }
    }
}
