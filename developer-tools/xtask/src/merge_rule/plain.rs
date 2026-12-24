//! Plain text and plain YAML (TASKS item 437): what a file under `.github/` may hold, and the one
//! way a workflow file may be written, so that a rule that reads its lines sees what GitHub does.
//!
//! GitHub reads a workflow as YAML, which has many ways to write one thing. [`read`] knows one of
//! them, gives its lines as keys and values, and refuses every other:
//!
//! - **The bytes** ([`text`]): the line feed, the characters from the space to `~`, and `§`. So a
//!   line ends where every reader ends it, and no character looks like another.
//! - **A line is whole.** It is `key:`, `key: value`, `- key:`, `- key: value` or `- value`, and a
//!   value ends on its own line. A line deeper than the one before it stands two columns deeper
//!   than a key with nothing behind it; any other stands in a column that is still open.
//! - **A value is plain,** in quotation marks, or a list of plain words in brackets. `{}` is the
//!   one mapping in braces. Anchors, tags, merge keys and folded text are refused.
//! - **A block (`|`) stands behind a step's `run:` alone.** Its lines are the script's, and nobody's
//!   keys.
//! - **No key stands twice in one mapping,** also when only capitals differ.
//!
//! What this does not say: whether a workflow is one that GitHub takes, or what a script does.

use crate::Result;

/// The one character beyond ASCII that the files hold, in comments.
const SECTION: &[u8] = "§".as_bytes();

/// `bytes` as text, if each of them is allowed; or the first that is not, with its line and its
/// place in the line.
pub(super) fn text(bytes: &[u8]) -> Result<&str> {
    for (at, line) in bytes.split(|byte| *byte == b'\n').enumerate() {
        let mut rest = line;
        while let Some(byte) = rest.first() {
            rest = if matches!(byte, b' '..=b'~') {
                &rest[1..]
            } else if let Some(after) = rest.strip_prefix(SECTION) {
                after
            } else {
                return Err(format!(
                    "line {} holds a byte that isn't plain text: 0x{byte:02x}, byte {} of the line",
                    at + 1,
                    line.len() - rest.len() + 1
                ));
            };
        }
    }
    std::str::from_utf8(bytes).map_err(|e| format!("holds a byte that isn't plain text: {e}"))
}

/// Whether `path` is a plain name: letters, digits, `.`, `_`, `-` and `/`.
pub(super) fn is_plain_name(path: &str) -> bool {
    !path.is_empty()
        && path
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'/'))
}

/// One line of a workflow that counts: not an empty one, a comment or a line of a block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Line<'a> {
    /// Its number in the file, from 1.
    pub(super) number: usize,
    /// The column its key or its value stands in: behind the dash, if it has one.
    pub(super) column: usize,
    /// Whether a dash begins it.
    pub(super) entry: bool,
    /// Its key. Empty for an entry that is a value alone.
    pub(super) key: &'a str,
    /// Its value as the file writes it, without the comment behind it. Empty if there is none.
    pub(super) value: &'a str,
}

impl Line<'_> {
    /// Whether its key is `key`, capitals or not.
    pub(super) fn is(&self, key: &str) -> bool {
        self.key.eq_ignore_ascii_case(key)
    }

    /// The line as the merge rule's own lists write it: `left` columns further left, with one
    /// space behind the colon, and without its comment.
    pub(super) fn written(&self, left: usize) -> String {
        let dash = if self.entry { "- " } else { "" };
        let mut written = " ".repeat(self.column.saturating_sub(left + dash.len()));
        written.push_str(dash);
        if !self.key.is_empty() {
            written.push_str(self.key);
            written.push(':');
            if !self.value.is_empty() {
                written.push(' ');
            }
        }
        written.push_str(self.value);
        written
    }
}

/// A key, or an entry of a list, with the lines below it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Key<'l, 'a> {
    pub(super) line: Line<'a>,
    pub(super) below: &'l [Line<'a>],
}

/// What stands in `column` among `lines`, each with the lines below it.
pub(super) fn keys<'l, 'a>(lines: &'l [Line<'a>], column: usize) -> Vec<Key<'l, 'a>> {
    lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.column == column)
        .map(|(at, line)| {
            let after = &lines[at + 1..];
            let end = after
                .iter()
                .position(|next| next.column <= column)
                .unwrap_or(after.len());
            Key {
                line: *line,
                below: &after[..end],
            }
        })
        .collect()
}

/// The columns of a workflow's own keys, of its jobs, of a job's keys and of a step's keys.
const TOP: usize = 0;
const JOB: usize = 2;
pub(super) const JOB_KEY: usize = 4;
pub(super) const STEP_KEY: usize = 8;

/// One job: its id, and the lines below it.
#[derive(Debug)]
pub(super) struct Job<'a> {
    pub(super) id: &'a str,
    pub(super) lines: Vec<Line<'a>>,
}

impl<'a> Job<'a> {
    /// The job's own keys.
    pub(super) fn keys(&self) -> Vec<Key<'_, 'a>> {
        keys(&self.lines, JOB_KEY)
    }

    /// The keys of each of its steps, in order.
    pub(super) fn steps(&self) -> Vec<Vec<Key<'_, 'a>>> {
        self.keys()
            .iter()
            .filter(|key| key.line.is("steps"))
            .flat_map(|key| {
                key.below
                    .chunk_by(|_, next| !(next.entry && next.column == STEP_KEY))
            })
            .map(|step| keys(step, STEP_KEY))
            .collect()
    }
}

/// A workflow: the lines outside its jobs, and its jobs.
#[derive(Debug)]
pub(super) struct Workflow<'a> {
    pub(super) top: Vec<Line<'a>>,
    pub(super) jobs: Vec<Job<'a>>,
}

/// The workflow that `text` holds, or the first line that cannot be read plainly.
pub(super) fn workflow(text: &str) -> Result<Workflow<'_>> {
    let mut top = Vec::new();
    let mut jobs: Vec<Job<'_>> = Vec::new();
    let mut in_jobs = false;
    for line in read(text)? {
        if line.column == TOP {
            in_jobs = line.is("jobs");
        }
        if !in_jobs {
            top.push(line);
        } else if line.column <= JOB {
            if !line.value.is_empty() {
                return Err(format!(
                    "line {} isn't plain YAML, its jobs or a job stand on one line: `{}`",
                    line.number,
                    line.written(0).trim_start()
                ));
            }
            if line.column == JOB {
                jobs.push(Job {
                    id: line.key,
                    lines: Vec::new(),
                });
            }
        } else if let Some(job) = jobs.last_mut() {
            job.lines.push(line);
        } else {
            return Err(format!(
                "line {} isn't plain YAML, the jobs are a list",
                line.number
            ));
        }
    }
    Ok(Workflow { top, jobs })
}

/// The lines of the workflow `text` that count, in order, or the first that cannot be read plainly.
fn read(text: &str) -> Result<Vec<Line<'_>>> {
    let mut reader = Reader {
        open: vec![Open {
            column: TOP,
            list: false,
            keys: Vec::new(),
        }],
        next: None,
    };
    let mut found = Vec::new();
    let mut lines = text.lines().enumerate().peekable();
    while let Some((at, whole)) = lines.next() {
        let (depth, body) = depth(whole);
        if body.is_empty() || body.starts_with('#') {
            continue;
        }
        let line = reader.line(at + 1, depth, body)?;
        found.push(line);
        if line.value != "|" {
            continue;
        }
        let refuse = |why: &str| Err(not_plain(line.number, why, body));
        if line.key != "run" || !reader.in_a_step() {
            return refuse("a block stands behind something else than a step's `run:`");
        }
        // The block: its lines up to the first that stands less deep. Its first one says how deep
        // YAML takes them all to stand.
        let mut empty = true;
        while let Some((_, whole)) = lines.peek() {
            let (depth, body) = self::depth(whole);
            if !body.is_empty() {
                if depth < line.column + 2 {
                    break;
                }
                if empty && depth != line.column + 2 {
                    return refuse("the block's first line doesn't stand two columns deeper");
                }
                empty = false;
            }
            lines.next();
        }
        if empty {
            return refuse("the block has no line that stands two columns deeper");
        }
    }
    Ok(found)
}

/// How many spaces begin `line`, and the rest of it.
fn depth(line: &str) -> (usize, &str) {
    let body = line.trim_start_matches(' ');
    (line.len() - body.len(), body)
}

/// The refusal of the line `number`, whose text is `body`, for its shape.
fn not_plain(number: usize, why: &str, body: &str) -> String {
    format!("line {number} isn't plain YAML, {why}: `{body}`")
}

/// A mapping or a list that a further line may still belong to.
#[derive(Debug)]
struct Open<'a> {
    /// Where its keys or its dashes stand.
    column: usize,
    list: bool,
    /// The keys of a mapping, as far as it was read.
    keys: Vec<&'a str>,
}

impl Open<'_> {
    /// Whether what is read now stands below its key `key`.
    fn is_at(&self, key: &str) -> bool {
        self.keys.last() == Some(&key)
    }
}

/// Where the reading stands.
#[derive(Debug)]
struct Reader<'a> {
    /// What is open, from the outside in.
    open: Vec<Open<'a>>,
    /// Where a mapping or a list may begin: two columns deeper than the last line's key, if
    /// nothing stood behind it.
    next: Option<usize>,
}

impl<'a> Reader<'a> {
    /// The line `number`, whose text `body` stands `depth` columns deep.
    fn line(&mut self, number: usize, depth: usize, body: &'a str) -> Result<Line<'a>> {
        let entry = body == "-" || body.starts_with("- ");
        if self.next.take() == Some(depth) {
            self.open.push(Open {
                column: depth,
                list: entry,
                keys: Vec::new(),
            });
        }
        while self.open.last().is_some_and(|open| open.column > depth) {
            self.open.pop();
        }
        let Some(open) = self
            .open
            .last_mut()
            .filter(|open| open.column == depth && open.list == entry)
        else {
            return Err(format!(
                "line {number} stands where the line before it doesn't allow it: `{body}`"
            ));
        };
        let refuse = |why: &str| not_plain(number, why, body);
        let text = if entry {
            body.strip_prefix("- ")
                .filter(|text| !text.is_empty() && !text.starts_with([' ', '-', '#']))
                .ok_or_else(|| refuse("a dash, one space, and then a key or a value"))?
        } else {
            body
        };
        let (key, value) = match key(text) {
            Some((key, rest)) => (key, value(rest).map_err(refuse)?),
            None if entry => ("", value(text).map_err(refuse)?),
            None => return Err(refuse("it doesn't begin with a plain key")),
        };
        let column = if entry { depth + 2 } else { depth };
        if entry && !key.is_empty() {
            self.open.push(Open {
                column,
                list: false,
                keys: vec![key],
            });
        } else if !entry {
            if open.keys.iter().any(|old| old.eq_ignore_ascii_case(key)) {
                return Err(format!(
                    "line {number} has the key `{key}` twice in one mapping"
                ));
            }
            open.keys.push(key);
        }
        self.next = (!key.is_empty() && value.is_empty()).then_some(column + 2);
        Ok(Line {
            number,
            column,
            entry,
            key,
            value,
        })
    }

    /// Whether what is open now is the mapping of a job's step.
    fn in_a_step(&self) -> bool {
        let [top, _, job, steps, step] = self.open.as_slice() else {
            return false;
        };
        top.is_at("jobs") && job.is_at("steps") && steps.list && !step.list
    }
}

/// `text`'s key and what stands behind the colon, if it begins with a plain key: letters, digits,
/// `-` and `_`, and no digit or `-` first.
fn key(text: &str) -> Option<(&str, &str)> {
    let (key, rest) = text.split_once(':')?;
    let plain = key.starts_with(|first: char| first.is_ascii_alphabetic() || first == '_')
        && key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'));
    (plain && (rest.is_empty() || rest.starts_with(' '))).then_some((key, rest))
}

/// The value in `text`, what stands behind a colon or a dash, without a comment; or why it is not
/// one that ends on its line.
fn value(text: &str) -> std::result::Result<&str, &'static str> {
    let text = text.trim_matches(' ');
    // Where a value that closes itself ends.
    let end = match text.chars().next() {
        None | Some('#') => return Ok(""),
        Some(mark @ ('\'' | '"')) => {
            let inside = &text[1..];
            let Some(length) = inside.find(mark) else {
                return Err("a quotation mark isn't closed on its line");
            };
            if mark == '"' && inside[..length].contains('\\') {
                return Err("a backslash stands in double quotation marks");
            }
            length + 2
        }
        Some('[') => {
            let Some(length) = text.find(']') else {
                return Err("a bracket isn't closed on its line");
            };
            if !text[1..length].split(',').all(is_word) {
                return Err("brackets hold something else than plain words");
            }
            length + 1
        }
        Some('{') if text.starts_with("{}") => 2,
        Some('|') => 1,
        Some(_) => return plain_value(text),
    };
    let (value, rest) = text.split_at(end);
    let comment = rest.starts_with(' ') && rest.trim_start_matches(' ').starts_with('#');
    if !rest.is_empty() && !comment {
        return Err("something stands behind the end of its value");
    }
    Ok(value)
}

/// Whether `word`, one of a list in brackets, is plain: letters, digits, `.`, `_` and `-`, and no
/// `-` first.
fn is_word(word: &str) -> bool {
    let word = word.trim_matches(' ');
    word.starts_with(|first: char| first.is_ascii_alphanumeric())
        && word
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

/// The value that begins `text`, which no sign of YAML's begins, up to a comment.
fn plain_value(text: &str) -> std::result::Result<&str, &'static str> {
    if text.starts_with([
        '&', '*', '!', '>', '%', '@', '`', '?', ':', ',', ']', '{', '}', '-',
    ]) {
        return Err("a value begins with a sign of YAML's");
    }
    let value = text
        .split_once(" #")
        .map_or(text, |(value, _)| value)
        .trim_end_matches(' ');
    if value.contains(": ") || value.ends_with(':') {
        return Err("a key stands in its value");
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A workflow of one job with one step, whose lines behind `- run: true` are `more`.
    fn step(more: &str) -> String {
        format!("on: push\njobs:\n  one:\n    runs-on: x\n    steps:\n      - run: true\n{more}")
    }

    /// The refusal of `text`.
    fn refused(text: &str) -> String {
        workflow(text).map(|_| ()).expect_err(text)
    }

    #[test]
    fn a_byte_that_isn_t_plain_text_is_refused_with_its_place() {
        assert_eq!(text("a\n  # §17 ~\n".as_bytes()), Ok("a\n  # §17 ~\n"));
        let cases: &[(&[u8], &str)] = &[
            (b"a\nb\r\nc", "line 2 "),
            (b"a\rb", "line 1 "),
            (b"a\n\tb", "line 2 "),
            (b"a\0", "line 1 "),
            (b"a\x7f", "line 1 "),
            // A no-break space, a line separator, a next line and a byte order mark.
            ("a\u{a0}b".as_bytes(), "line 1 "),
            ("a\n\nb\u{2028}".as_bytes(), "line 3 "),
            ("a\u{85}".as_bytes(), "line 1 "),
            ("\u{feff}a".as_bytes(), "line 1 "),
            // Half of `§`, and another character that begins with the same byte.
            (b"\xc2", "line 1 "),
            ("\u{a9}".as_bytes(), "line 1 "),
        ];
        for (bytes, place) in cases {
            let why = text(bytes).unwrap_err();
            assert!(
                why.starts_with(place) && why.contains("holds a byte that isn't plain text"),
                "{bytes:?}: {why}"
            );
        }
        assert_eq!(
            text(b"ab\nc\td").unwrap_err(),
            "line 2 holds a byte that isn't plain text: 0x09, byte 2 of the line"
        );
    }

    #[test]
    fn a_name_is_letters_digits_and_four_signs() {
        assert!(is_plain_name(".github/ci/merge-rule_2.sh"));
        for name in ["", "a b", "a\nb", "a\\b", "a\u{e9}", "a:b", "a'b"] {
            assert!(!is_plain_name(name), "{name:?}");
        }
    }

    #[test]
    fn each_plain_shape_is_read_with_its_column_and_its_value() {
        let text = "name: Test  # a comment\n\non:\n  push:\n  schedule:\n    - cron: \"23 4 * * *\"\n    # deeper than its line\n    - cron: '1 2'  # why\npermissions: {}\njobs:\n  one:\n    needs: [a, b-c]\n    env:\n      URL: https://x/y#z\n    steps:\n      - uses: a/b@c # v1\n        with:\n          x: false\n      - run: |\n          first: line\n\n            # deeper\n          last\n  # the next one's comment\n  two:\n    needs:\n      - one\n    if: ${{ !cancelled() && a != 'b' }}\n";
        let read = read(text).unwrap();
        let shown: Vec<String> = read
            .iter()
            .map(|line| format!("{} {}", line.number, line.written(0)))
            .collect();
        assert_eq!(
            shown,
            [
                "1 name: Test",
                "3 on:",
                "4   push:",
                "5   schedule:",
                "6     - cron: \"23 4 * * *\"",
                "8     - cron: '1 2'",
                "9 permissions: {}",
                "10 jobs:",
                "11   one:",
                "12     needs: [a, b-c]",
                "13     env:",
                "14       URL: https://x/y#z",
                "15     steps:",
                "16       - uses: a/b@c",
                "17         with:",
                "18           x: false",
                "19       - run: |",
                "25   two:",
                "26     needs:",
                "27       - one",
                "28     if: ${{ !cancelled() && a != 'b' }}",
            ]
        );
        let workflow = workflow(text).unwrap();
        assert_eq!(workflow.top.len(), 7);
        let [one, two] = workflow.jobs.as_slice() else {
            panic!("not two jobs: {:?}", workflow.jobs);
        };
        assert_eq!((one.id, two.id), ("one", "two"));
        let steps = one.steps();
        assert_eq!(steps.len(), 2);
        let keys: Vec<&str> = steps[0].iter().map(|key| key.line.key).collect();
        assert_eq!(keys, ["uses", "with"]);
        assert_eq!(steps[0][1].below.len(), 1);
        assert_eq!(steps[1][0].line.value, "|");
        assert!(two.steps().is_empty());
    }

    #[test]
    fn a_line_that_goes_on_from_the_one_before_is_refused() {
        for more in [
            // Below `- run: true`, whose key stands in column 8.
            "          || true\n",
            "\n          || true\n",
            "          # a comment\n          || true\n",
            "        - || true\n",
            "          - || true\n",
            "         || true\n",
            "       || true\n",
            "          shell: bash\n",
            "        env:\n            A: b\n",
            "        env:\n         A: b\n",
            "        env:\n          A: b\n            c\n",
            "        env:\n          A: b\n         c: d\n",
        ] {
            let why = refused(&step(more));
            assert!(
                why.contains("stands where the line before it doesn't allow it"),
                "{more:?}: {why}"
            );
        }
    }

    #[test]
    fn a_shape_beyond_the_plain_ones_is_refused() {
        for more in [
            "        \"if\": false\n",
            "        ? if\n",
            "        <<: *more\n",
            "        if : false\n",
            "        || true\n",
            "        env: &all\n",
            "        env: *all\n",
            "        if: !!bool false\n",
            "        if: >\n",
            "        name: |\n          x\n",
            "        env: {A: b}\n",
            "        env: {\n",
            "        needs: [a,\n",
            "        needs: [a, 'b']\n",
            "        needs: [a, ]\n",
            "        needs: [a, # ]\n          b]\n",
            "        name: 'a\n  two:\n'\n",
            "        needs: [a] b\n",
            "        name: 'a\n",
            "        name: \"a\n",
            "        name: \"\\x7c\"\n",
            "        name: 'a' b\n",
            "        name: 'a''b'\n",
            "        name: a: b\n",
            "        name: a:\n",
            "        name: @a\n",
            "        name: `a`\n",
            "        name: %a\n",
            "        name: - a\n",
            "      -  name: a\n",
            "      - - a\n",
            "      -\n",
            "      - # a\n",
            "---\n",
            "...\n",
            "%YAML 1.2\n",
        ] {
            let why = refused(&step(more));
            assert!(why.contains(" isn't plain YAML, "), "{more:?}: {why}");
        }
        for text in ["jobs: {}\n", "jobs:\n  one: {}\n", "jobs:\n  - one: 1\n"] {
            let why = refused(text);
            assert!(why.contains(" isn't plain YAML, "), "{text:?}: {why}");
        }
    }

    #[test]
    fn a_block_is_a_script_s_alone_and_ends_where_yaml_ends_it() {
        let block = |head: &str, lines: &str| step(&format!("      - {head}\n{lines}"));
        // A line of the script is nobody's key, however it looks.
        let text = block(
            "run: |",
            "          jobs:\n\n              x:\n          # y\n",
        );
        assert_eq!(workflow(&text).unwrap().jobs[0].steps().len(), 2);
        assert!(workflow(&block("run: | # why", "          x\n")).is_ok());
        for (head, lines) in [
            ("run: |-", "          x\n"),
            ("run: |2", "          x\n"),
            ("run: |", ""),
            ("run: |", "        name: x\n"),
            ("run: |", "         x\n"),
            ("run: |", "           x\n"),
            ("name: |", "          x\n"),
            ("|", "          x\n"),
        ] {
            let why = refused(&block(head, lines));
            assert!(why.contains(" isn't plain YAML, "), "{head:?}: {why}");
        }
        // A comment that stands less deep ends the block, so what follows deeper is refused.
        let why = refused(&block(
            "run: |",
            "          x\n        # a comment\n          y\n",
        ));
        assert!(
            why.contains("stands where the line before it doesn't allow it"),
            "{why}"
        );
        // A step's `run:` alone: not a key of that name in another place.
        let why = refused("on: push\nenv:\n  run: |\n    x\njobs:\n  one:\n    name: x\n");
        assert!(why.contains(" isn't plain YAML, "), "{why}");
        let why = refused(&step("        env:\n          run: |\n            x\n"));
        assert!(why.contains(" isn't plain YAML, "), "{why}");
    }

    #[test]
    fn a_key_twice_in_one_mapping_is_refused() {
        for more in [
            "        run: false\n",
            "        Run: false\n",
            "        env:\n          A: b\n          a: c\n",
            "    steps:\n      - run: true\n",
            "  one:\n    name: x\n",
            "jobs:\n  two:\n    name: x\n",
        ] {
            let why = refused(&step(more));
            assert!(
                why.contains(" has the key `") && why.ends_with("` twice in one mapping"),
                "{more:?}: {why}"
            );
        }
        // The same key in two mappings is none twice.
        assert!(workflow(&step("      - run: true\n        env:\n          run: x\n")).is_ok());
    }
}
