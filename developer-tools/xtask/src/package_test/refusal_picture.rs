//! What the screen shows when the loader refuses a start, judged by its picture (TASKS item 386).
//!
//! `package-test` starts the package's machine with a processor that the loader refuses, and QEMU writes the picture of
//! the machine's screen, a binary PPM. Two things are asked of it:
//!
//! - **Two colours alone on the whole screen,** the ground's and the letters'. The firmware draws a picture of its
//!   own before it starts the loader, and the loader clears the screens. If it didn't, that picture's colours would be
//!   there.
//! - **Nothing right of the band that the rows may take:** [`COLUMNS`] letters from the first one. The loader breaks
//!   its lines for a screen (`boot/uefi/src/wrap.rs`). If it didn't, the reason would run on to the right.
//!
//! It doesn't read the letters. Rows with other words in them pass, and so does a row that ends a word too early.
#![forbid(unsafe_code)]

/// The most letters in a row: `MAX_WIDTH` in `boot/uefi/src/wrap.rs`.
const COLUMNS: usize = 79;

/// How many points wide a letter is, as the firmware that the package is tested with draws it. Measured on 2027-01-01
/// in refused starts of the package, at three sizes of the screen.
const LETTER: usize = 8;

/// A point's red, green and blue.
type Colour = [u8; 3];

/// Whether `picture` is what a refusal has to look like, or what is wrong in it and where. Points are counted from 0,
/// from the top left corner.
pub(super) fn judged(picture: &[u8]) -> Result<(), String> {
    let (width, points) = opened(picture)?;
    let mut seen: Vec<(Colour, usize)> = Vec::new();
    for (at, colour) in points.iter().enumerate() {
        if let Some((_, count)) = seen.iter_mut().find(|(one, _)| one == colour) {
            *count += 1;
        } else if seen.len() < 2 {
            seen.push((*colour, 1));
        } else {
            return Err(format!(
                "a third colour, {}, at {}: two are the ground's and the letters'",
                named(*colour),
                place(at, width)
            ));
        }
    }
    let &[one, other] = seen.as_slice() else {
        return Err("one colour alone: nothing is written on the screen".into());
    };
    // The letters take less of the screen than the ground.
    let letters = if one.1 < other.1 { one.0 } else { other.0 };
    let inked = || {
        let all = points.iter().enumerate();
        all.filter(|&(_, colour)| *colour == letters)
            .map(|(at, _)| at)
    };
    let left = inked().map(|at| at % width).min().unwrap_or(0);
    match inked().find(|at| at % width >= left + COLUMNS * LETTER) {
        Some(at) => Err(format!(
            "a letter's point at {}, in column {} from the first letter on: a row has at most {COLUMNS}",
            place(at, width),
            (at % width - left) / LETTER + 1
        )),
        None => Ok(()),
    }
}

/// The picture's width and its points, row by row. QEMU writes `P6`, the width, the height and the greatest value of a
/// colour, and behind one line end three bytes for each point.
fn opened(picture: &[u8]) -> Result<(usize, &[Colour]), String> {
    let head = picture
        .strip_prefix(b"P6")
        .ok_or("not a binary PPM: it doesn't begin with P6")?;
    let (width, head) = number(head, "width")?;
    let (height, head) = number(head, "height")?;
    let (most, head) = number(head, "greatest value of a colour")?;
    if most != 255 {
        return Err(format!(
            "the greatest value of a colour is {most}, and not 255"
        ));
    }
    let body = match head {
        [end, body @ ..] if end.is_ascii_whitespace() => body,
        _ => return Err("the picture ends with its head".into()),
    };
    let (points, odd) = body.as_chunks::<3>();
    if width.checked_mul(height) != Some(points.len()) || !odd.is_empty() {
        return Err(format!(
            "the picture says {width} by {height} points, and has {} bytes for them",
            body.len()
        ));
    }
    if points.is_empty() {
        return Err("the picture has no point".into());
    }
    Ok((width, points))
}

/// The number that `head` goes on with behind its spaces or line ends, and what follows it.
fn number<'a>(head: &'a [u8], name: &str) -> Result<(usize, &'a [u8]), String> {
    let spaces = head.iter().take_while(|one| one.is_ascii_whitespace());
    let (spaces, head) = head.split_at(spaces.count());
    let digits = head.iter().take_while(|one| one.is_ascii_digit()).count();
    let (digits, head) = head.split_at(digits);
    let number = str::from_utf8(digits).ok().and_then(|one| one.parse().ok());
    match number {
        Some(number) if !spaces.is_empty() => Ok((number, head)),
        _ => Err(format!("the picture's head has no {name}")),
    }
}

/// Where the point with the number `at` lies.
fn place(at: usize, width: usize) -> String {
    format!("x {}, y {}", at % width, at / width)
}

/// A colour as web pages write it.
fn named([red, green, blue]: Colour) -> String {
    format!("#{red:02x}{green:02x}{blue:02x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLACK: Colour = [0; 3];
    const GREY: Colour = [0x98; 3];
    const RED: Colour = [0xff, 0, 0];

    /// A point and its colour.
    type Point = (usize, usize, Colour);

    /// A picture as QEMU writes it, black but for `points`.
    fn picture(width: usize, height: usize, points: &[Point]) -> Vec<u8> {
        let mut all = vec![BLACK; width * height];
        for &(x, y, colour) in points {
            all[y * width + x] = colour;
        }
        with_head(&format!("P6\n{width} {height}\n255\n"), all.as_flattened())
    }

    fn with_head(head: &str, body: &[u8]) -> Vec<u8> {
        [head.as_bytes(), body].concat()
    }

    /// A row of as many letters as may be, 632 points from `left` on, and under it a row that begins two letters in.
    fn rows(left: usize) -> Vec<Point> {
        let whole = (left..left + 632).map(|x| (x, 4, GREY));
        whole
            .chain((left + 16..left + 200).map(|x| (x, 23, GREY)))
            .collect()
    }

    fn wrong(words: &str) -> Result<(), String> {
        Err(words.into())
    }

    #[test]
    fn rows_that_keep_to_the_band_are_right_on_every_screen() {
        for (width, left) in [(640, 0), (1280, 0), (1920, 0), (1280, 300)] {
            assert_eq!(
                judged(&picture(width, 40, &rows(left))),
                Ok(()),
                "{width} wide, from {left} on"
            );
        }
    }

    /// The first point that no row may reach, once from the screen's edge and once from further in.
    #[test]
    fn one_point_right_of_the_band_is_told_with_its_place() {
        for (left, x) in [(0, 632), (300, 932)] {
            let points = [rows(left), vec![(x, 23, GREY)]].concat();
            assert_eq!(
                judged(&picture(1280, 40, &points)),
                wrong(&format!(
                    "a letter's point at x {x}, y 23, in column 80 from the first letter on: a row has at most 79"
                ))
            );
        }
    }

    /// It stands inside the band, so that nothing but its colour is wrong.
    #[test]
    fn one_point_of_a_third_colour_is_told_with_its_place() {
        let points = [rows(0), vec![(100, 30, RED)]].concat();
        assert_eq!(
            judged(&picture(1280, 40, &points)),
            wrong("a third colour, #ff0000, at x 100, y 30: two are the ground's and the letters'")
        );
    }

    /// The top left point is a letter's here. So the ground isn't the colour that comes first.
    #[test]
    fn the_ground_is_the_colour_of_most_points() {
        let points = [rows(0), vec![(0, 0, GREY)]].concat();
        assert_eq!(judged(&picture(1280, 40, &points)), Ok(()));
    }

    #[test]
    fn a_screen_with_nothing_on_it_is_wrong() {
        assert_eq!(
            judged(&picture(1280, 40, &[])),
            wrong("one colour alone: nothing is written on the screen")
        );
    }

    /// Wherever a good picture is cut, and if only its last byte is gone.
    #[test]
    fn a_picture_that_is_cut_is_wrong_wherever_it_ends() {
        let whole = picture(4, 3, &[(1, 1, GREY)]);
        assert_eq!(judged(&whole), Ok(()));
        for end in 0..whole.len() {
            assert!(judged(&whole[..end]).is_err(), "cut behind {end} bytes");
        }
        assert_eq!(
            judged(&whole[..whole.len() - 1]),
            wrong("the picture says 4 by 3 points, and has 35 bytes for them")
        );
    }

    #[test]
    fn a_picture_that_says_another_size_than_it_has_is_wrong() {
        let points = [BLACK, GREY, BLACK, BLACK, BLACK, BLACK];
        let body = points.as_flattened();
        assert_eq!(judged(&with_head("P6\n3 2\n255\n", body)), Ok(()));
        let most = usize::MAX;
        for (head, words) in [
            (
                "P6\n3 1\n255\n".to_string(),
                "the picture says 3 by 1 points, and has 18 bytes for them".to_string(),
            ),
            (
                "P6\n3 3\n255\n".into(),
                "the picture says 3 by 3 points, and has 18 bytes for them".into(),
            ),
            (
                format!("P6\n{most} {most}\n255\n"),
                format!("the picture says {most} by {most} points, and has 18 bytes for them"),
            ),
            (
                "P6\n0 2\n255\n".into(),
                "the picture says 0 by 2 points, and has 18 bytes for them".into(),
            ),
        ] {
            assert_eq!(judged(&with_head(&head, body)), wrong(&words));
        }
        assert_eq!(
            judged(&with_head("P6\n0 0\n255\n", &[])),
            wrong("the picture has no point")
        );
    }

    #[test]
    fn a_head_that_is_not_qemu_s_is_wrong() {
        for (head, words) in [
            ("", "not a binary PPM: it doesn't begin with P6"),
            (
                "P3\n1 1\n255\n",
                "not a binary PPM: it doesn't begin with P6",
            ),
            ("P61 1\n255\n", "the picture's head has no width"),
            ("P6\nx 1\n255\n", "the picture's head has no width"),
            (
                "P6\n99999999999999999999999 1\n255\n",
                "the picture's head has no width",
            ),
            ("P6\n1\n", "the picture's head has no height"),
            (
                "P6\n1 1\n",
                "the picture's head has no greatest value of a colour",
            ),
            (
                "P6\n1 1\n65535\n",
                "the greatest value of a colour is 65535, and not 255",
            ),
            ("P6\n1 1\n255", "the picture ends with its head"),
        ] {
            assert_eq!(judged(head.as_bytes()), wrong(words), "{head:?}");
        }
    }
}
