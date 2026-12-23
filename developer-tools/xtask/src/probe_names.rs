//! TASKS item 445 (ADR-0024 T5 to T10; VNBF §12): the names that a library's own object must hold
//! before the no-panic check may speak for it.
//!
//! `no_panic_check` builds each library of `FREESTANDING_LIBS` alone and reads its object. Code that
//! is generic over a type of the caller's is in no such object, so the check would pass over it and
//! say nothing. `intuence-controls` therefore holds a probe, which brings a type of its own and calls
//! each entry point. This module holds that the probe is still there and still brings all of them.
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
pub(crate) const REQUIRED: &[(&str, &[Name])] = &[(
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
        &["6window", "6Window", "6Opaque", "_E4rootB"],
        &["6window", "6Window", "6Opaque", "_E8childrenB"],
        &["6window", "6Window", "6Opaque", "_E7changesB"],
        &["6window", "6Window", "6Opaque", "3fmt5Debug3fmtB"],
        &["5field", "11FieldMemoryj", "3fmt5Debug3fmtB"],
    ],
)];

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

    /// The fifteen names as the compiler wrote them on 2026-12-23, in the order of the list.
    const SEEN: [&str; 15] = [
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
        "_RNvMs0_NtCs8n1Mi6Xoa6a_17intuence_controls6windowINtB5_6WindowNtNtB7_5probe6OpaqueKj10_E4rootB7_",
        "_RNvMs0_NtCs8n1Mi6Xoa6a_17intuence_controls6windowINtB5_6WindowNtNtB7_5probe6OpaqueKj10_E8childrenB7_",
        "_RNvMs0_NtCs8n1Mi6Xoa6a_17intuence_controls6windowINtB5_6WindowNtNtB7_5probe6OpaqueKj10_E7changesB7_",
        "_RNvXs_NtCs8n1Mi6Xoa6a_17intuence_controls6windowINtB4_6WindowNtNtB6_5probe6OpaqueKj10_ENtNtCsk98VXWMbhXt_4core3fmt5Debug3fmtB6_",
        "_RNvXNtCs8n1Mi6Xoa6a_17intuence_controls5fieldINtB2_11FieldMemoryjENtNtCsk98VXWMbhXt_4core3fmt5Debug3fmtB4_",
    ];

    fn seen() -> Vec<String> {
        SEEN.iter().map(ToString::to_string).collect()
    }

    /// Each name of the list is held by its own symbol and by no other of the fifteen, so that one
    /// can't stand in for another that is gone.
    #[test]
    fn each_name_is_held_by_its_own_symbol_alone() {
        let (_, names) = REQUIRED[0];
        assert_eq!(names.len(), SEEN.len());
        for (at, name) in names.iter().enumerate() {
            let held: Vec<usize> = (0..SEEN.len()).filter(|n| holds(SEEN[*n], name)).collect();
            assert_eq!(held, [at], "{name:?}");
        }
    }

    #[test]
    fn the_whole_object_passes_and_one_name_less_does_not() {
        check("intuence-controls", &seen()).expect("all fifteen are there");
        for gone in 0..SEEN.len() {
            let mut left = seen();
            left.remove(gone);
            let said = check("intuence-controls", &left).expect_err("one is gone");
            let (_, names) = REQUIRED[0];
            assert_eq!(said.lines().count(), 2, "one name and no more: {said}");
            assert!(said.ends_with(&names[gone].join(" ... ")), "{said}");
        }
        let said = check("intuence-controls", &[]).expect_err("nothing is there");
        assert_eq!(said.lines().count(), 1 + SEEN.len(), "{said}");
    }

    /// Other marks for the crates and other places inside the names, as another compiler may write
    /// them.
    #[test]
    fn the_marks_that_change_are_not_compared() {
        let other: Vec<String> = seen()
            .iter()
            .map(|name| {
                name.replace("Cs8n1Mi6Xoa6a_", "CsaZ9_")
                    .replace("Csk98VXWMbhXt_", "Cs1_")
                    .replace("B7_", "Bf_")
            })
            .collect();
        check("intuence-controls", &other).expect("the same functions");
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
