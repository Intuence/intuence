# TASKS item 444: the boots ask for the two lines on a child that a thread gives up

- **Files:** `developer-tools/xtask/src/main.rs`: `program_launch_markers`, with two lines more
- **Authoring agent or contributor:** the coordinating session (Claude Opus 5.6), 2026-12-31
- **Applicable specifications:** none
- **Architecture decision:** ADR-0013, the row "Programs started by programs"
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** lane A (an AI session), which wrote the two lines in the kernel. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the boots of `boot-test` and `boot-alpha` on the commit that lands, named in its pull request
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

Each boot whose record is held to the launch proof's lines has to show the two new ones, whole and with every value "true". So a kernel that
leaves one of them out fails these boots, and not only one that says "launch failed".
