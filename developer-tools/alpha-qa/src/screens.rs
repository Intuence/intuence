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
//!
//! A check that had nothing to test has a mark of its own on page 1, and a row of its own on the
//! last page (TASKS item 430). Their words are the screens' page's. Which checks may stand there
//! as expected is this tool's own list ([`empty::LIST`]).

use crate::{Result, empty, error};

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
/// Alpha 2 (TASKS item 425): its version, how the blocks' own first row begins, and how Alpha 2's
/// does. It is the blocks' row with that number and no other change, and the screens' page's table
/// must say the same ([`table_rows`]). No alpha after it has a row here, so somebody has to give it
/// one before its pages can pass.
const ALPHA_2: [&str; 3] = [
    "0.1.0-alpha.2",
    "  Intuence Operating System, Alpha 1 ",
    "  Intuence Operating System, Alpha 2 ",
];
/// How the first row of a build that is no alpha begins. Its version stands at its end.
const NO_ALPHA: &str = "  Intuence Operating System, not an alpha ";
/// How a row of the screens' page's table begins whose words are a whole row of a page: with the
/// margin that each of those has.
const TABLE_ROW: &str = "| `  ";
/// Why no first row is right: the package is another alpha or a release, or it names no version.
const NO_TITLE: &str = "the screens' page shows no first row for the package's version";
/// The note that may stand beside a progress row.
const NOTE: &str = "One X is expected in this row.";
/// What the last page's result row begins with.
const RESULT: &str = "  RESULT: ";
/// What page 1's legend says of a dash, where checks with nothing to test have a mark of their own
/// (TASKS item 430). A page without these words is of the time before.
const DASH: &str = "A dash means nothing to test.";
/// How a row of the last page begins that names checks which had nothing to test, as expected.
const NOTHING: &str = "  Nothing to test";
/// How the row begins of those that should have had something.
const NOTHING_UNEXPECTED: &str = "  NOTHING TO TEST: ";
/// How the row under it ends that says how many more there are, where not all are named.
const FOLDED: &str = " more. The end of the full record names them all.";
/// How many columns a page has, by the screens' page ("Size").
const COLUMNS: usize = 80;

/// How many rows of the last page the checks `names` take after "NOTHING TO TEST: ", with none of
/// them folded away. A row breaks only after a comma, and the next one is set in by four columns.
#[must_use]
pub fn rows_for(names: &[&str]) -> usize {
    let mut rows = 1;
    let mut used = NOTHING_UNEXPECTED.len();
    for (at, name) in names.iter().enumerate() {
        let name = name.len() + usize::from(at + 1 < names.len());
        if at == 0 {
            used += name;
        } else if used + 1 + name <= COLUMNS {
            used += 1 + name;
        } else {
            rows += 1;
            used = 4 + name;
        }
    }
    rows
}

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
    /// Alpha 2's first row, or none on a page of the time before, whose table doesn't have it.
    alpha_2: Option<String>,
    first: Vec<String>,
    cases: [Vec<String>; 3],
    /// The whole page, for words a row may have where the blocks show other ones.
    text: String,
    /// The row under the checks that should have had something to test, as the page's own block has
    /// it, or none where the page has no such block.
    needs: Option<String>,
    /// What decides which checks the package may leave without a test ([`empty::allowed`]). Until
    /// its version is given, it counts as one for testers, and until a start of it has come to QEMU,
    /// as one whose machine has the keyboard's controller. Those may leave the fewest.
    package: empty::Package,
}

/// The marks of page 1's progress rows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Marks {
    /// Checks that passed.
    pub dots: usize,
    /// Checks that failed.
    pub xs: usize,
    /// Checks not measured or not checked, and those that should have had something to test.
    pub queries: usize,
    /// Checks that had nothing to test, as expected.
    pub dashes: usize,
    /// Rows that have the note beside them.
    pub notes: usize,
}

impl Marks {
    /// Every mark.
    #[must_use]
    pub fn total(&self) -> usize {
        self.dots + self.xs + self.queries + self.dashes
    }
}

/// The three rows of the last page about checks that had nothing to test, in the page's order.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Form {
    /// In capitals: they should have had something.
    #[default]
    Unexpected,
    /// One that is expected for good, with its reason behind it.
    ForGood,
    /// Those that are expected for a time, with their reason in front of them.
    ForATime,
}

/// One row of the last page about checks that had nothing to test.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Nothing {
    /// Which of the three it is.
    pub form: Form,
    /// The checks that it names.
    pub names: Vec<String>,
    /// How many more the row under it counts without their names.
    pub more: usize,
    /// The reason in its brackets, where it calls them expected, or none where it doesn't.
    pub why: Option<String>,
    /// The rows of its text.
    pub text: Vec<String>,
}

impl Nothing {
    /// Reads `row`, whole, and gives the words of it that must stand on the screens' page: the
    /// whole row where the reason stands behind the names, and the row up to its names where the
    /// reason stands in front of them or there is none. `None` if it is no such row.
    fn read(row: &str) -> Option<(Self, String)> {
        let of = |form: Form, names: &str, why: Option<&str>| Self {
            form,
            names: names.split(", ").map(str::to_owned).collect(),
            why: why.map(str::to_owned),
            ..Self::default()
        };
        if let Some(names) = row.strip_prefix(NOTHING_UNEXPECTED) {
            let read = of(Form::Unexpected, names, None);
            return Some((read, NOTHING_UNEXPECTED.to_owned()));
        }
        let rest = row.strip_prefix(NOTHING)?;
        if let Some(rest) = rest.strip_prefix(": ") {
            let (names, why) = rest.strip_suffix(')')?.rsplit_once(" (")?;
            Some((of(Form::ForGood, names, Some(why)), row.to_owned()))
        } else {
            let (why, names) = rest.strip_prefix(" (")?.split_once("): ")?;
            let read = of(Form::ForATime, names, Some(why));
            Some((read, format!("{NOTHING} ({why}): ")))
        }
    }

    /// Takes the row under the names that counts more of them out of its text.
    fn unfold(&mut self) {
        let more = self.text.first().and_then(|row| {
            let number = row.strip_prefix("and ")?.strip_suffix(FOLDED)?;
            number.parse::<usize>().ok().filter(|more| *more > 0)
        });
        if let Some(more) = more {
            self.more = more;
            self.text.remove(0);
        }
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
    /// Each row about checks that had nothing to test.
    pub nothing: Vec<Nothing>,
    /// The rows after the failures.
    pub closing: Vec<String>,
    /// Whether no empty row stands before those: the first thing to give way where the page would
    /// be too long. Where it still stands, nothing gave way.
    pub full: bool,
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

/// 1 if the result of the last page `rows` is longer than its row and goes on in the next one,
/// under its first letter (the screens' page, on the four new results), or 0.
fn wrapped(rows: &[String]) -> usize {
    let under = " ".repeat(RESULT.len());
    usize::from(
        rows.get(2).is_some_and(|r| r.starts_with(RESULT))
            && rows.get(3).is_some_and(|r| {
                r.strip_prefix(under.as_str())
                    .is_some_and(|rest| !rest.is_empty() && !rest.starts_with(' '))
            }),
    )
}

/// The first rows that the table of the screens' page `text` has, wherever they stand in it: the
/// one of a build that is no alpha, and whether Alpha 2's is there. `alpha_2` is Alpha 2's as this
/// tool makes it.
///
/// The first must be there once. Alpha 2's may be missing, since a page of the time before doesn't
/// have it. Any other row with a page's margin is refused, so one changed letter in either of the
/// two is told and never passed over.
fn table_rows(text: &str, alpha_2: Option<&str>) -> Result<(String, bool)> {
    let mut other = None;
    let mut has_alpha_2 = false;
    for line in text.lines().filter(|line| line.starts_with(TABLE_ROW)) {
        let words = line.split('`').nth(1).unwrap_or_default();
        let twice = if words.starts_with(NO_ALPHA) {
            other.replace(words.to_owned()).is_some()
        } else if Some(words) == alpha_2 {
            std::mem::replace(&mut has_alpha_2, true)
        } else {
            return error(format!(
                "the screens' page's table has the first row {words:?}, which is neither that of a \
                 build that is no alpha nor Alpha 2's, {alpha_2:?}"
            ));
        };
        if twice {
            return error(format!(
                "the screens' page's table has two rows like {words:?}"
            ));
        }
    }
    match other {
        Some(other) => Ok((other, has_alpha_2)),
        None => error("the screens' page's table has no first row of a build that is no alpha"),
    }
}

impl Screens {
    /// Reads the screens' page: the first `text` block after page 1's heading, and after each of
    /// the last page's three cases, and the first rows of its table.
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
        let [_, shown, its_own] = ALPHA_2;
        let alpha_2 = first
            .first()
            .and_then(|row| row.strip_prefix(shown))
            .map(|rest| format!("{its_own}{rest}"));
        let (other, has_alpha_2) = table_rows(text, alpha_2.as_deref())?;
        let screens = Self {
            title: first.first().cloned(),
            alpha: quoted(ALPHA_VERSION)?,
            other,
            alpha_2: alpha_2.filter(|_| has_alpha_2),
            first,
            cases: [
                block("### In case (a)")?,
                block("### In case (b)")?,
                block("### In case (c)")?,
            ],
            text: text.to_owned(),
            needs: text
                .lines()
                .skip_while(|row| !row.starts_with(NOTHING_UNEXPECTED))
                .nth(1)
                .and_then(|row| row.strip_prefix("    "))
                .map(str::to_owned),
            package: empty::Package {
                testers: true,
                keyboard: empty::Keyboard::There,
            },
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
    /// that they show, that row with its own number for Alpha 2 if the page's table has it too
    /// ([`ALPHA_2`]), and for a build that is no alpha its row, with that version at its end, in the
    /// same column. No row is right for another alpha, for a release or without a version, so each
    /// page of such a package fails until somebody gives that build its row. The version also says
    /// whether the package is for testers ([`empty::for_testers`]).
    pub fn expect_version(&mut self, version: &str) {
        self.package.testers = empty::for_testers(version);
        let pre = version.split_once('-').map(|(_, pre)| pre);
        let another_alpha = pre
            .and_then(|pre| pre.strip_prefix("alpha."))
            .is_some_and(|number| number.bytes().all(|b| b.is_ascii_digit()));
        self.title = if version == self.alpha {
            self.first.first().cloned()
        } else if version == ALPHA_2[0] {
            self.alpha_2.clone()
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

    /// Takes the words that a start's file gave QEMU, as the stand-in wrote them down before any
    /// change of its own: whether the machine has the keyboard's controller (TASKS item 444). A
    /// start that ended before QEMU has none, and changes nothing here.
    pub fn expect_machine(&mut self, given: &[String]) {
        if !given.is_empty() {
            self.package.keyboard = empty::Keyboard::of(given);
        }
    }

    /// Which package it is, as far as the list of checks with nothing to test asks.
    #[must_use]
    pub fn package(&self) -> empty::Package {
        self.package
    }

    /// Whether this screens' page gives checks with nothing to test a mark of their own, so that
    /// its system names them in the verdict and doesn't count them as passed (TASKS item 430). The
    /// page of Alpha 1's day doesn't.
    #[must_use]
    pub fn tells_nothing_apart(&self) -> bool {
        self.first.iter().any(|row| row.contains(DASH))
    }

    /// Whether this screens' page says that page 1 stands for a second with its last marks (TASKS item 426). Then a
    /// mark that no reading had is a failure. The page of Alpha 1's day has no such sentence, and there the last marks
    /// could come between two readings.
    #[must_use]
    pub fn page_one_stands(&self) -> bool {
        self.text
            .contains("left there until one second after the last has ended")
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
        // A dash is a mark only where the page's own legend says what it means.
        let signs: &[char] = if self.tells_nothing_apart() {
            &['.', 'X', '?', '-']
        } else {
            &['.', 'X', '?']
        };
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
            let after = rest.trim_start_matches(signs);
            for mark in rest[..rest.len() - after.len()].chars() {
                match mark {
                    '.' => marks.dots += 1,
                    'X' => marks.xs += 1,
                    '-' => marks.dashes += 1,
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
        // Under a result in two rows ([`wrapped`]) every row stands one lower. Rows are numbered
        // here as on a page whose result has one row: `at` gives the row on the screen for that
        // number, and `below` the row of case (a), whose own result may take two rows as well.
        let (wrap, below) = (wrapped(rows), wrapped(a));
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
        let started = a.get(4 + below).map_or("", String::as_str);
        if row(4) != started {
            problems.push(format!("row {}: {:?}, not {started:?}", at(4) + 1, row(4)));
        }
        // The status rows: their names in the order of case (a), each with its words, the
        // picture's row only if the build has one.
        let mut i = 5;
        for template in a.iter().skip(5 + below).take_while(|t| !t.is_empty()) {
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
        // The failures, and the rows on checks that had nothing to test, each with the rows of its
        // text, then an empty row.
        let mut place = 0;
        while row(i).starts_with("  ") && !row(i).starts_with("    ") && !self.closes(row(i)) {
            let head = row(i)[2..].to_owned();
            let mut whole = row(i).to_owned();
            let first = at(i) + 1;
            if whole.starts_with(NOTHING) || whole.starts_with(NOTHING_UNEXPECTED) {
                // Names that don't fit their row go on in the next one, behind a comma.
                while whole.ends_with(',') {
                    let Some(more) = row(i + 1).strip_prefix("    ") else {
                        break;
                    };
                    whole = format!("{whole} {more}");
                    i += 1;
                }
            }
            let nothing = Nothing::read(&whole);
            if let Some((read, words)) = &nothing {
                for problem in self.nothing_problems(read, words) {
                    problems.push(format!("row {first}: {problem}"));
                }
            } else {
                let named = ["FAILED: ", "NOT CHECKED: ", "NOT MEASURED: ", "And "]
                    .iter()
                    .any(|p| head.starts_with(p));
                if !named {
                    problems.push(format!("row {first}: {whole:?}, not a failure's row"));
                }
            }
            // The rows about checks that had nothing to test stand between the failures and what
            // was not measured or not checked, each form at most once, in the page's order.
            let its = match &nothing {
                Some((read, _)) => 1 + read.form as usize,
                None if head.starts_with("NOT ") => 4,
                None => 0,
            };
            if nothing.is_some() && its <= place || its < place && its == 0 && place < 4 {
                problems.push(format!(
                    "row {first}: {whole:?} is out of the page's order, or stands there twice"
                ));
            }
            place = place.max(its);
            i += 1;
            let mut text = Vec::new();
            while let Some(words) = row(i).strip_prefix("    ") {
                if nothing.is_none() && !self.has(words) {
                    problems.push(format!(
                        "row {}: the words {words:?} are not on the screens' page",
                        at(i) + 1
                    ));
                }
                text.push(words.to_owned());
                i += 1;
            }
            if let Some((mut read, _)) = nothing {
                read.text = text;
                if read.form == Form::Unexpected {
                    read.unfold();
                }
                let right = read.text.is_empty()
                    || read.form == Form::Unexpected && self.needs.as_slice() == read.text;
                if !right || read.more > 0 && !self.has(FOLDED) {
                    problems.push(format!(
                        "row {first}: under {whole:?} stands {:?}, which is not the screens' page's",
                        read.text
                    ));
                }
                last.nothing.push(read);
            } else {
                last.failures.push((head, text));
            }
            if row(i).is_empty() {
                i += 1;
            }
        }
        last.full = !row(i - 1).is_empty();
        // What only a full page may do: leave out the text, and name fewer than there are.
        for read in &last.nothing {
            let short = read.form == Form::Unexpected && read.text.is_empty();
            if !last.full && (short || read.more > 0) {
                problems.push(format!(
                    "the rows on {:?} are cut short, on a page that has room for all of them",
                    read.names
                ));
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

    /// What is wrong with one row on checks that had nothing to test: `words` must stand on the
    /// screens' page, and each check that it calls expected on this tool's own list, for this
    /// package and with this reason.
    fn nothing_problems(&self, row: &Nothing, words: &str) -> Vec<String> {
        let mut problems = Vec::new();
        if !self.has(words) {
            problems.push(format!("the words {words:?} are not on the screens' page"));
        }
        if let Some(why) = &row.why {
            for name in &row.names {
                match empty::allowed(name, self.package) {
                    Ok(entry) if entry.words != why => problems.push(format!(
                        "{name:?} has the reason {why:?}, and on QA's list {:?}",
                        entry.words
                    )),
                    Ok(entry) if entry.until.is_some() != (row.form == Form::ForATime) => {
                        problems.push(format!(
                            "{name:?} has its reason on the wrong side of its name"
                        ));
                    }
                    Ok(_) => {}
                    Err(refused) => problems.push(refused),
                }
            }
        }
        problems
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
    /// a build after it, that build's on Alpha 1, another version's, and none. Alpha 2's is Alpha
    /// 1's with another number, sign for sign (TASKS item 425). For any other alpha, for a release
    /// and without a version every row is refused, the "not an alpha" row with that version at its
    /// end too, and the problem says why.
    #[test]
    fn the_first_row_is_the_one_of_the_packages_version() {
        let alpha = "  Intuence Operating System, Alpha 1                  A development snapshot";
        let next = "  Intuence Operating System, Alpha 2                  A development snapshot";
        let third = "  Intuence Operating System, Alpha 3                  A development snapshot";
        let after = "  Intuence Operating System, not an alpha                  0.1.0-alpha.1.dev";
        let later = "  Intuence Operating System, not an alpha                 0.1.0-alpha.12.dev";
        let wrong = "  Intuence Operating System, not an alpha                      0.1.0-alpha.2";
        let bare = "  Intuence Operating System, not an alpha                              0.1.0";
        assert_eq!(next, alpha.replace("Alpha 1", "Alpha 2"));
        let rows = [alpha, next, third, after, later, wrong, bare, ""];
        for (version, right) in [
            ("0.1.0-alpha.1", Some(alpha)),
            ("0.1.0-alpha.2", Some(next)),
            ("0.1.0-alpha.1.dev", Some(after)),
            ("0.1.0-alpha.12.dev", Some(later)),
            // Not until somebody gives Alpha 3 or a release its row, and not where the package
            // names no version.
            ("0.1.0-alpha.3", None),
            ("0.1.0-alpha.20", None),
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

    /// TASKS item 425: the two first rows in the page's table are known by their own words, in
    /// either order. A page of the time before, without Alpha 2's, is read and has no row for Alpha
    /// 2. A page is refused where the row of a build that is no alpha is missing, where either row
    /// stands twice, and where either has one letter changed, each time with words of its own.
    #[test]
    fn the_tables_first_rows_are_known_by_their_own_words() {
        const NEXT: &str =
            "| `  Intuence Operating System, Alpha 2                  A development snapshot` | It";
        const AFTER: &str =
            "| `  Intuence Operating System, not an alpha                  0.1.0-alpha.1.dev` | It";
        let page = document();
        let is = |line: &str, row: &str| line.split('`').take(2).eq(row.split('`').take(2));
        // The page with `rows` in the place of both.
        let with = |rows: &[&str]| -> String {
            let (mut lines, mut found) = (Vec::new(), 0);
            for line in page.lines() {
                if is(line, NEXT) || is(line, AFTER) {
                    found += 1;
                    if found == 1 {
                        lines.extend_from_slice(rows);
                    }
                } else {
                    lines.push(line);
                }
            }
            assert_eq!(found, 2, "the page itself has each of them once");
            lines.join("\n")
        };
        let titles = |page: &str| {
            ["0.1.0-alpha.2", "0.1.0-alpha.1.dev"].map(|version| {
                let mut screens = Screens::parse(page).unwrap();
                screens.expect_version(version);
                screens.title().map(str::to_owned)
            })
        };
        let words = |row: &str| row.split('`').nth(1).map(str::to_owned);
        let both = [words(NEXT), words(AFTER)];
        assert_eq!(titles(&page), both, "the page as it is");
        let (one, other) = (with(&[NEXT, AFTER]), with(&[AFTER, NEXT]));
        assert_eq!(titles(&one), both, "Alpha 2's row in front");
        assert_eq!(titles(&other), both, "Alpha 2's row behind");
        let before = include_str!("../tests/fixtures/alpha-1-screens.txt");
        for page in [before, &with(&[AFTER])] {
            let only = [None, words(AFTER)];
            assert_eq!(titles(page), only, "no row for Alpha 2");
        }
        let (none, two) = ("has no first row of a build", "has two rows like");
        let strange = "which is neither that of a build that is no alpha nor Alpha 2's";
        let changed = |row: &str, old: &str, new: &str| {
            assert_eq!(row.matches(old).count(), 1, "{old:?}");
            row.replace(old, new)
        };
        let refused = |rows: &[&str], why: &str| {
            let said = Screens::parse(&with(rows)).err().map(|e| e.to_string());
            assert!(
                said.as_ref().is_some_and(|said| said.contains(why)),
                "{rows:?}: {said:?}"
            );
        };
        refused(&[], none);
        refused(&[NEXT], none);
        refused(&[AFTER, AFTER], two);
        refused(&[NEXT, AFTER, NEXT], two);
        for (old, new) in [
            ("snapshot", "Snapshot"),
            ("Alpha 2", "Alpha 3"),
            ("Intuence", "Intuance"),
            ("2  ", "2 "),
        ] {
            refused(&[&changed(NEXT, old, new), AFTER], strange);
        }
        for (old, new) in [("not an", "Not an"), ("Intuence", "Intuance")] {
            refused(&[NEXT, &changed(AFTER, old, new)], strange);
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
            "82 of 84 checks passed. 1 FAILED and 1 had nothing to test, as expected here."
        );
        assert_eq!(last.rows.len(), 6);
        assert_eq!(last.failures.len(), 1);
        assert_eq!(last.failures[0].1.len(), 3);
        let guard = Nothing {
            form: Form::ForGood,
            names: vec!["IBPB at each change of process".to_owned()],
            why: Some("no such guard here".to_owned()),
            ..Nothing::default()
        };
        assert_eq!(last.nothing, [guard]);
        assert!(!last.full);
        let both = screens.check_last(&screens.cases[1]).unwrap();
        assert_eq!(both.failures.len(), 2);
        assert_eq!(both.nothing, []);
    }

    /// The place of the row of `page` that begins with `begins`.
    fn place(page: &[String], begins: &str) -> usize {
        page.iter()
            .position(|row| row.starts_with(begins))
            .unwrap_or_else(|| panic!("no row begins with {begins:?}"))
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
        let text = place(&last, "    QEMU's software processor");
        last[text] =
            "    Its software processor has none of the guards that keep one program".to_owned();
        let problems = screens.check_last(&last).unwrap_err();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("Its software processor"));
        let mut last = screens.cases[0].clone();
        let never = place(&last, "  NEVER");
        last.swap(never - 1, never);
        let problems = screens.check_last(&last).unwrap_err();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("in that order"));
    }

    #[test]
    fn other_words_pass_where_the_screens_page_gives_them() {
        let screens = Screens::parse(&document()).unwrap();
        let mut last = screens.cases[0].clone();
        let disk = place(&last, "  Disk ");
        last[disk] = "  Disk       Not tested. No disk of a kind it knows was found.".to_owned();
        let read = screens.check_last(&last).unwrap();
        assert_eq!(
            read.rows[3].1,
            "Not tested. No disk of a kind it knows was found."
        );
        last[disk] = "  Disk       Not tested. No disk was found.".to_owned();
        assert!(screens.check_last(&last).is_err());
    }

    #[test]
    fn a_result_longer_than_its_row_goes_on_in_the_next() {
        // The screens' page: the four new results are longer than their row, so each goes on in
        // the next. Report 6 (TASKS item 258) found five planted failures read as wrong pages.
        // Case (a)'s own result takes two rows since TASKS item 430, and case (b)'s takes one.
        let screens = Screens::parse(&document()).unwrap();
        let [two, one, _] = screens.cases.clone();
        assert_eq!((wrapped(&two), wrapped(&one)), (1, 0));
        for (mut last, rows) in [(two, 2), (one.clone(), 1)] {
            last[2] =
                "  RESULT: 85 of 87 checks passed. 2 FAILED (1 of them expected here). Please"
                    .to_owned();
            last.splice(3..2 + rows, ["          report it.".to_owned()]);
            let read = screens.check_last(&last).unwrap();
            assert_eq!(
                read.result,
                "85 of 87 checks passed. 2 FAILED (1 of them expected here). Please report it."
            );
            assert_eq!(read.rows.len(), 6);
        }
        // A row that does not stand under the result is no part of it.
        let mut last = one;
        last.insert(3, "  report it.".to_owned());
        assert!(screens.check_last(&last).is_err());
    }

    /// TASKS item 430: a dash is a mark of page 1 where the page's legend says what it means, and
    /// nowhere else. The page of Alpha 1's day has no such words.
    #[test]
    fn a_dash_is_a_mark_only_where_the_legend_has_it() {
        let today = Screens::parse(&document()).unwrap();
        let before = Screens::parse(include_str!("../tests/fixtures/alpha-1-screens.txt")).unwrap();
        assert!(today.tells_nothing_apart() && !before.tells_nothing_apart());
        assert!(today.page_one_stands() && !before.page_one_stands());
        for screens in [&today, &before] {
            let mut first = screens.first.clone();
            let programs = place(&first, "  4 Programs");
            let dots = screens.check_first(&first).unwrap();
            assert_eq!(dots.dashes, 0);
            first[programs] = first[programs].replacen("....", ".--.", 1);
            let read = screens.check_first(&first);
            if !screens.tells_nothing_apart() {
                assert_eq!(read.unwrap_err().len(), 1);
                continue;
            }
            let read = read.unwrap();
            assert_eq!((read.dashes, read.dots), (2, dots.dots - 2));
            assert_eq!(read.total(), dots.total());
        }
    }

    /// The rows of the screens' page's own block about checks that had nothing to test: the two for
    /// those that should have had something, the one for good, and the one for a time.
    fn every_form(page: &str) -> [String; 4] {
        let mut rows = page
            .lines()
            .skip_while(|row| !row.starts_with(NOTHING_UNEXPECTED));
        std::array::from_fn(|_| rows.next().unwrap().to_owned())
    }

    /// Case (a)'s page of `text` with `rows` in the place of its row about IBPB, as a package of
    /// `version` from before TASKS item 444 would show it, held against that screens' page.
    fn held(
        text: &str,
        version: &str,
        rows: &[&str],
    ) -> std::result::Result<Vec<Nothing>, Vec<String>> {
        held_with(text, version, "q35,i8042=off", rows)
    }

    /// The same for a start whose file gave QEMU this `machine`.
    fn held_with(
        text: &str,
        version: &str,
        machine: &str,
        rows: &[&str],
    ) -> std::result::Result<Vec<Nothing>, Vec<String>> {
        let mut screens = Screens::parse(text).unwrap();
        screens.expect_version(version);
        screens.expect_machine(&["-machine", machine].map(str::to_owned));
        let mut last = screens.cases[0].clone();
        last[0] = screens.title().unwrap().to_owned();
        let at = place(&last, "  Nothing to test: IBPB");
        last.splice(at..=at, rows.iter().map(|row| (*row).to_owned()));
        screens.check_last(&last).map(|read| read.nothing)
    }

    const IBPB: &str = "  Nothing to test: IBPB at each change of process (no such guard here)";
    /// The row for a time as it would be if its names needed two rows.
    const TIME_FIRST: &str = "  Nothing to test (not in this package yet): i8042,";
    const TIME_SECOND: &str = "    keyboard";
    const DEV: &str = "0.1.0-alpha.1.dev";
    const ALPHA: &str = "0.1.0-alpha.1";

    #[test]
    fn the_row_of_a_check_with_nothing_to_test_is_the_pages_and_the_lists() {
        let page = document();
        for version in [ALPHA, DEV] {
            assert_eq!(held(&page, version, &[IBPB]).unwrap().len(), 1);
            // No such row at all is no fault of the page alone: the record says whether one is due.
            assert_eq!(held(&page, version, &[]), Ok(Vec::new()));
        }
        // One letter; another check with the page's reason; and a reason that isn't its own.
        for (row, what) in [
            (IBPB.replace("change", "Change"), "isn't on QA's list"),
            (
                IBPB.replace("IBPB at each change of process", "NUMA affinities"),
                "isn't on QA's list",
            ),
            (
                IBPB.replace("no such guard here", "not in this package yet"),
                "and on QA's list \"no such guard here\"",
            ),
        ] {
            let problems = held(&page, ALPHA, &[&row]).unwrap_err();
            assert_eq!(problems.len(), 2, "{problems:?}");
            assert!(problems[0].contains("not on the screens' page"));
            assert!(problems[1].contains(what), "{problems:?}");
        }
        // What only begins like such a row is none.
        for row in [
            "  Nothing to test: IBPB at each change of process",
            "  Nothing to test, IBPB (no such guard here)",
            "  Nothing to testify: IBPB (no such guard here)",
        ] {
            let problems = held(&page, ALPHA, &[row]).unwrap_err();
            assert!(problems[0].contains("not a failure's row"), "{problems:?}");
        }
    }

    /// TASKS item 444: the last page may not call the two expected once the start file gives QEMU a
    /// machine with the keyboard's controller, whatever the version.
    #[test]
    fn the_two_for_a_time_are_refused_where_the_machine_has_a_keyboard() {
        let page = document();
        let rows = [IBPB, TIME_FIRST, TIME_SECOND];
        for version in [DEV, ALPHA] {
            let problems = held_with(&page, version, "q35", &rows).unwrap_err();
            // Behind the number of the page's row that each is about.
            let said: Vec<&str> = problems
                .iter()
                .map(|problem| problem.split_once(": ").unwrap().1)
                .collect();
            assert_eq!(
                said,
                ["i8042", "keyboard"].map(|name| format!(
                    "{name:?} had nothing to test, and the start file gave QEMU a machine with the keyboard's controller"
                )),
                "{version}"
            );
        }
        assert!(held(&page, DEV, &rows).is_ok());
        // Until a start has come to QEMU, a package counts as one that has it. A start that ends
        // before QEMU changes nothing.
        let mut screens = Screens::parse(&page).unwrap();
        screens.expect_version(DEV);
        assert_eq!(screens.package().keyboard, empty::Keyboard::There);
        for (given, its) in [
            (&["-machine", "q35,i8042=off"][..], empty::Keyboard::Off),
            (&[], empty::Keyboard::Off),
            (&["-machine", "q35"], empty::Keyboard::There),
            (&[], empty::Keyboard::There),
        ] {
            let given: Vec<String> = given.iter().map(|word| (*word).to_owned()).collect();
            screens.expect_machine(&given);
            assert_eq!(screens.package().keyboard, its, "after {given:?}");
        }
    }

    #[test]
    fn the_two_for_a_time_are_refused_in_a_package_for_testers() {
        let rows = [
            IBPB,
            "  Nothing to test (not in this package yet): i8042, keyboard",
        ];
        let page = document();
        assert_eq!(every_form(&page)[2..], rows);
        // Also where they stand in two rows, as names do that need more than one.
        let split = [IBPB, TIME_FIRST, TIME_SECOND];
        for rows in [&rows[..], &split] {
            let read = held(&page, DEV, rows).unwrap();
            assert_eq!(read.len(), 2);
            assert_eq!(read[1].names, ["i8042", "keyboard"]);
            assert_eq!(read[1].text, Vec::<String>::new());
            let problems = held(&page, ALPHA, rows).unwrap_err();
            assert_eq!(problems.len(), 2, "{problems:?}");
            for problem in problems {
                assert!(problem.contains("TASKS item 444 "), "{problem}");
            }
        }
        // Another name among them, in the first row and in the one that it goes on in. So also the
        // two that were on the list until the package had a program's file (TASKS item 275).
        for other in ["NVMe", "sealed image", "program from its file"] {
            for (a, b) in [
                (TIME_FIRST.replace("i8042", other), TIME_SECOND.to_owned()),
                (TIME_FIRST.to_owned(), format!("    {other}")),
                (format!("{},", rows[1]), format!("    {other}")),
            ] {
                let problems = held(&page, DEV, &[IBPB, &a, &b]).unwrap_err();
                assert_eq!(problems.len(), 1, "{problems:?}");
                assert!(
                    problems[0].contains(&format!(
                        "{other:?} had nothing to test, and it isn't on QA's list"
                    )),
                    "{problems:?}"
                );
            }
        }
        // The start files' form, which the screens' page has too, is no row of this page.
        let started = "  Nothing to test: i8042 (not in this package yet)";
        assert!(page.contains(started));
        let problems = held(&page, DEV, &[started]).unwrap_err();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("on the wrong side of its name"));
    }

    #[test]
    fn a_form_that_the_screens_page_does_not_show_is_refused() {
        let time = "  Nothing to test (not in this package yet): keyboard";
        let every = document();
        let [names, text, ..] = every_form(&every);
        let should = [names.as_str(), text.as_str()];
        assert_eq!(held(&every, DEV, &[time]).unwrap()[0].names, ["keyboard"]);
        let read = held(&every, ALPHA, &should).unwrap();
        assert_eq!(read[0].form, Form::Unexpected);
        assert_eq!(read[0].names, ["NVMe", "IOMMU proofs through NVMe"]);
        assert_eq!(read[0].why, None);
        assert_eq!(
            read[0].text,
            ["What this needs is missing or did not work. This machine should have it."]
        );
        // Any name may stand there: whether it is one is the record's to say.
        let other = names.replace("NVMe", "NUMA affinities");
        assert_eq!(held(&every, ALPHA, &[&other, &text]).unwrap().len(), 1);
        // Without either form on the page, each is refused. The first one's text goes with it.
        let without = every
            .replace("  Nothing to test (not in this package yet): ", "  (")
            .replace("  NOTHING TO TEST: ", "  (");
        assert_eq!(held(&without, DEV, &[time]).unwrap_err().len(), 1);
        let problems = held(&without, ALPHA, &should).unwrap_err();
        assert_eq!(problems.len(), 2, "neither is on the page: {problems:?}");
        // Its text is the page's own for it, and no other sentence of the page.
        for text in [
            "    Another row.",
            "    The computer had too much else to do at the time to measure this check.",
        ] {
            let problems = held(&every, ALPHA, &[&names, text]).unwrap_err();
            assert_eq!(problems.len(), 1, "{problems:?}");
            assert!(problems[0].contains("which is not the screens' page's"));
        }
        // The other two forms have no text.
        let problems = held(&every, ALPHA, &[IBPB, &text]).unwrap_err();
        assert_eq!(problems.len(), 1, "{problems:?}");
    }

    #[test]
    fn the_rows_on_checks_with_nothing_to_test_have_one_order() {
        let page = document();
        let form = every_form(&page);
        let [names, text, good, whole] = form.each_ref().map(String::as_str);
        let failed = ["  FAILED: NVMe", "  NOT MEASURED: wait timing"];
        let (time, rest) = (TIME_FIRST, TIME_SECOND);
        for time in [&[whole][..], &[time, rest]] {
            let rows = [&[names, text, good][..], time, &failed[1..]].concat();
            let read = held(&page, DEV, &rows).unwrap();
            assert!(read.is_sorted_by_key(|row| row.form));
            assert_eq!(read.len(), 3);
        }
        for turned in [
            &[whole, good][..],
            &[whole, whole],
            &[whole, time, rest],
            &[good, names, text, time, rest],
            &[names, text, time, rest, good],
            &[time, rest, good],
            &[names, text, names, text],
            &[time, rest, time, rest],
            &[failed[1], names, text],
            &[good, failed[0]],
        ] {
            let problems = held(&page, DEV, turned).unwrap_err();
            assert_eq!(problems.len(), 1, "{turned:?}: {problems:?}");
            assert!(problems[0].contains("out of the page's order"));
        }
    }

    /// The empty row before the row about the record is the first to give way. Only where it has
    /// may the text go too, and the names fold.
    #[test]
    fn only_a_full_page_may_be_cut_short() {
        let mut screens = Screens::parse(&document()).unwrap();
        screens.expect_version(ALPHA);
        let mut last = screens.cases[0].clone();
        last[0] = screens.title().unwrap().to_owned();
        let record = place(&last, "  The full record");
        let mut full = last.clone();
        full.remove(record - 1);
        assert!(screens.check_last(&full).unwrap().full);
        let [names, text, ..] = every_form(&document());
        let fold = "    and 9 more. The end of the full record names them all.";
        let at = place(&last, "  Nothing to test: IBPB");
        for (rows, more, cut) in [
            (&[names.as_str(), &text][..], 0, false),
            (&[names.as_str()], 0, true),
            (&[names.as_str(), fold, &text], 9, true),
            (&[names.as_str(), fold], 9, true),
        ] {
            for page in [&last, &full] {
                let mut page = page.clone();
                page.splice(at..at, rows.iter().map(|row| (*row).to_owned()));
                match screens.check_last(&page) {
                    Ok(read) => {
                        assert!(read.full || !cut, "{rows:?}");
                        assert_eq!(read.nothing[0].more, more);
                    }
                    Err(problems) => {
                        assert!(cut && page.len() == last.len() + rows.len(), "{problems:?}");
                        assert_eq!(problems.len(), 1, "{problems:?}");
                        assert!(problems[0].contains("a page that has room"));
                    }
                }
            }
        }
        // A number that is none, and the row where nothing is folded.
        for (row, under) in [
            (
                "    and no more. The end of the full record names them all.",
                &names,
            ),
            (
                "    and 0 more. The end of the full record names them all.",
                &names,
            ),
            (fold, &IBPB.to_owned()),
        ] {
            let mut page = full.clone();
            page.splice(at..=at, [under.clone(), row.to_owned()]);
            assert!(screens.check_last(&page).is_err(), "{row}");
        }
    }

    #[test]
    fn refuses_a_screens_page_without_its_blocks() {
        assert!(Screens::parse("# nothing here").is_err());
    }
}
