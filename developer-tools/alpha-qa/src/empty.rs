//! Which checks may have nothing to test in a start of the alpha's package, and why (TASKS item
//! 430; ADR-0013's Amendment 6, N5).
//!
//! A check that ran and found nothing to test is not counted as passed. The kernel has a list of
//! those that it expects, and its pages and its result go by that list. **This one is QA's own.**
//! It was written from the plan of the change, from the package's machine and from the screens'
//! page, and from neither the kernel's list nor xtask's. So a name too many or too few over there
//! shows here, and so does one here.
//!
//! A name comes onto this list, or goes, with the reason for it, and never because a start had it.

use crate::record::Record;

/// One check that may have nothing to test.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Empty {
    /// The check's name, as the verdict gives it.
    pub name: &'static str,
    /// What the record and the last page say of it in brackets.
    pub words: &'static str,
    /// Why it finds nothing in the package's machine, in QA's own words.
    pub why: &'static str,
    /// The TASKS item that gives it something to test, or none if that never comes.
    pub until: Option<u32>,
    /// Whether that depends on the processor: QEMU's software processor never has what the check
    /// is for, and a computer's own, under KVM, may have it.
    pub by_processor: bool,
}

/// The list. The first name stays on it for good. The other two are there for a time: no package
/// for testers may have one of them, and none whose machine has the keyboard's controller
/// ([`allowed`]).
///
/// "sealed image" and "program from its file" were on it too, until TASKS item 275 gave the package
/// its first program's file. Since then either of them with nothing to test is a fault, in every
/// package.
pub const LIST: &[Empty] = &[
    Empty {
        name: "IBPB at each change of process",
        words: "no such guard here",
        why: "a processor with IBPB can be told to forget which way the last program's branches went; QEMU's software processor has no such order, so there is no use of it to look for",
        until: None,
        by_processor: true,
    },
    Empty {
        name: "i8042",
        words: "not in this package yet",
        why: "the start file leaves the old keyboard controller out of the machine (i8042=off)",
        until: Some(444),
        by_processor: false,
    },
    Empty {
        name: "keyboard",
        words: "not in this package yet",
        why: "the only keyboard the system can read hangs on that controller",
        until: Some(444),
        by_processor: false,
    },
];

/// Whether a package of `version` is for testers. Only a version that ends in "dev" is not, so an
/// alpha, a release, a form that nobody knows here and a package that names none all count as one,
/// which is the stricter side.
#[must_use]
pub fn for_testers(version: &str) -> bool {
    version.rsplit(['.', '-']).next() != Some("dev")
}

/// Whether the machine of a start has the keyboard's controller, by the words that the package's own
/// start file gave QEMU. That is the list's reason for the two that are on it for a time, so it is
/// what tells a package from before TASKS item 444 from one after it. Its version doesn't, and the
/// kernel's own word is what is judged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keyboard {
    /// The machine makes one itself, or has one as a device of its own.
    There,
    /// It has none: `i8042=off`, as every start file had it until TASKS item 444, and no such
    /// device.
    Off,
    /// The words don't say it, or say it twice. Nothing is guessed then: the two may not lack a
    /// test, and the start's row says that this doesn't read.
    Unread,
}

impl Keyboard {
    /// Reads `given`, the words behind QEMU's name as the start file wrote them.
    ///
    /// QEMU's machine `q35` makes the controller unless it is told not to, and QEMU takes one as a
    /// device too (`-device i8042`). The one place or the other must give it, and never both.
    #[must_use]
    pub fn of(given: &[String]) -> Self {
        let behind = |name: &str| -> Vec<&str> {
            given
                .windows(2)
                .filter(|two| two[0] == name)
                .map(|two| two[1].as_str())
                .collect()
        };
        let [machine] = behind("-machine")[..] else {
            return Self::Unread;
        };
        let own: Vec<&str> = machine
            .split(',')
            .filter(|option| option.starts_with("i8042"))
            .collect();
        let made = match own[..] {
            [] | ["i8042=on"] => true,
            ["i8042=off"] => false,
            _ => return Self::Unread,
        };
        let devices: Vec<&str> = behind("-device")
            .into_iter()
            .filter(|device| device.contains("i8042"))
            .collect();
        match (made, &devices[..]) {
            (false, []) => Self::Off,
            (true, []) => Self::There,
            (false, [device]) if device.split(',').next() == Some("i8042") => Self::There,
            _ => Self::Unread,
        }
    }

    /// What a row says of it.
    #[must_use]
    pub const fn words(self) -> &'static str {
        match self {
            Self::There => "the start file gave QEMU a machine with the keyboard's controller",
            Self::Off => "the start file gave QEMU a machine without the keyboard's controller",
            Self::Unread => {
                "the words that the start file gave QEMU don't say whether the machine has the keyboard's controller"
            }
        }
    }
}

/// What the list asks of a package.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Package {
    /// Whether it is for testers ([`for_testers`]).
    pub testers: bool,
    /// Whether its machine has the keyboard's controller.
    pub keyboard: Keyboard,
}

impl Package {
    /// A development package from before TASKS item 444. No other may leave more checks without a
    /// test, so a rule that doesn't ask which package it is takes this one.
    pub const BEFORE_444: Self = Self {
        testers: false,
        keyboard: Keyboard::Off,
    };
}

/// The list's entry for the check `name`, or why `package` may not leave it without a test.
pub fn allowed(name: &str, package: Package) -> Result<&'static Empty, String> {
    let Some(entry) = LIST.iter().find(|entry| entry.name == name) else {
        return Err(format!(
            "{name:?} had nothing to test, and it isn't on QA's list"
        ));
    };
    let why = match (entry.until, package.keyboard) {
        (Some(item), Keyboard::Off) if package.testers => {
            format!("no package for testers may leave it so: TASKS item {item} gives it something")
        }
        (None, _) | (Some(_), Keyboard::Off) => return Ok(entry),
        (Some(_), other) => other.words().to_owned(),
    };
    Err(format!("{name:?} had nothing to test, and {why}"))
}

/// Whether the record gives `name` as a check that had nothing to test, with the one reason that
/// the list has for it, in a package that may have it.
#[must_use]
pub fn expected(record: &Record, name: &str, package: Package) -> bool {
    let rows = record.empty_rows();
    let mut its = rows.iter().filter(|row| row.name == name);
    allowed(name, package).is_ok_and(|entry| {
        its.next().is_some_and(|row| row.why == Some(entry.words)) && its.next().is_none()
    })
}

/// The reasons that a record may give where a check should have had something to test (the screens'
/// page, "The record").
pub const UNEXPECTED: [&str; 2] = [
    "something it needs is missing",
    "something it needs did not work",
];

/// What is wrong with the checks that had nothing to test in the record of any start, whatever its
/// machine lacks, or nothing. Each has one line, with the list's reason for it or one of
/// [`UNEXPECTED`], none is counted as passed, and the result has their number. **Only the list's
/// own reason makes one expected.** With any other the verdict must say "degraded", and the result
/// must not call it expected.
#[must_use]
pub fn unfit(record: &Record) -> Vec<String> {
    let Some(verdict) = record.verdict() else {
        return vec!["the record has no verdict that reads".to_owned()];
    };
    let mut problems = Vec::new();
    if !verdict.adds_up() {
        problems.push(format!(
            "of {} checks that ran, the verdict counts {} as passed and names {} that did not",
            verdict.ran,
            verdict.passed,
            verdict.named()
        ));
    }
    let said = record.result().unwrap_or_default();
    let rows = record.empty_rows();
    let mut unexpected = Vec::new();
    for (at, name) in verdict.empty.iter().enumerate() {
        if verdict.empty[..at].contains(name) {
            problems.push(format!("the verdict names {name:?} twice"));
            continue;
        }
        let whys: Vec<_> = rows.iter().filter(|r| r.name == name).collect();
        let [row] = whys[..] else {
            problems.push(format!(
                "{name:?} had nothing to test, and has {} lines in the record, not 1",
                whys.len()
            ));
            continue;
        };
        // Whichever package it is: whether the list may have it there is `allowed`'s to say.
        if expected(record, name, Package::BEFORE_444) {
            continue;
        }
        unexpected.push(name.as_str());
        if !row.why.is_some_and(|why| UNEXPECTED.contains(&why)) {
            problems.push(format!(
                "{name:?} had nothing to test for the reason {:?}, which is neither QA's list's for it nor one of {UNEXPECTED:?}",
                row.why.unwrap_or_default()
            ));
        }
    }
    if !unexpected.is_empty() && !verdict.degraded {
        problems.push(format!(
            "{unexpected:?} should have had something to test, and the verdict doesn't say \"degraded\""
        ));
    }
    if !unexpected.is_empty() && said.ends_with(crate::record::AS_EXPECTED) {
        problems.push(format!(
            "{unexpected:?} should have had something to test, and the result calls all of it expected: {said:?}"
        ));
    }
    for row in &rows {
        if !verdict.empty.iter().any(|name| name == row.name) {
            problems.push(format!(
                "a line says that {:?} had nothing to test, and the verdict doesn't name it",
                row.name
            ));
        }
    }
    let fits = match verdict.empty.len() {
        0 => !said.contains(crate::record::HAD_NOTHING),
        count => said.contains(&format!(" {count}{}", crate::record::HAD_NOTHING)),
    };
    if !fits {
        problems.push(format!(
            "the verdict names {} checks that had nothing to test, and the result is {said:?}",
            verdict.empty.len()
        ));
    }
    problems
}

/// What is wrong with the checks that had nothing to test in one start of the package's ordinary
/// machine, or nothing. Besides what every record must hold to ([`unfit`]), it must name exactly
/// the list's for `package`, each with the list's reason. `software` says that the start had QEMU's
/// software processor.
#[must_use]
pub fn problems(record: &Record, package: Package, software: bool) -> Vec<String> {
    let mut problems = unfit(record);
    let Some(verdict) = record.verdict() else {
        return problems;
    };
    if package.keyboard == Keyboard::Unread {
        problems.push(package.keyboard.words().to_owned());
    }
    for name in &verdict.empty {
        match allowed(name, package) {
            Ok(entry) if !expected(record, name, package) => problems.push(format!(
                "{name:?} must have one line with the reason {:?}",
                entry.words
            )),
            Ok(_) => {}
            Err(why) => problems.push(why),
        }
    }
    for entry in LIST {
        let must = allowed(entry.name, package).is_ok() && (software || !entry.by_processor);
        if must && !verdict.empty.iter().any(|name| name == entry.name) {
            problems.push(format!(
                "{:?} isn't named among the checks that had nothing to test, and it can have had nothing: {}",
                entry.name, entry.why
            ));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    const IBPB: &str = "IBPB at each change of process";
    const YET: &str = "not in this package yet";
    const GUARD: &str = "no such guard here";
    /// The two that left the list with TASKS item 275.
    const FROM_THE_FILE: [&str; 2] = ["sealed image", "program from its file"];

    /// A record whose verdict and result have `empty` as checks that had nothing to test, each with
    /// its line, beside one failure, of 88 checks.
    fn record(empty: &[(&str, &str)]) -> Record {
        let names: Vec<&str> = empty.iter().map(|(name, _)| *name).collect();
        let passed = 87 - empty.len();
        let list = if empty.is_empty() {
            String::new()
        } else {
            format!("; nothing to test: {}", names.join(", "))
        };
        // As the screens' page has it: a failure isn't called expected beside one that should have
        // had something to test, and the result asks for a report.
        let fault = |why: &str| UNEXPECTED.contains(&why);
        let here = empty.iter().filter(|(_, why)| !fault(why)).count();
        let had = match (empty.len(), here) {
            (0, _) => ", as expected here.".to_owned(),
            (all, here) if all == here => {
                format!(" and {all} had nothing to test, as expected here.")
            }
            (all, 0) => format!(", {all} had nothing to test. Please report it."),
            (all, here) => format!(
                ", {all} had nothing to test ({here} of them expected here). Please report it."
            ),
        };
        let mut text = format!(
            "intuence-kernel: boot verdict: degraded: {passed} of 88 proofs passed{list}; failed: speculation controls\n\
             intuence-kernel: alpha: RESULT: {passed} of 88 checks passed. 1 FAILED{had}\n"
        );
        for (name, why) in empty {
            text.push_str(&format!(
                "intuence-kernel: alpha: nothing to test: {name} ({why})\n"
            ));
        }
        Record::parse(text.as_bytes())
    }

    /// All three, as today's package has them.
    fn three() -> Vec<(&'static str, &'static str)> {
        vec![(IBPB, GUARD), ("i8042", YET), ("keyboard", YET)]
    }

    /// A package from before TASKS item 444, for testers or not. The three functions below ask for
    /// such a one. The tests of a machine that has the controller call the module's own.
    fn before_444(testers: bool) -> Package {
        Package {
            testers,
            ..Package::BEFORE_444
        }
    }

    fn problems(record: &Record, testers: bool, software: bool) -> Vec<String> {
        super::problems(record, before_444(testers), software)
    }

    fn expected(record: &Record, name: &str, testers: bool) -> bool {
        super::expected(record, name, before_444(testers))
    }

    fn whys(record: &Record, testers: bool, software: bool) -> String {
        problems(record, testers, software).join("; ")
    }

    /// `text` in the place of `old`, which must be there.
    fn changed(record: &Record, old: &str, text: &str) -> Record {
        let before = record.text();
        assert!(before.contains(old), "{old:?} is not in {before}");
        Record::parse(before.replace(old, text).as_bytes())
    }

    #[test]
    fn the_list_has_one_name_for_good_and_two_for_a_time() {
        let names: Vec<_> = LIST.iter().map(|e| (e.name, e.words, e.until)).collect();
        assert_eq!(
            names,
            [
                (IBPB, GUARD, None),
                ("i8042", YET, Some(444)),
                ("keyboard", YET, Some(444)),
            ]
        );
        for entry in LIST {
            // Each has a reason of its own, which says more than the page's words.
            assert!(entry.why.len() > entry.words.len() + 20, "{}", entry.name);
            assert_eq!(entry.by_processor, entry.until.is_none(), "{}", entry.name);
        }
    }

    #[test]
    fn only_a_dev_version_is_not_for_testers() {
        for dev in ["0.1.0-dev", "0.1.0-alpha.1.dev", "0.1.0-alpha.12.dev"] {
            assert!(!for_testers(dev), "{dev}");
        }
        for testers in [
            "0.1.0-alpha.1",
            "0.1.0-alpha.2",
            "0.1.0",
            "0.1.0-beta.1",
            "0.1.0-devel",
            "",
        ] {
            assert!(for_testers(testers), "{testers:?}");
        }
    }

    #[test]
    fn todays_three_pass_in_a_package_that_is_not_for_testers() {
        assert_eq!(whys(&record(&three()), false, true), "");
        // Another order is no fault: which check comes first is the boot's.
        let mut turned = three();
        turned.reverse();
        assert_eq!(whys(&record(&turned), false, true), "");
    }

    /// TASKS item 275: the package has a program's file, so these two have something to test. With
    /// nothing, either is refused in every package and on every processor, whatever reason the
    /// record gives. That is so for the list's own words too, as an older kernel gives them.
    #[test]
    fn the_two_that_test_a_programs_file_may_never_have_nothing() {
        for name in FROM_THE_FILE {
            for (testers, software) in [(false, true), (false, false), (true, true), (true, false)]
            {
                for why in [YET, GUARD, UNEXPECTED[0], UNEXPECTED[1]] {
                    let mut named = if testers {
                        vec![(IBPB, GUARD)]
                    } else {
                        three()
                    };
                    named.push((name, why));
                    let its = record(&named);
                    let refused = whys(&its, testers, software);
                    assert!(
                        refused.contains(&format!(
                            "{name:?} had nothing to test, and it isn't on QA's list"
                        )),
                        "{name}, {why}, for testers {testers}: {refused:?}"
                    );
                    assert!(!expected(&its, name, testers));
                    // On any machine: a reason of the list's makes no fault an expected one.
                    let any = unfit(&its).join("; ");
                    assert_eq!(
                        any.contains("neither QA's list's for it nor one of")
                            && any.contains("the result calls all of it expected"),
                        !UNEXPECTED.contains(&why),
                        "{name}, {why}: {any:?}"
                    );
                    if UNEXPECTED.contains(&why) {
                        assert_eq!(any, "", "{name}, {why}");
                        // Then the verdict must say "degraded".
                        let clean = changed(&its, "degraded: ", "");
                        assert_eq!(
                            unfit(&clean).join("; "),
                            format!(
                                "[{name:?}] should have had something to test, and the verdict doesn't say \"degraded\""
                            )
                        );
                    }
                }
            }
        }
        // Both at once, as in the last package without such a file.
        let mut five = three();
        five.extend(FROM_THE_FILE.map(|name| (name, YET)));
        for testers in [false, true] {
            let refused = whys(&record(&five), testers, true);
            assert_eq!(refused.matches("isn't on QA's list").count(), 2);
        }
    }

    #[test]
    fn a_testers_package_may_have_the_one_alone() {
        assert_eq!(whys(&record(&[(IBPB, GUARD)]), true, true), "");
        for (name, item) in [("i8042", 444), ("keyboard", 444)] {
            let why = whys(&record(&[(IBPB, GUARD), (name, YET)]), true, true);
            assert_eq!(
                why,
                format!(
                    "{name:?} had nothing to test, and no package for testers may leave it so: TASKS item {item} gives it something"
                )
            );
        }
    }

    #[test]
    fn a_check_that_is_not_on_the_list_is_refused() {
        for why in UNEXPECTED {
            let mut four = three();
            four.push(("NUMA affinities", why));
            assert_eq!(
                whys(&record(&four), false, true),
                "\"NUMA affinities\" had nothing to test, and it isn't on QA's list"
            );
            // On a machine that lacks it, that is as it must be.
            assert_eq!(unfit(&record(&four)), Vec::<String>::new());
        }
        // Also where the record gives it words of the list, on any machine.
        for why in [YET, GUARD] {
            let mut four = three();
            four.push(("NUMA affinities", why));
            assert!(whys(&record(&four), false, true).contains("isn't on QA's list"));
            let any = unfit(&record(&four)).join("; ");
            assert!(
                any.contains("neither QA's list's for it nor one of"),
                "{any}"
            );
            assert!(any.contains("the result calls all of it expected"), "{any}");
        }
    }

    /// A check of the list with another reason than the list's is never a clean one: the verdict
    /// must say "degraded", and the result may not call it expected. On any machine.
    #[test]
    fn a_reason_that_is_not_the_lists_makes_the_boot_degraded() {
        for (name, own) in three() {
            for why in UNEXPECTED {
                let mut turned = three();
                turned.retain(|(other, _)| *other != name);
                turned.push((name, why));
                let fits = record(&turned);
                assert_eq!(unfit(&fits), Vec::<String>::new(), "{name}: {why}");
                // Not in an ordinary start, where the list's own reason is the only one.
                let ordinary = whys(&fits, false, true);
                assert_eq!(
                    ordinary,
                    format!("{name:?} must have one line with the reason {own:?}")
                );
                let clean = changed(&fits, "degraded: ", "");
                let any = unfit(&clean).join("; ");
                assert_eq!(
                    any,
                    format!(
                        "[{name:?}] should have had something to test, and the verdict doesn't say \"degraded\""
                    )
                );
                let called = changed(
                    &fits,
                    ", 3 had nothing to test (2 of them expected here). Please report it.",
                    " and 3 had nothing to test, as expected here.",
                );
                let any = unfit(&called).join("; ");
                assert!(
                    any.contains("the result calls all of it expected"),
                    "{name:?} called expected: {any:?}"
                );
            }
        }
    }

    #[test]
    fn a_check_that_is_missing_is_refused() {
        for left_out in 0..3 {
            let mut two = three();
            let (name, _) = two.remove(left_out);
            let why = whys(&record(&two), false, true);
            assert!(
                why.starts_with(&format!("{name:?} isn't named")),
                "{name:?} left out: {why:?}"
            );
            assert!(!why.contains("; \""), "one alone: {why}");
        }
    }

    #[test]
    fn a_record_without_any_list_is_refused() {
        // Of a package for testers, one name is missing, and of another one all three.
        let none = record(&[]);
        assert_eq!(problems(&none, true, true).len(), 1);
        assert_eq!(problems(&none, false, true).len(), 3);
        assert!(whys(&Record::default(), true, true).contains("no verdict that reads"));
    }

    #[test]
    fn a_check_counted_as_passed_is_refused() {
        let three = record(&three());
        // The verdict alone, the result alone, and both.
        let verdict = changed(&three, "84 of 88 proofs", "85 of 88 proofs");
        assert!(
            whys(&verdict, false, true)
                .contains("of 88 checks that ran, the verdict counts 85 as passed and names 4"),
        );
        let result = changed(&three, "and 3 had nothing", "and 2 had nothing");
        assert!(whys(&result, false, true).contains("names 3 checks that had nothing to test"));
        // Counted, and not named: then its name is missing.
        let hidden = changed(&verdict, ", keyboard;", ";");
        assert!(whys(&hidden, false, true).contains("\"keyboard\" isn't named"));
        // Named by nobody but the result.
        let none = changed(
            &record(&[]),
            "1 FAILED,",
            "1 FAILED and 1 had nothing to test,",
        );
        assert!(whys(&none, true, true).contains("names 0 checks that had nothing to test"));
    }

    #[test]
    fn each_has_one_line_with_the_lists_reason() {
        let three = record(&three());
        let line = "intuence-kernel: alpha: nothing to test: keyboard (not in this package yet)\n";
        for (text, any_start) in [
            (String::new(), "has 0 lines in the record, not 1"),
            (line.repeat(2), "has 2 lines in the record, not 1"),
            (
                line.replace(YET, UNEXPECTED[1]),
                "the result calls all of it expected",
            ),
            (line.replace(YET, GUARD), "nor one of"),
            (
                line.replace(" (not in this package yet)", ""),
                "for the reason \"\"",
            ),
        ] {
            let record = changed(&three, line, &text);
            let any = unfit(&record).join("; ");
            assert!(any.contains(any_start), "{any_start}: {any}");
            let why = whys(&record, false, true);
            assert!(
                why.contains("\"keyboard\" must have one line with the reason \"not in this"),
                "{any_start}: {why}"
            );
        }
        // A line that the verdict knows nothing of, and a name that stands twice.
        let more = changed(
            &three,
            line,
            &(line.to_owned() + &line.replace("keyboard", "NVMe")),
        );
        assert!(whys(&more, false, true).starts_with("a line says that \"NVMe\""));
        let twice = changed(&three, "i8042, keyboard;", "i8042, i8042, keyboard;");
        assert!(whys(&twice, false, true).contains("the verdict names \"i8042\" twice"));
    }

    #[test]
    fn a_computers_own_processor_may_have_the_guard() {
        // Under KVM the check may have had a guard to test, or none. The others don't depend on it.
        let without: Vec<_> = three().split_off(1);
        assert_eq!(whys(&record(&without), false, false), "");
        assert_eq!(whys(&record(&three()), false, false), "");
        assert_eq!(whys(&record(&[]), true, false), "");
        assert!(whys(&record(&without), false, true).contains("isn't named"));
        assert_eq!(problems(&record(&[]), false, false).len(), 2);
    }

    #[test]
    fn expected_goes_by_the_name_the_reason_and_the_package() {
        let three = record(&three());
        assert!(expected(&three, "keyboard", false));
        assert!(!expected(&three, "keyboard", true));
        assert!(expected(&three, IBPB, true));
        assert!(!expected(&three, "NVMe", false));
        let other = changed(
            &three,
            "keyboard (not in this package yet)",
            "keyboard (something it needs did not work)",
        );
        assert!(!expected(&other, "keyboard", false));
    }

    /// TASKS item 444: the words that the start file gave QEMU say whether the machine has the
    /// keyboard's controller, whichever of the two ways gives it one. Where they don't say it, or
    /// say it twice, nothing is guessed.
    #[test]
    fn the_start_files_words_say_whether_there_is_a_keyboard() {
        const OFF: &str = "-machine q35,i8042=off";
        const REST: &str = "-cpu max -m 512M -device virtio-tablet-pci,disable-legacy=on";
        for (what, machine, device, its) in [
            ("before the item", OFF, "", Keyboard::Off),
            (
                "before it, under KVM",
                "-machine q35,i8042=off,accel=kvm,kernel-irqchip=split",
                "",
                Keyboard::Off,
            ),
            ("the machine's own", "-machine q35", "", Keyboard::There),
            ("on by name", "-machine q35,i8042=on", "", Keyboard::There),
            ("a device", OFF, "-device i8042", Keyboard::There),
            (
                "a device's option",
                OFF,
                "-device i8042,id=keys",
                Keyboard::There,
            ),
            ("both", "-machine q35", "-device i8042", Keyboard::Unread),
            (
                "two devices",
                OFF,
                "-device i8042 -device i8042",
                Keyboard::Unread,
            ),
            (
                "in another device",
                OFF,
                "-device loader,file=i8042",
                Keyboard::Unread,
            ),
            ("no machine", "", "", Keyboard::Unread),
            (
                "no machine, a device",
                "",
                "-device i8042",
                Keyboard::Unread,
            ),
            (
                "two machines",
                "-machine q35 -machine q35,i8042=off",
                "",
                Keyboard::Unread,
            ),
            (
                "neither value",
                "-machine q35,i8042=auto",
                "",
                Keyboard::Unread,
            ),
            (
                "named twice",
                "-machine q35,i8042=off,i8042=on",
                "",
                Keyboard::Unread,
            ),
        ] {
            let given: Vec<String> = [machine, REST, device]
                .iter()
                .flat_map(|part| part.split_whitespace())
                .map(str::to_owned)
                .collect();
            assert_eq!(Keyboard::of(&given), its, "{what}: {given:?}");
        }
    }

    /// TASKS item 444: once a start's machine has the controller, neither of the two may have
    /// nothing to test, in a package for testers or in another. The refusal says why.
    #[test]
    fn a_machine_with_a_keyboard_leaves_neither_of_the_two_without_a_test() {
        for testers in [false, true] {
            let package = Package {
                testers,
                keyboard: Keyboard::There,
            };
            let one = record(&[(IBPB, GUARD)]);
            assert_eq!(super::problems(&one, package, true), Vec::<String>::new());
            for name in ["i8042", "keyboard"] {
                let its = record(&[(IBPB, GUARD), (name, YET)]);
                assert_eq!(
                    super::problems(&its, package, true),
                    [format!(
                        "{name:?} had nothing to test, and the start file gave QEMU a machine with the keyboard's controller"
                    )],
                    "for testers {testers}"
                );
                assert!(!super::expected(&its, name, package));
            }
        }
        // Before the item, a development package's machine had none, and its record is right.
        assert_eq!(
            super::problems(&record(&three()), Package::BEFORE_444, true),
            Vec::<String>::new()
        );
    }

    /// Where the start file doesn't say it, the row fails with that, whatever the record names.
    #[test]
    fn a_start_file_that_does_not_read_is_told_and_nothing_is_guessed() {
        for testers in [false, true] {
            let package = Package {
                testers,
                keyboard: Keyboard::Unread,
            };
            let told = "the words that the start file gave QEMU don't say whether the machine has the keyboard's controller";
            assert_eq!(
                super::problems(&record(&[(IBPB, GUARD)]), package, true),
                [told]
            );
            assert_eq!(
                super::problems(&record(&three()), package, true),
                [
                    told.to_owned(),
                    format!("\"i8042\" had nothing to test, and {told}"),
                    format!("\"keyboard\" had nothing to test, and {told}"),
                ]
            );
        }
    }
}
