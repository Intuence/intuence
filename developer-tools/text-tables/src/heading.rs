//! What every written file has in common: its first lines, which name the licence and the sources
//! (ADR-0024 T4), and its constants.

use std::fmt::Write;

use crate::sources::{self, LICENCE, UNICODE_VERSION};

/// The licence's own copyright line, which goes with every table.
fn copyright(licence: &[u8]) -> Result<String, String> {
    let text = str::from_utf8(licence).map_err(|error| format!("{LICENCE}: {error}"))?;
    let mut lines = text.lines().map(str::trim);
    if lines.next() != Some("UNICODE LICENSE V3") {
        return Err(format!("{LICENCE}: not Unicode's licence, version 3"));
    }
    lines
        .find(|line| line.starts_with("Copyright ©"))
        .map(str::to_string)
        .ok_or_else(|| format!("{LICENCE}: no copyright line"))
}

/// The first lines of a file that holds `what`, written from the sources `from`.
pub(crate) fn head(what: &str, licence: &[u8], from: &[&str]) -> Result<String, String> {
    let mut text = format!(
        "// SPDX-License-Identifier: Unicode-3.0\n\
         // {}\n\
         \n\
         //! {what}.\n\
         //!\n\
         //! Written by `developer-tools/text-tables`, and never changed by hand. From the data files\n\
         //! of Unicode {UNICODE_VERSION}, each named by its SHA-256:\n",
        copyright(licence)?
    );
    for path in from {
        let source = sources::named(path)?;
        let _ = writeln!(text, "//! - `{path}`:\n//!   `{}`", source.sha256);
    }
    Ok(text)
}

/// One constant of a written file, with the word Unicode uses for it.
pub(crate) fn constant(text: &mut String, name: &str, says: &str, value: u8) {
    let _ = writeln!(
        text,
        "/// {says}.\npub(crate) const {name}: u8 = {value:#04x};"
    );
}

/// Made-up inputs that the tests of several modules use.
#[cfg(test)]
pub(crate) mod made_up {
    use crate::table::BLOCK;

    pub(crate) const LICENCE: &str = "UNICODE LICENSE V3\n\nCOPYRIGHT AND PERMISSION NOTICE\n\n\
                                      Copyright © 1991-2026 Unicode, Inc.\n\nNOTICE: ...\n";

    /// The numbers of the array `name` in a written file.
    fn array(text: &str, name: &str) -> Vec<usize> {
        let start = format!("static {name}: ");
        let (_, rest) = text.split_once(&start).expect("the array");
        let (_, rest) = rest.split_once("= [").expect("its start");
        let (body, _) = rest.split_once(']').expect("its end");
        body.split(',')
            .map(str::trim)
            .filter(|word| !word.is_empty())
            .map(|word| word.parse().expect("a number"))
            .collect()
    }

    /// Reads a written file's two arrays, and gives the value of any code point.
    pub(crate) fn values(text: &str) -> impl Fn(usize) -> usize {
        let (index, blocks) = (array(text, "INDEX"), array(text, "BLOCKS"));
        move |point| blocks[index[point / BLOCK] * BLOCK + point % BLOCK]
    }

    /// The value of the constant `name` in a written file.
    pub(crate) fn constant(text: &str, name: &str) -> usize {
        let start = format!("const {name}: u8 = 0x");
        let (_, rest) = text.split_once(&start).expect("the constant");
        let (word, _) = rest.split_once(';').expect("its end");
        usize::from_str_radix(word, 16).expect("a number")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_licence_stands_in_the_first_lines() {
        let text = head("A table", made_up::LICENCE.as_bytes(), &[LICENCE]).expect("a head");
        let mut lines = text.lines();
        assert_eq!(
            lines.next(),
            Some("// SPDX-License-Identifier: Unicode-3.0")
        );
        assert_eq!(lines.next(), Some("// Copyright © 1991-2026 Unicode, Inc."));
        assert!(text.contains(LICENCE));
        assert!(text.lines().all(|line| line.chars().count() <= 100));
    }

    #[test]
    fn another_licence_is_refused() {
        assert!(copyright("UNICODE LICENSE V4\n\nCopyright © 2030\n".as_bytes()).is_err());
        assert!(copyright(b"UNICODE LICENSE V3\n").is_err());
    }
}
