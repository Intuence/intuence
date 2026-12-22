# TASKS item 400: package-test's probe of Ctrl+C on Windows, through the Windows pseudo console, and the unsafe gate's host list

- **Files:**
  - `developer-tools/xtask/Cargo.toml`: `pseudo-console` as a dependency on Windows alone.
  - `src/package_test.rs`: two lines in `Tester::run`; `answers_ctrl_c_s_question` (with a twin on other hosts that says it was not run), `ctrl_c_after_the_row` and `ctrl_c_once`; `Moment`, `COULD_NOT_END`, `Answer`, `QUESTION`, `screen_text`, `prompts_in`, `cmd_exe`, `read_into` and `console_reaches_the_child`; and the host tests `a_pseudo_console_s_screen_is_its_text_alone` and `each_question_is_found_on_its_line`.
  - `src/unsafety.rs`: `HOST_UNSAFE_CRATE`, `HOST_UNSAFE_FILES`, `read_host` and `host_problems`, the gate's check and its line, and the tests `host_unsafe_is_only_in_the_listed_files` and `the_host_gate_sees_the_real_tree`.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.5), 2026-12-20.
- **Applicable specifications:** none of xtask's own. The pseudo console's are in `pseudo-console`'s entry for this item.
- **Architecture decision:** none; TASKS item 400, on lane C2's plan v2.1 (`2ff550a7…`), accepted by the Founder session and the coordinating session (owner item 440). This is the plan's probe, on a branch of its own that is never merged.
- **Source dependencies:** `pseudo-console`, a first-party crate of this tree, on Windows alone (`[target.'cfg(windows)'.dependencies]`), for package-test's Ctrl+C probe (TASKS item 400). It is never in the package. No other dependency changes.
- **Toolchain requirements:** unchanged. xtask keeps `#![forbid(unsafe_code)]`. On Windows it builds `pseudo-console`, whose code is compiled and linted only on CI's Windows job.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** to come: the probe's commit turn on the development Mac (xtask's tests, the unsafe and provenance gates, and package-test, which says the probe is not run there), and the probe's run on CI's Windows package job.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

On Windows, package-test starts the package's start file without a window inside a pseudo console, as a person's terminal does, types Ctrl+C and then each answer to `cmd.exe`'s "Terminate batch job (Y/N)?", and reports what each start showed. It does so at two moments: while QEMU runs, and after TASKS item 399's row "QEMU did not quit, and the start file could not make it quit. Press Ctrl+C.", with W1 and QE4 planted. It first checks which way of giving the pseudo console reaches the child, page 16's form before page 6's, and stops if neither does. Anything a start leaves running is ended by number and named. On every other host it prints that it was not run.

The pseudo console is `pseudo-console`'s, which xtask uses only on Windows, so xtask keeps forbidding `unsafe`. The unsafe gate's host list names exactly that crate's two source files, and refuses any other file of the crate and a listed file that is empty or gone. Its control, a planted third file, is refused by name.
