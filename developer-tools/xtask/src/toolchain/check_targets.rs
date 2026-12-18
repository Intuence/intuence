//! TASKS item 372: `developer-tools/toolchain/verify.sh --install` adds, beside the targets
//! `rust-toolchain.toml` pins, the host triples whose signer code `cargo xtask check` reads in its
//! signer overflow check (TASKS item 339), so that `check` runs on a newly installed toolchain.
//! The script names them in `CHECK_TARGETS`; the check reads the triples of its own list. This
//! test holds the two to one set, so that neither changes without the other.
//!
//! The test reads no shell. `CHECK_TARGETS` must be assigned once, on a line of its own that is
//! exactly `CHECK_TARGETS="<triple> <triple>..."`. Outside comment lines, every other place that
//! names it must be an expansion that leaves it unchanged (`$CHECK_TARGETS`, `${CHECK_TARGETS}`,
//! `${CHECK_TARGETS:-...}`); anything else could change the list the script acts on, so it is
//! refused as a second assignment, a trailing comment that names it included.

use std::collections::BTreeSet;
use std::fs;

use crate::{Result, repo_root};

/// The script, from the repository's root.
const SCRIPT: &str = "developer-tools/toolchain/verify.sh";

/// The variable that names the targets.
const NAME: &str = "CHECK_TARGETS";

/// Whether `c` can be part of a shell variable's name.
fn in_name(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Whether `line` names [`NAME`] other than in an expansion that leaves it unchanged: a place
/// the script could change it.
fn changes(line: &str) -> bool {
    line.match_indices(NAME).any(|(at, _)| {
        let before = &line[..at];
        let after = &line[at + NAME.len()..];
        if before.chars().next_back().is_some_and(in_name)
            || after.chars().next().is_some_and(in_name)
        {
            return false; // part of a longer name
        }
        let braced = ["${", "${#", "${!"].iter().any(|p| before.ends_with(p));
        let expansion = braced || before.ends_with('$');
        !expansion || (braced && (after.starts_with('=') || after.starts_with(":=")))
    })
}

/// `CHECK_TARGETS`'s line number and its triples, from its one assignment.
fn check_targets(script: &str) -> Result<(usize, Vec<&str>)> {
    let lines: Vec<(usize, &str)> = script
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim_start().starts_with('#') && changes(line))
        .map(|(i, line)| (i + 1, line))
        .collect();
    let [(number, line)] = lines.as_slice() else {
        let numbers: Vec<String> = lines.iter().map(|(n, _)| n.to_string()).collect();
        return Err(format!(
            "{SCRIPT} assigns or changes {NAME} on {} lines ({}); it must assign it once",
            lines.len(),
            numbers.join(", ")
        ));
    };
    let list = line
        .strip_prefix(NAME)
        .and_then(|rest| rest.strip_prefix("=\""))
        .and_then(|rest| rest.strip_suffix('"'))
        .ok_or_else(|| {
            format!("{SCRIPT}:{number}: `{line}` is not `{NAME}=\"<triple> <triple>...\"` alone")
        })?;
    let triples: Vec<&str> = list.split(' ').collect();
    let mut seen = BTreeSet::new();
    for triple in &triples {
        let plain = triple
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "_.-".contains(c));
        if !plain || !triple.contains('-') {
            return Err(format!(
                "{SCRIPT}:{number}: {NAME} holds `{triple}`, which is not a target triple \
                 (words are single-spaced, in lower case, digits, `_`, `.` and `-`)"
            ));
        }
        if !seen.insert(*triple) {
            return Err(format!("{SCRIPT}:{number}: {NAME} names {triple} twice"));
        }
    }
    Ok((*number, triples))
}

/// Whether the script's `CHECK_TARGETS` is, as a set, the triples the signer overflow check reads.
fn tie(script: &str, read: &[&str]) -> Result {
    let (number, listed) = check_targets(script)?;
    let listed: BTreeSet<&str> = listed.into_iter().collect();
    let read: BTreeSet<&str> = read.iter().copied().collect();
    let beyond: Vec<&str> = listed.difference(&read).copied().collect();
    let lacking: Vec<&str> = read.difference(&listed).copied().collect();
    let mut wrong = Vec::new();
    if !beyond.is_empty() {
        wrong.push(format!("names {} beyond them", beyond.join(", ")));
    }
    if !lacking.is_empty() {
        wrong.push(format!("lacks {}", lacking.join(", ")));
    }
    if wrong.is_empty() {
        return Ok(());
    }
    let read: Vec<&str> = read.into_iter().collect();
    Err(format!(
        "{SCRIPT}:{number}: {NAME} must name exactly the targets the signer overflow check reads \
         ({}), but it {}",
        read.join(", "),
        wrong.join(" and ")
    ))
}

#[test]
fn verify_sh_adds_exactly_the_targets_the_signer_overflow_check_reads() {
    let script = fs::read_to_string(repo_root().join(SCRIPT)).expect(SCRIPT);
    let read = crate::signer_overflow::target_triples();
    assert!(!read.is_empty());
    assert_eq!(tie(&script, &read), Ok(()));

    // The controls, on copies of the script. The one assignment, as the script has it:
    let line = script
        .lines()
        .find(|l| l.starts_with("CHECK_TARGETS=\""))
        .expect("CHECK_TARGETS's line");
    let (_, listed) = check_targets(&script).expect("CHECK_TARGETS");
    let with = |triples: &[&str]| {
        let list = format!("{NAME}=\"{}\"", triples.join(" "));
        script.replacen(line, &list, 1)
    };
    let fails_naming = |copy: &str, triple: &str, how: &str| {
        let error = tie(copy, &read).expect_err(triple);
        assert!(error.contains(&format!("{how} {triple}")), "{error}");
    };

    // A triple more, a triple fewer, or another in one's place fails, naming each.
    let mut more = listed.clone();
    more.push("x86_64-apple-darwin");
    fails_naming(&with(&more), "x86_64-apple-darwin", "names");
    for (i, triple) in listed.iter().enumerate() {
        let mut fewer = listed.clone();
        fewer.remove(i);
        fails_naming(&with(&fewer), triple, "lacks");
        let mut other = listed.clone();
        other[i] = "aarch64-unknown-linux-gnu";
        fails_naming(&with(&other), triple, "lacks");
        fails_naming(&with(&other), "aarch64-unknown-linux-gnu", "names");
    }
    // The order is not the tie's: the list reversed still passes.
    let mut reversed = listed.clone();
    reversed.reverse();
    assert_eq!(tie(&with(&reversed), &read), Ok(()));

    // A second place that sets or changes it is refused, in each form the shell has for one.
    for second in [
        "CHECK_TARGETS=\"x86_64-unknown-linux-gnu\"",
        "  CHECK_TARGETS=\"x86_64-apple-darwin\"",
        "export CHECK_TARGETS=\"$CHECK_TARGETS x86_64-apple-darwin\"",
        "readonly CHECK_TARGETS",
        "CHECK_TARGETS+=\" x86_64-apple-darwin\"",
        "CHECK_TARGETS[1]=x86_64-apple-darwin",
        "[ -n \"$CI\" ] && CHECK_TARGETS=\"x86_64-apple-darwin\"",
        ": \"${CHECK_TARGETS:=x86_64-apple-darwin}\"",
        ": \"${CHECK_TARGETS=x86_64-apple-darwin}\"",
        "read -r CHECK_TARGETS < targets",
        "for CHECK_TARGETS in x86_64-apple-darwin; do :; done",
        "unset CHECK_TARGETS",
        "echo \"$CHECK_TARGETS\" # CHECK_TARGETS is set above",
    ] {
        let copy = script.replacen(line, &format!("{line}\n{second}"), 1);
        let error = check_targets(&copy).expect_err(second);
        assert!(error.contains("on 2 lines"), "{second}: {error}");
    }
    // Comment lines, expansions and longer names are not assignments: these copies still pass.
    for other in [
        "# CHECK_TARGETS=\"x86_64-apple-darwin\" was once longer",
        "echo \"$CHECK_TARGETS ${CHECK_TARGETS} ${#CHECK_TARGETS} ${CHECK_TARGETS:-none}\"",
        "MY_CHECK_TARGETS=\"x86_64-apple-darwin\"",
        "CHECK_TARGETS_BEFORE=\"x86_64-apple-darwin\"",
    ] {
        let copy = script.replacen(line, &format!("{line}\n{other}"), 1);
        assert_eq!(tie(&copy, &read), Ok(()), "{other}");
    }

    // No assignment, or one not in the exact form, is refused.
    let none = script.replacen(&format!("{line}\n"), "", 1);
    let error = check_targets(&none).expect_err("no assignment");
    assert!(error.contains("on 0 lines"), "{error}");
    let joined = listed.join(" ");
    for form in [
        format!("CHECK_TARGETS='{joined}'"),
        format!("CHECK_TARGETS=\"{joined}\" # the hosts"),
        format!("CHECK_TARGETS=\"{joined} \""),
        format!("CHECK_TARGETS=\"{}\"", listed.join("  ")),
        format!("CHECK_TARGETS=\"{}\"", listed.join("\t")),
        "CHECK_TARGETS=\"$HOST_TARGETS\"".to_string(),
        "CHECK_TARGETS=\"\"".to_string(),
        format!("CHECK_TARGETS=\"{joined} {}\"", listed[0]),
        format!("CHECK_TARGETS=\"{}\"", joined.to_uppercase()),
    ] {
        let copy = script.replacen(line, &form, 1);
        assert!(check_targets(&copy).is_err(), "{form}");
    }
}
