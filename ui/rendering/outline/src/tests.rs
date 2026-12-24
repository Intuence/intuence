//! The filler's tests. D1 to D4 are those of the plan for TASKS item 442, section 4. Every row of
//! shades that is written out here was worked out by hand, not copied from the filler's answer.

use super::*;

const PLENTY: u32 = 50_000_000;

/// A closed shape of straight lines, in steps.
fn shape(corners: &[(i32, i32)]) -> Vec<(Point, Point)> {
    let point = |&(x, y): &(i32, i32)| Point { x, y };
    let next = corners.iter().cycle().skip(1);
    corners
        .iter()
        .zip(next)
        .map(|(a, b)| (point(a), point(b)))
        .collect()
}

/// A square of `side` steps with its upper left corner at (`x`, `y`), going round to the right, or
/// to the left if `back`.
fn square(x: i32, y: i32, side: i32, back: bool) -> Vec<(Point, Point)> {
    let mut corners = [(x, y), (x + side, y), (x + side, y + side), (x, y + side)];
    if back {
        corners.reverse();
    }
    shape(&corners)
}

fn fill(lines: &[(Point, Point)], width: u16, height: u16) -> Result<Vec<u8>, Stop> {
    let mut room = vec![Crossing::default(); 200_000];
    let mut steps = PLENTY;
    let mut filler = Filler::new(width, height, &mut room, &mut steps)?;
    for &(from, to) in lines {
        filler.line(from, to)?;
    }
    let mut mask = vec![7; usize::from(width) * usize::from(height)];
    let any = filler.finish(&mut mask)?;
    assert_eq!(any, mask.iter().any(|&shade| shade != 0));
    Ok(mask)
}

/// D1: a square on whole pixels.
#[test]
fn d1_a_square_on_whole_pixels_is_all_or_nothing() {
    let expected = [
        0, 0, 0, 0, //
        0, 255, 255, 0, //
        0, 255, 255, 0, //
        0, 0, 0, 0,
    ];
    for back in [false, true] {
        assert_eq!(
            fill(&square(256, 256, 512, back), 4, 4).unwrap(),
            expected,
            "it does not matter which way round a shape goes"
        );
    }
}

/// D1: the same square, half a pixel to the right and down. Its edges cover half a pixel, 127.5 of
/// 255, which rounds to 128; its corners a quarter, 63.75, which rounds to 64.
#[test]
fn d1_a_square_between_pixels_has_grey_edges() {
    assert_eq!(
        fill(&square(128, 128, 512, false), 3, 3).unwrap(),
        [
            64, 128, 64, //
            128, 255, 128, //
            64, 128, 64,
        ]
    );
}

/// D1: a triangle over half of one pixel. On line n, at the height 16n + 8, it covers 16n + 8
/// steps. The 16 lines add up to 2,048 of 4,096.
#[test]
fn d1_half_a_pixel_is_half_grey() {
    let triangle = shape(&[(0, 0), (256, 256), (0, 256)]);
    assert_eq!(fill(&triangle, 2, 1).unwrap(), [128, 0]);
}

/// D1: a square with a hole, which goes round the other way.
#[test]
fn d1_a_hole_stays_empty() {
    let mut lines = square(0, 0, 768, false);
    lines.extend(square(256, 256, 256, true));
    assert_eq!(
        fill(&lines, 3, 3).unwrap(),
        [255, 255, 255, 255, 0, 255, 255, 255, 255]
    );
}

/// D1: two squares that overlap by a pixel and a half count once where they overlap, whichever way
/// they go round. Adding up signed areas would give 383 for the middle pixel, or lose it.
#[test]
fn d1_shapes_that_overlap_count_once() {
    let mut lines = square(0, 0, 640, false);
    lines.extend(square(256, 0, 640, false));
    let row = [255, 255, 255, 128];
    let expected = [row, row, [128, 128, 128, 64]].concat();
    assert_eq!(fill(&lines, 4, 3).unwrap(), expected);
}

/// D2: another way to fill, as slow and as plain as it can be: 256 by 256 places in each pixel are
/// asked one by one whether the outline goes around them. A place is inside if the lines that pass
/// it on its left do not cancel out.
fn slowly(lines: &[(Point, Point)], column: i32, row: i32) -> f64 {
    let mut inside = 0;
    for down in 0..256 {
        // Doubled, so that a place is in the middle between two steps.
        let y = 2 * (row * 256 + down) + 1;
        for along in 0..256 {
            let x = 2 * (column * 256 + along) + 1;
            let mut winding = 0;
            for (a, b) in lines {
                let (ax, ay, bx, by) = (2 * a.x, 2 * a.y, 2 * b.x, 2 * b.y);
                if (ay <= y) == (by <= y) {
                    continue;
                }
                // Which side of the line the place is on, without a division.
                let side =
                    i64::from(bx - ax) * i64::from(y - ay) - i64::from(x - ax) * i64::from(by - ay);
                let left_of_it = if by > ay { side < 0 } else { side > 0 };
                if left_of_it {
                    winding += if by > ay { 1 } else { -1 };
                }
            }
            inside += i32::from(winding != 0);
        }
    }
    f64::from(inside) * 255.0 / 65_536.0
}

/// Numbers that look random and are the same in every run (a 64-bit linear congruential
/// generator with the multiplier of Knuth's MMIX; TAOCP volume 2, 3.3.4).
struct Numbers(u64);

impl Numbers {
    fn below(&mut self, end: u32) -> i32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        i32::try_from((self.0 >> 33) % u64::from(end)).unwrap()
    }
}

/// D2: 1,000 random shapes, each of three to six corners in and around a mask of two by two pixels,
/// against the slow way. Each of the shape's edges may add 8.5 shades and the sum 0.5; the slow way
/// is itself wrong by up to 1/512 of the range for each edge.
#[test]
fn d2_random_shapes_agree_with_the_slow_way() {
    let mut numbers = Numbers(442);
    for case in 0..1_000 {
        let corners: Vec<_> = (0..3 + numbers.below(4))
            .map(|_| (numbers.below(768) - 128, numbers.below(768) - 128))
            .collect();
        let lines = shape(&corners);
        let mask = fill(&lines, 2, 2).unwrap();
        // One pixel of each: the slow way takes its time.
        let (column, row) = (numbers.below(2), numbers.below(2));
        let shade = f64::from(mask[usize::try_from(row * 2 + column).unwrap()]);
        let off = (shade - slowly(&lines, column, row)).abs();
        let bound = 0.5 + 9.0 * corners.len() as f64;
        assert!(off <= bound, "case {case}: {off} shades off, {corners:?}");
    }
}

/// D2: one level edge, at each of its 257 heights in a pixel, is where the lines do worst: up to
/// half of a sixteenth. That is 8 shades, and half a one for the rounding. The bound above is for
/// edges that all err the same way, so it alone would not notice a filler that is coarser than it
/// says; with 8 lines in place of 16, this does.
#[test]
fn d2_one_edge_adds_at_most_eight_shades() {
    let mut worst: f64 = 0.0;
    for top in 0..=256 {
        let lines = shape(&[(0, top), (256, top), (256, 256), (0, 256)]);
        let shade = f64::from(fill(&lines, 1, 1).unwrap()[0]);
        let off = (shade - f64::from(256 - top) * 255.0 / 256.0).abs();
        assert!(off <= 8.5, "at {top}: {off} shades off");
        worst = worst.max(off);
    }
    // And no better than that, or this test would not reach the worst place.
    assert!(worst >= 7.0, "{worst}");
}

/// D3: every cut curve stays within 1/64 pixel, 4 steps, of the true one: at places between the
/// cuts, the distance to the cut is measured.
#[test]
fn d3_a_cut_curve_stays_close() {
    // A quarter of a round letter in a font of 1,000 units, from 6 to 256 pixels high.
    for pixels in [6, 9, 12, 16, 24, 48, 96, 256] {
        let scaled = |units: i32| units * pixels * 256 / 1_000;
        let from = Point { x: 0, y: 0 };
        let control = Point {
            x: scaled(350),
            y: 0,
        };
        let to = Point {
            x: scaled(350),
            y: scaled(420),
        };
        let cuts = cuts(from, control, to);
        assert_eq!(cuts.first(), Some(&from));
        assert_eq!(cuts.last(), Some(&to));
        for index in 0..=4_096 {
            let t = f64::from(index) / 4_096.0;
            let along = |a: i32, b: i32, c: i32| {
                let (a, b, c) = (f64::from(a), f64::from(b), f64::from(c));
                (1.0 - t) * (1.0 - t) * a + 2.0 * t * (1.0 - t) * b + t * t * c
            };
            let (x, y) = (
                along(from.x, control.x, to.x),
                along(from.y, control.y, to.y),
            );
            let off = cuts
                .windows(2)
                .map(|ends| distance(x, y, ends[0], ends[1]))
                .fold(f64::MAX, f64::min);
            assert!(off <= 4.0, "{pixels} pixels, {t}: {off} steps off");
        }
    }
}

/// The ends of the lines that a curve is cut into, as the filler works them out.
fn cuts(from: Point, control: Point, to: Point) -> Vec<Point> {
    // The filler does not keep its lines, so its own two steps are run here: how many parts, found
    // by its counter of lines, and where each ends.
    let mut room = vec![Crossing::default(); 200_000];
    let mut steps = PLENTY;
    let mut filler = Filler::new(512, 512, &mut room, &mut steps).unwrap();
    filler.curve(from, control, to).unwrap();
    let parts = i64::from(filler.lines);
    (0..=parts)
        .map(|index| {
            let along = |a: i32, b: i32, c: i32| {
                on_curve(index, parts, a.into(), b.into(), c.into()).unwrap()
            };
            Point {
                x: along(from.x, control.x, to.x),
                y: along(from.y, control.y, to.y),
            }
        })
        .collect()
}

/// How far (`x`, `y`) is from the straight line between two points.
fn distance(x: f64, y: f64, a: Point, b: Point) -> f64 {
    let (ax, ay) = (f64::from(a.x), f64::from(a.y));
    let (dx, dy) = (f64::from(b.x) - ax, f64::from(b.y) - ay);
    let length = dx * dx + dy * dy;
    let t = if length == 0.0 {
        0.0
    } else {
        (((x - ax) * dx + (y - ay) * dy) / length).clamp(0.0, 1.0)
    };
    (x - ax - t * dx).hypot(y - ay - t * dy)
}

/// D4: a shape much larger than the mask fills all of it, and one beside it nothing. Neither writes
/// a byte after the mask's last.
#[test]
fn d4_nothing_is_drawn_outside_the_mask() {
    assert_eq!(
        fill(&square(-5_000, -5_000, 20_000, false), 3, 2).unwrap(),
        [255; 6]
    );
    for (x, y) in [(-9_000, 0), (9_000, 0), (0, -9_000), (0, 9_000)] {
        assert_eq!(fill(&square(x, y, 300, false), 3, 2).unwrap(), [0; 6]);
    }
    // A quarter of the first pixel, 63.75, from a shape that begins more than a pixel outside.
    assert_eq!(
        fill(&square(-300, -300, 428, false), 3, 2).unwrap(),
        [64, 0, 0, 0, 0, 0]
    );
    let mut room = [Crossing::default(); 400];
    let mut steps = PLENTY;
    let mut mask = [9; 8];
    let filler = Filler::new(3, 2, &mut room, &mut steps).unwrap();
    assert_eq!(filler.finish(&mut mask), Ok(false), "nothing drawn");
    assert_eq!(mask, [0, 0, 0, 0, 0, 0, 9, 9]);
}

/// A drawing can be so thin that no pixel gets a shade. Then nothing is drawn, and `finish` says so,
/// so that the caller draws a box. One step on 7 of the 16 lines is 7 of 4,096, which is 0.44 of 255;
/// on 9 lines it is 0.56. [`fill`] holds the answer against the mask.
#[test]
fn d4_a_drawing_that_no_pixel_shows_is_nothing() {
    let thin = |lines: i32| {
        let end = 16 * lines;
        fill(&shape(&[(0, 0), (1, 0), (1, end), (0, end)]), 1, 1).unwrap()
    };
    assert_eq!(thin(7), [0]);
    assert_eq!(thin(9), [1]);
}

/// Each side of each limit, by the name of its stop.
#[test]
fn every_stop_has_its_limit() {
    let mut steps = PLENTY;
    let mut room = vec![Crossing::default(); 200_000];
    let origin = Point::default();

    for (width, height) in [(0, 1), (1, 0), (MAX_SIDE + 1, 1), (1, MAX_SIDE + 1)] {
        let filler = Filler::new(width, height, &mut room, &mut steps);
        assert_eq!(filler.unwrap_err(), Stop::Mask);
    }
    let filler = Filler::new(MAX_SIDE, MAX_SIDE, &mut room, &mut steps).unwrap();
    assert_eq!(
        filler.finish(&mut [0; 9]),
        Err(Stop::Mask),
        "a mask too small"
    );

    // One line that crosses all 16, and goes on far below the mask: 16 places for the lines and 16
    // for the crossings.
    let down = Point { x: 0, y: 9_000 };
    for (places, expected) in [
        (15, Err(Stop::NoRoom)),
        (31, Err(Stop::NoRoom)),
        (32, Ok(())),
    ] {
        let done = Filler::new(1, 1, &mut room[..places], &mut steps)
            .and_then(|mut filler| filler.line(origin, down));
        assert_eq!(done, expected, "{places} places");
    }

    let mut filler = Filler::new(1, 1, &mut room, &mut steps).unwrap();
    for _ in 0..MAX_LINES {
        filler.line(origin, origin).unwrap();
    }
    assert_eq!(filler.line(origin, origin), Err(Stop::TooManyLines));

    let far = 1 << 23;
    for sign in [1, -1] {
        let edge = Point {
            x: far * sign,
            y: far * sign,
        };
        let mut filler = Filler::new(1, 1, &mut room, &mut steps).unwrap();
        assert_eq!(filler.line(edge, edge), Ok(()));
        for beyond in [
            Point {
                x: (far + 1) * sign,
                y: 0,
            },
            Point {
                x: 0,
                y: (far + 1) * sign,
            },
        ] {
            // Each in a drawing of its own, since a stop ends one.
            for (from, control, to) in [
                (origin, None, beyond),
                (beyond, None, origin),
                (origin, Some(beyond), origin),
                (beyond, Some(origin), origin),
                (origin, Some(origin), beyond),
            ] {
                let mut filler = Filler::new(1, 1, &mut room, &mut steps).unwrap();
                let done = match control {
                    None => filler.line(from, to),
                    Some(control) => filler.curve(from, control, to),
                };
                assert_eq!(done, Err(Stop::TooFar));
            }
        }
    }

    // 4 · 3 · 128² steps is as much bend as 128 lines can follow.
    let most = 4 * 3 * 128 * 128;
    let mut filler = Filler::new(1, 1, &mut room, &mut steps).unwrap();
    let to = |x| Point { x, y: 0 };
    assert_eq!(filler.curve(origin, origin, to(most)), Ok(()));
    assert_eq!(filler.lines, 128);
    assert_eq!(
        filler.curve(origin, origin, to(most + 1)),
        Err(Stop::TooCurved)
    );

    // One line alone, beside a shape that is whole. What was drawn of it is taken back.
    let mut filler = Filler::new(1, 2, &mut room, &mut steps).unwrap();
    for (from, to) in square(0, 0, 256, false) {
        filler.line(from, to).unwrap();
    }
    filler
        .line(Point { x: 0, y: 256 }, Point { x: 0, y: 512 })
        .unwrap();
    let mut mask = [7; 2];
    assert_eq!(filler.finish(&mut mask), Err(Stop::NotClosed));
    assert_eq!(mask, [0, 0]);
}

/// A caller that goes on after a stop gets no drawing that lacks a part. Every line of the wide shape
/// is refused here. Without them the narrow one is closed all the same, and would be drawn alone.
#[test]
fn a_filler_that_has_stopped_stays_stopped() {
    let mut room = [Crossing::default(); 100];
    let mut steps = PLENTY;
    let far = (1 << 23) + 1;
    let wide = shape(&[(-far, 0), (far, 0), (far, 256), (-far, 256)]);
    let narrow = shape(&[(0, 0), (128, 0), (128, 256), (0, 256)]);

    let mut filler = Filler::new(1, 1, &mut room, &mut steps).unwrap();
    for (from, to) in wide.into_iter().chain(narrow) {
        // This caller has forgotten to look.
        let _ = filler.line(from, to);
    }
    let mut mask = [7, 9];
    assert_eq!(filler.finish(&mut mask), Err(Stop::TooFar));
    assert_eq!(mask, [0, 9]);

    let mut filler = Filler::new(1, 1, &mut room, &mut steps).unwrap();
    let origin = Point::default();
    let beyond = Point { x: far, y: 0 };
    let much = Point { x: 1 << 22, y: 0 };
    assert_eq!(filler.line(origin, beyond), Err(Stop::TooFar));
    assert_eq!(
        filler.curve(origin, origin, much),
        Err(Stop::TooFar),
        "the first stop, and not TooCurved"
    );
}

/// The steps are counted, and a drawing gets through with just as many as it takes and not with
/// one less. A mask that was begun is left empty.
#[test]
fn the_steps_are_counted() {
    let run = |steps: &mut u32, mask: &mut [u8]| {
        let mut room = [Crossing::default(); 2_000];
        let mut filler = Filler::new(4, 4, &mut room, steps)?;
        // Its left edge first, so that each crossing of the right one has one to pass.
        for (from, to) in square(100, 100, 700, false).into_iter().rev() {
            filler.line(from, to)?;
        }
        filler.curve(
            Point { x: 0, y: 0 },
            Point { x: 900, y: 0 },
            Point { x: 900, y: 0 },
        )?;
        filler.finish(mask)
    };
    let mut mask = [0; 16];
    let mut steps = PLENTY;
    assert_eq!(run(&mut steps, &mut mask), Ok(true));
    let taken = PLENTY - steps;
    // 64 lines and 16 pixels, 4 straight lines and the 16 of the curve. The square's two upright
    // edges pass the 44 lines from the height 104 to 792: one step for each crossing of the first,
    // and two for each of the second.
    assert_eq!(taken, 64 + 16 + 4 + 16 + 44 + 2 * 44);

    let mut exact = taken;
    assert_eq!(run(&mut exact, &mut mask), Ok(true));
    assert_eq!(exact, 0);
    for less in [taken - 1, taken / 2, 1, 0] {
        let mut steps = less;
        mask.fill(9);
        assert_eq!(run(&mut steps, &mut mask), Err(Stop::TooMuchWork), "{less}");
        assert_eq!(steps, 0, "nothing is left for a later call");
        // With one step too few it is `finish` that refuses, and only `finish` has the mask.
        let left = if less == taken - 1 { 0 } else { 9 };
        assert_eq!(mask, [left; 16], "{less}");
    }
}

/// A line's places do not depend on which way it runs, so a shape and its hole along the same edge
/// leave nothing between them.
#[test]
fn an_edge_that_is_shared_leaves_no_seam() {
    let mut numbers = Numbers(1);
    for _ in 0..200 {
        let mut corner = || (numbers.below(768), numbers.below(768));
        let (a, b, c) = (corner(), corner(), corner());
        let mut lines = shape(&[a, b, c]);
        lines.extend(shape(&[c, b, a]));
        assert_eq!(fill(&lines, 3, 3).unwrap(), [0; 9], "{a:?} {b:?} {c:?}");
    }
}

/// A static that is all zeros takes no room in a program's file. Each field stands here by its name,
/// so a new one changes this text.
#[test]
fn an_empty_crossing_is_all_zeros() {
    let empty = format!("{:?}", Crossing::EMPTY);
    assert_eq!(empty, "Crossing { x: 0, next: 0, down: false }");
}

/// The scale: rounded to the nearest step, turned over, and refused where 32 bits end.
#[test]
fn the_scale_rounds_to_the_nearest_step() {
    let origin = Point { x: 10, y: 1_000 };
    // 16 pixels to 1,000 units of 64 parts each.
    let scale = Scale::new(16 * 256, 1_000 * 64, origin).unwrap();
    // 500 units are 8 pixels, and 1 unit is 4.096 steps.
    assert_eq!(
        scale.point(500 * 64, 500 * 64),
        Point {
            x: 2_058,
            y: -1_048
        }
    );
    assert_eq!(scale.point(64, -64), Point { x: 14, y: 1_004 });
    // Half a step goes up in the outline's own directions: to the right, and to the top.
    let half = Scale::new(1, 2, Point::default()).unwrap();
    assert_eq!(half.point(1, 1), Point { x: 1, y: -1 });
    assert_eq!(half.point(-1, -1), Point { x: 0, y: 0 });

    assert!(Scale::new(1, 0, origin).is_none());
    let large = Scale::new(u32::MAX, 1, origin).unwrap();
    let mut room = [Crossing::default(); 100];
    let mut steps = PLENTY;
    for far in [large.point(i32::MAX, 0), large.point(0, i32::MIN)] {
        let mut filler = Filler::new(1, 1, &mut room, &mut steps).unwrap();
        assert_eq!(filler.line(origin, far), Err(Stop::TooFar));
    }
}
