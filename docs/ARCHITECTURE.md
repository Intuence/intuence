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
| Desktop | The native UI toolkit, the compositor and the desktop, in both editions. Planned for M8 | [ADR-0021](adr/ADR-0021-graphics-path.md) (the first pixels) | not yet |

The diagram draws the same layers. It shows how the parts are arranged and where the trust boundaries lie. A dashed box or arrow is decided in an ADR but not built yet, and each dashed box names the milestone it is planned for. How far each built part has come is on [`PROGRESS.md`](../PROGRESS.md).

```mermaid
flowchart TB
  accTitle: The layers of Intuence Operating System and their trust boundaries
  accDescr: In user mode each process has its own address space. Programs reach the kernel only through the SDK's lowest layer and system.core's system calls, and send one another messages over kernel channels. System services, the ACPI service, third-party drivers and the desktop are planned, each for a named milestone. The Framekernel's safe part sits on frame/, which holds the kernel's only unsafe Rust. The boot loader checks both signatures on the kernel image before entering it. Devices reach memory only through the IOMMU.

  subgraph USER["User mode, ring 3: one address space per process"]
    PROG["Programs: today the example and test programs<br/>carried in the kernel's image"]
    SVC["System services<br/>planned (M6)"]
    ACPISVC["The ACPI service, which runs the firmware's AML<br/>planned (M5)"]
    DRV3["Third-party drivers:<br/>their devices' DMA confined by the IOMMU<br/>planned (M7)"]
    DESK["Desktop and compositor<br/>planned (M8)"]
    SDK["The SDK's lowest layer, in each process:<br/>bindings generated from VIDL"]
    CORE["system.core:<br/>the system libraries' C interface"]
  end

  subgraph KERNEL["Kernel mode, ring 0: the Framekernel"]
    SAFE["The rest of the kernel, in safe Rust:<br/>scheduler, processes, IPC, system calls<br/>and the first-party drivers"]
    FRAME["frame/: the privileged framework,<br/>the kernel's only unsafe Rust, in the files a gate lists"]
  end

  subgraph BOOT["Boot loader, a UEFI program"]
    LDR["Checks both signatures on the kernel image,<br/>Ed25519 and ML-DSA, before it runs it"]
  end

  subgraph FIRMWARE["Firmware"]
    UEFI["UEFI"]
    ACPI["ACPI: tables and AML"]
  end

  subgraph HARDWARE["Hardware"]
    DEV["Devices"]
    IOMMU["IOMMU: Intel VT-d or AMD-Vi"]
  end

  PROG ==>|"messages over kernel channels, to another program"| PROG
  PROG -.->|"requests, as typed messages over kernel channels"| SVC
  PROG --> SDK
  SVC -.-> SDK
  ACPISVC -.-> SDK
  DRV3 -.->|"the Driver SDK, planned (M5)"| SDK
  DESK -.-> SDK
  SDK --> CORE
  CORE ==>|"system calls"| SAFE
  SAFE -->|"its typed, safe interfaces"| FRAME
  FRAME ---|"the loader enters the kernel,<br/>with the memory map and ACPI's address"| LDR
  LDR ---|"UEFI starts the loader"| UEFI
  FRAME -->|"reads ACPI's tables"| ACPI
  FRAME -->|"programs it"| IOMMU
  FRAME -->|"device registers"| DEV
  DEV ==>|"DMA, checked by"| IOMMU

  classDef planned stroke-dasharray: 6 4
  class SVC,ACPISVC,DRV3,DESK planned
```

A thick arrow crosses a trust boundary, as the planned requests to a service will. The threat models that cover them: [system calls](engineering/THREAT_MODEL_SYSCALLS.md), [address spaces](engineering/THREAT_MODEL_ADDRESS_SPACES.md), [devices' access to memory](engineering/THREAT_MODEL_IOMMU.md), and [the system as a whole](engineering/THREAT_MODEL_SYSTEM.md), which also covers the boot chain.

## Inside the kernel

- **Memory.** Physical frames, page tables, a higher-half kernel and a randomised layout: [ADR-0003](adr/ADR-0003-kernel-m2-m3.md) and [ADR-0004](adr/ADR-0004-address-space-layout.md).
- **Processors.** Every processor is started and given its own state, named by a dense index ([ADR-0008](adr/ADR-0008-cpu-index.md)).
- **Scheduling.** Threads are preempted, balanced across processors and given classes and quotas ([ADR-0020](adr/ADR-0020-scheduling.md)).
- **Time.** A monotonic clock that never goes backwards ([ADR-0012](adr/ADR-0012-monotonic-clock.md)).
- **Programs and messages.** Processes, threads, capability handles, channels, ports and shared memory, through numbered system calls whose stable form is the system libraries' C interface ([ADR-0005](adr/ADR-0005-process-abi-ipc.md)).
- **Devices.** PCIe, and device memory protection through the IOMMU ([ADR-0007](adr/ADR-0007-iommu.md)). The first device code (virtio, NVMe and a network path held to QEMU's own network) is in the kernel for now. Device standards reach programs through the SDK ([ADR-0015](adr/ADR-0015-device-standards-sdk.md)).
- **Storage.** The native filesystem's on-disk format ([ADR-0006](adr/ADR-0006-intuencefs.md)).
- **Security.** One random-number generator for the whole kernel ([ADR-0016](adr/ADR-0016-kernel-random-numbers.md)), and speculation and processor hardening ([ADR-0017](adr/ADR-0017-speculation-processor-hardening.md)). The threat model is in [`engineering/THREAT_MODEL_SYSTEM.md`](engineering/THREAT_MODEL_SYSTEM.md).
- **Input.** Typed input from the keyboard ([ADR-0022](adr/ADR-0022-typed-input.md)), being built.
- **Console.** An early console that does not need the classic serial port ([ADR-0010](adr/ADR-0010-early-console.md)).

## Files and trust

- **One container for every native file.** Executables (`.program`), shared libraries (`.shlib`), applications (`.sealedapp`), installers (`.installer`), drivers (`.drvpkg`), the kernel image, the release manifest and debug symbols are all profiles of the native binary format, VNBF ([ADR-0001](adr/ADR-0001-vnbf.md), [the specification](spec/VNBF.md)).
- **Two signatures on everything trusted.** Each signed file carries an Ed25519 and an ML-DSA signature, and both must verify. Root, kernel and release keys are the stronger ML-DSA-87 ([ADR-0001](adr/ADR-0001-vnbf.md)). The verification code is in [`security/crypto/`](../security/crypto) and [`runtime/vnbf/`](../runtime/vnbf).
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

```mermaid
flowchart TB
  accTitle: How Intuence Operating System starts up
  accDescr: Six steps in order. The firmware starts the boot loader. The loader checks the kernel image's signatures, loads it and leaves the firmware's boot services. The kernel sets up its memory, interrupts and clock, reads ACPI's tables and starts the other processors, then starts its first programs in user mode. Every boot ends with a verdict on the kernel's own checks.

  S1["1. The firmware starts the boot loader"]
  S2["2. The loader checks the kernel image's signatures, loads it,<br/>and leaves the firmware's boot services"]
  S3["3. The kernel sets up its memory, interrupts and clock"]
  S4["4. It reads ACPI's tables and starts the other processors"]
  S5["5. It starts its first programs in user mode"]
  S6["6. Every boot ends with a verdict on the kernel's own checks.<br/>They run from step 3 on, and each reports its result<br/>on the serial console and on the screen"]

  S1 --> S2 --> S3 --> S4 --> S5 --> S6
```
