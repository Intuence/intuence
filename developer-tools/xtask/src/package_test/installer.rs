//! Where the Windows job of `package.yml` takes QEMU's installer from (TASKS item 480).
//!
//! The file is 199 MB, and one volunteer's site has it. GitHub's cache for this repository keeps it, so that the site is
//! asked only when the cache doesn't have it. What has to hold, wherever the file came from:
//!
//! - **It runs only with its size and both of its digests.** A file from the cache that lacks one of them ends the job,
//!   and nothing is fetched in its place.
//! - **The cache is asked for the file by its name and its SHA-512,** and written on `main` alone, once the script has
//!   passed.
//!
//! The script is run whole, by bash, as the job has it. [`STAND_INS`] is read by that bash before the script: it has
//! functions in the place of `curl` and of the programs that look at a file. So no test asks the network, and the
//! made-up installer says itself which size and which digests it has. **That the real programs work out a digest
//! rightly isn't shown here.** The job shows it on Windows, each time.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use crate::repo_root;

/// The script that the job runs.
const SCRIPT: &str = ".github/ci/install-qemu-windows.sh";
/// The folder of the workflows, and the one that has the job.
const WORKFLOWS: &str = ".github/workflows";
const WORKFLOW: &str = "package.yml";

/// GitHub's own action, at the commit that its tag v6.1.0 names.
const ACTION: &str = "55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0";

/// What bash reads before the script. The made-up installer has its size and digests in lines of its own. It is put into
/// its place by a program of this shell's and not by the test, since a file that another thread of the test still has
/// open for writing can't be started on Linux.
const STAND_INS: &str = r#"
says() { sed -n "s/^# $1=//p" "$2"; }
cygpath() { printf '%s\n' "$2"; }
stat() { says size "$3"; }
checks() {
  local digest file
  read -r digest file
  if [ "$(says "$1" "${file#\*}")" = "$digest" ]; then echo "made up: OK"; else echo "made up: FAILED"; return 1; fi
}
sha512sum() { checks sha512; }
sha256sum() { checks sha256; }
sleep() { :; }
curl() {
  echo "$*" >> "$TOLD/asked"
  [ "$ANSWERS" = yes ] || return 28
  while [ "$1" != --output ]; do shift; done
  cp "$MADE_UP" "$2"
  chmod +x "$2"
}
if [ "$CACHED" = yes ]; then
  cp "$MADE_UP" "$RUNNER_TEMP/$NAME"
  chmod +x "$RUNNER_TEMP/$NAME"
fi
"#;

/// The value that the script gives the variable `name`, which it does once.
fn value(script: &str, name: &str) -> String {
    let begins = format!("{name}=");
    let found: Vec<&str> = script
        .lines()
        .filter_map(|line| line.strip_prefix(begins.as_str()))
        .collect();
    assert_eq!(found.len(), 1, "{SCRIPT} gives {name} once: {found:?}");
    found[0].to_owned()
}

/// Where the file is when the job begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    /// GitHub's cache had it.
    Cache,
    /// The cache didn't have it, and its site has.
    Site,
    /// The cache didn't have it, and its site doesn't send it.
    Nowhere,
}

/// What came of the script.
struct Came {
    /// The arguments with which the installer ran, if it ran.
    ran: Option<String>,
    /// How often `curl` was asked for something, and for what.
    asked: Vec<String>,
    status: Option<i32>,
    said: String,
}

/// Runs the script. The made-up installer has the size and the digests that the script asks for, but for the one that
/// `wrong` names.
fn run(way: Way, wrong: Option<&str>) -> Came {
    let script = fs::read_to_string(repo_root().join(SCRIPT)).expect("the script");
    let folder: PathBuf = std::env::temp_dir().join(format!(
        "intuence-installer-{}-{way:?}-{}",
        std::process::id(),
        wrong.unwrap_or("right")
    ));
    let runner_temp = folder.join("runner-temp");
    fs::create_dir_all(&runner_temp).expect("a folder for the test");
    let mut made_up = "#!/bin/sh\n".to_owned();
    for name in ["size", "sha512", "sha256"] {
        let right = value(&script, name);
        let has = if wrong == Some(name) {
            // The last digit is another one.
            let (rest, last) = right.split_at(right.len() - 1);
            format!("{rest}{}", if last == "0" { "1" } else { "0" })
        } else {
            right
        };
        made_up += &format!("# {name}={has}\n");
    }
    made_up += "echo \"$*\" > \"$TOLD/ran\"\n";
    let made_up_at = folder.join("made-up");
    let stand_ins = folder.join("stand-ins.sh");
    fs::write(&made_up_at, made_up).expect("the made-up installer");
    fs::write(&stand_ins, STAND_INS).expect("the stand-ins");
    let yes = |it: bool| if it { "yes" } else { "no" };
    let done = Command::new("bash")
        .arg(repo_root().join(SCRIPT))
        .env_clear()
        .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
        .env("BASH_ENV", &stand_ins)
        .env("RUNNER_TEMP", &runner_temp)
        .env("TOLD", &folder)
        .env("NAME", value(&script, "name"))
        .env("MADE_UP", &made_up_at)
        .env("CACHED", yes(way == Way::Cache))
        .env("ANSWERS", yes(way != Way::Nowhere))
        .stdin(Stdio::null())
        .output()
        .expect("bash");
    let told = |name: &str| fs::read_to_string(folder.join(name)).ok();
    let came = Came {
        ran: told("ran").map(|words| words.trim_end().to_owned()),
        asked: told("asked")
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect(),
        status: done.status.code(),
        said: format!(
            "{}{}",
            String::from_utf8_lossy(&done.stdout),
            String::from_utf8_lossy(&done.stderr)
        ),
    };
    fs::remove_dir_all(&folder).expect("the test's own folder goes");
    came
}

/// Where the script says that the file came from.
fn origin(way: Way) -> String {
    let script = fs::read_to_string(repo_root().join(SCRIPT)).expect("the script");
    match way {
        Way::Cache => "GitHub's cache for this repository".to_owned(),
        Way::Site | Way::Nowhere => {
            format!(
                "https://qemu.weilnetz.de/w64/2026/{}",
                value(&script, "name")
            )
        }
    }
}

#[test]
fn it_runs_with_its_size_and_both_digests_wherever_it_came_from() {
    for way in [Way::Cache, Way::Site] {
        let came = run(way, None);
        assert_eq!(came.ran.as_deref(), Some("/S"), "{way:?}: {}", came.said);
        assert!(
            came.said
                .contains(&format!(" bytes, from {}\n", origin(way))),
            "{way:?}: {}",
            came.said
        );
        // It is asked once, for the one address, and only if the cache had nothing.
        let asked = if way == Way::Site { 1 } else { 0 };
        assert_eq!(came.asked.len(), asked, "{way:?}: {:?}", came.asked);
        for words in came.asked {
            assert!(words.ends_with(&origin(way)), "{words}");
        }
    }
}

#[test]
fn it_never_runs_with_another_size_or_digest_and_nothing_is_fetched_in_its_place() {
    for way in [Way::Cache, Way::Site] {
        for (wrong, words) in [
            ("size", "does not have the "),
            ("sha512", "does not have its SHA-512"),
            ("sha256", "does not have its SHA-256"),
        ] {
            let came = run(way, Some(wrong));
            assert_eq!(came.ran, None, "{way:?}, another {wrong}: {}", came.said);
            assert_eq!(came.status, Some(1), "{way:?}, another {wrong}");
            let named = format!(" from {} {words}", origin(way));
            assert!(
                came.said.contains("::error::install-qemu-windows: ") && came.said.contains(&named),
                "{way:?}, another {wrong}: {}",
                came.said
            );
            let asked = if way == Way::Site { 1 } else { 0 };
            assert_eq!(came.asked.len(), asked, "{way:?}, another {wrong}");
        }
    }
}

#[test]
fn a_site_that_does_not_send_it_ends_the_job_with_curls_own_status() {
    let came = run(Way::Nowhere, None);
    assert_eq!(came.ran, None, "{}", came.said);
    assert_eq!((came.status, came.asked.len()), (Some(28), 1));
}

/// The three steps, word for word: the cache by the script's own name and digest, the script, and the cache again, on
/// `main` alone. No other step of any workflow uses a cache.
#[test]
fn the_cache_has_it_by_name_and_digest_and_is_written_on_main_alone() {
    let script = fs::read_to_string(repo_root().join(SCRIPT)).expect("the script");
    let name = value(&script, "name");
    let with = format!(
        "        with:\n          path: ${{{{ runner.temp }}}}/{name}\n          key: {name}-{}\n",
        value(&script, "sha512")
    );
    let steps = format!(
        "      - name: Take QEMU's installer from GitHub's cache
        id: installer
        uses: actions/cache/restore@{ACTION}
{with}      - name: Install QEMU, as START-HERE.txt says
        run: bash {SCRIPT}
      - name: Keep QEMU's installer in GitHub's cache
        if: github.ref == 'refs/heads/main' && steps.installer.outputs.cache-hit != 'true'
        uses: actions/cache/save@{ACTION}
{with}"
    );
    let mut uses = Vec::new();
    for entry in fs::read_dir(repo_root().join(WORKFLOWS)).expect("the workflows") {
        let path = entry.expect("an entry").path();
        let text = fs::read_to_string(&path).expect("a workflow");
        let file = path
            .file_name()
            .expect("a name")
            .to_string_lossy()
            .into_owned();
        if file == WORKFLOW {
            assert_eq!(
                text.matches(steps.as_str()).count(),
                1,
                "{WORKFLOW}'s steps are not these:\n{steps}"
            );
        }
        uses.extend(
            text.lines()
                .filter(|line| {
                    let line = line.trim_start().trim_start_matches("- ");
                    line.starts_with("uses:") && line.contains("cache")
                })
                .map(|line| format!("{file}: {}", line.trim())),
        );
    }
    uses.sort();
    assert_eq!(
        uses,
        [
            format!("{WORKFLOW}: uses: actions/cache/restore@{ACTION}"),
            format!("{WORKFLOW}: uses: actions/cache/save@{ACTION}"),
        ]
    );
}
