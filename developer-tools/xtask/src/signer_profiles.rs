//! The host signer and the hashing it runs on its secrets are compiled, in every profile that can
//! build `cargo xtask` or a dev build of `vnbf-pack`'s command line, as the release build compiles
//! them (SF-39; TASKS item 346; the Chief Researcher's ledger
//! `docs/research/2026-12-13-signer-build-profiles.md`, §6). The §59 lint and TASKS item 339's
//! check read the release build, so the machine code that signs is then the machine code they
//! read. Part of `cargo xtask image-graph-gate`.
//!
//! Cargo's rules are the Cargo Book's for 1.100.0, "Profiles" and "Configuration", read on
//! 2026-12-13, and a Cargo upgrade reads them again (CLAUDE.md §15):
//! - the built-in profiles and their defaults are [`BUILT_IN`] and [`default_of`]: `test` and
//!   `debug` inherit `dev`, `bench` inherits `release`, and a custom profile names what it inherits;
//! - a setting comes from the first package table that sets it along the profile's chain, then from
//!   the first profile table, then from the root's default. A `"*"` table applies to no workspace
//!   member, and a `build-override` table only to build scripts and what they use, so neither
//!   reaches the build that signs;
//! - Cargo reads profiles only from the workspace's manifest, and a configuration file or a
//!   variable overrides them.
//!
//! The rules, each failure one line:
//! - **G1.** Every profile but `test` compiles each crate of [`CRATES`] with release's value of
//!   each setting of [`COMPARED`], with overflow checks on. No table names those: `dev`'s default
//!   keeps them on, and `build_settings` holds that no line but `[profile.release]`'s names them
//!   (the Founder session's ruling on TASKS item 346's Q1, 2026-12-13).
//! - **G2.** Every such profile has release's [`PROFILE_WIDE`] settings, which no package table
//!   may set.
//! - **G3.** `test` compiles each crate with debug assertions on: the tests hold the arithmetic's
//!   bounds with them (S59-06).
//! - **G4.** `.cargo/config.toml` defines no profile.
//! - **G5.** No alias there names a profile, and `xtask`'s runs `run`.
//! - **G6.** It sets no incremental compilation, and its compiler flags are the images' alone
//!   (`[target.x86_64-unknown-uefi]` and `[target.x86_64-unknown-none]`): without `--target`,
//!   flags anywhere else reach the host build that signs.
//! - **G7.** A form this gate does not read is refused, not passed.
//!
//! Both files are read as text, a line at a time, as `build_settings` reads them: a table is the
//! lines after its header, and a comment is dropped. `toolchain::refuse_environment_flags` refuses
//! the variables that would change the same settings. What neither sees, by name, as role 16
//! accepted it on 2026-12-13 while only test keys pass through these builds: a configuration file
//! above the checkout or in Cargo's home, `--config` given to Cargo before `xtask`, and a build
//! that does not go through the alias, such as one with `--profile test`.

use std::collections::{BTreeMap, BTreeSet};

use crate::{KERNEL_TARGET, Result, UEFI_TARGET};

/// The workspace's manifest, the one place Cargo reads profiles from.
const MANIFEST: &str = "Cargo.toml";

/// The checkout's configuration file.
const CONFIG: &str = ".cargo/config.toml";

/// The crates whose code handles a secret in a build that signs: the host signer, and the hashing
/// it runs on its secrets (role 16's ruling on `intuence-crypto`, 2026-12-13).
const CRATES: [&str; 2] = ["vnbf-sign", "intuence-crypto"];

/// The settings each crate of [`CRATES`] takes from release in every profile but `test` (G1).
const COMPARED: [&str; 6] = [
    "opt-level",
    "codegen-units",
    "incremental",
    "debug-assertions",
    "overflow-checks",
    "debug",
];

/// Settings no package table may set, so they are compared at the profile's own level (G2).
const PROFILE_WIDE: [&str; 2] = ["lto", "panic"];

/// Settings read and let through: none shapes an instruction of a library.
const UNCOMPARED: [&str; 3] = ["split-debuginfo", "strip", "rpath"];

/// Cargo's built-in profiles, each with what it inherits.
const BUILT_IN: [(&str, Option<&str>); 5] = [
    ("dev", None),
    ("debug", Some("dev")),
    ("release", None),
    ("bench", Some("release")),
    ("test", Some("dev")),
];

/// The profile whose builds keep their debug assertions (G3), and which G1 and G2 leave alone.
const TEST: &str = "test";

/// The two tables whose compiler flags are the images' (G6).
fn image_tables() -> [String; 2] {
    [
        format!("[target.{UEFI_TARGET}]"),
        format!("[target.{KERNEL_TARGET}]"),
    ]
}

/// The built-in default of `setting` in the root profile `root`, in [`normal`]'s form.
fn default_of(root: &str, setting: &str) -> Option<&'static str> {
    let dev = root == "dev";
    Some(match setting {
        "opt-level" if dev => "0",
        "opt-level" => "3",
        "debug" if dev => "full",
        "debug" => "none",
        "debug-assertions" | "overflow-checks" | "incremental" if dev => "true",
        "debug-assertions" | "overflow-checks" | "incremental" => "false",
        "codegen-units" if dev => "256",
        "codegen-units" => "16",
        "lto" => "false",
        "panic" => "unwind",
        _ => return None,
    })
}

/// `value`, as written for `setting`, in one form for each meaning, or `None` for a form this
/// gate does not read. `lto = false` (thin LTO within the crate) and `"off"` stay apart.
fn normal(setting: &str, value: &str) -> Option<String> {
    let text = value.trim();
    let quoted = text
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .or_else(|| {
            text.strip_prefix('\'')
                .and_then(|rest| rest.strip_suffix('\''))
        });
    let word = quoted.unwrap_or(text);
    let bare = quoted.is_none();
    let form = match setting {
        "opt-level" => match word {
            "0" | "1" | "2" | "3" => word,
            "s" | "z" if !bare => word,
            _ => return None,
        },
        "debug" => match (word, bare) {
            ("false" | "0", true) | ("none", false) => "none",
            ("1", true) | ("limited", false) => "limited",
            ("true" | "2", true) | ("full", false) => "full",
            ("line-tables-only" | "line-directives-only", false) => word,
            _ => return None,
        },
        "debug-assertions" | "overflow-checks" | "incremental" | "rpath" => match (word, bare) {
            ("true" | "false", true) => word,
            _ => return None,
        },
        "codegen-units" => match word.parse::<u32>() {
            Ok(units) if bare && units > 0 => word,
            _ => return None,
        },
        "lto" => match (word, bare) {
            ("false", true) => "false",
            ("true", true) | ("fat", false) => "fat",
            ("thin" | "off", false) => word,
            _ => return None,
        },
        "panic" => match (word, bare) {
            ("unwind" | "abort", false) => word,
            _ => return None,
        },
        "inherits" if !bare && is_bare_name(word) => word,
        "split-debuginfo" | "strip" if !word.is_empty() && !text.starts_with(['[', '{']) => word,
        _ => return None,
    };
    Some(form.to_string())
}

/// Whether `name` is a profile's or a package's name as this gate reads it: letters, digits, `-`
/// and `_`.
fn is_bare_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// `line` without a trailing comment, trimmed. A `#` inside a quoted string is not looked for: no
/// line this gate reads holds one.
fn uncommented(line: &str) -> &str {
    line.split_once('#')
        .map_or(line, |(before, _)| before)
        .trim()
}

/// A line's key and value, split at its first `=`.
fn key_value(line: &str) -> Option<(&str, &str)> {
    line.split_once('=')
        .map(|(key, value)| (key.trim(), value.trim()))
}

/// What a `[profile…]` header names.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Table {
    /// `[profile.NAME]`.
    Own(String),
    /// `[profile.NAME.package.CRATE]`.
    Package(String, String),
    /// `[profile.NAME.package."*"]` or `[profile.NAME.build-override]`: read, then set aside.
    Aside(String),
}

/// The profile tables of the manifest, by what each names.
#[derive(Debug, Default)]
struct Profiles {
    /// Each table's settings, in [`normal`]'s form.
    tables: BTreeMap<(String, Option<String>), BTreeMap<String, String>>,
    /// Every profile a header names.
    named: BTreeSet<String>,
}

impl Profiles {
    /// The value `profile`'s own table, or `krate`'s table in it, sets for `setting`.
    fn set(&self, profile: &str, krate: Option<&str>, setting: &str) -> Option<&String> {
        self.tables
            .get(&(profile.to_string(), krate.map(str::to_string)))
            .and_then(|table| table.get(setting))
    }
}

/// Whether `header` names a profile's table, in any form: `[profile…]`, `[[profile…]]`, or with
/// spaces inside the brackets.
fn is_profile_header(header: &str) -> bool {
    let probe = header.trim_start_matches(['[', ' ', '\t']);
    probe == "profile"
        || probe.starts_with("profile.")
        || probe.starts_with("profile ")
        || probe.starts_with("profile]")
}

/// What a header of the manifest names, if it is a profile's, or the reason it is not read.
fn profile_table(header: &str) -> Option<std::result::Result<Table, String>> {
    if !is_profile_header(header) {
        return None;
    }
    let unread = || {
        Err(format!(
            "the header `{header}`, a form this gate does not read (G7)"
        ))
    };
    let Some(inner) = header
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .filter(|inner| !inner.starts_with('[') && inner.trim() == *inner)
    else {
        return Some(unread());
    };
    let Some(rest) = inner.strip_prefix("profile.") else {
        return Some(unread());
    };
    let parts: Vec<&str> = rest.splitn(3, '.').collect();
    let table = match parts.as_slice() {
        [name] if is_bare_name(name) => Table::Own((*name).to_string()),
        [name, "build-override"] if is_bare_name(name) => Table::Aside((*name).to_string()),
        [name, "package", "\"*\""] if is_bare_name(name) => Table::Aside((*name).to_string()),
        [name, "package", krate] if is_bare_name(name) && is_bare_name(krate) => {
            Table::Package((*name).to_string(), (*krate).to_string())
        }
        _ => return Some(unread()),
    };
    Some(Ok(table))
}

/// The manifest's profile tables, and what in them this gate does not read (G7).
fn profiles(manifest: &str) -> (Profiles, Vec<String>) {
    let mut profiles = Profiles::default();
    let mut problems = Vec::new();
    // `None` outside a profile's table; `Some(None)` in one this gate refused.
    let mut table: Option<Option<Table>> = None;
    let mut headers = BTreeSet::new();
    let mut top_level = true;
    for line in manifest.lines().map(uncommented) {
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') {
            top_level = false;
            table = match profile_table(line) {
                None => None,
                Some(Err(problem)) => {
                    problems.push(format!("{MANIFEST}: {problem}"));
                    Some(None)
                }
                Some(Ok(found)) => {
                    if !headers.insert(line.to_string()) {
                        problems.push(format!("{MANIFEST}: `{line}` is written twice (G7)"));
                    }
                    let name = match &found {
                        Table::Own(name) | Table::Package(name, _) | Table::Aside(name) => name,
                    };
                    profiles.named.insert(name.clone());
                    Some(Some(found))
                }
            };
            continue;
        }
        if top_level {
            if line.starts_with("profile") {
                problems.push(format!(
                    "{MANIFEST}: `{line}` sets a profile outside a `[profile…]` table, a form this gate does not read (G7)"
                ));
            }
            continue;
        }
        let Some(current) = &table else { continue };
        let Some(current) = current else { continue };
        let Some((key, value)) = key_value(line) else {
            problems.push(format!(
                "{MANIFEST}: `{line}` in a profile's table is not a setting this gate reads (G7)"
            ));
            continue;
        };
        let package = matches!(current, Table::Package(..) | Table::Aside(_));
        let known = COMPARED.contains(&key)
            || UNCOMPARED.contains(&key)
            || (!package && (PROFILE_WIDE.contains(&key) || key == "inherits"));
        let Some(value) = known.then(|| normal(key, value)).flatten() else {
            problems.push(format!(
                "{MANIFEST}: `{line}` in a profile's table is not a setting this gate reads (G7)"
            ));
            continue;
        };
        let place = match current {
            Table::Own(name) => (name.clone(), None),
            Table::Package(name, krate) => (name.clone(), Some(krate.clone())),
            Table::Aside(_) => continue,
        };
        if key == "inherits" && BUILT_IN.iter().any(|(name, _)| *name == place.0) {
            problems.push(format!(
                "{MANIFEST}: the built-in profile `{}` names what it inherits, a form this gate does not read (G7)",
                place.0
            ));
            continue;
        }
        let settings = profiles.tables.entry(place).or_default();
        if settings.insert(key.to_string(), value).is_some() {
            problems.push(format!(
                "{MANIFEST}: `{key}` is set twice in one profile's table (G7)"
            ));
        }
    }
    (profiles, problems)
}

/// `profile` and the profiles it inherits, in order, ending at `dev` or `release`.
fn chain(profiles: &Profiles, profile: &str) -> std::result::Result<Vec<String>, String> {
    let mut chain = vec![profile.to_string()];
    loop {
        let last = chain.last().map(String::as_str).unwrap_or(profile);
        if last == "dev" || last == "release" {
            return Ok(chain);
        }
        let parent = match BUILT_IN.iter().find(|(name, _)| *name == last) {
            Some((_, Some(parent))) => (*parent).to_string(),
            Some((_, None)) => return Ok(chain),
            None => profiles
                .set(last, None, "inherits")
                .cloned()
                .ok_or_else(|| {
                    format!("{MANIFEST}: the profile `{last}` names nothing it inherits (G7)")
                })?,
        };
        if chain.contains(&parent) {
            return Err(format!(
                "{MANIFEST}: the profile `{profile}` inherits in a cycle through `{parent}` (G7)"
            ));
        }
        chain.push(parent);
    }
}

/// The value of `setting` for `krate`, or for the profile itself, along `chain`.
fn value(
    profiles: &Profiles,
    chain: &[String],
    krate: Option<&str>,
    setting: &str,
) -> std::result::Result<String, String> {
    let from_package = krate.and_then(|krate| {
        chain
            .iter()
            .find_map(|profile| profiles.set(profile, Some(krate), setting))
    });
    let from_profile = || {
        chain
            .iter()
            .find_map(|profile| profiles.set(profile, None, setting))
    };
    if let Some(found) = from_package.or_else(from_profile) {
        return Ok(found.clone());
    }
    let root = chain.last().map_or("dev", String::as_str);
    default_of(root, setting)
        .map(str::to_string)
        .ok_or_else(|| format!("no default for `{setting}` in `{root}`"))
}

/// What is wrong with how the manifest's profiles compile [`CRATES`] (G1, G2, G3, G7), and the
/// profiles G1 and G2 checked.
fn manifest_problems(manifest: &str) -> (Vec<String>, Vec<String>) {
    let (profiles, mut problems) = profiles(manifest);
    let mut checked: Vec<String> = BUILT_IN
        .iter()
        .map(|(name, _)| (*name).to_string())
        .filter(|name| name != TEST)
        .collect();
    checked.extend(
        profiles
            .named
            .iter()
            .filter(|name| {
                !BUILT_IN
                    .iter()
                    .any(|(built_in, _)| *built_in == name.as_str())
            })
            .cloned(),
    );
    let release = match chain(&profiles, "release") {
        Ok(release) => release,
        Err(problem) => {
            problems.push(problem);
            return (problems, checked);
        }
    };
    for profile in &checked {
        let chain = match chain(&profiles, profile) {
            Ok(chain) => chain,
            Err(problem) => {
                problems.push(problem);
                continue;
            }
        };
        for krate in CRATES {
            for setting in COMPARED {
                let (ours, theirs) = match (
                    value(&profiles, &chain, Some(krate), setting),
                    value(&profiles, &release, Some(krate), setting),
                ) {
                    (Ok(ours), Ok(theirs)) => (ours, theirs),
                    (Err(problem), _) | (_, Err(problem)) => {
                        problems.push(problem);
                        continue;
                    }
                };
                if ours != theirs {
                    problems.push(format!(
                        "{MANIFEST}'s `{profile}` profile compiles `{krate}` with `{setting}` {ours}, where release's has {theirs}: the code that signs would not be the code the §59 lint and TASKS item 339's check read (G1; SF-39)"
                    ));
                } else if setting == "overflow-checks" && ours != "true" {
                    problems.push(format!(
                        "{MANIFEST}'s `{profile}` profile compiles `{krate}` without overflow checks (G1; the Founder session's ruling on TASKS item 346's Q1)"
                    ));
                }
            }
        }
        for setting in PROFILE_WIDE {
            match (
                value(&profiles, &chain, None, setting),
                value(&profiles, &release, None, setting),
            ) {
                (Ok(ours), Ok(theirs)) if ours != theirs => problems.push(format!(
                    "{MANIFEST}'s `{profile}` profile has `{setting}` {ours}, where release's has {theirs}: it reaches every crate's code, the host signer's among them (G2; SF-39)"
                )),
                (Ok(_), Ok(_)) => {}
                (Err(problem), _) | (_, Err(problem)) => problems.push(problem),
            }
        }
    }
    match chain(&profiles, TEST) {
        Ok(test) => {
            for krate in CRATES {
                match value(&profiles, &test, Some(krate), "debug-assertions") {
                    Ok(on) if on == "true" => {}
                    Ok(_) => problems.push(format!(
                        "{MANIFEST}'s `{TEST}` profile compiles `{krate}` without debug assertions: its tests hold the arithmetic's bounds with them (G3; S59-06)"
                    )),
                    Err(problem) => problems.push(problem),
                }
            }
        }
        Err(problem) => problems.push(problem),
    }
    (problems, checked)
}

/// The words of an alias, as a string or an array of strings, or `None` for another form.
fn alias_words(value: &str) -> Option<Vec<String>> {
    if let Some(text) = value
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
    {
        return Some(text.split_whitespace().map(str::to_string).collect());
    }
    let list = value.strip_prefix('[')?.strip_suffix(']')?;
    list.split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(|item| {
            item.strip_prefix('"')
                .and_then(|rest| rest.strip_suffix('"'))
                .map(str::to_string)
        })
        .collect()
}

/// Whether `word`, among Cargo's options, selects a profile: `--release`, `--profile` in either
/// form, or a cluster of short options that holds `-r`.
fn names_a_profile(word: &str) -> bool {
    word == "--release"
        || word == "--profile"
        || word.starts_with("--profile=")
        || (word.starts_with('-')
            && !word.starts_with("--")
            && word[1..].chars().all(|c| c.is_ascii_alphabetic())
            && word.contains('r'))
}

/// What is wrong with the configuration file (G4, G5, G6, G7).
fn config_problems(config: &str) -> Vec<String> {
    let images = image_tables();
    let mut problems = Vec::new();
    let mut table = String::new();
    let mut in_list = false;
    let mut xtask_alias = false;
    for line in config.lines().map(uncommented) {
        if line.is_empty() {
            continue;
        }
        if in_list {
            in_list = !line.contains(']');
            continue;
        }
        if line.starts_with('[') {
            table = line.to_string();
            if is_profile_header(line) {
                problems.push(format!(
                    "{CONFIG} has a `{line}` table: a profile is set in {MANIFEST} alone (G4)"
                ));
            }
            continue;
        }
        let Some((key, value)) = key_value(line) else {
            problems.push(format!(
                "{CONFIG}: `{line}` is a form this gate does not read (G7)"
            ));
            continue;
        };
        in_list = value.starts_with('[') && !value.contains(']');
        if key.contains(['"', '\'']) {
            problems.push(format!(
                "{CONFIG}: the quoted key in `{line}` is a form this gate does not read (G7)"
            ));
            continue;
        }
        let last = key.rsplit('.').next().unwrap_or(key);
        if table.is_empty() && key.starts_with("profile") {
            problems.push(format!(
                "{CONFIG} sets `{key}`: a profile is set in {MANIFEST} alone (G4)"
            ));
        } else if last == "incremental" {
            problems.push(format!(
                "{CONFIG} sets `{key}` in `{table}`: it overrides every profile's incremental compilation, the host signer's among them (G6)"
            ));
        } else if last == "rustflags" && !(key == "rustflags" && images.contains(&table)) {
            problems.push(format!(
                "{CONFIG} gives `{key}` in `{table}`: flags outside the images' two tables reach the host build that signs (G6)"
            ));
        } else if table == "[alias]" {
            let Some(words) = alias_words(value) else {
                problems.push(format!(
                    "{CONFIG}: the alias `{key}` is in a form this gate does not read (G7)"
                ));
                continue;
            };
            let mut options = words.iter().take_while(|word| *word != "--");
            if let Some(word) = options.find(|word| names_a_profile(word)) {
                problems.push(format!(
                    "{CONFIG}: the alias `{key}` names a profile with `{word}`: `cargo xtask` builds in `dev`, whose settings for the host signer the manifest holds (G5)"
                ));
            }
            if key == "xtask" {
                xtask_alias = true;
                if words.first().map(String::as_str) != Some("run") {
                    problems.push(format!(
                        "{CONFIG}: the alias `xtask` does not start with `run` (G5)"
                    ));
                }
            }
        }
    }
    if !xtask_alias {
        problems.push(format!("{CONFIG} has no alias `xtask` (G5)"));
    }
    problems
}

/// A file of the repository, by its path from the root.
fn read(relative: &str) -> Result<String> {
    let path = crate::repo_root().join(relative);
    std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
}

/// The gate on how the host signer and `intuence-crypto` are compiled, run by
/// `image_inputs::graph_gate`.
pub(crate) fn gate() -> Result {
    let (mut problems, checked) = manifest_problems(&read(MANIFEST)?);
    problems.extend(config_problems(&read(CONFIG)?));
    if !problems.is_empty() {
        return Err(format!(
            "the host signer would not be compiled as the checks read it (SF-39; TASKS item 346):\n  {}",
            problems.join("\n  ")
        ));
    }
    println!(
        "xtask: signer profiles: in every profile but test ({}), {} are compiled as release compiles them, with overflow checks; the test profile turns their debug assertions on; {CONFIG} defines no profile, sets no incremental compilation or host flags, and its aliases name no profile",
        checked.join(", "),
        CRATES.join(" and ")
    );
    Ok(())
}

#[cfg(test)]
mod tests;
