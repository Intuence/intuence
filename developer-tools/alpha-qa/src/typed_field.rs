//! Row K12's typed part: numbered lines, until the typing program's page says that there is more above (ADR-0024, T12;
//! owner item 663; TASKS items 425 and 444).
//!
//! **The tool knows no letter of this page.** It sees where pixels change, and that tells two things apart:
//!
//! - A typed line changes the page from the line before on, which the cursor leaves. So each change begins lower than
//!   the one before it, as long as the field has room.
//! - The words on more above have a row of their own over the field, which is empty until then. So they are the first
//!   change above the first line, and the lines that stood until then are the field's.
//!
//! If the first line goes and those words don't come, the changes begin higher again, and not above the first line.
//!
//! **Whether the words on the page are right and whole only a kept picture says,** one that somebody has read once
//! ([`KEPT`]). ADR-0024 promises the same pixels on every computer.

use crate::ppm::Image;
use crate::report::Outcome;

/// How many numbered lines are typed. No field on a screen of 640 by 400 pixels has room for as many.
pub const MOST: usize = 9;
/// How many the field has to show at least (ADR-0024, X12 (b)).
pub const FEWEST: usize = 3;

/// The SHA-256 of three pictures' files that somebody has read: the page before any key, the last one without the
/// words on more above, and the first one with them, with six lines in the field each time.
///
/// Two AI sessions read them on 2027-01-01, each alone, and both found every word of ADR-0024's T12 there and whole. One
/// of the two had written those words itself. No person has read them. If the program's page or its font changes, these
/// are `None` again until somebody has read the new ones.
pub const KEPT: Option<[&str; 3]> = Some([
    "57b27b933ba1f1b032a397202811b5014e0202c352877d77b48373ce54b7e2dc",
    "556e665582a740a326690cb6b96f2258a2483bf41656b6dd52f1fa9164bef60b",
    "4b9d2d9bc5e4d532118b3da3d77093bb3cf7174d6485cd9842ab6547f98954dc",
]);

/// The first row of pixels in which the two differ.
fn first_row(one: &Image, other: &Image) -> Option<usize> {
    if (one.width, one.height) != (other.width, other.height) {
        return Some(0);
    }
    let row = one.width.max(1) * 3;
    one.rgb
        .chunks(row)
        .zip(other.rgb.chunks(row))
        .position(|(one, other)| one != other)
}

/// How many lines stood in the field before the words on more above came. `pages` are the page before any key and the
/// one after each numbered line, in their order. `Err` says what the field did in place of that.
pub fn lines(pages: &[Image]) -> Result<usize, String> {
    let changes: Vec<usize> = pages
        .windows(2)
        .map(|pair| first_row(&pair[0], &pair[1]))
        .collect::<Option<_>>()
        .ok_or("a line changed nothing on the page")?;
    let Some((&top, behind)) = changes.split_first() else {
        return Err("no line was typed".to_owned());
    };
    // `stood` lines are on the page before the change that is looked at.
    for (stood, change) in (1..).zip(behind) {
        if *change < top {
            let again = behind[stood..].iter().any(|later| *later < top);
            return if again {
                Err("the words above the field changed once more".to_owned())
            } else {
                Ok(stood)
            };
        }
        if stood > 1 && *change <= changes[stood - 1] {
            return Err(format!(
                "after line {} the field's first line was another one, and no words came above it",
                stood + 1
            ));
        }
    }
    Err(format!(
        "no words came above the field within {} lines",
        changes.len()
    ))
}

/// The three of the pages that somebody has to read, counted from 0, where `lines` stood in the field.
#[must_use]
pub fn to_read(lines: usize) -> [usize; 3] {
    [0, lines, lines + 1]
}

/// What row K12 says where `lines` stood in the field. `names` are the files of [`to_read`]'s pages, `hashes` their
/// SHA-256, and `kept` those that somebody has read.
#[must_use]
pub fn judge(
    lines: usize,
    names: &[String; 3],
    hashes: &[String; 3],
    kept: Option<[&str; 3]>,
) -> (Outcome, String) {
    let stood = format!(
        "{lines} numbered lines stood in the field before words came above it, where at least {FEWEST} have to"
    );
    if lines < FEWEST {
        return (Outcome::Failed, stood);
    }
    let Some(kept) = kept else {
        return (
            Outcome::ForAPerson,
            format!(
                "{stood}. Somebody has to read {}: each word of ADR-0024's T12 whole, the row above the field empty in the first two, and the words on more above in the third",
                names.join(", ")
            ),
        );
    };
    let other: Vec<&str> = names
        .iter()
        .zip(hashes.iter().zip(kept))
        .filter(|(_, (hash, kept))| hash != kept)
        .map(|(name, _)| name.as_str())
        .collect();
    if other.is_empty() {
        (
            Outcome::Passed,
            format!("{stood}. The three pages are the kept pictures, to the last pixel"),
        )
    } else {
        (
            Outcome::Failed,
            format!(
                "{stood}. Not the kept picture, so a word may be cut, missing or another one: {}",
                other.join(", ")
            ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHITE: [u8; 3] = [255; 3];
    /// The made-up page's rows of pixels: where the words on more above stand, the first line, and a line's height.
    const MORE: usize = 6;
    const FIELD: usize = 12;
    const LINE: usize = 4;

    fn bar(image: &mut Image, x: usize, y: usize, width: usize) {
        for (dx, dy) in (0..width).flat_map(|dx| [(dx, 0), (dx, 1)]) {
            image.set(x + dx, y + dy, WHITE);
        }
    }

    /// A page with these numbered lines in view, each as a bar as long as its number, and the cursor behind the last.
    fn page(view: std::ops::RangeInclusive<usize>, more: bool) -> Image {
        let mut image = Image::filled(40, 60, [0; 3]);
        bar(&mut image, 2, 1, 30);
        if more {
            bar(&mut image, 2, MORE, 20);
        }
        let rows = view.clone().count();
        for (row, number) in view.enumerate() {
            bar(&mut image, 2, FIELD + row * LINE, number);
        }
        bar(&mut image, 30, FIELD + rows.saturating_sub(1) * LINE, 1);
        image
    }

    /// The pages of a field with room for `room` lines. The words come once `late` more lines than that are typed.
    fn pages(room: usize, late: usize) -> Vec<Image> {
        (0..=MOST)
            .map(|typed| {
                let first = typed.saturating_sub(room) + 1;
                page(first..=typed, typed > room + late)
            })
            .collect()
    }

    #[test]
    fn the_lines_are_counted_until_the_words_come() {
        for room in 1..MOST {
            assert_eq!(lines(&pages(room, 0)), Ok(room));
        }
        // All lines fit, so no words come.
        for room in [MOST, MOST + 1] {
            let why = lines(&pages(room, 0)).unwrap_err();
            assert_eq!(why, "no words came above the field within 9 lines");
        }
    }

    #[test]
    fn a_field_that_goes_on_without_the_words_is_told() {
        for (room, late) in [(3, 1), (3, 9), (4, 2), (2, 1)] {
            let why = lines(&pages(room, late)).unwrap_err();
            let line = room + 1;
            assert!(
                why.starts_with(&format!(
                    "after line {line} the field's first line was another"
                )),
                "{room}, {late}: {why}"
            );
        }
        // The words go again, though nothing was taken out.
        let mut gone = pages(3, 0);
        gone[6] = page(4..=6, false);
        assert_eq!(
            lines(&gone).unwrap_err(),
            "the words above the field changed once more"
        );
        // A line that is typed out of view.
        let mut same = pages(3, 0);
        same[4] = same[3].clone();
        assert_eq!(
            lines(&same).unwrap_err(),
            "a line changed nothing on the page"
        );
        assert!(lines(&[]).is_err() && lines(&pages(3, 0)[..1]).is_err());
        // A page of another size is another page from its first row on.
        let small = Image::filled(1, 1, [0; 3]);
        assert_eq!(first_row(&small, &same[0]), Some(0));
    }

    #[test]
    fn each_kept_hash_can_be_a_file_s() {
        // A hash with a letter too few would fail the row in each run, and two alike would mean the same page twice.
        let kept = KEPT.iter().flatten().collect::<Vec<_>>();
        for (n, hash) in kept.iter().enumerate() {
            let hex = hash
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
            assert!(hash.len() == 64 && hex, "not a SHA-256: {hash}");
            assert!(!kept[..n].contains(hash), "there twice: {hash}");
        }
    }

    #[test]
    fn three_lines_and_the_kept_pictures_make_the_row_pass() {
        let three = |words: [&str; 3]| words.map(str::to_owned);
        let (names, hashes) = (three(["one", "two", "three"]), three(["a", "b", "c"]));
        let judged = |lines, kept| judge(lines, &names, &hashes, kept);
        assert_eq!(to_read(3), [0, 3, 4]);
        for lines in [3, 4] {
            assert_eq!(judged(lines, Some(["a", "b", "c"])).0, Outcome::Passed);
        }
        // Two lines are too few, whatever the pictures are.
        for kept in [None, Some(["a", "b", "c"])] {
            let (outcome, words) = judged(2, kept);
            assert_eq!(outcome, Outcome::Failed);
            assert!(words.starts_with("2 numbered lines"), "{words}");
        }
        let (outcome, words) = judged(3, None);
        assert_eq!(outcome, Outcome::ForAPerson);
        assert!(words.contains("read one, two, three:"), "{words}");
        // Each of the three counts.
        for (kept, name) in [
            (["x", "b", "c"], "one"),
            (["a", "x", "c"], "two"),
            (["a", "b", "x"], "three"),
        ] {
            let (outcome, words) = judged(3, Some(kept));
            assert_eq!(outcome, Outcome::Failed);
            assert!(words.ends_with(&format!("another one: {name}")), "{words}");
        }
    }
}
