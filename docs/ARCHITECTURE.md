# Architecture: a one-page map

This page shows how the pieces of Intuence Operating System fit together, and where each is decided and built. It is a map, not a specification. Where it and an architecture decision record (ADR) differ, the ADR is right.

Some parts below are planned rather than built. [`PROGRESS.md`](../PROGRESS.md) says how far each one has come, and [`ROADMAP.md`](ROADMAP.md) says when each is due.

## The layers

| Layer | What it is | Decided in | Built in |
|---|---|---|---|
| Firmware | UEFI starts the machine, and ACPI describes it. The system reads ACPI's tables and runs its AML methods with its own interpreter | [ADR-0019](adr/ADR-0019-acpi.md) | [`firmware/acpi/`](../firmware/acpi) |
| Boot loader | A UEFI program that loads the kernel image, checks its signatures before it runs, collects the memory map and ACPI's address, and hands them to the kernel | [ADR-0002](adr/ADR-0002-boot.md) | [`boot/`](../boot) |
| Framekernel | The kernel, in two parts. A small privileged framework (`frame/`) is the only code allowed `unsafe` Rust, and only in the files a gate lists. Everything else in the kernel is safe Rust | [ADR-0003](adr/ADR-0003-kernel-m2-m3.md), [ADR-0004](adr/ADR-0004-address-space-layout.md) | [`framekernel/`](../framekernel) |
| Programs | Every program, the system's own included, runs in user mode in its own address space, and starts with no authority it was not given | [ADR-0005](adr/ADR-0005-process-abi-ipc.md) | [`framekernel/`](../framekernel), [`runtime/`](../runtime) |
| SDK | The only way a program reaches the operating system. Interfaces are defined once in the interface language (VIDL), and their code is generated from that definition | [ADR-0011](adr/ADR-0011-native-sdk.md), [VIDL](spec/VIDL.md) | [`sdk/`](../sdk) |
| Services | System services, each an SDK client like any program | [ADR-0011](adr/ADR-0011-native-sdk.md) | [`services/`](../services) |
| Desktop | The native UI toolkit, the compositor and the desktop, in both editions. Planned for M8 | [ADR-0021](adr/ADR-0021-graphics-path.md) (the first pixels), [ADR-0024](adr/ADR-0024-text-and-first-controls.md) (text and the first controls) | not yet; groundwork in [`ui/`](../ui) |

The diagram draws the same layers, and how they reach one another. A dashed box or arrow is decided in an ADR but not built yet, and names the milestone it is planned for. How far each built part has come is on [`PROGRESS.md`](../PROGRESS.md).

![The layers of Intuence Operating System, top to bottom. Planned and dashed: Intuence Desktop and Intuence Server, the native GUI, desktop shell, compositor and applications, for milestone M8. User mode, ring 3, one address space per process: programs, with no ambient authority; system services and third-party drivers, both planned; each reaching the native SDK, and through it system.core, the system libraries' C interface. A thick arrow, system calls, crosses the user-kernel trust boundary into the Framekernel in ring 0, where safe Rust components reach the privileged framework frame/, outlined in orange, the kernel's only unsafe Rust, through typed, safe interfaces. From frame/, arrows go to ACPI's tables, to the devices' registers and to the IOMMU, which checks the devices' DMA. At the bottom, the UEFI firmware starts the boot loader, which checks both signatures, Ed25519 and ML-DSA, and then enters the kernel.](assets/architecture-layers.svg)

A thick arrow crosses a trust boundary. The threat models that cover them: [system calls](engineering/THREAT_MODEL_SYSCALLS.md), [address spaces](engineering/THREAT_MODEL_ADDRESS_SPACES.md), [devices' access to memory](engineering/THREAT_MODEL_IOMMU.md), and [the system as a whole](engineering/THREAT_MODEL_SYSTEM.md), which also covers the boot chain.

## Inside the kernel

- **Memory.** Physical frames, page tables, a higher-half kernel and a randomised layout: [ADR-0003](adr/ADR-0003-kernel-m2-m3.md) and [ADR-0004](adr/ADR-0004-address-space-layout.md).
- **Processors.** Every processor is started and given its own state, named by a dense index ([ADR-0008](adr/ADR-0008-cpu-index.md)).
- **Scheduling.** Threads are preempted, balanced across processors and given classes and quotas ([ADR-0020](adr/ADR-0020-scheduling.md)).
- **Time.** A monotonic clock that never goes backwards ([ADR-0012](adr/ADR-0012-monotonic-clock.md)).
- **Programs and messages.** Processes, threads, capability handles, channels, ports and shared memory, through numbered system calls whose stable form is the system libraries' C interface ([ADR-0005](adr/ADR-0005-process-abi-ipc.md)).
- **Devices.** PCIe, and device memory protection through the IOMMU ([ADR-0007](adr/ADR-0007-iommu.md)). The first device code (virtio, NVMe and a network path held to QEMU's own network) is in the kernel for now. Device standards reach programs through the SDK ([ADR-0015](adr/ADR-0015-device-standards-sdk.md)).
- **Storage.** The native filesystem's on-disk format ([ADR-0006](adr/ADR-0006-intuencefs.md)).
- **Security.** One random-number generator for the whole kernel ([ADR-0016](adr/ADR-0016-kernel-random-numbers.md)), and speculation and processor hardening ([ADR-0017](adr/ADR-0017-speculation-processor-hardening.md)). The threat model is in [`engineering/THREAT_MODEL_SYSTEM.md`](engineering/THREAT_MODEL_SYSTEM.md).
- **Input.** The kernel reads the PC keyboard and hands each key to the one program that has the right to it ([ADR-0022](adr/ADR-0022-typed-input.md)). Test programs use it, and the one program that a person types into, which the package for testers starts behind its checks.
- **Text and controls.** A text engine that is a library inside each program, the system's own font, and controls that are named nodes first ([ADR-0024](adr/ADR-0024-text-and-first-controls.md)). The first libraries are in [`ui/`](../ui), and that same program is the first that uses them.
- **Console.** An early console that does not need the classic serial port ([ADR-0010](adr/ADR-0010-early-console.md)).

## Files and trust

- **One container for every native file.** Executables (`.program`), shared libraries (`.shlib`), applications (`.sealedapp`), installers (`.installer`), drivers (`.drvpkg`), the kernel image, the release manifest and debug symbols are all profiles of the native binary format, VNBF ([ADR-0001](adr/ADR-0001-vnbf.md), [the specification](spec/VNBF.md)).
- **Two signatures on everything trusted.** Each signed file carries an Ed25519 and an ML-DSA signature, and both must verify. Root, kernel, boot-program and release keys are the stronger ML-DSA-87 ([ADR-0001](adr/ADR-0001-vnbf.md)). The verification code is in [`security/crypto/`](../security/crypto) and [`runtime/vnbf/`](../runtime/vnbf).
- **No code runs at install time.** Installation is declarative.

## The rules around the code

- **Hardware scope:** [ADR-0009](adr/ADR-0009-hardware-targets.md).
- **What a failed boot check means on a real machine:** [ADR-0013](adr/ADR-0013-boot-proof-policy.md).
- **When a cost in speed is accepted:** [ADR-0018](adr/ADR-0018-performance-cost-policy.md).
- **The Server edition:** [ADR-0014](adr/ADR-0014-server-edition.md).
- **How the work is done:** the directive, [`CLAUDE.md`](../CLAUDE.md).

## Starting up, in order

1. The firmware starts the boot loader.
2. The loader checks the kernel image's signatures, loads it, and leaves the firmware's boot services.
3. The kernel sets up its memory, interrupts and clock.
4. It reads ACPI's tables and starts the other processors.
5. It starts its first programs in user mode.
6. Every boot ends with a verdict on the kernel's own checks. They run from step 3 on, and each reports its result on the serial console and on the screen.

The same steps as a diagram:

![How Intuence Operating System starts up, in six steps. 1, the firmware starts the boot loader. 2, the loader checks the kernel image's signatures, loads it, and leaves the firmware's boot services. 3, the kernel sets up its memory, interrupts and clock. 4, it reads ACPI's tables and starts the other processors. 5, it starts its first programs in user mode. 6, every boot ends with a verdict on the kernel's own checks, which run from step 3 on.](assets/architecture-startup.svg)
