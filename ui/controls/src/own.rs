//! The program's own words, which nothing from outside can pass for (ADR-0024 T3 (d) and T6 (a)).

/// Words that stand in the program's source. Made by [`own!`](macro@crate::own), and by nothing at
/// run time.
///
/// A control's name is of this type. So a control without a name can't be written: words that are
/// empty or blank do not build. For now neither do characters outside visible ASCII and the space,
/// since telling the invisible ones among them needs the text engine's table, and that can't be
/// asked while a program is built. This comes with the first other language.
///
/// ```
/// let name = intuence_controls::own!("Type something");
/// assert_eq!(name.words(), "Type something");
/// ```
///
/// Blank words do not build, and neither does a character that ends a line. Only the words differ
/// from the example above, so nothing else can be why they don't:
///
/// ```compile_fail
/// let name = intuence_controls::own!("   ");
/// ```
///
/// ```compile_fail
/// let name = intuence_controls::own!("Type\nsomething");
/// ```
///
/// A text that is read at run time can't become one, even from memory that lives as long as the
/// program. The first of these two builds:
///
/// ```
/// fn name_of_a_file(_read: &'static str) -> intuence_controls::Own {
///     intuence_controls::own!("A file")
/// }
/// ```
///
/// ```compile_fail
/// fn name_of_a_file(read: &'static str) -> intuence_controls::Own {
///     intuence_controls::Own(read)
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Own(&'static str);

impl Own {
    /// The words of `W`. [`own!`](macro@crate::own) is the way to write this.
    pub const fn of<W: Written>() -> Self {
        const {
            assert!(
                can_be_a_name(W::WORDS),
                "a control's words are visible ASCII and spaces, and not blank"
            );
        }
        Self(W::WORDS)
    }

    pub const fn words(self) -> &'static str {
        self.0
    }
}

/// Words that are fixed when the program is built.
pub trait Written {
    const WORDS: &'static str;
}

/// The program's own words, from a string that is written out in its source: `own!("Exit")`.
#[macro_export]
macro_rules! own {
    ($words:literal) => {{
        enum Here {}
        impl $crate::Written for Here {
            const WORDS: &'static str = $words;
        }
        $crate::Own::of::<Here>()
    }};
}

/// Visible ASCII and spaces, with something visible among them.
const fn can_be_a_name(words: &str) -> bool {
    let mut bytes = words.as_bytes();
    let mut visible = false;
    while let Some((byte, rest)) = bytes.split_first() {
        match *byte {
            b' ' => {}
            b'!'..=b'~' => visible = true,
            _ => return false,
        }
        bytes = rest;
    }
    visible
}

#[cfg(test)]
mod tests {
    use super::can_be_a_name;

    #[test]
    fn what_can_be_a_name() {
        for good in ["Exit", "a", " a ", "~", "Type something"] {
            assert!(can_be_a_name(good), "{good:?}");
        }
        // Nothing, blanks, characters that end a line or steer, and those that no table covers yet:
        // a hidden space, a sign that turns the direction, and a visible letter.
        for bad in [
            "",
            " ",
            "   ",
            "a\n",
            "\u{7F}",
            "a\t",
            "\u{200B}",
            "a\u{202E}",
            "é",
        ] {
            assert!(!can_be_a_name(bad), "{bad:?}");
        }
    }
}
