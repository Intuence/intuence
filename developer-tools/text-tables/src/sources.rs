//! The files the tables are written from, each by its size and SHA-256 (ADR-0024 T4; owner item
//! 625). `docs/engineering/DATA_AND_FONT_INVENTORY.md` says where and when each was fetched.

use intuence_crypto::Sha256;

/// The version of the Unicode Standard that every source belongs to.
pub const UNICODE_VERSION: &str = "18.0.0";

/// Unicode's licence, kept beside the data files. The tables take its copyright line.
pub(crate) const LICENCE: &str = "license.txt";
pub(crate) const GRAPHEME_BREAK: &str = "auxiliary/GraphemeBreakProperty.txt";
pub(crate) const DERIVED_CORE: &str = "DerivedCoreProperties.txt";
pub(crate) const EMOJI: &str = "emoji/emoji-data.txt";
pub(crate) const LINE_BREAK: &str = "LineBreak.txt";
pub(crate) const EAST_ASIAN_WIDTH: &str = "EastAsianWidth.txt";
pub(crate) const UNICODE_DATA: &str = "UnicodeData.txt";

/// One file of Unicode's, as it was fetched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Source {
    /// Its path below the tool's data folder. For a data file, that is its path below
    /// `Public/18.0.0/ucd/` on Unicode's site.
    pub path: &'static str,
    /// Its size in bytes.
    pub size: usize,
    /// Its SHA-256, in lower-case hexadecimal.
    pub sha256: &'static str,
}

/// Every source of a table. Nothing matches an empty digest, so the tool writes nothing from a file
/// that is listed here without one.
pub const SOURCES: &[Source] = &[
    Source {
        path: LICENCE,
        size: 1_995,
        sha256: "e7a93b009565cfce55919a381437ac4db883e9da2126fa28b91d12732bc53d96",
    },
    Source {
        path: GRAPHEME_BREAK,
        size: 100_009,
        sha256: "0839dcb79e4ac639ecd538b1abf7c9d22e3f9dd265b7e182d33627aa4d75b45a",
    },
    Source {
        path: DERIVED_CORE,
        size: 1_159_889,
        sha256: "09c928886a178fcafd93c29e4bd59073a058e5a100b716d425cb563ab50f68c9",
    },
    Source {
        path: EMOJI,
        size: 108_719,
        sha256: "80d00f8e616a0ef27fd6b8de3b758c06383b5d917e2977709578e68baf733bf1",
    },
    Source {
        path: LINE_BREAK,
        size: 266_206,
        sha256: "ae8cf1970c73f3f1a12d77852df96c4b2b1723ca8b388e36bb5739250c6849de",
    },
    Source {
        path: EAST_ASIAN_WIDTH,
        size: 204_705,
        sha256: "a0cf29eacd00cfcaec4381c6b7c281685f18dbb4e7ff82b4076ccb342ca839aa",
    },
    Source {
        path: UNICODE_DATA,
        size: 2_243_593,
        sha256: "0736451de439ae7baf1425136617da495e09ee5afbe6e394374db7009ea08950",
    },
];

/// The two files with which the tests of `ui/typography` hold its rules. No table comes from them,
/// so [`write`](crate::write) never asks for one.
pub const TEST_FILES: &[Source] = &[
    Source {
        path: "auxiliary/GraphemeBreakTest.txt",
        size: 137_090,
        sha256: "b0cf047ee94485bbdc846de2b902f5f8a815f6b674f9d04223cddadd91c9df31",
    },
    Source {
        path: "auxiliary/LineBreakTest.txt",
        size: 3_178_750,
        sha256: "fd9ff9eca411080085b41471bba79ae19d9db2e16924f9770b8509f1affd3f95",
    },
];

/// The listed source at `path`.
pub(crate) fn named(path: &str) -> Result<&'static Source, String> {
    SOURCES
        .iter()
        .find(|source| source.path == path)
        .ok_or_else(|| format!("{path}: not a listed source"))
}

impl Source {
    /// Whether `bytes` are this file, to the byte.
    pub fn check(&self, bytes: &[u8]) -> Result<(), String> {
        if bytes.len() != self.size {
            return Err(format!(
                "{}: {} bytes, and the list says {}",
                self.path,
                bytes.len(),
                self.size
            ));
        }
        let found = hex(&Sha256::digest(bytes));
        if found != self.sha256 {
            return Err(format!(
                "{}: its SHA-256 is {found}, and the list says {}",
                self.path, self.sha256
            ));
        }
        Ok(())
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// FIPS 180-4's example message "abc", and its published digest.
    const ABC: Source = Source {
        path: "abc",
        size: 3,
        sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
    };

    #[test]
    fn only_the_listed_bytes_pass() {
        assert_eq!(ABC.check(b"abc"), Ok(()));
        let changed = ABC.check(b"abd").unwrap_err();
        assert!(changed.contains("its SHA-256 is"), "{changed}");
        let longer = ABC.check(b"abcd").unwrap_err();
        assert!(longer.contains("4 bytes"), "{longer}");
    }

    #[test]
    fn a_file_without_a_digest_is_refused() {
        let empty = Source {
            path: "none",
            size: 0,
            sha256: "",
        };
        assert!(empty.check(b"").is_err());
    }

    #[test]
    fn each_path_is_listed_once() {
        let all = || SOURCES.iter().chain(TEST_FILES);
        for source in all() {
            let same = all().filter(|other| other.path == source.path);
            assert_eq!(same.count(), 1, "{}", source.path);
        }
    }
}
