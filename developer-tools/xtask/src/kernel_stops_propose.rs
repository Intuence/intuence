//! TASKS item 413 (CLAUDE.md §13 and §83; SF-42, SF-46): the tool that proposes the rows of the list of
//! kernel stops, where a changed kernel needs others than the list has.
//!
//! It writes three tables and a report, and never touches the tables in the tree.
//!
//! - **The facts come first** ([`Facts`]), from the images and the source alone: every stop's place and
//!   calls, every indirect call, every function's digest. The code that makes them is handed no table.
//! - **A reading is carried over only where its facts are the same.** A rule, an exact target, a class
//!   that somebody gave by reading and a reason can't be made from an image. Every other row begins
//!   its reason with [`MARK`], and `check` refuses it until it was read.
//! - **It guesses nothing.** A renamed function is found again by its body, then by its name without the
//!   compiler's running numbers and its stops, then by its stops alone. A stop that moved is found again by its
//!   line's text in its function. Each goes over only where one fits on each side.
//! - **In a function whose body changed no indirect call keeps its rule.** Nothing in the list says which call of
//!   today a listed one was. The report has the old rows beside today's, for comparison alone. A change in one function
//!   can change the bodies of its callers too, with no trace in the source.
//! - **An indirect call without a rule is read first.** Which roots reach a stop depends on the rule of
//!   every indirect call on the way, so the stops are proposed only once each reached call has one.
//! - **The totals must add up,** and the proposal is judged as `check` judges the list: only the marks may
//!   be refused.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;

use super::super::{Call, Image, Insn};
use super::{
    Data, Facts, MARK, Model, StopFact, StopKey, Walk, Which, by_reading, judge, kinds_text,
    proof_named, rows, table_failures,
};

/// One kernel, as `check` reads it.
pub(in crate::instances) struct Kernel {
    pub(in crate::instances) image: Image,
    pub(in crate::instances) insns: Vec<Insn>,
    pub(in crate::instances) calls: Vec<Call>,
    pub(in crate::instances) which: Which,
}

/// What the tool writes.
pub(in crate::instances) struct Proposal {
    /// While [`first`](Self::first) isn't 0, the given ones with today's names and their marks alone.
    pub(in crate::instances) stops: String,
    pub(in crate::instances) sites: String,
    pub(in crate::instances) digests: String,
    pub(in crate::instances) report: String,
    /// What each kernel says by itself, in [`Which::ALL`]'s order.
    pub(in crate::instances) facts: [String; 2],
    /// How many indirect calls must be read before the stops can be proposed.
    pub(in crate::instances) first: usize,
    /// Whether any row differs from the tables that were given.
    pub(in crate::instances) changes: bool,
}

/// The reason of a row that is new.
fn new_reason() -> String {
    format!("{MARK} new")
}

/// The reason of a row that changed: the mark, and what the row said before.
fn was(reason: &str) -> String {
    if reason.starts_with(MARK) {
        reason.to_string()
    } else {
        format!("{MARK} was: {reason}")
    }
}

// ---------------------------------------------------------------------------------------------
// A table as it is rewritten
// ---------------------------------------------------------------------------------------------

/// A listed row: the line it stands on, and its cells.
#[derive(Clone, Debug)]
struct Row<'d> {
    line: usize,
    c: Vec<&'d str>,
}

/// One table: its listed rows, and what becomes of each. A row that is named in neither `changed` nor
/// `gone` is kept, byte for byte and in its place.
struct Table<'d> {
    name: &'static str,
    old: &'d str,
    rows: Vec<Row<'d>>,
    /// By its line: the new row, and why it changes.
    changed: BTreeMap<usize, (String, String)>,
    /// By its line: why it goes.
    gone: BTreeMap<usize, String>,
    /// The rows that come, each with the line it goes after, or `None` for the table's end.
    new: Vec<(Option<usize>, String)>,
}

impl<'d> Table<'d> {
    fn new(name: &'static str, old: &'d str) -> Self {
        let rows = old
            .lines()
            .enumerate()
            .filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#'))
            .map(|(line, l)| Row {
                line,
                c: l.split('\t').collect(),
            })
            .collect();
        Self {
            name,
            old,
            rows,
            changed: BTreeMap::new(),
            gone: BTreeMap::new(),
            new: Vec::new(),
        }
    }

    /// Gives `row` the cells `cells`, all but its reason. The row is kept if they are its own and there is no
    /// `reread`, which says why a row with the same cells must be read again.
    fn set(&mut self, row: &Row<'_>, cells: &[String], why: &str, reread: Option<&str>) {
        let last = row.c.len() - 1;
        let same = cells.len() == last && cells.iter().zip(&row.c).all(|(new, old)| new == old);
        let why = match (same, reread) {
            (true, None) => return,
            (true, Some(reread)) if !row.c[last].starts_with(MARK) => reread,
            (true, Some(_)) => return,
            (false, _) => why,
        };
        let line = format!("{}\t{}", cells.join("\t"), was(row.c[last]));
        self.changed.insert(row.line, (line, why.to_string()));
    }

    fn drop_row(&mut self, row: &Row<'_>, why: &str) {
        self.changed.remove(&row.line);
        self.gone.insert(row.line, why.to_string());
    }

    /// The table with every change in it.
    fn text(&self) -> String {
        let mut out = String::with_capacity(self.old.len());
        let come = |out: &mut String, after: Option<usize>| {
            for (_, line) in self.new.iter().filter(|(at, _)| *at == after) {
                out.push_str(line);
                out.push('\n');
            }
        };
        for (i, line) in self.old.lines().enumerate() {
            if let Some((new, _)) = self.changed.get(&i) {
                out.push_str(new);
                out.push('\n');
            } else if !self.gone.contains_key(&i) {
                out.push_str(line);
                out.push('\n');
            }
            come(&mut out, Some(i));
        }
        come(&mut out, None);
        out
    }

    /// The line after which a new row goes: that of the nearest one before it in `order` that is listed, or
    /// else the line before the first of `block`, or else none.
    fn place<K: std::hash::Hash + Eq>(
        order: &[K],
        at: usize,
        lines: &HashMap<K, usize>,
        block: impl Iterator<Item = usize>,
    ) -> Option<usize> {
        order[..at]
            .iter()
            .rev()
            .find_map(|key| lines.get(key).copied())
            .or_else(|| block.min().and_then(|first| first.checked_sub(1)))
    }

    /// How many rows are kept, changed, gone and new, or how the totals fail to add up.
    fn totals(&self) -> Result<[usize; 4], String> {
        let (changed, gone, new) = (self.changed.len(), self.gone.len(), self.new.len());
        let proposed = rows(&self.text()).count();
        match self.rows.len().checked_sub(changed + gone) {
            Some(kept) if kept + changed + new == proposed => Ok([kept, changed, gone, new]),
            _ => Err(format!(
                "{}: the totals don't add up: {} listed, {changed} changed, {gone} gone, {new} new, {proposed} proposed",
                self.name,
                self.rows.len()
            )),
        }
    }

    fn differs(&self) -> bool {
        !(self.changed.is_empty() && self.gone.is_empty() && self.new.is_empty())
    }

    fn report(&self, out: &mut String) -> Result<(), String> {
        let [kept, changed, gone, new] = self.totals()?;
        let mut line = |text: String| {
            out.push_str(&text);
            out.push('\n');
        };
        line(format!(
            "\n== {}: {} listed = {kept} kept + {changed} changed + {gone} gone; {} proposed = {kept} kept + {changed} changed + {new} new",
            self.name,
            self.rows.len(),
            kept + changed + new
        ));
        let old = |at: usize| self.old.lines().nth(at).unwrap_or_default();
        for (at, (row, why)) in &self.changed {
            line(format!("changed: {why}\n- {}\n+ {row}", old(*at)));
        }
        for (_, row) in &self.new {
            line(format!("new:\n+ {row}"));
        }
        for (at, why) in &self.gone {
            line(format!("gone: {why}\n- {}", old(*at)));
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------------
// The functions, by name and under another name
// ---------------------------------------------------------------------------------------------

/// A mangled name without the compiler's running numbers: the disambiguators of `impl` blocks and closures
/// (`s9_`) and the back-references (`B8_`), which move when another item comes before this one. A
/// disambiguator goes whole, since the first of its kind has none and gets one once another comes before it.
/// Identifiers and constants stay whole. A name that is not Rust's is given back as it is.
fn skeleton(name: &str) -> String {
    let Some(rest) = name.strip_prefix("_R") else {
        return name.to_string();
    };
    let b = rest.as_bytes();
    // Where a run of base-62 digits from `from` ends in `_`: past that `_`.
    let numbered = |from: usize| {
        let end = (from..b.len()).find(|&j| !b[j].is_ascii_alphanumeric())?;
        (b[end] == b'_').then_some(end + 1)
    };
    let mut out = String::from("_R");
    let mut i = 0;
    while i < b.len() {
        let end = if b[i].is_ascii_digit() {
            // An identifier: its length, a `_` where it begins with a digit or a `_`, and its bytes.
            let digits = (i..b.len())
                .find(|&j| !b[j].is_ascii_digit())
                .unwrap_or(b.len());
            let start = digits + usize::from(b.get(digits) == Some(&b'_'));
            start.saturating_add(rest[i..digits].parse().unwrap_or(0))
        } else if b[i] == b'K' {
            // A constant argument: its type and value, to the `_`.
            numbered(i + 1).unwrap_or(i + 1)
        } else if matches!(b[i], b's' | b'B')
            && let Some(end) = numbered(i + 1)
        {
            if b[i] == b'B' {
                out.push_str("B_");
            }
            i = end;
            continue;
        } else {
            i + 1
        };
        let end = end.min(b.len());
        out.push_str(rest.get(i..end).unwrap_or_default());
        i = end;
    }
    out
}

/// What the list or an image says of one function: its stops with their calls, its indirect calls, and the
/// digests given for its body.
#[derive(Clone, Debug, Default)]
struct Outline {
    stops: BTreeMap<(String, String, String, String), usize>,
    sites: Vec<String>,
    digests: BTreeSet<String>,
}

/// The functions that the tables name for one kernel, each with what they say of it.
fn listed_functions(tables: &[&Table<'_>; 3], which: Which) -> BTreeMap<String, Outline> {
    let [stops, sites, digests] = tables;
    let mut out: BTreeMap<String, Outline> = BTreeMap::new();
    for row in &stops.rows {
        let calls: usize = row.c[5 + which.slot()].parse().unwrap_or(0);
        if calls > 0 {
            let place = [0, 1, 2, 3].map(|i| row.c[i].to_string());
            out.entry(row.c[4].to_string())
                .or_default()
                .stops
                .insert(place.into(), calls);
        }
    }
    for row in sites.rows.iter().filter(|r| r.c[0] == which.name()) {
        let holder = out.entry(row.c[1].to_string()).or_default();
        holder.digests.insert(row.c[4].to_string());
        if row.c[5] == "growth" {
            out.entry(row.c[2].to_string()).or_default();
        } else {
            holder.sites.push(row.c[3].to_string());
        }
        for name in super::list(row.c[6]) {
            out.entry(name.to_string()).or_default();
        }
        for (name, digest) in rests_pairs(row.c[8]) {
            out.entry(name.to_string())
                .or_default()
                .digests
                .insert(digest.to_string());
        }
    }
    for row in digests.rows.iter().filter(|r| r.c[0] == which.name()) {
        out.entry(row.c[1].to_string())
            .or_default()
            .digests
            .insert(row.c[2].to_string());
    }
    out
}

/// The `name=digest` pairs of a "rests on" cell, past its `callers<N>:`.
fn rests_pairs(cell: &str) -> impl Iterator<Item = (&str, &str)> {
    let pairs = match cell.split_once(':') {
        Some((depth, rest)) if depth.starts_with("callers") => rest,
        _ => cell,
    };
    pairs.split(';').filter_map(|pair| pair.split_once('='))
}

/// A way to know a listed function again under another name: what it goes by, and whether two names fit.
type Fits<'f> = (&'static str, Box<dyn Fn(&str, &str) -> bool + 'f>);

/// One kernel's functions: today's, and which of them a listed name means.
struct Names {
    /// Today's functions and their digests.
    today: BTreeMap<String, String>,
    /// The names that more than one function has today.
    twice: BTreeSet<String>,
    /// From a listed name to today's, for the functions that were renamed.
    renamed: BTreeMap<String, String>,
    /// The listed functions whose body is not one that the tables hold a digest of.
    changed: BTreeSet<String>,
    notes: Vec<String>,
}

impl Names {
    fn new(facts: &Facts, listed: &BTreeMap<String, Outline>, which: Which) -> Self {
        let (mut today, mut twice) = (BTreeMap::new(), BTreeSet::new());
        let mut outlines: BTreeMap<String, Outline> = BTreeMap::new();
        for (name, digest) in &facts.functions {
            if today.insert(name.clone(), digest.clone()).is_some() {
                twice.insert(name.clone());
            }
            outlines
                .entry(name.clone())
                .or_default()
                .digests
                .insert(digest.clone());
        }
        for fact in &facts.stops {
            let k = &fact.key;
            let place = (
                k.kind.clone(),
                k.file.clone(),
                k.text.clone(),
                k.column.to_string(),
            );
            outlines
                .entry(k.holder.clone())
                .or_default()
                .stops
                .insert(place, fact.calls.len());
        }
        for site in &facts.sites {
            outlines
                .entry(site.holder.clone())
                .or_default()
                .sites
                .push(site.text.clone());
        }
        let mut gone: BTreeSet<&str> = listed
            .keys()
            .map(String::as_str)
            .filter(|name| !today.contains_key(*name))
            .collect();
        let mut fresh: BTreeSet<&str> = today
            .keys()
            .map(String::as_str)
            .filter(|name| !listed.contains_key(*name) && !twice.contains(*name))
            .collect();
        let (mut renamed, mut notes) = (BTreeMap::new(), Vec::new());
        let ways: [Fits<'_>; 3] = [
            (
                "the same body",
                Box::new(|old, new| !listed[old].digests.is_disjoint(&outlines[new].digests)),
            ),
            (
                "the same name but for the compiler's numbers, and the same stops",
                Box::new(|old, new| {
                    skeleton(old) == skeleton(new)
                        && listed[old].stops == outlines[new].stops
                        && listed[old].sites.len() == outlines[new].sites.len()
                }),
            ),
            (
                "the same stops, two or more",
                Box::new(|old, new| {
                    listed[old].stops.len() >= 2 && listed[old].stops == outlines[new].stops
                }),
            ),
        ];
        for (why, fits) in &ways {
            let mut pairs = Vec::new();
            for old in &gone {
                let found: Vec<&str> = fresh.iter().copied().filter(|new| fits(old, new)).collect();
                match found[..] {
                    [new] if gone.iter().filter(|other| fits(other, new)).count() == 1 => {
                        pairs.push((*old, new));
                    }
                    [] => {}
                    _ => notes.push(format!(
                        "{}: {old}\n  is gone, and by \"{why}\" it is not one function alone:{}",
                        which.name(),
                        found
                            .iter()
                            .map(|f| format!("\n  ? {f}"))
                            .collect::<String>()
                    )),
                }
            }
            for (old, new) in pairs {
                gone.remove(old);
                fresh.remove(new);
                notes.push(format!("{}: {old}\n  is now {new}: {why}", which.name()));
                renamed.insert(old.to_string(), new.to_string());
            }
        }
        let changed = listed
            .iter()
            .filter(|(name, outline)| {
                !outline.digests.is_empty()
                    && today
                        .get(*name)
                        .is_some_and(|digest| !outline.digests.contains(digest))
            })
            .map(|(name, _)| name.clone())
            .collect();
        Self {
            today,
            twice,
            renamed,
            changed,
            notes,
        }
    }

    /// Today's name of the function that the tables call `listed`, if it is there and one alone.
    fn now(&self, listed: &str) -> Option<&str> {
        let name = if self.today.contains_key(listed) {
            listed
        } else {
            self.renamed.get(listed)?.as_str()
        };
        self.today
            .get_key_value(name)
            .map(|(name, _)| name.as_str())
            .filter(|name| !self.twice.contains(*name))
    }

    fn digest(&self, name: &str) -> &str {
        self.today.get(name).map_or("?", String::as_str)
    }

    /// A cell of names, joined by `;`, with today's names in it. A name that is gone stays as it is.
    fn cell(&self, cell: &str) -> String {
        cell.split(';')
            .map(|name| self.now(name).unwrap_or(name))
            .collect::<Vec<_>>()
            .join(";")
    }

    /// A "rests on" cell as it is today: the same functions with today's names and digests, or, for a reading
    /// that went through callers and has others now, those.
    fn rests(&self, m: &Model<'_>, holder: &str, cell: &str) -> String {
        if cell == "-" {
            return cell.to_string();
        }
        let named: Vec<(&str, &str)> = rests_pairs(cell).collect();
        let pair = |name: &str| format!("{name}={}", self.digest(name));
        let kept: Vec<String> = named
            .iter()
            .map(|(name, digest)| match self.now(name) {
                Some(now) => pair(now),
                None => format!("{name}={digest}"),
            })
            .collect();
        let Some((head, _)) = cell
            .split_once(':')
            .filter(|(head, _)| head.starts_with("callers"))
        else {
            return kept.join(";");
        };
        let depth = head["callers".len()..].parse().unwrap_or(0);
        let callers: BTreeSet<String> = m
            .unique(holder)
            .map(|f| m.callers_within(f, depth))
            .unwrap_or_default()
            .into_iter()
            .map(|g| m.plain_names[g].clone())
            .collect();
        let same = named
            .iter()
            .map(|(name, _)| self.now(name).unwrap_or(name).to_string())
            .collect::<BTreeSet<_>>()
            == callers;
        let pairs = if same {
            kept
        } else {
            callers.iter().map(|name| pair(name)).collect()
        };
        format!("{head}:{}", pairs.join(";"))
    }
}

// ---------------------------------------------------------------------------------------------
// The indirect calls
// ---------------------------------------------------------------------------------------------

/// A function whose body changed, with its listed calls: for the report, where a reader compares them with today's.
struct Rebuilt {
    which: Which,
    /// Its name today.
    holder: String,
    /// Its listed rows, whole.
    old: Vec<String>,
}

impl Rebuilt {
    /// Its old rows, and its new ones out of `table`.
    fn report(&self, table: &Table<'_>) -> String {
        let start = format!("{}\t{}\t", self.which.name(), self.holder);
        let mut out = format!(
            "{}: {}\n  its body changed. Its old rows stand here for comparison alone: no rule was taken over\n",
            self.which.name(),
            self.holder
        );
        for row in &self.old {
            let _ = writeln!(out, "- {row}");
        }
        let mut new = table
            .new
            .iter()
            .filter(|(_, row)| row.starts_with(&start))
            .peekable();
        if new.peek().is_none() {
            out.push_str("  none of its calls is reached so far\n");
        }
        for (_, row) in new {
            let _ = writeln!(out, "+ {row}");
        }
        out
    }
}

/// Gives each listed indirect call of one kernel its facts of today, and drops those whose call is gone. Returns
/// how many must be read before the stops: a rule that names a function which is there no more, or rests on one,
/// gives no targets, so its row gets the rule `?`.
///
/// **In a function whose body changed no call is carried over.** The list doesn't say what stood around a call, and
/// its instruction names a register, which can be another one in every build. So nothing tells which call of today a
/// listed one was, and its rule on another call could ask for too few targets. Its rows go, and [`add_sites`] asks for
/// each reached call of today. A change in one function can change the body of its callers, with no trace in the source.
fn carry_sites(
    table: &mut Table<'_>,
    which: Which,
    facts: &Facts,
    names: &Names,
    m: &Model<'_>,
    rebuilt: &mut Vec<Rebuilt>,
) -> usize {
    let mut unread = 0;
    let mut today: BTreeMap<&str, Vec<&super::SiteFact>> = BTreeMap::new();
    for site in &facts.sites {
        today.entry(&site.holder).or_default().push(site);
    }
    let mut listed: BTreeMap<String, Vec<Row<'_>>> = BTreeMap::new();
    for row in table.rows.clone() {
        if row.c[0] != which.name() || row.c[5] == "growth" {
            continue;
        }
        match names.now(row.c[1]) {
            Some(now) => listed.entry(now.to_string()).or_default().push(row),
            None => table.drop_row(
                &row,
                "its function is not in the kernel, or not alone under its name",
            ),
        }
    }
    for (holder, rows) in listed {
        let sites = today.get(holder.as_str()).map_or(&[][..], Vec::as_slice);
        let digest = names.digest(&holder);
        if rows.iter().any(|r| r.c[4] != digest) {
            for row in &rows {
                table.drop_row(
                    row,
                    "its function's body changed, and nothing says which call this was",
                );
            }
            rebuilt.push(Rebuilt {
                which,
                old: rows.iter().map(|r| r.c.join("\t")).collect(),
                holder,
            });
            continue;
        }
        // The same body: the same calls, by their ordinals.
        let why = if rows[0].c[1] == holder {
            "what it rests on changed"
        } else {
            "the compiler gave its function another name"
        };
        for row in &rows {
            let Some(site) = sites
                .iter()
                .find(|site| site.ordinal.to_string() == row.c[2])
            else {
                table.drop_row(row, "its function has no such call");
                continue;
            };
            // The callers that a reading went through are found anew, whatever they were.
            let through_callers = row.c[8].starts_with("callers");
            let gone = super::list(row.c[6])
                .into_iter()
                .chain(
                    rests_pairs(row.c[8])
                        .map(|(name, _)| name)
                        .filter(|_| !through_callers),
                )
                .any(|name| names.now(name).is_none());
            unread += usize::from(gone);
            let cells = [
                which.name().to_string(),
                holder.clone(),
                site.ordinal.to_string(),
                site.text.clone(),
                site.digest.clone(),
                if gone { "?" } else { row.c[5] }.to_string(),
                names.cell(row.c[6]),
                row.c[7].to_string(),
                names.rests(m, &holder, row.c[8]),
            ];
            let why = if gone {
                "a function that its rule names or rests on is there no more: read it first"
            } else {
                why
            };
            table.set(row, &cells, why, None);
        }
    }
    unread
}

/// The reached indirect calls that no listed row was found for: each gets a row whose rule is `?`. Returns how
/// many. (A listed call whose rule became `?` has its row already, and is no missing one.)
fn add_sites(table: &mut Table<'_>, facts: &Facts, walk: &Walk<'_>) -> usize {
    let which = walk.which;
    let missing: BTreeSet<(String, usize)> = walk
        .missing
        .iter()
        .map(|&(f, ordinal)| (walk.m.plain_names[f].clone(), ordinal))
        .collect();
    let order: Vec<(String, usize)> = facts
        .sites
        .iter()
        .map(|site| (site.holder.clone(), site.ordinal))
        .collect();
    let mut lines: HashMap<(String, usize), usize> = HashMap::new();
    let mut block = Vec::new();
    for row in &table.rows {
        if row.c[0] != which.name() || row.c[5] == "growth" || table.gone.contains_key(&row.line) {
            continue;
        }
        let changed = table.changed.get(&row.line).map(|(line, _)| line.as_str());
        let cells: Vec<&str> = changed.map_or_else(|| row.c.clone(), |l| l.split('\t').collect());
        lines.insert(
            (cells[1].to_string(), cells[2].parse().unwrap_or(0)),
            row.line,
        );
        block.push(row.line);
    }
    let mut new = Vec::new();
    for (at, site) in facts.sites.iter().enumerate() {
        if missing.contains(&order[at]) {
            let row = [
                which.name(),
                &site.holder,
                &site.ordinal.to_string(),
                &site.text,
                &site.digest,
                "?",
                "-",
                "-",
                "-",
                &new_reason(),
            ]
            .join("\t");
            new.push((Table::place(&order, at, &lines, block.iter().copied()), row));
        }
    }
    let count = new.len();
    table.new.extend(new);
    count
}

/// Drops the rows whose function no root reaches any more: the list holds the reached ones alone.
fn drop_unreached(table: &mut Table<'_>, names: &Names, walk: &Walk<'_>) {
    let reached: BTreeSet<&str> = walk
        .reached
        .values()
        .flatten()
        .map(|&f| walk.m.plain_names[f].as_str())
        .collect();
    for row in table.rows.clone() {
        if row.c[0] == walk.which.name()
            && row.c[5] != "growth"
            && !table.gone.contains_key(&row.line)
            && names
                .now(row.c[1])
                .is_some_and(|now| !reached.contains(now))
        {
            table.drop_row(&row, "no root reaches its function any more");
        }
    }
}

/// The edges into the allocator's error handlers. `complete` says that every reached call has a rule, so that an
/// edge which is not there is gone.
fn growths(
    table: &mut Table<'_>,
    names: &Names,
    walk: &Walk<'_>,
    complete: bool,
    notes: &mut Vec<String>,
) {
    let which = walk.which;
    let mut listed: BTreeMap<(String, String), Row<'_>> = BTreeMap::new();
    let mut last = None;
    for row in table.rows.clone() {
        if row.c[0] != which.name() || row.c[5] != "growth" {
            continue;
        }
        last = Some(row.line);
        let now = |name: &str| names.now(name).unwrap_or(name).to_string();
        listed.insert((now(row.c[1]), now(row.c[2])), row);
    }
    for (f, t, through_site) in walk.growth_edges() {
        let (holder, callee) = (&walk.m.plain_names[f], &walk.m.plain_names[t]);
        if through_site {
            notes.push(format!(
                "{}: {holder}\n  reaches {callee} through an indirect call. No row can hold that: the code has to change",
                which.name()
            ));
            continue;
        }
        let digest = names.digest(holder);
        let Some(row) = listed.remove(&(holder.clone(), callee.clone())) else {
            let cells = [
                which.name(),
                holder,
                callee,
                "-",
                digest,
                "growth",
                "-",
                "-",
                "-",
            ];
            table
                .new
                .push((last, format!("{}\t{}", cells.join("\t"), new_reason())));
            continue;
        };
        // A function that the row rests on and that is there no more can't be named in a row that holds. The report
        // has the old row beside the new one.
        let rests = names.rests(&walk.m, holder, row.c[8]);
        let there: Vec<String> = rests_pairs(&rests)
            .filter(|(name, _)| names.now(name).is_some())
            .map(|(name, digest)| format!("{name}={digest}"))
            .collect();
        let rests = match (rests.starts_with("callers"), there.is_empty()) {
            (true, _) => rests,
            (false, true) => "-".to_string(),
            (false, false) => there.join(";"),
        };
        let cells = [
            which.name().to_string(),
            holder.clone(),
            callee.clone(),
            row.c[3].to_string(),
            digest.to_string(),
            "growth".to_string(),
            names.cell(row.c[6]),
            row.c[7].to_string(),
            rests,
        ];
        table.set(
            &row,
            &cells,
            "its function, or what it rests on, changed",
            None,
        );
    }
    if complete {
        for row in listed.into_values() {
            table.drop_row(&row, "the calls and faults reach no such edge any more");
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The digests
// ---------------------------------------------------------------------------------------------

fn digests(table: &mut Table<'_>, which: Which, facts: &Facts, names: &Names) {
    let mut lines: HashMap<&str, usize> = HashMap::new();
    let mut block = Vec::new();
    for row in table.rows.clone() {
        if row.c[0] != which.name() {
            continue;
        }
        block.push(row.line);
        let role = row.c[3];
        let Some(now) = names.now(row.c[1]) else {
            if role == "tie" {
                // Something else rests on it, so it is never dropped in silence.
                let cells = [0, 1, 2, 3].map(|i| row.c[i].to_string());
                table.set(
                    &row,
                    &cells,
                    "",
                    Some("its function is not in the kernel any more"),
                );
            } else {
                table.drop_row(
                    &row,
                    "its function is not in the kernel, or not alone under its name",
                );
            }
            continue;
        };
        let cells = [which.name(), now, names.digest(now), role].map(str::to_string);
        table.set(&row, &cells, "its function's name or body changed", None);
        if let Some((name, _)) = names.today.get_key_value(now) {
            lines.insert(name, row.line);
        }
    }
    let order: Vec<&str> = facts
        .functions
        .iter()
        .map(|(name, _)| name.as_str())
        .collect();
    for (at, (name, digest)) in facts.functions.iter().enumerate() {
        if proof_named(name) && !lines.contains_key(name.as_str()) {
            let cells = [which.name(), name, digest, "proof"];
            table.new.push((
                Table::place(&order, at, &lines, block.iter().copied()),
                format!("{}\t{}", cells.join("\t"), new_reason()),
            ));
        }
    }
}

/// The digests that the readings need, from the stops as they are proposed: one for each function with a stop that was read
/// or waits for its reader. Without it nothing would say later that the body is not the one that was read.
fn read_digests(
    table: &mut Table<'_>,
    which: Which,
    facts: &Facts,
    names: &Names,
    stops: &Table<'_>,
) {
    let (slot, text) = (which.slot(), stops.text());
    let read: BTreeSet<&str> = rows(&text)
        .filter(|c| c[5 + slot] != "0" && (by_reading(c[7 + slot]) || c[7 + slot] == "?"))
        .map(|c| c[4])
        .collect();
    let mut lines: HashMap<&str, usize> = HashMap::new();
    let mut block = Vec::new();
    for row in table.rows.clone() {
        if row.c[0] != which.name() {
            continue;
        }
        block.push(row.line);
        let Some((name, _)) = names
            .now(row.c[1])
            .and_then(|now| names.today.get_key_value(now))
        else {
            continue;
        };
        if row.c[3] == "read" && !read.contains(name.as_str()) {
            table.drop_row(&row, "no stop in its function was read any more");
        } else {
            lines.insert(name, row.line);
        }
    }
    let order: Vec<&str> = facts
        .functions
        .iter()
        .map(|(name, _)| name.as_str())
        .collect();
    for (at, (name, digest)) in facts.functions.iter().enumerate() {
        // A proof has its own line, and a name that two functions have can't have one: the gate refuses it.
        let wanted = read.contains(name.as_str())
            && !lines.contains_key(name.as_str())
            && !proof_named(name)
            && !names.twice.contains(name);
        if wanted {
            let cells = [which.name(), name, digest, "read"];
            table.new.push((
                Table::place(&order, at, &lines, block.iter().copied()),
                format!("{}\t{}", cells.join("\t"), new_reason()),
            ));
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The stops
// ---------------------------------------------------------------------------------------------

/// What one kernel says of a stop's place: its calls, and the kinds of root that reach them.
type Said = (usize, BTreeSet<&'static str>);

/// Whether a listed stop and a place of today's, of one kind and one text in one file and function, may be the same stop.
type Alike = fn(&Row<'_>, &StopKey) -> bool;

/// The class of a stop that `said` describes: the listed one if it was given by reading, or else what the walk
/// makes of it. `?` is no class, and `check` refuses it: a system call or a fault reaches the stop, and
/// nobody has read it.
fn class(listed: &str, kinds: &BTreeSet<&'static str>, test_code: bool) -> String {
    if by_reading(listed) {
        listed
    } else if kinds.is_empty() {
        "NP"
    } else if kinds.contains("R1") {
        "?"
    } else if test_code && kinds.len() == 1 && kinds.contains("R6bsp") {
        "TC"
    } else {
        "KW"
    }
    .to_string()
}

fn key_of(row: &Row<'_>) -> StopKey {
    StopKey {
        kind: row.c[0].to_string(),
        file: row.c[1].to_string(),
        text: row.c[2].to_string(),
        column: row.c[3].parse().unwrap_or(0),
        holder: row.c[4].to_string(),
    }
}

fn stops(
    table: &mut Table<'_>,
    facts: &[Facts; 2],
    walks: &[Walk<'_>],
    names: &[Names; 2],
    test_code: &BTreeSet<(String, String)>,
) {
    // Every place, the release kernel's first and then the alpha's own, each in its image's order.
    let mut order: Vec<StopKey> = Vec::new();
    let mut said: HashMap<StopKey, [Option<Said>; 2]> = HashMap::new();
    for (slot, (facts, walk)) in facts.iter().zip(walks).enumerate() {
        for StopFact { key, calls } in &facts.stops {
            let entry = said.entry(key.clone()).or_insert_with(|| {
                order.push(key.clone());
                [None, None]
            });
            entry[slot] = Some((calls.len(), walk.kinds_of_all(calls)));
        }
    }
    let rows = table.rows.clone();
    let cells = |key: &StopKey, row: Option<&Row<'_>>| -> Vec<String> {
        let mut out = vec![
            key.kind.clone(),
            key.file.clone(),
            key.text.clone(),
            key.column.to_string(),
            key.holder.clone(),
        ];
        let said = &said[key];
        out.extend(
            said.iter()
                .map(|s| s.as_ref().map_or(0, |s| s.0).to_string()),
        );
        out.extend(said.iter().enumerate().map(|(slot, s)| match s {
            None => "-".to_string(),
            Some((_, kinds)) => {
                let tc =
                    test_code.contains(&(Which::ALL[slot].name().to_string(), key.holder.clone()));
                class(row.map_or("", |r| r.c[7 + slot]), kinds, tc)
            }
        }));
        out.extend(said.iter().map(|s| {
            s.as_ref()
                .map_or_else(|| "-".to_string(), |s| kinds_text(&s.1))
        }));
        out
    };
    // First the rows whose place is there as it was, and then the others, function by function.
    let mut lines: HashMap<StopKey, usize> = HashMap::new();
    let mut left = Vec::new();
    for row in &rows {
        let key = key_of(row);
        if !said.contains_key(&key) {
            left.push(row);
            continue;
        }
        let read = by_reading(row.c[7]) || by_reading(row.c[8]);
        let body = names.iter().any(|n| n.changed.contains(&key.holder));
        table.set(
            row,
            &cells(&key, Some(row)),
            "its calls, what reaches it, or its class changed",
            (read && body).then_some("its function's body changed"),
        );
        lines.insert(key, row.line);
    }
    let now = |holder: &str| {
        names
            .iter()
            .find_map(|n| n.now(holder))
            .unwrap_or(holder)
            .to_string()
    };
    // A row and a place go together only if each fits the other alone. A stop whose line has another text is another
    // stop: it is new, and the listed one is gone.
    let ways: [(&str, Alike); 2] = [
        ("the compiler gave its function another name", |r, k| {
            r.c[3] == k.column.to_string()
        }),
        ("it moved to another column", |_, _| true),
    ];
    for (why, alike) in ways {
        let free: Vec<&StopKey> = order.iter().filter(|k| !lines.contains_key(*k)).collect();
        let fits = |row: &Row<'_>, k: &StopKey| {
            k.kind == row.c[0]
                && k.file == row.c[1]
                && k.text == row.c[2]
                && k.holder == now(row.c[4])
                && alike(row, k)
        };
        let mut paired = BTreeSet::new();
        for row in &left {
            let found: Vec<&StopKey> = free.iter().copied().filter(|k| fits(row, k)).collect();
            if let [key] = found[..]
                && left.iter().filter(|other| fits(other, key)).count() == 1
            {
                table.set(row, &cells(key, Some(*row)), why, None);
                lines.insert(key.clone(), row.line);
                paired.insert(row.line);
            }
        }
        left.retain(|row| !paired.contains(&row.line));
    }
    for row in left {
        table.drop_row(row, "neither kernel has a stop there any more");
    }
    for (at, key) in order.iter().enumerate() {
        if !lines.contains_key(key) {
            table.new.push((
                Table::place(&order, at, &lines, rows.iter().map(|r| r.line)),
                format!("{}\t{}", cells(key, None).join("\t"), new_reason()),
            ));
        }
    }
}

/// What can be said of the stops while calls must be read first: the names that the compiler changed, and the mark for
/// each stop that somebody read in a function whose body changed. It can't wait: this proposal's digests are today's,
/// so the next run over it finds that body as listed.
fn stops_so_far(table: &mut Table<'_>, names: &[Names; 2]) {
    for row in table.rows.clone() {
        let holder = row.c[4];
        let mut cells: Vec<String> = row.c[..row.c.len() - 1]
            .iter()
            .map(|cell| (*cell).to_string())
            .collect();
        cells[4] = names
            .iter()
            .find_map(|n| n.now(holder))
            .unwrap_or(holder)
            .to_string();
        let read = by_reading(row.c[7]) || by_reading(row.c[8]);
        let body = names.iter().any(|n| n.changed.contains(holder));
        table.set(
            &row,
            &cells,
            "the compiler gave its function another name",
            (read && body).then_some("its function's body changed"),
        );
    }
}

// ---------------------------------------------------------------------------------------------
// The proposal
// ---------------------------------------------------------------------------------------------

/// What one image says by itself, one fact a line, in the image's order.
fn facts_text(facts: &Facts) -> String {
    let mut out = String::new();
    for StopFact { key, calls } in &facts.stops {
        let StopKey {
            kind,
            file,
            text,
            column,
            holder,
        } = key;
        let _ = writeln!(
            out,
            "stop\t{kind}\t{file}\t{text}\t{column}\t{holder}\t{}",
            calls.len()
        );
    }
    for site in &facts.sites {
        let _ = writeln!(
            out,
            "site\t{}\t{}\t{}\t{}",
            site.holder, site.ordinal, site.text, site.digest
        );
    }
    for (name, digest) in &facts.functions {
        let _ = writeln!(out, "function\t{name}\t{digest}");
    }
    out
}

/// The rows that the kernels need, from the tables in `data`.
pub(in crate::instances) fn propose(
    kernels: &[Kernel; 2],
    data: &Data<'_>,
) -> Result<Proposal, String> {
    let form: Vec<String> = table_failures(data)
        .into_iter()
        .filter(|f| !f.contains(MARK))
        .collect();
    if !form.is_empty() {
        return Err(format!(
            "the tables are not in their form, so nothing is proposed:\n  {}",
            form.join("\n  ")
        ));
    }
    let mut models = kernels
        .each_ref()
        .map(|k| Model::new(&k.image, &k.insns, &k.calls));
    let [release, alpha] = &mut models;
    let facts = [
        Facts::of(release, &kernels[0].calls),
        Facts::of(alpha, &kernels[1].calls),
    ];
    let mut stop_table = Table::new(super::TABLES[0].0, data.stops);
    let mut site_table = Table::new(super::TABLES[1].0, data.sites);
    let mut digest_table = Table::new(super::TABLES[2].0, data.digests);
    let names = [0, 1].map(|i| {
        let which = kernels[i].which;
        let listed = listed_functions(&[&stop_table, &site_table, &digest_table], which);
        Names::new(&facts[i], &listed, which)
    });
    let mut notes: Vec<String> = names.iter().flat_map(|n| n.notes.clone()).collect();

    let mut first = 0;
    let mut rebuilt = Vec::new();
    for ((k, m), (facts, names)) in kernels.iter().zip(&models).zip(facts.iter().zip(&names)) {
        first += carry_sites(&mut site_table, k.which, facts, names, m, &mut rebuilt);
    }
    let carried = site_table.text();
    let sites_only = Data {
        stops: "",
        sites: &carried,
        digests: "",
    };
    let walks: Vec<Walk<'_>> = kernels
        .iter()
        .map(|k| Walk::new(&k.image, &k.insns, &k.calls, k.which, &sites_only))
        .collect();
    for (facts, walk) in facts.iter().zip(&walks) {
        first += add_sites(&mut site_table, facts, walk);
    }
    let complete = first == 0;
    for (walk, (facts, names)) in walks.iter().zip(facts.iter().zip(&names)) {
        if complete {
            drop_unreached(&mut site_table, names, walk);
        }
        growths(&mut site_table, names, walk, complete, &mut notes);
        digests(&mut digest_table, walk.which, facts, names);
    }
    if complete {
        let test_code: BTreeSet<(String, String)> = rows(&digest_table.text())
            .filter(|c| c.len() == 5 && c[3] == "proof-tc")
            .map(|c| (c[0].to_string(), c[1].to_string()))
            .collect();
        stops(&mut stop_table, &facts, &walks, &names, &test_code);
        for (walk, (facts, names)) in walks.iter().zip(facts.iter().zip(&names)) {
            read_digests(&mut digest_table, walk.which, facts, names, &stop_table);
        }
    } else {
        stops_so_far(&mut stop_table, &names);
    }

    let mut report = String::new();
    if !rebuilt.is_empty() {
        report.push_str(
            "Where a function's body changed, its old calls stand beside today's for comparison alone: no rule was taken over.\n\n",
        );
    }
    report.push_str(
        "The rows of the list of kernel stops, as the kernels need them (TASKS item 413).\n\
         Every changed and new row is marked: read it, write its reason, take the mark away.\n",
    );
    if !complete {
        let _ = write!(
            report,
            "\n{first} indirect call(s) have no rule yet, which is `?` in {}. Read them first, write their rules there, and \
             run this again with --tables on this folder. The stops wait for that, since what reaches them depends on it: until \
             then they have today's names and their marks, and nothing else is new in them.\n",
            site_table.name
        );
    }
    for note in &notes {
        let _ = write!(report, "\n{note}\n");
    }
    for function in &rebuilt {
        let _ = write!(report, "\n{}", function.report(&site_table));
    }
    let shown = [&site_table, &digest_table, &stop_table];
    for table in shown {
        table.report(&mut report)?;
    }
    Ok(Proposal {
        changes: shown.iter().any(|t| t.differs()),
        stops: stop_table.text(),
        sites: site_table.text(),
        digests: digest_table.text(),
        report,
        facts: facts.each_ref().map(facts_text),
        first,
    })
}

/// What the gate says of a whole proposal beyond what every proposal has: its marks, and the class `?` that stands
/// for a stop nobody has read. It must be nothing.
pub(in crate::instances) fn refused(kernels: &[Kernel; 2], data: &Data<'_>) -> Vec<String> {
    let mut out = table_failures(data);
    for k in kernels {
        out.extend(judge(&k.image, &k.insns, &k.calls, k.which, data));
    }
    out.retain(|f| !f.contains(MARK) && !f.contains(": class ? "));
    out
}

#[cfg(test)]
mod tests {
    //! The proposal on the small kernel that the gate's own tests use, as both kernels: what doesn't change comes back
    //! byte for byte, and each planted change shows as itself and as nothing else.

    use std::collections::HashMap;

    use super::super::super::{Image, Location, Shape, instruction};
    use super::super::tests::{DISPATCH, FEED, HELPER, PROOF, RUN, SITE, SYMBOLS, listing};
    use super::super::{Data, MARK, Which, table_failures};
    use super::{Kernel, Proposal, propose, refused, skeleton};

    /// A located call: its address, its line and its column in `planted.rs`.
    type Place = (u64, u32, u32);

    /// Where the small kernel's three stops are: `helper`'s, `spare`'s, which nothing reaches, and the proof's.
    const PLACES: [Place; 3] = [(0x5000, 10, 9), (0x5800, 20, 9), (0x7000, 30, 9)];

    /// The small kernel, twice: with each `(from, to)` of `names` changed in its symbols and of `lines` in its
    /// listing, where a `;` stands between two lines.
    fn kernels(names: &[(&str, &str)], lines: &[(&str, &str)], places: &[Place]) -> [Kernel; 2] {
        Which::ALL.map(|which| {
            let symbols = SYMBOLS
                .iter()
                .map(|(at, name)| {
                    let name = names.iter().fold((*name).to_string(), |name, (from, to)| {
                        name.replace(from, to)
                    });
                    (*at, name)
                })
                .collect();
            let shape = Shape::Elf {
                sections: Vec::new(),
                relocations: HashMap::new(),
                got: (0, 0),
            };
            let image = Image::new("small", None, Vec::new(), shape, symbols, true).unwrap();
            let mut text = listing(FEED, SITE).join("\n");
            for (from, to) in lines {
                assert!(text.contains(from), "{from:?}");
                text = text.replace(from, &to.replace(';', "\n"));
            }
            let insns: Vec<_> = text.lines().filter_map(instruction).collect();
            let mut calls = image.calls(&insns);
            for &(at, line, column) in places {
                let call = calls.iter_mut().find(|c| c.at == at).unwrap();
                call.locations.push(Location {
                    file: "framekernel/src/planted.rs".into(),
                    line,
                    column,
                });
            }
            Kernel {
                image,
                insns,
                calls,
                which,
            }
        })
    }

    fn small() -> [Kernel; 2] {
        kernels(&[], &[], &PLACES)
    }

    /// Three tables of their own.
    #[derive(Clone, Debug, PartialEq, Eq)]
    struct Texts([String; 3]);

    impl Texts {
        fn data(&self) -> Data<'_> {
            Data {
                stops: &self.0[0],
                sites: &self.0[1],
                digests: &self.0[2],
            }
        }

        fn of(proposal: &Proposal) -> Self {
            Self([
                proposal.stops.clone(),
                proposal.sites.clone(),
                proposal.digests.clone(),
            ])
        }

        /// The table at `which` with its one `from` as `to`.
        fn with(mut self, which: usize, from: &str, to: &str) -> Self {
            assert_eq!(self.0[which].matches(from).count(), 1, "{from:?}");
            self.0[which] = self.0[which].replace(from, to);
            self
        }

        /// Every call without a rule with `rule`, as whoever read them would write it.
        fn answered(mut self, rule: &str) -> Self {
            let unread = format!("\t?\t-\t-\t-\t{MARK} new");
            assert!(self.0[1].contains(&unread), "{}", self.0[1]);
            self.0[1] = self.0[1].replace(&unread, &format!("\t{rule}\t-\t-\tread"));
            self
        }

        fn row(&self, which: usize, has: &str) -> &str {
            let found: Vec<&str> = self.0[which].lines().filter(|l| l.contains(has)).collect();
            assert_eq!(found.len(), 1, "{has:?}: {found:#?}");
            found[0]
        }
    }

    /// The list of `kernels`, as a reader left it. `helper` and `proof` are the names of those two there.
    fn list_of(kernels: &[Kernel; 2], helper: &str, proof: &str) -> Texts {
        let digest = |name: &str| {
            let mut m = super::Model::new(&kernels[0].image, &kernels[0].insns, &kernels[0].calls);
            let f = m.unique(name).unwrap();
            m.digest(f)
        };
        let stop = |line: u32, rest: String| {
            format!("overflow-add\tframekernel/src/planted.rs\t(line {line} not read)\t9\t{rest}\n")
        };
        let stops = format!(
            "# the stops\n{}{}{}",
            stop(10, format!("{helper}\t1\t1\tU\tU\tR1,R2\tR1,R2\ta bound")),
            stop(
                20,
                "_RNvNt11framekernel4work5spare\t1\t1\tNP\tNP\t-\t-\tno path".into()
            ),
            stop(
                30,
                format!("{proof}\t1\t1\tTC\tTC\tR6bsp\tR6bsp\ttest code")
            ),
        );
        let each = |row: &dyn Fn(&str) -> String| row("release") + &row("alpha");
        let sites = each(&|which| {
            format!(
                "{which}\t{DISPATCH}\t0\tcall qword ptr [rip ]\t{}\thooks\t-\t-\t-\tthe hooks\n\
                 {which}\t{RUN}\t0\tcall rax\t{}\texact\t{helper}\t-\t-\tits one target\n",
                digest(DISPATCH),
                digest(RUN)
            )
        });
        let digests = each(&|which| {
            format!(
                "{which}\t{helper}\t{}\tread\tits stop was read\n\
                 {which}\t{proof}\t{}\tproof-tc\ta proof\n",
                digest(helper),
                digest(proof)
            )
        });
        Texts([
            stops,
            format!("# the calls\n{sites}"),
            format!("# the digests\n{digests}"),
        ])
    }

    fn listed() -> Texts {
        list_of(&small(), HELPER, PROOF)
    }

    /// The proposal for `kernels` over `list`, which must hold but for its marks and for the roots that the small
    /// kernel lacks.
    fn proposed(kernels: &[Kernel; 2], list: &Texts) -> Proposal {
        let proposal = propose(kernels, &list.data()).unwrap();
        if proposal.first == 0 {
            let said: Vec<String> = refused(kernels, &Texts::of(&proposal).data())
                .into_iter()
                .filter(|f| !f.contains("no root of kind"))
                .collect();
            assert!(said.is_empty(), "{said:#?}\n{}", proposal.report);
        }
        proposal
    }

    /// The lines of `new` that `old` lacks, and those of `old` that `new` lacks.
    fn differ(old: &str, new: &str) -> (Vec<String>, Vec<String>) {
        let lacks = |a: &str, b: &str| {
            a.lines()
                .filter(|l| !b.lines().any(|other| other == *l))
                .map(str::to_string)
                .collect()
        };
        (lacks(new, old), lacks(old, new))
    }

    #[test]
    fn what_does_not_change_comes_back_byte_for_byte() {
        let list = listed();
        let proposal = proposed(&small(), &list);
        assert_eq!(Texts::of(&proposal), list, "{}", proposal.report);
        assert!(!proposal.changes);
        // Also where the rows stand in another order than the image's.
        let mut turned = list.clone();
        for table in &mut turned.0 {
            let (head, body) = table.split_once('\n').unwrap();
            let rows: Vec<&str> = body.lines().rev().collect();
            *table = format!("{head}\n{}\n", rows.join("\n"));
        }
        assert_ne!(turned, list);
        assert_eq!(Texts::of(&proposed(&small(), &turned)), turned);
    }

    /// The Founder's condition: the facts are the same with a list to look at and without one.
    #[test]
    fn the_facts_do_not_depend_on_the_tables() {
        let with = propose(&small(), &listed().data()).unwrap();
        let empty = Texts(["# none\n", "# none\n", "# none\n"].map(str::to_string));
        let without = propose(&small(), &empty.data()).unwrap();
        assert_eq!(with.facts, without.facts);
        assert!(with.facts[0].contains(&format!("site\t{RUN}\t0\tcall rax\t")));
        // Without rules there is no walk: the reached calls come first, and no stop is proposed.
        assert!(without.first > 0);
        assert_eq!(without.stops, "# none\n");
    }

    #[test]
    fn a_stop_that_moved_shows_once_with_its_old_reason() {
        let places = [(0x5000, 10, 13), PLACES[1], PLACES[2]];
        let kernels = kernels(&[], &[], &places);
        let list = listed();
        let proposal = proposed(&kernels, &list);
        let (new, old) = differ(&list.0[0], &Texts::of(&proposal).0[0]);
        assert_eq!((new.len(), old.len()), (1, 1), "{new:#?}");
        assert!(
            new[0].contains(&format!("\t13\t{HELPER}\t1\t1\tU\tU\tR1,R2\tR1,R2\t"))
                && new[0].ends_with(&format!("\t{MARK} was: a bound")),
            "{new:#?}"
        );
        assert!(proposal.report.contains("it moved to another column"));
        assert!(
            proposal
                .report
                .contains("3 listed = 2 kept + 1 changed + 0 gone; 3 proposed")
        );
        // The gate refuses the row until somebody has read it.
        assert_eq!(table_failures(&Texts::of(&proposal).data()).len(), 1);
    }

    #[test]
    fn a_new_stop_and_one_that_goes_show_once_each() {
        // `helper` stops in a second place, and `spare` in none.
        let lines = [("5005: ret", "5005: call 0x6000 <panic>;500a: ret")];
        let kernels = kernels(&[], &lines, &[PLACES[0], (0x5005, 11, 9), PLACES[2]]);
        let list = listed();
        let proposal = proposed(&kernels, &list);
        let texts = Texts::of(&proposal);
        let (new, old) = differ(&list.0[0], &texts.0[0]);
        assert_eq!((new.len(), old.len()), (2, 2), "{new:#?}");
        // The stop that was read in `helper` is where it was, and its function has another body.
        assert!(
            new[0].ends_with(&format!("\t{MARK} was: a bound"))
                && proposal.report.contains("its function's body changed"),
            "{new:#?}"
        );
        // A system call reaches the new one and nobody has read it, so it has no class.
        assert!(
            new[1].contains(&format!(
                "(line 11 not read)\t9\t{HELPER}\t1\t1\t?\t?\tR1,R2\tR1,R2\t"
            )) && new[1].ends_with(&format!("\t{MARK} new")),
            "{new:#?}"
        );
        assert!(old[1].contains("5spare"), "{old:#?}");
        assert!(
            proposal
                .report
                .contains("3 listed = 1 kept + 1 changed + 1 gone; 3 proposed")
        );
        // It stands after the row before it in the image.
        let at = |has: &str| texts.0[0].lines().position(|l| l.contains(has)).unwrap();
        assert_eq!(at("(line 11 not read)"), at("(line 10 not read)") + 1);
    }

    /// `impl` blocks that come before others move the compiler's numbers: `s0_` becomes `s2_`.
    const NUMBERED: [(&str, &str); 2] = [
        (
            "_RNvNtCs2_11framekernel4work6helper",
            "_RNvMsX_NtCs2_11framekernel4work6helper",
        ),
        (
            "_RNvNtCs2_11framekernel9ipc_proof5prove",
            "_RNvMsX_NtCs2_11framekernel9ipc_proof5prove",
        ),
    ];

    /// The small kernel whose helper and proof are in the `impl` block `number`, and what the two are called.
    fn numbered(number: &str, lines: &[(&str, &str)]) -> ([Kernel; 2], [String; 2]) {
        let names = NUMBERED.map(|(from, to)| (from, to.replace("sX_", number)));
        let names: Vec<(&str, &str)> = names
            .iter()
            .map(|(from, to)| (*from, to.as_str()))
            .collect();
        let called =
            [HELPER, PROOF].map(|name| name.replace("_RNvNt", &format!("_RNvM{number}Nt")));
        (kernels(&names, lines, &PLACES), called)
    }

    /// The proof has a body of its own, so that its digest is no other function's.
    const OWN_BODY: [(&str, &str); 1] = [("7005: ret", "7005: nop;7006: ret")];

    #[test]
    fn a_renamed_function_is_found_and_its_rows_are_marked() {
        let (before, [helper, proof]) = numbered("s0_", &OWN_BODY);
        let list = list_of(&before, &helper, &proof);
        assert_eq!(Texts::of(&proposed(&before, &list)), list);
        let (after, [new_helper, new_proof]) = numbered("s2_", &OWN_BODY);
        let proposal = proposed(&after, &list);
        let texts = Texts::of(&proposal);
        for (old, new, why) in [
            (&proof, &new_proof, "the same body"),
            (&helper, &new_helper, "the same body"),
        ] {
            assert!(
                proposal
                    .report
                    .contains(&format!("release: {old}\n  is now {new}: {why}")),
                "{}",
                proposal.report
            );
            assert!(texts.0.iter().all(|t| !t.contains(old.as_str())), "{old}");
            let row = texts.row(0, new);
            assert!(row.contains(&format!("\t{MARK} was: ")), "{row}");
        }
        // The class and the rule go over with it, and the call that names it as its target is marked too.
        assert!(texts.row(0, &new_helper).contains("\tU\tU\t"));
        for which in ["release", "alpha"] {
            let row = texts.row(1, &format!("{which}\t{RUN}\t"));
            assert!(
                row.contains(&format!("\texact\t{new_helper}\t"))
                    && row.ends_with(&format!("\t{MARK} was: its one target")),
                "{row}"
            );
            // What does not name either stays.
            assert!(
                !texts
                    .row(1, &format!("{which}\t{DISPATCH}\t"))
                    .contains(MARK)
            );
        }
    }

    #[test]
    fn two_functions_that_fit_are_named_and_none_is_paired() {
        // The helper and the spare become two functions whose names differ in the compiler's number alone, with the
        // same stop in each. Either could be the listed helper.
        let two = [
            (NUMBERED[0].0, "_RNvMs2_NtCs2_11framekernel4work6helper"),
            (
                "_RNvNtCs2_11framekernel4work5spare",
                "_RNvMs3_NtCs2_11framekernel4work6helper",
            ),
        ];
        let after = kernels(&two, &[], &[PLACES[0], (0x5800, 10, 9), PLACES[2]]);
        let one = [(NUMBERED[0].0, "_RNvMs0_NtCs2_11framekernel4work6helper")];
        let helper = HELPER.replace("_RNvNt", "_RNvMs0_Nt");
        let list = list_of(&kernels(&one, &[], &PLACES), &helper, PROOF);
        let proposal = propose(&after, &list.data()).unwrap();
        let report = &proposal.report;
        assert!(!report.contains(&format!("{helper}\n  is now")), "{report}");
        for number in ["s2_", "s3_"] {
            let candidate = format!("\n  ? {}", helper.replace("s0_", number));
            assert!(report.contains(&candidate), "{report}");
        }
        // The call whose rule names the helper has no target any more, in either kernel: it is read first, and until
        // then no stop is proposed.
        assert_eq!(proposal.first, 2);
        let row = proposal
            .sites
            .lines()
            .find(|l| l.starts_with(&format!("release\t{RUN}\t")))
            .unwrap();
        assert!(
            row.contains(&format!("\t?\t{helper}\t"))
                && row.ends_with(&format!("\t{MARK} was: its one target")),
            "{row}"
        );
    }

    #[test]
    fn a_way_that_fits_two_leaves_it_to_the_next() {
        // Without a body of its own the proof has the helper's digest, so only its name and stops tell it.
        let (before, [helper, proof]) = numbered("s0_", &[]);
        let list = list_of(&before, &helper, &proof);
        let (after, [_, new_proof]) = numbered("s2_", &[]);
        let report = proposed(&after, &list).report;
        assert!(
            report.contains(&format!(
                "release: {proof}\n  is gone, and by \"the same body\" it is not one function alone:"
            )) && report.contains(&format!(
                "release: {proof}\n  is now {new_proof}: the same name but for the compiler's numbers"
            )),
            "{report}"
        );
    }

    /// What stands in the report over the old and the new calls of a function whose body changed.
    const FOR_COMPARISON: &str = "  its body changed. Its old rows stand here for comparison alone: no rule was taken over\n";

    /// The call of `run` loads from another place, so its body is another.
    const OTHER_FEED: (&str, &str) = (
        "3000: mov rax, qword ptr [rdi + 0x18]",
        "3000: mov rax, qword ptr [rdi + 0x20]",
    );

    #[test]
    fn a_changed_body_carries_no_rule_over_and_marks_what_was_read_in_it() {
        // The proof's stop as a reading, in a function whose digest the list holds.
        let list = listed().with(
            0,
            "\tTC\tTC\tR6bsp\tR6bsp\ttest code",
            "\tI\tI\tR6bsp\tR6bsp\tits lock",
        );
        // Where no call has to be read first, one step has the mark.
        let one = proposed(&kernels(&[], &OWN_BODY, &PLACES), &list);
        assert_eq!(one.first, 0, "{}", one.report);
        let one = Texts::of(&one);
        let stop = one.row(0, PROOF);
        assert!(stop.ends_with(&format!("\t{MARK} was: its lock")), "{stop}");
        // Where one has, it takes two.
        let kernels = kernels(&[], &[OTHER_FEED, OWN_BODY[0]], &PLACES);
        let proposal = proposed(&kernels, &list);
        let report = &proposal.report;
        assert_eq!(proposal.first, 2, "{report}");
        let half = Texts::of(&proposal);
        for which in ["release", "alpha"] {
            let call = format!("{which}\t{RUN}\t0\tcall rax\t");
            let (old, new) = (list.row(1, &call), half.row(1, &call));
            assert!(new.ends_with(&format!("\t?\t-\t-\t-\t{MARK} new")), "{new}");
            assert!(
                report.contains(&format!(
                    "\n{which}: {RUN}\n{FOR_COMPARISON}- {old}\n+ {new}\n"
                )),
                "{report}"
            );
            let digest = half.row(2, &format!("{which}\t{PROOF}\t"));
            assert!(
                digest.ends_with(&format!("\t{MARK} was: a proof")),
                "{digest}"
            );
        }
        assert!(
            report.starts_with("Where a function's body changed, its old calls stand beside today's for comparison alone: no rule was taken over.\n"),
            "{report}"
        );
        // The stop that was read in the proof is marked at once, since the next run finds today's digests in the tables.
        let stop = half.row(0, PROOF);
        assert!(stop.ends_with(&format!("\t{MARK} was: its lock")), "{stop}");
        assert!(!half.row(0, HELPER).contains(MARK));
        // Whoever reads the two calls gives them their rule. The stops follow, and that mark stays.
        let read = half.answered(&format!("exact\t{HELPER}"));
        let proposal = proposed(&kernels, &read);
        assert_eq!(proposal.first, 0);
        assert_eq!(Texts::of(&proposal), read, "{}", proposal.report);
    }

    /// A reading is of a body. The function of a stop that was read has its digest in the list, so another body marks the
    /// stop, also where the function has no indirect call and isn't a proof, and nothing else of it is listed.
    #[test]
    fn a_changed_body_marks_what_was_read_in_it_wherever_it_is() {
        let list = listed();
        let kernels = kernels(&[], &[("5005: ret", "5005: nop;5006: ret")], &PLACES);
        // The gate takes `main`'s list no more, and says which function it is.
        let said = refused(&kernels, &list.data());
        for which in ["release", "alpha"] {
            assert!(
                said.iter()
                    .any(|f| f.contains(&format!("{HELPER} (read) changed (digest "))),
                "{which}: {said:#?}"
            );
        }
        let proposal = proposed(&kernels, &list);
        assert_eq!(proposal.first, 0);
        let texts = Texts::of(&proposal);
        let stop = texts.row(0, HELPER);
        assert!(
            stop.ends_with(&format!("\tU\tU\tR1,R2\tR1,R2\t{MARK} was: a bound")),
            "{stop}"
        );
        for which in ["release", "alpha"] {
            let digest = texts.row(2, &format!("{which}\t{HELPER}\t"));
            assert!(
                digest.ends_with(&format!("\tread\t{MARK} was: its stop was read")),
                "{digest}"
            );
            assert!(!texts.row(2, &format!("{which}\t{PROOF}\t")).contains(MARK));
        }
        assert_eq!(texts.0[0].matches(MARK).count(), 1);
        assert_eq!(texts.0[1], list.0[1]);
    }

    /// The list gets a function's digest with the first stop in it that has to be read, and loses it with the last.
    #[test]
    fn a_function_has_its_digest_for_as_long_as_a_stop_in_it_is_read() {
        // Without its digests the list is refused, and the tool puts them where they belong, marked.
        let mut without = listed();
        without.0[2] = without.0[2]
            .lines()
            .filter(|l| !l.contains(HELPER))
            .map(|l| format!("{l}\n"))
            .collect();
        let missing = |which: &str| {
            format!(
                "{which} kernel: {HELPER}: a stop in it was read, and the list holds no digest of it"
            )
        };
        let mut said = refused(&small(), &without.data());
        said.retain(|f| f.contains("the list holds no digest"));
        assert_eq!(said, [missing("release"), missing("alpha")]);
        let proposal = proposed(&small(), &without);
        let read = format!("\tread\t{MARK} new\n");
        let mut texts = Texts::of(&proposal);
        assert_eq!(texts.0[2].matches(&read).count(), 2, "{}", proposal.report);
        texts.0[2] = texts.0[2].replace(&read, "\tread\tits stop was read\n");
        assert_eq!(texts, listed());
        // The system call goes to `spare` now, so that stop waits for its reader, and nothing reaches the other one.
        let spare = "_RNvNt11framekernel4work5spare";
        let mut list = listed();
        list.0[1] = list.0[1].replace(
            &format!("\texact\t{HELPER}\t"),
            &format!("\texact\t{spare}\t"),
        );
        list.0[0] = list.0[0].replace("\tU\tU\tR1,R2\tR1,R2\ta bound", "\tNP\tNP\t-\t-\tno path");
        let proposal = proposed(&small(), &list);
        let texts = Texts::of(&proposal);
        for which in ["release", "alpha"] {
            let row = texts.row(2, &format!("{which}\t{spare}\t"));
            assert!(row.ends_with(&format!("\tread\t{MARK} new")), "{row}");
        }
        assert!(!texts.0[2].contains(HELPER), "{}", texts.0[2]);
        assert!(
            proposal
                .report
                .contains("gone: no stop in its function was read any more"),
            "{}",
            proposal.report
        );
    }

    /// The fault that this tool had: it paired the calls of a changed body by their text and their order, so a reading
    /// went to another call. Here a function has two calls of one text, each with its own target, and they change places.
    #[test]
    fn two_calls_of_one_text_that_change_places_take_no_rule_over() {
        let spare = "_RNvNt11framekernel4work5spare";
        let second = |from: &'static str| -> (&'static str, &'static str) { ("3009: ret", from) };
        let before = kernels(
            &[],
            &[second(
                "3009: mov rax, qword ptr [rdi + 0x20];3010: call rax;3012: ret",
            )],
            &PLACES,
        );
        // The first call goes to `helper`, and the second one to `spare`, which has a stop that is read now as well.
        let first = proposed(&before, &list_of(&before, HELPER, PROOF));
        assert_eq!(first.first, 2, "{}", first.report);
        let first = Texts::of(&first).answered(&format!("exact\t{spare}"));
        let list = Texts::of(&proposed(&before, &first)).with(
            0,
            &format!("\t?\t?\tR1,R2\tR1,R2\t{MARK} was: no path"),
            "\tU\tU\tR1,R2\tR1,R2\tits bound",
        );
        assert_eq!(Texts::of(&proposed(&before, &list)), list);
        let after = kernels(
            &[],
            &[
                OTHER_FEED,
                second("3009: mov rax, qword ptr [rdi + 0x18];3010: call rax;3012: ret"),
            ],
            &PLACES,
        );
        let proposal = proposed(&after, &list);
        for row in proposal.sites.lines().filter(|l| l.contains(RUN)) {
            assert!(
                row.contains("\tcall rax\t") && row.ends_with(&format!("\t?\t-\t-\t-\t{MARK} new")),
                "a rule went over: {row}"
            );
        }
        assert_eq!(proposal.first, 4, "{}", proposal.report);
    }

    #[test]
    fn another_name_alone_keeps_the_rules_and_another_body_with_it_does_not() {
        let name = ("_RNvNtCs3_11framekernel7syscall3run", RUN);
        let called = |number: &str| {
            let new = format!("_RNvM{number}Nt");
            (
                name.0.replace("_RNvNt", &new),
                name.1.replace("_RNvNt", &new),
            )
        };
        let ((old_symbol, old), (symbol, new)) = (called("s0_"), called("s2_"));
        let mut list = listed();
        list.0[1] = list.0[1].replace(RUN, &old);
        let before = kernels(&[(name.0, &old_symbol)], &[], &PLACES);
        assert_eq!(Texts::of(&proposed(&before, &list)), list);
        let names = [(name.0, symbol.as_str())];
        let same_body = proposed(&kernels(&names, &[], &PLACES), &list);
        let other_body = proposed(&kernels(&names, &[OTHER_FEED], &PLACES), &list);
        for which in ["release", "alpha"] {
            assert!(
                other_body
                    .report
                    .contains(&format!("{which}: {old}\n  is now {new}: ")),
                "{}",
                other_body.report
            );
            let call = format!("{which}\t{new}\t0\tcall rax\t");
            let (kept, asked) = (Texts::of(&same_body), Texts::of(&other_body));
            let (kept, asked) = (kept.row(1, &call), asked.row(1, &call));
            assert!(
                kept.contains(&format!("\texact\t{HELPER}\t"))
                    && kept.ends_with(&format!("\t{MARK} was: its one target")),
                "another name alone took the rule: {kept}"
            );
            assert!(
                asked.ends_with(&format!("\t?\t-\t-\t-\t{MARK} new")),
                "another name and another body kept the rule: {asked}"
            );
        }
        assert_eq!((same_body.first, other_body.first), (0, 2));
    }

    #[test]
    fn a_stop_goes_over_only_where_it_fits_one_alone() {
        // `helper` has two stops on one line, so with one text.
        let two = |first: Place, second: Place| {
            let lines = [("5005: ret", "5005: call 0x6000 <panic>;500a: ret")];
            kernels(&[], &lines, &[first, second, PLACES[1], PLACES[2]])
        };
        let before = two((0x5000, 10, 9), (0x5005, 10, 20));
        let list = Texts::of(&proposed(&before, &list_of(&before, HELPER, PROOF))).with(
            0,
            &format!("\t?\t?\tR1,R2\tR1,R2\t{MARK} new"),
            "\tU\tU\tR1,R2\tR1,R2\tanother bound",
        );
        assert_eq!(Texts::of(&proposed(&before, &list)), list);
        // One of them moved, and there is one place that it can be.
        let one = Texts::of(&proposed(&two((0x5000, 10, 9), (0x5005, 10, 24)), &list));
        let row = one.row(0, &format!("\t24\t{HELPER}\t1\t1\tU\tU\t"));
        assert!(
            row.ends_with(&format!("\t{MARK} was: another bound")),
            "{row}"
        );
        let one_place = kernels(&[], &[], &[(0x5000, 10, 24), PLACES[1], PLACES[2]]);
        for (after, list, places, totals) in [
            // Both moved: each place fits both, and nothing says which is which.
            (
                two((0x5000, 10, 13), (0x5005, 10, 24)),
                &list,
                &["(line 10 not read)\t13\t", "(line 10 not read)\t24\t"][..],
                "4 listed = 2 kept + 0 changed + 2 gone; 4 proposed",
            ),
            // Two were there, and one place is left: it can be either.
            (
                one_place,
                &list,
                &["(line 10 not read)\t24\t"][..],
                "4 listed = 2 kept + 0 changed + 2 gone; 3 proposed",
            ),
            // One was there, and there are two places: it can be in either.
            (
                two((0x5000, 10, 13), (0x5005, 10, 24)),
                &listed(),
                &["(line 10 not read)\t13\t", "(line 10 not read)\t24\t"][..],
                "3 listed = 2 kept + 0 changed + 1 gone; 4 proposed",
            ),
            // A stop whose line has another text is another stop, wherever it stands in its line.
            (
                two((0x5000, 11, 9), (0x5005, 11, 20)),
                &list,
                &["(line 11 not read)\t9\t", "(line 11 not read)\t20\t"][..],
                "4 listed = 2 kept + 0 changed + 2 gone; 4 proposed",
            ),
        ] {
            let proposal = proposed(&after, list);
            let texts = Texts::of(&proposal);
            assert!(
                !texts.0[0].contains(" bound"),
                "a reading went over: {}",
                texts.0[0]
            );
            for place in places {
                let row = texts.row(0, &format!("{place}{HELPER}\t1\t1\t?\t?\t"));
                assert!(row.ends_with(&format!("\t{MARK} new")), "{row}");
            }
            assert!(proposal.report.contains(totals), "{}", proposal.report);
        }
    }

    #[test]
    fn a_new_indirect_call_is_read_before_the_stops() {
        let lines = [("3009: ret", "3009: call rcx;300b: ret")];
        let kernels = kernels(&[], &lines, &PLACES);
        let list = listed();
        let proposal = proposed(&kernels, &list);
        // The new call of each kernel, and the one beside it, whose function has another body now.
        assert_eq!(proposal.first, 4, "{}", proposal.report);
        assert!(
            proposal
                .report
                .contains("4 indirect call(s) have no rule yet")
        );
        let mut half = Texts::of(&proposal);
        assert_eq!(half.0[0], list.0[0]);
        let row = half
            .row(1, &format!("release\t{RUN}\t1\tcall rcx\t"))
            .to_string();
        assert!(row.ends_with(&format!("\t?\t-\t-\t-\t{MARK} new")), "{row}");
        // The gate takes no such rule.
        assert!(
            refused(&kernels, &half.data())
                .iter()
                .any(|f| f.contains("no rule `?`")),
        );
        // Whoever reads them gives them their rules, and then the stops follow. The new one's target is the spare
        // function, which nothing reached before.
        let spare = "_RNvNt11framekernel4work5spare";
        let unread = format!("\t?\t-\t-\t-\t{MARK} new");
        half.0[1] = half.0[1]
            .lines()
            .map(|l| {
                let target = if l.contains("\tcall rcx\t") {
                    spare
                } else {
                    HELPER
                };
                l.replace(&unread, &format!("\texact\t{target}\t-\t-\tread")) + "\n"
            })
            .collect();
        let proposal = proposed(&kernels, &half);
        assert_eq!(proposal.first, 0);
        let row = Texts::of(&proposal).row(0, spare).to_string();
        assert!(
            row.ends_with(&format!("\t1\t1\t?\t?\tR1,R2\tR1,R2\t{MARK} was: no path")),
            "{row}"
        );
    }

    /// The tool leaves the marks out of what it judges its own proposal by. The gate's lines hold no reason, so a wrong
    /// fact in a marked row still has a line of its own there.
    #[test]
    fn a_wrong_fact_in_a_marked_row_is_not_left_out_with_the_mark() {
        let small = small();
        let said = |list: &Texts| -> Vec<String> {
            let mut out = refused(&small, &list.data());
            out.retain(|f| !f.contains("no root of kind"));
            out
        };
        let marked = listed()
            .with(0, "\ta bound", &format!("\t{MARK} was: a bound"))
            .with(0, "\tNP\tNP\t", "\t?\t?\t");
        assert_eq!(said(&marked), Vec::<String>::new());
        for (from, to, want) in [
            (
                format!("{HELPER}\t1\t1"),
                format!("{HELPER}\t2\t1"),
                "1 call(s), and the list holds 2",
            ),
            (
                "\tR1,R2\tR1,R2\t".to_string(),
                "\tR1\tR1,R2\t".to_string(),
                "reached by R1,R2, and the list says R1",
            ),
        ] {
            let got = said(&marked.clone().with(0, &from, &to));
            assert!(got.iter().any(|f| f.contains(want)), "{want}: {got:#?}");
        }
    }

    #[test]
    fn a_second_run_gives_the_same_files_and_takes_no_mark_away() {
        let places = [(0x5000, 10, 13), PLACES[1], PLACES[2]];
        let kernels = kernels(&[], &[], &places);
        let first = Texts::of(&proposed(&kernels, &listed()));
        let second = proposed(&kernels, &first);
        assert_eq!(Texts::of(&second), first);
        assert!(!second.changes);
        assert_eq!(first.0[0].matches(MARK).count(), 1);
        // Moved once more, the row still has the reason it had before the first mark.
        let places = [(0x5000, 10, 17), PLACES[1], PLACES[2]];
        let third = Texts::of(&proposed(&super::tests::kernels(&[], &[], &places), &first));
        assert!(
            third
                .row(0, HELPER)
                .ends_with(&format!("\t{MARK} was: a bound"))
        );
    }

    /// What lane B's readings change is a class and a reason, and nothing else goes through.
    #[test]
    fn a_class_and_a_reason_pass_and_a_changed_fact_beside_them_does_not() {
        let small = small();
        let said = |list: &Texts| -> Vec<String> {
            let mut out = table_failures(&list.data());
            out.extend(refused(&small, &list.data()));
            out.retain(|f| !f.contains("no root of kind"));
            out
        };
        let read = listed().with(
            0,
            "\tTC\tTC\tR6bsp\tR6bsp\ttest code",
            "\tU\tU\tR6bsp\tR6bsp\tanother bound",
        );
        assert_eq!(said(&read), Vec::<String>::new());
        assert_eq!(Texts::of(&proposed(&small, &read)), read);
        for (from, to) in [
            (format!("{PROOF}\t1\t1"), format!("{PROOF}\t1\t2")),
            (format!("9\t{PROOF}"), format!("8\t{PROOF}")),
            ("R6bsp\tR6bsp\tanother".into(), "R6bsp\tR3\tanother".into()),
        ] {
            assert!(!said(&read.clone().with(0, &from, &to)).is_empty(), "{to}");
        }
    }

    #[test]
    fn tables_out_of_their_form_are_not_worked_on() {
        let broken = listed().with(0, "\ta bound", "");
        let error = propose(&small(), &broken.data()).err().unwrap();
        assert!(error.contains("with 11 columns, and not 12"), "{error}");
    }

    #[test]
    fn a_name_without_the_compiler_s_numbers() {
        for (a, b, same) in [
            // Item 394's own case, and a closure's number with a back-reference that moved.
            (
                "_RNvXs9_Nt14intuence_frame4apicNtB5_8LateLineNtNt4core3fmt7Display3fmt",
                "_RNvXsd_Nt14intuence_frame4apicNtB5_8LateLineNtNt4core3fmt7Display3fmt",
                true,
            ),
            // The first of its kind has no number, and gets one when another comes before it.
            (
                "_RNvMNt11framekernel3vfsNtB2_3Vfs5mkdir",
                "_RNvMs_Nt11framekernel3vfsNtB4_3Vfs5mkdir",
                true,
            ),
            ("_RNCNvNt1a1f0B3_", "_RNCNvNt1a1fs_0B5_", true),
            ("_RNCNvNt1a1fs_0B3_", "_RNCNvNt1a1fs1_0B5_", true),
            // An identifier's own letters are no number, and its length counts.
            ("_RNvNt1a5ss1_x", "_RNvNt1a5ss2_x", false),
            ("_RNvNt1a2s_", "_RNvNt1a3s0_", false),
            // A constant argument is part of what a function is.
            ("_RINvNt1a1fKj2_E", "_RINvNt1a1fKj3_E", false),
            ("memcpy", "memcpy", true),
            ("s1_x", "s2_x", false),
        ] {
            assert_eq!(skeleton(a) == skeleton(b), same, "{a} and {b}");
        }
    }
}
