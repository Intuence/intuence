//! `THIRD-PARTY.txt`: the notices of the code and data in the package that this project did not
//! write.
//!
//! The code is the part of Rust's own library that the loader and the kernel link, and its
//! notices are named by the toolchain itself, in `share/doc/rust/COPYRIGHT-library.html` of Rust
//! 1.100.1. The texts are copies of the toolchain's files, and `cargo xtask package` compares
//! them with the installed toolchain's.
//!
//! The data is one file: the firmware's settings file, `firmware-variables/528k.fd`, which is
//! QEMU 11.1.3's `edk2-i386-vars.fd`, from EDK2, under BSD-2-Clause-Patent (TASKS item 389). Its
//! notice is `edk2/LICENSE`, edk2's and OvmfPkg's `License.txt` word for word from QEMU 11.1.3's
//! own `share/qemu/edk2-licenses.txt`. It is not the toolchain's, so it is not compared with the
//! toolchain's files: a host test here pins its SHA-256, and CI's build of QEMU 11.1.3 compared it
//! with its own until the pin moved (TASKS item 379). No lawyer has looked at this list.

use std::fmt::Write as _;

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

/// What EDK2's notice is for: the one data file in the package that this project did not write (TASKS item 389).
pub const EDK2_SUBJECT: &str = "the firmware's settings file, firmware-variables/528k.fd";

/// EDK2's notice: edk2's and OvmfPkg's `License.txt`, each under its path, word for word from QEMU 11.1.3's
/// `share/qemu/edk2-licenses.txt`, and nothing else of that file (TASKS item 389).
pub const EDK2_NOTICE: &str = include_str!("../edk2/LICENSE");

/// The whole file. Its opening is the HCI Architect's (TASKS item 389). It says that the settings file "is" QEMU
/// 11.1.3's `edk2-i386-vars.fd`, which is true while the package's file is a byte-for-byte copy, as a test of
/// `contents` holds it.
#[must_use]
pub fn write() -> String {
    let mut text = String::from(
        "Code and data in this package that its project did not write\n\
         \n\
         The loader and the kernel hold compiled parts of Rust's own library, at the\n\
         version that MANIFEST.txt names. Rust's project offers its library under the\n\
         MIT licence or the Apache licence 2.0, and this package uses it under the MIT\n\
         licence. Some parts have other terms.\n\
         Each of its notices is below, as the Rust project ships it.\n\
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
        .chain([(EDK2_SUBJECT, EDK2_NOTICE)]);
    for (subject, notice) in notices {
        let line = "-".repeat(78);
        // Writing to a `String` cannot fail.
        let _ = write!(
            text,
            "\n{line}\nFor {subject}:\n{line}\n\n{}\n",
            notice.trim_end()
        );
    }
    text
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
