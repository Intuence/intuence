# TASKS item 421: what the caller of `map_range` has to do after an error

- **Files:** `framekernel/paging/src/lib.rs`: the comment on `AddressSpace::map_range`
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-23
- **Applicable specifications:** none
- **Architecture decision:** none; TASKS item 421
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** The coordinating session and the Chief Security Architect session, both AI sessions, read the change on
  2026-12-23. On 2026-12-24 the second one compared the final files with what it had read. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** no code changed. The crate's 58 host tests passed on a trial commit with this item's code alone,
  2026-12-24
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The comment says what is right after a mapping failed in live tables. The caller has to invalidate the TLB for what was removed.
Only for device registers mapped uncached may it leave that out, if it never maps or uses that range again.
`framekernel/frame/src/window.rs` does that.
