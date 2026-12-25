# TASKS item 452: a wait that sends what it waits for always sleeps

- **Files:** `framekernel/src/sending_wait.rs`, new: one look of such a wait, with its tests; `framekernel/src/virtionet.rs`:
  `RxRing::recv`'s condition, and the texts that describe the sleep; `framekernel/src/lib.rs`: the module's declaration
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-24, from its plan of the same day
- **Applicable specifications:** read on 2026-12-24, in this entry's own words. Intel SDM Volume 3A (325384-093), 7.8.1 and 13.8.4,
  and AMD64 APM Volume 2 (24593 revision 3.46), 16.6.4: an interrupt that comes while interrupts are off stays pending in the
  local APIC until the processor takes it. virtio 1.1 (Committee Specification 01, 11 April 2019), 2.6.7.2: unless
  `VIRTIO_F_EVENT_IDX` was negotiated or the driver has set the available ring's flag, the device has to send its
  notification, once it has written the used ring. This driver does neither. virtio 1.4 (Committee Specification 01, 8 April
  2026), the newest version, says the same in 2.7.7.2
- **Architecture decision:** none new. ADR-0013's proof of the network card, and TASKS item 288's rule that frames which are
  dropped hold nothing back
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the plan was accepted by the Founder session under owner item 440. The coordinating session, an AI session, read
  the whole change on 2026-12-24. The change adds no `unsafe`, no assembly, no lock and no atomic ordering. No person has
  reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests, with seven new ones on the framework's own wait queue; two planted faults in them; three
  planted boots. TASKS item 452's entry has each with its run
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The network card's proof asks that its receive thread slept and that the card's interrupt woke it. That shows a driver which
rests on interrupts and polls nothing.

**What was wrong.** The thread sends three requests from inside its wait's condition: the DISCOVER that is answered, the REQUEST and
the ARP request. The condition sent first and read the ring after it. If the reply was in the ring by then, the thread went on
without sleeping. All its other replies are to frames that are sent before the wait begins, and a fast card has answered them by
then too. So a start in which every reply came that fast was refused, with "slept 0".

**What changed.** The condition reads the ring first, sends whatever is queued, and answers with what it read. If the ring was empty
the thread registers and sleeps, also if the reply is there by then. Its interrupt can't be lost: the look, the sending and the
registration are one section with interrupts off and under the queue's lock. On the thread's own processor the interrupt stays
pending until that section ends, and on another one its handler waits for the lock.

**What is queued always goes out,** also when a frame is there. Otherwise a stream of frames that are dropped could hold it back
(TASKS item 288, the review's ruling 3).

**`sending_wait.rs`** has the rule as one function without hardware, so that the host tests it with the real wait queue. It is
`#![forbid(unsafe_code)]`.
