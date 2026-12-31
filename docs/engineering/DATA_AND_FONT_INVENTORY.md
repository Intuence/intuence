# Data and font inventory

The 28 files from outside that the text engine of ADR-0024 may use: 25 files of Unicode's data and 3 fonts. This page says which files these are, under which licences the owner accepted them, and, once a file is here, where it came from and what its bytes are. Firmware has its own page, `FIRMWARE_INVENTORY.md`.

**Since 2026-12-23 nine of the 28 files are here,** with both licence texts: eight of Unicode's and one font (owner item 630). The Founder session fetched them, once. The other 19 have not been fetched. A file's row is filled in by the change that brings the file into the repository. Unicode's eight and its licence came in with TASKS item 441, and the font and its licence with TASKS item 442.

## What the owner accepted

| | Unicode's data | The font Noto Sans |
|---|---|---|
| **Licence** | Unicode License v3 (`Unicode-3.0`) | SIL Open Font License 1.1 (`OFL-1.1`) |
| **Its text** | `https://www.unicode.org/license.txt` | `https://openfontlicense.org/open-font-license-official-text/`, and `OFL.txt` beside each font |
| **Files** | 25, all of Unicode 18.0.0 | 3, each unchanged |
| **Accepted by** | The owner, on 2026-12-23 (owner item 625) | The same |

- **No lawyer has looked at either licence,** and the owner knew that. The open questions (A-1 to A-9 in the research ledger `docs/research/2026-12-22-fonts-and-unicode-data.md`) go to an attorney before the first full release.
- **The yes covers these files, under these licences.** Another file, another version of Unicode or other terms are a new question to the owner. A newer version of one of the three fonts, under the same licence and from the same place, goes to the Founder session before it is fetched.
- **What the owner saw** was the Founder session's summary: the two licences with their links, what each allows and asks, "25 files, about 26 MB", "3 files, about 0.8 MB: English, Hindi and Telugu", and that no lawyer has looked. On the same day, after the yes, the owner was sent the list of names. The list of names below was written by the HCI Architect session, and the rule on versions is the Founder session's.
- **Owner item 628, of the same day, is about papers and not about files.** It lets the font's reader for Alpha 2 be written now from the published descriptions of the font format. None of those papers goes into the repository. The pages that are read for it are listed in the provenance entry of the reader's crate, and not here.

## The rules for fetching

The Founder session set them on 2026-12-23.

1. **Each group only when its work starts,** and nothing ahead of time.
2. **One session fetches a group, once.** It reads the site's robots rules first, asks for one file at a time, and gives a generic name. The first refusal ends it.
3. **The licence's text comes first** and stays beside the files. If it is not version 3 for Unicode, or not version 1.1 for the font, it stops there.
4. **The row of each file is filled in at once:** the address it came from, the date in UTC, its size in bytes, its SHA-256 and its place in the repository. The licence's notice goes with every copy, and so into the third-party notices of whatever carries the file or a table made from it.
5. **The address of a font is named to the Founder session before the first request.** A font stays as it is, byte for byte.

## The licence texts

| Text | Address | Fetched | Size in bytes | SHA-256 | In the repository as |
|---|---|---|---|---|---|
| Unicode License v3 | `https://www.unicode.org/license.txt` | 2026-12-23 | 1,995 | `e7a93b009565cfce55919a381437ac4db883e9da2126fa28b91d12732bc53d96` | `developer-tools/text-tables/data/ucd-18.0.0/license.txt` |
| OFL 1.1, for Noto Sans | `https://raw.githubusercontent.com/notofonts/latin-greek-cyrillic/2c06cdbe75ce8e1666e67d4cde87fc84c8b22ff3/OFL.txt` | 2026-12-23 | 4,396 | `cee9892f9f0cc8fe882c9e9537ee6a89621d86ee7ceaf70b02e2b2b1c25c061a` | `assets/fonts/noto-sans/OFL.txt` |
| OFL 1.1, for Noto Sans Devanagari | `OFL.txt` of `github.com/notofonts/devanagari` | not yet | | | |
| OFL 1.1, for Noto Sans Telugu | `OFL.txt` of `github.com/notofonts/telugu` | not yet | | | |

The repository already carries Unicode's licence for the tables inside Rust's own library (`developer-tools/alpha-package/notices/unicode-3.0.txt`). These files get the text as it stands on the day they are fetched.

## Unicode 18.0.0: 25 files

Each address begins with `https://www.unicode.org/Public/18.0.0/ucd/`. The listed sizes are Unicode's own, rounded, as read on 2026-12-22.

### Alpha 2: letters and line breaks (8 files)

| File, after that address | Used for | Listed size | Fetched | Size in bytes | SHA-256 | In the repository as |
|---|---|---|---|---|---|---|
| `auxiliary/GraphemeBreakProperty.txt` | Letters | 98 KB | 2026-12-23 | 100,009 | `0839dcb79e4ac639ecd538b1abf7c9d22e3f9dd265b7e182d33627aa4d75b45a` | `developer-tools/text-tables/data/ucd-18.0.0/auxiliary/GraphemeBreakProperty.txt` |
| `DerivedCoreProperties.txt` | Letters | 1.1 MB | 2026-12-23 | 1,159,889 | `09c928886a178fcafd93c29e4bd59073a058e5a100b716d425cb563ab50f68c9` | `developer-tools/text-tables/data/ucd-18.0.0/DerivedCoreProperties.txt` |
| `emoji/emoji-data.txt` | Letters and line breaks | 106 KB | 2026-12-23 | 108,719 | `80d00f8e616a0ef27fd6b8de3b758c06383b5d917e2977709578e68baf733bf1` | `developer-tools/text-tables/data/ucd-18.0.0/emoji/emoji-data.txt` |
| `auxiliary/GraphemeBreakTest.txt` | Test of letters | 134 KB | 2026-12-23 | 137,090 | `b0cf047ee94485bbdc846de2b902f5f8a815f6b674f9d04223cddadd91c9df31` | `developer-tools/text-tables/data/ucd-18.0.0/auxiliary/GraphemeBreakTest.txt` |
| `LineBreak.txt` | Line breaks | 260 KB | 2026-12-23 | 266,206 | `ae8cf1970c73f3f1a12d77852df96c4b2b1723ca8b388e36bb5739250c6849de` | `developer-tools/text-tables/data/ucd-18.0.0/LineBreak.txt` |
| `EastAsianWidth.txt` | Line breaks | 200 KB | 2026-12-23 | 204,705 | `a0cf29eacd00cfcaec4381c6b7c281685f18dbb4e7ff82b4076ccb342ca839aa` | `developer-tools/text-tables/data/ucd-18.0.0/EastAsianWidth.txt` |
| `UnicodeData.txt` | Line breaks, and the signs for hidden characters | 2.0 MB | 2026-12-23 | 2,243,593 | `0736451de439ae7baf1425136617da495e09ee5afbe6e394374db7009ea08950` | `developer-tools/text-tables/data/ucd-18.0.0/UnicodeData.txt` |
| `auxiliary/LineBreakTest.txt` | Test of line breaks | 3.0 MB | 2026-12-23 | 3,178,750 | `fd9ff9eca411080085b41471bba79ae19d9db2e16924f9770b8509f1affd3f95` | `developer-tools/text-tables/data/ucd-18.0.0/auxiliary/LineBreakTest.txt` |

**The head of `DerivedCoreProperties.txt` was read before anything else.** ADR-0024 (T3 (d)) needs the characters of the property Variation_Selector. It counts on the property Default_Ignorable_Code_Point in this file to cover them. Checked on 2026-12-24: it does. So nobody fetches another file for it.

### Alpha 3: words (2 files)

| File, after that address | Used for | Listed size | Fetched | Size in bytes | SHA-256 | In the repository as |
|---|---|---|---|---|---|---|
| `auxiliary/WordBreakProperty.txt` | Words | 113 KB | not yet | | | |
| `auxiliary/WordBreakTest.txt` | Test of words | 315 KB | not yet | | | |

### Comparing texts (3 files)

| File, after that address | Used for | Listed size | Fetched | Size in bytes | SHA-256 | In the repository as |
|---|---|---|---|---|---|---|
| `DerivedNormalizationProps.txt` | Normalization | 1.3 MB | not yet | | | |
| `CompositionExclusions.txt` | Normalization | 9 KB | not yet | | | |
| `NormalizationTest.txt` | Test of normalization | 2.7 MB | not yet | | | |

### Telling scripts apart (4 files)

| File, after that address | Used for | Listed size | Fetched | Size in bytes | SHA-256 | In the repository as |
|---|---|---|---|---|---|---|
| `Scripts.txt` | The script of a letter | 191 KB | not yet | | | |
| `ScriptExtensions.txt` | Letters that several scripts share | 21 KB | not yet | | | |
| `PropertyValueAliases.txt` | Names and short codes of scripts | 82 KB | not yet | | | |
| `PropertyAliases.txt` | Names of properties | 10 KB | not yet | | | |

### Hindi and Telugu (2 files)

| File, after that address | Used for | Listed size | Fetched | Size in bytes | SHA-256 | In the repository as |
|---|---|---|---|---|---|---|
| `IndicSyllabicCategory.txt` | What a sign does in a syllable | 85 KB | not yet | | | |
| `IndicPositionalCategory.txt` | Where a sign stands | 51 KB | not yet | | | |

### Arabic, and text from right to left (6 files)

| File, after that address | Used for | Listed size | Fetched | Size in bytes | SHA-256 | In the repository as |
|---|---|---|---|---|---|---|
| `extracted/DerivedBidiClass.txt` | Direction | 172 KB | not yet | | | |
| `BidiBrackets.txt` | Brackets in mixed directions | 9 KB | not yet | | | |
| `BidiMirroring.txt` | Signs that turn round | 27 KB | not yet | | | |
| `ArabicShaping.txt` | How Arabic letters join | 41 KB | not yet | | | |
| `BidiTest.txt` | Test of direction, by class | 7.6 MB | not yet | | | |
| `BidiCharacterTest.txt` | Test of direction, by character | 6.6 MB | not yet | | | |

## Noto Sans: 3 files

Each path is in the repository `notofonts.github.io` of `github.com/notofonts`. The versions and sizes are as the Noto project's page listed them on 2026-12-22.

| File | When | Version on 2026-12-22 | Listed size | Address | Fetched | Size in bytes | SHA-256 | In the repository as |
|---|---|---|---|---|---|---|---|---|
| `fonts/NotoSans/unhinted/ttf/NotoSans-Regular.ttf` | Alpha 2, when the work on the font's reader starts | 2.015 | 431 KB | `https://raw.githubusercontent.com/notofonts/notofonts.github.io/fbe71b8489db71939ab646f91dd3fb6e8d9cdc82/fonts/NotoSans/unhinted/ttf/NotoSans-Regular.ttf` | 2026-12-23 | 431,364 | `f3961a9cde016d41a4879aecda1474d3a36d6bf54fa0e4643de029cc2248b0e8` | `assets/fonts/noto-sans/NotoSans-Regular.ttf` |
| `fonts/NotoSansDevanagari/unhinted/ttf/NotoSansDevanagari-Regular.ttf` | With Hindi | 2.007 | 184 KB | | not yet | | | |
| `fonts/NotoSansTelugu/unhinted/ttf/NotoSansTelugu-Regular.ttf` | With Telugu | 2.005 | 165 KB | | not yet | | | |

**The same file name exists in several builds.** The ones to fetch are the builds without instructions ("unhinted"), as ADR-0024 chose them (T2 (h)). The build of `NotoSans-Regular.ttf` with instructions was listed at 621.6 kB.

**Which version of a font is fetched,** by the Founder session's rules of 2026-12-23:

1. **`NotoSans-Regular.ttf`** is fetched in version 2.015, as ADR-0024 chose it. If that is no longer offered, the newer one goes to the Founder session first.
2. **The fonts for Hindi and Telugu** are fetched in the version of the day on which their work starts. The versions in the table are only those of 2026-12-22.
3. **For all three:** the same file name, the same build without instructions, an `OFL.txt` that is still version 1.1 with the same terms, and the address with the Founder session before the request. Any other difference is a new question to the owner.
4. **Once a font is in the repository,** its SHA-256 is fixed. Changing it is a change of its own.

The font for Arabic is not in this list. It is a question for later.
