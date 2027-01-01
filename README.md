<p align="center">
  <img src="assets/branding/intuence-wordmark.svg" alt="Intuence wordmark" width="920" height="230">
</p>

<h1 align="center">Intuence Operating System</h1>

<p align="center">A new operating system for modern PCs and servers, written from scratch in Rust.</p>

<p align="center">Founder and Maintainer: <a href="https://github.com/vighnesha-os">VIGHNESHA BOJJA</a></p>

<p align="center">
  <a href="https://github.com/Intuence/intuence/actions/workflows/ci.yml"><img src="https://github.com/Intuence/intuence/actions/workflows/ci.yml/badge.svg?branch=main&amp;event=push" alt="Test x86-64"></a>
  <a href="https://octocounts.com/github/Intuence/intuence/tree/main"><img src="https://api.octocounts.com/badge/Intuence/intuence/branch/main" alt="OctoCounts: lines of code on main"></a>
  <a href="PROGRESS.md"><img src="assets/badges/requirements-done.svg" alt="Requirements done: the share and count are on the progress page"></a>
</p>

<p align="center">
  <a href="docs/ALPHA_PLAN.md"><b>The plan, alpha by alpha</b></a> ·
  <a href="PROGRESS.md">Progress</a> ·
  <a href="docs/ARCHITECTURE.md">Architecture</a> ·
  <a href="https://intuence.github.io/intuence/">Website</a>
</p>

> **It is in early development and not ready for real use.** So far it runs only in a virtual machine. Alpha 1, an early test version, is out: [the guide for testers](docs/ALPHA_TEST_GUIDE.md) says how to get it and start it.

## What it is

Intuence Operating System is not a version of Linux, Windows or any other system. Its boot loader, kernel, drivers and file formats are its own.

- **Safer by design.** It is written in Rust, a language that prevents many memory mistakes. In the kernel, only a small set of listed files may use Rust's `unsafe` code.
- **One way in.** Every program, the system's own included, reaches the system only through one native SDK, its set of programming interfaces ([ADR-0011](docs/adr/ADR-0011-native-sdk.md)).
- **Two editions of one release.** Intuence Desktop and Intuence Server share one kernel, one SDK and one native desktop ([ADR-0014](docs/adr/ADR-0014-server-edition.md)).
- **Modern hardware only.** It is being built for 64-bit Intel and AMD platforms introduced in 2026 or later, AMD's with Zen 5 or newer cores ([ADR-0009](docs/adr/ADR-0009-hardware-targets.md)). No computer is supported yet.

[The architecture page](docs/ARCHITECTURE.md) shows how the parts fit together, with two diagrams: [the layers](docs/ARCHITECTURE.md#the-layers) and [how it starts up](docs/ARCHITECTURE.md#starting-up-in-order).

## What works today

In a virtual machine (QEMU):

- It starts through its own boot loader into its own kernel, on more than one processor.
- It runs small test programs and keeps them apart. A program that breaks a memory rule is ended, and the rest go on.
- Its programs send each other messages, and one draws a picture on the screen.
- It reads the keyboard, and hands each key to the one program that has the right to it. Only test programs use that so far, and none shows what you type.
- It writes to a small test disk and reads it back.
- It fetches one small file over QEMU's own private network.
- At each start it checks itself and shows the result.

**It cannot do these yet:** show what you type, take a click, run your own programs, keep your files, reach the internet, be installed, or show a desktop. It does not run programs written for Windows or Linux.

It has never fully started on a physical computer. A good result in a virtual machine is not proof that it works on real hardware.

## The plan: one alpha at a time

An alpha is one package that a tester starts. From Alpha 2 on, each adds something new to try.

| Alpha | What you can do with it |
|---|---|
| **0** | Start it, watch it check itself, and read the result |
| **1** | The same, made sturdier, and clearer about why it stopped |
| **2** | Type in English and see your words |
| **3** | Move between a label, a button and a text field by keyboard, and edit text |
| **4** | Install it onto a virtual disk, and start it from that disk |
| **5** | Write a few lines, save them, start again and find them |

Alpha 0 was reached on 18 December 2026, and Alpha 1 on 23 December 2026. Alpha 1 is [published for testing](https://github.com/Intuence/intuence/releases/tag/v0.1.0-alpha.1). Alpha 2 is being built. The others are planned, and none has a date.

**[Read the alpha plan](docs/ALPHA_PLAN.md)** for what each alpha holds, how it is tested and what it cannot do.

Beyond the alphas, [the roadmap](docs/ROADMAP.md) lists the 14 milestones to a finished system, with the tests that each must pass. [The progress page](PROGRESS.md) counts how many requirements are done.

## What you see when it starts

These are Alpha 1's own screens, one after the other:

![Three screens of Alpha 1 in turn: the first page while its checks run, a picture of a sunset, and the result page, with 86 of 87 checks passed and 1 failed, as expected here. Each is described below.](docs/assets/alpha/22b4106f-5067f416-start.gif)

1. **It says what it is and what it is not,** then runs 87 checks.
2. **A test program draws a picture,** for about 8 seconds.
3. **It shows the result:** 86 of 87 checks passed. The one failure is expected, because QEMU's software processor lacks the guards that stop one program from learning another's secrets by timing.

<details>
<summary><b>See the three screens one by one</b></summary>

The first page, when 76 of the 87 checks had their mark:

![The first page of Intuence Operating System, Alpha 1, a development snapshot. It says never to use it for real data, to use it only in QEMU, that AI tools wrote almost all of it and no person has reviewed it line by line, and that its signature uses a test key. Below, 87 checks run in six rows, with one X expected in the processors row. The last row has no mark yet.](docs/assets/alpha/22b4106f-5067f416-page-1.png)

The picture:

![A sunset drawn in flat bands: a pale sun half below the horizon, the sky shading from deep blue through violet and pink to gold, and the sun's reflection in broken bars on a dark blue sea.](docs/assets/alpha/22b4106f-5067f416-picture.png)

The result:

![The result page: 86 of 87 checks passed, and 1 failed, as expected here. Programs, isolation, messages, the disk, the network and the picture all worked. The speculation controls check failed, as it always does on QEMU's software processor.](docs/assets/alpha/22b4106f-5067f416-result.png)

</details>

They are QEMU's own screen dumps from one start of [the published file](docs/ALPHA_PLAN.md#alpha-1-the-same-made-sturdier) on 23 December 2026 ([its report](docs/engineering/QA_REPORT_ALPHA_10.md)), converted without changing a pixel. To see it on your own computer, follow [the guide for testers](docs/ALPHA_TEST_GUIDE.md).

## Why Intuence Operating System

It sets out to solve three problems, on desktops and on servers alike. **Each is a goal, not yet a result.** None of the ideas is new on its own. The aim is to have all of them on from the start, in one system, with no old software to stay compatible with.

### 1. A computer that no app, and no driver made outside the project, can crash or use to spy on you

- **How:** a program starts with no rights and gets only those it declares and you allow. Only the project's own drivers run in the kernel. Every other driver runs as an ordinary program, and the IOMMU, a part of the hardware, limits which memory its device can reach. Each program sees only its own windows and its own input.
- **Today:** in a virtual machine, small test programs run isolated from one another, and IOMMU support is built for Intel and AMD. The rules for permissions and for windows are written down, but neither is built.
- **The test:** programs try what they may not do, and each must be refused, on two physical computers, one Intel and one AMD ([roadmap](docs/ROADMAP.md), M4-6 and M4-7). The window system has a test of its own (M8-3).

### 2. Updates that cannot leave the machine broken

- **How:** a new version is installed whole, beside the one in use. The switch is one step, and if the new version does not start, the last one that worked comes back, or recovery opens. Installing runs none of a package's code. Two different signatures must both be valid, Ed25519 and ML-DSA.
- **Today:** in a virtual machine, the loader checks the kernel's signatures, made with a test key, before it starts the kernel. Work on updates and going back has not begun.
- **The test:** updating, going back and recovery work on a physical computer, with the power cut during an update (M12-6).

### 3. Running it never needs a terminal or a web page

- **How:** every setting is in the native desktop. On a server, so is every administrative action. Each is a typed call, tied to the person who asked, with no shell script behind it.
- **Today:** the desktop has only groundwork so far: a software renderer, a reader for font files, and the first parts of a text engine, a label and a text field. No program uses the text parts yet. Work on server administration has not begun.
- **The test:** every setting and management task is done in the native desktop alone, on both editions (M9-6 and M13-7).

## Build it yourself

You need [rustup](https://rustup.rs) and QEMU with its x86-64 firmware. On macOS, `brew install qemu` gives you both parts of QEMU. The project uses Rust 1.100.1, which [`rust-toolchain.toml`](rust-toolchain.toml) selects for you. Its tests are written against QEMU 11.2.0, so another version may fail some of them.

```bash
bash developer-tools/toolchain/verify.sh --install   # first time: install and check the pinned Rust
cargo xtask build                                    # build the boot loader and the kernel
cargo xtask run                                      # start it in QEMU, in this terminal (Ctrl-A, then X, to quit)
cargo xtask check                                    # formatting, lints, host tests, concurrency models and the repository's own checks
cargo xtask boot-test                                # start it in QEMU and check everything it reports
cargo xtask boot-matrix                              # the same on every emulated machine; much longer
```

`cargo xtask` alone lists every command. Use it in place of plain `cargo build`, which reaches only the parts that build for your own computer.

The project is developed on a Mac with Apple Silicon. GitHub's machines build it and start it on Linux, and they start the testers' package on Linux, on Windows and on a Mac. They also check that a Mac builds the same loader and kernel, byte for byte. GitHub often has no Mac free, so the two Mac tests also run on the development Mac before a change of code is merged.

## How it is made

- **By AI tools, under a written directive.** They wrote almost all of the code, and no person has reviewed it line by line. [The statement of authorship](docs/AUTHORSHIP.md) says more, and [`CLAUDE.md`](CLAUDE.md) is the directive.
- **From published specifications.** No code is copied or translated from another operating system. [The provenance record](docs/engineering/SOURCE_PROVENANCE.md) says what each part was written from.
- **With its decisions in the open.** Read [the owner's decisions](docs/engineering/OWNER_DECISIONS.md) and [the architecture decisions](docs/adr).
- **Tested before it is merged.** Every code change passes host tests, concurrency models, bounded proofs with Kani, fuzz tests and starts in QEMU. A few parts also have proofs with Verus.

## Find your way around

| Folder | What it holds |
|---|---|
| [`boot/`](boot) | The UEFI boot loader, and what it hands to the kernel |
| [`framekernel/`](framekernel) | The kernel |
| [`firmware/acpi/`](firmware/acpi) | The reader of the computer's ACPI tables |
| [`security/`](security) | Cryptography and random numbers |
| [`runtime/`](runtime) | The native file format (VNBF) and what programs run on |
| [`sdk/`](sdk) | The SDK's interfaces, its first library and [two example programs](sdk/examples) |
| [`services/`](services) | The first system service |
| [`ui/`](ui) | The software renderer, the font reader, and the first parts of the text engine and of the controls |
| [`developer-tools/`](developer-tools) | The build tool (`xtask`), the packer, the signer and the interface compiler |
| [`tests/`](tests) | Test programs, fuzz tests and proofs |
| [`docs/`](docs) | Everything written down |

In `docs/`, the pages people look for most:

- [`TASKS.md`](docs/engineering/TASKS.md) is the task list, and says what each task built and how it was tested. [`STATUS.md`](docs/STATUS.md) is an older log, up to 5 December 2026.
- [`spec/`](docs/spec) holds the project's own specifications, such as [VNBF](docs/spec/VNBF.md) and [VIDL](docs/spec/VIDL.md), its interface language.
- [`requirements/`](docs/requirements/README.md) lists every requirement with its state and its evidence.
- [`research/`](docs/research) says what was read before each part was designed.
- [`hardware/`](docs/hardware) has the records of runs on real machines.

## Taking part

- **Ask a question or share an idea** in the [discussions](https://github.com/Intuence/intuence/discussions).
- **Contribute:** [`CONTRIBUTING.md`](CONTRIBUTING.md) says what a change needs. It must be original, and every commit carries a sign-off. The [code of conduct](CODE_OF_CONDUCT.md) applies to everyone.
- **Report a security problem privately,** never in a public issue: [`SECURITY.md`](SECURITY.md) says how.
- **Write an email** about anything else: <hello@intuence.systems>.

## Licence

Intuence Operating System is licensed under either of

- the Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE)), or
- the MIT License ([LICENSE-MIT](LICENSE-MIT)),

at your option. Files from others keep their own licences, stated in them or beside them: some test data; Unicode's data files, with the three tables and the two short lists in a test that were written from them (Unicode License v3); and the font Noto Sans in [`assets/fonts/noto-sans/`](assets/fonts/noto-sans) (SIL Open Font License 1.1).

## Credits

The idea of a "framekernel", and the word, come from the Asterinas project: a small privileged part that alone may use `unsafe` Rust, with everything above it in safe Rust. This project took the idea from Asterinas's published work: [The Framekernel Architecture](https://asterinas.github.io/book/kernel/the-framekernel-architecture.html) in the Asterinas Book, and Peng et al., [*Asterinas: A Linux ABI-Compatible, Rust-Based Framekernel OS with a Small and Sound TCB*](https://arxiv.org/abs/2506.03876) (USENIX ATC 2025).

The code is this project's own. No Asterinas source code is among the references that the [provenance record](docs/engineering/SOURCE_PROVENANCE.md) lists as read. The [architecture decisions](docs/adr) name the published work that each design learned from.

> **A note on names.** The project had earlier working names. Some records keep them as history, and three image files in `assets/branding/` still carry them.
