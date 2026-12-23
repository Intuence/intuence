//! Holding a page read from the screen against `docs/design/ALPHA_SCREENS.md`, row by row and
//! letter by letter (D1, D3).
//!
//! The screens' page gives each page as a `text` block: page 1 under its heading, and the last
//! page in each of its three cases. Every row of those blocks is fixed but for what the kernel
//! fills in, as the page's table says: the counts, the marks of the progress rows and their note,
//! each status row's words, and the failures with their texts. Those are allowed to differ only
//! where the screens' page itself gives the other words: a status row's or a failure's text must
//! be found, whole, in the screens' page.
//!
//! The first row of both pages says which alpha the build is, or that it is none and its version.
//! It must be the one of the package's own version, letter for letter
//! ([`Screens::expect_version`], TASKS item 403).

use crate::{Result, error};

/// The screens' page, from the repository's root. It is read when the tool runs and never
/// compiled in: the merge rule (TASKS item 229) keeps documents out of programs, since a change to
/// a document alone runs only `check`. This crate's tests read it too, and `check` runs them.
pub const DOCUMENT: &str = "docs/design/ALPHA_SCREENS.md";

/// The rows of page 1 that stand before the progress, which never change but for the fields.
const FIRST_FIXED: usize = 18;
/// What the first row of both pages begins with, up to the words for which build it is.
const TITLE: &str = "  Intuence Operating System, ";
/// What stands in the screens' page before the version of the alpha that its blocks show.
const ALPHA_VERSION: &str = "which reads the version: `";
/// Why no first row is right: the package is another alpha or a release, or it names no version.
const NO_TITLE: &str = "the screens' page shows no first row for the package's version";
/// The note that may stand beside a progress row.
const NOTE: &str = "One X is expected in this row.";
/// What the last page's result row begins with.
const RESULT: &str = "  RESULT: ";

/// Which page a screen holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Page 1, with the progress.
    First,
    /// The last page, with the result.
    Last,
    /// Neither: the firmware's or the loader's screen, or the log.
    Other,
}

/// The screens' page, read.
#[derive(Debug, Clone)]
pub struct Screens {
    /// The first row that both pages must have, or none where no row is right.
    title: Option<String>,
    /// The version of the alpha that the blocks show.
    alpha: String,
    /// The first row of a build that is no alpha, with the version that the page has there.
    other: String,
    first: Vec<String>,
    cases: [Vec<String>; 3],
    /// The whole page, for words a row may have where the blocks show other ones.
    text: String,
}

/// The marks of page 1's progress rows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Marks {
    /// Checks that passed.
    pub dots: usize,
    /// Checks that failed.
    pub xs: usize,
    /// Checks not measured or not checked.
    pub queries: usize,
    /// Rows that have the note beside them.
    pub notes: usize,
}

impl Marks {
    /// Every mark.
    #[must_use]
    pub fn total(&self) -> usize {
        self.dots + self.xs + self.queries
    }
}

/// The last page, read into its parts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Last {
    /// The sentence after "RESULT: ".
    pub result: String,
    /// Each status row: its name and its words.
    pub rows: Vec<(String, String)>,
    /// Each failure's first row, without its margin, and the rows of its text.
    pub failures: Vec<(String, Vec<String>)>,
    /// The rows after the failures.
    pub closing: Vec<String>,
}

/// Which page `rows` hold.
#[must_use]
pub fn kind(rows: &[String]) -> Kind {
    let starts = |prefix: &str| rows.iter().any(|row| row.starts_with(prefix));
    if !rows.first().is_some_and(|row| row.starts_with(TITLE)) {
        Kind::Other
    } else if starts(RESULT) {
        Kind::Last
    } else if starts("  Running ") {
        Kind::First
    } else {
        Kind::Other
    }
}

impl Screens {
    /// Reads the screens' page: the first `text` block after page 1's heading, and after each of
    /// the last page's three cases.
    pub fn parse(text: &str) -> Result<Self> {
        let block = |heading: &str| -> Result<Vec<String>> {
            let Some(at) = text.find(heading) else {
                return error(format!("the screens' page has no heading {heading:?}"));
            };
            let rest = &text[at..];
            let Some(open) = rest.find("```text\n") else {
                return error(format!("the screens' page has no block after {heading:?}"));
            };
            let body = &rest[open + "```text\n".len()..];
            let Some(close) = body.find("\n```") else {
                return error(format!("the block after {heading:?} does not end"));
            };
            Ok(body[..close].lines().map(str::to_owned).collect())
        };
        let quoted = |before: &str| -> Result<String> {
            match text
                .split_once(before)
                .and_then(|(_, rest)| rest.split_once('`'))
            {
                Some((words, _)) => Ok(words.to_owned()),
                None => error(format!(
                    "the screens' page has nothing in backquotes after {before:?}"
                )),
            }
        };
        let first = block("## Page 1:")?;
        let screens = Self {
            title: first.first().cloned(),
            alpha: quoted(ALPHA_VERSION)?,
            other: format!("{TITLE}{}", quoted(&format!("| `{TITLE}"))?),
            first,
            cases: [
                block("### In case (a)")?,
                block("### In case (b)")?,
                block("### In case (c)")?,
            ],
            text: text.to_owned(),
        };
        if screens.first.len() != FIRST_FIXED + 6 {
            return error(format!(
                "page 1's block has {} rows, not {}",
                screens.first.len(),
                FIRST_FIXED + 6
            ));
        }
        // Case (c)'s block shows only what differs from the others, and has no first row.
        if screens.cases[..2]
            .iter()
            .any(|case| case.first() != screens.title.as_ref())
        {
            return error("the blocks of the screens' page do not have one first row");
        }
        Ok(screens)
    }

    /// Takes the first row that a package of `version` must show: the blocks' own for the alpha
    /// that they show, and for a build that is no alpha its row, with that version at its end, in
    /// the same column. No row is right for another alpha, for a release or without a version, so
    /// each page of such a package fails until the screens' page shows that build.
    pub fn expect_version(&mut self, version: &str) {
        let pre = version.split_once('-').map(|(_, pre)| pre);
        let another_alpha = pre
            .and_then(|pre| pre.strip_prefix("alpha."))
            .is_some_and(|number| number.bytes().all(|b| b.is_ascii_digit()));
        self.title = if version == self.alpha {
            self.first.first().cloned()
        } else if pre.is_none() || another_alpha {
            None
        } else {
            let end = self.other.rfind(' ').unwrap_or(0);
            let words = self.other[..end].trim_end();
            let width = self.other.len() - words.len();
            Some(format!("{words}{version:>width$}"))
        };
    }

    /// The first row that both pages must have, or none where no row is right.
    #[must_use]
    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }

    /// What is wrong with the first row `seen` of either page, if anything is.
    fn title_problem(&self, seen: &str) -> Option<String> {
        match &self.title {
            Some(title) if seen == title => None,
            Some(title) => Some(format!("row 1: {seen:?}, not {title:?}")),
            None => Some(format!("row 1: {seen:?}, but {NO_TITLE}")),
        }
    }

    /// Holds page 1 against its block. Gives the marks, or each difference in words.
    pub fn check_first(&self, rows: &[String]) -> std::result::Result<Marks, Vec<String>> {
        let mut problems = Vec::new();
        let row = |i: usize| rows.get(i).map_or("", String::as_str);
        problems.extend(self.title_problem(row(0)));
        for (i, template) in self.first.iter().take(FIRST_FIXED).enumerate().skip(1) {
            if !same(template, row(i), template.contains("Running ")) {
                problems.push(format!("row {}: {:?}, not {:?}", i + 1, row(i), template));
            }
        }
        let column = self.first[FIRST_FIXED]
            .find(['.', 'X'])
            .unwrap_or(self.first[FIRST_FIXED].len());
        let mut marks = Marks::default();
        for (i, template) in self.first.iter().enumerate().skip(FIRST_FIXED) {
            let name = template.get(..column).unwrap_or(template).trim_end();
            let seen = row(i);
            let (head, rest) = (
                seen.get(..column).unwrap_or(seen),
                seen.get(column..).unwrap_or(""),
            );
            if head.trim_end() != name || head.len() < name.len() {
                problems.push(format!("row {}: {seen:?}, not the row {name:?}", i + 1));
                continue;
            }
            let after = rest.trim_start_matches(['.', 'X', '?']);
            for mark in rest[..rest.len() - after.len()].chars() {
                match mark {
                    '.' => marks.dots += 1,
                    'X' => marks.xs += 1,
                    _ => marks.queries += 1,
                }
            }
            match after.trim_start() {
                "" => {}
                NOTE if !after.starts_with(NOTE) => marks.notes += 1,
                other => problems.push(format!("row {}: {other:?} after its marks", i + 1)),
            }
        }
        for (i, extra) in rows.iter().enumerate().skip(self.first.len()) {
            if !extra.is_empty() {
                problems.push(format!("row {}: {extra:?}, where the page has none", i + 1));
            }
        }
        if problems.is_empty() {
            Ok(marks)
        } else {
            Err(problems)
        }
    }

    /// Holds the last page against the three cases. Gives it read into its parts, or each
    /// difference in words.
    pub fn check_last(&self, rows: &[String]) -> std::result::Result<Last, Vec<String>> {
        let mut problems = Vec::new();
        let (a, mut last) = (&self.cases[0], Last::default());
        // A result longer than its row goes on in the next one, under its first letter (the
        // screens' page, on the four new results). The rows after it then stand one lower: `at`
        // gives the row on the screen of the page's row `i`, as case (a) numbers it.
        let under = " ".repeat(RESULT.len());
        let wrap = usize::from(
            rows.get(2).is_some_and(|r| r.starts_with(RESULT))
                && rows.get(3).is_some_and(|r| {
                    r.strip_prefix(under.as_str())
                        .is_some_and(|rest| !rest.is_empty() && !rest.starts_with(' '))
                }),
        );
        let at = |i: usize| if i >= 3 { i + wrap } else { i };
        let row = |i: usize| rows.get(at(i)).map_or("", String::as_str);
        problems.extend(self.title_problem(row(0)));
        for i in [1, 3] {
            if !row(i).is_empty() {
                problems.push(format!(
                    "row {}: {:?}, where the page has an empty row",
                    at(i) + 1,
                    row(i)
                ));
            }
        }
        match row(2).strip_prefix(RESULT) {
            Some(result) if wrap == 1 => {
                last.result = format!("{result} {}", rows[3].trim_start());
            }
            Some(result) => last.result = result.to_owned(),
            None => problems.push(format!("row 3: {:?}, not the result", row(2))),
        }
        if row(4) != a[4] {
            problems.push(format!("row {}: {:?}, not {:?}", at(4) + 1, row(4), a[4]));
        }
        // The status rows: their names in the order of case (a), each with its words, the
        // picture's row only if the build has one.
        let mut i = 5;
        for template in a.iter().skip(5).take_while(|t| !t.is_empty()) {
            let name = template.trim_start().split(' ').next().unwrap_or("");
            let column = template.len() - template.trim_start().len() + name.len();
            let text_at = column + template[column..].len() - template[column..].trim_start().len();
            let seen = row(i);
            if seen.get(..text_at).map(str::trim) != Some(name) {
                if name == "Picture" {
                    continue;
                }
                problems.push(format!("row {}: {seen:?}, not the row {name:?}", at(i) + 1));
                i += 1;
                continue;
            }
            let words = &seen[text_at..];
            if words != &template[text_at..] && !self.has(words) {
                problems.push(format!(
                    "row {}: the words {words:?} are not on the screens' page",
                    at(i) + 1
                ));
            }
            last.rows.push((name.to_owned(), words.to_owned()));
            i += 1;
        }
        if !row(i).is_empty() {
            problems.push(format!(
                "row {}: {:?}, where the page has an empty row",
                at(i) + 1,
                row(i)
            ));
        }
        i += 1;
        // The failures, each with the rows of its text, then an empty row.
        while row(i).starts_with("  ") && !row(i).starts_with("    ") && !self.closes(row(i)) {
            let head = row(i)[2..].to_owned();
            let named = ["FAILED: ", "NOT CHECKED: ", "NOT MEASURED: ", "And "]
                .iter()
                .any(|p| head.starts_with(p));
            if !named {
                problems.push(format!(
                    "row {}: {:?}, not a failure's row",
                    at(i) + 1,
                    row(i)
                ));
            }
            i += 1;
            let mut text = Vec::new();
            while let Some(words) = row(i).strip_prefix("    ") {
                if !self.has(words) {
                    problems.push(format!(
                        "row {}: the words {words:?} are not on the screens' page",
                        at(i) + 1
                    ));
                }
                text.push(words.to_owned());
                i += 1;
            }
            last.failures.push((head, text));
            if row(i).is_empty() {
                i += 1;
            }
        }
        // The rows after the failures: case (a)'s, but for the row about "degraded", which may
        // be another case's, or none when every check passed.
        let closing_a: Vec<&String> = a.iter().rev().take_while(|t| !t.is_empty()).collect();
        let fixed: Vec<&str> = closing_a
            .iter()
            .rev()
            .map(|t| t.as_str())
            .filter(|t| !t.contains("\"degraded\""))
            .collect();
        let seen: Vec<&str> = rows[at(i).min(rows.len())..]
            .iter()
            .map(String::as_str)
            .take_while(|r| !r.is_empty())
            .collect();
        let mut others = seen.iter().filter(|r| !fixed.contains(r));
        let mut kept: Vec<&str> = seen.iter().copied().filter(|r| fixed.contains(r)).collect();
        kept.dedup();
        if kept != fixed {
            problems.push(format!(
                "the rows at its end are {seen:?}, without {fixed:?} in that order"
            ));
        }
        if let Some(other) = others.next() {
            let known = self
                .cases
                .iter()
                .any(|case| case.iter().any(|t| t == other));
            let start_here = other.trim_start() == "START-HERE.txt says how to report it.";
            if !(known || start_here && self.has(other.trim_start())) {
                problems.push(format!("the row {other:?} is not on the screens' page"));
            }
            if let Some(more) = others.next() {
                problems.push(format!("the row {more:?} is one row too many at the end"));
            }
        }
        last.closing = seen.iter().map(|r| (*r).to_owned()).collect();
        let after = at(i) + seen.len();
        for (n, extra) in rows.iter().enumerate().skip(after) {
            if !extra.is_empty() {
                problems.push(format!(
                    "row {}: {extra:?}, after the end of the page",
                    n + 1
                ));
            }
        }
        if problems.is_empty() {
            Ok(last)
        } else {
            Err(problems)
        }
    }

    /// Whether `words` stand whole somewhere on the screens' page.
    fn has(&self, words: &str) -> bool {
        !words.trim().is_empty() && self.text.contains(words)
    }

    /// Whether `row` is one of the rows after the failures.
    fn closes(&self, row: &str) -> bool {
        self.cases.iter().any(|case| {
            case.iter()
                .rev()
                .take_while(|t| !t.is_empty())
                .any(|t| t == row)
        }) || row.trim_start() == "START-HERE.txt says how to report it."
    }
}

/// Whether `seen` is `template`, letter by letter. With `fields`, each version, number and run
/// of two or more spaces of `template` may be another one of its kind.
fn same(template: &str, seen: &str, fields: bool) -> bool {
    if !fields {
        return template == seen;
    }
    let (t, s): (Vec<char>, Vec<char>) = (template.chars().collect(), seen.chars().collect());
    let (mut i, mut j) = (0, 0);
    while i < t.len() {
        let version = |c: &char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+');
        if t[i].is_ascii_digit() {
            let run = |v: &[char], k: usize| k + v[k..].iter().take_while(|c| version(c)).count();
            let (ti, sj) = (run(&t, i), run(&s, j));
            if sj == j || !s[j].is_ascii_digit() {
                return false;
            }
            (i, j) = (ti, sj);
        } else if t[i] == ' ' && t.get(i + 1) == Some(&' ') {
            let gap = |v: &[char], k: usize| k + v[k..].iter().take_while(|&&c| c == ' ').count();
            let (ti, sj) = (gap(&t, i), gap(&s, j));
            if sj == j {
                return false;
            }
            (i, j) = (ti, sj);
        } else if s.get(j) == Some(&t[i]) {
            (i, j) = (i + 1, j + 1);
        } else {
            return false;
        }
    }
    j == s.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The repository's screens' page, read as the tool reads it.
    fn document() -> String {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::fs::read_to_string(root.join(DOCUMENT)).unwrap()
    }

    fn rows(text: &str) -> Vec<String> {
        text.lines().map(str::to_owned).collect()
    }

    #[test]
    fn fields_may_differ_and_nothing_else() {
        let row = "  Running 84 checks:    an example";
        assert!(same(row, row, true));
        assert!(same(row, "  Running 112 checks:   an example", true));
        assert!(!same(row, "  Running 84 cheques:    an example", true));
        assert!(!same(row, "  Runing 84 checks:    an example", true));
        assert!(!same("  about 8 seconds", "  about 9 seconds", false));
        assert!(!same(row, &format!("{row}."), true));
    }

    /// TASKS item 403: on both pages the first row must be the one of the package's own version.
    /// Each build's own row passes, and every other one is refused: the next alpha's, Alpha 1's on
    /// a build after it, that build's on Alpha 1, another version's, and none. For another alpha,
    /// for a release and without a version every row is refused, the "not an alpha" row with that
    /// version at its end too, and the problem says why.
    #[test]
    fn the_first_row_is_the_one_of_the_packages_version() {
        let alpha = "  Intuence Operating System, Alpha 1                  A development snapshot";
        let next = "  Intuence Operating System, Alpha 2                  A development snapshot";
        let after = "  Intuence Operating System, not an alpha                  0.1.0-alpha.1.dev";
        let later = "  Intuence Operating System, not an alpha                 0.1.0-alpha.12.dev";
        let wrong = "  Intuence Operating System, not an alpha                      0.1.0-alpha.2";
        let bare = "  Intuence Operating System, not an alpha                              0.1.0";
        let rows = [alpha, next, after, later, wrong, bare, ""];
        for (version, right) in [
            ("0.1.0-alpha.1", Some(alpha)),
            ("0.1.0-alpha.1.dev", Some(after)),
            ("0.1.0-alpha.12.dev", Some(later)),
            // Not until the screens' page shows Alpha 2 or a release, and not where the package
            // names no version.
            ("0.1.0-alpha.2", None),
            ("0.1.0", None),
            ("", None),
        ] {
            let mut screens = Screens::parse(&document()).unwrap();
            screens.expect_version(version);
            for row in rows {
                let (mut first, mut last) = (screens.first.clone(), screens.cases[0].clone());
                first[0] = row.to_owned();
                last[0] = row.to_owned();
                for passes in [
                    screens.check_first(&first).is_ok(),
                    screens.check_last(&last).is_ok(),
                ] {
                    assert_eq!(passes, Some(row) == right, "{version:?}, {row:?}");
                }
            }
            let result = screens.check_first(&screens.first);
            let why = result.err().unwrap_or_default();
            let said = why.iter().any(|w| w.ends_with(NO_TITLE));
            assert_eq!(said, right.is_none(), "{version:?}: {why:?}");
        }
    }

    #[test]
    fn the_screens_own_blocks_pass() {
        let screens = Screens::parse(&document()).unwrap();
        let marks = screens.check_first(&screens.first).unwrap();
        assert_eq!(marks.xs, 1);
        assert_eq!(marks.notes, 1);
        assert!(marks.dots > 0);
        let last = screens.check_last(&screens.cases[0]).unwrap();
        assert_eq!(
            last.result,
            "83 of 84 checks passed. 1 FAILED, as expected here."
        );
        assert_eq!(last.rows.len(), 6);
        assert_eq!(last.failures.len(), 1);
        assert_eq!(last.failures[0].1.len(), 3);
        let both = screens.check_last(&screens.cases[1]).unwrap();
        assert_eq!(both.failures.len(), 2);
    }

    #[test]
    fn knows_each_page() {
        let screens = Screens::parse(&document()).unwrap();
        assert_eq!(kind(&screens.first), Kind::First);
        assert_eq!(kind(&screens.cases[0]), Kind::Last);
        assert_eq!(kind(&rows("intuence-kernel: console")), Kind::Other);
    }

    #[test]
    fn a_letter_changed_or_a_row_moved_fails() {
        let screens = Screens::parse(&document()).unwrap();
        let mut first = screens.first.clone();
        first[3] = first[3].replace("NEVER", "Never");
        assert!(screens.check_first(&first).unwrap_err()[0].starts_with("row 4:"));
        let mut first = screens.first.clone();
        first[20] = first[20].replace("....X", "....Y");
        assert!(screens.check_first(&first).is_err());
        let mut last = screens.cases[0].clone();
        last[13] = "  FAILED: speculation controls (expected here)".to_owned();
        last[14] =
            "    Its software processor has none of the guards that keep one program".to_owned();
        assert!(screens.check_last(&last).is_err());
        let mut last = screens.cases[0].clone();
        last.swap(20, 21);
        assert!(screens.check_last(&last).is_err());
    }

    #[test]
    fn other_words_pass_where_the_screens_page_gives_them() {
        let screens = Screens::parse(&document()).unwrap();
        let mut last = screens.cases[0].clone();
        last[8] = "  Disk       Not tested. No disk of a kind it knows was found.".to_owned();
        let read = screens.check_last(&last).unwrap();
        assert_eq!(
            read.rows[3].1,
            "Not tested. No disk of a kind it knows was found."
        );
        last[8] = "  Disk       Not tested. No disk was found.".to_owned();
        assert!(screens.check_last(&last).is_err());
    }

    #[test]
    fn a_result_longer_than_its_row_goes_on_in_the_next() {
        // The screens' page: the four new results are longer than their row, so each goes on in
        // the next. Report 6 (TASKS item 258) found five planted failures read as wrong pages.
        let screens = Screens::parse(&document()).unwrap();
        let mut last = screens.cases[0].clone();
        last[2] = "  RESULT: 85 of 87 checks passed. 2 FAILED (1 of them expected here). Please"
            .to_owned();
        last.insert(3, "          report it.".to_owned());
        let read = screens.check_last(&last).unwrap();
        assert_eq!(
            read.result,
            "85 of 87 checks passed. 2 FAILED (1 of them expected here). Please report it."
        );
        assert_eq!(read.rows.len(), 6);
        // A row that does not stand under the result is no part of it.
        let mut last = screens.cases[0].clone();
        last.insert(3, "  report it.".to_owned());
        assert!(screens.check_last(&last).is_err());
    }

    #[test]
    fn refuses_a_screens_page_without_its_blocks() {
        assert!(Screens::parse("# nothing here").is_err());
    }
}
