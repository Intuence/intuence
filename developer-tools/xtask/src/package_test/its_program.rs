//! Which program the package has, by three SHA-256 (TASKS item 425, row U1 of QA's list).
//!
//! The program that a person types into has a twin for our own tests, which shows on the screen what was typed. So the
//! twin may reach no tester. `package` searches every file for the twin's text before it writes a package. This asks the
//! same in another way, by the numbers of whole files, and rests on no text in them:
//!
//! - **the package's own:** the file that a tester unpacks;
//! - **the ordinary build's:** the program that this run built and signed for the package's medium;
//! - **the twin's:** the one that this run built and signed for the package of our own typing tests.
//!
//! The first two have to be the same, and the third another one. The two kernels aren't compared here: each starts the one
//! program that it was built with, so a package with the other kernel doesn't start its program.
#![forbid(unsafe_code)]

use std::path::Path;

use alpha_package::manifest;

use crate::ring3::Medium;
use crate::{Result, first_program, read_file};

/// The SHA-256 of three signed programs, each as `shasum -a 256` prints it.
struct Numbers {
    package: String,
    ordinary: String,
    twin: String,
}

impl Numbers {
    /// What `package-test` says of them, or why no tester may get this package.
    fn judged(&self) -> Result<String> {
        let Self {
            package,
            ordinary,
            twin,
        } = self;
        if ordinary == twin {
            return Err(format!(
                "the ordinary program and its test twin are one file in this run, SHA-256 {twin}, so their numbers can't tell which of them the package has (TASKS item 425)"
            ));
        }
        if package == twin {
            return Err(format!(
                "the package's program is the test twin, which shows what was typed: SHA-256 {twin}, and the ordinary build's is {ordinary} (TASKS item 425)"
            ));
        }
        if package != ordinary {
            return Err(format!(
                "the package's program isn't the ordinary build's: SHA-256 {package}, and not {ordinary}; the test twin's is {twin} (TASKS item 425)"
            ));
        }
        Ok(format!(
            "the package's program has the SHA-256 {package}, the same as the ordinary build's in this run; its test twin's is another, {twin}"
        ))
    }
}

/// Asks it of the package that lies unpacked in `folder`, and prints the three numbers.
pub(super) fn check(folder: &Path) -> Result {
    let file = folder
        .join("boot")
        .join("EFI")
        .join("INTUENCE")
        .join(first_program::FILE);
    let of = |medium| first_program::signed_for(medium).map(manifest::sha256);
    let numbers = Numbers {
        package: manifest::sha256(&read_file(&file)?),
        ordinary: of(Medium::Package)?,
        twin: of(Medium::Twin)?,
    };
    println!("xtask: package-test: {}", numbers.judged()?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers(package: &str, ordinary: &str, twin: &str) -> Numbers {
        Numbers {
            package: package.to_owned(),
            ordinary: ordinary.to_owned(),
            twin: twin.to_owned(),
        }
    }

    #[test]
    fn the_ordinary_program_is_named_with_all_three_numbers() {
        assert_eq!(
            numbers("aa11", "aa11", "bb22").judged().unwrap(),
            "the package's program has the SHA-256 aa11, the same as the ordinary build's in this run; its test twin's is another, bb22"
        );
    }

    #[test]
    fn the_twin_and_any_other_program_are_refused_each_by_its_own_words() {
        for (numbers, begins) in [
            (
                numbers("bb22", "aa11", "bb22"),
                "the package's program is the test twin, which shows what was typed: SHA-256 bb22, and the ordinary build's is aa11",
            ),
            (
                numbers("cc33", "aa11", "bb22"),
                "the package's program isn't the ordinary build's: SHA-256 cc33, and not aa11; the test twin's is bb22",
            ),
            // The package has the ordinary program here, and the numbers can't show it.
            (
                numbers("aa11", "aa11", "aa11"),
                "the ordinary program and its test twin are one file in this run, SHA-256 aa11",
            ),
        ] {
            let why = numbers.judged().unwrap_err();
            assert!(why.starts_with(begins), "{why}");
        }
    }
}
