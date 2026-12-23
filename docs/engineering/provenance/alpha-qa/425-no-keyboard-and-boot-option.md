# TASKS item 425: a machine without a keyboard, and QEMU's option that makes the firmware wait

- **Files:** `src/shim.rs`: `Change::NoKeyboard`; `src/host_checks.rs`: `boot_options`
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2026-12-23
- **Applicable specifications:** none
- **Architecture decision:** none
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** one turn of `cargo xtask exclusive` on 2026-12-23 (macOS 27.0.1, Apple M1 Max, Rust 1.100.1), in a throwaway
  copy of this tree, on the code as it is here. It started no machine
  - **The crate:** format, Clippy with `-D warnings` and the provenance gate clean; 191 unit tests pass, two of them new here
  - **Its conditions:** 6 changes, one at a time, four of them to the stand-in and two to the count. Each makes the test fail that is
    for it, with the words that were written down before
  - **Not tried:** a start with either. No group asks for them yet, and the count of `-boot` has no row in the results yet
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**A machine without a keyboard.** The system has to run its checks there too. The tool's stand-in for QEMU takes the keyboard's
controller away, `i8042=off`. It refuses if the start file has done so already: such a start would show nothing that an ordinary one
does not. The start file of Alpha 1 has no keyboard, so it is refused.

**The option that makes the firmware wait.** With `-boot menu=on` and a waiting time, a key that a person presses opens the firmware's
own menu in place of our start. The tool counts that option in QEMU's command line, with one dash or two. Its value is not given back,
since it can name a picture in the person's folder. The start file's other words with "boot" in them do not count.
