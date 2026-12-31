//! The scenarios of `boot-test` by name, and the filter that chooses among them (TASKS item 458).
//!
//! `boot-test` makes its scenarios from a kernel it has just built, so a host test can't ask it for their
//! names. They stand here a second time, and `boot-test` refuses to boot when the two differ
//! ([`check`]). From this list the merge rule's own test tells which of them GitHub's jobs boot
//! (`merge_rule/boots.rs`). Before this, nothing told that they never booted the typed one.

use crate::{Result, typed_keys};

/// The scenarios that `boot-test` boots on every machine, `boot-matrix`'s too.
pub(crate) const ON_EVERY_MACHINE: &[&str] = &[
    "kernel boot",
    "developer mode unsigned kernel",
    "tampered kernel",
    "bad signature in developer mode",
    "unsigned kernel",
    "wrong key",
    "tampered statement",
    "tampered Ed25519 signature",
    "tampered ML-DSA signature",
    "tampered content",
    "substituted kernel",
];

/// Those it boots only when it is run by itself, besides [`typed_keys::LABELS`].
pub(crate) const BY_ITSELF: &[&str] = &[
    "no program file",
    "another good program",
    "program file too large",
    "program file that is no image",
    "kernel in the program's place",
    "program in the kernel's role",
    "changed program",
    "program with a wrong Ed25519 signature",
    "program with a wrong ML-DSA signature",
    "program by an unknown key",
    "program in the kernel's place",
    "kernel in the program's role",
    "program that needs a processor feature",
];

/// Whether the filter `only` (`INTUENCE_BOOT_TEST_ONLY`) chooses the scenario `label`: it is empty, or one
/// of its comma-separated parts stands in the label.
pub(crate) fn chosen(label: &str, only: &str) -> bool {
    only.is_empty() || only.split(',').any(|part| label.contains(part))
}

/// Every scenario of a whole `boot-test`.
pub(crate) fn all() -> Vec<&'static str> {
    [ON_EVERY_MACHINE, BY_ITSELF, typed_keys::LABELS].concat()
}

/// Refuses `made`, the scenarios that `boot-test` made, if they aren't the ones that this file names: both
/// lists whole, before the filter chooses. `by_itself` says that `boot-matrix` didn't ask for them. The typed
/// ones share a kernel, and all of them are made when the filter `only` chooses one of them.
pub(crate) fn check(made: &[&str], by_itself: bool, only: &str) -> Result {
    let mut not_made = if by_itself {
        all()
    } else {
        ON_EVERY_MACHINE.to_vec()
    };
    not_made.retain(|label| !typed_keys::LABELS.contains(label) || typed_keys::chosen(only));
    // A scenario made twice is named once, so its second stays among those that aren't named.
    let mut not_named = Vec::new();
    for &label in made {
        match not_made.iter().position(|&named| named == label) {
            Some(at) => {
                not_made.remove(at);
            }
            None => not_named.push(label),
        }
    }
    if not_named.is_empty() && not_made.is_empty() {
        return Ok(());
    }
    Err(format!(
        "boot-test's scenarios aren't the ones that developer-tools/xtask/src/boot_scenarios.rs names, so nothing tells whether GitHub's jobs boot them (TASKS item 458): made and not named: {not_named:?}; named and not made: {not_made:?}"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;
    use crate::{Accel, Iommu};

    /// A scenario that the list doesn't have, one that isn't made, and one made twice are each refused by name.
    #[test]
    fn only_the_named_scenarios_are_taken() {
        assert_eq!(check(ON_EVERY_MACHINE, false, ""), Ok(()));
        assert_eq!(check(&all(), true, ""), Ok(()));
        let mut untyped = all();
        untyped.retain(|label| !typed_keys::LABELS.contains(label));
        let typed = format!("{:?}", typed_keys::LABELS);
        assert_eq!(check(&untyped, true, "program"), Ok(()));
        let with = |label: &'static str| [&untyped[..], &[label]].concat();
        for (made, only, not_named, not_made) in [
            (untyped.clone(), "", "[]", typed.as_str()),
            (untyped[1..].to_vec(), "program", "[]", "[\"kernel boot\"]"),
            (with("a new boot"), "program", "[\"a new boot\"]", "[]"),
            (with("wrong key"), "program", "[\"wrong key\"]", "[]"),
            (with("typed keys"), "program", "[\"typed keys\"]", "[]"),
        ] {
            let refusal = check(&made, true, only).unwrap_err();
            let end = format!("made and not named: {not_named}; named and not made: {not_made}");
            assert!(refusal.ends_with(&end), "{refusal}");
        }
        assert!(check(&untyped, false, "").is_err());
    }

    /// The kernel boot is made for a machine, the others for none. Its name is the same for every one.
    #[test]
    fn the_kernel_boot_has_one_name_on_every_machine() {
        for accel in [Accel::Tcg, Accel::Kvm] {
            for iommu in [Iommu::Intel, Iommu::Amd] {
                let settings = Settings {
                    accel,
                    iommu,
                    ..Settings::default()
                };
                assert_eq!(crate::boot_scenario(&settings).label, ON_EVERY_MACHINE[0]);
            }
        }
    }
}
