# TASKS item 452: each command of the per-processor disk proof blocks once at least

- **Files:** `framekernel/src/sending_wait.rs`: `submit_then_ask`, with its tests; `framekernel/src/storage.rs`: `cpu_command`, and
  the text above `prove_x2apic`; `framekernel/src/nvme.rs`: one host test
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-24, from its plan of the same day
- **Applicable specifications:** those of the entry `452-a-wait-that-sends-what-it-waits-for.md`; and NVMe Base 2.4, 5.2.30.2.1, read on
  2026-12-24: a controller may hold an interrupt back until several commands are done
- **Architecture decision:** none new. ADR-0008's proof that interrupts reach a processor above APIC ID 255
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the plan was accepted by the Founder session under owner item 440, with three conditions for this part: the deadline
  stays as it was, `io_thread` stays as it is, and the part comes out if it brings more than was expected. The coordinating
  session, an AI session, read the whole change on 2026-12-24. The change adds no `unsafe`, no assembly, no lock and no
  atomic ordering, and takes its two locks in the order in which each look took them before. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests, with four new ones; four planted faults in them; three planted boots of a machine with
  APIC IDs above 255. TASKS item 452's entry has each with its run
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The proof for processors above APIC ID 255 counts how often a thread blocked for a command, and how often an interrupt taken there
woke one. Both have to be equal, and not zero.

**What was wrong.** A command was submitted before the wait for it began. A controller that completes each command before the doorbell's
write returns leaves nobody to sleep, and a machine that works was refused with "blocked 0 times". No start was ever refused for
it. It was found by asking the network card's question of the disk, and shown with a planted controller.

**What changed.** The wait's first look submits the command and never finds its answer. A refusal ends the wait at once, and the queue's
record says why, as before. The deadline is asked before the submission, of `nvme::deadline_ms` for the same command with the ID 0. A host
test holds for every ID that this is the number which the submission gives.

**One possible stop less.** The deadline came from fixed numbers before too, but through the submission's answer. Now this function asks
for it itself, so the compiler sees that its product can't overflow. The list of kernel stops loses that row, and no other row differs.

**Not changed:** the first interrupt proof (`io_thread`) and the proof of each processor's own queue ask for one interrupt for each
command, and for no sleep. That count has no room at all: a start could be refused if the last interrupt came after the boot flow had
read it. This is seen by reading alone. It never happened in the boot logs kept from 2026-11-19 to 2026-12-24, of the
development Mac and of GitHub's computers: 911 records of the first proof and 3,636 of the other, where a record kept twice counts
once. All of them are of QEMU's own disk controller, so they say nothing of a real disk, whose controller may send one interrupt for
several commands.
