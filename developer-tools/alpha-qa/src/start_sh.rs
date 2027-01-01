//! `start.sh`'s own words, for this tool's tests (TASKS item 428).
//!
//! This tool looks for sentences that the start file says, and its tests make up terminals that
//! have them. Both are held here against `start.sh` itself, as it stands in the tree that is
//! tested. So a sentence that the file doesn't have fails a test at once, and not only at the next
//! real start.
//!
//! This module is compiled for macOS and Linux alone, as the tests that use it are. Nothing here
//! holds the sentences of `start.cmd`, the start file for Windows.

use std::path::Path;

use crate::PRODUCT;

/// What the package puts in the place of a placeholder, as far as each test needs it.
const FILLED: [(&str, &str); 3] = [
    ("@NAME@", PRODUCT),
    ("@LOG@", "intuence-log.txt"),
    ("@QUIET_WORDS@", "2 minutes"),
];

/// The searches of [`crate::start`], as another file of this tool calls them.
const SEARCHES: [&str; 5] = [
    "start::says(",
    "start::says_after(",
    "start::says_after_without_an_if(",
    "start::number_after(",
    "start::has_row(",
];

/// `start.sh` before the package fills it in.
fn source() -> String {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../alpha-package/src/start.sh");
    std::fs::read_to_string(file).unwrap()
}

/// The quoted texts of `source`, in its order. A comment has none. A line with an escaped quotation
/// mark comes out in pieces, so a test that asks for such a row fails.
fn quoted(source: &str) -> Vec<&str> {
    source
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .flat_map(|line| line.split('"').skip(1).step_by(2))
        .collect()
}

/// `text` with `values` and then [`FILLED`] in their places.
fn filled(text: &str, values: &[(&str, &str)]) -> String {
    values
        .iter()
        .chain(&FILLED)
        .fold(text.to_owned(), |text, (place, value)| {
            text.replace(place, value)
        })
}

/// One row of a terminal: `row` is a quoted text of `source`, whole and spelled as there.
fn row(source: &str, row: &str, values: &[(&str, &str)]) -> Result<String, String> {
    if !quoted(source).contains(&row) {
        return Err(format!("start.sh doesn't say {row:?}"));
    }
    let filled = filled(row, values);
    if filled.contains(['@', '$']) {
        return Err(format!("a value is missing in {filled:?}"));
    }
    Ok(filled)
}

/// Rows as `start.sh` prints them. Each is spelled as in its source, an empty one too, and
/// `values` are what it puts in the place of a variable, or of a placeholder that isn't one of
/// [`FILLED`]. A row that the file doesn't have ends the test.
pub(crate) fn rows(rows: &[&str], values: &[(&str, &str)]) -> String {
    let source = source();
    rows.iter()
        .map(|text| row(&source, text, values).unwrap() + "\n")
        .collect()
}

/// What `start.sh` says first of a QEMU that did not end when it was asked to (TASKS item 443): that it
/// made QEMU quit, and in the other case that QEMU may still run.
pub(crate) fn qemu_stayed() -> [String; 2] {
    [
        rows(
            &[
                "",
                "QEMU did not quit when asked, so after @END_WAIT@ seconds the start file made it quit.",
            ],
            &[("@END_WAIT@", "15")],
        ),
        rows(
            &[
                "",
                "QEMU may still be running: the start file could not make sure that it ended.",
                "If you see its window, close it. If it stays, or you see none, nothing is",
                "urgent: QEMU ends at the latest when you restart your computer.",
            ],
            &[],
        ),
    ]
}

/// Whether `start.sh` has `phrase`. Its rows are joined as [`crate::start::says`] joins them, so a
/// phrase may go on in the next row. It says nothing on whether the file prints those rows one
/// after the other: only a real start shows that.
pub(crate) fn has(phrase: &str) -> bool {
    let source = source();
    let rows: Vec<&str> = quoted(&source).into_iter().map(str::trim).collect();
    filled(&rows.join(" "), &[]).contains(phrase)
}

/// Whether `start.sh` has a row that says `words` and nothing else.
pub(crate) fn has_row(words: &str) -> bool {
    quoted(&source())
        .into_iter()
        .any(|row| filled(row.trim(), &[]) == words)
}

/// Every sentence that the code of `source`, a file of this tool, looks for on a terminal. The tests
/// at the end of the file are left out.
///
/// A search has its sentence there in quotation marks, or by a name. `by_name` has each name, in the
/// order of the code, with the sentences that it stands for: none, where those aren't the start
/// file's. A search by another name, or one too many or too few, is an error. So nobody can add one
/// without saying in the test what it takes. A search that doesn't begin with `start::` isn't seen.
pub(crate) fn looked_for<'a>(
    source: &'a str,
    by_name: &[(&str, &[&'a str])],
) -> Result<Vec<&'a str>, String> {
    let (mut sentences, names): (Vec<&str>, Vec<&str>) = searches(source)
        .into_iter()
        .partition(|words| words.starts_with('"'));
    let known: Vec<&str> = by_name.iter().map(|(name, _)| *name).collect();
    if names != known {
        return Err(format!(
            "the code looks for {}, and the test knows {}",
            names.join(", "),
            known.join(", ")
        ));
    }
    for sentence in &mut sentences {
        *sentence = sentence.trim_matches('"');
    }
    for (_, named) in by_name {
        sentences.extend_from_slice(named);
    }
    Ok(sentences)
}

/// What each search in the code of `source` takes after the terminal, as it stands there.
fn searches(source: &str) -> Vec<&str> {
    let (code, _) = source
        .split_once("\n#[cfg(test)]\nmod tests {")
        .expect("the file ends with its tests");
    code.match_indices("start::")
        .filter_map(|(at, _)| {
            SEARCHES
                .iter()
                .find_map(|call| code[at..].strip_prefix(*call))
        })
        .flat_map(|rest| arguments(rest).into_iter().skip(1))
        .collect()
}

/// The arguments of a call, without the `&` before one. `rest` is the code after its opening
/// bracket.
fn arguments(rest: &str) -> Vec<&str> {
    let mut arguments = Vec::new();
    let (mut begin, mut open, mut in_text) = (0, 0, false);
    for (at, letter) in rest.char_indices() {
        match letter {
            '"' => in_text = !in_text,
            _ if in_text => {}
            ',' | ')' if open == 0 => {
                arguments.push(rest[begin..at].trim().trim_start_matches('&'));
                begin = at + 1;
                if letter == ')' {
                    break;
                }
            }
            '(' | '[' | '{' => open += 1,
            ')' | ']' | '}' => open -= 1,
            _ => {}
        }
    }
    // Nothing stands between a last comma and the bracket.
    arguments.retain(|argument| !argument.is_empty());
    arguments
}

#[test]
fn a_row_that_the_start_file_does_not_have_is_refused() {
    let made_up =
        "say \"\" \"One row of @NAME@.\" \\\n    \"  $two rows\"\n  # It says \"three\".\n";
    assert_eq!(quoted(made_up), ["", "One row of @NAME@.", "  $two rows"]);
    let of = |text, values: &[(&str, &str)]| row(made_up, text, values);
    assert_eq!(
        of("One row of @NAME@.", &[]),
        Ok(format!("One row of {PRODUCT}."))
    );
    assert_eq!(of("  $two rows", &[("$two", "2")]), Ok("  2 rows".into()));
    // A part of a row, another word in it, a comment's words, and a value that nobody gave.
    for text in [
        "One row",
        "One row of The System.",
        "three",
        "  2 rows",
        "  $two rows",
    ] {
        assert!(of(text, &[]).is_err(), "{text}");
    }
    // The real file, with a sentence that this tool's tests had before TASKS item 428.
    let real = source();
    let ended = "finished its checks, and then it stopped by itself.";
    assert!(row(&real, &format!("@NAME@ {ended}"), &[]).is_ok());
    assert!(row(&real, &format!("The System {ended}"), &[]).is_err());
    assert!(has(&format!("{PRODUCT} {ended}")));
    assert!(!has(&format!("The System {ended}")));
    assert!(has_row(&format!("{PRODUCT} {ended}")));
    // A part of that row is a phrase, and no row.
    assert!(has(ended));
    assert!(!has_row(ended));
}

#[test]
fn a_search_that_the_test_does_not_know_is_refused() {
    let code = r#"
fn code() {
    let both = start::says(&seen.text(1, [2]), "One, (two")
        && !start::says(terminal, &other);
    let third = start::says_after(
        &said,
        &from,
        "three",
    );
    start::number_after(terminal, row).or_else(|| start::ended(terminal, "four"));
    start::has_row(terminal, "Five.") || start::says(terminal, start::SIX)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn test() { start::says(terminal, "seven"); start::says(terminal, eight); }
}
"#;
    let known: [(&str, &[&str]); 4] = [
        ("other", &["a", "b"]),
        ("from", &[]),
        ("row", &["c"]),
        ("start::SIX", &["d"]),
    ];
    assert_eq!(
        looked_for(code, &known),
        Ok(vec!["One, (two", "three", "Five.", "a", "b", "c", "d"])
    );
    // A name that the test doesn't know, one too many, and one that is another now.
    assert_eq!(
        looked_for(code, &known[..3]),
        Err(
            "the code looks for other, from, row, start::SIX, and the test knows other, from, row"
                .to_owned()
        )
    );
    let more: [(&str, &[&str]); 1] = [("more", &[])];
    assert!(looked_for(code, &[&known[..], &more].concat()).is_err());
    let renamed = code.replace("&other", "&another");
    assert!(looked_for(&renamed, &known).is_err());
}
