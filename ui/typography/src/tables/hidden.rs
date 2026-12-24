// SPDX-License-Identifier: Unicode-3.0
// Copyright © 1991-2026 Unicode, Inc.

//! The characters that nobody sees: ADR-0024 T3 (d)'s list, as ranges.
//!
//! Written by `developer-tools/text-tables`, and never changed by hand. From the data files
//! of Unicode 18.0.0, each named by its SHA-256:
//! - `auxiliary/GraphemeBreakProperty.txt`:
//!   `0839dcb79e4ac639ecd538b1abf7c9d22e3f9dd265b7e182d33627aa4d75b45a`
//! - `DerivedCoreProperties.txt`:
//!   `09c928886a178fcafd93c29e4bd59073a058e5a100b716d425cb563ab50f68c9`
//! - `UnicodeData.txt`:
//!   `0736451de439ae7baf1425136617da495e09ee5afbe6e394374db7009ea08950`

/// The first and the last code point of each range, in order. Behind it stands what is in it, by
/// general category: `free` is a place without a character, which Unicode keeps for hidden ones.
#[rustfmt::skip]
pub(crate) static RANGES: [(u32, u32); 22] = [
    (0x0000, 0x001F), // Cc
    (0x007F, 0x00A0), // Cc, Zs
    (0x00AD, 0x00AD), // Cf
    (0x034F, 0x034F), // Mn
    (0x061C, 0x061C), // Cf
    (0x115F, 0x1160), // Lo
    (0x1680, 0x1680), // Zs
    (0x17B4, 0x17B5), // Mn
    (0x180B, 0x180F), // Cf, Mn
    (0x2000, 0x200F), // Cf, Zs
    (0x2028, 0x202F), // Cf, Zl, Zp, Zs
    (0x205F, 0x206F), // Cf, Zs, free
    (0x3000, 0x3000), // Zs
    (0x3164, 0x3164), // Lo
    (0xFE00, 0xFE0F), // Mn
    (0xFEFF, 0xFEFF), // Cf
    (0xFFA0, 0xFFA0), // Lo
    (0xFFF0, 0xFFFB), // Cf, free
    (0x13430, 0x1343F), // Cf
    (0x1BCA0, 0x1BCA3), // Cf
    (0x1D173, 0x1D17A), // Cf
    (0xE0000, 0xE0FFF), // Cf, Mn, free
];
