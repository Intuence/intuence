# TASKS item 444: two libraries of the typing program join xtask's lists

- **Files:** `src/main.rs`: `intuence-lent-screen` and `intuence-typing-rules` in `FREESTANDING_LIBS`. `src/probe_names.rs`: the names
  that their probes have to bring into their objects, 11 and 8, and one more of `intuence-controls`, for `Window::bytes`
- **Authoring agent or contributor:** the coordinating session (Claude Opus 5.6), 2027-01-01. The HCI Architect session had sent eight of
  the names on 2026-12-24
- **Applicable specifications:** none
- **Architecture decision:** ADR-0024 T12; VNBF §12
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the Founder session, an AI session, allowed the change beforehand and named what this entry has to say. No person has
  reviewed it
- **Licensing status:** unchanged
- **Test evidence:** on a Mac, 2027-01-01, before the two joined the list: each library was built as the no-panic check builds it, and a
  script read its object. Neither calls anything that could stop a program, and nor does `intuence-controls`. Two faults were planted for
  that look, one in each of the two, in code that only the probe brings into the object: a key taken without asking whether it is there,
  and a time taken from a question that may not stand. Each was named, by `panic_bounds_check` and by `unwrap_failed`. Each of the 35
  names is held by one symbol of its library's real object and by no other. Four of `probe_names`' five tests run over all three libraries
  now: with any one name gone, the check refuses and says which. The whole `cargo xtask check`, which builds and reads the two libraries
  itself, ran on the commit that lands, named in its pull request
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

Programs link both libraries, so `cargo xtask check` treats them as it treats `intuence-controls`: their tests on the host, Clippy for the
host and for both freestanding targets, and the no-panic check, which reads each library's own object. Most of their code is generic, and
is in that object only because of a probe. So the check asks for the names that the probe brings.

**These two lines came late.** Both libraries have been in the draft since 2026-12-24, and the lines had stood on the coordinating
session's list since that day. Until 2027-01-01 no `cargo xtask check` had looked at either library, neither with its tests nor for calls
that can panic. The HCI Architect's own runs had done both, on 2026-12-24 for the two libraries and on 2026-12-26 for the finished program,
on earlier forms of the code. The gate on the coverage's list found it: it refuses a library that no list names.

**What it doesn't see** is as before. A new entry point is asked for only once somebody writes it into the list, and a short function that
the compiler hands on to whoever calls it isn't in the object.
