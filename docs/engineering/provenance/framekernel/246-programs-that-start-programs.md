# TASKS item 246: a program makes a process and starts it

- **Files:** new: `framekernel/src/launch/by_a_program.rs`, `launch/ready_child.rs`, `start_request.rs`, and the boot proof in
  `ipc_proof/process_launch.rs` with `process_launch/races.rs`, `ready_child.rs`, `cost.rs` and `unconfirmed.rs`. Changed:
  `launch.rs`, `process.rs`, `quota.rs`, `memory_object.rs`, `mapping.rs`, `mapping/proofs.rs`, `handles.rs`, `handles/proofs.rs`,
  `ipc.rs`, `syscall.rs`, `sched.rs`, `runqueue.rs`, `aspace.rs`, `user.rs`, `kbd.rs`, `display.rs`, `program.rs`, `lib.rs`,
  `bootproof.rs`, `panic_boot.rs`, `verus_drift/handles.rs`; the proofs `ipc_proof.rs`, `ipc_proof/core_pin.rs`, `display.rs`,
  `display/unreached.rs`, `events_ports.rs`, `kernel_bound.rs`, `memory_objects.rs`, `ready.rs` and `sealed_image.rs`,
  `classes_proof.rs`, `examples_proof.rs`, `frame_proof.rs`, `keyboard_proof.rs` and `program_proof.rs`; and the tests
  `alpha_page/tests.rs`, `core_image/tests.rs`, `pin/tests.rs`, `program/tests.rs` and `verus_drift/handles/tests.rs`
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-25 to 2026-12-27
- **Applicable specifications:** ADR-0005 Amendment 13, K1 to K4 and K9, with its notes of 2026-12-04, 2026-12-23 and
  2026-12-27
- **Architecture decision:** owner item 468 and the Founder session's rulings of 2026-12-23, 2026-12-26 and 2026-12-27
  (owner items 440 and 615)
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session (an AI session) read the plan and every commit, 2026-12-25 to 2026-12-27. An AI agent
  that had no part in the work read these changes on 2026-12-27. What it found is mended here, but for three things in the code:
  TASKS item 469 (a check that can fail without a fault), TASKS item 470 (a thread's object that can outlive its payment, SF-63), and a
  clause that a proof lacks, which TASKS item 246 names for the next change of the proofs. The Chief Security Architect's session (an AI session) read the kernel's changes, Kani's changed harnesses and parts of
  the boot proof on 2026-12-27, and not `ipc_proof/sealed_image.rs`. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** on the host: 972 tests passed, and 3 in its documentation (2026-12-27). 50 more planted faults ran on the drafts, in
  the turns `iface-4`, `handles-1`, `models-1`, `space-1`, `calls-2`, `ready-3` and `rest-1`, and each was caught as forecast. Tests on
  the host caught 49 of them, and those tests passed on the landed commits. A boot caught `the-proof-leaves-a-call-out`, on the draft
  of 2026-12-27. In the boot, on the landed commits (2026-12-27): "programs started by programs" ran whole in
  66 starts of `boot-matrix`, among them machines with 1, 2, 3, 4, 5, 8, 65 and 67 processors, and one with 9 of which 4 came up. No line
  of it failed there, and each time the heap and the free frames were as before. In the matrix's one start with little memory two of its
  parts could not be set up, as below. On the machine without random numbers it doesn't run. `boot-panic` passed whole. 62 faults planted
  for the boot, on the landed commits (2026-12-27): each noticed, 61 by the line that was forecast in the first run and all 62 in the
  second. Four more were noticed by the line that was forecast too. Kani, on the landed commits (2026-12-27): 44 harnesses of the handle
  table and 27 of the mappings, with 171 runs of a planted fault, each caught in the second run. The first run found a control which
  named two proofs that couldn't see its fault, and its list of proofs was mended. ADR-0013's table "The controls of TASKS item 246"
  has each fault that was planted for the boot
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

Before this item only the kernel started programs. Now a program with the right to launch does, with `process_create` and
`process_start`.

**One launch path stays.** The two calls and the kernel's own launches share the functions that place `system.core`, write
the record and pay. The record's page is chosen apart, since a start by a program keeps the place for the next try. A child of a program is paid for by its creator, before anything is allocated for it, out of
a purse that the creator's own creator filled.

**A start does all of it or none.** What can be refused without a change is asked first. The steps after it can be undone, and the last
one is the first that can't. The handles that a start gives away are set aside meanwhile, without waking a waiter or cancelling a
binding.

**The right has two forms.** With `Start` the child's first thread is queued. With `Ready` the child goes into the kernel's one place
for this launcher, whole and at rest, and the kernel starts it or gives it up.

**Who can still reach the child's memory** is asked once, after the space is closed: each unsealed object's references against the
child's own mapping records. An object that was unmapped while a processor didn't answer has a mark for good, and no start takes it.

**The right to the keyboard** isn't one of a process's limits any more. The kernel gives it to a process once, by a call of its own
(`Process::let_keyboard`), so no request of a program can carry it. Three planted faults ran for this and for the developer's calls, on
the landed commits (2026-12-27), and each was caught by the line that was forecast. ADR-0013's table has them. That a child doesn't
get the developer's calls is held by a host test too (`nothing_is_filled_in_for_a_request`), and each of the two caught the fault by
itself.

**One mend came from the boot.** The first boot with a launcher's place for its ready child lost 256 bytes of the heap for each such
launcher: the cell that holds the place had no `Drop` (intuence-frame's entry has the mend). The launch proof's last line compares the
heap and the free frames before and after, and it found this.

**Another mend came from a machine with little memory.** With 112 MiB the boot proof of programs started by programs could not set up
all of its parts, which is right there. But one program that it had already started stayed asleep for good, with 32 frames and 21,744
bytes of the heap. Later in the same boot the sealed images' proof could not be set up either.
- **What was changed.** Each program that this proof makes has one holder now. When the proof lets go of it early, the program's handles
  close, the kernel's wait for its child is over, and the program comes to its end. Only files of the boot proofs changed.
- **What the runs show.** The same machine with this mend: the proof's last line has the heap and the free frames as they were before,
  and the sealed images' proof runs whole.
- **The display's boot proof asks for less memory.** It was the next one that could not be set up on that machine. Its first holder makes
  and pays for the second, in place of a program of its own for the refused mapping. In a normal start the lines of the display, the
  first frame and the keyboard are the same as in `main`'s record of fb7e2a2d, but for figures (36 lines on each side, with 4 processors,
  under VT-d and under AMD-Vi).
- **What still doesn't run with 112 MiB:** the part on a child that waits for the kernel, which holds two launchers at once, and the part
  that measures what a start costs. The others run there and are right. The kernel refuses to go on, as it has to with less memory than
  its checks need. The machine with 138 MiB runs all of them.
- **The least memory that the checks need** stays at 104 MiB free. The comment beside that figure (`quota.rs`) has the new measurements:
  the kernel's image is 160 KiB larger, so a machine with 136 MiB has 106,432 KiB free, 64 too few, and one with 138 MiB has 108,504.
  A measuring start with 136 MiB, with the figure at 103 MiB, passed, but for the two checks that the test lets through on that machine.
- **Two of the planted faults show the difference,** `the-start-forgets-the-loans` and `a-page-too-much-is-paid`. In both runs each was
  caught by its own line. In the first run, before this mend, the proof's last line then had 100,624 and 124,176 bytes of the heap in
  place of 56,240, and 64 and 103 free frames fewer than before. In the second run all of it was back.

**One circle of references is broken by one call.** A launcher can put a handle to itself on its way to its ready child. Then the
launcher, the place, the child and its channel hold each other. Only the kernel's `wait_over` breaks that, and the `Drop` of the place
doesn't replace it.

**One planted fault was caught by another line than the script had forecast.** With the refusal gone that keeps the display out of
another process, the boot stopped at "display: the first holder's report 14 is not what its script says: Some(0): display failed".
Report 14 is the very call that has to be refused. The script had forecast the last line of the same check. It counts as caught (the
Founder session, 2026-12-27, owner items 440 and 615), and the script's own result stays "not all as forecast". That was on a draft.

**On the landed commits another one was,** `a-ready-child-is-started-at-once`: 62 faults, each noticed, 61 by the line that was forecast.
A line that the draft of its forecast didn't have is printed first, and both are false in the same boot. It counts as caught too (the
Founder session, 2026-12-27, owner items 440 and 615). ADR-0013's table has both lines and the cause as it was read. The turn's own
result stays "not all as the table says". Before the second run the list of forecasts got that line, and nothing else in it changed.
The second run's list has the SHA-256 `e01edfaa955373e266386ace3d921e484b355f111e54471d31d2c0ea638df206`, and its script
`0157b94a07e8e82824653bbc170d9b952c70692f40113c4dbccb146ef432ccdd`.

**Verus's copy of the handle table** (`tests/verus/handles`, which belongs to no crate) has the table's functions for a start too:
`set_aside`, `put_back`, `remove_aside`, `take_rights` and their helpers, with 60 units and 40 controls in all. The drift tests hold
the copy against the kernel's text. Verus passed on GitHub at the first start, with the 60 units by name (run 52118620264). Each of
the 40 was noticed, three of them by the list of names alone: 28 fail in Verus, nine are refused by the scan or by the flag against
cheating, and three (C382-C1, C382-C2 and C382-C3) leave every proof standing and are found by the list of names. The contract
`took_all` doesn't say that the slots which the list doesn't name are as they were. It was so before this item. The code leaves them
alone, and Kani shows it for tables of up to two slots. The next change of these proofs adds the clause and a control.

**The port proof's time** was compared once, on 2026-12-27: 20 boots of each kernel in turns, under QEMU with a software processor on an
Apple M1 Max. With the first six commits of this item and the handle table's first form, 3 of 20 boots took 300 us or more for a round
trip, and 3 of 20 without them.

**The landed kernel's times** were compared once, on 2026-12-27, 20:57 to 21:19 UTC: 20 starts of `main` (fb7e2a2d) and 20 of the
landed kernel, in pairs, with 2 processors, on the same Mac under QEMU 11.2.0's software processor. The least, the middle and the
greatest:

| What | `main` | Landed | The landed middle against `main`'s |
|---|---|---|---|
| map of 16 pages, us | 32, 35, 45 | 30, 31.5, 34 | -10.0 % |
| protect of 16 pages, us | 39, 52, 61 | 36, 47.5, 59 | -8.7 % |
| unmap of 16 pages, us | 34, 37, 46 | 35, 37, 41 | 0.0 % |
| the port's round trip, us | 143, 148.5, 435 | 133, 145.5, 287 | -2.0 % |
| `handle_close` of the handle 0, ns | 1647, 1687.5, 2001 | 1412, 1486, 1812 | -11.9 % |
| `handle_duplicate` of the handle 0, ns | 2060, 2108, 2485 | 1863, 1946.5, 2240 | -7.7 % |

- The two ranges overlap on all six, so none is called faster or slower. No cause was looked for.
- **An earlier comparison had the protect's middle 13.3 % above `main`'s:** 38, 55.5 and 63 us against 43, 49 and 61. It held ten
  starts, five with each of the item's last two parts, against 20 of `main` from other hours. The later one was planned to run once,
  whatever came out, and it did.
- The handle 0 is refused before any slot of the table is read. So the last two rows time the call's way in and back, and not a lookup.

**Limits of what is shown.**
- No call gives a program a second thread yet, so no boot shows a creator's other thread whose wait ends with `canceled` during a start.
- That one function works out a child's price everywhere is by reading.
- The second way to an unconfirmed mapping is shown for the kernel's call, and not for a program's.
- What the boot proof does with a child that is ready in a place which nobody empties is by reading: no run comes back early at such a
  point. So are most of the proof's early ways out one by one. The runs take a few of them, and the others have the same holder.
- The races beside the held cases show what one Mac showed, and no rate.
- Software processors under QEMU alone. No physical machine (§74).
