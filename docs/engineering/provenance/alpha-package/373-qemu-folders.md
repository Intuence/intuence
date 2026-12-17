# TASKS item 373: the start file's QEMU folders, public for package-test's stand-in

- **Files:** `developer-tools/alpha-package/src/launcher.rs` (`QEMU_FOLDERS`, made `pub`).
- **Authoring agent or contributor:** lane C (Claude Opus 5.5), 2026-12-17.
- **Applicable specifications:** none.
- **Architecture decision:** ADR-0002 Amendment 9, accepted by the Founder session under owner item 440 on 2026-12-17, with TASKS item 373's plan (`t373-plan.md`, SHA-256 `e2b7424c…`).
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.0, 2026-12-17, at `b6e0b80a`: alpha-package's tests, 81 passed, 0 failed; Clippy with `-D warnings` is clean; `package-test`, whose stand-in reads the constant, passed.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

`package-test`'s stand-in for QEMU, which runs TASKS item 373's window case, must become the QEMU the start file would take: the first in `PATH`, or else one in the folders the start file names. The constant that names those folders is now public, so xtask reads the same list and keeps no second copy. Nothing in the package changes.
