# TASKS item 365: the signer checks' reader refuses a line that is not one statement or a label on its own (part 1)

- **Files:** `developer-tools/xtask/src/signer_overflow.rs`: `separator`, `SEPARATOR_ENDS`, `LABEL_CHARACTERS`, `QUOTED_LABELS`, `QUOTED_LABEL_CHARACTERS`, `ASSIGNMENT_CHARACTERS`, `named_as_listed`, `refused_line`, the checks they make in `functions_of`, and eight host tests. No line of `main.rs`.
- **Authoring agent or contributor:** lane A (Claude Opus 5.5), 2026-12-14.
- **Applicable specifications:** none read. The rules rest on two things:
  - the six real listings `check` emits, the signer's and `intuence-crypto`'s on the three host triples, surveyed by script on 2026-12-14;
  - what Apple clang 21.0.0's assembler (clang-2100.3.34.2, Apple's own LLVM build, not Rust 1.100.0's LLVM 23.1.5) takes, observed on 2026-12-14 by assembling scratch files and reading them with the pinned toolchain's `llvm-objdump` and `llvm-nm`.
- **Architecture decision:** none; TASKS item 365 part 1, under the Founder session's word (owner item 440), on lane A's plan `t365-part1-plan.md` (SHA-256 `e66a6c14…5913`), accepted with its five further cases on 2026-12-14.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged. The assembling check used the Command Line Tools' clang outside the build; nothing in the build uses it.
- **Code review:** before the push, the coordinating session read the rule against a wrong pass, and the Founder session read it before its word (owner item 441); neither found a fault. No person has reviewed it. This field was brought up to date by the coordinating session.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** the module's 51 host tests, all passing. Among them:
  - the seven controls, each read `Ok` by the reader at `61550d86` in scratch and refused after;
  - `the_line_format_lists_are_closed`.
  Clippy with `-D warnings` is clean. The check alone, cold and warm, printed TASKS items 339's and 347's six lines unmoved, refusing no real listing. Also xtask's tests and `cargo xtask check`.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

The signer checks' reader took each line as one statement. The assembler reads more than one statement on a line after a separator, after a label on the same line, or after a quoted label, so a line written so was misread. That reached TASKS item 347's call graph, and a function's boundary.

In the one place the text is split into lines, `functions_of`, each line is now checked first, as written and with its comment taken off.

**The separator.** The target's statement separator outside a string is refused on every triple: `;` on x86-64, `%%` on Mach-O. The one exception is the end of a `.def`, `.scl` or `.type` line on `x86_64-pc-windows-msvc`: `SEPARATOR_ENDS`, from the 258 real lines, 86 of each, which COFF's symbol-definition block writes as empty statements.

**The names.** These hold only the characters the listings show, each extra character recorded with its triple:
- an instruction's first word;
- a label's name, the label quoted only on Windows, where COFF's funclets are;
- an assignment's name.

So `g: call f`, `g:h:` and `g:x=0` are refused.

**Also refused**, as the quote tracking those checks use rests on them:
- a control character but a tab, since a lone carriage return ends a statement for the assembler;
- `/*`, `*/` and `//`;
- quotes that do not close;
- a single quote outside a string. This one was found while building: to the assembler `'"'` is a character constant, so two of them hid a separator between them.

**Evidence.** The assembler took every spelling refused here, and no real listing holds any of them. The seven controls read `Ok` before the rule and are refused after. The six lines the checks print did not move.

**The survey's scripts** are kept in lane A's scratch, `t365/`, and named with their SHA-256s in part 1's hand-over, so the next compiler upgrade can run them again.

**Left to part 2:**
- the prefix spellings;
- a classified closed list of first words;
- a closed list of data-section directives;
- macros (`.macro`, `.rept`, `.irp`) and `.include` in a data section.
