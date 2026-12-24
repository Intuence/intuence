//! One look of a wait that sends what it waits for (TASKS item 452), apart from the drivers, which run in
//! the kernel alone, so that the host tests it.
//!
//! A driver's thread sends a request and sleeps until the device's interrupt says that the answer is there.
//! A proof that wants to see that sleep has to make it certain, however fast the device is. So the request
//! goes out from inside the wait's condition, and the condition answers with what it saw **before** it
//! sent.
#![forbid(unsafe_code)]

use core::cell::Cell;

/// Asks whether something is `there`, then calls `send`, and returns what was there before.
///
/// It is meant for the condition of a wait (`wait::WaitQueue`), which runs with interrupts off and under the
/// queue's lock, before the thread registers there:
/// - **Nothing was there:** the thread registers and sleeps, also if the answer came while `send` ran. The
///   answer's interrupt cannot have been served yet. On this processor it is kept until interrupts are on
///   again, and on another one its handler waits for the queue's lock. So it finds the thread registered,
///   and wakes it.
/// - **Something was there:** the wait ends with it, and `send` has run all the same. So a stream of frames
///   that are dropped cannot hold back what is queued (TASKS item 288, the review's ruling 3).
pub fn look_then_send(there: impl FnOnce() -> bool, send: impl FnOnce()) -> bool {
    let there = there();
    send();
    there
}

/// One look of a wait for the answer to one request, with [`look_then_send`]'s order. The first look
/// submits the request and never finds its answer, so the thread sleeps for it once at least. Each later look
/// asks whether it is `answered`. A request that was refused ends the wait at once.
///
/// `submitted` is the caller's, empty before the wait: from the first look on it holds the request's name, or
/// why it was refused.
pub fn submit_then_ask<N: Copy, E: Copy>(
    submitted: &Cell<Option<Result<N, E>>>,
    submit: impl FnOnce() -> Result<N, E>,
    answered: impl FnOnce(N) -> bool,
) -> bool {
    let there = look_then_send(
        || match submitted.get() {
            Some(Ok(name)) => answered(name),
            None | Some(Err(_)) => false,
        },
        || {
            if submitted.get().is_none() {
                submitted.set(Some(submit()));
            }
        },
    );
    there || matches!(submitted.get(), Some(Err(_)))
}

#[cfg(test)]
mod tests {
    extern crate std;

    use core::cell::Cell;
    use core::sync::atomic::{AtomicU16, AtomicU64, Ordering};
    use std::sync::{Condvar, Mutex, mpsc};
    use std::thread;
    use std::time::Duration;

    use intuence_frame::sync::wait::{Scheduler, TimedOut, WaitQueue};

    use super::{look_then_send, submit_then_ask};

    type Queue = WaitQueue<u8, 2>;

    /// The one thread that waits here.
    const RECEIVER: u8 = 1;
    /// A deadline that is met only if nobody wakes the receiver.
    const DEADLINE: u64 = 1_000;

    /// One processor with a card, a card's ring and the thread that receives from it. It does what the
    /// processor does with an interrupt that comes while interrupts are off: it keeps it, one of a kind, and
    /// serves it as soon as they are on.
    struct Processor {
        queue: Queue,
        interrupts_off: Cell<bool>,
        /// The card's interrupt has come and is not served yet.
        kept: Cell<bool>,
        /// A wake-up that came before the thread slept.
        wake_up: Cell<bool>,
        now: Cell<u64>,
        /// How many frames the card has put into the ring, and how many the thread has taken.
        came: Cell<u16>,
        taken: Cell<u16>,
        /// A request is queued, and the card was not told of it.
        unsent: Cell<bool>,
        /// Requests that the card was told of.
        sent: Cell<u64>,
        /// Interrupts that found the thread registered.
        woken: Cell<u64>,
    }

    impl Processor {
        fn new() -> Self {
            Self {
                queue: Queue::new(),
                interrupts_off: Cell::new(false),
                kept: Cell::new(false),
                wake_up: Cell::new(false),
                now: Cell::new(0),
                came: Cell::new(0),
                taken: Cell::new(0),
                unsent: Cell::new(false),
                sent: Cell::new(0),
                woken: Cell::new(0),
            }
        }

        /// The card puts a frame into the ring, and then sends its interrupt.
        fn frame(&self) {
            self.came.set(self.came.get().wrapping_add(1));
            self.kept.set(true);
            self.serve();
        }

        /// The interrupt's handler, if one has come and interrupts are on.
        fn serve(&self) {
            if !self.interrupts_off.get() && self.kept.take() && self.queue.wake_one(self) {
                self.woken.set(self.woken.get() + 1);
            }
        }

        /// Receives one frame, as `virtionet`'s receive does: `kick` is what the card does when it is told of
        /// the request that is queued. How often the thread slept.
        fn receive(&self, kick: impl Fn()) -> Result<u64, TimedOut> {
            let slept = self.queue.wait_until_deadline(
                self,
                || {
                    look_then_send(
                        || self.came.get() != self.taken.get(),
                        || {
                            if self.unsent.take() {
                                self.sent.set(self.sent.get() + 1);
                                kick();
                            }
                        },
                    )
                },
                DEADLINE,
            )?;
            self.taken.set(self.taken.get().wrapping_add(1));
            Ok(slept)
        }

        /// Sends one command and waits for its completion, as `storage`'s per-processor commands do. The
        /// frames are the completions here, and `doorbell` is what the controller does when it is rung. How
        /// often the thread slept.
        fn command(
            &self,
            refused: Option<&'static str>,
            doorbell: impl Fn(),
        ) -> Result<u64, TimedOut> {
            let submitted = Cell::new(None);
            self.queue.wait_until_deadline(
                self,
                || {
                    submit_then_ask(
                        &submitted,
                        || {
                            if let Some(why) = refused {
                                return Err(why);
                            }
                            let name = self.came.get().wrapping_add(1);
                            self.sent.set(self.sent.get() + 1);
                            doorbell();
                            Ok(name)
                        },
                        |name| self.came.get() == name,
                    )
                },
                DEADLINE,
            )
        }
    }

    impl Scheduler for Processor {
        type Thread = u8;

        fn current_thread(&self) -> Option<u8> {
            Some(RECEIVER)
        }

        fn without_interrupts<R>(&self, f: impl FnOnce() -> R) -> R {
            let before = self.interrupts_off.replace(true);
            let result = f();
            self.interrupts_off.set(before);
            self.serve();
            result
        }

        fn block(&self) {
            unreachable!("the receiver's waits have a deadline");
        }

        /// Returns at once if a wake-up came first. Else nothing more comes here, so the deadline does.
        fn block_until(&self, deadline: u64) {
            if !self.wake_up.take() {
                self.now.set(deadline);
            }
        }

        fn yield_now(&self) {
            unreachable!("the queue has room for the receiver");
        }

        fn wake(&self, thread: u8) {
            assert_eq!(thread, RECEIVER);
            self.wake_up.set(true);
        }

        fn monotonic_nanos(&self) -> u64 {
            self.now.get()
        }
    }

    /// GitHub's start of 2026-12-24: every answer was in the ring before the thread slept. The thread still
    /// sleeps, and the answer's own interrupt wakes it, long before the deadline.
    #[test]
    fn an_answer_that_comes_while_the_request_is_sent_still_wakes_the_sleeper() {
        let cpu = Processor::new();
        for exchange in 1..=3 {
            cpu.unsent.set(true);
            assert_eq!(cpu.receive(|| cpu.frame()), Ok(1), "exchange {exchange}");
            assert_eq!(cpu.sent.get(), exchange);
            assert_eq!(cpu.woken.get(), exchange);
            assert_eq!(cpu.now.get(), 0, "no deadline ended a wait");
        }
    }

    /// An older frame's interrupt that is still kept, and the answer's: the processor serves one for both,
    /// and one is enough.
    #[test]
    fn two_interrupts_that_become_one_still_wake_the_sleeper() {
        let cpu = Processor::new();
        cpu.unsent.set(true);
        let both = || {
            cpu.frame();
            cpu.frame();
        };
        assert_eq!(cpu.receive(both), Ok(1));
        assert_eq!(cpu.woken.get(), 1);
        assert_eq!(cpu.receive(|| ()), Ok(0), "the second is there already");
        assert_eq!(cpu.now.get(), 0);
    }

    /// A frame that is there ends the wait, and what is queued goes out in the same look.
    #[test]
    fn what_is_queued_goes_out_although_something_is_there() {
        let cpu = Processor::new();
        cpu.frame();
        cpu.unsent.set(true);
        assert_eq!(cpu.receive(|| ()), Ok(0));
        assert_eq!(cpu.sent.get(), 1);
    }

    /// The review's ruling 3 of TASKS item 288: a card that always has another frame to be dropped holds back
    /// nothing that is queued.
    #[test]
    fn a_stream_of_dropped_frames_holds_nothing_back() {
        let cpu = Processor::new();
        cpu.unsent.set(true);
        for received in 1..=20 {
            cpu.frame();
            assert_eq!(cpu.receive(|| ()), Ok(0));
            assert_eq!(cpu.sent.get(), 1, "after {received} frames");
        }
    }

    /// Nothing comes: the wait ends with its deadline, having sent once.
    #[test]
    fn a_request_without_an_answer_ends_at_the_deadline() {
        let cpu = Processor::new();
        cpu.unsent.set(true);
        assert_eq!(cpu.receive(|| ()), Err(TimedOut));
        assert_eq!((cpu.sent.get(), cpu.woken.get()), (1, 0));
        assert_eq!(cpu.now.get(), DEADLINE);
    }

    /// The interrupt comes and its handler wakes nobody: the frame is found only at the deadline, and no
    /// wake-up is counted. The kernel's check refuses that (`virtionet::prove`, "woken by").
    #[test]
    fn an_interrupt_that_wakes_nobody_leaves_the_sleeper_until_the_deadline() {
        let cpu = Processor::new();
        cpu.unsent.set(true);
        let frame_alone = || cpu.came.set(cpu.came.get().wrapping_add(1));
        assert_eq!(cpu.receive(frame_alone), Ok(1));
        assert_eq!(cpu.woken.get(), 0);
        assert_eq!(cpu.now.get(), DEADLINE);
    }

    /// Every command of the check above APIC ID 255 (`storage::prove_x2apic`) completes before the doorbell's
    /// write returns: 32 reads, a write, a flush and a read back. Each still sleeps once, and its own
    /// interrupt wakes it, so the check's two counts are equal and not zero.
    #[test]
    fn commands_that_complete_inside_the_doorbell_each_sleep_and_are_woken() {
        let cpu = Processor::new();
        let slept: u64 = (0..35)
            .map(|_| cpu.command(None, || cpu.frame()).unwrap())
            .sum();
        assert_eq!((slept, cpu.woken.get(), cpu.sent.get()), (35, 35, 35));
        assert_eq!(cpu.now.get(), 0, "no deadline ended a wait");
    }

    /// A command that the queue or the guard refuses: nothing will answer it, so nobody sleeps for it, and the
    /// thread leaves no registration behind that a later interrupt would find.
    #[test]
    fn a_refused_command_ends_its_wait_at_once() {
        let cpu = Processor::new();
        assert_eq!(cpu.command(Some("refused"), || ()), Ok(0));
        assert_eq!((cpu.sent.get(), cpu.now.get()), (0, 0));
        cpu.frame();
        assert_eq!(cpu.woken.get(), 0);
    }

    /// An interrupt that is not the answer's wakes the thread. It asks again and sleeps again, and submits
    /// nothing twice.
    #[test]
    fn a_command_is_submitted_once_however_often_the_wait_looks() {
        let cpu = Processor::new();
        // Once: a wait that submitted at each look would otherwise never end here.
        let another_s = Cell::new(true);
        let doorbell = || cpu.kept.set(another_s.take());
        assert_eq!(cpu.command(None, doorbell), Err(TimedOut));
        assert_eq!((cpu.sent.get(), cpu.woken.get()), (1, 1));
        assert_eq!(cpu.now.get(), DEADLINE);
    }

    /// Two real threads: the receiver's, and the one that takes the card's interrupt on another processor.
    struct TwoProcessors {
        woken: Mutex<bool>,
        bell: Condvar,
        now: AtomicU64,
    }

    /// Far longer than a wake-up takes. A test that waits this long has lost one.
    const PATIENCE: Duration = Duration::from_secs(20);

    impl Scheduler for TwoProcessors {
        type Thread = u8;

        fn current_thread(&self) -> Option<u8> {
            Some(RECEIVER)
        }

        /// Interrupts off on one processor keep nothing from the other.
        fn without_interrupts<R>(&self, f: impl FnOnce() -> R) -> R {
            f()
        }

        fn block(&self) {
            unreachable!("the receiver's waits have a deadline");
        }

        fn block_until(&self, deadline: u64) {
            let woken = self.woken.lock().unwrap();
            let (mut woken, late) = self
                .bell
                .wait_timeout_while(woken, PATIENCE, |woken| !*woken)
                .unwrap();
            if late.timed_out() {
                self.now.store(deadline, Ordering::Relaxed);
            }
            *woken = false;
        }

        fn yield_now(&self) {
            thread::yield_now();
        }

        fn wake(&self, _thread: u8) {
            *self.woken.lock().unwrap() = true;
            self.bell.notify_one();
        }

        fn monotonic_nanos(&self) -> u64 {
            self.now.load(Ordering::Relaxed)
        }
    }

    /// The card's interrupt goes to another processor, whose handler asks for the queue while the receiver
    /// still sends. It gets the queue's lock only once the receiver is registered.
    #[test]
    fn an_answer_whose_interrupt_goes_to_another_processor_wakes_the_sleeper_too() {
        for _ in 0..200 {
            let queue = Queue::new();
            let (ring, woken) = (AtomicU16::new(0), AtomicU64::new(0));
            let two = TwoProcessors {
                woken: Mutex::new(false),
                bell: Condvar::new(),
                now: AtomicU64::new(0),
            };
            let (card, interrupts) = mpsc::channel::<()>();
            let (at_the_lock, handler) = mpsc::channel::<()>();
            thread::scope(|scope| {
                scope.spawn(|| {
                    for () in interrupts {
                        at_the_lock.send(()).unwrap();
                        if queue.wake_one(&two) {
                            woken.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                });
                let unsent = Cell::new(true);
                let slept = queue.wait_until_deadline(
                    &two,
                    || {
                        look_then_send(
                            || ring.load(Ordering::Acquire) != 0,
                            || {
                                if unsent.take() {
                                    ring.store(1, Ordering::Release);
                                    card.send(()).unwrap();
                                    // The handler is on its way to the lock, which this look holds.
                                    handler.recv().unwrap();
                                }
                            },
                        )
                    },
                    DEADLINE,
                );
                drop(card);
                assert_eq!(slept, Ok(1));
            });
            assert_eq!(woken.load(Ordering::Relaxed), 1);
            assert_eq!(two.now.load(Ordering::Relaxed), 0, "no wake-up was lost");
        }
    }
}
