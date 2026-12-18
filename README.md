<p align="center">
  <img src="assets/branding/intuence-wordmark.svg" alt="Intuence wordmark" width="920" height="230">
</p>

<h1 align="center">Intuence Operating System</h1>

<p align="center">An original x86-64 operating system, written in Rust.</p>

<p align="center">Founder and Maintainer: <a href="https://github.com/vighnesha-os">VIGHNESHA BOJJA</a></p>

<p align="center">
  <a href="https://github.com/vighnesha-os/intuence/actions/workflows/ci.yml"><img src="https://github.com/vighnesha-os/intuence/actions/workflows/ci.yml/badge.svg?branch=main&amp;event=push" alt="Test x86-64"></a>
  <a href="https://octocounts.com/github/vighnesha-os/intuence/tree/main"><img src="https://api.octocounts.com/badge/vighnesha-os/intuence/branch/main" alt="OctoCounts: lines of code on main"></a>
  <a href="PROGRESS.md"><img src="assets/badges/requirements-done.svg" alt="Requirements done: the share and count are on the progress page"></a>
</p>

[Browse the public source and documentation index](https://vighnesha-os.github.io/intuence/).

> **A note on names.** The project had earlier working names. Some records keep them as history, and three image files in `assets/branding/` still carry them.

## What it is

Intuence Operating System is a new operating system for 64-bit x86 computers, written from scratch in Rust.

- **Its own kernel**, the Framekernel. A small privileged framework is the only code allowed to use `unsafe` Rust, and everything above it is safe Rust.
- **Its own drivers, file formats and native SDK.** Every program, the system's own included, reaches the operating system only through the SDK ([ADR-0011](docs/adr/ADR-0011-native-sdk.md)).
- **Two editions of one release:** Intuence Desktop and Intuence Server. Both share one kernel, one SDK and the same native desktop ([ADR-0014](docs/adr/ADR-0014-server-edition.md)).
- **Modern hardware only:** 64-bit x86 started by UEFI. That means Intel platforms introduced in 2026 or later, and AMD platforms introduced in 2026 or later with Zen 5 or newer cores ([ADR-0009](docs/adr/ADR-0009-hardware-targets.md)).

[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) is a one-page map of how the pieces fit together, with two diagrams: [the layers and their trust boundaries](docs/ARCHITECTURE.md#the-layers), and [how it starts up](docs/ARCHITECTURE.md#starting-up-in-order).

## Why Intuence Operating System

It sets out to solve three problems. Each is a goal, not yet a result. Under each are the approach, where it stands today, and the test that will show whether it is met.

**1. On both editions: a computer that no app, and no driver made outside the project, can crash or use to spy on you.**
- **The approach:** write the system in memory-safe Rust, and allow `unsafe` code in the kernel only in listed files, which an automatic check enforces. Run only the project's own drivers in the kernel, and every other driver as an ordinary program, fenced in by the IOMMU, the hardware that limits which memory a device can reach. Start every program with no rights, and give it only those it declares and is allowed. Make the window system a security boundary, so that each program sees only its own windows and its own input (`CLAUDE.md` §52; [ADR-0022](docs/adr/ADR-0022-typed-input.md) decides who may read the keyboard).
- **Today:** in a virtual machine, small test programs run isolated from one another, and the kernel's handles and their rights are largely built. A program that breaks a memory rule is ended, and the rest go on. IOMMU support is built for both Intel and AMD. The rules for permissions and for the window system are written down, but neither is built.
- **The test:** for each rule, a program tries what it may not do and must be refused, on two physical machines, one Intel and one AMD ([`docs/ROADMAP.md`](docs/ROADMAP.md), M4-6 and M4-7). The window system must be built as a security boundary, with its threat model written first (M8-3).

**2. On both editions: updates that cannot leave the machine broken.**
- **The approach:** install each update as a whole new version of the system, signed, beside the one in use; switch to it in one step, and fall back to the last version that worked (`CLAUDE.md` §64 and §65). Run none of a package's code when it is installed: there are no install scripts. Sign the system and its packages with two signatures, Ed25519 and ML-DSA, and accept them only if both are valid.
- **Today:** in a virtual machine, the loader checks the kernel's signature, made with a test key, before it starts the kernel. Work on deployments and rollback has not begun (M12).
- **The test:** updates, recovery and rollback must work on a physical machine, with the power cut during an update (M12-6).

**3. On both editions: running it never needs a terminal or a web page.**
- **The approach:** a native desktop, the same in both editions, with every setting in the graphical interface. On a server, every administrative action in the graphical interface as well, each a typed call, authenticated and tied to the person who asked, with no shell scripts ([ADR-0011](docs/adr/ADR-0011-native-sdk.md), [ADR-0014](docs/adr/ADR-0014-server-edition.md)).
- **Today:** in a virtual machine, the test programs reach the kernel only through the SDK's lowest layer. The desktop (M8) has only groundwork so far, such as a software renderer. Work on server administration has not begun.
- **The test:** every setting and management task must be done in the native GUI, with no terminal (M9-6), and the Server edition must be administered through its native GUI alone (M13-7).

None of these ideas is new on its own. The aim is to have all of them on by default, with no old software to stay compatible with, in one system for both desktops and servers.

It does not run programs written for Windows or Linux. Its planned route to existing software starts with Rust's standard library, which does not run on it yet. [Where it stands](#where-it-stands) says what it does today.

## Where it stands

It is in early development, and it is not ready for real use.

**What it does today, in a virtual machine (QEMU):**
- It starts through its own UEFI loader into its own kernel, on more than one processor.
- It runs small test programs, each isolated from the others.
- A program that breaks a memory rule is ended, and the rest go on.
- It writes to a small test disk of its own.
- It fetches one small file over QEMU's private network.
- At each start it checks itself and reports the result.

**What it cannot do yet:**
- take what you type or click;
- run your own programs;
- keep your files;
- reach the internet;
- be installed;
- show a desktop.

It has not yet fully started on a physical computer. A result from QEMU, or from a virtual machine on a real processor, is not hardware qualification.

**How much is done:**
- [`PROGRESS.md`](PROGRESS.md) gives the share of requirements done, built, in progress and not started, overall, by milestone and by feature. It is regenerated from the requirements matrix with every change, so the page on `main` is always current.
- [`docs/ROADMAP.md`](docs/ROADMAP.md) lists the 14 milestones, from the toolchain (M0) to production qualification (M13), and the exit tests each must pass before it counts as done.
- [`docs/STATUS.md`](docs/STATUS.md) is the detailed log of what each task built.

## Try it

A first test build, for anyone with QEMU on a Mac, Linux or Windows computer, is being prepared. **There is nothing to download yet.** [`docs/ALPHA_TEST_GUIDE.md`](docs/ALPHA_TEST_GUIDE.md) is the guide for testers, and it will give the address when there is one.

### What it shows

These are the test build's own screens, from the project's QA run of it on 2026-12-17 ([`docs/engineering/QA_REPORT_ALPHA_9.md`](docs/engineering/QA_REPORT_ALPHA_9.md)). They are QEMU's screen dumps at 1280 by 800, converted to PNG without changing a pixel. The file is `intuence-operating-system-0.1.0-dev-abaacae9c54d-not-for-publication.zip`, SHA-256 `d49cd4d2ff8e89a3403457b5c9dfe1359de23589401b307bc315248400cc8593`, built from commit `abaacae9`, and it ran on QEMU's software processor.

**The first page** says what the build is and what it is not, then shows its 87 checks as they run.

![The first page of Intuence Operating System 0.1.0-dev, build 0, a development snapshot. It says never to use it for real data, to use it only in QEMU, that AI tools wrote almost all of it and no person has reviewed it line by line, and that its signature uses a test key. Below, 87 checks run in six rows, with one X expected in the processors row.](docs/assets/alpha/d49cd4d2-abaacae9-page-1.png)

**The picture** a test program draws for about 8 seconds, before the result.

![A sunset drawn in flat bands: a pale sun half below the horizon, the sky shading from deep blue through violet and pink to gold, and the sun's reflection in broken bars on a dark blue sea.](docs/assets/alpha/d49cd4d2-abaacae9-picture.png)

**The last page**, the result: 86 of 87 checks passed. The one failure is expected: QEMU's software processor has none of the guards against timing attacks between programs that the speculation controls check looks for.

![The result page: 86 of 87 checks passed, and 1 failed, as expected here. Programs, isolation, messages, the disk, the network and the picture all worked. The speculation controls check failed, as it always does on QEMU's software processor.](docs/assets/alpha/d49cd4d2-abaacae9-result.png)

## Build it from source

You need:
- **rustup.** [`rust-toolchain.toml`](rust-toolchain.toml) selects the pinned toolchain, Rust 1.100.0.
- **QEMU with its EDK2 x86-64 firmware.** CI builds QEMU 11.1.3, and the boot checks are written against what that version prints. On macOS, `brew install qemu`.

The project is developed on macOS on Apple Silicon. CI builds and boots it on Linux, and compares the images a macOS host builds with the Linux host's.

```bash
bash developer-tools/toolchain/verify.sh --install   # first time: install and verify the pinned toolchain
cargo xtask check                                    # formatting, Clippy, host tests, concurrency models and the repository's gates
cargo xtask build                                    # build the UEFI loader and the kernel image
cargo xtask boot-test                                # boot the loader and the kernel under QEMU + OVMF, and check what they report
cargo xtask boot-matrix                              # boot-test on every emulated machine; much longer
cargo xtask run                                      # boot under QEMU with the serial console on this terminal (Ctrl-A X quits)
```

`cargo xtask` alone lists every command. Each image is built for its own target, so plain `cargo build` and `cargo test` at the root reach only the crates that build for the host.

## How it is made

- **One directive.** [`CLAUDE.md`](CLAUDE.md) is the engineering directive that every change follows. The owner's decisions are in [`docs/engineering/OWNER_DECISIONS.md`](docs/engineering/OWNER_DECISIONS.md), and the architecture decisions are in [`docs/adr/`](docs/adr).
- **Original source.** The system's code is written for this project from published specifications and vendor documents. No code is copied or translated from another operating system (`CLAUDE.md` §3). [`docs/engineering/SOURCE_PROVENANCE.md`](docs/engineering/SOURCE_PROVENANCE.md) records what each crate was written from.
- **Who wrote it.** AI tools wrote almost all of the code, under the directive. No person has reviewed it line by line. [`docs/AUTHORSHIP.md`](docs/AUTHORSHIP.md) says more.
- **Tested before it is merged.** Every pull request that changes code runs, in CI, the host tests, the concurrency models, bounded proofs (Kani), the fuzz tests, and boots under QEMU, before it is merged.

## Where things are

| Folder | What it holds |
|---|---|
| [`boot/`](boot) | The UEFI loader, and the boot information it hands to the kernel |
| [`framekernel/`](framekernel) | The kernel: its small privileged framework (`frame/`), paging, and the generated system-call code |
| [`firmware/acpi/`](firmware/acpi) | ACPI tables and the AML interpreter |
| [`security/`](security) | Cryptography and the random-number generator |
| [`runtime/`](runtime) | The native binary format (VNBF), the ring-3 runtime and `system.core`, and the release version |
| [`sdk/`](sdk) | Interface definitions in the project's interface language (VIDL), the SDK's first library, and [two example programs](sdk/examples) |
| [`services/`](services) | The first system service |
| [`developer-tools/`](developer-tools) | `xtask` (the build tool), the VNBF packer and signer, the interface compiler, and the toolchain verification |
| [`tests/`](tests) | Toolchain regression tests, the programs the kernel carries for its boot checks, and a test-only UEFI program for the emulated machines |
| [`docs/`](docs) | Everything written down: see below |

**In `docs/`:**
- [`ARCHITECTURE.md`](docs/ARCHITECTURE.md): the one-page map of the system.
- [`adr/`](docs/adr): the architecture decisions.
- [`spec/`](docs/spec): the specifications the project defines, such as [VNBF](docs/spec/VNBF.md) and the [interface language](docs/spec/VIDL.md).
- [`requirements/`](docs/requirements/README.md): the requirements matrix, one row for each statement of the directive and each decision of an ADR.
- [`research/`](docs/research): what was read before each subsystem was designed, with sources and dates.
- [`engineering/`](docs/engineering): the task list ([`TASKS.md`](docs/engineering/TASKS.md)), the owner's decisions, provenance, reviews, the threat model and the performance budgets.
- [`hardware/`](docs/hardware): records of runs on real machines, and the shortlist of test machines.
- [`toolchain/`](docs/toolchain/VERIFICATION.md): the toolchain's verification report.

The release version is written only in `intuence-version.toml`. Every module reads it through the generated `intuence-version` crate, and `cargo xtask check` rejects a version in any Cargo manifest.

## Contributing

[`CONTRIBUTING.md`](CONTRIBUTING.md) says what a contribution needs: it must be original, and every commit carries a sign-off. Everyone taking part follows the [code of conduct](CODE_OF_CONDUCT.md). [`CODEOWNERS`](CODEOWNERS) names the owners of the kernel and of the SDK's interfaces.

Do not put the details of a vulnerability in a public issue or pull request: [`SECURITY.md`](SECURITY.md) says how to report one privately.

## Licence

Intuence Operating System is licensed under either of

- the Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE)), or
- the MIT License ([LICENSE-MIT](LICENSE-MIT)),

at your option. Third-party test data in this repository keeps its own licence, stated beside it.

## Credits

The system's code is this project's own, written from scratch.

The term "framekernel", and the two-part idea it names, were introduced by the Asterinas project: a small privileged framework that alone may use `unsafe` Rust, with everything above it written in safe Rust. This project took that idea from Asterinas's published work. See [The Framekernel Architecture](https://asterinas.github.io/book/kernel/the-framekernel-architecture.html) in the Asterinas Book, and Peng et al., [*Asterinas: A Linux ABI-Compatible, Rust-Based Framekernel OS with a Small and Sound TCB*](https://arxiv.org/abs/2506.03876) (USENIX ATC 2025).

No Asterinas source code is among the references this project's [provenance record](docs/engineering/SOURCE_PROVENANCE.md) lists as read. The system-call interface, the SDK, the file formats and the drivers are designed in this project's own decision records ([`docs/adr/`](docs/adr)), which name the published work each learned from.
