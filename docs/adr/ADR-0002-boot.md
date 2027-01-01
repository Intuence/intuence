# ADR-0002: Boot path from UEFI to the Framekernel (M1)

| | |
|---|---|
| Status | **Accepted** on 2026-11-07, under the owner's instruction of 2026-11-07 to finalise the design with the recommended options (B1–B8 as written, boot info 0.3, and B7 as decided below). B7's default was changed by Amendment 1, accepted by the owner on 2026-11-10 (decision sheet item 78). B5 gained one line on the SPCR's UART before a halt after a failed `ExitBootServices` by Amendment 2, accepted by the owner on 2026-11-21 (decision sheet item 342) and built by TASKS item 112 the same day, under QEMU only. Amendment 3, accepted by the owner on 2026-11-21 (decision sheet item 344), lets a bench build, and only a bench build, call `ResetSystem` after `ExitBootServices`; built by TASKS item 116 the same day, under QEMU only. Amendment 4, accepted by the owner on 2026-11-21 (decision sheet item 345), lets a bench build also reset the machine through the FCH's reset port and a triple fault, with no firmware code; three refinements to it were accepted the same day (decision sheet item 346); built by TASKS item 121 the same day, with item 346's refinements, under QEMU only. Two further reads before the call and one reworded line were added to Amendment 4 on 2026-11-22 (decision sheet item 348). Amendment 5, accepted by the owner on 2026-11-22 (decision sheet item 347), gives a bench build a minimal-program mode whose only reset after the call is a triple fault; the owner clarified the same day that it triple-faults after every successful call (decision sheet item 349). Both were built by TASKS item 128 the same day, under QEMU only, and rental G ran the minimal mode on a bench server the same day (`docs/research/2026-11-22-rental-g-findings.md`). Amendment 6, accepted by the owner on 2026-11-22 (decision sheet item 352), gives a bench build a bisection mode: the full loader's work with the OS-defined memory types left out, and Amendment 5's resets. It was built by TASKS item 131 the same day, under QEMU only, and rental H ran it on a bench server the same day (`docs/research/2026-11-22-rental-h-findings.md`). Amendment 7, accepted by the owner on 2026-11-22 (decision sheet item 353), changes B3 for every loader: the boot info and the kernel stack are allocated as `EfiLoaderData`, and the loader's translated map still names them. It was built by TASKS item 133 the same day, under QEMU only, and has not run on a machine (item 354). |
| Date | 2026-11-07; Amendment 1 2026-11-10; Amendment 2 2026-11-21; Amendment 3 2026-11-21; Amendment 4 2026-11-21; Amendment 9 2026-12-17, revised 2026-12-19; boot info 0.6 accepted 2026-11-10 and built 2026-11-11 (B4) |
| Owner decisions still open | None. B7, carried over from ADR-0001, was decided on 2026-11-07 and amended on 2026-11-10. |
| Implements | CLAUDE.md §19 (UEFI boot chain), §20 (boot manager, later), §58 (Secure Boot), VNBF §8.1 (chain of trust) |
| Code | `boot/info` (`intuence-boot-info`), `boot/uefi` (`intuence-boot-uefi`), `framekernel/`, `developer-tools/vnbf-pack` |

## Context

M1 step 1 ended with a loader that validates the system table and returns `EFI_UNSUPPORTED`. Step 2 must load a real Framekernel, which is a KRN profile VNBF image (VNBF §6.5). It must verify the image with the code that now exists (`vnbf-format`, `vnbf-merkle`, `intuence-crypto`), leave the firmware, and enter the kernel.

## Proposed decisions

### B1. Where the kernel comes from
The loader reads `\EFI\INTUENCE\KERNEL.VNBF`, using two protocols:
- `EFI_LOADED_IMAGE_PROTOCOL.DeviceHandle`, to find the volume the loader itself came from;
- `EFI_SIMPLE_FILE_SYSTEM_PROTOCOL` on that volume, to read the file.

A/B deployments with fallback (CLAUDE.md §20, §64) will replace the fixed path. *Alternatives considered:* a loader-embedded kernel, which would tie every kernel update to re-signing the loader; or a raw partition, which would need a block-level reader in the loader with no gain.

### B2. Verification order (VNBF-R1, §8.1)
Nothing variable-length is interpreted before it is verified.
1. `Image::parse`. The profile must be KRN.
2. Content digest: SHA-512 over the header and section table.
3. Signatures, by role `system-kernel`: exactly one entry with no certificate chain, by a key in the loader's compiled-in trust store, with both signatures verified over the statement (`vnbf_verify::verify_krn_block`, 2026-11-08; errata V1–V5, decided by the owner on 2026-11-08). Every byte of the kernel beyond the header and the section table is read only after this step.
4. Manifest SHA-256, then `KrnManifest::decode`, then `check_against`, which requires the entry point to lie in RX segment content.
5. `cpu_features`. Any non-zero value is refused until the CPUID tests in the key registry are implemented: fail closed.
6. Every SEGMENT's content against its Merkle root (`vnbf_merkle::root`), and the RELOCS section against its SHA-256.

Any failure stops the boot with a message on the console.

### B3. Placement
- One `AllocatePages(AllocateAnyPages, …)` call covers the whole image span.
- Each segment's content is copied to `base + mem_offset`, and the rest of `mem_size` is zero-filled.
- Then each RELOCS slot gets `*(base + rva) += base` (RELR, VNBF §6.1).

Memory types:
- **The kernel image** is `EfiLoaderCode`. When the boot info is built, it is marked `KernelImage` *by address*, which splits the containing region.
  - OVMF's default no-execute policy (`PcdDxeNxMemoryProtectionPolicy`) is understood to mark `EfiLoaderData` and the OS-defined range as non-executable, so code placed there could not run. `EfiLoaderCode` is the type UEFI intends for loaded code, and the firmware keeps it executable.
  - That NX default is from knowledge of EDK2, not verified in its source here. Using `EfiLoaderCode` is correct either way.
- **The boot info and the kernel stack** are data. They use **OS-defined types**: UEFI reserves 0x8000_0000 and above for OS loaders. 0x8000_0002 is the boot info and 0x8000_0003 the kernel stack, so the firmware's own memory map identifies them.

*KASLR:* in M1 the physical base is whatever the firmware returns. A randomized base, from `EFI_RNG_PROTOCOL`, belongs with the kernel's own page tables in M2, when the virtual layout becomes the kernel's to choose.

### B4. The boot-info structure

*0.3 (2026-11-07, ADR-0004 H4):* `page_table_root`, `direct_map_base`, `kernel_virtual_base` and `flags` (KASLR) are appended (128 bytes). The boot-info pointer in RDI and the initial RSP are direct-map addresses; every other address field stays physical. The page below the stack is a guard (not mapped).

*0.4 (2026-11-08, ADR-0010 E1, **accepted by the owner on 2026-11-08**, CLAUDE.md §84):* the firmware's framebuffer is appended (48 bytes, `size` 176): physical base, size, the virtual address the loader mapped it at, width, height, stride and the channel masks of a 32-bit pixel, or all zero if there is none. A missing or unusable framebuffer never stops the boot. `intuence-version.toml` carries 0.4 on the branch that implements it.

*0.5 (2026-11-09, **accepted by the owner on 2026-11-09**, decision sheet item 69, CLAUDE.md §84):* two region kinds, `SpecificPurpose` (14) and `HotPluggable` (15). The loader gives them to conventional memory (type 7) whose descriptor carries `EFI_MEMORY_SP` (UEFI 2.8: memory set aside for one purpose, such as high-bandwidth or CXL-attached memory) or `EFI_MEMORY_HOT_PLUGGABLE` (UEFI 2.11: memory that can be removed while the machine runs); specific-purpose wins when both are set. The kernel allocates from neither and does not direct-map them, so neither reaches general use until the kernel can manage it. Other types keep the kind their type gives, since the kernel uses no other type as general RAM yet; when it reclaims `LoaderReclaimable` memory, that reclaim must consult the same attributes. Research: `docs/research/2026-11-09-uefi-2.8-to-2.11.md`.

*0.6 (2026-11-10, **accepted by the owner on 2026-11-10**, decision sheet item 147, CLAUDE.md §84; built on 2026-11-11 by task 18b and booted under QEMU):* one field is appended, `boot_seed`, a `u64`: the physical address of 64 bytes inside the region that holds the boot info, or 0 when the loader has none to give (`size` 184). The bytes are secret: output of the loader's own random-number generator, for the kernel's to take as extra input. The kernel checks they lie inside the boot-info region, takes them, and overwrites them before another processor starts. Neither side prints them. They are given by address because `BootInfo` is copied and printed. The decision and its reasons are ADR-0016 R10; `intuence-version.toml` says 0.6 since task 18b built it; the kernel also requires the area to lie clear of the header and of the region and segment arrays. *Amended 2026-11-11 (decision sheet item 166; ADR-0016 Amendment 1), still as 0.6 because 0.6 has not landed:* the area `boot_seed` names is 72 bytes, the 64 of the seed and then 8, a little-endian `u64` from the loader's generator, from which the kernel places its stacks' region when it builds its page tables. The kernel takes that value once, overwrites all 72 bytes when its generator takes the seed, and prints none of them.

*0.7 (2026-11-13, **accepted by the owner on 2026-11-13**, decision sheet item 293, CLAUDE.md §84; built by TASKS item 40, on `main` since 2026-11-14, pull request 27):* the loader gives `Reserved` to UEFI type 0 (`EfiReservedMemoryType`) alone, and two region kinds are added after `HotPluggable`. `Unaccepted`: UEFI type 15 (`EfiUnacceptedMemoryType`), memory the kernel does not use until it can accept it; it counts as RAM where a device's BAR is checked against RAM, and it is not firmware data. `FirmwareOther`: UEFI type 13 (`EfiPalCode`), the OEM types (0x7000_0000 to 0x7FFF_FFFF), the OS types (0x8000_0000 and above, except the system's own two) and any type the loader does not know; firmware memory the kernel never uses, treated as `Reserved` where BARs and firmware tables are checked, and never accepted under an RMRR or an IVMD (ADR-0007 Amendment 1, R3). Until 0.7 the loader gave `Reserved` to all of these, so the kernel could not tell them apart. The independent review of TASKS item 40 found it (finding L2). Alternatives: carry each region's raw UEFI type (a larger change to the region record), or give these types the existing `Unusable` kind (which names memory with errors, and loses what unaccepted memory is). Cost (ADR-0018 V3): none, by construction: the loader translates each descriptor once at boot, and the kernel allocates from neither new kind.

`intuence-boot-info` defines the structure, at version 0.2 (`intuence-version.toml [compatibility] boot-info`); major 0 means unstable, so the kernel accepts only its exact version. It contains:
- a magic number, the version and the structure's size;
- the physical memory regions, using the system's own kinds: the loader translates the UEFI map so the kernel never sees UEFI structures;
- the kernel base and span;
- the ACPI 2.0 RSDP, from the configuration table;
- the UEFI system table, for runtime services later;
- the kernel stack;
- *(0.2, 2026-11-07)* the **kernel segment table**: for each SEGMENT, in RVA order, its RVA, its length in pages, and R/W/X access bits taken from the verified VNBF segment table (at most 16). A RELRO segment arrives without W, because the loader has already applied the relocations. The loader checks the list with `intuence_boot_info::check_segments` before `ExitBootServices`, and the kernel checks it again: aligned, non-empty, sorted, disjoint, inside the span, readable, never W and X together.

The segment table exists so that the kernel maps its own image with exactly the permissions the signed image declares, instead of trusting linker symbols or re-parsing ELF. The kernel's first address space (`framekernel::kernel_space`) maps:
- each kernel segment with its declared access;
- a read/write, never-executable identity direct map of `Usable`, `LoaderReclaimable`, `BootInfo`, `KernelStack` and `AcpiReclaimable` regions;
- nothing else. Page 0, MMIO, ACPI NVS, runtime services and reserved memory stay unmapped, and the `KernelImage` region is outside the direct map, so there is no writable alias of kernel code.

The kernel validates the header before it trusts any other field. The KRN manifest records the boot-info version the kernel expects (key 24), and the loader refuses a mismatch.

### B5. Leaving the firmware
1. Allocate everything first: the kernel pages, a 64 KiB stack, the boot-info page with room for the region array, and the memory-map buffer.
2. Print the last console line, then clear the loader's panic console.
3. Call `GetMemoryMap`, translate it into the region array (no allocation happens here), then `ExitBootServices(map_key)`.
4. On `EFI_INVALID_PARAMETER`, which means the map changed, get the map and translate again, then retry once, as UEFI 2.11 §7.4 allows.

After that, the loader calls nothing in the firmware.

### B6. Entering the kernel

*Since 2026-11-07 (ADR-0004 H4):* the loader builds the first higher-half tables with the shared `intuence-paging` layout builder (from a memory map taken after every allocation, with no firmware call during the build), relocates the kernel for its KASLR-chosen virtual base, and enters through a naked stub that sets EFER.NXE and CR0.WP, loads CR3, switches to the direct-map stack and calls the virtual entry. The stub's own pages are mapped at their identity address in those tables; the kernel's own tables, built next, drop them. The bullets below describe the original identity-mapped entry.

- `cli`; RSP set to the 16-byte-aligned top of the kernel stack; RBP cleared.
- Then `call entry`, with RDI holding the boot-info address. That is the System V convention (`extern "sysv64"`), explicit in the assembly because the loader itself is built for the Microsoft x64 ABI.
- The firmware's identity mapping stays active. The kernel then installs its own page tables (M2, done 2026-11-07): it sets EFER.NXE and CR0.WP and loads CR3, then proves the protections with four deliberate faults: a write to code, a write to read-only data, a fetch from writable data and a read of page 0.
- If the kernel ever returns, the loader halts the CPU.

### B7. Boot trust anchor (decided 2026-11-07; default order reversed by Amendment 1, 2026-11-10)
**Both, in this order of preference for shipping:**
1. **Default: a first stage signed under Microsoft UEFI CA 2023.** A minimal first-stage loader carries the Microsoft signature so Intuence Operating System boots on stock PCs with Secure Boot on. That stage trusts nothing but the system's own release keys: it verifies the system's loader and every later stage with the VNBF hybrid suite (Ed25519 + ML-DSA-87, ADR-0001 D3), so Microsoft's key vouches only for the first stage. The annual audit the CA requires is a cost to plan for.
2. **Supported: machines with the project's own keys.** OEMs and users may enroll the project's keys in the firmware's `db` (and remove others), which drops the Microsoft link entirely; the same Intuence Operating System chain applies from the first stage on.
3. **Developer mode (B8)** stays for unsigned development images and never ships.

*Alternatives:* Microsoft signing only (no option with the project's own keys), or Intuence Operating System enrollment only (most PCs could then not boot Intuence Operating System without changing firmware settings).
*Consequences:* the first stage stays small and changes rarely (each change needs a new Microsoft signature); Secured-core PCs, which may not trust the third-party CA by default, need the path with the project's own keys, or a firmware setting. Obtaining the signature is a business step outside the code.

### B8. Developer mode
A loader built with the `developer-mode` feature accepts an unsigned KRN image and says so on the console. The `xtask` boot test builds this variant.

A loader built without the feature refuses unsigned images. It also verifies signed ones (since 2026-11-08), against the compiled-in trust store, and that store is empty until the system's own kernel key exists (errata V4). So a build without the `test-trust-store` feature still cannot boot anything, which is the safe failure.

Developer mode is a build feature, never a runtime choice. A developer-mode loader verifies a signed image like any other (errata V5, decided by the owner on 2026-11-08).

## Consequences
- The kernel binary is a static-PIE ELF converted by `vnbf-pack`. The loader never parses ELF (ADR-0001 D1).
- QEMU + OVMF proves this path end to end. Physical hardware is still unproven (CLAUDE.md §74).
- The kernel's signature is verified (B2 step 3), but no protection against physical tampering exists yet: there is no release key, and the loader itself is not checked until B7's first stage exists.

## Amendment 1 (2026-11-10): the project's own keys first

*Accepted by the owner on 2026-11-10, as recommended (decision sheet item 78; CLAUDE.md §18, §19, §58).*

**Change.** B7's two shipping paths swap order. **The default is now B7 item 2:** users and OEMs enroll the project's keys in the firmware's `db`. The Microsoft-signed first stage (B7 item 1) stays the plan, and it starts once an organisation exists that can hold the signature.

**Why.** Getting a first stage signed under Microsoft's third-party UEFI CA takes three things a public open-source project run by one person cannot provide today:

- **A Partner Center account and an EV code-signing certificate.** Microsoft's published UEFI signing requirements ask for both ([Microsoft, 2021](https://techcommunity.microsoft.com/blog/hardwaredevcenter/updated-uefi-signing-requirements/1062916)). EV certificates are issued to organisations, not individuals.
- **An annual security audit.** Since October 2025, submitters to the third-party CA must pass one every year, run by an independent partner Microsoft approves. Microsoft's page lists this under "Coming soon" ([Microsoft, posted 2025-09-21, updated 2026-06-26](https://techcommunity.microsoft.com/t5/hardware-dev-center/signing-with-the-new-2023-microsoft-uefi-certificates-what/ba-p/4455787)).
- **No shim exemption for Intuence Operating System.** Shim submissions avoid the separate audit through the shim review board, but shipping `shim` would put third-party boot code in the system's chain (§3).

The 2011 CA expired in June 2026, so only the 2023 CA matters ([Microsoft](https://support.microsoft.com/help/5062710)).

**Alternatives.**

| Alternative | Why not |
|---|---|
| Keep B7 as decided | The default would depend on a signature the project cannot obtain yet |
| Ship `shim` | Breaks §3 |
| Drop the Microsoft path for good | Most PCs could then never boot Intuence Operating System without a firmware change. B7 rejected this, and nothing has changed that |

**Consequences.**

- On most PCs, booting Intuence Operating System with Secure Boot on means putting the firmware into its custom key mode and enrolling the project's keys. Secured-core PCs were already in that position (B7). The installer must guide this step (§21, §22). It is not yet built.
- Enrolment needs the system's own release keys, which do not exist yet (TASKS item 6: the signing ceremony, §60).
- Developer mode (B8) is unchanged.
- B7's first stage is still worth building small and stable, because the same first stage is what Microsoft would later sign.

**Migration.** Nothing built changes: neither path exists yet. CLAUDE.md §19 says which path is the default (revision 7.3).

## Amendment 2 (2026-11-21): one line on the SPCR's UART before a halt after `ExitBootServices`

*Accepted by the owner on 2026-11-21 ("Yes, keep it"; decision sheet item 342). Proposed by TASKS item 112's contract (Q6). Built by TASKS item 112 the same day, under QEMU only.*

**Change to B5.** After the first `ExitBootServices` call the loader still calls nothing in the firmware. If that call and its one retry both fail, or the retry cannot be made, the loader now does one more thing before it halts: it writes one line to the UART boot info would name (Amendment 3 of ADR-0010: the SPCR's 16550 in I/O space, as the loader's walk found it before the call), and then halts as before. The line names each call's status, or why there was no retry:

```text
intuence-boot: ExitBootServices failed (first call EFI_INVALID_PARAMETER, retry EFI_INVALID_PARAMETER): halting
```

- **No firmware call.** The loader reads that UART's line-status register and writes its transmit register with `in` and `out`, as the firmware left it programmed. It does not reprogram it.
- **Bounded.** Each byte waits for room for at most 100,000 line-status reads, the kernel's own bound. A byte that never finds room ends the line, and the loader halts anyway.
- **Only on the failure path.** A boot whose call succeeds writes nothing to the UART, and its console is unchanged. A machine whose firmware names no such UART gets no line, as before.
- It is the loader's only direct write to a UART (ADR-0010 Amendment 4).

**Why.** The failed retry is the loader's one silent end. On rentals B and C (2026-11-20 and 2026-11-21) nothing reached the serial console between the loader's last line and the kernel's first, and a failed retry was the first cause rental C's findings ranked (`docs/research/2026-11-21-rental-c-findings.md`). On a server whose console is the SPCR's UART, the line says why at no cost to a boot that succeeds.

**Alternatives.**

| | Why not |
|---|---|
| Keep the silent halt | A failed `ExitBootServices` stays indistinguishable from a hang anywhere after it |
| Print through the firmware's console after the failure | UEFI 2.11 §7.4 allows only the memory-map service and `ExitBootServices` after the first call: the console may already be shut down |
| Only in bench builds (TASKS item 112) | Every machine whose console is the SPCR's UART would still halt silently |

**Performance cost (ADR-0018 V3).** None, by construction: the line is written only on the path that ends in a halt, and a boot that leaves the firmware does no extra work for it.

**Threat model (§58).** The write goes only to the port the SPCR named and the shared parser accepted (ADR-0010 Amendment 3), never to a guessed one. It happens after the firmware stopped driving the UART, and the loader halts right after it.

**Code (built by TASKS item 112, under QEMU only).** `boot/uefi/src/uart.rs` (the bounded writer and the line, host-tested through a port trait) and `boot/uefi/src/main.rs` (the calls' statuses and the port instructions).

## Amendment 3 (2026-11-21): a bench build may call `ResetSystem` after `ExitBootServices`

*Accepted by the owner on 2026-11-21 ("Allow in test builds"; decision sheet item 344). Proposed by rental D's findings (`docs/research/2026-11-21-rental-d-findings.md`, rank 1). Built by TASKS item 116 the same day, under QEMU only.*

**Change to B5, for bench builds only.** A loader built with `--cfg intuence_bench` (TASKS item 112) may make one call into the firmware after `ExitBootServices`: the runtime service `ResetSystem`, with a cold reset. It makes the call only to end a diagnostic boot on a rented bench machine. If the machine is still running two seconds after the call, the loader writes the reset register that the FADT names, which it read and checked as untrusted input during its table walk before the call. Then it halts.

- **Why:** on rentals B, C and D nothing reached the console after the loader's last line, and nothing told the two remaining causes apart: a call that never returns, and a console port that the firmware's exit switches off. A deliberate reset after the call is a signal that does not depend on that port. A reset proves the call returned.
- **Every loader that is not a bench build is unchanged:** B5 holds for it in full, as Amendment 2 left it. A bench loader is never signed or packaged (TASKS item 112's F1 to F3), and `cargo xtask check` and the reproducible gate show that no normal image contains this code.
- **Why `ResetSystem` first:** UEFI defines it as a runtime service, callable after `ExitBootServices`. The FADT's reset register needs no service call. On the board in question, though, it is an SMI command port, and nothing has shown that it resets the machine.

**Alternatives.**

| | Why not |
|---|---|
| The FADT's reset register alone, with no exception to B5 | Less certain to reset this board, and a reset that does not happen would read as the call never returning |
| A reset from the kernel | The kernel is not entered in this diagnostic, and its console is the port in question |

**Performance cost (ADR-0018 V3).** None, by construction: only bench builds contain the code, and none ships.

**Threat model (§58).** Only bench builds, which are never signed, contain the call. The FADT is parsed as untrusted input, and a register that fails the check is not written.

**Code (built by TASKS item 116, under QEMU only).** `boot/uefi/src/bench.rs` (the UART's registers and their write-back, the FADT's reset register checked as untrusted input, and the lines; host-tested through a port trait and FADTs built in the tests) and `boot/uefi/src/main.rs` (the counter's rate over the firmware's `Stall`, `ResetSystem` from the runtime services table, the waits and the writes), all under `--cfg intuence_bench`. Under QEMU, `cargo xtask boot-bench` shows the reset through `ResetSystem`, and through the FADT's register when `ResetSystem` is not called; control BC-6, both silenced, fails it.

## Amendment 4 (2026-11-21): a bench build may reset the machine with no firmware code

*Accepted by the owner on 2026-11-21 ("Allow it"; decision sheet item 345). Proposed by rental E's findings (`docs/research/2026-11-21-rental-e-findings.md`, rank 1, on `land/batch-9` until it lands). Built by TASKS item 121 the same day, with item 346's refinements, under QEMU only.*

**Change to B5 and to Amendment 3, for bench builds only.** A loader built with `--cfg intuence_bench` may, in addition to Amendment 3's two methods, reset the machine in ways that run no firmware code:

1. **Before the call, it reads and prints, and writes nothing:**
   - the FCH power-management block's decode-enable register, which says whether port `0xCF9` is decoded;
   - the bit that stops a write to `0xCF9` from resetting;
   - the two bits that let a processor shutdown reset the system;
   - the register that names the cause of the last reset.

   The block is at the address the firmware's own DSDT describes. A value that contradicts the documents' layout makes the loader say so, and then skip the control in step 2.
2. **The control, before the call:** if the last reset was not the loader's own `0xCF9` reset, the run is the boot's first. The loader writes `0x06` (a warm reset) to port `0xCF9` and makes no call. The FCH's own record of that reset then marks the next run.
3. **After the call:** in a run whose last reset was the loader's `0xCF9` reset, the loader writes `0x06` to `0xCF9` as the very first thing after `ExitBootServices` returns, before any line, register read or write-back. If no reset has come 100 ms later by the time-stamp counter, it loads an IDT with a zero limit and executes `int3`, a triple fault. If it is still running after that, it falls through to Amendment 3's order: `ResetSystem`, then the FADT's register, then the halt.

- **Why:** on rental E, three boots ended at the marker before the call, with no reset. That reads two ways: the call never returns, or it returned and both the console's path and the firmware's reset failed. Each reset of Amendment 3 runs firmware code (`ResetSystem`; on this board the FADT's register is an SMI command port). A reset with no firmware code, made before anything else after the call, separates the two. A second run in the boot proves the call returned.
- **What must hold on the machine:** whether `0xCF9` or a shutdown resets the machine depends on FCH bits the firmware sets. Step 1 prints them, and step 2's control shows `0xCF9` resetting before anything rests on it. The registers come from AMD's FCH documents for related parts, not from this processor's own. A run that finds no record of its own reset can only count runs.
- **Every loader that is not a bench build is unchanged,** as for Amendment 3. A bench loader is never signed or packaged (TASKS item 112's F1 to F3), and the reproducible gate shows that no normal image contains this code.

**Alternatives.**

| | Why not |
|---|---|
| Swap Amendment 3's order: the FADT's register first, then `ResetSystem` | Stays within item 344, but the FADT's register still runs firmware code on this board, so a silent boot would still read two ways |
| No more rentals: only the free comparison with a minimal UEFI program, and the COM port's ACPI objects read offline | Separates nothing by itself. The comparison is done anyway, in TASKS item 121 |
| A triple fault alone | Whether a shutdown resets this board depends on two FCH bits nothing has read. With `0xCF9` first and the control, a run that is not reset says which method failed |

**Refinements (2026-11-21, decision sheet item 346).** TASKS item 121's review found three places where the text above would make the diagnostic answer less, or nothing. The owner accepted all three, and they replace the text where they differ:

1. **No record of the last reset.** A run whose FCH record names no documented reset cause makes the call, and resets after it as step 3 says. Without this, a firmware that clears the record at start-up would make every run a control, and the call would never be made. Such a boot has no control. Its result rests on the `0xCF9` decode, trap and shutdown bits the loader prints, and the findings must say so.
2. **The reset only after a successful call.** After the call returns, the loader first compares the returned status, and nothing else comes before the reset: no line, no register read, no write-back. The `0xCF9` write follows only `EFI_SUCCESS`. After an error, the loader's normal retry runs, and its return gets the same check. So a second run proves the call succeeded, and a retry that hangs is not hidden behind a reset after the failed first call.
3. **The triple fault only where it can reset.** The triple fault is used only when the FCH's shutdown-message bit (`PMx74` bit 17) is set, which the loader prints. With it clear, the loader goes straight on to Amendment 3's order. Otherwise the processor would stop silently, and `ResetSystem` and the FADT's register would never run.

**Performance cost (ADR-0018 V3).** None, by construction: only bench builds contain the code, and none ships.

**Threat model (§58).**
- Only bench builds, which are never signed, contain the code.
- Before the call, the loader only reads the FCH's registers, at the address the firmware's DSDT describes.
- The only writes are the documented warm-reset command to `0xCF9` and the loader's own IDT, made to end a diagnostic boot on a rented bench machine.

**Code (built by TASKS item 121, with item 346's refinements, under QEMU only).** All under `--cfg intuence_bench`:
- `boot/uefi/src/fch.rs`, with no `unsafe`: the FCH's registers; the DSDT's region, found by a bounded scan; the walk of the firmware's page tables; the layout check; the branch; the lines. It is host-tested.
- `boot/uefi/src/main.rs`: the reads, the control, the compare of the returned status, the `0xCF9` write after the call, the wait and the triple fault.

QEMU has no AMD FCH. `BENCH-FCH`, which only QEMU's ESP may hold and the rental tool refuses, stands in for the reads. Under QEMU, `cargo xtask boot-bench` shows each path:
- the control;
- `0xCF9` after the call;
- the triple fault;
- the fall-through to Amendment 3's order;
- no record;
- the reset only after the retry succeeds;
- the normal path after both calls fail;
- a contradicting layout;
- a control that does not reset.

It also reads the bench loader's machine code. Between the call and the `0xCF9` write it allows only the status's compare, the plan's loads and compares, and branches. The planted controls, each of which must fail, are in TASKS item 121's entry.

**Addition (2026-11-22, decision sheet item 348).** Rental F (2026-11-22) showed that this board keeps the FCH's own reset at `0xCF9` off and resets through the firmware's code when the port is written (`docs/research/2026-11-22-rental-f-findings.md`). The owner accepted three changes to step 1, for bench builds only:

1. **The live boot services table.** Before its last line, the loader reads the system table's boot services pointer again, compares the live table byte for byte with its own copy over the copy's size, and prints whether they are the same, both `ExitBootServices` pointers and both header CRC32 fields. A byte compare is exact, and needs no CRC-32 in the loader. It runs in the full bench mode. Amendment 5's minimal mode uses the live table, so it has nothing to compare.
2. **Where the firmware's `0xCF9` trap goes.** One more FCH register is read and printed: `SMIxC0` bits 27:26, which route a write of bit 2 to `0xCF9` to nothing, an SMI, an NMI or IRQ13. It is read behind the same gate as the power-management block: an AMD processor, a DSDT system-memory region that holds it, and the firmware's page tables mapping it to itself.
3. **One line reworded.** The bit step 1 calls "the bit that stops a write to `0xCF9` from resetting" (`PMxD2` bit 6) is printed as the FCH's own reset at `0xCF9` turned off, so that the firmware can trap the write. On rental F the bit was set, and `0xCF9` still reset the machine through the firmware.

These are reads only: one FCH register behind the gate that already admits the power-management block, and the firmware's own boot services table through the pointer the system table holds. No write and no firmware call is added. Performance cost (ADR-0018 V3): none, by construction; only bench builds contain them. They were built with Amendment 5 by TASKS item 128 the same day.

## Amendment 5 (2026-11-22): a bench build's minimal-program mode

*Accepted by the owner on 2026-11-22 ("Allow it"; decision sheet item 347). Proposed by rental F's findings (`docs/research/2026-11-22-rental-f-findings.md`, rank 3). TASKS item 128 built it the same day, at `32b6e043`, under QEMU only; rental G ran it on a bench server the same day (`docs/research/2026-11-22-rental-g-findings.md`).*

**Change to Amendment 4, for bench builds only.** A bench loader may be built, with `cargo xtask bench-build --minimal`, in a minimal-program mode. The mode is chosen when the image is built, not by a switch file, so that the rented run makes no file-protocol call before the call it tests. In that mode the loader does, in order:

1. **Its first lines:** the system table checked, the console opened and the banner printed, as now.
2. **The memory map,** read into a buffer that is static in the image and translated into regions in another static array. It makes no `AllocatePages` or `AllocatePool` call.
3. **Only the walks Amendment 4 needs:** the RSDP and XSDT to the SPCR, the FADT and the DSDT; then Amendment 4's step 1 and its addition's `SMIxC0` read, behind the same gate. Under QEMU, which has no FCH, stand-in values come from a small ACPI table with a signature of the system's own that only `xtask` plants; the loader finds it in the same walk, with reads only.
4. **The branch, on the FCH's record of the last reset (`PMxC0`):**
   - **A shutdown** (bit 23): the run makes the call.
   - **Another cause:** the boot's first run, the control. It prints a line, masks interrupts and triple-faults, and makes no call. This needs both bits that let a shutdown reset the system (`PMx74` bit 17 and `PMx08` bit 20). With either clear, the run says so and makes the call with no control.
   - **No record, or a layout that contradicts the documents:** the call, with no control, as Amendment 4's refinement 1 and step 1 say.
5. **The call:** the memory map read again into the static buffer, `X` written straight to the UART, and `ExitBootServices` called through the pointer in the live boot services table, read from the system table there and then.
6. **After the call:**
   - after `EFI_SUCCESS`, the status compare, then the triple fault. Nothing comes between them: no line, no load, no store, no port. There is no `0xCF9` write anywhere in this mode;
   - after an error, the loader's retry, with `Y` and the same check after it;
   - after a second error, Amendment 2's line, then Amendment 3's order.

**What it does not do:**
- no kernel file read, and no verification;
- no random-number generator;
- no allocation at all, and so no pages of the system's OS-defined memory types;
- no page tables, and no framebuffer search;
- no copy of the boot services table;
- no `Stall`, no UART register reads or write-back, and no line written straight to the UART but the marks.

**Where it differs from Amendment 4's accepted text:**
- **Step 2's control** is a triple fault, not `0x06` to `0xCF9`, and the record that marks the next run is `PMxC0` bit 23, not bit 19.
- **Step 3's first reset** is the triple fault, with no `0xCF9` and no 100 ms wait.
- **"What must hold on the machine":** the control shows the shutdown path resetting, not `0xCF9`.
- **Refinement 2:** it is the triple fault that follows only `EFI_SUCCESS`.
- **Refinement 3** decides the control, with `PMx08` bit 20 also required, since AMD's documents record bit 23 only with both set. After a successful call it does not apply in this mode: the triple fault follows `EFI_SUCCESS` whatever the two bits say (decision sheet item 349).
- **B5** is unchanged: after a successful call, the mode calls nothing in the firmware.

- **Why:** five rentals, four firmware revisions and two loaders gave the same stop. Rental F showed it beside a positive control in the same boot: `ExitBootServices` does not return. TASKS item 127 measured the loader's stack under QEMU at no more than 10.1 KiB on the rented runs' unsigned path (7.9% of the 128 KiB UEFI promises) and about 23 KiB on the signed path (17.7% to 18.2% over the runs), so the stack is very unlikely to be the cause. What is left is whether the cause is in what the system's loader does before the call, or in starting any program this way on this firmware. A program that does almost nothing, with a reset after the call that runs no firmware code, answers it either way. If the call returns, the list of what the system's loader adds is bisected, a rental each, starting with the OS-defined memory types.
- **What must hold on the machine:** a shutdown resets the system only with the two FCH bits the loader prints. Whether the firmware's exit turns the shutdown message off is not known, and the findings weigh it low.
- **Every loader that is not a bench build is unchanged,** and so is the full bench mode, apart from Amendment 4's addition. A minimal-mode image is never signed or packaged, and the reproducible gate shows that no normal image contains this code.

**Clarification (2026-11-22, decision sheet item 349).** As first accepted, this text kept refinement 3 after the call, which would send a run whose shutdown bits are clear to Amendment 3's order and so into the firmware. It also said that, after a successful call, the mode calls nothing in the firmware. TASKS item 128's review found the conflict, and the owner chose the second: after `EFI_SUCCESS` the minimal mode always triple-faults, and makes no firmware call. Where a shutdown bit is clear, the machine may stop without a reset. The line the run prints before the call already says the bits were clear, and the findings must read such a run as unresolved. After an error, Amendment 2's line and Amendment 3's order still follow; there the FADT step is skipped when its register is I/O port `0xCF9`, since this mode writes nothing there.

**Alternatives.**

| | Why not |
|---|---|
| The mode chosen by a switch file (`BENCH-MINIMAL`) | One bench image would serve both modes, but every rented run would first make the switch file's firmware calls, the same ones the kernel's read makes, and a hang there would read like the stop under test |
| No more rentals for now: only Amendment 4's addition, at no cost | Leaves open whether the cause is in the system's loader or in the firmware's exit |

**Performance cost (ADR-0018 V3).** None, by construction: only bench builds contain it, and none ships.

**Threat model (§58).**
- Only bench builds, which are never signed, contain it.
- Before the call, it reads only memory the firmware's map describes, the FCH's registers behind Amendment 4's gate, and its own static buffers.
- Its only writes are the loader's own IDT, with a zero limit, for the triple fault, and the `X` and `Y` bytes to the UART the SPCR names. It writes nothing to `0xCF9` and nothing to the FCH.

## Amendment 6 (2026-11-22): a bench build's bisection mode

*Accepted by the owner on 2026-11-22 ("Allow it"; decision sheet item 352). Proposed by rental G's findings (`docs/research/2026-11-22-rental-g-findings.md`, on `land/batch-10` until it lands), whose reading R puts the cause of the stop most likely in what the system's loader does before the call. TASKS item 131 built it the same day, under QEMU only (`claude/t131-bisect-mode`, gated at `4165ecfb`), and rental H ran it on a bench server the same day, on firmware 2.5a (`docs/research/2026-11-22-rental-h-findings.md`).*

**Change for bench builds only.** A bench loader may be built, with `cargo xtask bench-build --bisect`, in a third mode, chosen when the image is built like Amendment 5's. It does, in order:

1. **The full bench loader's work before the call, unchanged:** the system table and console; the kernel's read and verification; the random-number generator; the framebuffer search; the copy of the boot services table; the memory map, the page tables built in memory and the SPCR; the FADT and the DSDT; Amendment 4's FCH reads, with `SMIxC0` behind its gate; the live table's compare of Amendment 4's addition; the entry state's reads, the `Stall` and the UART register reads.
2. **One change before the call:** the kernel stack and the boot info are allocated as `EfiLoaderData`, not as B3's OS-defined types `0x8000_0003` and `0x8000_0002`. The loader prints, from its own last translated map and with no firmware call, that the map holds no region of an OS-defined type.
3. **The branch, on the FCH's record of the last reset,** as Amendment 5's step 4: a shutdown (bit 23) makes the call; another cause makes the boot's first run the control, a triple fault and no call, with both shutdown bits required; no record, or a layout that contradicts the documents, makes the call with no control.
4. **The call** through the copied table, as every loader that stopped made it, with `X` written straight to the UART before it.
5. **After the call,** as Amendment 5's step 6 and item 349: after `EFI_SUCCESS`, the status compare, then the triple fault, with nothing between them; after an error, the retry with `Y`; after a second error, Amendment 2's line, then Amendment 3's order, with the FADT step skipped where its register is I/O port `0xCF9`. There is no `0xCF9` write anywhere in this mode.

The kernel is never entered, as in every bench mode, so no kernel reads a boot info whose pages the firmware's map calls loader data.

**Where it differs from accepted text:**
- **B3:** in this mode only, the boot info and the kernel stack are `EfiLoaderData`, so the firmware's map does not identify them. Every loader that is not this mode's is unchanged.
- **Amendment 4, steps 2 and 3, and refinement 2:** as in Amendment 5, the control is a triple fault recorded as bit 23, and after `EFI_SUCCESS` the triple fault is the first thing, with no `0xCF9` and no wait, whatever the shutdown bits say (item 349).
- **Amendment 4's addition, item 1:** the live table's compare runs in this mode too.
- **Amendment 5, "What it does not do":** this mode does all of those but the OS-defined types. It borrows only Amendment 5's resets, and the minimal mode is unchanged.
- **B5** is unchanged: after a successful call, the mode calls nothing in the firmware.

- **Why:** rental G ran Amendment 5's minimal program on firmware 2.4a. After each call the firmware started again about 49 seconds later, the same delay as after the control's own reset, and the run after it read a shutdown, so the call most likely returned. On the same revision, rental E's bench loader made the same call and nothing followed. Amendment 5's "Why" names the next step: bisect what the system's loader adds, starting with the OS-defined memory types. Item 350 pauses rentals until two questions share one, and this mode puts two: whether the firmware changes its boot services table after the loader copies it, and whether the call returns without the OS-defined types.
- **What each outcome means:** a reset after each call, with the next run reading bit 23, means the OS-defined types stop the call. `X` and nothing more, with the table's line saying it did not change, means neither is the cause, and the bisection goes on. `X` and nothing more, with the table changed, makes the stale copy the first suspect. A hang reads cleanly only on 2.4a, where the minimal program returned; the record names the revision.
- **Every loader that is not a bench build is unchanged.** A bisection-mode image is never signed or packaged, and the reproducible gate shows that no normal image contains this code.

**Alternatives.**

| | Why not |
|---|---|
| The full bench image as it stands | One question only, the table's; and its first reset after the call is `0xCF9`, which on this board is an SMI into firmware code, so a returning call could read as a hang |
| Calling through the live table, in place of the memory types | If the table's line says it did not change, a call through the live table is the same call; it comes next only if the table differs |
| Leaving out half the list at once | A return would not say which of the parts left out was the cause |
| No rental: the pause continues | The bisection waits |

**Performance cost (ADR-0018 V3).** None, by construction: only bench builds contain it, and none ships.

**Threat model (§58).**
- Only bench builds, which are never signed, contain it.
- Before the call, it reads what the full bench mode reads, and allocates what it allocates, of another type.
- Its writes are the full bench mode's own pages, the loader's own IDT for the triple fault, and the `X` and `Y` bytes to the UART the SPCR names. It writes nothing to `0xCF9` and nothing to the FCH.

**Note (2026-11-22, TASKS item 131's review, R131-7; the coordinating session's reading, not an amendment).** The threat model's list of writes above is narrower than this amendment's own steps, which the owner accepted. Step 1 keeps the full bench loader's work before the call unchanged, and that work includes its UART line and register writes before the call: the line written straight to the UART, and the UART's line-control setting. Step 5 keeps, after a second error, Amendment 2's line and Amendment 3's order: `ResetSystem`, then the FADT's reset register where it is not I/O port `0xCF9`. The steps decide, and the list above is to be read as including those writes. The mode still writes nothing to `0xCF9` and nothing to the FCH, and after a successful call it writes nothing before its triple fault (item 349).

**Note (2026-11-22, after Amendment 7; the coordinating session's reading, not an amendment).** Amendment 7 (item 353) makes step 2's change every loader's: every loader now allocates the boot info and the kernel stack as `EfiLoaderData`. So the first bullet under "Where it differs from accepted text", "in this mode only" and "Every loader that is not this mode's is unchanged", describes B3 before Amendment 7. What still sets this mode apart from the full bench mode is step 2's line about the map, and Amendment 5's resets in steps 3 and 5. No word of the steps changes.

## Amendment 7 (2026-11-22): the boot info and the kernel stack allocated as loader data

*Accepted by the owner on 2026-11-22 ("Change B3"; decision sheet item 353). Proposed by rental H's findings (`docs/research/2026-11-22-rental-h-findings.md`, on `land/batch-10` until it lands). TASKS item 133 built it the same day, under QEMU only (`claude/t133-loader-data`, gated at `1dd96c44`); it has not run on a machine (item 354).*

**Change to B3, for every loader.** The boot info and the kernel stack are allocated as `EfiLoaderData`, not as the OS-defined types `0x8000_0002` and `0x8000_0003`. The firmware's own memory map no longer identifies them. The loader's translated map, the one boot info hands to the kernel, still names them by address as boot info and kernel stack, as it already names the kernel image (`memmap::carve`), so the kernel sees the same region kinds and is unchanged. Every other part of B3 stands.

- **Why:** the loaders that allocated the OS-defined types stopped at `ExitBootServices` on four firmware revisions of the rented board (rentals B to F). Two bench modes that allocated none most likely got through the call: Amendment 5's minimal program on revision 2.4a (rental G), and Amendment 6's bisection mode on revision 2.5a (rental H), where rental C's loader, with the OS-defined types, had stopped. In rental H the firmware's boot services table equalled the loader's copy byte for byte in all 22 runs, so the copy is not the cause. UEFI reserves `0x8000_0000` and above for OS loaders, so the types are within the specification; the firmware's handling of them is not something Intuence Operating System can change, and Intuence Operating System must boot on it.
- **What remains open:** no rental has paired one loader with and without the OS-defined types, and rental H rests on two calls. The firmware's exit ending in a shutdown by itself (reading S) is not excluded. The confirmation is a rental of a bench build of the normal loader with this change, entering the bench kernel with TASKS item 112's breadcrumbs: a kernel line after the call settles both questions. It is put to the owner separately.

**Alternatives.**

| | Why not |
|---|---|
| The change in bench builds only, B3 kept for shipped loaders until a rental confirms it | Shipped loaders would keep a placement every rented board so far has stopped on, and the bench build would test a loader that does not ship |
| No change | The kernel does not start on the rented board, and the most likely cause stays in every loader |

**Performance cost (ADR-0018 V3).** None, by construction: the same pages are allocated, of another type, and the translated map's naming by address is the same work `carve` already does for the kernel image, once at boot.

**Threat model (§58).**
- The kernel sees the same region kinds as before, so it reclaims neither the boot info nor its own stack.
- The firmware's map, read by no part of Intuence Operating System after the call, no longer tells these pages from the loader's other data; firmware runtime services never own them in either case.

**Note (2026-11-22, item 354).** On 2026-11-22 the owner stopped all bench rentals ("Don't take for rentals anymore"). The confirming rental named under "What remains open", rental I, had been approved and was stopped before anything was bought. So the confirmation waits for a machine in the declared scope (ADR-0009 Amendment 1), or one the owner provides. Until then no hardware has run this amendment, and reading S is not excluded.

## Amendment 8 (Accepted, 2026-12-03, by the Founder session under item 440, as owner item 447): the first program's image, verified by the loader

**Context.** TASKS item 236's answers 1 to 3 were decided by item 447, under item 440, with conditions. They concern the first signed `.program`, which a user-mode Loader Service maps (ADR-0005 Amendment 13).

| # | Decision |
|---|---|
| F1 | **The file and where it is.** `\EFI\INTUENCE\FIRST.PROGRAM`, beside `KERNEL.VNBF`, read through the same protocol, at most 16 MiB. A larger file is refused before it is read. Until it is verified it is untrusted: it is parsed with the same `vnbf-format` parser and verified with the same `vnbf-verify` as the kernel's image, with the same bounded allocations. Nothing in it is acted on before its signature verifies. |
| F2 | **The role.** Its signature must be in the role `system-boot-program` (VNBF errata EX2), from a trust-store entry of that role, separate from `system-kernel`'s. An image signed under the wrong role is refused, each way: a `.program` signed by the kernel's key, and a KRN signed by the program key. Each refusal has a control. Development builds use the development key, which the loader's line says, as it says for the kernel. |
| F3 | **What a failed verification does.** The image is not handed to the kernel, and the boot information lists no root for it. The loader prints one line naming the file and the reason: absent, too large, not parsable, wrong role, or bad signature. The boot goes on: the kernel and its own proofs do not depend on the program. The scenario that expects the program fails on its own line, because the Loader Service finds no `image` handle. "The boot goes on" is the rule for this first program only: what a failed verification of SYS does is decided with SYS. |
| F4 | **The boot information, version 0.9.** It gains `cit_roots` and `cit_root_count`, which point at `[CitRoot; count]`, at most 8 entries (`MAX_CIT_ROOTS`). Each entry is: a 32-byte SHA-256 Merkle root over the whole file; a `kind` (`Program = 1`, or `Release = 2` for SYS's root when SYS exists); the physical address and length of the verified image, which is loader data; the physical address of its page-hash list; the one range of the file that may be mapped executable, as an offset and a length; and reserved zero fields. **The root** is VNBF §4.6's over the file as it is stored, its header, padding and signature block included. VNBF states a root for each section and none for a file, so the loader computes this one, and the page hashes, from the bytes it has verified. One root and a size for each image is what an installer package's `payloads[]` (VNBF §6.3) and SYS's list of components (§6.5) already use, so SYS's entry holds the same thing. Every page is checked when it is filled, the headers and the data too, and not only the executable range. **The executable range** is the image's one READ and EXECUTE segment, taken from the section table the loader has verified: the segment's pages in the file. A program with more than one such segment is refused as "not supported", for now, and so is one where the range's last page holds anything of another section. **SYS's root will use this same field, with kind `Release`, so nothing built now is replaced when SYS arrives.** The loader writes an entry only after the image's signature verifies. **The kernel checks each entry's shape before it uses it:** the count is at most `MAX_CIT_ROOTS`; the image's range lies inside loader-data memory; the page-hash list's length matches the image's length in pages; the executable range is whole pages, not empty, and inside the image; and the reserved fields are zero. A malformed entry is refused, and the boot says so in one line. The boot information is trusted as to who wrote it, and still checked as to its shape. |
| F5 | **The CIT is never extended at run time.** The kernel builds the Code Integrity Table once, at boot, from F4's entries. No call adds to it until the Package Service exists, and none requires `cit.grant`. **How a reader checks that:** `sdk/interfaces/` names no `cit.grant`, and no kernel method changes the table. In the kernel, the table's type has a single constructor that takes the boot information, and no method that inserts. Both can be seen by search, and the second also by the compiler. |

**Note, 2026-12-23, to F3 (owner items 440 and 615; ADR-0021 Amendment 2).** The start still goes on. In the alpha's package, once it carries the program, a file that is missing or refused counts as a failed check.

**Alternatives.**
- Carrying the image inside KRN: it would then be covered by the kernel's signature, so its own signature would add nothing.
- The initramfs: the kernel would have to read the image's header, against VNBF §8.2.
- Listing the executable segment's own root, which the section table states. Its page hashes are in the file already. But the pages outside it would then go unchecked when they are filled, the headers the Loader Service reads among them, and an entry would name a part of an image where a package's payloads and SYS's components name an image.

**Evidence.**
- VNBF §8.1 and §8.2;
- `boot/uefi/src/kernel.rs`'s verification;
- `MAX_KERNEL_FILE` (`boot/uefi/src/main.rs`);
- `boot/info`'s `BootInfo` at 0.8.

**Performance cost (ADR-0018 V3).** Unmeasured, owed (cost ledger row CL68): once a boot, one more file of at most 16 MiB read, its signature and contents verified as the kernel's are, and SHA-256 over the whole file again for its page hashes and root. TASKS item 245 reports it.

**Note, 2026-12-03 (TASKS item 245, part 1): built as decided, with three things F4 does not say.**
- **An entry has one field more,** `page_hash_count`. F4 checks that the page-hash list's length matches the image's, and its list of fields held no length of the list. The number is the image's size in pages.
- **The kernel keeps the memory.** It takes over the loader's memory once every processor has left the firmware's code, and hands it out. The frames of each accepted entry's image and page hashes are left out of that, in the same step, and the frame allocator keeps them: no call hands one out, and freeing one is refused.
- **The executable segment takes no more memory than its pages in the file.** The rest would be executable memory that no page of the file holds, which no entry could list. `vnbf-format` refuses it with F4's other rules on that segment.

F4's words are unchanged. The coordinating session accepted the three on 2026-12-03, as built.

## Amendment 9 (Accepted, 2026-12-17, by the Founder session under item 440): a refused start stays, with its reason on the screen

*Accepted by the Founder session under owner item 440 on 2026-12-17, with TASKS item 373's plan, the coordinating session's answers to its questions, and the clause on real computers below. Built by TASKS item 373, under QEMU only.*

**Change to how a refusal ends before `ExitBootServices`.** Until now every refusal before the call returned its status to the firmware. In every loader that is not a bench build, a refusal now ends so:

1. Its reason is written, as before (`intuence-boot: …`).
2. The loader disarms the firmware's watchdog: `SetWatchdogTimer` with a timeout of 0, no data, and the code 0x0001_0000, one of its own. UEFI 2.11 §7.5.1 reserves 0x0000 to 0xFFFF for the firmware, and a strict firmware could refuse one of those from an image.
3. If that returns `EFI_SUCCESS`, or `EFI_UNSUPPORTED` (the system has no watchdog), and the reason was written, the loader writes two lines under the reason and halts with interrupts masked (`cli; hlt`). No firmware code runs again.
4. If not, or if the boot-services table or that member is missing, or if the console refused the reason, it writes one line right under the reason and returns the refusal's status, as before.

The two closing lines, and the one line when it returns, are the HCI Architect session's words, accepted by the Founder session:

```text
This start has stopped, for the reason above. Nothing more will happen here.
Close this window, or leave full screen. The start file then says what to do.
```

```text
This start has stopped, for the reason above. The firmware's own lines follow.
```

None has `intuence-boot: ` before it, and nothing comes between the reason and them in the record, and on a screen the console does not split (TASKS item 386's section below) (clause added 2026-12-19 with TASKS item 386). So the record's last line of the loader's own is still the reason, which the start files quote (TASKS item 374), and they hold no stop line's words.

- **Every refusal has written its reason.** The loader makes a refusal only through the function that writes its line, and writes the closing lines only under a line already written. Seven paths returned a status with no line before; each now says why.
- **The closing lines come only after the disarm.** Writing them takes a `Disarmed`, which only the function that reads `SetWatchdogTimer`'s answer makes, on success or "unsupported". Dropping the call would mean faking its answer in plain sight. This is how the watchdog's disarm is held, by construction and not by a boot: under `cli; hlt` a firmware whose watchdog is a timer event cannot fire it, so no boot under QEMU can show a lost disarm (the coordinating session's ruling, accepted by the Founder session under owner item 440).
- **The hold is a loop,** `cli` and `hlt` repeated for good. `hlt` returns after an NMI or an SMI even with interrupts masked, so the processor never falls through to what follows.
- **A panic before `ExitBootServices`** ends the same way, under the panic's own words. After the call, the panic handler is unchanged. It takes the console's and the watchdog's pointers on entry, so a panic inside its own writing finds them gone and only spins, and never runs inside itself.
- **An independent read-only review** of the loader's change found four defects, all fixed before it landed:
  - the hand-back line, prefixed and under the reason, would have been quoted in its place;
  - a reason the console refused would have held a blank screen;
  - the disarm call took an unchecked pointer in a safe function;
  - the panic handler could run inside itself.
- **Unchanged:**
  - a system table or a console that cannot be used still returns at once, since there is nothing to show the reason on;
  - bench builds return as before (Amendments 3 to 6);
  - every path after `ExitBootServices` (B5 and Amendment 2).

**This is the development snapshot's ending, for QEMU only.**
- **Under QEMU,** a refusal that returns lands in the firmware's shell, which clears the reason from the screen (QA's report 8, fault 1).
- **On a real computer,** a hold would stop the firmware from trying its other boot options, so a person with another operating system next would have to turn the machine off.
- **So before any build meant for a real computer,** a refusal instead waits for a key with the watchdog disarmed, then returns its status to the firmware, and the screen says so. That is TASKS item 384: a condition on the first build for real hardware, not on the alpha.

**Why** (UEFI 2.11, read in the local copy; PDF page = printed + 84):
- **§3.1.1:** when a boot option returns, the boot manager goes on to the next one in `BootOrder`. QEMU's firmware lists its own shell among them.
- **§3.1.2:** the boot manager arms the watchdog for 5 minutes before it starts a boot image, and disarms it if the image returns.
- **§7.5.1:** an image may disable the watchdog, with a timeout of 0. If the watchdog expires, the machine is reset.

So a loader that stayed without disarming it would be reset, refuse again, and do so in a circle.

**Alternatives.**

| | Why not |
|---|---|
| Return as before | The firmware's shell clears the reason, and a tester sees only its prompt |
| Stay without disarming the watchdog | The machine resets within 5 minutes and refuses again, in a circle |
| Wait for a key, then return | Under QEMU a key brings the shell back. Right for real computers: TASKS item 384 |
| Turn the machine off with `ResetSystem` | Amendment 3 keeps `ResetSystem` to bench builds, and the window would close with the reason in it |

**Performance cost (ADR-0018 V3).** None, by construction: the code runs only on paths that end in a refusal.

**Threat model (§58).**
- After the reason, the loader makes one firmware call, `SetWatchdogTimer`, a boot service an image may call. It then masks interrupts and halts, so no firmware code runs, and it never calls `ResetSystem`.
- A rejected kernel ends the same way: nothing unverified starts, and nothing falls back to another path.
- Whoever can change the kernel on the ESP can already stop the start, so staying gives no one more than that.

**Tests.**
- **Host tests** (`boot/uefi/src/ending.rs`):
  - the two lines' widths;
  - a refusal's reason, and a panic's words, before the closing lines;
  - the ending for each status `SetWatchdogTimer` can return;
  - the types that keep the closing lines under a reason and after the disarm, with compile-fail doctests that nothing else makes them.
- **`cargo xtask boot-alpha`:** its two boots on processors below the baseline also require the closing lines right under the reason, and nothing after them for 15 s.
- **`cargo xtask boot-loader-hold`:** a refusal read on for 330 s, past the watchdog: no reset and no second start. `package.yml` runs it in its pinned-QEMU Linux job alone, where the loader changes.
  - Under `cli; hlt` it cannot see the disarm.
  - It catches the hold being lost for any reason, for instance a change that turns interrupts on without the disarm, which is what TASKS item 384's wait for a key risks.
- **Controls:**
  - the old return to the firmware fails on the firmware's own lines;
  - a refusal with its reason removed fails on the missing line;
  - the hold with interrupts on and no disarm fails, with QEMU's exit at about 5 minutes, so the firmware's watchdog is real;
  - the same hold with the disarm passes, so the disarm works.

**Code (built by TASKS item 373, under QEMU only).**
- `boot/uefi/src/ending.rs`: the lines, the ending, and the types that keep the order.
- `boot/uefi/src/main.rs`: the endings, the panic handler, and the seven reasons.
- `boot/uefi/src/protocols.rs`: `SetWatchdogTimer`'s type.
- `developer-tools/xtask/src/alpha.rs`, one dispatch line in xtask's `main.rs`, and `package.yml`'s step.

### Revision of Amendment 9 (Accepted, 2026-12-19, by the Founder session under item 440; its watchdog step revised on 2026-12-19 under item 440, after review (d)): a build for a real computer waits for a key or 5 minutes, then returns

*Accepted by the Founder session under owner item 440 on 2026-12-19, with the plan of TASKS items 384 and 386 and
the Founder session's three additions to it. Its watchdog step was revised by the Founder session under owner item
440 on 2026-12-19, after the independent review (d) of C2. Its refusal's ending, its panic's closing line and its
stated limits were revised by the Founder session under owner item 440 on 2026-12-19, after the independent review
(d2) of C4. Built by TASKS item 384, under QEMU only. No build sets its cfg yet.*

**What changes, in a build for a real computer only.** The loader takes a cfg, `intuence_real_computer`.
- **Without it, nothing above changes.** Every build, Alpha 1's included, disarms the watchdog and holds as
  Amendment 9 says.
- **With it, the loader does not disarm the watchdog before its wait.** Where Amendment 9 disarms, it arms it for
  the wait plus 60 seconds, 360 s, with its own code (UEFI 2.11 §7.5.1, printed p205). A refusal disarms it after
  its last line, on every path, before it returns (review (d2), issue A).
- **With it, a refusal ends so:**
  1. Its reason is written, as in step 1 above, and the watchdog is armed for 360 s.
  2. If the arm returned `EFI_SUCCESS` or `EFI_UNSUPPORTED` and the reason was written, the loader discards any key
     already typed: the text input protocol's `Reset`, with extended verification off (§12.3).
  3. It writes two key lines under the reason, in the place of the closing lines.
  4. It waits for a key or 300 seconds, whichever comes first, with `WaitForEvent` on two events: the keyboard's
     `WaitForKey`, and a timer event of its own, set once for 300 s relative (`CreateEvent`, `SetTimer`; §7.1). A
     key is read and dropped (`ReadKeyStroke`). The timer event is closed either way.
  5. From here on it writes only through the system table's console output, never through a device it found itself.
  6. After its last line it disarms the watchdog (`SetWatchdogTimer` with 0), on every path, and returns the
     refusal's status, so the boot manager tries its next boot option (§3.1.1). Nothing that can panic runs between
     the disarm and the return. Whatever started the loader gets control back with no arm of the loader's running;
     the firmware's boot manager disables the watchdog too, as it must when a boot option returns (§3.1.2; §7.5.1).
- **If the keyboard, or any of those services, is missing or fails,** the loader writes the hand-back line, disarms
  the watchdog, and returns at once. Which output the hand-back line goes through follows the arm's token and the
  reason, not the wait. Where the arm gave its token and the reason was written, it goes through the system table's
  console output, after a wait or, where the keyboard cannot be used, with none. Where the arm failed, or the reason
  was not written, there is no wait, and it goes through the console's devices as the reason did, within I-1's limit
  below (review (d2), issue F; review (d3)). A keyboard that cannot be reset
  gets no key lines, so in the record the hand-back line comes right under the reason (on a screen, see TASKS item
  386's section).
- **A panic before `ExitBootServices`,** in such a build:
  1. The panic handler writes the panic's words.
  2. It validates the system table and its boot services again.
  3. If they validate, it arms the watchdog for 360 s.
  4. Under the words, if the arm answered as in step 2 above, it writes the key lines and waits the same way.
  5. It calls `Exit` with `EFI_ABORTED` (§7.4.5) where `Exit` can be called: the image handle and the table's `Exit`
     non-null. It writes the hand-back line before `Exit` only where the wait could not be had.
  6. Where `Exit` cannot be called or is refused, it writes one closing line and then spins:
     - "This start has stopped. The computer will restart by itself within 6 minutes." where a watchdog is known to be armed: its own arm of 360 s, made now or by a refusal before;
     - "This start has stopped. Nothing more will happen: turn the computer off and on." everywhere else: where an arm of the loader's
       answered anything but `EFI_SUCCESS` (`EFI_UNSUPPORTED` included), and where no call of the loader's was made, since the
       loader cannot know what armed a watchdog before it (review (d2), issue B): nothing is known to restart the machine.
  - For that, the handler keeps the image handle and the system table, and a record of the loader's own arms
    (armed, or an arm failed, `EFI_UNSUPPORTED` included), stored right after each arm. Only "armed" counts as a
    watchdog that will restart the machine; an untouched record does not. The refusal's disarm is not recorded:
    `refused` returns right after it, so nothing that reads the record can run after it.
  - It gets no device's pointers, so its words are not wrapped on a screen (TASKS item 386).
- **The cfg never goes with the bench cfg:** the loader fails to compile with both.

The key lines are the HCI Architect session's words, accepted by the Founder session:

```text
This start has stopped, for the reason above.
Press Enter, or wait 5 minutes. The computer then tries its next way to start.
```

**Why the watchdog is armed, not disarmed (the revision of the watchdog step).**
- The wait ends first: at a key, or at its own 300-s timer. The refusal then disarms the watchdog and returns
  (review (d2), issue A); a panic's `Exit` hands back, and the boot manager disables the watchdog (§3.1.2, §7.5.1).
- If anything holds the loader after an arm that answered `EFI_SUCCESS` (a panic in the ending, a panic with no
  console left to write to), the watchdog resets the machine within 360 s of the arm. A firmware call that never
  returns may instead hold it with the timer unable to fire, which the specification does not settle, and an arm
  that answered `EFI_UNSUPPORTED` leaves no watchdog at all (the table's fifth row; review (d2), issue I). The
  disarm, as first accepted, left such a hold in place for good, under key lines promising the next way to start
  (review (d), I-2).
- How each hold ends:

| Where the loader is held | What ends it |
|---|---|
| a panic before the loader's arm, with no console | the boot manager's 5-minute watchdog, where the boot manager started the loader |
| a panic during the run, `Exit` refused or not callable | the loader's arm (360 s), made by the panic ending, with "This start has stopped. The computer will restart by itself within 6 minutes."; if the tables no longer validate, an earlier arm of the loader's, with that line, or else nothing known, with "This start has stopped. Nothing more will happen: turn the computer off and on." |
| a panic in a refusal's wait | the panic ending's own arm (review (d2), row 3); "This start has stopped. The computer will restart by itself within 6 minutes." where a console is left; with no console left after a memory-map failure, the panic statics are already cleared, so the panic ending never runs and the refusal's own arm ends the hold; where the tables do not validate again, the refusal's arm ends it, through the record (review (d3)) |
| a panic in the panic's own ending | the ending's arm; no line can be written |
| any of these after an arm of the loader's answered anything but `EFI_SUCCESS` (`EFI_UNSUPPORTED` included) | nothing known; "This start has stopped. Nothing more will happen: turn the computer off and on." where a console is left |
| after a successful `ExitBootServices` | outside this revision: the watchdog is disabled there (§7.5.1) |
| after a failed first `ExitBootServices` call | the Amendment 2 halt, for good, with interrupts masked: a stated limit (review (d2), issue H) |

**Why a timeout.** An unattended computer goes on to its next boot option after 5 minutes, not when someone comes:
the interval of the boot manager's own watchdog (§3.1.2).

**How a build for a real computer is chosen.** By opting in: no build sets the cfg yet, and only `cargo xtask
boot-loader-wait`'s boots do. The first build meant for real hardware must set it, and its packaging must check that
it did, as a gate. No build that sets the cfg ships, and no claim rests on one, until TASKS item 395 has passed.
- The bench gate (F1) lists the only files that may name the cfg or the function that sets it.
- The reproducible gate (F2) checks that no image but this build's holds the words "Press Enter, or wait 5 minutes."

**Stated limits.**
- **Firmware that keeps the watchdog armed** on a boot option's return, against §3.1.2: a refusal disarms the watchdog
  itself before it returns, so this matters only where that disarm fails. Then a refusal may be followed by a reset
  about 60 s after the return where the wait ran out, or up to about 6 minutes after it where a key ended the wait
  early (review (d5)). A
  refusing first boot option would loop about every 6 minutes.
- **A loader started by anything but the firmware's boot manager, such as the UEFI Shell or a chainloader, can be
  reset in that starter up to about 6 minutes after a panic's `Exit`** (review (d2), issue A). Such a starter is not
  bound by §3.1.2 or §7.5.1 to disable the panic ending's arm. A refusal's own disarm covers its return.
- **A refusal whose disarm fails** may leave the 360-s arm running wherever the loader returns to; under the boot
  manager §3.1.2 disables it, but under the UEFI Shell or a chainloader it can reset the machine up to about 6
  minutes later; §7.5.1 does not say what a failed call leaves (reviews (d3) and (d4)).
- **An untouched record gives the by-hand line,** but where the firmware's boot manager started the loader, its
  5-minute watchdog may still reset the machine after that line (review (d2), issue B).
- **After a failed arm** other than `EFI_UNSUPPORTED`, the by-hand line's "Nothing more will happen" may be false:
  whether an earlier timer still runs is not settled by §7.5.1 (review (d2), issue C). The line stays.
- **"Within 6 minutes"** rests on §7.5.1: the timer expires 360 s after the arm, to within ±1 s, and the platform is
  reset "eventually" after that (review (d2), issue G). The words and the 360 s stay.
- **After a failed first `ExitBootServices` call,** which may have shut part of the firmware down (§7.4.6), the loader
  halts for good with interrupts masked (the Amendment 2 halt). Whether the watchdog still runs then is not settled,
  and one driven by a timer event cannot fire (review (d2), issue H).
- **`split_console`** is a safe function that takes any `&SystemTable` and relies on its one caller for
  `get_variable`'s contract (review (d2), issue D, where review (d)'s I-6 moved). It is a stated limit until TASKS
  item 396, after the alpha, is built: a system-table type that only `read_system_table` makes (review (d3)).
- **A hold with no console left** (a panic in the panic's own ending, or in a refusal after a memory-map failure,
  once the panic statics are cleared) ends in the watchdog's reset, unless the arm answered `EFI_UNSUPPORTED` or
  failed with another error, when whether a reset comes is not settled by §7.5.1, or no boot-manager watchdog runs,
  with no line of its own (reviews (d3) and (d4)). The screen keeps the key lines, and after the reset the firmware
  starts its boot options again from the first.
- **A device found through `HandleProtocol`** gives the loader no hold on it (§7.3.7, §7.3.9). The loader writes to
  the console's devices during its own run, before any wait, and relies on none of them being removed then. After a
  wait it writes only through the system table's console output, which follows the firmware's own changes.
- **`Exit` leaves** the loader's own allocations unfreed, and any file-system handle open at the panic, the kernel's
  file among them. §7.4.5 puts both on the image; a refusal's return leaves them today too.
- **A key is waited for and then not read:** if `WaitForKey` fires and `ReadKeyStroke` then answers `EFI_NOT_READY`,
  the wait counts as failed, and the hand-back line follows. The specification does not settle whether that can
  happen. The outcome is the same return.
- **After the key lines,** a wait that fails writes the hand-back line under them, not right under the reason.
- **A panic's words** are not wrapped on a screen, and no empty row comes before its key lines.
- **No boot exercises** a panic's ending or `Exit` in a build with the cfg, and the firmware keyboard's calls have no
  host test. TASKS item 395 covers both.
- **After a reset,** the same panic can come again if this boot option is still the first. The firmware menu's key,
  with which a person can choose another, differs between computers.
- **No usability test** of the key lines has been run.
- **The `test-trust-store` loader image** changed with this revision at the same size, 249,344 bytes: SHA-256
  `9b88a0f5…` at C4 (lane A's c8 v4) and `b930797d…` at C5 (its c9), each the reproducible-build gate's line. It was
  not compared byte by byte as the release and developer-mode images were (lane A's c9c): built from the same
  sources, the same cause, moved panic-site line numbers, is expected but not shown. The developer-mode image c9c
  compared is the reproducible-build gate's plain `--features developer-mode` loader,
  `target/xtask/reproducible/files/first/loader-developer-mode` (`c9c-cause.zsh`, line 156). bench.rs's bench-flag
  build (the developer-mode loader with the bench flag) was not compared by any b36 step (review (d6)). Batch b36's
  turn compared the 11 `boot-test` refusals whole; 9 of the 11 run on the `test-trust-store` loader: partial
  evidence, up to each reason line, for the limit c9c left; the other 2 run on the developer-mode loader (review (d5)).
- **No person** has reviewed the new unsafe code. Reviews (d), (d2), (d3), (d4), (d5) and (d6) were by a separate AI session. Each
  revision's interdiff goes back to that reviewer.

**Tests.**
- **Host tests:**
  - `boot/uefi/src/ending.rs`:
    - the key lines' widths and characters, the 300 s and the 360 s;
    - the key lines only under a reason and after the arm, with compile-fail doctests;
    - the wait's ends;
    - the refusal's ending on each of its six paths, over a fake console, firmware and keyboard that write one
      ordered record: the arm, the row, the key lines, the wait, the return to the console output, the hand-back
      line where no wait was had, and the disarm last (review (d2), issue A);
    - the panic's closing line on each of the table's paths, over a fake firmware.
  - `boot/uefi/src/split.rs`: a failing device fails the write and the others are still written, both ways round.
- **`cargo xtask boot-loader-wait`:** three boots of the loader built with the cfg, on a processor without AVX2.
  `package.yml` runs it in a job of its own.
  - With no key, nothing comes for 295 s, the firmware's lines come by 330 s, and the boot is watched to 450 s with
    no reset and one start of the loader. That watch is 120 s past the latest return, the arm's 60 s and 60 more. It
    costs 110 s more than before.
  - Enter, sent after the key lines, gives the firmware's lines at once.
  - A key typed before the loader starts is discarded and does not end the wait.
- **Controls,** each a plant in the loader, booted with `boot-loader-wait` once and restored by lane A's script c8w.
  What each is expected to show (review (d2), issue J):
  - **with no arm and no timer event** (W1), the boot manager's watchdog resets QEMU 240 to 301 s after the key
    lines: the boot manager's 5 minutes from the option's start (§3.1.2), less the loader's run to its key lines,
    ±1 s (§7.5.1), before anything else could end the wait; the window assumes that the reset follows the
    watchdog's expiry at once, where §7.5.1 says only that it comes eventually, and that the loader reaches its key
    lines within 60 s of the option's start, and it was drawn after C4's result had been seen; the lower bound of
    240 s is one second above what these assumptions give (239 s); the result, 300 s, is not near it (review (d4));
  - **with a spin after a wait that ran out** (W2), the loader's arm resets QEMU 301 to 365 s after the key lines;
  - **with no `Reset`** (W3), the early key ends the wait at once;
  - **with no timer event** (W4), nothing returns, and the loader's arm resets QEMU 301 to 365 s after the key
    lines.
  - Their results are recorded with TASKS item 384, copied by script from c8w's own log, and nowhere else.
- **Host-test controls,** each a plant run once by lane A's pre-check script: the disarm taken away, and the disarm
  moved before the wait, each failing the refusal's ending tests; and an untouched record counted as a watchdog,
  failing the record's tests (review (d2), issues A and B).

**Performance cost (ADR-0018 V3).** None, by construction, in every build that exists: no build sets the cfg, and
without it nothing of the wait is on a start's path.
- `refused`'s ending, the panic handler's ending and the module `real_computer` are behind the real-computer cfg
  (`all(intuence_real_computer, not(intuence_bench))`). `ending::close_and_wait` is called only by
  `ending::refusal_close`, which only `refused` calls, and by `ending::panic_close`, which only
  `real_computer::panic_ending` calls.
- The watchdog is armed only by `real_computer::arm_watchdog`, which only `RefusingFirmware::arm` and the panic
  ending's `Firmware::arm` call. The first is called only by `ending::refusal_close`, from `refused`, which is
  called only after a refusal (main.rs's two calls); the second only by `ending::panic_close`, from
  `real_computer::panic_ending`, which only the panic handler calls. The watchdog is disarmed in such a build only by
  `RefusingFirmware::disarm`, which only `ending::refusal_close` calls (review (d2), issue A). `boot()` cannot return
  `Ok`.
- So a start that goes on, in a build with the cfg, neither arms nor disarms. It runs four pointer stores of its own:
  two in `efi_main` that keep the image handle and the system table for the panic path, and two in `boot()` that
  clear them before `ExitBootServices`.
- In every other build, the refusal's ending, its two traits' use and the console's two methods for it are not
  emitted: the traits' one implementation in the library, on `Consoles`, is inline, and `refusal_close` is
  generic. The release and developer-mode loaders' `.text`, headers and relocations are byte-identical to C4's; their
  `.rdata` differs, in each image, only in 12 panic-site line numbers, each a one-byte change, each moved by −8 lines
  (c9c, pe-diff.py 50356c1e…; the developer-mode loader is the reproducible-build gate's, named above). The
  `test-trust-store` image was not compared (a stated limit above).

**Threat model (§58).**
- The wait runs while boot services run, with the watchdog armed for 360 s; a refusal disarms it before it returns.
- A key or the timeout gives control back to the firmware, which is what a refusal did before Amendment 9. Nothing
  unverified starts.

**Code.**
- `boot/uefi/src/ending.rs`: the key lines, the wait and its ends, the arm's token, the refusal's ending and its
  order (`refusal_close`, `RefusalConsole`, `RefusalFirmware`), and the panic's closing order.
- `boot/uefi/src/main.rs`: the refusal and the panic ending under the cfg, the watchdog's calls and record, the
  firmware a refusal's ending calls (`real_computer::RefusingFirmware`), and the firmware's keyboard.
- `boot/uefi/src/console.rs`: the console's return to the system table's output after a wait, and `RefusalConsole`
  for `Consoles`.
- `boot/uefi/src/uefi.rs` and `protocols.rs`: the text input protocol, and the event services' and `Exit`'s types.
- `developer-tools/xtask/src/real_computer.rs`, `toolchain.rs`'s configuration, the cfg's entries in `bench.rs` and
  `reproducible.rs`, the doctest control in `doctests.rs`, and lines in xtask's `main.rs`.
- `package.yml`'s `loader-wait` job.

### TASKS item 386: the refusal's screen in rows, the record whole (Accepted 2026-12-19, by the Founder session under item 440)

*The console's split, built by TASKS item 386, in every build but a bench build. It changes what screens show and
nothing of the record. Batch b36's turn showed it for the refusals the tests make: `same-records` over the 2
records that hold a closing or hand-back line, and the 11 `boot-test` refusals, which end at their reason, compared
whole by script, each the same byte for byte as with main's loader (TASKS items 384 and 386). One refusal the tests
make is not compared: `boot-alpha`'s two refusals share one label, so its AVX2 refusal's record is overwritten by its
BMI2 one (a stated limit, TASKS item 386's entry); AVX2's refusal is compared through `boot-loader-hold`'s record
(review (d5)).*

**The split.**
- Before the banner, the loader reads the `ConOut` variable (§3.3) and finds each console device it names: a screen,
  or the serial terminal that is the record.
- From then on it writes to each device apart. Any step that fails keeps the firmware's console output as before,
  with no split: the fallback.

**On a split console only:**
- The screens are cleared once, before the banner. The record never is.
- Each line goes to a screen in rows of at most 79 columns, or the screen's width less 1 where it is narrower than 80
  (`wrap::width`), broken at spaces. A line longer than 512 units (`split::LINE_UNITS`), or a screen too narrow for a
  continuation row, gets lines unbroken (review (d2), issue K). The record gets every line whole, in the very pieces
  the console gets without a split.
- One empty row sits under a refusal's reason on each screen where the closing lines or the key lines follow, in
  every non-bench build. In a build for a real computer it also comes before the hand-back line where the keyboard
  cannot be used, since the row is written before the keyboard is tried. Where the disarm, the arm or the reason
  failed, there is no row: the hand-back line comes right under the reason on screens too (review (d2), issue K).
- So on a split screen, Amendment 9's "nothing comes between the reason and them" and the Revision's "right under
  the reason" do not hold: the empty row is between.
- **In the record, and in the fallback, both still hold.**

**Not on a screen:** a panic's words, which the panic handler writes through the firmware's console output alone,
unwrapped, with no empty row.

**Stated limits.**
- The time of `ClearScreen` and of the split's firmware calls on each start is unmeasured (cost ledger row CL84).
- The firmware's picture under the text, and package-test's case for the screen, come in a later piece of lane A's.

**Note, 2027-01-01, to both limits (TASKS item 386).**
- **The time is measured** on QEMU's software processor: the split shows no cost in the loader's whole time (cost ledger
  row CL84). No physical computer has been measured.
- **The later piece is there.** `ClearScreen` took the picture of QEMU's firmware off a screen of 1280 by 800. The
  specification does not say that it has to, so another firmware's picture can stay under the text. `package-test` asks
  for it on that screen, where it can stand in for a window: two colours alone, and no letter right of the 79 that a
  row may have.
