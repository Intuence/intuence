//! TASKS item 444: the package's kernel once more, for our own tests alone (ADR-0021 Amendment 2).
//!
//! **Why it exists.** The package's kernel closes its record at the checks' last line, so that nothing a person typed can
//! come into it. A line that breaks that rule is then not in the record, and no test of the package's own kernel could
//! see it. This build is that kernel with one more flag, `--cfg intuence_open_record` ([`CFG`]), and differs from it in two
//! things: its record stays open, and it says how long and how deep its last steps went. It goes into `target/open-record`
//! ([`target`]), and `toolchain::open_record_config` alone gives it both flags.
//!
//! **What a boot of it is held to** ([`check_behind`]): each line behind the checks' last line has to be of a form that
//! stands in [`BEHIND`], or [`SCREEN`], and each comes once. Any other is a failure by name, whatever is in it. The forms
//! were written from the kernel's source before the first such boot, and not from a record: a list written from a record
//! would accept whatever stood there. The first boot refused [`SCREEN`], which that list lacked (2026-12-31). So the source
//! was read once more, for all that a good start writes there: it is these, and nothing else.
//!
//! **A slow computer can make a right kernel red here, on purpose.** Where the screen isn't back a second after the program's
//! end, or a processor answers late, the kernel says so in lines of its own, or in other words of [`SCREEN`]'s. None is on a
//! list, since none has come yet, and a person should read the first one (the Founder session, 2026-12-31).
//!
//! **How deep giving a program up goes** ([`depth`]) is said by the checks, before their last line. Behind it no program is
//! given up in a good start: the one that a person types into has run, and ended by itself.
//!
//! **In a second boot somebody leaves the program with the secure attention key** ([`left`]), which has two lines of its own.
//!
//! **A third one gives that very program up** ([`kept`]): without a keyboard's controller the kernel keeps it from
//! starting, as a tester's kernel does. Its one line behind the last one says how deep that went. A form is known for a
//! named start, and never for every start (the Chief Security Architect session, 2026-12-31).
//!
//! **Nobody else gets it.** F1 (`bench::gate`) holds the flag's name to [`FILES`]. F2 (`reproducible::gate`) keeps its
//! text, "open record build" ([`MARKER`]), out of every ordinary image, and [`build`] shows that it is in this one. A
//! package that would hold it isn't made (`package`; TASKS item 479). Clippy runs on the build each time it is made, since
//! no other command compiles its own lines.

use std::path::PathBuf;

use framekernel::report::CHECKS_ENDED_LINE;

use crate::ring3::Medium;
use crate::settings::Settings;
use crate::{
    Completed, Result, Scenario, alpha, first_program, read_file, run_scenario, stack_overflow,
    toolchain, typed_start,
};

/// The text every line of this build's own holds, and no other image may (F2).
pub(crate) const MARKER: &[u8] = b"open record build";

/// The flag's name, which only [`FILES`] may hold (F1).
pub(crate) const CFG: &str = "intuence_open_record";

/// The files that may name the flag, each for a reason (F1).
pub(crate) const FILES: &[(&str, &str)] = &[
    ("Cargo.toml", "the flag's check-cfg declaration"),
    (
        "framekernel/src/alpha.rs",
        "the line that says what this build is",
    ),
    (
        "framekernel/src/kernel.rs",
        "that this line comes before the first check",
    ),
    (
        "framekernel/src/console.rs",
        "that the record stays open behind the checks' last line",
    ),
    (
        "framekernel/src/first_file/run/typing.rs",
        "how long the last steps took, and what the program held",
    ),
    (
        "framekernel/src/launch/given_up.rs",
        "how deep giving the program up went",
    ),
    (
        "developer-tools/xtask/src/toolchain.rs",
        "the one place the flag is given",
    ),
    ("developer-tools/xtask/src/open_record.rs", "this module"),
];

/// The function that gives the flag, which only [`CONFIG_FILES`] may name (F1): a build that called it would carry the
/// flag without naming it.
pub(crate) const CONFIG_FN: &str = "open_record_config";

/// The files that may name [`CONFIG_FN`].
pub(crate) const CONFIG_FILES: &[(&str, &str)] = &[
    ("developer-tools/xtask/src/toolchain.rs", "its definition"),
    ("developer-tools/xtask/src/open_record.rs", "its one caller"),
];

/// Where a number may stand in a form.
const NUMBER: &str = "{}";

/// The forms of this build's own lines behind the checks' last line, beside those of [`typed_start::ENDS`], which the
/// package's kernel has too.
const BEHIND: [&str; 2] = [
    "intuence-kernel: alpha: open record build: {} ms from the last line about the checks to the start, {} ms from the program's end to the last page and {} ms to the line on its memory",
    "intuence-kernel: alpha: open record build: ready it held {} bytes of the heap, {} frames, {} kernel stacks and {} bytes that pay for processes; {} bytes of the heap, {} frames, {} kernel stacks and {} bytes that pay for processes came free",
];

/// The form of this build's line on how deep giving a program up went, for each one that a kernel thread gives up.
const GIVEN_UP: &str = "intuence-kernel: alpha: open record build: giving a program up took {} of {} bytes of stack, below the thread's own frame";

/// The most bytes of stack that this may take: half of what a thread has.
const DEEPEST: u64 = 8 * 1024;

/// The one line of another part of the kernel that comes there in every start, once, as the program that had the screen
/// ends (`framekernel::display`). Its number is the program's process. The package's kernel keeps it back
/// (`framekernel::after_the_checks`).
const SCREEN: &str = "intuence-kernel: display: process {} ended; the console has the screen again";

/// All forms that a line behind the checks' last line may have in a start whose program ended by itself, beside
/// [`typed_start::ENDS`].
const KNOWN: [&str; 3] = [BEHIND[0], BEHIND[1], SCREEN];

/// The two forms of a start whose program is left with the secure attention key, beside [`typed_start::TAKEN_BACK`], once
/// each: the screen's, in the words of that end, and the keyboard's own. Both numbers are the program's process, and
/// neither line names a key.
const LEFT: [&str; 2] = [
    "intuence-kernel: display: process {} was escaped from with the secure attention key; the console has the screen again",
    "intuence-kernel: keyboard: the secure attention key: process {}'s loan ended, and it is lent nothing more in this boot",
];

/// This build's first line, which says before the first check what it is.
const SAYS_SO: &str = "intuence-kernel: alpha: open record build: for tests alone";

/// What the typed start of this build goes by: its own lines are no part of the program's.
const BY: typed_start::By = typed_start::By {
    own: is_own,
    ..typed_start::By::PACKAGE
};

/// The same for the start whose program is left with the secure attention key.
const LEFT_BY: typed_start::By = typed_start::By {
    own: is_left_s_own,
    leaving: typed_start::Leaving::Attention,
    ..typed_start::By::PACKAGE
};

/// Where this build goes, apart from every other build.
pub(crate) fn target() -> PathBuf {
    crate::target_dir().join("open-record")
}

/// `cargo xtask boot-open-record`: the build and its three boots, two on the package's machine, whose program is left in
/// two ways, and one on that machine without its keyboard's controller. Each is read on behind its last line, as the alpha's
/// own are, so that a line that comes late is seen too.
pub(crate) fn boot(base: &Settings) -> Result {
    let kernel = build()?;
    let package = base.of_the_package();
    run_scenario(&scenario(&package), &kernel, &package, None)
        .map_err(|e| format!("boot-open-record: {e}"))?;
    run_scenario(&left(&package), &kernel, &package, None)
        .map_err(|e| format!("boot-open-record: {e}"))?;
    let silent = alpha::without_a_keyboard(&package);
    run_scenario(&kept(&silent), &kernel, &silent, None)
        .map_err(|e| format!("boot-open-record: {e}"))?;
    println!(
        "xtask: boot-open-record passed: a word was typed into the program behind the checks, and two Escs ended it, and once the secure attention key took the screen back from it; with the record open, each line behind the checks' last line was of a known form, and what was typed stands nowhere in the record; and without a keyboard's controller the program was given up, with no line there but the one on how deep that went"
    );
    Ok(())
}

/// The package's own boot with its program typed into, up to the last of this build's own lines.
fn scenario(settings: &Settings) -> Scenario {
    let mut scenario = alpha::with_its_program(alpha::scenario(settings), BY);
    scenario.markers.push(begins(BEHIND[1]).into());
    Scenario {
        label: "the package's kernel with its record open",
        check: Some(check),
        built: Some(target()),
        ..scenario
    }
}

/// The start whose program is left with the secure attention key ([`alpha::taken_back`]), with this kernel.
fn left(settings: &Settings) -> Scenario {
    Scenario {
        label: "the package's kernel with its record open, whose program is left with the secure attention key",
        check: Some(check_left),
        built: Some(target()),
        ..alpha::with_its_program(alpha::scenario(settings), LEFT_BY)
    }
}

/// The whole boot of [`left`]: all that the package's own is held to, that this kernel says what it is, and the lines
/// behind the checks' last line, which are that start's own four.
fn check_left(done: &Completed, settings: &Settings) -> Result {
    alpha::check_with(done, settings, LEFT_BY)?;
    says_what_it_is(&done.serial)?;
    check_lines(&done.serial, &LEFT, &typed_start::TAKEN_BACK)?;
    left_by_one_process(behind(&done.serial))
}

/// The start that keeps the program from starting ([`alpha::kept_from_starting`]), with this kernel, up to its line on how
/// deep giving the program up went. On a slow computer that comes late behind the last page.
fn kept(settings: &Settings) -> Scenario {
    let mut scenario = alpha::kept_from_starting(settings);
    scenario.markers.push(begins(GIVEN_UP).into());
    Scenario {
        label: "the package's kernel with its record open, which keeps the program from starting",
        check: Some(check_kept),
        built: Some(target()),
        ..scenario
    }
}

/// The whole boot: all that the package's own is held to, that this kernel says what it is, the lines behind the checks'
/// last line and what they say of the program's memory, and how deep giving a program up went.
fn check(done: &Completed, settings: &Settings) -> Result {
    alpha::check_with(done, settings, BY)?;
    says_what_it_is(&done.serial)?;
    check_behind(&done.serial)?;
    all_came_free(behind(&done.serial), typed_start::holds(&done.serial)?)?;
    println!(
        "xtask: boot-open-record: in ms: from the last line about the checks to the start, from the program's end to the last page, and to the line on its memory: {:?}",
        numbers_of(behind(&done.serial), BEHIND[0])?
    );
    println!(
        "xtask: boot-open-record: giving a program up took {} bytes of stack at the most",
        depth(before(&done.serial))?
    );
    Ok(())
}

/// The whole boot of [`kept`]: all that the package's own is held to before the checks' last line, that this kernel says
/// what it is, and one line behind that last one, on how deep giving the typing program up went.
fn check_kept(done: &Completed, settings: &Settings) -> Result {
    alpha::pages_of_a_kept_start(done, settings)?;
    says_what_it_is(&done.serial)?;
    check_lines(&done.serial, &[GIVEN_UP], &[])?;
    println!(
        "xtask: boot-open-record: giving the program up that a person types into took {} bytes of stack",
        depth(behind(&done.serial))?
    );
    Ok(())
}

/// Fails unless the kernel said once that it is for tests alone.
fn says_what_it_is(record: &str) -> Result {
    match record.lines().filter(|line| *line == SAYS_SO).count() {
        1 => Ok(()),
        count => Err(format!(
            "the kernel said {count} times, and not once, that it is for tests alone: {SAYS_SO:?}"
        )),
    }
}

/// What stands before the checks' last line in `record`: all of it, if that line isn't there.
fn before(record: &str) -> &str {
    record
        .split_once(CHECKS_ENDED_LINE)
        .map_or(record, |(before, _)| before)
}

/// What stands behind the checks' last line in `record`: nothing, if that line isn't there.
fn behind(record: &str) -> &str {
    record
        .split_once(CHECKS_ENDED_LINE)
        .map_or("", |(_, behind)| behind)
}

/// The most bytes of stack that giving a program up took, by the lines of `part`, a part of a record. Fails without such a
/// line, and over [`DEEPEST`].
fn depth(part: &str) -> Result<u64> {
    let deepest = part
        .lines()
        .filter_map(|line| numbers_in(line.trim_end_matches('\r'), GIVEN_UP))
        .filter_map(|numbers| numbers.first().copied())
        .max();
    match deepest {
        Some(deepest) if deepest > DEEPEST => Err(format!(
            "giving a program up took {deepest} bytes of stack, and {DEEPEST} is the most that it may (TASKS item 444)"
        )),
        Some(deepest) => Ok(deepest),
        None => Err(format!(
            "no line there says how deep giving a program up went: {GIVEN_UP:?}"
        )),
    }
}

/// Whether `line` is of a form of [`KNOWN`].
fn is_own(line: &str) -> bool {
    KNOWN.iter().any(|form| is_of_the_form(line, form))
}

/// Whether `line` is of a form of [`LEFT`].
fn is_left_s_own(line: &str) -> bool {
    LEFT.iter().any(|form| is_of_the_form(line, form))
}

/// Runs Clippy on the build, builds and packs it, and returns the signed image. Fails unless it holds [`MARKER`] (F2's
/// control), and unless it is the package's kernel in the rest: it knows the program that the package's medium has, and
/// has no code for the runs that only our own boots make.
pub(crate) fn build() -> Result<Vec<u8>> {
    let config = toolchain::open_record_config()?;
    stack_overflow::clippy_with(&target(), config.clone())?;
    let unsigned = stack_overflow::build_unsigned_with(&target(), &config, MARKER)?;
    let image = read_file(&unsigned)?;
    let what = "the kernel whose record stays open";
    first_program::check_known(Medium::Package, what, &image)?;
    first_program::check_runs(what, &image, false)?;
    let (trusted, _) = crate::test_keys()?;
    crate::sign_kernel(&unsigned, &trusted, "KERNEL.open-record.VNBF")
}

/// Fails unless each line of `record` behind the checks' last line is one of [`typed_start::ENDS`] or of a form of
/// [`KNOWN`], and unless each of the forms came once. The order of the three ends is for the caller, and that of the
/// others isn't fixed: two threads write them.
pub(crate) fn check_behind(record: &str) -> Result {
    check_lines(record, &KNOWN, &typed_start::ENDS)
}

/// Fails unless each line of `record` behind the checks' last line is one of `program`'s or of one of `forms`, and unless
/// each of the forms came once.
fn check_lines(record: &str, forms: &[&str], program: &[&str]) -> Result {
    let mut lines = record
        .lines()
        .map(|line| line.trim_end_matches('\r'))
        .skip_while(|line| *line != CHECKS_ENDED_LINE);
    if lines.next().is_none() {
        return Err(format!(
            "the record has no line {CHECKS_ENDED_LINE:?}, so nothing can stand behind it"
        ));
    }
    let mut came = vec![0_u32; forms.len()];
    for line in lines.filter(|line| !line.is_empty()) {
        let form = forms.iter().position(|form| is_of_the_form(line, form));
        match form.and_then(|at| came.get_mut(at)) {
            Some(count) => *count += 1,
            None if program.contains(&line) => {}
            None => {
                return Err(format!(
                    "behind the checks' last line stands a line of no known form (TASKS item 444): {line:?}"
                ));
            }
        }
    }
    match forms.iter().zip(came).find(|(_, count)| *count != 1) {
        Some((form, count)) => Err(format!(
            "behind the checks' last line a line of this form came {count} times, and not once: {form:?}"
        )),
        None => Ok(()),
    }
}

/// Whether `line` is of `form` ([`numbers_in`]).
fn is_of_the_form(line: &str, form: &str) -> bool {
    numbers_in(line, form).is_some()
}

/// The numbers of `line`, if it is `form` with a decimal number of 64 bits at most at each [`NUMBER`], and nothing else
/// before, between or behind.
fn numbers_in(line: &str, form: &str) -> Option<Vec<u64>> {
    let mut parts = form.split(NUMBER);
    let mut rest = line.strip_prefix(parts.next()?)?;
    let mut numbers = Vec::new();
    for part in parts {
        let end = rest
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest.len());
        numbers.push(rest[..end].parse().ok()?);
        rest = rest[end..].strip_prefix(part)?;
    }
    rest.is_empty().then_some(numbers)
}

/// The numbers of the one line of `part`, a part of a record, that is of `form`.
fn numbers_of(part: &str, form: &str) -> Result<Vec<u64>> {
    let mut lines = part
        .lines()
        .filter_map(|line| numbers_in(line.trim_end_matches('\r'), form));
    match (lines.next(), lines.next()) {
        (Some(numbers), None) => Ok(numbers),
        _ => Err(format!(
            "the record doesn't have one line of this form there: {form:?}"
        )),
    }
}

/// Fails unless the line behind the checks' last one says of `held`, which the record has of the ready program before the
/// verdict, that this is what it held, and that all of it came free. The kernel compares its counts itself, and says "all its
/// memory is free again" by that. This is a second look at the same counts.
fn all_came_free(behind: &str, held: [i64; 4]) -> Result {
    let counts = numbers_of(behind, BEHIND[1])?;
    let held: Vec<u64> = held.iter().map(|count| count.unsigned_abs()).collect();
    if counts == [held.as_slice(), held.as_slice()].concat() {
        return Ok(());
    }
    Err(format!(
        "before the verdict the ready program held {held:?}, and behind the checks' last line stand, for what it held and for what came free, {counts:?}"
    ))
}

/// Fails unless both lines of [`LEFT`] behind the checks' last one name the same process.
fn left_by_one_process(behind: &str) -> Result {
    let [screen, keys] = LEFT.map(|form| numbers_of(behind, form));
    let (screen, keys) = (screen?, keys?);
    if screen == keys {
        return Ok(());
    }
    Err(format!(
        "the screen was taken back from process {screen:?}, and the keyboard from {keys:?}"
    ))
}

/// What `form` has before its first number.
fn begins(form: &str) -> &str {
    form.split_once(NUMBER).map_or(form, |(begins, _)| begins)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A line of `form` with `number` at each place.
    fn with(form: &str, number: &str) -> String {
        form.replace(NUMBER, number)
    }

    /// The end of a record of this build: `lines` behind the checks' last line.
    fn record(lines: &[String]) -> String {
        format!(
            "intuence-kernel: before it\n{CHECKS_ENDED_LINE}\n{}\n",
            lines.join("\n")
        )
    }

    /// The lines of a good start, in the order in which the kernel writes them when nothing overtakes anything.
    fn good() -> Vec<String> {
        let [started, ended, freed] = typed_start::ENDS.map(String::from);
        let [times, held, screen] = KNOWN.map(|form| with(form, "4096"));
        vec![started, screen, ended, freed, times, held]
    }

    /// Every line of a good start is known, in any order and with the UART's line ends, and what stands before the
    /// checks' last line is no matter of this check.
    #[test]
    fn a_good_start_s_lines_are_all_known() {
        assert_eq!(check_behind(&record(&good())), Ok(()));
        let mut turned = good();
        turned.reverse();
        assert_eq!(check_behind(&record(&turned)), Ok(()));
        let with_returns = record(&good()).replace('\n', "\r\n");
        assert_eq!(check_behind(&with_returns), Ok(()));
        let largest = KNOWN.map(|form| with(form, &u64::MAX.to_string()));
        assert_eq!(check_behind(&record(&largest)), Ok(()));
    }

    /// Any other line is refused and told, wherever it stands: one with a key's number, one with the typed word, one that
    /// is known but for a sign more, and a known one that lacks its number. A line of the package's own list with a word
    /// behind it is another line.
    #[test]
    fn a_line_of_no_known_form_is_refused_and_told() {
        for wrong in [
            "intuence-kernel: keyboard: key 16 came".to_owned(),
            "quartz".into(),
            format!("{} q", typed_start::STARTED),
            format!(" {}", typed_start::STARTED),
            with(BEHIND[1], "0x71"),
            with(BEHIND[1], ""),
            with(BEHIND[1], "-1"),
            // More than 64 bits hold.
            with(BEHIND[1], &"9".repeat(20)),
            format!("{}.", with(BEHIND[1], "4")),
            // Known, but not here.
            with(GIVEN_UP, "1672"),
            with(BEHIND[0], "4").replace(" ms to", " ms, q, to"),
            with(SCREEN, "quartz"),
            with(SCREEN, "4").replace("ended", "gave it back"),
            format!("{} q", with(SCREEN, "4")),
        ] {
            for at in 0..=good().len() {
                let mut lines = good();
                lines.insert(at, wrong.clone());
                let refused = check_behind(&record(&lines)).unwrap_err();
                assert!(refused.contains("of no known form"), "{refused}");
                assert!(refused.ends_with(&format!("{wrong:?}")), "{refused}");
            }
        }
    }

    /// The screen's line is the kernel's own, word for word: from the parts of which its source makes it, and as the
    /// kernel's test of what its record keeps back has it whole.
    #[test]
    fn the_screen_s_line_is_the_kernel_s() {
        let display = include_str!("../../../framekernel/src/display.rs");
        let (begins, ends) = (
            "intuence-kernel: display: ",
            "the console has the screen again",
        );
        for part in [
            format!("const LINE: &str = {begins:?};"),
            format!("const SCREEN_AGAIN: &str = {ends:?};"),
            "format_args!(\"{LINE}process {process} {did}; {SCREEN_AGAIN}\")".into(),
        ] {
            assert_eq!(display.matches(&part).count(), 1, "{part}");
        }
        assert_eq!(SCREEN, format!("{begins}process {NUMBER} ended; {ends}"));
        let kept_back = include_str!("../../../framekernel/src/after_the_checks.rs");
        assert!(kept_back.contains(&format!("\"{}\\n\"", with(SCREEN, "416"))));
    }

    /// Each of these lines has to be there, once: a build that lost one of its own would show less than its name says. And a
    /// record without the checks' last line has nothing behind it to look at.
    #[test]
    fn each_line_of_this_build_comes_once() {
        for form in KNOWN {
            let own = with(form, "4096");
            let less: Vec<String> = good().into_iter().filter(|line| *line != own).collect();
            let refused = check_behind(&record(&less)).unwrap_err();
            assert!(refused.contains("came 0 times"), "{refused}");
            assert!(refused.ends_with(&format!("{form:?}")), "{refused}");
            let twice = [good(), vec![own]].concat();
            let refused = check_behind(&record(&twice)).unwrap_err();
            assert!(refused.contains("came 2 times"), "{refused}");
        }
        let cut = record(&good()).replace(CHECKS_ENDED_LINE, "the checks");
        assert!(check_behind(&cut).unwrap_err().contains("has no line"));
    }

    /// All eight counts have to be right: a start in which one of them differs is refused, whatever the kernel says of the
    /// memory, be it what the program held or what came free. They are this start's own, and no other line's.
    #[test]
    fn what_the_program_held_has_to_come_free() {
        let held = [262_512, 1_212, 0, 12_244_256];
        let line = |counts: [i64; 8]| {
            let line = counts.iter().fold(BEHIND[1].to_string(), |line, count| {
                line.replacen(NUMBER, &count.to_string(), 1)
            });
            format!("\r\n{}\r\n{line}\r\n", typed_start::ENDS[2])
        };
        let [heap, frames, stacks, pays] = held;
        let right = [heap, frames, stacks, pays, heap, frames, stacks, pays];
        assert_eq!(all_came_free(&line(right), held), Ok(()));
        for at in 0..8 {
            let mut wrong = right;
            wrong[at] += 1;
            let said = all_came_free(&line(wrong), held).unwrap_err();
            assert!(
                said.starts_with(
                    "before the verdict the ready program held [262512, 1212, 0, 12244256]"
                ),
                "{said}"
            );
        }
        // The same counts in the record's two places, and not what the program held.
        let other = held.map(|count| count + 1);
        assert!(all_came_free(&line(right), other).is_err());
        for none in [String::new(), line(right).repeat(2)] {
            let said = all_came_free(&none, held).unwrap_err();
            assert!(
                said.starts_with("the record doesn't have one line"),
                "{said}"
            );
        }
    }

    /// The deepest of the lines before the checks' last one counts for the checks' own programs, and what stands behind it
    /// for the one that a person types into. A figure over the limit, no such line at all, and one that is no number are
    /// failures.
    #[test]
    fn the_deepest_line_of_each_part_counts() {
        let took = |bytes: &str| GIVEN_UP.replacen(NUMBER, bytes, 1).replace(NUMBER, "16384");
        let lines = |all: &[&str]| -> Vec<String> { all.iter().map(|bytes| took(bytes)).collect() };
        let record = |checks: &[&str], last: &[&str]| {
            format!(
                "{}\r\n{CHECKS_ENDED_LINE}\r\n{}\r\n",
                lines(checks).join("\r\n"),
                lines(last).join("\r\n")
            )
        };
        let good = record(&["1600", "1672", "1608"], &["1840"]);
        assert_eq!(
            (depth(before(&good)), depth(behind(&good))),
            (Ok(1672), Ok(1840))
        );
        let edge = record(&["8192"], &["8192"]);
        assert_eq!(
            (depth(before(&edge)), depth(behind(&edge))),
            (Ok(8192), Ok(8192))
        );
        let deep = record(&["1672", "8193"], &["8193"]);
        for part in [before(&deep), behind(&deep)] {
            let over = depth(part).unwrap_err();
            assert!(
                over.starts_with("giving a program up took 8193 bytes"),
                "{over}"
            );
        }
        // Neither part answers for the other one.
        let none = [
            before(&record(&[], &["1672"])).to_owned(),
            before(&record(&["deep"], &["1672"])).to_owned(),
            behind(&record(&["1672"], &[])).to_owned(),
            // Without the checks' last line nothing stands behind it.
            behind(&took("1672")).to_owned(),
        ];
        for part in none {
            let said = depth(&part).unwrap_err();
            assert!(said.starts_with("no line there says"), "{said}");
        }
    }

    /// Behind the last line of the start that keeps the program from starting stands the line on how deep giving it up went,
    /// once, and nothing else: none of a good start's lines, and not the one that says that there was no stack to measure
    /// on, with which the figure is missing.
    #[test]
    fn a_kept_start_has_one_line_behind_the_last_one() {
        let deep = GIVEN_UP
            .replacen(NUMBER, "1840", 1)
            .replace(NUMBER, "16384");
        let held_to = |lines: &[String]| check_lines(&record(lines), &[GIVEN_UP], &[]);
        assert_eq!(held_to(std::slice::from_ref(&deep)), Ok(()));
        assert!(held_to(&[]).unwrap_err().contains("came 0 times"));
        let twice = held_to(&[deep.clone(), deep.clone()]).unwrap_err();
        assert!(twice.contains("came 2 times"), "{twice}");
        let given_up = include_str!("../../../framekernel/src/launch/given_up.rs");
        let no_figure = "intuence-kernel: alpha: open record build: there was no stack to measure on, so the program was given up by its net";
        assert_eq!(given_up.matches(no_figure).count(), 1);
        for other in good().into_iter().chain([no_figure.into()]) {
            let refused = held_to(&[deep.clone(), other.clone()]).unwrap_err();
            assert!(refused.contains("of no known form"), "{refused}");
            assert!(refused.ends_with(&format!("{other:?}")), "{refused}");
        }
    }

    /// Behind the last line of the start that is left with the secure attention key stand that way's two lines about the
    /// program and this kernel's two, once each, and nothing of a good start's end. Both forms are the kernel's own words.
    #[test]
    fn a_start_that_is_left_with_the_attention_key_has_its_own_four_lines() {
        let [screen, keys] = LEFT.map(|form| with(form, "461"));
        let [started, taken] = typed_start::TAKEN_BACK.map(String::from);
        let good_one = [started.clone(), screen.clone(), keys.clone(), taken.clone()];
        let held_to =
            |lines: &[String]| check_lines(&record(lines), &LEFT, &typed_start::TAKEN_BACK);
        assert_eq!(held_to(&good_one), Ok(()));
        for own in [&screen, &keys] {
            let less: Vec<String> = good_one
                .iter()
                .filter(|line| *line != own)
                .cloned()
                .collect();
            assert!(held_to(&less).unwrap_err().contains("came 0 times"));
            let twice = [&good_one[..], std::slice::from_ref(own)].concat();
            assert!(held_to(&twice).unwrap_err().contains("came 2 times"));
        }
        for other in good().into_iter().filter(|line| *line != started) {
            let more = [&good_one[..], std::slice::from_ref(&other)].concat();
            let refused = held_to(&more).unwrap_err();
            assert!(refused.contains("of no known form"), "{refused}");
        }
        // Both name one process.
        let named = |screen: &str, keys: &str| {
            left_by_one_process(&format!(
                "{}\n{}\n",
                with(LEFT[0], screen),
                with(LEFT[1], keys)
            ))
        };
        assert_eq!(named("461", "461"), Ok(()));
        let two = named("461", "462").unwrap_err();
        assert!(two.contains("[461], and the keyboard from [462]"), "{two}");
        // The other start has neither of the two.
        assert!(!is_own(&screen) && !is_own(&keys));
        assert!(is_left_s_own(&screen) && is_left_s_own(&keys));
        assert!((LEFT_BY.own)(&screen) && !(BY.own)(&screen));
        let display = include_str!("../../../framekernel/src/display.rs");
        let did = "was escaped from with the secure attention key";
        assert_eq!(display.matches(&format!("\"{did}\"")).count(), 1);
        assert_eq!(LEFT[0], SCREEN.replace("ended", did));
        let keyboard = include_str!("../../../framekernel/src/kbd.rs");
        let says = "the secure attention key: process {holder}'s loan ended, and it is lent nothing more in this boot";
        assert_eq!(keyboard.matches(says).count(), 1);
        let begins = "intuence-kernel: keyboard: ";
        assert_eq!(
            LEFT[1],
            format!("{begins}{}", says.replace("{holder}", NUMBER))
        );
        assert!(keyboard.contains(&format!("\"{begins}{{line}}\"")));
    }

    /// The boots beside the first one are the package's own starts of their kind, and are read on behind their last lines.
    #[test]
    fn the_boot_that_is_left_is_the_package_s_own_with_that_way() {
        let settings = Settings::default().of_the_package();
        let (ours, package) = (
            left(&settings),
            alpha::with_its_program(alpha::scenario(&settings), LEFT_BY),
        );
        assert_eq!(ours.markers, package.markers);
        assert_eq!(ours.markers.last().unwrap(), typed_start::TAKEN_BACK[1]);
        assert_eq!(ours.failures, package.failures);
        assert_eq!((ours.quiet, ours.built), (package.quiet, Some(target())));
    }

    /// The last boot is the package's own start without a keyboard's controller, up to this build's line on how deep giving
    /// the program up went, and is read on behind it.
    #[test]
    fn the_last_boot_is_the_package_s_start_without_a_keyboard() {
        let silent = alpha::without_a_keyboard(&Settings::default().of_the_package());
        let (ours, package) = (kept(&silent), alpha::kept_from_starting(&silent));
        let (last, others) = ours.markers.split_last().unwrap();
        assert_eq!(others, package.markers);
        assert!(GIVEN_UP.starts_with(last.as_str()) && last.ends_with(" took "));
        assert_eq!(ours.failures, package.failures);
        assert_eq!(ours.quiet, package.quiet);
        assert_eq!(ours.built, Some(target()));
        assert_ne!(ours.built, package.built);
    }

    /// The boot is the package's own with its program typed into, up to the last line of this build's own, and is read on
    /// behind it.
    #[test]
    fn the_boot_waits_for_this_build_s_last_line() {
        let settings = Settings::default().of_the_package();
        let ours = scenario(&settings);
        let package = alpha::with_its_program(alpha::scenario(&settings), BY);
        let (last, others) = ours.markers.split_last().unwrap();
        assert_eq!(others, package.markers);
        assert_eq!(
            others.last().map(String::as_str),
            Some(typed_start::ENDS[2])
        );
        assert!(good().last().unwrap().starts_with(last.as_str()));
        assert!(last.ends_with(" it held "), "{last}");
        assert_eq!(ours.failures, package.failures);
        assert_eq!(ours.quiet, package.quiet);
        assert_eq!(ours.built, Some(target()));
        assert_ne!(ours.built, package.built);
    }

    /// Each form has this build's text, by which F2 and the package find it, but the screen's, which every kernel has. None
    /// has a number of its own beside those at the marked places. A line of a good start is one of the three about the
    /// program or of a known form, and never both. The first line of all has the text too, and is no form that may stand
    /// behind the last one.
    #[test]
    fn each_form_has_this_build_s_text() {
        let text = String::from_utf8_lossy(MARKER);
        for form in KNOWN.into_iter().chain([GIVEN_UP]) {
            assert_eq!(form.contains(&*text), form != SCREEN, "{form}");
            assert!(!form.contains(|c: char| c.is_ascii_digit()), "{form}");
        }
        for line in good() {
            assert_ne!(
                typed_start::ENDS.contains(&line.as_str()),
                is_own(&line),
                "{line}"
            );
        }
        assert!(SAYS_SO.contains(&*text) && !is_own(SAYS_SO));
        for line in typed_start::ENDS {
            assert!(!line.contains(&*text), "{line}");
        }
    }
}
