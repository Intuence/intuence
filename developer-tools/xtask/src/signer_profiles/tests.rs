use super::*;

/// The repository's manifest, as the gate reads it.
fn manifest() -> String {
    read(MANIFEST).expect("the manifest")
}

/// The repository's configuration file.
fn config() -> String {
    read(CONFIG).expect("the configuration file")
}

/// `manifest` with the two crates' tables as `main` held them before TASKS item 346: optimisation
/// alone, in `dev`, and no table for `test`.
fn before(manifest: &str) -> String {
    let mut text = manifest.to_string();
    for krate in CRATES {
        let now = format!(
            "[profile.dev.package.{krate}]\nopt-level = 3\ndebug-assertions = false\ncodegen-units = 1\nincremental = false\ndebug = false\n\n[profile.test.package.{krate}]\ndebug-assertions = true\n"
        );
        assert!(text.contains(&now), "{krate}'s tables");
        text = text.replace(
            &now,
            &format!("[profile.dev.package.{krate}]\nopt-level = 3\n"),
        );
    }
    text
}

/// `manifest` with the first `from` after `header` replaced by `to`.
fn planted(manifest: &str, header: &str, from: &str, to: &str) -> String {
    let at = manifest.find(header).expect(header);
    let (head, tail) = manifest.split_at(at);
    assert!(tail.contains(from), "{header}: {from}");
    format!("{head}{}", tail.replacen(from, to, 1))
}

/// What the gate finds wrong with `manifest`.
fn problems_of(manifest: &str) -> Vec<String> {
    manifest_problems(manifest).0
}

/// Whether `problems` has exactly one line on `krate`'s `setting` in `profile`.
fn one_line_on(problems: &[String], profile: &str, krate: &str, setting: &str) -> bool {
    let wanted = format!("`{profile}` profile compiles `{krate}` with `{setting}` ");
    problems.iter().filter(|p| p.contains(&wanted)).count() == 1
}

#[test]
fn the_repositorys_files_pass() {
    let (problems, checked) = manifest_problems(&manifest());
    assert_eq!(problems, Vec::<String>::new());
    assert_eq!(checked, ["dev", "debug", "release", "bench"]);
    // Every profile table of the manifest is read, and none is refused.
    let (profiles, refused) = profiles(&manifest());
    assert_eq!(refused, Vec::<String>::new());
    let tables: Vec<String> = profiles
        .tables
        .keys()
        .map(|(profile, krate)| match krate {
            Some(krate) => format!("{profile}.{krate}"),
            None => profile.clone(),
        })
        .collect();
    assert_eq!(
        tables,
        [
            "dev.intuence-crypto",
            "dev.intuence-font",
            "dev.intuence-outline",
            "dev.vidl",
            "dev.vnbf-first",
            "dev.vnbf-merkle",
            "dev.vnbf-nversion",
            "dev.vnbf-second",
            "dev.vnbf-sign",
            "release",
            "test.intuence-crypto",
            "test.vnbf-sign",
        ]
    );
}

#[test]
fn the_repositorys_configuration_passes() {
    assert_eq!(config_problems(&config()), Vec::<String>::new());
}

#[test]
fn the_effective_settings_are_releases_with_overflow_checks_on() {
    // In the order of COMPARED. Overflow checks come from `dev`'s default and from
    // `[profile.release]`: no table of the two crates names them (the ruling on Q1).
    let release = ["3", "1", "false", "false", "true", "none"];
    let (profiles, _) = profiles(&manifest());
    for profile in ["dev", "debug", "release", "bench", "test"] {
        let chain = chain(&profiles, profile).expect("a chain");
        for krate in CRATES {
            let found: Vec<String> = COMPARED
                .iter()
                .map(|setting| value(&profiles, &chain, Some(krate), setting).expect("a value"))
                .collect();
            let mut wanted = release.map(str::to_string).to_vec();
            if profile == TEST {
                wanted[3] = "true".to_string();
            }
            assert_eq!(found, wanted, "{profile} {krate}");
        }
    }
}

#[test]
fn todays_configuration_fails_for_both_crates() {
    // Role 16's first control: `main`'s tables before TASKS item 346. Optimisation and overflow
    // checks already agreed with release's; four settings did not, in `dev` and in `debug`.
    let problems = problems_of(&before(&manifest()));
    assert_eq!(problems.len(), 16, "{problems:#?}");
    for profile in ["dev", "debug"] {
        for krate in CRATES {
            for setting in ["codegen-units", "incremental", "debug-assertions", "debug"] {
                assert!(
                    one_line_on(&problems, profile, krate, setting),
                    "{profile} {krate} {setting}: {problems:#?}"
                );
            }
        }
    }
}

#[test]
fn debug_assertions_in_the_debug_profile_fail() {
    // Role 16's second control.
    for krate in CRATES {
        let planted = format!(
            "{}\n[profile.debug.package.{krate}]\ndebug-assertions = true\n",
            manifest()
        );
        let problems = problems_of(&planted);
        assert_eq!(problems.len(), 1, "{krate}: {problems:#?}");
        assert!(
            one_line_on(&problems, "debug", krate, "debug-assertions"),
            "{problems:#?}"
        );
    }
}

#[test]
fn each_setting_planted_alone_fails() {
    for krate in CRATES {
        let header = format!("[profile.dev.package.{krate}]\n");
        for (setting, from, to) in [
            ("opt-level", "opt-level = 3\n", "opt-level = 2\n"),
            (
                "codegen-units",
                "codegen-units = 1\n",
                "codegen-units = 16\n",
            ),
            (
                "incremental",
                "incremental = false\n",
                "incremental = true\n",
            ),
            (
                "debug-assertions",
                "debug-assertions = false\n",
                "debug-assertions = true\n",
            ),
            (
                "overflow-checks",
                "opt-level = 3\n",
                "opt-level = 3\noverflow-checks = false\n",
            ),
            ("debug", "debug = false\n", "debug = 1\n"),
        ] {
            let problems = problems_of(&planted(&manifest(), &header, from, to));
            assert_eq!(problems.len(), 2, "{krate} {setting}: {problems:#?}");
            for profile in ["dev", "debug"] {
                assert!(
                    one_line_on(&problems, profile, krate, setting),
                    "{krate} {setting} {profile}: {problems:#?}"
                );
            }
        }
    }
}

#[test]
fn a_profile_wide_setting_that_differs_fails() {
    for (planted, setting, profiles) in [
        ("[profile.dev]\nlto = \"thin\"\n", "lto", 2),
        ("[profile.dev]\npanic = \"abort\"\n", "panic", 2),
        ("[profile.bench]\nlto = true\n", "lto", 1),
    ] {
        let problems = problems_of(&format!("{}\n{planted}", manifest()));
        assert_eq!(problems.len(), profiles, "{planted}: {problems:#?}");
        assert!(
            problems
                .iter()
                .all(|p| p.contains(&format!("has `{setting}`")) && p.contains("(G2;")),
            "{problems:#?}"
        );
    }
}

#[test]
fn a_custom_profile_is_held_too() {
    let planted = format!(
        "{}\n[profile.fast]\ninherits = \"dev\"\n\n[profile.fast.package.vnbf-sign]\nopt-level = 2\n",
        manifest()
    );
    let (problems, checked) = manifest_problems(&planted);
    assert_eq!(checked, ["dev", "debug", "release", "bench", "fast"]);
    assert_eq!(problems.len(), 1, "{problems:#?}");
    assert!(one_line_on(&problems, "fast", "vnbf-sign", "opt-level"));
    // A profile that inherits `test` takes its assertions, and can build `xtask`.
    let problems = problems_of(&format!(
        "{}\n[profile.checked]\ninherits = \"test\"\n",
        manifest()
    ));
    assert_eq!(problems.len(), 2, "{problems:#?}");
    for krate in CRATES {
        assert!(one_line_on(&problems, "checked", krate, "debug-assertions"));
    }
    // Overflow checks turned off for the whole of `dev`, which `build_settings` refuses too.
    let problems = problems_of(&format!(
        "{}\n[profile.dev]\noverflow-checks = false\n",
        manifest()
    ));
    assert_eq!(problems.len(), 4, "{problems:#?}");
    for profile in ["dev", "debug"] {
        for krate in CRATES {
            assert!(one_line_on(&problems, profile, krate, "overflow-checks"));
        }
    }
    // A custom profile that names nothing it inherits, or inherits in a cycle, is refused.
    let problems = problems_of(&format!(
        "{}\n[profile.lonely]\nopt-level = 3\n",
        manifest()
    ));
    assert_eq!(problems.len(), 1, "{problems:#?}");
    assert!(
        problems[0].contains("names nothing it inherits"),
        "{problems:#?}"
    );
    let problems = problems_of(&format!(
        "{}\n[profile.a]\ninherits = \"b\"\n\n[profile.b]\ninherits = \"a\"\n",
        manifest()
    ));
    assert_eq!(problems.len(), 2, "{problems:#?}");
    assert!(
        problems.iter().all(|p| p.contains("cycle")),
        "{problems:#?}"
    );
}

#[test]
fn a_release_table_is_compared_too() {
    // Release's own table for a crate moves what every other profile must match.
    let planted = format!(
        "{}\n[profile.release.package.intuence-crypto]\ndebug-assertions = true\n",
        manifest()
    );
    let problems = problems_of(&planted);
    assert_eq!(problems.len(), 2, "{problems:#?}");
    for profile in ["dev", "debug"] {
        assert!(one_line_on(
            &problems,
            profile,
            "intuence-crypto",
            "debug-assertions"
        ));
    }
    // Release without overflow checks for a crate: `build_settings` refuses the line, and this gate
    // the value, in every profile.
    let planted = format!(
        "{}\n[profile.release.package.vnbf-sign]\noverflow-checks = false\n",
        manifest()
    );
    let problems = problems_of(&planted);
    assert!(
        problems
            .iter()
            .any(|p| p.contains("`release` profile compiles `vnbf-sign` without overflow checks")),
        "{problems:#?}"
    );
}

#[test]
fn the_test_profile_keeps_the_assertions() {
    for krate in CRATES {
        let table = format!("[profile.test.package.{krate}]\ndebug-assertions = true\n");
        let manifest = manifest();
        assert!(manifest.contains(&table), "{table}");
        let problems = problems_of(&manifest.replace(&table, ""));
        assert_eq!(problems.len(), 1, "{krate}: {problems:#?}");
        assert!(
            problems[0].contains(&format!(
                "`test` profile compiles `{krate}` without debug assertions"
            )),
            "{problems:#?}"
        );
    }
    // Otherwise the test profile may differ from release: it builds no `xtask` that signs.
    let planted = format!(
        "{}\n[profile.test]\nopt-level = 1\ncodegen-units = 256\nlto = \"off\"\n",
        manifest()
    );
    assert_eq!(problems_of(&planted), Vec::<String>::new());
}

#[test]
fn a_form_the_gate_does_not_read_is_refused() {
    for planted in [
        "[profile.dev.package.\"vnbf-sign:0.0.0\"]\ndebug-assertions = true\n",
        "[profile.dev.package.\"vnbf-sign@0.0.0\"]\ndebug-assertions = true\n",
        "[profile]\ndev.debug-assertions = true\n",
        "[[profile.dev]]\nopt-level = 1\n",
        "[ profile.dev ]\nopt-level = 1\n",
        "[profile.dev]\ntrim-paths = true\n",
        "[profile.dev]\npackage = { vnbf-sign = { debug-assertions = true } }\n",
        "[profile.dev]\npackage.vnbf-sign.debug-assertions = true\n",
        "[profile.bench.package.vnbf-merkle]\npanic = \"abort\"\n",
        "[profile.dev]\nopt-level = \"fast\"\n",
        "[profile.dev]\ninherits = \"release\"\n",
        "[profile.dev]\ndebug = \"everything\"\n",
        "[profile.dev]\nincremental\n",
    ] {
        let problems = problems_of(&format!("{}\n{planted}", manifest()));
        assert_eq!(problems.len(), 1, "{planted}: {problems:#?}");
        assert!(problems[0].contains("(G7)"), "{planted}: {problems:#?}");
    }
    // A profile set before the manifest's first table.
    let problems = problems_of(&format!(
        "profile.dev.debug-assertions = true\n{}",
        manifest()
    ));
    assert_eq!(problems.len(), 1, "{problems:#?}");
    assert!(problems[0].contains("(G7)"), "{problems:#?}");
    // `"*"` and `build-override` are read, and reach no workspace member's build that signs.
    let planted = format!(
        "{}\n[profile.dev.package.\"*\"]\nopt-level = 1\n\n[profile.dev.build-override]\nopt-level = 0\n",
        manifest()
    );
    assert_eq!(problems_of(&planted), Vec::<String>::new());
}

#[test]
fn the_configuration_defines_no_profile() {
    let config = config();
    for (planted, rule) in [
        ("[profile.dev]\ndebug-assertions = true\n", "(G4)"),
        ("[build]\nincremental = true\n", "(G6)"),
        (
            "[build]\nrustflags = [\"-C\", \"debug-assertions=on\"]\n",
            "(G6)",
        ),
        (
            "[target.aarch64-apple-darwin]\nrustflags = [\n    \"-C\", \"opt-level=0\",\n]\n",
            "(G6)",
        ),
        (
            "[alias]\nx = \"run --release --package xtask --\"\n",
            "(G5)",
        ),
        ("[alias]\nx = \"run -r --package xtask --\"\n", "(G5)"),
        ("[alias]\nx = \"run -qr --package xtask --\"\n", "(G5)"),
        (
            "[alias]\nx = \"run --profile fast --package xtask\"\n",
            "(G5)",
        ),
        (
            "[alias]\nx = [\"run\", \"--profile=fast\", \"--package\", \"xtask\"]\n",
            "(G5)",
        ),
        ("[alias]\nx = { run = true }\n", "(G7)"),
    ] {
        let problems = config_problems(&format!("{config}\n{planted}"));
        assert_eq!(problems.len(), 1, "{planted}: {problems:#?}");
        assert!(problems[0].contains(rule), "{planted}: {problems:#?}");
    }
    // The same, set before the file's first table.
    for (planted, rule) in [
        ("profile.dev.debug-assertions = true\n", "(G4)"),
        ("build.incremental = true\n", "(G6)"),
        (
            "target.aarch64-apple-darwin.rustflags = [\"-C\", \"opt-level=0\"]\n",
            "(G6)",
        ),
    ] {
        let problems = config_problems(&format!("{planted}{config}"));
        assert_eq!(problems.len(), 1, "{planted}: {problems:#?}");
        assert!(problems[0].contains(rule), "{planted}: {problems:#?}");
    }
    // Words after `--` are xtask's own, not Cargo's.
    let after = format!("{config}\n[alias]\nx = \"run --package xtask -- --release -r\"\n");
    assert_eq!(config_problems(&after), Vec::<String>::new());
    // `xtask` must run `run`, and must be there.
    let built = config.replace("xtask = \"run --quiet", "xtask = \"build --quiet");
    assert_ne!(built, config);
    let problems = config_problems(&built);
    assert_eq!(problems.len(), 1, "{problems:#?}");
    assert!(
        problems[0].contains("does not start with `run`"),
        "{problems:#?}"
    );
    let gone = config.replace("xtask = \"run --quiet", "other = \"run --quiet");
    let problems = config_problems(&gone);
    assert_eq!(problems.len(), 1, "{problems:#?}");
    assert!(problems[0].contains("no alias `xtask`"), "{problems:#?}");
}
