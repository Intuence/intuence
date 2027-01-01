# TASKS item 444: a start hands a child back that it did not start, and a kernel thread gives it up

- **Files:** `framekernel/src/launch/given_up.rs`: new, with `by_a_thread`, `thread`, `SoFar` and `so_far`;
  `framekernel/src/launch/ready_child.rs`: `ReadyChild::try_start` and `Tried`, new, and `ReadyChild::start`, `ReadyChild::run` and
  `ReadyChild::give_up`; `framekernel/src/process.rs`: `given_up_with_interrupts`, new, and `Process::give_up`; `framekernel/src/launch.rs`:
  the module `given_up` and the text on it; `framekernel/src/ipc_proof/process_launch/ready_child.rs`: the part of the boot proof on it;
  `framekernel/src/ipc_proof/process_launch.rs`: one call
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-31, from its plan of 2026-12-30
- **Applicable specifications:** none
- **Architecture decision:** ADR-0013, the row "Programs started by programs"; ADR-0021 Amendment 2, P4, for the last look before a start;
  TASKS item 444
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** an AI reviewer independent of the author and the coordinating session (an AI session) read a first form of it on
  2026-12-31. The narrative says what came of that. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** two new lines of the boot proof "programs started by programs", with their planted faults; `boot-test`, `boot-alpha`,
  `boot-little-memory` and `package-test`; the whole `cargo xtask check` on the commit that lands, named in its pull request
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

Before this, a child that the kernel could not start was given up inside the start itself. `try_start` takes the child and hands it back
if it isn't started. It also asks its caller for a last look at the child, after the loans and before the child's start record is written.
If the look says no, nothing is started. There is one try for each child. Nothing is left in the caller's hands of a child that was
started, so nobody can give a running program up by mistake. `start` is `try_start` with "give it up" behind it, so its callers see what
they saw before.

A kernel thread can then give the child up, with interrupts on as the call begins and at its last step. The boot flow runs with them off.
With them on, the timer, the devices and the other processors can be answered meanwhile, between the steps that need interrupts off. There
is one place, for one child. The thread takes the child out, gives it up and ends.

**If no thread can take the child on, it goes back to its caller as it was:** because another child waits there for its thread, because the
processor's queue is full, or for want of memory. The caller has to keep it and try again. One that is dropped is given up on the spot, with
interrupts as the caller has them.

**Until the program that a person types into lands, only a boot check uses it.** No other caller of the kernel's has changed.

**The boot proof** gives a child up by such a thread in four ways: a child that was never to be started, by a thread on another processor if
the machine has one; one whose loan failed; one that the last look refused; and one whose first thread found its processor's queue full.
Each time the child's creator sees that the child has ended, and has its money back. A second line is on two children that come back to
their caller, one since the queue has no room for the thread, and one while the other waits for its own. Then a thread gives up each of
them. Where something isn't right, the line names what it was, in words that stand in no other place.

**What the independent review changed.** It found no fault on the paths that run today. It had six findings, and all are mended. Three were
traps for the first caller outside of a boot check: a child for which no thread could be made stayed in the place for good, the answer that
said so had two meanings, and giving up a child whose start had worked would have ended a running program. Two were gaps in the boot proof:
it didn't see a last look that came before the loans, and it read the interrupts once, before the call, and not inside it. The sixth was on
texts that said more than the code did.

**One planted fault was missed at first.** With "a second try is taken" the second try still ended with the forecast answer,
`INVALID_ARGS`, from a check further on. The proof now also asks that the second try's look isn't asked.

**The thread's stack, measured on 2026-12-31 on the first form, with the check's own small program:** 1,896 of 16,384 bytes in the package's
kernel. That is 1,608 for the call that gives the child up, and 288 for the thread's own frame above it. For the first figure the call ran
on a stack filled with a known pattern, in a build that was made for this alone, and the deepest changed byte counts. The second was read
from the kernel's image. **It is one program's figure and no bound.** TASKS item 471 has what is still to be measured.

**With the package's own program** (2027-01-01): a thread gave it up in each start of `boot-open-record` that keeps it from starting, and in
eight starts with a kernel that was changed for that one start. Each had the open record's line on such a thread. Those kernels were
throwaway ones that never left the tests' folder. What they showed is in [the entry of the part that starts the
program](444-the-package-starts-the-typing-program.md).

**What this does not show.**

- **Interrupts between the call's beginning and its last step.** The proof looks at them at these two places. By reading, nothing turns them
  off for longer than one step: each that needs them off turns them off for itself.
- **An interrupt at the deepest place of the stack** isn't in the figure. No boot showed one there, and one would add its own frames.
- **A thread that can't be made for want of memory.** The proof shows a full queue, and a place that is taken.
- **The order in which a child ends:** that its handles close before whoever waits for it is told (`Process::give_up`). The proof would pass
  the other way round too.
- **On a machine with 112 MiB** neither new line is there. They belong to a part of the proof that doesn't run with so little memory, as
  ADR-0013 says.
- **A real processor:** what ran before this landed ran under QEMU's own emulation of a processor, on one Mac.
