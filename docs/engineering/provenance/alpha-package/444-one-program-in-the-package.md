# TASKS item 444: no package is made that holds a second program

- **Files:** `src/contents.rs`: `holds_one_program`, its error and the list of the three boot files, new, and `write`, which asks before
  it makes the ZIP file; one new test there, and three older ones on made-up parts that now have all three boot files
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2027-01-01
- **Applicable specifications:** `docs/spec/VNBF.md` §4.2, for a native image's first bytes
- **Architecture decision:** ADR-0021 Amendment 2, P1, with its note of 2026-12-31; TASKS item 444
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session's (an AI session), on 2027-01-01. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** (macOS, 2027-01-01) the fourteen tests of `contents` and `notices`, all green. Eighteen planted faults, each alone, all
  caught as forecast. Four are new, and the new test alone catches them: any file in the boot folder is taken, small letters count as the
  same name, a boot file may be missing, and elsewhere a program is known by its name alone. The other fourteen are those of
  [the notices' entry](444-the-notices-of-the-program.md), run once more, since this change gives their tests other parts to start from
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

ADR-0021 says that the package holds one program and no other, and no test failed if it held two. The loader reads one path, so a second
program would never start. But it would be a signed program in a tester's hands, and nobody would have asked it what notices it owes.

**`contents::write` asks before it writes the ZIP file:**

- **The boot folder** has the loader, the kernel and the one program, each once and spelled as the loader reads it. Any other file there
  is refused, whatever it is, and so is a package that lacks one of the three.
- **Everywhere else** a file that begins as every native image does is refused, whatever its name.

**What this does not show.** It sees no program inside another file, such as the archive that QEMU's own network serves. And that the
three files are the ones that this build made is held by the build tool, not here.
