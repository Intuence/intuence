# ADR-0021: The graphics path to the first pixels

| | |
|---|---|
| Status | **Accepted** on 2026-12-02 by the Founder session under item 440, as owner item 446: its six parts in substance with conditions on parts 1, 5 and 6, then this text, which states them, as it stood at commit `7f46334d` |
| Decides | Who holds the display; how a program in ring 3 reaches it; the pixel formats; whether the first program that draws is the compositor's first form; and where the renderer's code lives |
| Leaves | The compositor's design, its clients' interface (ADR-0011 T3) and its threat model (exit test M8-3), to M8; GPU acceleration, to M11; HDR and colour management (§52, "where supported") |
| Requires | CLAUDE.md §1 ("Deny by default"; no client reads memory another left behind), §7, §18, §48, §50 to §52, §58; ADR-0005 C7 and its Amendment 12 (the device object); ADR-0011 N1 and T3; ADR-0013; ADR-0018 V3 |
| Performance cost | Measured: an uncached framebuffer write, 105 to 245 ns a pixel under KVM on an AMD EPYC 7763 (`console.rs`); see "Cost" and ledger row CL65; write-combining since Amendment 1 (CL65), whose figures are owed to the CI run at batch 19's head |
| Code | None changed. Its build tasks: TASKS item 237 (U1, the renderer moved); U2 and U3 numbered after acceptance |
| Evidence | `docs/engineering/PATH_TO_FIRST_PROGRAM_AND_PIXELS_2026-12-01.md`, part (b); `framekernel/src/raster.rs`; `framekernel/src/console.rs`; `framekernel/paging/src/layout.rs`'s `framebuffer_mapping`; `framekernel/src/memory_object.rs` |

## Context

`main` has a 2D software rasterizer in the kernel (`raster.rs`: pure, no imports, no `unsafe`, host-tested, `0xAARRGGBB` with straight alpha over any surface addressed by a stride), whose scene a boot proof checks by CRC. The kernel's console draws on the firmware's framebuffer, mapped uncached, and can withdraw from it. A memory object (ADR-0005 C7) is frames from the allocator; nothing in ring 3 can reach device memory. There is no `ui/`, no compositor and no display capability. The critical path asks for the first pixels drawn in ring 3 by the UI's renderer under QEMU.

## Decisions

### G1. The kernel holds the display and lends it to one process at a time

The kernel keeps the framebuffer, as its console does. A process that holds a **display handle** (G2) maps the framebuffer as a **device object** (ADR-0005 Amendment 12). While a process holds the display, the console does not draw on the screen; serial goes on.

- **(a) Cleared before it is lent.** The kernel clears every byte the object covers before the handle is given, so a holder never reads the console's lines or a previous holder's frame (§1: no client reads memory another left behind). The device object is never zeroed when it is made, since it is the display's own memory; it is cleared at each hand-over.
- **(b) Taken back without the holder's help.** A panic draws on the screen whoever holds it, as the console draws today. The kernel can end a holder's mapping at any time (`UserSpace::unmap`, with its shootdown), and does so when the holder exits, closes its handle, or is ended; a hung holder therefore does not keep the screen. On the way back, the console clears the screen, takes it and says so on both outputs.
- **(c) One holder, by the kernel.** The mapping is read-write and never executable. The display handle carries `map` and no other right: it can be neither duplicated nor sent. The kernel lends the display to one process at a time, and only the handle of the present loan can map it. A handle to a loan that has ended stays until it is closed, and maps nothing. "One holder at a time" is a kernel invariant. (Corrected on 2026-12-03 by owner item 465: the text said that the kernel refuses a second display handle while one exists. One that is dead can.)
- **(d) Exactly the framebuffer reported.** The object covers the framebuffer the firmware reported and the loader checked, as `framebuffer_mapping` covers it: the visible bytes (stride times height times four) rounded out to whole pages at both ends. The bytes of those pages outside the visible bytes are lent only if they lie inside the framebuffer memory the firmware reported; then they are the display's own memory, cleared by (a), and the holder may see them. If the boot information cannot show that, the kernel refuses to lend a framebuffer whose base is not page-aligned or whose visible bytes are not a whole number of pages ("not supported"). U2 states which of the two the boot information allows.
- **(e) Cost.** See "Cost". (Amendment 1: the framebuffer is mapped write-combining, by PAT entry 1.)

### G2. A program reaches the display only through `system.core`, with a capability granted at its start

A call through `system.core` (ADR-0011 N1) maps the device object behind the display handle; there is no private door (§48). The handle is given at a program's start, only to a program whose manifest declares the display capability, by a launcher that holds it (deny by default; the rule §48 sets for starting programs is the precedent). Until the compositor exists, the only granter is the boot proof (G4). A process without the capability is refused.

### G3. Two pixel formats, from the firmware's report

The device object reports width, height, stride and format. Two 32-bit layouts are supported: blue-green-red-reserved, which is the renderer's `0xXXRRGGBB` as it stands, and red-green-blue-reserved, which the writer swizzles. A bitmask format, or a display that offers only block transfers, is "not supported". The display ignores the alpha byte.

### G4. The first program that draws is a proof before the compositor, not its first form

*2026-12-23: by Amendment 2, one more place lends the display until the compositor exists, to one signed program after the checks. The same holds for G2.*

The first-pixels program is a carried boot-proof program: the boot proof alone grants it the display; it draws one frame and ends, and the display returns (G1 (b)). The compositor's threat model therefore still comes before the compositor's design (exit test M8-3). The display capability is itself a privileged interface (§58), so this ADR states its threats now (see "Threats").

### G5. The renderer starts from `raster.rs`, moved to `ui/rendering/`, with no second copy

`raster.rs` moves into a crate at `ui/rendering/` (`intuence-rendering`): `no_std`, no `alloc`, no `unsafe`, no dependencies. The kernel's rasterizer proof and the first-pixels program both depend on it, and the kernel keeps no copy (§7). It is a plain library with no SDK interface: the kernel's image may depend on it as on any of its library crates, under the image and dependency gates, which gain it as a permitted dependency; nothing under `ui/` depends on the kernel or on the SDK's private crates. The UI's renderer grows in this crate (§50); text waits for §51's engine.

### G6. What is the owner's

This ADR and ADR-0005 Amendment 12 are the owner's: they set a capability and an object kind (ABI). U2 and U3 are numbered only after acceptance; U1 is TASKS item 237, which lands after this text is accepted.

## Alternatives

| Alternative | For | Against |
|---|---|---|
| A kernel "present" call that copies a program's surface to the screen | No device memory in ring 3 | A compositing path in the kernel that the compositor later replaces: two paths for one job, and a copy per frame |
| The first program as the compositor's first form | One step fewer later | The compositor's threat model (M8-3) would have to come first, before any pixel |
| A new renderer written for the UI | Free of the kernel's choices | A second copy of the same algorithms (§7) |

## Cost

Measured (ADR-0018 V3): an uncached framebuffer write cost 105 to 245 ns a pixel under KVM on an AMD EPYC 7763 (`console.rs`'s figures; one console line of about 40,960 pixels took 4.3 to 4.6 ms). (Amendment 1 maps the framebuffer write-combining; its figures replace these, and the sentence on write-combining below is done.) At that rate a full 1280-by-800 frame (1,024,000 pixels) takes about 0.11 to 0.25 s: enough for the first pixels, not for interaction. Write-combining is the later change, made only with a measurement on the same processor. The clear at each hand-over (G1 (a)) costs one such frame. Nothing here touches the switch or system-call paths.

## Threats

The holder of the display sees and draws the whole screen: it could capture what others show, or draw over a trusted prompt. Therefore: one holder at a time, by the kernel (G1 (c)); the screen cleared before each hand-over (G1 (a)); taken back without the holder's help (G1 (b)); no grant beyond the boot proof until the compositor's threat model names the holder; the trusted path and the secure attention key stay the compositor's (§52).

## Tests and controls (built in U1 to U3)

- **U1 (TASKS 237):** `raster.rs`'s host tests move with it; a known frame checked by CRC on the host.
- **U2:** a holder maps the display and writes a pixel; the mapping is not executable; while the display is lent, another process is refused it; a handle to a loan that has ended maps nothing (corrected on 2026-12-03, owner item 465); the handle cannot be duplicated or sent; a process without the capability is refused; the screen is clear when lent; the kernel takes it back when the holder ends, and a panic draws on it.
- **U3:** a carried program draws one frame through U1 into U2's mapping; the boot proof reads it back from the screen and compares it with U1's frame.
- **Controls:** the capability check removed (U2's refusal fails); the clear removed (U2's clear check fails); the take-back removed (the console's line after the proof fails); the renderer altered (U3's comparison fails).

## Migration consequences

The kernel's rasterizer proof depends on the new crate. The image and dependency gates gain one permitted library. The start record will carry the display capability as one of the limits a creator sets, with ADR-0005's other limits (ABI, the owner's).

## Amendment 1 (Accepted, 2026-12-06, owner item 476, terms in item 479, which the Founder session answered under item 440; built by TASKS item 274): the framebuffer mapped write-combining

**Performance cost** (ADR-0018 V3): Unmeasured, owed: the CI run at batch 19's head gives the write-combining figures, `virt`, GitHub's runner, each with its processor, and a later records change enters them, citing that run (item 479; ledger rows CL65, CL14 and CL8). The uncached figures it replaces were measured: 105 to 245 ns a pixel under KVM on an AMD EPYC 7763. The new costs are each in the ledger: one PAT write with its flushes on each processor at its start; an SFENCE per console section (CL14), per clear (CL65) and per shootdown answered (CL8); and, at each take-back of the display, one request to every online processor, which drops its non-global translations and fences (CL65). The switch, tick, wake-up and system-call paths are the same instruction for instruction: the scheduler's switch and the functions it calls, the system-call entry and `syscall::run`, and the user copy with its page checks (TASKS item 274's comparison of the kernels at `50aa44c5` and `3efd6db3`, with addresses masked).

**What changes.** The firmware's framebuffer is mapped write-combining (WC) in place of uncached (UC): the kernel's console mapping, and the display holder's mapping of the device object (G1, G1 (e)). The loader's own mapping, which the kernel starts on, stays UC. Only the memory type changes. The mapping's rights do not: read-write for the holder alone, never executable, and nothing beyond the loan. ADR-0021 is the one place the WC type is decided.

**The PAT rule, for every processor (the contract's W2).**
- PAT entry 1 is WC (01h) on every processor. Entries 0 and 3 keep write-back and uncached, the types the kernel's other mappings select. `paging::Cache` selects only entries 0, 1 and 3.
- The other five entries stay as the firmware left them, which at power-on are the architectural values. The kernel selects none of them, and it changes no entry it does not use, as it already did not for entries 0 and 3: a firmware that changed those makes `check_pat` fail rather than the kernel reprogram them. Every processor takes the boot processor's whole value. The owner accepted the upper half kept so, for this reason (item 479).
- The boot processor writes the PAT before it loads the kernel's tables. Each other processor writes the same value, the boot processor's, in its trampoline, before it turns paging on: the boot processor puts it in one 64-bit word of each start-up slot's data page (ADR-0008 C7's as-built note). So no processor translates an address under another PAT, and every processor's PAT is identical before it uses the kernel's half of any tables, the start-up tables' included (AMD APM Vol. 2 r3.46, §7.8.6). The slots' number, places and pages do not change, and neither does ADR-0004 H1. The word crosses the contract's stop line on the slots' layout: it is one field more in each slot's data page. It is the review's own smallest fix for its finding R274-1, the one that keeps APM §7.8.6's rule as written, and the owner accepted it on its merits (item 479).
- After its write, the boot processor drops every TLB entry, global ones and every PCID's included, and the paging-structure caches, by a change of CR4.PGE (or a CR3 reload where there are no global pages). Then it writes back and drops every cache line (WBINVD). This follows an example sequence that Intel SDM 325384-093 Vol. 3A §14.12.4 gives, and the cache flush of APM §7.8.7, Table 7-12, note b, after the TLB flush, for entry 1's change from write-through, a cacheable type, to WC. §14.12.4 makes the cache flush unnecessary on a processor that snoops its own caches; the kernel flushes in any case. Only note b's flush is taken from Table 7-12: note a's unmapping first is not followed, since the PAT changes in place, on the boot processor before any mapping selects entry 1 and on an AP before paging is on.
- **An AP's write must come before it turns paging on,** for the first time since its INIT. Then it needs no TLB flush, for a reason on each vendor:
  - **Intel:** the INIT invalidated its TLBs (SDM Vol. 3A, "Initialization Overview").
  - **AMD:** an INIT leaves the TLBs as they were, and clears CR4 (APM r3.46 §14.1.3, Table 14-1). On its way into paging the AP's trampoline executes three instructions that invalidate TLB entries (APM r3.46 §5.5.2 and §5.5.3, "Implicit Invalidations", read on 2026-12-06): its CR4 write sets CR4.PAE, a change, which invalidates the whole TLB, global entries included; its CR3 load invalidates the entries that are not global; and its CR0 write sets CR0.PG, which again invalidates the whole TLB, global entries included. The first two come before the PAT write and the third after it. Paging is off until the third, so no entry made under the firmware's PAT is used, and none survives it.

  It runs WBINVD after the write, as note b asks. An AP whose PAT, after the write, is not the boot processor's value is refused before it comes online, and the boot processor names it (a platform that dropped the write: review finding R274-R2-6; the bullet on `check_pat` below). This corrects a citation of the accepted text, which gave Intel's reason for both vendors (review finding R274-R2-1).
- An INIT neither resets nor sets the PAT (SDM §14.12.4; APM §14.1.3, Table 14-1): an AP keeps whatever its firmware, or an earlier run, left there. So every start of a processor writes it.
- `cpu::check_pat` requires entries 0, 1 and 3 so, and the value the boot processor wrote, on every processor. The PCIe proof fails if any processor's PAT is not so, and so does the display proof. An AP whose PAT is not so after its trampoline's write is refused before it comes online, and the boot processor names it with the PAT it read and the kernel's. The PCIe proof counts such refusals as it counts a processor online without the kernel's PAT, and fails, with its consequence unchanged: so the failed proof names the PAT, and the boot never passes as a smaller machine. Only this refusal is counted there; the other refusals of an AP are as they were (ADR-0013; owner item 479; review finding R274-R2-6).
- A later user of WC, such as a GPU aperture, cites this rule. It does not make that user a graphics question.

**The fence rule, G1's WC rule (W1, W3 and W4).** A WC write can wait in its processor's write-combining buffers, which are not caches and are not snooped (SDM §14.3.1). They are emptied by an SFENCE, and by other events, an interrupt and a serializing or locked instruction among them (APM §7.5.2). On each path below the kernel relies on an SFENCE, and on none of those other events, though some of the paths pass them too:
- Each of the kernel's writes of the framebuffer goes through a drawing (`intuence-frame`'s `display::Drawing`), which borrows what its writer holds and executes SFENCE when it is dropped. The writer never owns it: the framebuffer's owner makes it, lends it to the writer's closure by `&mut`, and drops it when the closure returns. So no code can forget a drawing, put it in a `ManuallyDrop`, leak it, or hand it to a generic function that does: it has none to give (the Founder session's third condition, 2026-12-06). So every write is fenced before the writer lets go of what it holds: before it releases the console's lock (a section's drawing borrows from the lock's own state), before the display is handed over (the clear's drawing borrows the lender's pin), and at the end of each draw without the lock. No `break`, `?`, early return or branch can skip the fence: each ends the closure. One drawing spans one of the console's sections, so a section has one SFENCE, never one a pixel (CL14). The framebuffer's memory has one owner, `intuence-frame`'s `display.rs`, and neither of its types, the console's and the lender's, can write but through a drawing (review findings R274-R2-3 and R274-R2-4).
- **A halt or a panic** runs no drop: the kernel aborts on a panic. So each path that halts after a report executes SFENCE before the halt: the panic handler, a last report that fails or that another processor's comes before, an exception's report (the framework halts after it), and the stop's halts below.
- **G1 (a):** the clear before a hand-over is fenced once, after the whole clear and before the handle is given, on the processor that cleared: the lender is pinned to its processor from the clear's first word to the fence. So the next holder never reads what was there before.
- **G1 (b):** at a take-back, once the holder's mapping is out of its space and every processor in that space has answered, the kernel asks every online processor, whatever space it has loaded, to answer one more request. Each executes SFENCE before it answers, and so does the one that asks. So the former holder's last writes reach the screen before the console draws, from a processor still in its space or from one that left it during the loan, and a former holder cannot draw over the kernel's next line. A processor that does not answer keeps the screen from everyone, as one that does not answer the unmap's shootdown already did (owner item 450). The SFENCE is in every shootdown's answer, not only the take-back's, since that is simpler: its cost is in CL8. Nothing else in the shootdown's handler changes.
- **A stop:** a processor that the last report stops executes SFENCE before it says it stopped and halts: in the NMI's handler, at the end of a section, or as it comes online.
- `cargo xtask fence-gate`, a part of `cargo xtask check`, holds the code to that. The names that reach the framebuffer's memory appear only in its owner's file, the file that makes its regions, and the three that draw. None is renamed, put behind an alias, carried by a macro, or held in a static but the console's and the alpha's, each private. Nothing is pulled in from outside `framekernel/` but a listed few. The drawing's drop is the fence and nothing else. Only the owner's `lend` owns a drawing: none is held by value anywhere else in the owner, its constructor is private, and no function returns one. The writers name no `mem::forget`, `ManuallyDrop`, `MaybeUninit`, `leak` or `into_raw`. No function makes a drawing and halts, and each halt after a report fences first (ADR-0013, the controls of TASKS item 274).
- What the holder does with its own writes is the holder's. The kernel's boot proofs read the screen back only after the holder's SFENCE, or after the take-back's.

**The MTRRs, reported, not relied on (W5).** The effective type is the MTRRs' type combined with the PAT's (SDM §14.5.2.2, Table 14-7; APM §7.8.5, Table 7-11). With the PAT's WC it is WC whatever the MTRRs say, on both vendors. At boot the kernel reads the MTRRs that cover the framebuffer, works out the firmware's type with the overlap rules (SDM §14.11.4.1; APM §7.7), and prints it and the effective type (`memtype.rs`, host-tested against every row of both tables). Under a hypervisor the MTRRs are the hypervisor's, so nothing is claimed for hardware from that line. A framebuffer of more than one MTRR type is reported as mixed, and no effective type is claimed for it. The kernel maps the framebuffer with 2 MiB pages where it can, and SDM §14.11.9 leaves a large page over more than one MTRR type undefined. That was so before this amendment. It stays an open question for hardware, where the line would say "mixed": the kernel's response to it is not decided here, and TASKS item 279 tracks it.

**What never becomes WC.** No other device object, and no MMIO range (ADR-0005 Amendment 12's note of 2026-12-06). A device object's mapping takes its memory type from its kind (`userspace::DeviceKind`), and only the display's kind is WC. Write merging and speculative reads are unsafe on registers.

**G1 (e) and "Cost", as amended.** Measured (ADR-0018 V3), `virt`, GitHub's runner: owed. The CI run at batch 19's head gives them, each with its processor, and a later records change enters them, citing that run (item 479). QEMU's software processor does not model WC, so its figures are not used for it. These replace the uncached figures, 105 to 245 ns a pixel under KVM on an AMD EPYC 7763. Not claimed: any figure on hardware, a Zen 5 or a second Intel model unless CI drew one, and a p99, since a job has too few boots. The boot processor's PAT write is printed in the display proof's line, in TSC ticks; under QEMU's software processor on the development Mac (`emu`) it is a trend that claims nothing. An AP's write, in its trampoline, is not timed.

**Evidence.** TASKS item 274's entry; `framekernel/frame/src/cpu.rs` (`program_boot_pat`, `check_pat`, `write_pat`, `store_fence`, `read_mtrrs`); `framekernel/frame/src/smp.rs` (the trampoline's PAT write); `framekernel/frame/src/memtype.rs`; `framekernel/paging/src/lib.rs` (`Cache::WriteCombining`, `pat_entry`); `framekernel/frame/src/tlb.rs` (`invalidate`, `fence_everywhere`); `framekernel/frame/src/userspace.rs` (`take_display`, `DeviceKind`); `framekernel/frame/src/stop.rs`; `framekernel/frame/src/display.rs` (`Drawing`, `FramebufferMemory`); `developer-tools/xtask/src/fences.rs`; the review, `docs/engineering/REVIEW_T274_2026-12-06.md`; the R&D Lead's report, `docs/research/2026-12-05-rnd-wc-framebuffer.md`, where it is on `main`.

**Migration.** None for programs: the holder's mapping keeps its rights. A holder whose writes must be on the screen at a given moment fences them itself. The kernel's take-back fences them in any case.

Note, 2026-12-06 (TASKS item 274, review finding R274-R3-5; owner item 480). The kernel claims the framebuffer's pages when it installs its address space, so `map_mmio` refuses any range over them with `Claimed`. A second mapping, uncached as every MMIO mapping is, would give write-combining pages two memory types. Intel does not support that, and says the result can be undefined (SDM 325384-093, Vol. 3A §14.12.4). AMD's manual forbids only mixing cacheable and uncacheable types on one page, and counts both WC and UC as uncacheable (APM 24593 r3.46, Vol. 2 §7.8.7). On both, writes through that mapping would be made outside any drawing, so no fence would bound them. A display driver that maps a range over those pages, the whole BAR that holds the framebuffer included, needs this rule changed first: the kernel would hand its claim over with the display, under a decision of its own.

## Amendment 2 (Accepted, 2026-12-23, by the Founder session under owner items 440 and 615; built by TASKS item 444): the screen and the keyboard for one signed program after the checks

*(2027-01-01, TASKS item 444: P1 to P7 are built, and starts of the package's kernel, or of the same kernel with its record open, show each of them. The second comparison's refusals and the keys between the loans ran with the open one alone. For most of these starts the kernel, the program or the medium was changed for that one start, and no test repeats those. For a Loader Service that keeps its handle to the program (P3) a stand-in counts. The kernel's entry on that item says what was shown, and what wasn't. For the lines of this amendment's table of tests it names the run, or the stand-in.)*

**Performance cost** (ADR-0018 V3): Unmeasured, owed (cost ledger row CL85), once a start, before the verdict, the program's process made and its file's entry checked; after the last line of the checks, two loans, one comparison and the start. Nothing on a path that runs often. A key costs nothing more than ADR-0022 says.

**Context.** Until now only boot proofs were lent the screen (G4) and the keyboard (ADR-0022). Alpha 2 has a program of its own: a person types, and it shows the words (ADR-0024, T12). It is a signed file beside the kernel's (ADR-0002, Amendment 8). This amendment says what the kernel does before, around and after it. **All of it is built before anybody outside the project gets the program.**

### P1. One program, started from one place

One named place in the kernel starts one signed program, after the verdict and the last line of the checks. No other program starts after it in that boot. *(2026-12-31, TASKS item 444, decided by the Founder session under owner items 440 and 615: Alpha 2's package holds this one program and no other. The small program that the package starts since TASKS item 275 stays with the project's own test kernel, which no package holds. There it goes on running to its end in each start that finds its file as it was signed.)*

- **It starts only if its own check has passed (P2), and the checks "display", "first frame", "keyboard" and "sealed image".** Its own check comes after these four. When it starts, every other process has ended, the picture's too.
- **It starts only on a screen that shows the pages,** from 640 by 400 to 1280 by 800 pixels (ADR-0024, T12).
- **Whatever keeps it from starting and is known before the last line of the checks is said before that line** (P5).
- **Its signature is no reason to trust it:** in Alpha 2 it is made with a test key that anybody can use.

### P2. The program's file is one of the counted checks

- **Whether a program is expected is fixed when the kernel is built.** It is never taken from the fact that a file is missing. A kernel that expects none has no such check.
- **The check passes** if the loader handed over a verified program (an entry of the kind `Program`, ADR-0002 Amendment 8, F4), the entry's shape is right, and P3's preparation and P4's first comparison succeeded.
- **It fails** if the file was missing or refused, if its entry is malformed, or if the preparation or the comparison failed. The start goes on, as F3 says.
- **A failure is a failed check like any other:** on the last page, in the record and in the verdict, and the start file asks for a report. A start without a window has it too, since it comes before the verdict.
- **A screen of another size is no failure,** and no reason for a report.

### P3. What can be done before the verdict is done there

The process is made and its file mapped, and the start record's place and size are fixed, before the verdict. So a program that cannot be made is a failed check, and not a surprise after a good result.

**Two things cannot come before the verdict: the loans.** The kernel draws the first page until the last check has ended, and one holder at a time has the screen (G1 (c)). So the screen and the keyboard are lent after the last line of the checks, right before the program starts.

**The Loader Service makes the program ready, and has no more part in it from then on.** It reads a file that anybody can sign, so it is not trusted with what comes after:

1. **From the first comparison on, only the kernel can reach the program.** The Loader Service's access to it ends before, and what ADR-0005's Amendment 13 checks at the start (K4 (5) and (6)) holds from that moment.
2. **The Loader Service can't let it run.** For this program its call ends with "ready". Only P1's place starts it.
3. **The kernel holds the process itself,** so that it isn't reclaimed when the Loader Service's handle closes.
4. **The right to be lent the screen and the keyboard, and any right to a developer's call, comes from P1's place alone,** and never from whoever made the process.
5. **The start record is written once, after both loans, from the program's own handle table.** No handle of a loan is ever sent (G1 (c)).

### P4. What the program may hold

- Beside the handles to itself that every program has: the screen and the keyboard, and nothing else.
- **Among its limits:** no developer's call, since one of them writes to the record without any handle, and no right to start a program.
- **The kernel compares both, the handles and the limits, with that list twice:** before the verdict, without the loans, as part of P2; and right before the start, with them, from the program's handle table as it then is. If the second comparison differs, or a loan fails, that table is closed, what was lent is taken back, and the program never runs.
- Only then is it true that the program cannot save or send what is typed.

**Note of 2026-12-31, on a program that isn't started** (TASKS item 444). The place that starts it takes back what was lent. Then a kernel thread gives the program up, with interrupts on, and with that its table closes. If no thread takes it on, that place still has the program and tries again, for as long as the machine is on: nothing has run in the program, nothing can start it, and it has no loan.

**Note of 2026-12-31, on the keys that take the screen back** (TASKS item 444; the Chief Security Architect). The second comparison asks what the program holds, and not whether the loans are still on, since the keys that take the screen back can come at any moment. If they come after both loans and before its first instruction, it runs without the screen and without the keyboard, and the line is `taken back`.

### P5. What the record says about the program, and who reads it

**Every line about the program begins with `intuence-kernel: alpha: typing program: `.** What follows:

| Before the last line of the checks | When |
|---|---|
| `not started, because its check failed` | P2's check failed |
| `not started, because a check that it rests on failed` | one of P1's four |
| `not on this screen: ` and the sizes *(2027-01-02: the screen's own size alone, as in `1920x1080`. P1's bounds are not in the line)* | the screen is outside P1's bounds |

| After it | When |
|---|---|
| `started` | right before its first instruction *(2026-12-31: right after its first thread is queued, by the note below)* |
| `did not start` | a loan failed, or the second comparison differed, and not because of the keys that take the screen back |
| `ended by itself` | it asked to end (narrowed by the note of 2026-12-23 below) |
| `ended by a fault: ` and its kind | (one more kind: the note below) the kind is a name from the kernel's own list. A refused system call is one, and so is a page of its file that does not match its hash |
| `gave the screen back` | it closed its handle to the screen and went on running |
| `taken back` | a person pressed the keys that take the screen back (ADR-0022, I4), from the first loan on, also before the program's first instruction. A loan that is refused because of them belongs here *(2026-12-31: with one exception, by the note below)* |

- **One line about its end, the first that comes** *(2026-12-31: with one exception, by the note below)*. Nothing that the program does later makes another.
- **"Taken back" is always a person's act.** Only the interrupt's own handler sees those keys, so the program can neither cause this ending nor imitate it. No words say that the program has ended: it may still run, without screen or keys.
- **Never in the record:** an address or a register; a fault's error code, of which the program can choose 16 bits; the number of a refused system call; the exit code; how many keys were typed.
- **Accepted by name:** a program chooses how it ends. With a fixed list of kinds, that tells about one letter, once in a start.

**Note of 2026-12-23, on how the program's own errors are told** (the Founder session, owner items 440 and 615; nothing of it is built). A program that stops on an error of its own asks to end like any other. By the table alone such a start would look as if it had ended well. *(2026-12-31, TASKS item 444: it is built, in the program and in the kernel, and host tests hold it.)* *(2027-01-01: both starts of the last point ran with the kernel, each with the planted fault beside it, and the record and the page said so. That the terminal and the status say so is held by made-up records, since no start file has run with such a program.)*

- **The typing program ends with exit code 0 only if it ended as it was meant to, and with any other code if not.** That is a promise of this one program, its runtime included, and a test holds it. The kernel looks only at whether the code is 0, and only for this program. It is no rule for other programs: ADR-0011's L14 stays as it is, and how a process's end is reported in general is still to be decided there.
- **What the record says:** `ended by itself` comes only for exit code 0. Every other code gives `ended by a fault: an error of its own`, one more kind from the kernel's own list. The code itself stays out of the record. If the screen or the keyboard was taken back first, `taken back` stays the one line, whatever the code.
- **Tests:** the program ends once by a panic, and once by a call that failed. The page, the terminal and status 1 say so. The planted fault: the kernel takes every exit for an ordinary one.

**Notes of 2026-12-31** (TASKS item 444; the Founder session and the Chief Security Architect, owner items 440 and 615):

- **On a program that isn't started.** The two lines on it say `did not pass` in place of `failed`. A check can also have had nothing to test, not have been measured, not have been checked, or not have run. The check's own line says which. The first of these that fits is the line: its own check, the size of the screen, the four checks that it rests on.
- **On `started`.** The line follows the queueing of the program's first thread, and doesn't come before it. Only the queueing itself shows whether the processor has room for it. Said before, the line could stand in the record of a program that then did not start. From then on another processor can run the program, so the line says nothing of its first instruction. It always stands before the line about the program's end, however soon that comes: the boot flow alone writes both, one after the other.
- **On the end of the record.** Behind the record's last line the package's kernel writes nothing but the lines about the program and the report of a stop, and the console's own notice that lines were lost or that a serial port stopped. No rule rests on that: what may never stand in the record stays forbidden without it.
- **On a damaged page.** Nor does the record say which page of a verified image was found damaged, once a person may have typed: which pages of the font are touched depends on the letters. From P6's mark on, the kernel doesn't write its line about such a page. The program's own line says that a page of its file didn't match.
- **On what came first.** The line about the program's end names what came first: its end, the keys, or its giving the screen back. One ending counts whatever came first, as long as the line has not been written: a page of its file that does not match its hash. Nothing that a person or the program does can cause it. A program that runs on after the line may find such a page then, and the record says nothing of it.
- **On what ended it.** One kind more is `the kernel lost sight of it`: the kernel took the screen back by itself, or knows nothing of the loan, or recorded no end in ten seconds. The program may still run then. The names of exceptions among the kinds are those thirteen that an instruction in ring 3 can raise (Intel SDM 325384-093, Vol. 3A §7.15), and any other is `another exception`.
- **On the program's memory.** Once the kernel has recorded that the program ended, it writes one more line, in one of three fixed texts: `all its memory is free again`, `its memory could not be fully accounted for`, or `its memory could not be counted in time`. It is the kernel's own count, and no second line about how the program ended. It has no number. The third text comes only where something was still on its way back and more time could settle it. Anything else that is wrong gives the second, also where both are true. The line isn't written after `taken back` or `gave the screen back`, nor where the kernel hasn't recorded an end, since the program may still run then. "Free" says that the kernel can use the memory again, and not that what was typed is gone from it. The program's file isn't counted: it stays in the memory for the whole start. If the record has the line about the end and not this one, the line about the end decides: a person can close the window in between.

**The verdict and the result stay as they were:** they are about the checks, and the program comes after them. So these lines have to be read:

**In a start with a window** (a full screen is one). The first row alone holds without a window too:

| What the record has behind the last line of the checks | The last page | The start file | Status |
|---|---|---|---|
| **a stop of the kernel** | the stop's report | that the system stopped after its checks. It asks for a report, and the good result is not shown as the outcome. This comes before everything else | 1 |
| `did not start` | a row of its own | the result, that it did not start, and a request for a report | 1 |
| `ended by a fault` | a row of its own | the result, that an error ended it, and a request for a report | 1 |
| `started`, and no line about its end | none: nobody is left to read it | the result, and that the program was still running when the machine ended; if the person didn't close the window, please report it | 0 |
| no line at all, and none before it | none | the result, and that the program had not started yet; start it again, and report it if it happens twice | 1 |
| anything else | as without a program | as without a program | as the result says |

- **The status, one rule from Alpha 2 on:** 0 only where there is a whole result and it asks for no report; 130 after Control and C, or Control and \, before a result; 1 for everything else. A request that depends on something the start file can't know, as in the row for a program still running, doesn't change the status. *(2026-12-31, TASKS item 444: the table has status 1 for "no line at all". After Control and C the start file says that the program had not started yet, and asks for nothing, so the status is the result's.)*
- **Without a window** the start file ends the machine at the last line of the checks. It judges the record up to that line, and behind it only a stop's report. A stop in the last second, after the start file has begun to end the machine, may or may not be in the record. If it is there, it counts.
- **The start files print their own fixed words** for the program and for such a stop, and never a line of the record.

### P6. What a stop of the kernel shows

A stop's report prints registers. They could hold typed letters, up to 32 in four of them, and the report would show them. So, from the mark on:

- RAX, RBX, RCX and RDX are never shown, whatever they hold, and so not even when they hold one of the kernel's own addresses: an address in a table that was reached by a key's number gives the key away;
- RIP, RSP and each address of a panic's backtrace are shown as before if they lie in one of the kernel's windows, and otherwise as "not shown". The line that begins with `intuence-kernel: rsp ` stays, since the start files know an exception by it;
- the exception and its error code, the flags, the code segment, the machine check's text and a panic's message stay.

**The mark** is set by P1's place just before the loans. It is set once and never cleared in that boot, because after the keys that take the screen back the program may still be running with the typed words. The keyboard's proof does not set it. The report reads it without a lock, because it may run while the keyboard's lock is held.

**Note, 2026-12-27 (TASKS item 420; decided by the Founder session, owner items 440 and 615).** The build for typed keys (`--cfg intuence_typed_keys`) is the exception. There the two planted stops that this amendment's tests name set the mark themselves, in `keyboard_proof/typed.rs`, just before the loans, as P1's place will. The mark stays set, and that boot ends with the stop. In every other build the keyboard's proof does not set it. The two stops have letters in RAX, RBX and RCX, and an address of the kernel's image in RDX, since P6 leaves that out as well. The stops that are planted when P1's place is built (TASKS item 444) must have letters in all four in one of them, and such addresses in all four in the other.

**A panic's message stays free of keys.** A check refuses, in the keyboard's files, any stop whose message carries a value.

**Accepted by name:** RIP can tell which branch the kernel was in, and so at most something about one key.

### P7. The way out, and what is left behind

- **The keys that take the screen back work for as long as the program has the screen, or is being given it, also when it no longer has the keyboard.** The program is lent neither again in that boot.
- At the end of the loan the queue of keys is emptied. The screen is cleared before the last page or a stop's report is drawn.

### What this changes elsewhere

| Where | The change |
|---|---|
| G2 and G4 | Until the compositor exists, two places lend the screen: the boot proof and P1's. The second lends it to one program, once in a start |
| ADR-0022, I1 | The same two places lend the keyboard |
| ADR-0022, I4 | P7's first rule |
| ADR-0005, the notes on the roles 6 and 8 | The same two places. The kernel puts both loans into the start record itself |
| ADR-0005, Amendment 13, K2 to K4 | P3's five conditions, for this one program |
| ADR-0002 Amendment 8, F3 | A dated note: the start still goes on, and in the alpha's package a refused or missing file counts as a failed check |
| ADR-0013 | The new check's consequence is `Report`: the start goes on |
| The gate on listed names | P1's place joins the list, for both lenders, and no other file does |
| The system's threat model, the row "A program that is not a boot proof is lent the display", and EX14 | For this one program, P1 to P7 and the rows FS1 to FS8 stand in place of the compositor's threat model. For any other program the row stays |
| The system's threat model, the row "Any program not built from this repository runs" | Accepted by name for Alpha 2: whoever can change the program's file can change the kernel's and the loader's beside it (DS1), so another program there gives nobody a new power. The condition: no page of the project invites anybody to put a program of their own there. From the first version that does, the row holds in full |

### Tests, each with a planted fault that must be caught

| Test | The planted fault |
|---|---|
| The program's file is missing, damaged, signed for the wrong role, or too large: the check fails, on the page, in the record and in the terminal, with and without a window | "Expected" taken from the file's presence: a missing file then passes |
| A program that cannot be made fails the check before the verdict | The preparation moved behind the verdict |
| The check "keyboard" is made to fail: no program starts, and the record says why before its last line | P1's condition taken out, and the keyboard not held back |
| A Loader Service that keeps its handle maps a page into the program, or starts it, after the first comparison: refused | Its access is left open |
| A program that holds one handle too many, or is allowed the developer's calls, is not started, at each of the two comparisons | Each comparison taken out; the comparison reads the handles alone |
| The program ends by a fault, and by a page that does not match its hash: the last page and the terminal say so, and the status is 1 | The start file does not read the line |
| A planted stop of the kernel after the verdict, while the program runs: the terminal says that the system stopped, and the status is 1 | The start file reads the result first |
| The window is closed while the program runs: the result, that the program was still running, and status 0 | A missing end line taken for a fault |
| A record with the last line of the checks and no line about the program, in a start with a window: the row for it, and status 1. The same without a window: the result, and status 0 | The case left out; the same row without a window |
| On a screen outside the bounds: the reason stands before the last line, no request for a report, and the status is the result's | The line begins as `did not start` does, or the start file looks for those words anywhere |
| The program closes its keyboard handle and draws on, and the keys that take the screen back are pressed: the screen comes back, and a loan to that program is refused | Today's code, where it keeps the screen |
| Those keys are pressed after the screen's loan and before the keyboard's: the program never runs, the line says `taken back`, the screen comes back, and the status is the result's | Today's code, where the handler finds no keyboard loan and does nothing; a refused loan is always `did not start` |
| The program closes its handle to the screen, runs on, and then faults: one line, `gave the screen back` | A second line for the later fault |
| The program faults with an address made of typed letters: none of them is in the record, neither as letters nor as numbers | The address written to the record |
| It ends with an exit code, a refused call's number and a fault's error code made of typed letters: none is in the record | Each of the three written to it |
| Two planted stops of the kernel, with known letters in all four general registers: one while the program runs, one after the keys that take the screen back. None is shown. Shown so far in the build for typed keys alone, and with other values in the registers: see P6's note of 2026-12-27. *(2027-01-01, TASKS item 444: shown with the package's kernel, once each, with letters in all four registers in one stop and addresses of the kernel's image in all four in the other.)* | The report without P6; the mark cleared at the loan's end |
| After the program's end, and after a planted stop, no pixel of its page is left | The screen not cleared |
| After the end of the loan, a new reader gets none of the old keys | The queue not emptied |
| A stop in the keyboard's files whose message carries a value is refused by the check | One such message added |

**Order:** TASKS items 313, 420 and 427 come before the program; the last one is P7's first rule. P2 to P5 come with it, and the start files' part in the same pull request as the kernel's.

**Alternatives.** Starting the program before the verdict: then the checks would share the machine with a program, and a person's typing would hold up the result. Making the program's end part of the verdict: then a start without a window would have no verdict. Leaving the start file as it is: then a program that never came would look like a good start. Letting the Loader Service start the program and pass the loans on: then the service that reads a file anybody can sign would hold the screen and the keys.

**Migration.** None for programs. The number of checks goes up by one in the alpha's kernel, and with it the count on both pages. *(2026-12-31: it stays the same. TASKS item 275 has already brought the check "program from its file" into that kernel, and P2's check takes its place with TASKS item 444.)* A script that reads the start file's status gets 1 where it got 0 before: for a check that failed unexpectedly or was not measured, and for a window that closed before the result.
