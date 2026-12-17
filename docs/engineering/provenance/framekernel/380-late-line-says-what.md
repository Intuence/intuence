# TASKS item 380: the late processors' line says what happened when it fails

- **Files:** `framekernel/src/late_ap.rs`, which only the late processors' build compiles
- **Authoring agent or contributor:** lane A (Claude Opus 5.5), 2026-12-17
- **Applicable specifications:** the pinned Rust 1.100.0 toolchain's `core` (`fmt::from_fn`, stable since 1.93.0)
- **Architecture decision:** ADR-0008 C7 and its correction; TASKS items 250 and 380, the plan accepted under owner item 440 on 2026-12-17
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session and the Founder session read the plan and the evidence (owner item 441); no person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** C2 (CPU 2 skipping its first check after the give-up) failed with the new line, naming CPU 2 as given up on and set up; the clean late boot passed with the passing line byte-identical (`sound` unchanged); `cargo xtask check`, in TASKS item 380's entry
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The TASKS item 250 line named CPU 1 among the processors given up on whatever the kernel's record held. In main's run at `0c567011`, CPU 1 was online and only CPUs 2, 3 and 7 had been given up on.

When the boot is not what it must be, the line now names:
- the processors given up on;
- those of CPUs 1, 2, 3 and 7 that set themselves up, each marked "(online)" if it is.

The pass/fail expression and the passing line are unchanged. The module's text says how the drill's processor is now watched.
