# TASKS item 445: keyboard layouts as a small machine with a memory

- **Files:** `src/lib.rs` (rewritten: `Keyboard`, `Layout` and what they need, in place of `to_char`), `src/us.rs` and
  `src/tests.rs` (new; the US keys and the earlier tests moved there)
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6, 2026-12-23
- **Applicable specifications:** the USB HID Usage Tables 1.7, section 10, as the crate's row has them. No usage number is
  new except those of keys that the crate now names
- **Architecture decision:** ADR-0024 T11 and T12; ADR-0022 I3
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it. The coordinating session, an AI session: read every file of the change before its
  first run, and each later difference before the run that tested it, 2026-12-23
- **Licensing status:** unchanged
- **Test evidence:** one turn on a Mac, 2026-12-23, 21:12Z to 21:21Z. 19 host tests passed. All 13 planted faults were
  caught, each by the tests named for it beforehand. Clippy passed on the host and for `x86_64-unknown-none`, with warnings
  as errors. The same turn read the compiled library: outside of itself it calls `memcpy`, `Formatter::write_str` and
  `from_utf8`, and nothing that can stop a program. `cargo xtask check`'s no-panic check covers the crate
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The US layout types what it typed before, with two differences that ADR-0024 decides. Tab types nothing (T7). And the number
pad types its digits, its full stop and all its signs, whether Shift is held or not, until Num Lock turns the digits and the
full stop off (T12). Before, only the pad's Enter and `/` typed.

The layout with an accent that waits is made up and stands in the tests alone. No layout of another system was read.

**An earlier form was refused by `cargo xtask check`.** It wrote each character straight into its place among the words, with
`encode_utf8`, which stops the program if the place is too short. That place was always as long as the character, since its
end was computed from `len_utf8` two lines above. So no key could have set it off. But the compiler can't show that, and
our libraries may hold no such call. Now the character is written into four bytes of its own first, and copied from there.
With the old lines planted again, the look at the compiled library named the call.
