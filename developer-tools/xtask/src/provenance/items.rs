//! The provenance gate's second half (TASKS item 353): every closed item is cited in the row of
//! each crate its commits changed.
//!
//! **What it reads:** `TASKS.md`'s Closed table, for the items marked `completed`; the history of
//! `HEAD`, its commits that are not merges, each with its subject and the paths it changed; and
//! the provenance table's rows, which [`super`] has read.
//!
//! **How an item's crates are found.** A commit changes a crate when it changes a path under the
//! crate's directory, the deepest crate counting. A path under a directory that TASKS item 263's
//! run renamed counts under that directory's name today: the gate reads which directories from
//! that run's own commit, [`RENAME_COMMIT`] ([`renamed_directories`]), so the earlier names are
//! written nowhere in this code. The commit belongs to each item its subject names by
//! [`named_in_subject`]: `TASKS`, an optional `item` or `items`, and a list of numbers joined by
//! `, `, ` and ` or `, and `, each perhaps a range `N to M`, anywhere in the subject.
//!
//! **What cites an item:** "TASKS item N" or "TASKS items …" in the row, by the same list
//! ([`cited`]); or, since TASKS item 360, an entry file of the crate's folder whose first line names
//! the item as its own ([`super::entries::own_items`]). A mention elsewhere in an entry answers for
//! nothing (the Founder session's ruling of 2026-12-14, under owner item 440). A bare "item N" cites nothing, since rows also name decision items, owner items
//! and specifications' clauses, so a row may hold no bare "item N" at all ([`bare_references`]).
//! "Not recorded" needs no form of its own: an entry "TASKS item N: <the change, in words> in
//! <commit>, not described in any record" cites N like any other.
//!
//! **The renames.** TASKS items 215 and 263 renamed names in every crate. The one note for them
//! has its own heading, [`RENAMES_HEADING`], read exactly: when it stands once, whole, outside a
//! fence, those two items are cited in every row but `xtask`'s, whose code they wrote.
//!
//! **History that is not all there is refused.** The items' half runs where the tree's root has
//! a `.git` entry, and refuses a shallow clone, a `.git` that is not this tree's checkout, and
//! any git command that fails. With no `.git` entry at all, a plain copy, it is not run and the
//! gate's line says so; on CI (`GITHUB_ACTIONS` is `true`) that is refused too.
//!
//! **What it cannot see:** a commit whose subject names no item (the gate's line counts those that
//! change a crate), a subject that names an item it did not change (answered by a clause in
//! words), a change made only in a merge, and a landed item whose Closed row has not come yet (the
//! line counts those pairs).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

use super::{Crate, LEDGER};

/// The file that holds the Closed table.
pub(super) const TASKS: &str = "docs/engineering/TASKS.md";

/// The Closed table's section heading, and its header.
const CLOSED_SECTION: &str = "## Closed items";
const CLOSED_HEADER: [&str; 3] = ["Item", "Closed", "Where"];

/// The state of a Closed row whose item is judged.
const COMPLETED: &str = "completed";

/// The heading of the renames' note, read exactly (the coordinating session's form, accepted by
/// the Founder under owner item 440).
pub(super) const RENAMES_HEADING: &str =
    "## The renames: TASKS items 215 and 263, and owner item 524 (one note for every crate's row)";

/// The items the renames' note answers for, which [`RENAMES_HEADING`] names.
pub(super) const RENAMED: [u32; 2] = [215, 263];

/// The crate whose code those items wrote, whose row cites them by its own entries.
pub(super) const RENAMES_WROTE_CODE_IN: &str = "xtask";

/// The commit of TASKS item 263's run, which renamed nine crates' directories (Q2 (a) of TASKS
/// item 353's plan: their history before it counts under today's names).
pub(super) const RENAME_COMMIT: &str = "cee2ee595d49fd9f94fb09b9b3d399275d004842";

/// The nine crate directories, by their names today, whose earlier history [`RENAME_COMMIT`]'s
/// renames give. The gate refuses unless they give exactly these, each a crate of the tree.
pub(super) const RENAMED_TODAY: [&str; 9] = [
    "developer-tools/vidl",
    "developer-tools/vnbf-pack",
    "developer-tools/vnbf-sign",
    "runtime/vnbf/format",
    "runtime/vnbf/merkle",
    "runtime/vnbf/verify",
    "tests/vnbf-nversion/compare",
    "tests/vnbf-nversion/first",
    "tests/vnbf-nversion/second",
];

/// The documents whose clauses a row cites as "<document> §<clause> item N".
pub(super) const CLAUSE_DOCUMENTS: [&str; 2] = ["VNBF", "`docs/spec/VNBF.md`"];

/// The widest range `N to M` read as every number in it; a wider or reversed one gives its two
/// ends alone.
const WIDEST_RANGE: u32 = 1000;

/// The words before a bare `item N` that qualify it.
const QUALIFIERS: [&str; 5] = ["TASKS", "decision", "Decision", "owner", "Owner"];

/// One commit of the history, not a merge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Commit {
    /// Its id.
    pub(super) id: String,
    /// Its subject.
    pub(super) subject: String,
    /// The paths it changed, from the tree's root.
    pub(super) paths: Vec<String>,
}

/// What the history of the tree is.
#[derive(Debug)]
pub(super) enum History {
    /// A git checkout's whole history.
    Git(Vec<Commit>),
    /// A plain copy, with no `.git` entry at its root.
    Plain,
}

/// The number at the start of `text`: its digits, when no letter, digit or `_` follows them.
fn number(text: &str) -> Option<(u32, usize)> {
    let digits = text.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 || digits > 9 {
        return None;
    }
    if text[digits..]
        .chars()
        .next()
        .is_some_and(|c| c.is_alphanumeric() || c == '_')
    {
        return None;
    }
    Some((text[..digits].parse().ok()?, digits))
}

/// A number, or a range `N to M`, at the start of `text`, and how much of it it took.
fn element(text: &str) -> Option<(Vec<u32>, usize)> {
    let (first, mut used) = number(text)?;
    if let Some(rest) = text[used..].strip_prefix(" to ")
        && let Some((last, more)) = number(rest)
    {
        used += " to ".len() + more;
        let numbers = if last >= first && last - first <= WIDEST_RANGE {
            (first..=last).collect()
        } else {
            vec![first, last]
        };
        return Some((numbers, used));
    }
    Some((vec![first], used))
}

/// The numbers of a list at the start of `text`: elements joined by `, and `, `, ` or ` and `.
fn list(text: &str) -> BTreeSet<u32> {
    let mut numbers = BTreeSet::new();
    let Some((first, mut at)) = element(text) else {
        return numbers;
    };
    numbers.extend(first);
    'more: loop {
        for joint in [", and ", ", ", " and "] {
            if let Some(rest) = text[at..].strip_prefix(joint)
                && let Some((next, used)) = element(rest)
            {
                numbers.extend(next);
                at += joint.len() + used;
                continue 'more;
            }
        }
        return numbers;
    }
}

/// Whether the character before byte `at` of `text` ends a word, or there is none.
fn starts_a_word(text: &str, at: usize) -> bool {
    text[..at]
        .chars()
        .next_back()
        .is_none_or(|c| !(c.is_alphanumeric() || c == '_'))
}

/// The items a commit's subject names: `TASKS`, an optional `item ` or `items `, and a list,
/// anywhere in it.
pub(super) fn named_in_subject(subject: &str) -> BTreeSet<u32> {
    let mut items = BTreeSet::new();
    for (at, _) in subject.match_indices("TASKS ") {
        if !starts_a_word(subject, at) {
            continue;
        }
        let rest = &subject[at + "TASKS ".len()..];
        let rest = rest
            .strip_prefix("items ")
            .or_else(|| rest.strip_prefix("item "))
            .unwrap_or(rest);
        items.extend(list(rest));
    }
    items
}

/// The items a row cites: "TASKS item " or "TASKS items " and a list.
pub(super) fn cited(text: &str) -> BTreeSet<u32> {
    let mut items = BTreeSet::new();
    for (at, _) in text.match_indices("TASKS item") {
        if !starts_a_word(text, at) {
            continue;
        }
        let rest = &text[at + "TASKS item".len()..];
        if let Some(rest) = rest.strip_prefix("s ").or_else(|| rest.strip_prefix(' ')) {
            items.extend(list(rest));
        }
    }
    items
}

/// A whitespace-separated token with the punctuation that may open or close it taken away.
fn bare_token(token: &str) -> &str {
    token.trim_matches(|c: char| {
        matches!(
            c,
            '(' | ')' | '[' | ']' | '"' | '\'' | '*' | ',' | ';' | ':'
        )
    })
}

/// Each "item N" or "items N", in any case, that no qualifier stands before: `TASKS`, `decision`
/// or `owner` (or `Decision`, `Owner`), or a specification's clause `§…` with a listed
/// document's name before it. Each is given as it stands, with the word before it.
pub(super) fn bare_references(text: &str) -> Vec<String> {
    let mut bare = Vec::new();
    let lower = text.to_ascii_lowercase();
    for (at, _) in lower.match_indices("item") {
        if !starts_a_word(text, at) {
            continue;
        }
        let rest = &text[at + "item".len()..];
        let word_end = if rest.starts_with("s ") {
            at + "items".len()
        } else if rest.starts_with(' ') {
            at + "item".len()
        } else {
            continue;
        };
        if number(&text[word_end + 1..]).is_none() {
            continue;
        }
        let before: Vec<&str> = text[..at].split_whitespace().collect();
        let last = before.last().map_or("", |t| bare_token(t));
        let qualified = text[..at].ends_with(char::is_whitespace)
            && (QUALIFIERS.contains(&last)
                || (last.starts_with('§')
                    && before.len() >= 2
                    && CLAUSE_DOCUMENTS.contains(&bare_token(before[before.len() - 2]))));
        if !qualified {
            // As it stands: from the word before it, or its own start, to the number's end.
            let spaced = text[..at].ends_with(char::is_whitespace);
            let head = if spaced {
                text[..at].trim_end()
            } else {
                &text[..at]
            };
            let from = head
                .char_indices()
                .rev()
                .find(|(_, c)| c.is_whitespace())
                .map_or(0, |(i, c)| i + c.len_utf8());
            let digits = text[word_end + 1..]
                .bytes()
                .take_while(u8::is_ascii_digit)
                .count();
            bare.push(text[from..word_end + 1 + digits].to_string());
        }
    }
    bare
}

/// The items `TASKS.md`'s Closed table marks `completed`, or why the table cannot be read.
pub(super) fn closed_items(tasks: &str) -> std::result::Result<BTreeSet<u32>, String> {
    Ok(closed_rows(tasks)?
        .into_iter()
        .filter(|(_, state)| state == COMPLETED)
        .map(|(item, _)| item)
        .collect())
}

/// Every row of `TASKS.md`'s Closed table, its item and its state (`completed`, `not planned`),
/// or why the table cannot be read. An item with a row is not open (TASKS item 359).
pub(super) fn closed_rows(tasks: &str) -> std::result::Result<Vec<(u32, String)>, String> {
    let lines: Vec<&str> = tasks.lines().collect();
    let starts: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.trim_end() == CLOSED_SECTION)
        .map(|(index, _)| index)
        .collect();
    let start = match starts.as_slice() {
        [start] => *start,
        [] => return Err(format!("{TASKS} has no section `{CLOSED_SECTION}`")),
        more => {
            return Err(format!(
                "{TASKS} has the section `{CLOSED_SECTION}` {} times",
                more.len()
            ));
        }
    };
    let mut table = lines[start + 1..]
        .iter()
        .enumerate()
        .take_while(|(_, line)| !line.starts_with("## "))
        .skip_while(|(_, line)| !line.trim_start().starts_with('|'))
        .take_while(|(_, line)| line.trim_start().starts_with('|'))
        .map(|(index, line)| (start + 2 + index, *line));
    let Some((header_line, header)) = table.next() else {
        return Err(format!(
            "the section `{CLOSED_SECTION}` of {TASKS} holds no table"
        ));
    };
    let header = super::cells(header).unwrap_or_default();
    if header != CLOSED_HEADER {
        return Err(format!(
            "{TASKS}:{header_line}: the Closed table's header must be `| {} |`",
            CLOSED_HEADER.join(" | ")
        ));
    }
    let mut rows = Vec::new();
    for (line, row) in table.skip(1) {
        let cells = super::cells(row)
            .filter(|cells| cells.len() == CLOSED_HEADER.len())
            .ok_or_else(|| format!("{TASKS}:{line}: a Closed row of another shape"))?;
        let item = cells[0]
            .parse::<u32>()
            .map_err(|_| format!("{TASKS}:{line}: a Closed row whose item is not a number"))?;
        rows.push((item, cells[1].clone()));
    }
    if rows.is_empty() {
        return Err(format!("the Closed table of {TASKS} has no row"));
    }
    Ok(rows)
}

/// Runs git in `root`, with no variable of git's own pointing it elsewhere, and gives its output,
/// or why it failed.
fn git(root: &Path, args: &[&str]) -> std::result::Result<Vec<u8>, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_OBJECT_DIRECTORY")
        .output()
        .map_err(|e| format!("`git {}` could not run: {e}", args.join(" ")))?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(format!(
            "`git {}` failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

/// The history of the tree at `root`: every commit of `HEAD` that is not a merge, or the plain
/// copy's mark, or why it was refused. `on_ci` is whether this runs on CI.
pub(super) fn read_history(root: &Path, on_ci: bool) -> std::result::Result<History, String> {
    if root.join(".git").symlink_metadata().is_err() {
        return if on_ci {
            Err(format!(
                "{} has no `.git`, and on CI a checkout must have one, so the closed items cannot be judged",
                root.display()
            ))
        } else {
            Ok(History::Plain)
        };
    }
    let top = git(root, &["rev-parse", "--show-toplevel"])?;
    let top = String::from_utf8_lossy(&top).trim().to_string();
    let same = matches!(
        (Path::new(&top).canonicalize(), root.canonicalize()),
        (Ok(a), Ok(b)) if a == b
    );
    if !same {
        return Err(format!(
            "the `.git` at {} is not this tree's checkout: git's top is {top:?}",
            root.display()
        ));
    }
    let shallow = git(root, &["rev-parse", "--is-shallow-repository"])?;
    match String::from_utf8_lossy(&shallow).trim() {
        "false" => {}
        "true" => {
            return Err("a shallow clone, whose history would show only its last commits: fetch the whole history (`git fetch --unshallow`, or `fetch-depth: 0` in CI)".into());
        }
        other => {
            return Err(format!(
                "`git rev-parse --is-shallow-repository` answered {other:?}, so whether the history is whole is unknown"
            ));
        }
    }
    let log = git(
        root,
        &[
            "log",
            "--no-merges",
            "--no-renames",
            "--format=%x01%H%x02%s",
            "--name-only",
            "-z",
            "HEAD",
        ],
    )?;
    Ok(History::Git(commits(&log)))
}

/// The commits of `git log -z --name-only --format=%x01%H%x02%s`'s output.
fn commits(log: &[u8]) -> Vec<Commit> {
    let mut commits: Vec<Commit> = Vec::new();
    for piece in log.split(|b| *b == 0) {
        let piece = String::from_utf8_lossy(piece);
        let piece = piece.trim_start_matches('\n');
        if let Some(head) = piece.strip_prefix('\u{1}') {
            let (id, subject) = head.split_once('\u{2}').unwrap_or((head, ""));
            commits.push(Commit {
                id: id.to_string(),
                subject: subject.to_string(),
                paths: Vec::new(),
            });
        } else if !piece.is_empty()
            && let Some(commit) = commits.last_mut()
        {
            commit.paths.push(piece.to_string());
        }
    }
    commits
}

/// The crate a path belongs to: the deepest crate whose directory holds it, after an earlier
/// directory of `renamed` is read as today's.
fn crate_of<'a>(
    path: &str,
    crates: &'a [Crate],
    renamed: &[(String, String)],
) -> Option<&'a Crate> {
    let mut path = path.to_string();
    for (earlier, today) in renamed {
        if let Some(rest) = path.strip_prefix(earlier.as_str())
            && rest.starts_with('/')
        {
            path = format!("{today}{rest}");
            break;
        }
    }
    crates
        .iter()
        .filter(|krate| {
            krate.directory.is_empty()
                || path
                    .strip_prefix(krate.directory.as_str())
                    .is_some_and(|rest| rest.starts_with('/'))
        })
        .max_by_key(|krate| krate.directory.len())
}

/// The crate directories [`RENAME_COMMIT`] renamed, each as (its earlier path, today's), read
/// from that commit's renames ([`directories_from`]). Refused when the commit is not in this
/// history, or its renames are not the nine of [`RENAMED_TODAY`].
pub(super) fn renamed_directories(
    root: &Path,
    crates: &[Crate],
) -> std::result::Result<Vec<(String, String)>, String> {
    let out = git(root, &["show", "-M", "--name-status", "--format=", RENAME_COMMIT]).map_err(
        |e| format!("the rename commit {RENAME_COMMIT} is not in this history, so the renamed directories cannot be read: {e}"),
    )?;
    directories_from(&String::from_utf8_lossy(&out), crates)
}

/// The renamed crate directories in `git show -M --name-status`'s lines: for each crate of the
/// tree whose files moved in from another directory, the directory most of them came from.
/// Refused unless they are exactly [`RENAMED_TODAY`], each a crate of the tree.
pub(super) fn directories_from(
    renames: &str,
    crates: &[Crate],
) -> std::result::Result<Vec<(String, String)>, String> {
    let mut sources: BTreeMap<&str, BTreeMap<String, usize>> = BTreeMap::new();
    for line in renames.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let [status, earlier, today] = fields.as_slice() else {
            continue;
        };
        if !status.starts_with('R') {
            continue;
        }
        let Some(krate) = crate_of(today, crates, &[]) else {
            continue;
        };
        let rest = &today[krate.directory.len()..];
        if let Some(directory) = earlier.strip_suffix(rest)
            && directory != krate.directory
        {
            *sources
                .entry(krate.directory.as_str())
                .or_default()
                .entry(directory.to_string())
                .or_default() += 1;
        }
    }
    let renamed: Vec<(String, String)> = sources
        .into_iter()
        .filter_map(|(today, from)| {
            from.into_iter()
                .max_by_key(|(_, count)| *count)
                .map(|(earlier, _)| (earlier, today.to_string()))
        })
        .collect();
    let found: BTreeSet<&str> = renamed.iter().map(|(_, today)| today.as_str()).collect();
    let wanted: BTreeSet<&str> = RENAMED_TODAY.into_iter().collect();
    let crates_today: BTreeSet<&str> = crates
        .iter()
        .map(|krate| krate.directory.as_str())
        .collect();
    if found != wanted || !wanted.is_subset(&crates_today) {
        return Err(format!(
            "the rename commit's renames give the crate directories {found:?}, where the gate holds them to the nine of TASKS item 353 ({wanted:?}), each a crate of this tree"
        ));
    }
    Ok(renamed)
}

/// How many times [`RENAMES_HEADING`] stands as a whole line of the ledger, outside a fence.
pub(super) fn renames_headings(ledger: &str) -> usize {
    let mut fenced = false;
    let mut count = 0;
    for line in ledger.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        } else if !fenced && line.trim_end() == RENAMES_HEADING {
            count += 1;
        }
    }
    count
}

/// What the items' half found, for the gate's line.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Summary {
    /// Closed items with a commit that changed a crate.
    pub(super) items: usize,
    /// Commits that name an item and change a crate.
    pub(super) commits: usize,
    /// Commits that change a crate and name no item: not judged.
    pub(super) unnamed: usize,
    /// Item-and-row pairs whose item has no Closed row yet, and their items.
    pub(super) waiting: usize,
    pub(super) waiting_items: BTreeSet<u32>,
    /// Whether the renames' heading stands once.
    pub(super) renames_note: bool,
}

/// The rows of the table by crate name: each row's line and its whole text.
pub(super) type RowsByCrate = BTreeMap<String, (usize, String)>;

/// What is wrong, given the ledger's text, the rows by crate, the crates, the closed items, the
/// history, the renamed directories and the items each crate's entry files name as their own
/// ([`super::entries::own`]); and the summary. An entry's bare references are
/// [`super::entries`]' to report.
pub(super) fn judge(
    ledger: &str,
    rows: &RowsByCrate,
    crates: &[Crate],
    closed: &BTreeSet<u32>,
    history: &[Commit],
    renamed: &[(String, String)],
    entries: &BTreeMap<String, BTreeSet<u32>>,
) -> (Vec<String>, Summary) {
    let mut problems = Vec::new();
    let mut summary = Summary::default();
    for (name, (line, text)) in rows {
        for reference in bare_references(text) {
            problems.push(format!(
                "{LEDGER}:{line}: `{name}`'s row has the bare reference \"{reference}\": write \"TASKS item\", \"decision item\" or \"owner item\" before the number, or a listed specification's name and clause, as \"VNBF §13 item 6\" (TASKS item 353)"
            ));
        }
    }
    let headings = renames_headings(ledger);
    if headings > 1 {
        problems.push(format!(
            "{LEDGER}: the renames' heading stands {headings} times; it stands once: `{RENAMES_HEADING}`"
        ));
    }
    let renames_note = headings == 1;
    summary.renames_note = renames_note;
    let cites: BTreeMap<&str, BTreeSet<u32>> = rows
        .iter()
        .map(|(name, (_, text))| {
            let mut items = cited(text);
            items.extend(entries.get(name).into_iter().flatten().copied());
            (name.as_str(), items)
        })
        .collect();
    let answered = |krate: &str, item: u32| {
        cites.get(krate).is_some_and(|items| items.contains(&item))
            || (renames_note && RENAMED.contains(&item) && krate != RENAMES_WROTE_CODE_IN)
    };
    let mut gaps: BTreeMap<(&str, u32), Vec<&str>> = BTreeMap::new();
    let mut waiting: BTreeSet<(&str, u32)> = BTreeSet::new();
    let mut judged_items = BTreeSet::new();
    for commit in history {
        let changed: BTreeSet<&str> = commit
            .paths
            .iter()
            .filter_map(|path| crate_of(path, crates, renamed))
            .map(|krate| krate.name.as_str())
            .collect();
        if changed.is_empty() {
            continue;
        }
        let items = named_in_subject(&commit.subject);
        if items.is_empty() {
            summary.unnamed += 1;
            continue;
        }
        summary.commits += 1;
        for item in items {
            for &krate in &changed {
                if !rows.contains_key(krate) || answered(krate, item) {
                    continue;
                }
                if closed.contains(&item) {
                    gaps.entry((krate, item)).or_default().push(&commit.id);
                } else {
                    waiting.insert((krate, item));
                }
            }
            if closed.contains(&item) {
                judged_items.insert(item);
            }
        }
    }
    let directory: BTreeMap<&str, &str> = crates
        .iter()
        .map(|krate| (krate.name.as_str(), krate.directory.as_str()))
        .collect();
    for ((krate, item), commits) in gaps {
        let mut shown: Vec<&str> = commits.iter().map(|id| &id[..id.len().min(8)]).collect();
        let more = shown.len().saturating_sub(3);
        shown.truncate(3);
        let commits = if more > 0 {
            format!("{} and {more} more", shown.join(", "))
        } else {
            shown.join(", ")
        };
        problems.push(format!(
            "`{krate}` (`{}`): TASKS item {item} changed it ({commits}), and its row cites no TASKS item {item}, nor does an entry file of its folder name it as its own in its first line: add its entry file, or \"TASKS item {item}: <the change, in words> in <commit>, not described in any record\" if nobody can fill it (TASKS items 353 and 360)",
            directory.get(krate).copied().unwrap_or("")
        ));
    }
    summary.items = judged_items.len();
    summary.waiting = waiting.len();
    summary.waiting_items = waiting.iter().map(|(_, item)| *item).collect();
    (problems, summary)
}

/// The gate's line for the items' half.
pub(super) fn line(summary: Option<&Summary>) -> String {
    let Some(summary) = summary else {
        return "xtask: provenance gate: not a git checkout (no `.git` at the root), so the closed items' citations were not judged".to_string();
    };
    let waiting = if summary.waiting == 0 {
        String::new()
    } else {
        // One pair, several pairs of one item, or several items (TASKS item 356), and the items
        // as the records list them: "TASKS item 6", or "TASKS items 6, 349 and 353".
        let items: Vec<String> = summary.waiting_items.iter().map(u32::to_string).collect();
        let listed = match items.as_slice() {
            [one] => format!("TASKS item {one}"),
            [first @ .., last] => format!("TASKS items {} and {last}", first.join(", ")),
            [] => String::new(),
        };
        let waits = match (summary.waiting, items.len()) {
            (1, _) => "pair waits for its item's Closed row",
            (_, 1) => "pairs wait for their item's Closed row",
            _ => "pairs wait for their items' Closed rows",
        };
        format!("; {} item-and-row {waits} ({listed})", summary.waiting)
    };
    format!(
        "xtask: provenance gate: of the commits that change a crate (each commit counted once, not a merge, the renamed directories' earlier paths under today's names), {} name an item and {} name none, so were not judged; the {} closed items they name are cited in the rows or entry files of the crates they changed{waiting}; the renames' note {}",
        summary.commits,
        summary.unnamed,
        summary.items,
        if summary.renames_note {
            "answers for TASKS items 215 and 263"
        } else {
            "is not there, so TASKS items 215 and 263 need each row's own entry"
        }
    )
}

#[cfg(test)]
mod tests;
