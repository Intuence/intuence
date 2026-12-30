# TASKS item 247: the order in which the build makes the Loader Service and its program, and what a boot has to say of them

- **Files:** `src/ring3/loader.rs`, new; `src/ring3.rs`, `src/toolchain.rs`, `src/first_program.rs`, `src/reproducible.rs`, `src/image_inputs.rs`, `src/corestubs.rs`, `src/corestubs/tests.rs`, `src/host_tools.rs`, `src/unsafety.rs` and `src/listed_names.rs`; `src/boot_scenarios.rs`, `src/alpha.rs`, `src/late_ap.rs` and `src/bench.rs`; `src/package_test/paths.rs`; `src/main.rs`: the lines that call these; the tables `src/kernel_stops.tsv`, `src/kernel_stops_sites.tsv` and `src/kernel_stops_digests.tsv`.
- **Authoring agent or contributor:** a Claude Code session (Claude Opus 5.6), 2026-12-26 to 2026-12-30.
- **Applicable specifications:** `docs/spec/VNBF.md` §8.3.
- **Architecture decision:** ADR-0005 Amendment 13, K1 with its notes; ADR-0013, the row "Program from its file". For the gates none new: each new image joins the lists that the others stand on.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** the coordinating session (an AI session) read the plan and every commit; no independent review yet. No person has reviewed it.
- **Licensing status:** unchanged.
- **Test evidence:** 2026-12-28, on a Mac: all of xtask's 1,551 host tests passed, and seven planted faults were caught there. The gate that builds everything twice passed, and refused its two faults. `boot-test` passed its 25 scenarios in QEMU, with an emulated processor, and refused two more faults. The whole `cargo xtask check` passed, and so did every other boot command and `package-test`. 2026-12-30, on a Mac, for the change that signs the program only for a kernel with the service: all of xtask's 1,556 host tests passed, seven planted faults were caught there, and two real builds were refused as they have to be.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**The order** (`src/ring3/loader.rs`). The program and the service are linked with the programs that the kernel carries. The program is packed, and its image is written once. The service's planner lays it out, and the build says what the program costs beside what it may cost, or stops. Then the block is written into the service, and the service is described for the kernel.

**The boot medium gets that very image.** `src/first_program.rs` reads the file that the build wrote and signs it. Before, it packed an image of its own. Two images that should agree could differ, and then the service would refuse the medium's program.

**The gates.** The two crates join the ring-3 lists: their roots deny `unsafe`, and `window.rs` alone may hold it. Both are images for the gate on the images' dependency graphs and for the gate that builds everything twice. That gate also asks that the ordinary kernel's image has one block of a Loader Service, that the block names this build's program, and that the program's digest stands nowhere else in it. A kernel that holds a segment of the medium's program is refused, whichever kernel it is that the gate builds. The program may hold no `syscall` of its own, like those that the kernel carries. `vnbf-pack` may now depend on the service's two libraries.

**The alpha's kernel** may hold no such block, and its own build says so, for `boot-alpha` and for the package alike. With TASKS item 275 the package has the program's file and its kernel the service. Then that build has to ask what the gate asks of the ordinary kernel.

**The build signs the program only for a kernel with the service** (`src/toolchain.rs`, `src/ring3.rs`, `src/ring3/loader.rs`; 2026-12-30). The service's planner takes a signed file alone, so the build signs the program, lets the planner look at it, and throws that signature away. At first it did so for every kernel. A signature takes random bytes from `/dev/urandom`, which Windows doesn't have, so GitHub's job that builds the package failed there. The package's kernel is the alpha's. It carries no service, so the look said nothing of it. Now the alpha's flag on the kernel's own build decides both: whether the kernel carries the service, and whether the program is signed. For a kernel without the service the build signs nothing and says so in one line, on Linux, macOS and Windows alike. A kernel with the service and without a signed program is refused. So is a program that is signed for a kernel without the service. An alpha's kernel that holds a service all the same is refused once it is packed. Host tests hold the build's side of this.

**A limit on Windows.** On Windows an ordinary kernel can't be built until TASKS item 275 decides how: its build signs the program for the Loader Service's planner, and xtask has no source of random numbers there. Before TASKS item 247 only its signing needed one, by the code; no job has built such a kernel on Windows. The alpha's kernel isn't touched by this. The build says there what it needs the random numbers for, and that Windows has no such file.

**The package's job starts for this folder too** (`src/package_test/paths.rs`, `.github/workflows/package.yml`; 2026-12-30). The two lists of paths that start the job named `src/ring3.rs` and not `src/ring3/`, so a change to `src/ring3/loader.rs` alone wouldn't have started it. Both lists name the folder now, and the test that holds them to what the package is made from asks for it.

**What a boot has to say.** A boot with the program has the check's lines, the last one of which says that everything is gone. The line on the program's mappings is compared with the service's own plan for the same file, as a whole line. That is the only place where one mapping too many can be seen, since the kernel has no second description of the program.

**Boots without a usable program.** In these the check has to fail, once and with its reason, and every other check that fails still ends the boot:

- no program file on the medium;
- another good program, signed with the same key: the same linked file, packed with a stack of one page less;
- two boots in which not every processor is known to have left the firmware: the kernel can't keep the boot loader's memory there, so it refuses the program;
- the six boots in which a bench loader starts the kernel, since it doesn't read the file.

A boot has to say its lines in their order, so the failing line is asked for where the kernel prints it. A test holds that order against the lines of a real boot.

**Five boots end before the check:** a file that is too large, and four that the boot loader refuses. They show the loader's reason and "0 in the table". They don't show the check's own words. That it fails on an empty table for every reason is a host test of the kernel's.

**The gate on unsafe code has two lists of the kernel's crates** (`src/unsafety.rs`): `KERNEL_LEAVES`, the libraries that the kernel links and that hold no `unsafe`, and `LAYERS`, which crate may link which. This item's kernel links `intuence-loader-outcome`, so both have it now. Whoever lets the kernel link a new crate adds it to both, before that crate's first turn. Otherwise the gate refuses the kernel.

**Which segments that gate looks for.** At first it passed over each segment of the medium's program that was shorter than a page, since so few bytes can stand in a kernel by chance. The program's code was shorter than a page then, so the gate refused the build. Now it looks for each segment of 1,024 bytes or more that isn't zeros alone, and refuses a program whose code is shorter than that. The limit is this gate's own choice.

**The kernel stops' tables** follow the kernel. They get the rows of what this item adds, and the names and digests of the functions whose code changed with it.

**What ran** on 2026-12-28, on a Mac with Rust 1.100.1:

- **The host tests:** xtask's 1,551 passed. Three more run only when they are asked for. Seven planted faults were each caught by the tests that name them.
- **The gate that builds everything twice** passed, in 73 s with nothing beside it. It refused a kernel in which the program's digest stands twice, and one that carries the medium's program.
- **The boots,** in QEMU with an emulated processor: `boot-test` passed its 25 scenarios. It refused a program with one mapping too many, and a boot in which another check fails behind this one. The build refused an alpha's kernel with the service in it.
- **Size:** the ordinary kernel grows by 19 pages in memory, from 767 to 786.

The planted faults of the host tests and of the gate that builds everything twice ran before the kernel got its last two additions: the launch proof's new part, and the time of giving a program up. The boots and the size are of the kernel with both.

**Then the whole set ran on the finished code,** on the same day, 04:34Z to 06:36Z:

- **`cargo xtask check`:** 5,520 tests passed and none failed. 36 more run only when they are asked for. Those host tests and that gate are in it.
- **The other boot commands:** `boot-alpha` (7 boots), `boot-random` (2), `boot-legacy-free` (1), `boot-other-network` (11), `boot-stack-overflow` (2), `boot-typed-keys` (5) and `boot-panic` (7) passed.
- **`boot-matrix`:** 324 boots passed. In eight of them the check has to fail, and did: the six that a bench loader starts, and two in which the kernel can't keep the boot loader's memory.
- **`package-test`** passed. The package's kernel carries no Loader Service.

**What ran for the change of 2026-12-30** (the program signed only for a kernel with the service, and the package's lists of paths), on that day, on a Mac:

- **The host tests:** xtask's 1,556 passed, five of them new. Three more run only when they are asked for. Seven planted faults were each caught by the tests that name them.
- **Real builds:** `cargo xtask build` built the ordinary kernel, and refused it when its program wasn't signed. `boot-alpha` refused an alpha's kernel with the service in it, before any machine started. Its log has the line that the program isn't signed.
- **No file of the kernel or of a program changed,** so the boots above weren't repeated for this change.
- **Not shown when this was written:** the build on Windows. Only GitHub's job for the package shows that.
