//! TASKS item 353's tests of the provenance gate's second half.

use std::fs;
use std::path::{Path, PathBuf};

use super::*;
use crate::{repo_root, target_dir};

fn krate(name: &str, directory: &str) -> Crate {
    Crate {
        name: name.to_string(),
        directory: directory.to_string(),
        dependencies: BTreeSet::new(),
        licence: "MIT OR Apache-2.0".to_string(),
    }
}

fn rows(rows: &[(&str, &str)]) -> RowsByCrate {
    rows.iter()
        .enumerate()
        .map(|(i, (name, text))| (name.to_string(), (100 + i, text.to_string())))
        .collect()
}

fn commit(id: &str, subject: &str, paths: &[&str]) -> Commit {
    Commit {
        id: id.to_string(),
        subject: subject.to_string(),
        paths: paths.iter().map(|p| p.to_string()).collect(),
    }
}

fn set(items: &[u32]) -> BTreeSet<u32> {
    items.iter().copied().collect()
}

/// The crates of the tests: one nested in another, and one under a renamed directory.
fn crates() -> Vec<Crate> {
    vec![
        krate("alpha-qa", "developer-tools/alpha-qa"),
        krate("framekernel", "framekernel"),
        krate("intuence-frame", "framekernel/frame"),
        krate("vnbf-pack", "developer-tools/vnbf-pack"),
        krate("xtask", "developer-tools/xtask"),
    ]
}

#[test]
fn a_subject_names_items_as_the_history_writes_them() {
    let cases: &[(&str, &[u32])] = &[
        ("TASKS 263 round 15: the delta review", &[263]),
        ("TASKS 22, F22-1: the table pool's count", &[22]),
        ("TASKS 245, a repair: the sealed images", &[245]),
        (
            "TASKS 58, decision item 308: the fair-share allowance",
            &[58],
        ),
        (
            "TASKS items 255 to 257: the alpha plan's tasks",
            &[255, 256, 257],
        ),
        ("TASKS 288, 269 and 282: the pages' words", &[269, 282, 288]),
        ("TASKS 253, and the order of 241 and 244", &[253]),
        (
            "alpha-qa: a start's moment is read by the clock (TASKS item 352)",
            &[352],
        ),
        (
            "TASKS item 96 (the cause of TASKS item 129's stop): a floor",
            &[96, 129],
        ),
        ("TASKS 22a: the result names the merge", &[]),
        ("TASKS 282 with 288: a check not checked", &[282]),
        ("TASKS items 182, 189, and 190: rules", &[182, 189, 190]),
        ("XTASKS 5: not a reference", &[]),
        ("Records: nothing named", &[]),
        (
            "TASKS 1 to 99999: too wide a range gives its ends",
            &[1, 99999],
        ),
    ];
    for (subject, items) in cases {
        assert_eq!(named_in_subject(subject), set(items), "{subject}");
    }
}

#[test]
fn a_row_cites_an_item_only_by_tasks_item() {
    let cases: &[(&str, &[u32])] = &[
        ("Entries: \"TASKS item 340: the tester's record\"", &[340]),
        (
            "TASKS items 244 and 245, part 2: sealed images",
            &[244, 245],
        ),
        (
            "\"TASKS items 182, 189 and 190: the parser's rules\"",
            &[182, 189, 190],
        ),
        ("TASKS items 255 to 257", &[255, 256, 257]),
        ("TASKS item 22, F22-1", &[22]),
        // A decision item, an owner item and the bare forms cite nothing.
        ("decision items 300 and 310 to 312", &[]),
        ("as items 300 and 310 to 312 allowed", &[]),
        ("owner item 340", &[]),
        ("TASKS 300 without the word", &[]),
        ("the item 340's entry", &[]),
        ("TASKS item 34a", &[]),
    ];
    for (text, items) in cases {
        assert_eq!(cited(text), set(items), "{text}");
    }
}

#[test]
fn a_bare_reference_is_found_and_a_qualified_one_is_not() {
    let bare: &[(&str, &str)] = &[
        ("(TASKS item 143, step 4, and item 168)", "and item 168"),
        ("taken from item 264's entry", "from item 264"),
        ("as items 300 and 310 to 312 allowed", "as items 300"),
        ("Item 216's code", "Item 216"),
        ("the coordinating session's §13 item 6", "§13 item 6"),
        ("decision sheet items 278 and 279", "sheet items 278"),
        ("(item 5)", "(item 5"),
    ];
    for (text, shown) in bare {
        assert_eq!(bare_references(text), vec![shown.to_string()], "{text}");
    }
    let qualified = [
        "TASKS item 143",
        "TASKS items 244 and 245",
        "decision items 300 and 310 to 312",
        "Decision item 122",
        "owner item 359",
        "Owner item 359; the coordinating session's rulings",
        "VNBF §13 item 6",
        "`docs/spec/VNBF.md` §13 items 4 and 6",
        "the items of the table, and an itemised list",
        "item numbers in general",
    ];
    for text in qualified {
        assert_eq!(bare_references(text), Vec::<String>::new(), "{text}");
    }
}

const CLOSED: &str = "# Tasks\n\n## Closed items\n\nOne row each.\n\n| Item | Closed | Where |\n|---|---|---|\n| 1 | completed | PR 39 |\n| 340 | completed | PR 414, merge `eb57c92d` |\n| 77 | withdrawn with owner item 9 | - |\n\n## Task contracts\n\n| 999 | completed | not this table |\n";

#[test]
fn the_closed_table_is_read_and_its_faults_refused() {
    assert_eq!(closed_items(CLOSED), Ok(set(&[1, 340])));
    let refused = |text: &str, says: &str| {
        let error = closed_items(text).expect_err(text);
        assert!(error.contains(says), "{error}");
    };
    refused(
        &CLOSED.replace("## Closed items", "## Closed"),
        "has no section",
    );
    refused(
        &format!(
            "{CLOSED}\n## Closed items\n\n| Item | Closed | Where |\n|---|---|---|\n| 2 | completed | x |\n"
        ),
        "2 times",
    );
    refused(
        &CLOSED.replace("| Item | Closed | Where |", "| Item | State | Where |"),
        "header",
    );
    refused(&CLOSED.replace("| 340 |", "| 34O |"), "not a number");
    refused(
        &CLOSED.replace("| 340 | completed |", "| 340 |"),
        "another shape",
    );
    refused(
        "## Closed items\n\n| Item | Closed | Where |\n|---|---|---|\n\n## Next\n",
        "has no row",
    );
    refused(
        "## Closed items\n\nNo table.\n\n## Next\n",
        "holds no table",
    );
}

#[test]
fn the_renames_heading_names_exactly_the_items_it_answers_for() {
    assert_eq!(cited(RENAMES_HEADING), RENAMED.into_iter().collect());
    assert!(RENAMES_HEADING.starts_with("## "));
    assert_eq!(renames_headings(&format!("a\n{RENAMES_HEADING}\nb\n")), 1);
    assert_eq!(
        renames_headings(&format!("```\n{RENAMES_HEADING}\n```\n")),
        0
    );
    assert_eq!(
        renames_headings(&format!("{}\n", RENAMES_HEADING.replace("note", "notes"))),
        0
    );
}

/// TASKS item 340's case: alpha-qa's commits name the item in a parenthesis, and its row does not
/// cite it. Exactly one line, which names the crate, the item and the commits.
#[test]
fn item_340_s_case_gives_exactly_one_line() {
    let history = [
        commit(
            "11bc5001aaaa",
            "alpha-qa: the tester's record (TASKS item 340)",
            &["developer-tools/alpha-qa/src/main.rs"],
        ),
        commit(
            "102eafa9bbbb",
            "alpha-qa: its tests (TASKS item 340)",
            &["developer-tools/alpha-qa/tests/run.rs"],
        ),
    ];
    let closed = set(&[340]);
    let without = rows(&[("alpha-qa", "Entries: \"TASKS item 302: QA's driver\"")]);
    let (problems, summary) = judge(
        "",
        &without,
        &crates(),
        &closed,
        &history,
        &[],
        &BTreeMap::new(),
    );
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].starts_with("`alpha-qa` (`developer-tools/alpha-qa`): TASKS item 340 changed it (11bc5001, 102eafa9), and its row cites no TASKS item 340"),
        "{problems:?}"
    );
    assert_eq!((summary.items, summary.commits), (1, 2));
    let with = rows(&[(
        "alpha-qa",
        "Entries: \"TASKS item 340: the tester's record\"",
    )]);
    assert_eq!(
        judge(
            "",
            &with,
            &crates(),
            &closed,
            &history,
            &[],
            &BTreeMap::new()
        )
        .0,
        Vec::<String>::new()
    );
    // The not-recorded form cites the item like any other entry.
    let not_recorded = rows(&[(
        "alpha-qa",
        "TASKS item 340: a two-line change in `src/main.rs` in 11bc5001, not described in any record",
    )]);
    assert_eq!(
        judge(
            "",
            &not_recorded,
            &crates(),
            &closed,
            &history,
            &[],
            &BTreeMap::new()
        )
        .0,
        Vec::<String>::new()
    );
}

/// TASKS item 360 (C2 on fixtures): an entry file of the crate's folder whose first line names the
/// item as its own answers it as the row would; an entry of another crate's folder does not, nor
/// one whose own item is another.
#[test]
fn an_entry_file_cites_an_item_for_its_crate() {
    let history = [commit(
        "11bc5001aaaa",
        "alpha-qa: the tester's record (TASKS item 340)",
        &["developer-tools/alpha-qa/src/main.rs"],
    )];
    let closed = set(&[340]);
    let row = rows(&[("alpha-qa", "Entries: \"TASKS item 302: QA's driver\"")]);
    let own = |krate: &str, items: &[u32]| BTreeMap::from([(krate.to_string(), set(items))]);
    assert_eq!(
        judge(
            "",
            &row,
            &crates(),
            &closed,
            &history,
            &[],
            &own("alpha-qa", &[340])
        )
        .0,
        Vec::<String>::new()
    );
    for entries in [own("xtask", &[340]), own("alpha-qa", &[341])] {
        let (problems, _) = judge("", &row, &crates(), &closed, &history, &[], &entries);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].contains(
                "its row cites no TASKS item 340, nor does an entry file of its folder name it as its own in its first line"
            ),
            "{problems:?}"
        );
    }
}

/// TASKS item 360, C7 on fixtures (the Founder session's ruling of 2026-12-14, under owner item
/// 440): an entry answers only for the items its first line names before the colon. A closed item
/// named in another entry's title after the colon, in its fields or in its narrative is refused;
/// its own entry answers it, alone or with another item.
#[test]
fn an_entry_answers_only_for_its_first_line_s_items() {
    let history = [commit(
        "11bc5001aaaa",
        "xtask: the retry (TASKS item 361)",
        &["developer-tools/xtask/src/issues.rs"],
    )];
    let closed = set(&[361]);
    let row = rows(&[("xtask", "Entries: \"TASKS item 302: something\"")]);
    let entry = |path: &str, first: &str, narrative: &str| {
        let mut text = format!("{first}\n\n");
        for field in super::super::entries::entry_fields() {
            text.push_str(&format!(
                "- **{field}:** as TASKS item 361's retry left it\n"
            ));
        }
        text.push_str(&format!("\n## Narrative\n\n{narrative}\n"));
        (format!("docs/engineering/provenance/xtask/{path}"), text)
    };
    let judged = |files: &[(String, String)]| {
        let (entries, problems) = super::super::entries::check(files, &BTreeSet::from(["xtask"]));
        assert_eq!(problems, Vec::<String>::new());
        let own = super::super::entries::own(&entries);
        judge("", &row, &crates(), &closed, &history, &[], &own).0
    };
    for other in [
        entry(
            "362-next.md",
            "# TASKS item 362: it builds on TASKS item 361",
            "Its own work.",
        ),
        entry(
            "362-next.md",
            "# TASKS item 362: the next step",
            "It builds on TASKS item 361's retry.",
        ),
    ] {
        let problems = judged(&[other]);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].contains("TASKS item 361 changed it"),
            "{problems:?}"
        );
    }
    assert_eq!(
        judged(&[entry(
            "361-retry.md",
            "# TASKS item 361: the retry",
            "Its own work."
        )]),
        Vec::<String>::new()
    );
    assert_eq!(
        judged(&[entry(
            "362-next.md",
            "# TASKS items 361 and 362: the retry and the next step",
            "Both.",
        )]),
        Vec::<String>::new()
    );
}

/// TASKS item 360, C8 on fixtures (the Founder session's ruling of 2026-12-14, under owner item
/// 440): an entry's first line takes no range. "TASKS items 300 to 400" is refused for its form and
/// answers for nothing, so a closed item inside it with no other citation is refused; its own
/// entry answers it.
#[test]
fn an_entry_s_range_answers_for_nothing() {
    let history = [commit(
        "11bc5001aaaa",
        "xtask: a change (TASKS item 350)",
        &["developer-tools/xtask/src/issues.rs"],
    )];
    let closed = set(&[350]);
    let row = rows(&[("xtask", "Entries: \"TASKS item 302: something\"")]);
    let entry = |path: &str, first: &str| {
        let mut text = format!("{first}\n\n");
        for field in super::super::entries::entry_fields() {
            text.push_str(&format!("- **{field}:** none\n"));
        }
        text.push_str("\n## Narrative\n\nIts work.\n");
        (format!("docs/engineering/provenance/xtask/{path}"), text)
    };
    let crates_with_rows = BTreeSet::from(["xtask"]);
    let ranged = [entry("350-range.md", "# TASKS items 300 to 400: a range")];
    let (entries, problems) = super::super::entries::check(&ranged, &crates_with_rows);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].contains("each written out with no range"),
        "{problems:?}"
    );
    assert_eq!(entries[0].items, BTreeSet::new());
    let own = super::super::entries::own(&entries);
    let (problems, _) = judge("", &row, &crates(), &closed, &history, &[], &own);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].contains("TASKS item 350 changed it"),
        "{problems:?}"
    );
    let its_own = [entry("350-change.md", "# TASKS item 350: the change")];
    let (entries, problems) = super::super::entries::check(&its_own, &crates_with_rows);
    assert_eq!(problems, Vec::<String>::new());
    let own = super::super::entries::own(&entries);
    assert_eq!(
        judge("", &row, &crates(), &closed, &history, &[], &own).0,
        Vec::<String>::new()
    );
}

#[test]
fn decision_items_never_cite_a_tasks_item() {
    let history = [commit(
        "aaaaaaaa",
        "TASKS 300: the marker",
        &["developer-tools/xtask/src/issues.rs"],
    )];
    let row = rows(&[(
        "xtask",
        "decision items 300 and 310 to 312; TASKS item 310: something",
    )]);
    let (problems, _) = judge(
        "",
        &row,
        &crates(),
        &set(&[300]),
        &history,
        &[],
        &BTreeMap::new(),
    );
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].contains("TASKS item 300 changed it"),
        "{problems:?}"
    );
}

#[test]
fn a_path_goes_to_the_deepest_crate_and_a_renamed_directory_to_today_s() {
    let all = crates();
    // A made-up earlier directory; the real ones are read from the rename commit.
    let renamed = [(
        "tools/earlier-pack".to_string(),
        "developer-tools/vnbf-pack".to_string(),
    )];
    let name = |path: &str| crate_of(path, &all, &renamed).map(|k| k.name.as_str());
    assert_eq!(name("framekernel/frame/src/lib.rs"), Some("intuence-frame"));
    assert_eq!(name("framekernel/src/kernel.rs"), Some("framekernel"));
    assert_eq!(name("framekernelx/src/a.rs"), None);
    assert_eq!(name("docs/engineering/TASKS.md"), None);
    assert_eq!(name("tools/earlier-pack/src/main.rs"), Some("vnbf-pack"));
    assert_eq!(name("tools/earlier-packer/src/main.rs"), None);
    assert_eq!(crate_of("tools/earlier-pack/src/main.rs", &all, &[]), None);
    // In a judged history: the kernel's row is not asked for a change of the frame's.
    let history = [commit(
        "cccccccc",
        "TASKS 40: the frame",
        &["framekernel/frame/src/lib.rs", "docs/x.md"],
    )];
    let (problems, _) = judge(
        "",
        &rows(&[
            ("framekernel", "none"),
            ("intuence-frame", "TASKS item 40: the frame"),
        ]),
        &all,
        &set(&[40]),
        &history,
        &renamed,
        &BTreeMap::new(),
    );
    assert_eq!(problems, Vec::<String>::new());
    let history = [commit(
        "dddddddd",
        "TASKS 32: the packer",
        &["tools/earlier-pack/src/main.rs"],
    )];
    let (problems, _) = judge(
        "",
        &rows(&[("vnbf-pack", "none")]),
        &all,
        &set(&[32]),
        &history,
        &renamed,
        &BTreeMap::new(),
    );
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].starts_with("`vnbf-pack`"), "{problems:?}");
    let (problems, _) = judge(
        "",
        &rows(&[("vnbf-pack", "none")]),
        &all,
        &set(&[32]),
        &history,
        &[],
        &BTreeMap::new(),
    );
    assert_eq!(
        problems,
        Vec::<String>::new(),
        "without the table the earlier path is no crate's"
    );
}

#[test]
fn the_renames_heading_answers_once_but_not_in_xtask_s_row() {
    let history = [commit(
        "eeeeeeee",
        "TASKS 263: the rename",
        &[
            "framekernel/src/a.rs",
            "developer-tools/xtask/src/product_name.rs",
        ],
    )];
    let both = rows(&[("framekernel", "none"), ("xtask", "none")]);
    let once = format!("intro\n\n{RENAMES_HEADING}\n\nThe note.\n");
    let (problems, summary) = judge(
        &once,
        &both,
        &crates(),
        &set(&[263]),
        &history,
        &[],
        &BTreeMap::new(),
    );
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].starts_with("`xtask`"), "{problems:?}");
    assert!(summary.renames_note);
    let cited_in_xtask = rows(&[
        ("framekernel", "none"),
        ("xtask", "TASKS items 215 and 263: the product-name tool"),
    ]);
    assert_eq!(
        judge(
            &once,
            &cited_in_xtask,
            &crates(),
            &set(&[263]),
            &history,
            &[],
            &BTreeMap::new()
        )
        .0,
        Vec::<String>::new()
    );
    // Without the heading, or with it changed by one character, nothing is answered.
    let (problems, summary) = judge(
        "intro\n",
        &both,
        &crates(),
        &set(&[263]),
        &history,
        &[],
        &BTreeMap::new(),
    );
    assert_eq!(problems.len(), 2, "{problems:?}");
    assert!(!summary.renames_note);
    let changed = once.replace("every crate's row", "every crates' row");
    assert_eq!(
        judge(
            &changed,
            &both,
            &crates(),
            &set(&[263]),
            &history,
            &[],
            &BTreeMap::new()
        )
        .0
        .len(),
        2
    );
    // Twice is refused.
    let twice = format!("{once}{RENAMES_HEADING}\n");
    let (problems, summary) = judge(
        &twice,
        &cited_in_xtask,
        &crates(),
        &set(&[263]),
        &history,
        &[],
        &BTreeMap::new(),
    );
    assert!(!summary.renames_note);
    assert!(
        problems.iter().any(|p| p.contains("stands 2 times")),
        "{problems:?}"
    );
}

#[test]
fn an_item_without_a_closed_row_waits_and_is_counted() {
    let history = [
        commit(
            "ffffffff",
            "TASKS 352: a clock",
            &["developer-tools/alpha-qa/src/clock.rs"],
        ),
        commit(
            "abababab",
            "TASKS 77: withdrawn",
            &["developer-tools/alpha-qa/src/x.rs"],
        ),
    ];
    let (problems, summary) = judge(
        "",
        &rows(&[("alpha-qa", "none")]),
        &crates(),
        &closed_items(CLOSED).unwrap(),
        &history,
        &[],
        &BTreeMap::new(),
    );
    assert_eq!(problems, Vec::<String>::new());
    assert_eq!(
        (summary.waiting, summary.waiting_items.clone()),
        (2, set(&[77, 352]))
    );
    assert!(line(Some(&summary)).contains(
        "2 item-and-row pairs wait for their items' Closed rows (TASKS items 77 and 352)"
    ));
}

/// The gate's line says what each figure counts: distinct commits that change a crate, those
/// naming an item and those naming none, then closed items, then item-and-row pairs.
#[test]
fn the_gate_s_line_says_what_it_counts() {
    let summary = Summary {
        items: 2,
        commits: 3,
        unnamed: 4,
        waiting: 1,
        waiting_items: set(&[9]),
        renames_note: true,
    };
    assert_eq!(
        line(Some(&summary)),
        "xtask: provenance gate: of the commits that change a crate (each commit counted once, not a merge, the renamed directories' earlier paths under today's names), 3 name an item and 4 name none, so were not judged; the 2 closed items they name are cited in the rows or entry files of the crates they changed; 1 item-and-row pair waits for its item's Closed row (TASKS item 9); the renames' note answers for TASKS items 215 and 263"
    );
}

/// TASKS item 356: the waiting pairs in the singular and the plural. One pair of one item; two
/// pairs of one item; and pairs of two and of three items, listed as the records list them.
#[test]
fn the_waiting_pairs_are_counted_in_words_that_agree() {
    let waiting = |pairs: usize, items: &[u32]| {
        let summary = Summary {
            waiting: pairs,
            waiting_items: set(items),
            ..Summary::default()
        };
        let line = line(Some(&summary));
        let from = line.find("; ").unwrap() + 2;
        let rest = &line[from..];
        let from = rest.find("; ").unwrap() + 2;
        let rest = &rest[from..];
        rest[..rest.find("; ").unwrap()].to_string()
    };
    assert_eq!(
        waiting(1, &[358]),
        "1 item-and-row pair waits for its item's Closed row (TASKS item 358)"
    );
    assert_eq!(
        waiting(2, &[6]),
        "2 item-and-row pairs wait for their item's Closed row (TASKS item 6)"
    );
    assert_eq!(
        waiting(2, &[6, 349]),
        "2 item-and-row pairs wait for their items' Closed rows (TASKS items 6 and 349)"
    );
    assert_eq!(
        waiting(4, &[6, 349, 353]),
        "4 item-and-row pairs wait for their items' Closed rows (TASKS items 6, 349 and 353)"
    );
}

#[test]
fn a_commit_that_names_no_item_is_counted_and_not_judged() {
    let history = [
        commit(
            "12121212",
            "alpha-qa: a fix",
            &["developer-tools/alpha-qa/src/a.rs"],
        ),
        commit(
            "34343434",
            "Records: TASKS 340 closed",
            &["docs/engineering/TASKS.md"],
        ),
    ];
    let (problems, summary) = judge(
        "",
        &rows(&[("alpha-qa", "none")]),
        &crates(),
        &set(&[340]),
        &history,
        &[],
        &BTreeMap::new(),
    );
    assert_eq!(problems, Vec::<String>::new());
    assert_eq!((summary.unnamed, summary.commits), (1, 0));
}

#[test]
fn a_bare_reference_in_a_row_is_a_problem() {
    let (problems, _) = judge(
        "",
        &rows(&[("xtask", "TASKS item 177: item 143's harnesses")]),
        &crates(),
        &set(&[]),
        &[],
        &[],
        &BTreeMap::new(),
    );
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].contains("`xtask`'s row has the bare reference \"177: item 143\""),
        "{problems:?}"
    );
}

// ---------------------------------------------------------------- real repositories

/// A new directory for one test, under the target directory.
fn scratch(name: &str) -> PathBuf {
    let dir = target_dir()
        .join("xtask")
        .join("provenance-items-tests")
        .join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("a scratch directory");
    dir
}

fn run_git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args([
            "-c",
            "user.name=xtask test",
            "-c",
            "user.email=xtask@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(args)
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn write(dir: &Path, path: &str, text: &str) {
    let path = dir.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A repository with TASKS item 340's case, a commit that names nothing, and a merge whose own
/// subject names an item.
fn repository(name: &str) -> PathBuf {
    let dir = scratch(name);
    run_git(&dir, &["init", "--quiet"]);
    write(&dir, "README.md", "# A repository\n");
    run_git(&dir, &["add", "-A"]);
    run_git(&dir, &["commit", "--quiet", "-m", "first"]);
    write(
        &dir,
        "developer-tools/alpha-qa/src/main.rs",
        "fn main() {}\n",
    );
    run_git(&dir, &["add", "-A"]);
    run_git(
        &dir,
        &[
            "commit",
            "--quiet",
            "-m",
            "alpha-qa: the tester's record (TASKS item 340)",
        ],
    );
    run_git(&dir, &["checkout", "--quiet", "-b", "side"]);
    write(&dir, "framekernel/src/a.rs", "// a\n");
    run_git(&dir, &["add", "-A"]);
    run_git(
        &dir,
        &[
            "commit",
            "--quiet",
            "-m",
            "kernel: a change that names nothing",
        ],
    );
    run_git(&dir, &["checkout", "--quiet", "main"]);
    write(&dir, "docs/notes.md", "notes\n");
    run_git(&dir, &["add", "-A"]);
    run_git(&dir, &["commit", "--quiet", "-m", "docs: notes"]);
    run_git(
        &dir,
        &[
            "merge",
            "--quiet",
            "--no-ff",
            "-m",
            "TASKS 999: a merge that names an item",
            "side",
        ],
    );
    dir
}

#[test]
fn a_real_history_is_read_without_its_merges() {
    let dir = repository("history");
    let History::Git(history) = read_history(&dir, false).expect("a whole history") else {
        panic!("a checkout read as a plain copy");
    };
    let subjects: Vec<&str> = history.iter().map(|c| c.subject.as_str()).collect();
    assert_eq!(
        subjects,
        [
            "docs: notes",
            "kernel: a change that names nothing",
            "alpha-qa: the tester's record (TASKS item 340)",
            "first"
        ]
    );
    assert_eq!(history[2].paths, ["developer-tools/alpha-qa/src/main.rs"]);
    let (problems, summary) = judge(
        "",
        &rows(&[("alpha-qa", "none"), ("framekernel", "none")]),
        &crates(),
        &set(&[340, 999]),
        &history,
        &[],
        &BTreeMap::new(),
    );
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].contains("TASKS item 340 changed it"),
        "{problems:?}"
    );
    assert_eq!((summary.unnamed, summary.commits, summary.items), (1, 1, 1));
}

#[test]
fn a_plain_copy_is_not_judged_and_ci_refuses_it() {
    let dir = scratch("plain");
    write(&dir, "README.md", "# A copy\n");
    assert!(matches!(read_history(&dir, false), Ok(History::Plain)));
    assert!(line(None).contains("not a git checkout"));
    let refused = read_history(&dir, true).expect_err("refused on CI");
    assert!(
        refused.contains("on CI a checkout must have one"),
        "{refused}"
    );
}

#[test]
fn a_broken_git_entry_is_refused() {
    let empty = scratch("empty-git");
    fs::create_dir(empty.join(".git")).unwrap();
    let refused = read_history(&empty, false).expect_err("an empty .git");
    assert!(!refused.is_empty());
    let nowhere = scratch("git-file-nowhere");
    fs::write(
        nowhere.join(".git"),
        "gitdir: /nonexistent/provenance-items-test\n",
    )
    .unwrap();
    let refused = read_history(&nowhere, false).expect_err("a .git pointing nowhere");
    assert!(
        refused.contains("failed") || refused.contains("not this tree's"),
        "{refused}"
    );
}

#[test]
fn a_shallow_clone_is_refused() {
    let dir = repository("shallow-source");
    let shallow = scratch("shallow-clone");
    let path = |p: &Path| p.to_str().expect("a scratch path in UTF-8").to_string();
    run_git(
        &dir,
        &[
            "clone",
            "--quiet",
            "--no-local",
            "--depth",
            "1",
            &path(&dir),
            &path(&shallow),
        ],
    );
    let refused = read_history(&shallow, false).expect_err("a shallow clone");
    assert!(refused.contains("a shallow clone"), "{refused}");
}

/// The directories the gate reads from the rename commit are the nine crates' that TASKS item
/// 263's run renamed, by their names today, each from a directory that is no crate's today.
#[test]
fn the_renamed_directories_are_the_nine_the_rename_commit_moved() {
    let root = repo_root();
    if root.join(".git").symlink_metadata().is_err()
        && std::env::var("GITHUB_ACTIONS").as_deref() != Ok("true")
    {
        return; // a plain copy has no history to read them from
    }
    let crates = super::super::crates().expect("the crates");
    let renamed = renamed_directories(&root, &crates).expect("the rename commit");
    let today: BTreeSet<&str> = renamed.iter().map(|(_, today)| today.as_str()).collect();
    assert_eq!(today, RENAMED_TODAY.into_iter().collect::<BTreeSet<_>>());
    for (earlier, today) in &renamed {
        assert_ne!(earlier, today);
        assert!(
            crates.iter().all(|krate| krate.directory != *earlier),
            "{earlier} is a crate's directory today"
        );
    }
}

/// The Founder's condition on reading the renames at run time: no rename commit in the history,
/// or renames that are not the nine crates', is refused, never passed or skipped.
#[test]
fn the_renamed_directories_fail_closed() {
    let dir = repository("no-rename-commit");
    let refused = renamed_directories(&dir, &crates()).expect_err("a history without the commit");
    assert!(refused.contains("is not in this history"), "{refused}");
    // Planted renames, with made-up earlier directories.
    let nine: Vec<Crate> = RENAMED_TODAY
        .iter()
        .enumerate()
        .map(|(i, directory)| krate(&format!("crate-{i}"), directory))
        .collect();
    let all: String = RENAMED_TODAY
        .iter()
        .enumerate()
        .map(|(i, today)| format!("R100\tearlier/{i}/src/lib.rs\t{today}/src/lib.rs\n"))
        .collect();
    let found = directories_from(&all, &nine).expect("the nine");
    assert_eq!(found.len(), 9);
    assert!(
        found
            .iter()
            .all(|(earlier, _)| earlier.starts_with("earlier/")),
        "{found:?}"
    );
    // One directory missing from the renames.
    let missing: String = all
        .lines()
        .skip(1)
        .map(|line| format!("{line}\n"))
        .collect();
    assert!(directories_from(&missing, &nine).is_err());
    // One more crate's directory among them.
    let mut more = nine.clone();
    more.push(krate("framekernel", "framekernel"));
    let extra = format!("{all}R100\tearlier/x/src/a.rs\tframekernel/src/a.rs\n");
    assert!(directories_from(&extra, &more).is_err());
    // One of the nine no crate's today.
    assert!(directories_from(&all, &nine[1..]).is_err());
}
