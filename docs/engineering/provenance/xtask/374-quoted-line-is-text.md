# TASKS item 374: package-test shows that a quoted last line is only text to the start file, start.cmd on Windows

- **Files:** `developer-tools/xtask/src/package_test.rs`: `SPECIAL`, `SPECIAL_CUT`, `quiet_record`, `letters`, `files_beside`, `Tester::quotes_its_last_line_as_text` and its place in `run`, and `begin`, which now takes whether a window is wanted and a folder for the front of `PATH` apart.
- **Authoring agent or contributor:** lane C (Claude Opus 5.5), 2026-12-17.
- **Applicable specifications:** none. How `cmd.exe` reads a line is Microsoft's, and is shown here by the test on Windows, not cited.
- **Architecture decision:** none; TASKS item 374, with the Founder session's condition that the quoted line is never parsed by `cmd.exe`, through the coordinating session under owner item 440 on 2026-12-17.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.0, QEMU 11.1.3, 2026-12-17, at `676befc9`:
  - `package-test` passed; each of the case's two starts, through `start.sh`, ended in 3.4 s, said its line as text, made no file and ran nothing;
  - xtask's tests: 1,266 passed, 0 failed, 2 ignored; Clippy with `-D warnings` is clean;
  - `start.cmd`'s evidence is `package.yml`'s `windows` job. In package run 50078711886, at `0e1befab`, both starts passed on Windows, in 3.8 s each, and on the three other hosts. The control, `ci-control/t374-quote` at `23af1fdd`, with `echo(  %last%` in place of `echo(  !last!`, failed there in package run 50074150413: `cmd.exe` said the line only up to its `&`, then "The system cannot find the file specified.", and the case failed on its words.
- **Known external firmware/data dependencies:** none beyond `package-test`'s own: QEMU and its EDK2 firmware.
- **Open-source references consulted (§3):** none.

## Narrative

The start files quote the record's last line of the system's or its loader's own where nothing new came in the record for 2 minutes (TASKS item 374). Such a line is the system's text, and `cmd.exe` reads `&`, `|`, `<`, `>`, `^`, `%` and `!` as commands, redirections and expansions if it parses them. A redirection could make a file in the folder, and `&` or `|` could run a program.

`package-test` runs on every host CI has, Windows among them, where nothing else runs `start.cmd`'s quoting. The case changes the start file for itself alone, in three places:
- the record's quiet bound becomes 3 seconds;
- the record already there is kept;
- QEMU writes its own lines into `run`.

The record the start reads is then the one the case wrote. Its last line is "intuence-kernel: a & b | c < d > e ^ f % g ! h", and in a second start a longer one, with quotes and special characters on each side of the 76-character cut. For each:
- the start must end as one that went quiet, and say the line as text: whole, or cut with "...";
- a program for each letter, first in `PATH`, writes a mark if it runs, and none may;
- no file may appear in the folder outside `run`.

**Why `start.cmd` is safe.**
- **Setting the variable:** the line is set from a `for` variable, under the file's `DisableDelayedExpansion`. `cmd.exe` puts a `for` variable's value in after it has parsed the line, so `& | < > ^` are text, `%` is not expanded again, and `!` stays.
- **Saying it:** it is said by `echo(  !last!` under delayed expansion, which also comes after the parse, and whose value is not read again.
- **Cutting it:** the `if` that decides the cut and the `set` that cuts it work the same way. A quote in the line cannot end `set`'s value early either, since the closing quote the file writes is the last one.
- **The control:** a control branch with `echo(  %last%` in its place failed this case on Windows, as the evidence above says.
