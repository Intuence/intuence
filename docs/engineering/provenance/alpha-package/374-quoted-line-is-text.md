# TASKS item 374: a quoted last line with the special characters of sh and cmd.exe is only text to start.sh

- **Files:** `developer-tools/alpha-package/tests/start_script.rs` (`a_quoted_last_line_is_only_text`).
- **Authoring agent or contributor:** lane C (Claude Opus 5.5), 2026-12-17.
- **Applicable specifications:** none.
- **Architecture decision:** none; TASKS item 374, with the Founder session's condition that the quoted line is only text, through the coordinating session under owner item 440 on 2026-12-17.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.0, 2026-12-17, at `676befc9`: alpha-package's tests, 82 passed, 0 failed, `a_quoted_last_line_is_only_text` among them in `/bin/sh`, `/bin/dash` and `/bin/bash`; Clippy with `-D warnings` is clean.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

The test runs `start.sh` in each shell this host has, with its stand-in for QEMU. The stand-in writes a record whose last line is "intuence-kernel: a & b | c < d > e ^ f % g ! h", and then a longer one with quotes and special characters on each side of the 76-character cut, and goes quiet. With the bound made 3 seconds, each start must:
- end as one that went quiet;
- say the line as text, whole or cut with "...";
- run none of the programs named for the letters, which are first in `PATH`;
- make no file in the folder but its record and what goes in `run`.

`start.sh` reads the line with `awk` and says it through `printf '%s\n'`, so its characters are never the shell's. `cargo xtask package-test` holds `start.cmd` to the same on Windows.
