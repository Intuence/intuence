//! US English.

use crate::{Layout, Row, Types};

/// A key that Caps Lock acts on.
const fn letter(usage: u16, plain: &'static str, shifted: &'static str) -> Row {
    Row {
        letter: true,
        ..key(usage, plain, shifted)
    }
}

/// A key with a second sign under Shift. The right Alt key makes every key of this layout silent.
const fn key(usage: u16, plain: &'static str, shifted: &'static str) -> Row {
    Row {
        usage,
        letter: false,
        layers: [
            Types::Words(plain),
            Types::Words(shifted),
            Types::Nothing,
            Types::Nothing,
        ],
    }
}

/// A key that Shift does not change.
const fn same(usage: u16, words: &'static str) -> Row {
    key(usage, words, words)
}

/// The US layout. Letters are capitals when Shift or Caps Lock is on but not both. On the number
/// pad, Shift changes nothing (ADR-0024 T12).
pub static US: Layout = Layout {
    rows: &[
        letter(0x04, "a", "A"),
        letter(0x05, "b", "B"),
        letter(0x06, "c", "C"),
        letter(0x07, "d", "D"),
        letter(0x08, "e", "E"),
        letter(0x09, "f", "F"),
        letter(0x0A, "g", "G"),
        letter(0x0B, "h", "H"),
        letter(0x0C, "i", "I"),
        letter(0x0D, "j", "J"),
        letter(0x0E, "k", "K"),
        letter(0x0F, "l", "L"),
        letter(0x10, "m", "M"),
        letter(0x11, "n", "N"),
        letter(0x12, "o", "O"),
        letter(0x13, "p", "P"),
        letter(0x14, "q", "Q"),
        letter(0x15, "r", "R"),
        letter(0x16, "s", "S"),
        letter(0x17, "t", "T"),
        letter(0x18, "u", "U"),
        letter(0x19, "v", "V"),
        letter(0x1A, "w", "W"),
        letter(0x1B, "x", "X"),
        letter(0x1C, "y", "Y"),
        letter(0x1D, "z", "Z"),
        key(0x1E, "1", "!"),
        key(0x1F, "2", "@"),
        key(0x20, "3", "#"),
        key(0x21, "4", "$"),
        key(0x22, "5", "%"),
        key(0x23, "6", "^"),
        key(0x24, "7", "&"),
        key(0x25, "8", "*"),
        key(0x26, "9", "("),
        key(0x27, "0", ")"),
        same(0x28, "\n"), // Enter
        same(0x2C, " "),
        key(0x2D, "-", "_"),
        key(0x2E, "=", "+"),
        key(0x2F, "[", "{"),
        key(0x30, "]", "}"),
        key(0x31, "\\", "|"),
        key(0x33, ";", ":"),
        key(0x34, "'", "\""),
        key(0x35, "`", "~"),
        key(0x36, ",", "<"),
        key(0x37, ".", ">"),
        key(0x38, "/", "?"),
        // The number pad.
        same(0x54, "/"),
        same(0x55, "*"),
        same(0x56, "-"),
        same(0x57, "+"),
        same(0x58, "\n"),
        same(0x59, "1"),
        same(0x5A, "2"),
        same(0x5B, "3"),
        same(0x5C, "4"),
        same(0x5D, "5"),
        same(0x5E, "6"),
        same(0x5F, "7"),
        same(0x60, "8"),
        same(0x61, "9"),
        same(0x62, "0"),
        same(0x63, "."),
    ],
    fits: &[],
};
