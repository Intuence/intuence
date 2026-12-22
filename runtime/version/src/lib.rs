//! The canonical Intuence Operating System release identity (CLAUDE.md §62–§63).
//!
//! Every constant except the two names and [`STAGE`] is generated from the repository's `intuence-version.toml`,
//! the only place a version is written by hand: `cargo xtask version` writes `generated.rs`,
//! and `cargo xtask check` fails when the two are out of step. The crate has no build script,
//! so nothing an image links depends on a program built for the host (TASKS item 44). The
//! release version and the compatibility identifiers are independent numbers (VNBF-R8).
#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

/// Product name.
pub const PRODUCT: &str = "Intuence Operating System";

/// The name a tester sees (TASKS items 253 and 255), in this one place: on the alpha's screens,
/// and in the package's, its folder's and its log's names. Since the rename (owner items 432 and
/// 449), it is the same as [`PRODUCT`].
pub const PUBLIC_NAME: &str = "Intuence Operating System";

include!("generated.rs");

/// What this build is. [`VERSION_PRE`] is read for it here, and nowhere else.
pub const STAGE: Stage = Stage::of(VERSION_PRE);

/// What a version's pre-release text says a build is (TASKS items 393 and 403). The word in the name of the package's
/// folder and the words in the title a tester sees both come from this one answer, so they cannot disagree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// The text is `alpha.` and a number from 1, and nothing else: the alpha of that number.
    Alpha(u32),
    /// Any other text. This is the default, so that a text nobody planned for never passes for an alpha.
    NotAnAlpha,
    /// No text: a release.
    Release,
}

impl Stage {
    /// What the pre-release text `pre` says. A number that starts with 0, or that a `u32` cannot hold, is no alpha's.
    #[must_use]
    pub const fn of(pre: &str) -> Self {
        let text = pre.as_bytes();
        if text.is_empty() {
            return Self::Release;
        }
        let [b'a', b'l', b'p', b'h', b'a', b'.', digits @ ..] = text else {
            return Self::NotAnAlpha;
        };
        if !matches!(digits, [b'1'..=b'9', ..]) {
            return Self::NotAnAlpha;
        }
        let mut number = 0u32;
        let mut rest = digits;
        while let [digit, after @ ..] = rest {
            if !digit.is_ascii_digit() {
                return Self::NotAnAlpha;
            }
            let Some(tens) = number.checked_mul(10) else {
                return Self::NotAnAlpha;
            };
            let Some(sum) = tens.checked_add((*digit - b'0') as u32) else {
                return Self::NotAnAlpha;
            };
            number = sum;
            rest = after;
        }
        Self::Alpha(number)
    }

    /// Its word in the name of the package's folder: `alpha-1`, or `dev`. A release has none yet.
    #[must_use]
    pub const fn folder(self) -> Option<Words> {
        self.words("alpha-", "dev")
    }

    /// Its words in the title: `Alpha 1`, or `not an alpha`, which says nothing of the version. A release has none yet.
    /// Nothing but this crate's test uses them until TASKS item 403 puts them in the title.
    #[must_use]
    pub const fn title(self) -> Option<Words> {
        self.words("Alpha ", "not an alpha")
    }

    const fn words(self, alpha: &'static str, other: &'static str) -> Option<Words> {
        match self {
            Self::Alpha(number) => Some(Words {
                text: alpha,
                number: Some(number),
            }),
            Self::NotAnAlpha => Some(Words {
                text: other,
                number: None,
            }),
            Self::Release => None,
        }
    }
}

/// What [`Stage::folder`] and [`Stage::title`] give, to be written with `{}`: a text, and an alpha's number after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Words {
    text: &'static str,
    number: Option<u32>,
}

impl core::fmt::Display for Words {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.text)?;
        match self.number {
            Some(number) => write!(f, "{number}"),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
#[path = "../manifest.rs"]
mod manifest;

#[cfg(test)]
mod tests {
    use super::manifest::{SemVer, parse, render};
    use super::*;

    const VALID: &str = r#"
# comment
[release]
version = "1.2.3-rc.1"   # trailing comment
build = 42
security-version = 7

[compatibility]
vnbf-format = "1.0"
boot-info = "0.1"
user-abi = "0.1"
"#;

    /// Replaces the first occurrence of `from` in [`VALID`].
    fn variant(from: &str, to: &str) -> String {
        assert!(VALID.contains(from), "{from:?} not in VALID");
        VALID.replacen(from, to, 1)
    }

    fn error_of(text: &str) -> String {
        parse(text).expect_err("expected a parse error")
    }

    /// TASKS item 393's rule. The folder's word and the title's words are given together for each text, so a rule that
    /// changes one without the other fails here, and so does one that takes more texts for an alpha: with `alpha.1.dev`
    /// taken for Alpha 1, the build after Alpha 1 would carry its name. No text panics.
    #[test]
    fn the_folder_and_the_title_agree() {
        let words = |pre: &str| {
            let stage = Stage::of(pre);
            [stage.folder(), stage.title()].map(|words| words.map(|words| words.to_string()))
        };
        let both = |folder: &str, title: &str| [folder, title].map(|words| Some(words.to_owned()));
        for (pre, folder, title) in [
            ("alpha.1", "alpha-1", "Alpha 1"),
            ("alpha.12", "alpha-12", "Alpha 12"),
            // The largest number there can be.
            ("alpha.4294967295", "alpha-4294967295", "Alpha 4294967295"),
        ] {
            assert_eq!(words(pre), both(folder, title), "{pre:?}");
        }
        for pre in [
            "alpha.1.dev",
            "dev",
            "alpha",
            "alpha.",
            "alpha.0",
            "alpha.01",
            // One more than a `u32` holds, and a number ten times as long.
            "alpha.4294967296",
            "alpha.42949672950",
            "alpha.1a",
            "alpha.1.2",
            "alpha.+1",
            "alpha-1",
            "Alpha.1",
            "rc.1",
        ] {
            assert_eq!(words(pre), both("dev", "not an alpha"), "{pre:?}");
        }
        // A release has no words yet, for either.
        assert_eq!(Stage::of(""), Stage::Release);
        assert_eq!(words(""), [None, None]);
    }

    #[test]
    fn generated_constants_match_the_repository_file() {
        let m = parse(include_str!("../../../intuence-version.toml"))
            .expect("intuence-version.toml is valid");
        assert_eq!(m.version.text(), VERSION);
        assert_eq!(
            (m.version.major, m.version.minor, m.version.patch),
            (VERSION_MAJOR, VERSION_MINOR, VERSION_PATCH)
        );
        assert_eq!(m.version.pre, VERSION_PRE);
        assert_eq!(m.build, BUILD);
        assert_eq!(m.security_version, SECURITY_VERSION);
        assert_eq!(m.vnbf_format, (VNBF_FORMAT_MAJOR, VNBF_FORMAT_MINOR));
        assert_eq!(m.boot_info, (BOOT_INFO_MAJOR, BOOT_INFO_MINOR));
        assert_eq!(m.user_abi, (USER_ABI_MAJOR, USER_ABI_MINOR));
    }

    /// The crate's own form of `cargo xtask check`'s version gate: the file it includes is, to
    /// the byte, what the generator writes from the repository's file.
    #[test]
    fn the_generated_file_is_what_the_generator_writes() {
        let m = parse(include_str!("../../../intuence-version.toml"))
            .expect("intuence-version.toml is valid");
        assert_eq!(
            render(&m),
            include_str!("generated.rs"),
            "run `cargo xtask version`"
        );
    }

    #[test]
    fn the_generated_text_is_a_function_of_the_file_alone() {
        let text = render(&parse(VALID).unwrap());
        assert_eq!(
            text.lines().next(),
            Some("// Generated by `cargo xtask version` from intuence-version.toml. Do not edit.")
        );
        assert!(text.contains("pub const VERSION: &str = \"1.2.3-rc.1\";\n"));
        assert!(text.contains("pub const VERSION_PRE: &str = \"rc.1\";\n"));
        assert!(text.contains("pub const BUILD: u64 = 42;\n"));
        assert!(text.contains("pub const SECURITY_VERSION: u32 = 7;\n"));
        assert!(text.contains("pub const BOOT_INFO_MINOR: u16 = 1;\n"));
        // The same file, the same text.
        assert_eq!(render(&parse(VALID).unwrap()), text);
    }

    #[test]
    fn parses_a_valid_file() {
        let m = parse(VALID).unwrap();
        assert_eq!(
            m.version,
            SemVer {
                major: 1,
                minor: 2,
                patch: 3,
                pre: "rc.1".into()
            }
        );
        assert_eq!(m.version.text(), "1.2.3-rc.1");
        assert_eq!(
            (m.build, m.security_version, m.vnbf_format),
            (42, 7, (1, 0))
        );
    }

    #[test]
    fn release_version_without_pre_release() {
        let m = parse(&variant(r#""1.2.3-rc.1""#, r#""2.0.0""#)).unwrap();
        assert_eq!(m.version.text(), "2.0.0");
        assert!(m.version.pre.is_empty());
    }

    #[test]
    fn rejects_unknown_duplicate_missing_and_stray_keys() {
        assert!(
            error_of(&variant("build = 42", "build = 42\nchannel = \"x\""))
                .contains("unknown key `channel`")
        );
        assert!(
            error_of(&variant("build = 42", "build = 42\nbuild = 43"))
                .contains("duplicate key `build`")
        );
        assert!(error_of(&variant("build = 42\n", "")).contains("missing key `build`"));
        assert!(error_of("version = \"1.0.0\"\n").contains("outside any section"));
    }

    #[test]
    fn rejects_unknown_and_duplicate_sections() {
        assert!(
            error_of(&variant("[compatibility]", "[extra]")).contains("unknown section [extra]")
        );
        assert!(error_of(&format!("{VALID}\n[release]\n")).contains("duplicate section [release]"));
        assert!(
            error_of(&variant("[compatibility]", "[compatibility"))
                .contains("unterminated section")
        );
    }

    #[test]
    fn rejects_bad_semver() {
        for (bad, why) in [
            ("1.2", "MAJOR.MINOR.PATCH"),
            ("1.2.3.4", "MAJOR.MINOR.PATCH"),
            ("01.2.3", "leading zero"),
            ("1.2.3+build.5", "build metadata"),
            ("1.2.3-", "empty pre-release"),
            ("1.2.3-rc..1", "empty pre-release"),
            ("1.2.3-rc.01", "leading zero in numeric pre-release"),
            ("1.2.3-rc_1", "invalid character"),
            ("1.x.3", "non-negative integer"),
        ] {
            let e = error_of(&variant(r#""1.2.3-rc.1""#, &format!("{bad:?}")));
            assert!(e.contains(why), "{bad}: {e}");
            assert!(e.starts_with("intuence-version.toml:4:"), "{bad}: {e}");
        }
        // Hyphens are valid inside pre-release identifiers.
        assert!(parse(&variant(r#""1.2.3-rc.1""#, r#""1.2.3-dev-x.2""#)).is_ok());
    }

    #[test]
    fn rejects_bad_values() {
        assert!(error_of(&variant("build = 42", "build = 042")).contains("leading zero"));
        assert!(error_of(&variant("build = 42", "build = -1")).contains("non-negative integer"));
        assert!(error_of(&variant("build = 42", "build = 4_2")).contains("unexpected text"));
        assert!(error_of(&variant("build = 42", "build = \"42\"")).contains("must be an integer"));
        assert!(
            error_of(&variant("build = 42", "build = 18446744073709551616")).contains("64 bits")
        );
        assert!(
            error_of(&variant(
                "security-version = 7",
                "security-version = 4294967296"
            ))
            .contains("32 bits")
        );
        assert!(error_of(&variant(r#""1.0""#, "1")).contains("must be a string"));
        assert!(error_of(&variant(r#""1.0""#, r#""1.0.0""#)).contains("non-negative integer"));
        assert!(error_of(&variant(r#""1.0""#, r#""65536.0""#)).contains("16 bits"));
        assert!(error_of(&variant(r#""1.2.3-rc.1""#, r#""1.2.3"#)).contains("unterminated string"));
        assert!(error_of(&variant(r#""1.2.3-rc.1""#, r#""1.2.3\n""#)).contains("escape"));
        assert!(error_of(&variant("build = 42", "build = 42 extra")).contains("unexpected text"));
        assert!(error_of(&variant("build = 42", "build")).contains("expected `key = value`"));
    }
}
