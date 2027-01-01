//! `THIRD-PARTY.txt`: the notices of the code and data in the package that this project did not
//! write.
//!
//! The code is the part of Rust's own library that the loader, the kernel and the package's program
//! link, and its notices are named by the toolchain itself, in
//! `share/doc/rust/COPYRIGHT-library.html` of Rust 1.100.1. The texts are copies of the toolchain's
//! files, and `cargo xtask package` compares them with the installed toolchain's.
//!
//! The data is in two places:
//!
//! - **The program that a person types into** holds the font Noto Sans, and tables that are made
//!   from Unicode's files (ADR-0024 T2 (h) and T4; TASKS item 444). Each has an entry of its own,
//!   whose text is the licence's file beside that data. So there is no copy that could grow old.
//!   [`check`] refuses a package whose program holds one of them and whose notices lack it.
//! - **The firmware's settings file,** `firmware-variables/528k.fd`, is QEMU 11.1.3's
//!   `edk2-i386-vars.fd`, from EDK2, under BSD-2-Clause-Patent (TASKS item 389). Its notice is
//!   `edk2/LICENSE`, edk2's and OvmfPkg's `License.txt` word for word from QEMU 11.1.3's own
//!   `share/qemu/edk2-licenses.txt`. It is not the toolchain's, so it is not compared with the
//!   toolchain's files: a host test here pins its SHA-256, and CI's build of QEMU 11.1.3 compared it
//!   with its own until the pin moved (TASKS item 379).
//!
//! No lawyer has looked at this list.

use std::collections::BTreeSet;

/// The notices' name in the package.
pub const NAME: &str = "THIRD-PARTY.txt";

/// The crates this file has the notices for. `xtask` compares them with the crates that the gate
/// on the kernel's image lets it hold beside first-party ones.
pub const COVERED: &[&str] = &["core", "alloc", "compiler_builtins"];

/// One notice, as the toolchain has it.
#[derive(Debug)]
pub struct Notice {
    /// What it is for.
    pub subject: &'static str,
    /// Where the toolchain keeps it, below its own directory.
    pub source: &'static str,
    /// The notice itself.
    pub text: &'static str,
}

/// Every notice, in the file's order.
pub const NOTICES: &[Notice] = &[
    Notice {
        subject: "Rust's core and alloc, with the processor instructions of core::arch",
        source: "lib/rustlib/src/rust/library/stdarch/LICENSE-MIT",
        text: include_str!("../notices/rust-stdarch.txt"),
    },
    Notice {
        subject: "core::simd, a part of Rust's core",
        source: "lib/rustlib/src/rust/library/portable-simd/LICENSE-MIT",
        text: include_str!("../notices/rust-portable-simd.txt"),
    },
    Notice {
        subject: "Rust's compiler-builtins and libm",
        source: "lib/rustlib/src/rust/library/compiler-builtins/LICENSE.txt",
        text: include_str!("../notices/rust-compiler-builtins.txt"),
    },
    Notice {
        subject: "the Unicode data in Rust's core",
        source: "share/doc/rust/licenses/Unicode-3.0.txt",
        text: include_str!("../notices/unicode-3.0.txt"),
    },
];

/// What the font's notice is for, in the HCI Architect's words (TASKS item 444).
pub const FONT_SUBJECT: &str = "the font Noto Sans, in the program that you type into";

/// The font's copyright notice and the SIL Open Font License 1.1: the file that lies beside the font.
pub const FONT_NOTICE: &str = include_str!("../../../assets/fonts/noto-sans/OFL.txt");

/// What the notice for this project's own tables is for, in the HCI Architect's words (TASKS item 444). It begins with
/// the program, so that nobody takes it for the entry on Rust's tables.
pub const TABLES_SUBJECT: &str = "the program that you type into, its Unicode data";

/// Unicode's licence, for the tables of the text engine: the file that lies beside the data that they are made from. It
/// names other years than the copy for Rust's tables.
pub const TABLES_NOTICE: &str = include_str!("../../text-tables/data/ucd-18.0.0/license.txt");

/// What EDK2's notice is for: the one data file in the package that this project did not write (TASKS item 389).
pub const EDK2_SUBJECT: &str = "the firmware's settings file, firmware-variables/528k.fd";

/// EDK2's notice: edk2's and OvmfPkg's `License.txt`, each under its path, word for word from QEMU 11.1.3's
/// `share/qemu/edk2-licenses.txt`, and nothing else of that file (TASKS item 389).
pub const EDK2_NOTICE: &str = include_str!("../edk2/LICENSE");

/// The whole file. Its opening is the HCI Architect's (TASKS items 389 and 444). It says that the settings file "is" QEMU
/// 11.1.3's `edk2-i386-vars.fd`, which is true while the package's file is a byte-for-byte copy, as a test of
/// `contents` holds it.
#[must_use]
pub fn write() -> String {
    let mut text = String::from(
        "Code and data in this package that its project did not write\n\
         \n\
         The loader, the kernel and the program in this package hold compiled parts of\n\
         Rust's own library, at the version that MANIFEST.txt names. Rust's project\n\
         offers its library under the MIT licence or the Apache licence 2.0, and this\n\
         package uses it under the MIT licence. Some parts have other terms.\n\
         Each of its notices is below, as the Rust project ships it.\n\
         \n\
         The program is the one that you type into. It also holds the font Noto Sans,\n\
         and tables with data from Unicode's files.\n\
         The font is under the SIL Open Font License 1.1, and the tables are under the\n\
         Unicode License v3. Both notices are below too.\n\
         \n\
         QEMU itself and the code of its firmware are not in this package. Only one of\n\
         the firmware's data files is: firmware-variables/528k.fd, which is\n\
         QEMU 11.1.3's edk2-i386-vars.fd, the empty file for the firmware's settings.\n\
         It comes from EDK2, the project that QEMU's UEFI firmware is built from.\n\
         Its licence is BSD-2-Clause-Patent, and its notice is below too.\n",
    );
    let notices = NOTICES
        .iter()
        .map(|notice| (notice.subject, notice.text))
        .chain([
            (FONT_SUBJECT, FONT_NOTICE),
            (TABLES_SUBJECT, TABLES_NOTICE),
            (EDK2_SUBJECT, EDK2_NOTICE),
        ]);
    for (subject, notice) in notices {
        text.push_str(&entry(subject, notice));
    }
    text
}

/// One entry of the file: its heading and the whole notice.
fn entry(subject: &str, notice: &str) -> String {
    let line = "-".repeat(78);
    format!(
        "\n{line}\nFor {subject}:\n{line}\n\n{}\n",
        notice.trim_end()
    )
}

/// The font that the program carries, whole.
const FONT: &[u8] = include_bytes!("../../../assets/fonts/noto-sans/NotoSans-Regular.ttf");

/// In `Cargo.lock`: the program that a person types into, the text engine with its tables, and the reader of fonts.
const PROGRAM: &str = "typing-program";
const TEXT_ENGINE: &str = "intuence-typography";
const FONT_READER: &str = "intuence-font";

/// Fails if `text`, a package's finished notices, lacks one that its program owes (TASKS item 444). `program` is that
/// program's file, and `lock` the text of the `Cargo.lock` that it was built with.
///
/// - **The tables:** by what the program links. A program that links the text engine and uses no table of it owes the
///   notice here as well, which does no harm.
/// - **The font:** by the file, which has to hold the font whole and in one piece.
///
/// # Errors
///
/// The notice that is missing. Or that the program links the reader of fonts and no font is found in it: then this look
/// is blind, and nobody may take that for a program without one.
pub fn check(text: &str, program: &[u8], lock: &str) -> Result<(), String> {
    let font = program.windows(FONT.len()).any(|bytes| bytes == FONT);
    if !font && links(lock, PROGRAM, FONT_READER)? {
        return Err(format!(
            "{PROGRAM} links {FONT_READER}, and Noto Sans isn't found in the package's program: so nobody knows whose notice it owes"
        ));
    }
    for (owed, subject, notice) in [
        (font, FONT_SUBJECT, FONT_NOTICE),
        (
            links(lock, PROGRAM, TEXT_ENGINE)?,
            TABLES_SUBJECT,
            TABLES_NOTICE,
        ),
    ] {
        if owed && !text.contains(&entry(subject, notice)) {
            return Err(format!("{NAME} lacks the notice for {subject}"));
        }
    }
    Ok(())
}

/// Whether the package `from` links `to`, by itself or by way of others, as `lock` has it, the text of a `Cargo.lock`.
/// That file doesn't say what is for tests alone, so this can say yes too often, and never too seldom.
///
/// # Errors
///
/// `lock` doesn't have `from`.
fn links(lock: &str, from: &str, to: &str) -> Result<bool, String> {
    let mut seen = BTreeSet::new();
    let mut open =
        dependencies(lock, from).ok_or_else(|| format!("Cargo.lock doesn't have {from}"))?;
    while let Some(package) = open.pop() {
        if package == to {
            return Ok(true);
        }
        if seen.insert(package) {
            open.extend(dependencies(lock, package).unwrap_or_default());
        }
    }
    Ok(false)
}

/// The names of the packages that `package` depends on by itself, or `None` if `lock` doesn't have it.
fn dependencies<'a>(lock: &'a str, package: &str) -> Option<Vec<&'a str>> {
    let named = format!("\nname = \"{package}\"\n");
    let block = lock
        .split("[[package]]")
        .find(|block| block.starts_with(&named))?;
    let list = block
        .split_once("\ndependencies = [\n")
        .and_then(|(_, list)| list.split_once(']'))
        .map_or("", |(list, _)| list);
    // Each is ` "name",`, with a version behind the name where the file has two packages of it.
    let names = list.split('"').skip(1).step_by(2);
    Some(names.filter_map(|name| name.split(' ').next()).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_holds_every_notice_whole() {
        let file = write();
        for notice in NOTICES {
            assert!(file.contains(notice.text.trim_end()), "{}", notice.source);
            assert!(file.contains(notice.subject), "{}", notice.source);
        }
        for said in [
            "Copyright (c) 2017 The Rust Project Developers",
            "Copyright (c) 2020 The Rust Project Developers",
            "LLVM Exceptions to the Apache 2.0 License",
            "UNICODE LICENSE V3",
        ] {
            assert!(file.contains(said), "{said}");
        }
    }

    /// The text of the repository's file `name`, read now, and not the one that this library was built with.
    fn in_the_repository(name: &str) -> String {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::fs::read_to_string(root.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
    }

    /// What stands in the finished file right under the heading `heading`, up to the next one.
    fn under<'a>(file: &'a str, heading: &str) -> &'a str {
        let line = "-".repeat(78);
        let whole = format!("\n{line}\n{heading}\n{line}\n\n");
        let mut parts = file.split(&whole).skip(1);
        let under = parts.next().unwrap_or_else(|| panic!("no {heading:?}"));
        assert_eq!(parts.next(), None, "{heading:?} is there twice");
        under.split(&format!("\n\n{line}\n")).next().unwrap()
    }

    /// The two entries of the program that a person types into (TASKS item 444), each under the HCI Architect's heading
    /// and with the whole text of the file beside its data: the font's copyright notice and licence, and Unicode's
    /// licence for our own tables. That one isn't the text for Rust's tables: it names other years.
    #[test]
    fn the_program_s_font_and_tables_have_entries_of_their_own() {
        let file = write();
        for (heading, source, own) in [
            (
                "For the font Noto Sans, in the program that you type into:",
                "assets/fonts/noto-sans/OFL.txt",
                "Copyright 2022 The Noto Project Authors (https://github.com/notofonts/latin-greek-cyrillic)",
            ),
            (
                "For the program that you type into, its Unicode data:",
                "developer-tools/text-tables/data/ucd-18.0.0/license.txt",
                "Copyright \u{a9} 1991-2026 Unicode, Inc.",
            ),
        ] {
            let there = under(&file, heading);
            assert_eq!(there, in_the_repository(source).trim_end(), "{heading}");
            assert!(there.contains(own), "{heading}: {there}");
        }
        assert!(under(&file, FONT_HEADING).contains("SIL OPEN FONT LICENSE Version 1.1"));
        let rusts = under(&file, "For the Unicode data in Rust's core:");
        assert!(!rusts.contains("1991-2026"), "{rusts}");
        // The font's stands between the two on Unicode's data, so that nobody takes one for the other.
        let at = |heading: &str| file.find(heading).unwrap();
        assert!(at("For the Unicode data in Rust's core:") < at(FONT_HEADING));
        assert!(at(FONT_HEADING) < at("For the program that you type into, its Unicode data:"));
    }

    const FONT_HEADING: &str = "For the font Noto Sans, in the program that you type into:";

    /// A `Cargo.lock` in which the program links whatever is in `linked`, over one package between.
    fn lock_with(linked: &[&str]) -> String {
        let list: String = linked
            .iter()
            .map(|name| format!(" \"{name}\",\n"))
            .collect();
        format!(
            "# This file is made.\nversion = 4\n\n[[package]]\nname = \"other\"\nversion = \"1.0.0\"\ndependencies = [\n \"intuence-typography\",\n \"intuence-font\",\n]\n\n\
             [[package]]\nname = \"between\"\nversion = \"0.0.0\"\ndependencies = [\n \"typing-program\",\n{list}]\n\n\
             [[package]]\nname = \"intuence-typography\"\nversion = \"0.0.0\"\n\n\
             [[package]]\nname = \"typing-program\"\nversion = \"0.0.0\"\ndependencies = [\n \"between 0.0.0\",\n]\n"
        )
    }

    /// A package's notices are held to what its program holds. Whichever of the two is missing is named. A program that
    /// links the reader of fonts and has no font in it is refused as well, and so is a lock file without the program.
    #[test]
    fn a_notice_that_the_program_owes_and_that_is_missing_is_named() {
        let whole = write();
        let font = entry(FONT_SUBJECT, FONT_NOTICE);
        let tables = entry(TABLES_SUBJECT, TABLES_NOTICE);
        let (without_font, without_tables) = (whole.replace(&font, ""), whole.replace(&tables, ""));
        assert!(without_font.len() < whole.len() && without_tables.len() < whole.len());
        let with_a_font = [&b"code"[..], FONT, b"data"].concat();
        let mut with_a_wrong_font = with_a_font.clone();
        with_a_wrong_font[4 + FONT.len() - 1] ^= 1;

        let both = lock_with(&["intuence-typography", "intuence-font"]);
        let engine = lock_with(&["intuence-typography"]);
        let neither = lock_with(&["elsewhere"]);
        let lacks = |subject: &str| Err(format!("THIRD-PARTY.txt lacks the notice for {subject}"));
        for (text, program, lock, came) in [
            (&whole, &with_a_font, &both, Ok(())),
            (&without_font, &with_a_font, &both, lacks(FONT_SUBJECT)),
            (&without_tables, &with_a_font, &both, lacks(TABLES_SUBJECT)),
            // Each is asked for by itself.
            (&without_font, &with_a_font, &neither, lacks(FONT_SUBJECT)),
            (&without_tables, &with_a_font, &neither, Ok(())),
            (
                &without_tables,
                &b"code".to_vec(),
                &engine,
                lacks(TABLES_SUBJECT),
            ),
            (&without_font, &b"code".to_vec(), &engine, Ok(())),
        ] {
            assert_eq!(check(text, program, lock), came);
        }
        for program in [&b"code"[..], &with_a_wrong_font] {
            let refused = check(&whole, program, &both).unwrap_err();
            assert!(refused.contains("Noto Sans isn't found"), "{refused}");
        }
        let refused = check(&whole, b"code", "[[package]]\nname = \"other\"\n").unwrap_err();
        assert_eq!(refused, "Cargo.lock doesn't have typing-program");
        // An entry with another text under its heading is none.
        let rusts = NOTICES.last().unwrap().text;
        let other = whole.replace(&tables, &entry(TABLES_SUBJECT, rusts));
        assert_eq!(check(&other, &with_a_font, &both), lacks(TABLES_SUBJECT));
    }

    /// By the repository's own lock file the program links both. So neither look above is blind to it.
    #[test]
    fn the_program_links_the_text_engine_and_the_reader_of_fonts() {
        let lock = in_the_repository("Cargo.lock");
        for (package, linked) in [
            (TEXT_ENGINE, true),
            (FONT_READER, true),
            ("framekernel", false),
        ] {
            assert_eq!(links(&lock, PROGRAM, package), Ok(linked), "{package}");
        }
    }

    /// TASKS item 389: EDK2's notice is in the file whole, last, under the HCI Architect's heading; it is edk2's and
    /// OvmfPkg's `License.txt`, each under its path, with both copyright lines and BSD-2-Clause-Patent, and none of
    /// the other licences of QEMU's `edk2-licenses.txt`; and the opening's rows are at most 80 columns.
    #[test]
    fn edk2_s_notice_is_the_last_and_whole() {
        let file = write();
        let heading = "For the firmware's settings file, firmware-variables/528k.fd:\n";
        let at = file.find(heading).expect("EDK2's heading");
        assert!(file[at..].contains(EDK2_NOTICE.trim_end()));
        assert!(file.ends_with(&format!("{}\n", EDK2_NOTICE.trim_end())));
        for said in [
            "edk2/License.txt\nCopyright (c) 2019, TianoCore and contributors.  All rights reserved.\n",
            "edk2/OvmfPkg/License.txt\nCopyright (c) 2012 - 2019, Intel Corporation. All rights reserved.\n",
            "SPDX-License-Identifier: BSD-2-Clause-Patent\n",
        ] {
            assert!(EDK2_NOTICE.contains(said), "{said}");
        }
        assert_eq!(EDK2_NOTICE.matches("SPDX-License-Identifier:").count(), 2);
        for other in [
            "SPDX-License-Identifier: MIT",
            "SoftFloat",
            "OpenSSL",
            "Xen",
        ] {
            assert!(!EDK2_NOTICE.contains(other), "{other}");
        }
        assert_eq!(EDK2_NOTICE.lines().count(), 105);
        // CI's build of QEMU 11.1.3 made the same text. Since the pin moved, this holds it alone (TASKS item 379).
        assert_eq!(
            crate::manifest::sha256(EDK2_NOTICE.as_bytes()),
            "78803b4fe9e39e6ce2b5fd280930ca1e8e8b9a98dc094496f5226fad7582d4bb"
        );
        let opening = &file[..file.find("\n---").unwrap()];
        assert!(opening.lines().all(|row| row.len() <= 80 && row.is_ascii()));
        assert!(
            opening
                .contains("firmware-variables/528k.fd, which is\nQEMU 11.1.3's edk2-i386-vars.fd,")
        );
    }
}
