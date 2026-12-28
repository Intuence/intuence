# TASKS item 247: the order in which the build makes the Loader Service and its program, and what a boot has to say of them

- **Files:** `src/ring3/loader.rs`, new; `src/ring3.rs`, `src/first_program.rs`, `src/reproducible.rs`, `src/image_inputs.rs`, `src/corestubs.rs`, `src/corestubs/tests.rs`, `src/host_tools.rs`, `src/unsafety.rs` and `src/listed_names.rs`; `src/boot_scenarios.rs`, `src/alpha.rs`, `src/late_ap.rs` and `src/bench.rs`; `src/main.rs`: the lines that call these.
- **Authoring agent or contributor:** a Claude Code session (Claude Opus 5.6), 2026-12-26 and 2026-12-27.
- **Applicable specifications:** `docs/spec/VNBF.md` §8.3.
- **Architecture decision:** ADR-0005 Amendment 13, K1 with its notes; ADR-0013, the row "Program from its file". For the gates none new: each new image joins the lists that the others stand on.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** the coordinating session (an AI session) read the plan and every commit; no independent review yet. No person has reviewed it.
- **Licensing status:** unchanged.
- **Test evidence:** 14 new host tests, all of xtask's host tests, the gates and the boots: not run yet.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**The order** (`src/ring3/loader.rs`). The program and the service are linked with the programs that the kernel carries. The program is packed, and its image is written once. The service's planner lays it out, and the build says what the program costs beside what it may cost, or stops. Then the block is written into the service, and the service is described for the kernel.

**The boot medium gets that very image.** `src/first_program.rs` reads the file that the build wrote and signs it. Before, it packed an image of its own. Two images that should agree could differ, and then the service would refuse the medium's program.

**The gates.** The two crates join the ring-3 lists: their roots deny `unsafe`, and `window.rs` alone may hold it. Both are images for the gate on the images' dependency graphs and for the gate that builds everything twice. That gate also asks that the ordinary kernel's image has one block of a Loader Service, that the block names this build's program, and that the program's digest stands nowhere else in it. A kernel that holds a segment of the medium's program is refused, whichever kernel it is that the gate builds. The program may hold no `syscall` of its own, like those that the kernel carries. `vnbf-pack` may now depend on the service's two libraries.

**The alpha's kernel** may hold no such block, and its own build says so, for `boot-alpha` and for the package alike. With TASKS item 275 the package has the program's file and its kernel the service. Then that build has to ask what the gate asks of the ordinary kernel.

**What a boot has to say.** A boot with the program has the check's lines, the last one of which says that everything is gone. The line on the program's mappings is compared with the service's own plan for the same file, as a whole line. That is the only place where one mapping too many can be seen, since the kernel has no second description of the program.

**Boots without a usable program.** In these the check has to fail, once and with its reason, and every other check that fails still ends the boot:

- no program file on the medium;
- another good program, signed with the same key: the same linked file, packed with a stack of one page less;
- two boots in which not every processor is known to have left the firmware: the kernel can't keep the boot loader's memory there, so it refuses the program;
- the six boots in which a bench loader starts the kernel, since it doesn't read the file.

A boot has to say its lines in their order, so the failing line is asked for where the kernel prints it. A test holds that order against the lines of a real boot.

**Five boots end before the check:** a file that is too large, and four that the boot loader refuses. They show the loader's reason and "0 in the table". They don't show the check's own words. That it fails on an empty table for every reason is a host test of the kernel's.

**What ran:** not run yet.
