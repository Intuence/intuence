//! TASKS items 444 and 445 (ADR-0024 T5 to T10 and T12; VNBF §12): the names that a library's own
//! object must hold before the no-panic check may speak for it.
//!
//! `no_panic_check` builds each library of `FREESTANDING_LIBS` alone and reads its object. Code that
//! is generic over a type of the caller's is in no such object, so the check would pass over it and
//! say nothing. `intuence-controls` therefore holds a probe, which brings a type of its own and calls
//! each entry point, and so do `intuence-lent-screen` and `intuence-typing-rules`. This module holds
//! that each probe is still there and still brings all of them.
//!
//! A name is looked for by parts of its mangled form: the type's name, the probe's engine, and the
//! function's name between the marks that stand around it. The marks for the crate and for the
//! places inside the name are left out, since they change with the compiler and with the build's
//! flags.
//!
//! What it doesn't see: a new entry point that nobody writes into this list. The probe's own
//! documentation says that it calls each of them, and a reader has to hold it to that.

use crate::Result;

/// One name: the parts of its mangled form, all of which must stand in one symbol.
type Name = &'static [&'static str];

/// The libraries with a probe, and what the probe brings into each one's object.
pub(crate) const REQUIRED: &[(&str, &[Name])] = &[
    (
        "intuence-controls",
        &[
            &["17intuence_controls", "5probe14no_panic_probe"],
            &["6window", "6Window", "6Opaque", "_E3newB"],
            &["6window", "6Window", "6Opaque", "_E9add_labelB"],
            &["6window", "6Window", "6Opaque", "_E10add_statusB"],
            &["6window", "6Window", "6Opaque", "_E9add_fieldB"],
            &["6window", "6Window", "6Opaque", "_E6statusB"],
            &["6window", "6Window", "6Opaque", "_E5eventB"],
            &["6window", "6Window", "6Opaque", "_E3actB"],
            &["6window", "6Window", "6Opaque", "_E4showN", "11MemoryLayer"],
            &["6window", "6Window", "6Opaque", "_E11lines_aboveB"],
            &["6window", "6Window", "6Opaque", "_E5bytesB"],
            &["6window", "6Window", "6Opaque", "_E4rootB"],
            &["6window", "6Window", "6Opaque", "_E8childrenB"],
            &["6window", "6Window", "6Opaque", "_E7changesB"],
            &["6window", "6Window", "6Opaque", "3fmt5Debug3fmtB"],
            &["5field", "11FieldMemoryj", "3fmt5Debug3fmtB"],
        ],
    ),
    (
        "intuence-lent-screen",
        &[
            &["20intuence_lent_screen", "5probe14no_panic_probe"],
            &["5layer", "10LentScreen", "6Opaque", "E3newB"],
            &["5layer", "10LentScreen", "6Opaque", "E3run"],
            &["5layer", "10LentScreen", "6Opaque", "3fmt5Debug3fmtB"],
            &["5layer", "9LentLayer", "6Opaque", "5Layer4nextB"],
            &["5layer", "9LentLayer", "6Opaque", "5Layer7pictureB"],
            &["5layer", "9LentLayer", "6Opaque", "5Layer4showB"],
            &["5layer", "9LentLayer", "6Opaque", "5Layer4moreB"],
            &["5layer", "9LentLayer", "6Opaque", "5Layer3nowB"],
            &["6memory", "9GivenOnce", "_E4takeB"],
            &["6memory", "9GivenOnce", "3fmt5Debug3fmtB"],
        ],
    ),
    (
        "intuence-typing-rules",
        &[
            &["21intuence_typing_rules", "5probe14no_panic_probe"],
            &["4Page", "6Opaque", "E3newB"],
            &["4Page", "6Opaque", "E5eventB"],
            &["4Page", "6Opaque", "E4showN", "11MemoryLayer"],
            &["4Page", "6Opaque", "E4turnN", "11MemoryLayer"],
            &["4Page", "6Opaque", "E3runN", "11MemoryLayer"],
            &["4Page", "6Opaque", "E14question_sinceB"],
            &["4Page", "6Opaque", "3fmt5Debug3fmtB"],
        ],
    ),
];

/// Fails if `package` has a probe and one of its names is in none of the symbols that its object
/// defines.
pub(crate) fn check(package: &str, defined: &[String]) -> Result {
    let Some((_, names)) = REQUIRED.iter().find(|(listed, _)| *listed == package) else {
        return Ok(());
    };
    let missing: Vec<String> = names
        .iter()
        .filter(|name| !defined.iter().any(|symbol| holds(symbol, name)))
        .map(|name| name.join(" ... "))
        .collect();
    if missing.is_empty() {
        println!(
            "xtask: no-panic check: {package}'s object holds all {} names that its probe brings",
            names.len()
        );
        return Ok(());
    }
    Err(format!(
        "{package}: the release object defines no symbol with these parts, so the no-panic check \
         would not see that code (its probe no longer brings it, or the name has changed):\n  {}",
        missing.join("\n  ")
    ))
}

/// Whether every part stands in `symbol`, one after the other.
fn holds(symbol: &str, parts: &[&str]) -> bool {
    let mut rest = symbol;
    parts.iter().all(|part| match rest.split_once(part) {
        Some((_, after)) => {
            rest = after;
            true
        }
        None => false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FREESTANDING_LIBS;

    /// The names as the compiler wrote them, in the order of the list: those of the controls on
    /// 2026-12-23, but for `bytes` on 2026-12-24, and those of the two others on 2027-01-01.
    const SEEN: [&[&str]; 3] = [
        &[
            "_RNvNtCs8n1Mi6Xoa6a_17intuence_controls5probe14no_panic_probe",
            "_RNvMs0_NtCs8n1Mi6Xoa6a_17intuence_controls6windowINtB5_6WindowNtNtB7_5probe6OpaqueKj10_E3newB7_",
            "_RNvMs0_NtCs8n1Mi6Xoa6a_17intuence_controls6windowINtB5_6WindowNtNtB7_5probe6OpaqueKj10_E9add_labelB7_",
            "_RNvMs0_NtCs8n1Mi6Xoa6a_17intuence_controls6windowINtB5_6WindowNtNtB7_5probe6OpaqueKj10_E10add_statusB7_",
            "_RNvMs0_NtCs8n1Mi6Xoa6a_17intuence_controls6windowINtB5_6WindowNtNtB7_5probe6OpaqueKj10_E9add_fieldB7_",
            "_RNvMs0_NtCs8n1Mi6Xoa6a_17intuence_controls6windowINtB5_6WindowNtNtB7_5probe6OpaqueKj10_E6statusB7_",
            "_RNvMs0_NtCs8n1Mi6Xoa6a_17intuence_controls6windowINtB5_6WindowNtNtB7_5probe6OpaqueKj10_E5eventB7_",
            "_RNvMs0_NtCs8n1Mi6Xoa6a_17intuence_controls6windowINtB5_6WindowNtNtB7_5probe6OpaqueKj10_E3actB7_",
            "_RINvMs0_NtCs8n1Mi6Xoa6a_17intuence_controls6windowINtB6_6WindowNtNtB8_5probe6OpaqueKj10_E4showNtNtB8_5layer11MemoryLayerEB8_",
            "_RNvMs0_NtCs8n1Mi6Xoa6a_17intuence_controls6windowINtB5_6WindowNtNtB7_5probe6OpaqueKj10_E11lines_aboveB7_",
            "_RNvMs0_NtCs8n1Mi6Xoa6a_17intuence_controls6windowINtB5_6WindowNtNtB7_5probe6OpaqueKj10_E5bytesB7_",
            "_RNvMs0_NtCs8n1Mi6Xoa6a_17intuence_controls6windowINtB5_6WindowNtNtB7_5probe6OpaqueKj10_E4rootB7_",
            "_RNvMs0_NtCs8n1Mi6Xoa6a_17intuence_controls6windowINtB5_6WindowNtNtB7_5probe6OpaqueKj10_E8childrenB7_",
            "_RNvMs0_NtCs8n1Mi6Xoa6a_17intuence_controls6windowINtB5_6WindowNtNtB7_5probe6OpaqueKj10_E7changesB7_",
            "_RNvXs_NtCs8n1Mi6Xoa6a_17intuence_controls6windowINtB4_6WindowNtNtB6_5probe6OpaqueKj10_ENtNtCsk98VXWMbhXt_4core3fmt5Debug3fmtB6_",
            "_RNvXNtCs8n1Mi6Xoa6a_17intuence_controls5fieldINtB2_11FieldMemoryjENtNtCsk98VXWMbhXt_4core3fmt5Debug3fmtB4_",
        ],
        &[
            "_RNvNtCsgfFKQPMwIee_20intuence_lent_screen5probe14no_panic_probe",
            "_RNvMs1_NtCsgfFKQPMwIee_20intuence_lent_screen5layerINtB5_10LentScreenNtNtB7_5probe6OpaqueE3newB7_",
            "_RINvMs1_NtCsgfFKQPMwIee_20intuence_lent_screen5layerINtB6_10LentScreenNtNtB8_5probe6OpaqueE3runjFG0_QL1_INtB6_9LentLayerL0_B16_EEjEB8_",
            "_RNvXs0_NtCsgfFKQPMwIee_20intuence_lent_screen5layerINtB5_10LentScreenNtNtB7_5probe6OpaqueENtNtCsk98VXWMbhXt_4core3fmt5Debug3fmtB7_",
            "_RNvXs4_NtCsgfFKQPMwIee_20intuence_lent_screen5layerINtB5_9LentLayerNtNtB7_5probe6OpaqueENtNtCs4Ay0Of5dI08_17intuence_controls5layer5Layer4nextB7_",
            "_RNvXs4_NtCsgfFKQPMwIee_20intuence_lent_screen5layerINtB5_9LentLayerNtNtB7_5probe6OpaqueENtNtCs4Ay0Of5dI08_17intuence_controls5layer5Layer7pictureB7_",
            "_RNvXs4_NtCsgfFKQPMwIee_20intuence_lent_screen5layerINtB5_9LentLayerNtNtB7_5probe6OpaqueENtNtCs4Ay0Of5dI08_17intuence_controls5layer5Layer4showB7_",
            "_RNvXs4_NtCsgfFKQPMwIee_20intuence_lent_screen5layerINtB5_9LentLayerNtNtB7_5probe6OpaqueENtNtCs4Ay0Of5dI08_17intuence_controls5layer5Layer4moreB7_",
            "_RNvXs4_NtCsgfFKQPMwIee_20intuence_lent_screen5layerINtB5_9LentLayerNtNtB7_5probe6OpaqueENtNtCs4Ay0Of5dI08_17intuence_controls5layer5Layer3nowB7_",
            "_RNvMs1_NtCsgfFKQPMwIee_20intuence_lent_screen6memoryINtB5_9GivenOnceAmj4_E4takeB7_",
            "_RNvXs2_NtCsgfFKQPMwIee_20intuence_lent_screen6memoryINtB5_9GivenOnceAmj4_ENtNtCsk98VXWMbhXt_4core3fmt5Debug3fmtB7_",
        ],
        &[
            "_RNvNtCsiTS0taQyIKw_21intuence_typing_rules5probe14no_panic_probe",
            "_RNvMs0_CsiTS0taQyIKw_21intuence_typing_rulesINtB5_4PageNtNtCs4Ay0Of5dI08_17intuence_controls5probe6OpaqueE3newB5_",
            "_RNvMs0_CsiTS0taQyIKw_21intuence_typing_rulesINtB5_4PageNtNtCs4Ay0Of5dI08_17intuence_controls5probe6OpaqueE5eventB5_",
            "_RINvMs0_CsiTS0taQyIKw_21intuence_typing_rulesINtB6_4PageNtNtCs4Ay0Of5dI08_17intuence_controls5probe6OpaqueE4showNtNtBW_5layer11MemoryLayerEB6_",
            "_RINvMs0_CsiTS0taQyIKw_21intuence_typing_rulesINtB6_4PageNtNtCs4Ay0Of5dI08_17intuence_controls5probe6OpaqueE4turnNtNtBW_5layer11MemoryLayerEB6_",
            "_RINvMs0_CsiTS0taQyIKw_21intuence_typing_rulesINtB6_4PageNtNtCs4Ay0Of5dI08_17intuence_controls5probe6OpaqueE3runNtNtBW_5layer11MemoryLayerEB6_",
            "_RNvMs0_CsiTS0taQyIKw_21intuence_typing_rulesINtB5_4PageNtNtCs4Ay0Of5dI08_17intuence_controls5probe6OpaqueE14question_sinceB5_",
            "_RNvXs_CsiTS0taQyIKw_21intuence_typing_rulesINtB4_4PageNtNtCs4Ay0Of5dI08_17intuence_controls5probe6OpaqueENtNtCsk98VXWMbhXt_4core3fmt5Debug3fmtB4_",
        ],
    ];

    /// Each library of the list, with its names and the symbols that were seen for them.
    fn all() -> Vec<(&'static str, &'static [Name], Vec<String>)> {
        assert_eq!(REQUIRED.len(), SEEN.len());
        let lists = REQUIRED.iter().zip(SEEN);
        lists
            .map(|((package, names), seen)| {
                assert_eq!(names.len(), seen.len(), "{package}");
                let seen = seen.iter().map(ToString::to_string).collect();
                (*package, *names, seen)
            })
            .collect()
    }

    /// Each name of a list is held by its own symbol and by no other of that list's, so that one
    /// can't stand in for another that is gone.
    #[test]
    fn each_name_is_held_by_its_own_symbol_alone() {
        for (package, names, seen) in all() {
            for (at, name) in names.iter().enumerate() {
                let held: Vec<usize> = (0..seen.len()).filter(|n| holds(&seen[*n], name)).collect();
                assert_eq!(held, [at], "{package}: {name:?}");
            }
        }
    }

    #[test]
    fn the_whole_object_passes_and_one_name_less_does_not() {
        for (package, names, seen) in all() {
            check(package, &seen).expect("all of them are there");
            for (gone, name) in names.iter().enumerate() {
                let mut left = seen.clone();
                left.remove(gone);
                let said = check(package, &left).expect_err("one is gone");
                assert_eq!(said.lines().count(), 2, "one name and no more: {said}");
                assert!(said.ends_with(&name.join(" ... ")), "{said}");
            }
            let said = check(package, &[]).expect_err("nothing is there");
            assert_eq!(said.lines().count(), 1 + seen.len(), "{said}");
        }
    }

    /// Other marks for the crates and other places inside the names, as another compiler may write
    /// them.
    #[test]
    fn the_marks_that_change_are_not_compared() {
        for (package, _, seen) in all() {
            let other: Vec<String> = seen
                .iter()
                .map(|name| {
                    name.replace("Cs8n1Mi6Xoa6a_", "CsaZ9_")
                        .replace("Cs4Ay0Of5dI08_", "CsaZ9_")
                        .replace("CsgfFKQPMwIee_", "CsbY8_")
                        .replace("CsiTS0taQyIKw_", "CscX7_")
                        .replace("Csk98VXWMbhXt_", "Cs1_")
                        .replace("B7_", "Bf_")
                })
                .collect();
            assert!(other.iter().zip(&seen).all(|(other, seen)| other != seen));
            check(package, &other).expect("the same functions");
        }
    }

    #[test]
    fn a_library_without_a_probe_is_not_asked_for_names() {
        check("intuence-keys", &[]).expect("nothing is required of it");
    }

    /// A library that is no longer on the no-panic check's list would never be asked.
    #[test]
    fn every_library_with_a_probe_is_on_the_list() {
        for (package, names) in REQUIRED {
            assert!(FREESTANDING_LIBS.contains(package), "{package}");
            assert!(!names.is_empty(), "{package}");
        }
    }
}
