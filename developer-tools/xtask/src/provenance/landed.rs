//! The provenance gate's reading of open items' status (TASKS item 359): an open item's entry may
//! not say its work is not on `main` while that work is.
//!
//! **What it reads:** the items of `TASKS.md`'s "## Next, in order", as [`issues::read_backlog`]
//! reads them for the issues gate, each its numbered line and the lines under it; the Closed
//! table, every row of it; and the history the items' half has read ([`super::items`]).
//!
//! **A claim** ([`claims`]) is "not on `main`" or "not landed", in any case, perhaps with " yet",
//! ending its sentence (a full stop, a semicolon, `**` or the line's end after it), outside double
//! quotes. A quotation of the words is no claim, and neither are words that describe the state in
//! a longer sentence ("…its work is not on `main` while that work is", TASKS item 359's own title). **A
//! landing** ([`is_landing`]) is a bullet whose leading bold words hold "landed" and not "not":
//! "**Landed** on `main` …", "**The first piece landed** …", but not "**Still not landed:**".
//! An item's claim stands when it is the last claim in the item's lines, its numbered line
//! included, and no landing follows it ([`standing_claim`]). A title often carries a status
//! ("Numbered …; built …; not landed."), so it is read like any other line.
//!
//! **What fails:** an open item (one with no row in the Closed table, whose row is its landing)
//! whose claim stands, while a commit of `HEAD`'s history, not a merge, whose subject names the
//! item ([`super::items::named_in_subject`]) changes a path that is not a document by owner item
//! 430's list ([`crate::merge_rule::is_document`]).
//!
//! **What it does not see:**
//! - an entry with no status at all;
//! - the "## Task contracts" sections, whose build-time sentences are history;
//! - which piece of an item a commit is: a later piece "not on `main`" while an earlier piece's
//!   commits are there is refused, and the entry says it in other words;
//! - a commit whose subject names the item only in passing, which counts as its work;
//! - a claim that does not end its sentence.

use std::collections::BTreeSet;

use super::items::{Commit, named_in_subject};
use crate::issues;

/// The words of a claim, in lower case.
const CLAIMS: [&str; 2] = ["not on `main`", "not landed"];

/// Whether `line` claims that an item's work is not on `main`: one of [`CLAIMS`], in any case,
/// starting a word, perhaps followed by " yet", and ending its sentence: a full stop, a semicolon,
/// `**` or the end of the line after it. With an even number of double quotes before it on the
/// line, so a quotation is none.
pub(super) fn claims(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    CLAIMS.iter().any(|claim| {
        lower.match_indices(claim).any(|(at, _)| {
            let word = lower[..at]
                .chars()
                .next_back()
                .is_none_or(|c| !c.is_alphanumeric());
            let after = &lower[at + claim.len()..];
            let after = after.strip_prefix(" yet").unwrap_or(after);
            let ends = after.trim_end().is_empty()
                || after.starts_with('.')
                || after.starts_with(';')
                || after.starts_with("**");
            word && ends && lower[..at].matches('"').count().is_multiple_of(2)
        })
    })
}

/// Whether `line` is a landing: a bullet (`- **…**`) whose leading bold words hold the word
/// "landed" and not the word "not", in any case.
pub(super) fn is_landing(line: &str) -> bool {
    let Some(rest) = line.trim_start().strip_prefix("- **") else {
        return false;
    };
    let Some((bold, _)) = rest.split_once("**") else {
        return false;
    };
    let words: Vec<String> = bold
        .split(|c: char| !c.is_alphanumeric())
        .map(str::to_ascii_lowercase)
        .collect();
    words.iter().any(|word| word == "landed") && !words.iter().any(|word| word == "not")
}

/// The line of an item's standing claim: its last claim, its numbered line included, when no
/// landing follows it.
pub(super) fn standing_claim(block: &[issues::Line]) -> Option<&issues::Line> {
    let last = block.iter().rposition(|(_, line)| claims(line))?;
    if block[last + 1..].iter().any(|(_, line)| is_landing(line)) {
        return None;
    }
    block.get(last)
}

/// What is wrong, given `TASKS.md`'s text, the items with a Closed row, and the history; and how
/// many open items have a standing claim. Or why the item list cannot be read.
pub(super) fn judge(
    tasks: &str,
    closed: &BTreeSet<u32>,
    history: &[Commit],
) -> std::result::Result<(Vec<String>, usize), String> {
    let items = issues::read_backlog(tasks).map_err(|problems| {
        format!(
            "TASKS.md's items cannot be read (TASKS item 359): {}",
            problems.join("; ")
        )
    })?;
    let mut problems = Vec::new();
    let mut standing = 0;
    for (number, item) in &items {
        if closed.contains(number) {
            continue;
        }
        let Some((line, _)) = standing_claim(&item.block) else {
            continue;
        };
        standing += 1;
        let work: Vec<String> = history
            .iter()
            .filter(|commit| named_in_subject(&commit.subject).contains(number))
            .filter_map(|commit| {
                let path = commit
                    .paths
                    .iter()
                    .find(|path| !crate::merge_rule::is_document(path))?;
                Some(format!("{} ({path})", &commit.id[..commit.id.len().min(8)]))
            })
            .collect();
        if work.is_empty() {
            continue;
        }
        let more = work.len().saturating_sub(3);
        let shown = work.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
        let shown = if more > 0 {
            format!("{shown} and {more} more")
        } else {
            shown
        };
        problems.push(format!(
            "TASKS item {number}'s entry says its work is not on `main` (TASKS.md:{line}), and its work is on `main`: {shown}; add its Landed line, or say in other words which part is not there (TASKS item 359)"
        ));
    }
    Ok((problems, standing))
}

/// The gate's line for open items' status.
pub(super) fn line(standing: usize) -> String {
    let (items, say) = if standing == 1 {
        ("open item's entry says", "its")
    } else {
        ("open items' entries say", "their")
    };
    format!(
        "xtask: provenance gate: {standing} {items} {say} work is not on `main`, and none of it is there (TASKS item 359)"
    )
}

#[cfg(test)]
mod tests;
