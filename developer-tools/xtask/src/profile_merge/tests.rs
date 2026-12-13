//! TASKS item 349's control (C3): real raw profiles from a small program built here with the
//! pinned compiler and `-C instrument-coverage`, beside planted ones cut short, as a process
//! killed during its write leaves them: the first half of one real profile and the first quarter
//! of the other. The pinned `llvm-profdata` (23.1.5) says of each what CI's coverage job said four
//! times: "invalid instrumentation profile data (file header is corrupt)". An empty file is planted
//! too: the tool reads it as a profile with no counts, so it is neither unreadable nor named. No
//! coverage run, figure or artifact is read.

use super::*;
use std::env::consts::EXE_SUFFIX;
use std::sync::OnceLock;

/// The profiles every test below merges, made once per test binary.
struct Profiles {
    /// Where the tests write their merged profiles.
    dir: PathBuf,
    /// The pinned toolchain's `llvm-profdata`.
    tool: PathBuf,
    /// Two real raw profiles, from two runs that take different branches.
    good: [PathBuf; 2],
    /// The first half of `good[0]`'s bytes.
    half: PathBuf,
    /// The first quarter of `good[1]`'s bytes.
    quarter: PathBuf,
    /// No bytes at all.
    empty: PathBuf,
}

/// The program, two branches so that two runs count differently.
const PROGRAM: &str = "fn main() {\n    if std::env::args().count() > 1 {\n        println!(\"some\");\n    } else {\n        println!(\"none\");\n    }\n}\n";

fn profiles() -> &'static Profiles {
    static PROFILES: OnceLock<Profiles> = OnceLock::new();
    PROFILES.get_or_init(|| {
        let dir = crate::target_dir()
            .join("xtask")
            .join("profile-merge-tests")
            .join(std::process::id().to_string());
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let toolchain = crate::toolchain::toolchain().expect("the pinned toolchain");
        let source = dir.join("program.rs");
        fs::write(&source, PROGRAM).unwrap();
        let program = dir.join(format!("program{EXE_SUFFIX}"));
        let built = Command::new(
            toolchain
                .sysroot
                .join("bin")
                .join(format!("rustc{EXE_SUFFIX}")),
        )
        .args(["--edition", "2024", "-C", "instrument-coverage", "-o"])
        .arg(&program)
        .arg(&source)
        .output()
        .unwrap();
        assert!(
            built.status.success(),
            "the instrumented program did not build: {}",
            String::from_utf8_lossy(&built.stderr)
        );
        let good = [dir.join("good-1.profraw"), dir.join("good-2.profraw")];
        for (profile, args) in good.iter().zip([&[][..], &["some"][..]]) {
            let ran = Command::new(&program)
                .args(args)
                .env("LLVM_PROFILE_FILE", profile)
                .stdout(Stdio::null())
                .status()
                .unwrap();
            assert!(ran.success(), "the instrumented program failed");
            assert!(profile.is_file(), "{} was not written", profile.display());
        }
        let cut = |from: &Path, to: &str, part: usize| {
            let bytes = fs::read(from).unwrap();
            assert!(bytes.len() > 64, "a raw profile of {} bytes", bytes.len());
            let path = dir.join(to);
            fs::write(&path, &bytes[..bytes.len() / part]).unwrap();
            path
        };
        let half = cut(&good[0], "half.profraw", 2);
        let quarter = cut(&good[1], "quarter.profraw", 4);
        let empty = dir.join("empty.profraw");
        fs::write(&empty, b"").unwrap();
        let tool = crate::llvm_tool(&format!("llvm-profdata{EXE_SUFFIX}")).unwrap();
        Profiles {
            dir,
            tool,
            good,
            half,
            quarter,
            empty,
        }
    })
}

/// The caller's arguments: `-o <dir>/<name>.profdata` and `inputs`.
fn arguments(output: &Path, inputs: &[&PathBuf]) -> Vec<OsString> {
    let mut args = vec![OsString::from("-o"), output.as_os_str().to_owned()];
    args.extend(inputs.iter().map(|input| input.as_os_str().to_owned()));
    args
}

/// What `llvm-profdata show` says of the counts in `merged`.
fn shown_counts(tool: &Path, merged: &Path) -> String {
    let out = Command::new(tool)
        .args(["show", "--all-functions", "--counts"])
        .arg(merged)
        .output()
        .unwrap();
    assert!(out.status.success(), "show of {}", merged.display());
    String::from_utf8(out.stdout).unwrap()
}

/// (a) Readable profiles among two cut short and an empty one: the merge succeeds, its counts
/// are the readable profiles' alone, and each profile cut short is named, by its annotation in
/// its exact form. The empty one is not.
#[test]
fn an_unreadable_profile_is_left_out_and_named_and_the_rest_is_merged() {
    let p = profiles();
    let with_plants = p.dir.join("a.profdata");
    let mut lines = Vec::new();
    let left_out = merge_to(
        &p.tool,
        &arguments(
            &with_plants,
            &[&p.good[0], &p.half, &p.good[1], &p.quarter, &p.empty],
        ),
        &mut lines,
    )
    .expect("the merge with two profiles cut short");
    let mut named: Vec<&PathBuf> = left_out.iter().map(|left| &left.profile).collect();
    named.sort();
    let mut planted = [&p.half, &p.quarter];
    planted.sort();
    assert_eq!(named, planted, "{left_out:?}");
    for left in &left_out {
        assert!(!left.reason.is_empty(), "{left:?}");
        let under = left.profile.strip_prefix(repo_root()).unwrap();
        assert_eq!(
            annotation(left),
            format!(
                "::warning title=coverage::profile left out as unreadable: {}: {}",
                under.to_string_lossy(),
                left.reason
            )
        );
    }
    let names: Vec<String> = left_out
        .iter()
        .map(|left| {
            left.profile
                .strip_prefix(repo_root())
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(
        summary_note(&left_out).unwrap(),
        format!(
            "its figures exclude 2 profiles, left out as unreadable: {}",
            names.join(", ")
        )
    );
    let readable_only = p.dir.join("a-readable-only.profdata");
    assert!(
        merge(
            &p.tool,
            &arguments(&readable_only, &[&p.good[0], &p.good[1]])
        )
        .unwrap()
        .is_empty()
    );
    let counts = shown_counts(&p.tool, &with_plants);
    assert!(counts.contains("Total functions: 1"), "{counts}");
    assert!(counts.contains("Function count: 2"), "{counts}");
    assert_eq!(counts, shown_counts(&p.tool, &readable_only));
    // Its own lines go to the writer it is given, the one standard output takes in `merge`: an
    // annotation for each profile left out, then the line of its counts. The tool's text does not.
    let mut expected: Vec<String> = left_out.iter().map(annotation).collect();
    expected.push(
        "profile merge: 3 profiles merged, 2 left out as unreadable, of 5 profiles given".into(),
    );
    let written = String::from_utf8(lines).unwrap();
    assert_eq!(written.lines().collect::<Vec<_>>(), expected, "{written}");
    assert!(!written.contains("warning: "), "{written}");
}

/// (b) The negative control: the tool's default mode fails on the same inputs, so the planted
/// profiles are unreadable to it.
#[test]
fn the_default_mode_fails_on_the_same_profiles() {
    let p = profiles();
    let out = Command::new(&p.tool)
        .arg("merge")
        .args(arguments(
            &p.dir.join("b.profdata"),
            &[&p.good[0], &p.half, &p.good[1], &p.quarter, &p.empty],
        ))
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{said}");
    assert!(said.contains("no profile can be merged"), "{said}");
}

/// (c) Every input unreadable: the merge still fails, as before.
#[test]
fn only_unreadable_profiles_still_fail() {
    let p = profiles();
    let failed = merge(
        &p.tool,
        &arguments(&p.dir.join("c.profdata"), &[&p.half, &p.quarter]),
    )
    .expect_err("a merge of unreadable profiles only");
    assert!(failed.contains("llvm-profdata merge failed"), "{failed}");
}

/// (d) Readable profiles only: nothing is left out, and nothing is said of the figures.
#[test]
fn readable_profiles_leave_nothing_out() {
    let p = profiles();
    let mut lines = Vec::new();
    let left_out = merge_to(
        &p.tool,
        &arguments(&p.dir.join("d.profdata"), &[&p.good[0], &p.good[1]]),
        &mut lines,
    )
    .unwrap();
    assert!(left_out.is_empty(), "{left_out:?}");
    assert_eq!(summary_note(&left_out), None);
    // M = 0: one line, of its counts, to the writer, and nothing else.
    assert_eq!(
        String::from_utf8(lines).unwrap(),
        "profile merge: 2 profiles merged, 0 left out as unreadable, of 2 profiles given\n"
    );
}

#[test]
fn a_failure_mode_from_the_caller_is_refused() {
    let p = profiles();
    for mode in ["--failure-mode=any", "-failure-mode=warn", "--failure-mode"] {
        let refused = merge(
            &p.tool,
            &[
                OsString::from("-o"),
                p.dir.join("refused.profdata").into_os_string(),
                OsString::from(mode),
                p.good[0].clone().into_os_string(),
            ],
        )
        .expect_err(mode);
        assert!(refused.contains("sets a failure mode"), "{refused}");
    }
}

#[test]
fn only_warnings_that_name_a_file_name_a_profile() {
    let p = profiles();
    let said = format!(
        "warning: {half}: invalid instrumentation profile data (file header is corrupt)\n\
         warning: {missing}: something\n\
         warning: no path here\n\
         error: {good}: not a warning\n\
         warning: {half}: said again\n",
        half = p.half.display(),
        missing = p.dir.join("missing.profraw").display(),
        good = p.good[0].display(),
    );
    assert_eq!(
        named_profiles(&said),
        [LeftOut {
            profile: p.half.clone(),
            reason: "invalid instrumentation profile data (file header is corrupt)".to_string(),
        }]
    );
}

#[test]
fn an_annotation_escapes_what_would_end_or_mark_it() {
    let left = LeftOut {
        profile: PathBuf::from("/elsewhere/a%b.profraw"),
        reason: "one\r\ntwo".to_string(),
    };
    assert_eq!(
        annotation(&left),
        "::warning title=coverage::profile left out as unreadable: /elsewhere/a%25b.profraw: one%0D%0Atwo"
    );
    let one = summary_note(std::slice::from_ref(&left)).unwrap();
    assert_eq!(
        one,
        "its figures exclude 1 profile, left out as unreadable: /elsewhere/a%b.profraw"
    );
}

/// Every merge prints one line of its counts, so that a clean run shows the merge as well as one
/// that left a profile out (the Founder's condition 6 on TASKS item 349).
#[test]
fn every_merge_prints_one_line_of_its_counts() {
    assert_eq!(
        merge_line(3, 0),
        "profile merge: 3 profiles merged, 0 left out as unreadable, of 3 profiles given"
    );
    assert_eq!(
        merge_line(5, 2),
        "profile merge: 3 profiles merged, 2 left out as unreadable, of 5 profiles given"
    );
    assert_eq!(
        merge_line(1, 0),
        "profile merge: 1 profile merged, 0 left out as unreadable, of 1 profile given"
    );
    assert_eq!(
        failure_line("exit status: 1", 2),
        "profile merge: failed (exit status: 1), with every input unreadable or another error, of 2 profiles given"
    );
}

#[test]
fn the_profiles_given_are_counted_from_the_arguments() {
    let p = profiles();
    let list = p.dir.join("inputs.txt");
    fs::write(&list, "a.profraw\n\n2,b.profraw\n").unwrap();
    let args = |given: &[&str]| -> Vec<OsString> { given.iter().map(OsString::from).collect() };
    let plain = args(&[
        "-o",
        "out.profdata",
        "a.profraw",
        "--sparse",
        "b.profraw",
        "--num-threads",
        "4",
        "--weighted-input=2,c.profraw",
        "-r",
        "remap.txt",
        "--output=x.profdata",
        "-j",
        "2",
    ]);
    assert_eq!(inputs_given(&plain), 3);
    let list_given = list.to_str().unwrap();
    let mut listed = plain.clone();
    listed.extend(args(&["--input-files", list_given]));
    assert_eq!(inputs_given(&listed), 5);
    assert_eq!(
        inputs_given(&args(&[&format!("--input-files={list_given}")])),
        2
    );
    assert_eq!(inputs_given(&args(&["-f", list_given, "d.profraw"])), 3);
    assert_eq!(
        inputs_given(&args(&["--input-files", "/nonexistent/list.txt"])),
        0
    );
    assert_eq!(inputs_given(&args(&["-o", "out"])), 0);
}
