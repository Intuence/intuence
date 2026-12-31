//! One condition on the release's font that only this module can ask. The rest is in
//! `tests/release.rs`.

use super::{PAIR, form, table};
use crate::Font;
use made_fonts::{A, Made, V, covers, rule, rules, with, words};
use std::fs;

const FILE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../assets/fonts/noto-sans/NotoSans-Regular.ttf"
);

/// How many tables for pairs the font's rules have, and how many of those have a number for the
/// second drawing of a pair.
fn pair_tables(font: &Font<'_>) -> (usize, usize) {
    let rules = font.rules.as_ref().expect("the font's rules can be read");
    let mut found = (0, 0);
    for &number in rules.numbers() {
        let rule = rules.rule(number).expect("a rule");
        if form(rule) != Some(PAIR) {
            continue;
        }
        for index in 0..usize::from(rule.u16(4).expect("how many tables it has")) {
            let (_, table) = table(rule, index).expect("a table");
            found.0 += 1;
            found.1 += usize::from(table.u16(6) != Some(0));
        }
    }
    found
}

/// **No rule for a pair of drawings moves the second one.** Section 5 of the text layout's plan
/// (TASKS item 445) rests on that: a line that is placed by itself then stands as it stood in its
/// paragraph, and takes no more steps (ADR-0024 T9). A pair with a number for its second drawing
/// uses that one up, so a line cut between two pairs would pair up differently.
#[test]
fn no_pair_moves_its_second_drawing() {
    let file = fs::read(FILE).unwrap();
    let (tables, moving) = pair_tables(&Font::open(&file).unwrap());
    assert!(tables > 0, "the font has rules for pairs");
    assert_eq!(moving, 0, "of {tables} tables");

    let mut made = Made::good();
    assert_eq!(pair_tables(&Font::open(&made.write()).unwrap()), (2, 0));
    // A before V: the first one's distance changes by −80, and the second one's by 10.
    let change = words([1, V, (-80_i16).cast_unsigned(), 10]);
    let moves = with(
        words([1, 0, 0x0004, 0x0004, 1, 0]),
        [(2, covers(&[A])), (10, change)],
    );
    *made.table(b"GPOS") = rules(*b"latn", &[(*b"kern", &[0])], &[rule(2, 0, &[moves])]);
    assert_eq!(pair_tables(&Font::open(&made.write()).unwrap()), (1, 1));
}
