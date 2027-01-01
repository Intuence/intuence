//! The screen's memory, and memory in a program's own data: the only file of this crate that may
//! hold `unsafe` (`cargo xtask check`'s gate lists it).

use core::cell::UnsafeCell;
use core::fmt;
use core::sync::atomic::{AtomicBool, Ordering};

/// The memory of a lent screen, which the program has mapped.
///
/// Every access is a volatile write through a raw pointer, and no reference is ever made to it. It
/// is a device's memory, mapped write-combining (ADR-0021 Amendment 1). The kernel may take it away
/// at any time. The next write then ends the program, which has one thread (see [`Screen::new`]).
pub struct Screen {
    first: *mut u32,
    words: usize,
}

impl Screen {
    /// The `words` 32-bit words from `first` on.
    ///
    /// # Safety
    ///
    /// - `first` is aligned for a `u32`, and the program has mapped all `words` words from there
    ///   on, to write.
    /// - Nothing else in the program refers to that memory, from now on until the program ends.
    /// - The program unmaps nothing there, and **it maps nothing after this.** Once the kernel has
    ///   taken the screen away, the next write has to end the program. If something else had been
    ///   mapped at that place since, the write would change it instead.
    /// - Either nobody ever takes that memory away; or it lies outside of everything that Rust has
    ///   allocated in this program (no `static`, no stack, no heap), and the program has one thread
    ///   for as long as it writes there. The kernel ends the thread whose write faults, and the
    ///   program only with its last thread.
    pub const unsafe fn new(first: *mut u32, words: usize) -> Self {
        Self { first, words }
    }

    /// Memory of the program's own in the place of a screen, for tests.
    #[must_use]
    pub const fn in_memory(memory: &'static mut [u32]) -> Self {
        // SAFETY: an exclusive reference that is given away here: all of these words are aligned,
        // may be written, and are nobody else's. Nobody ever takes them away: they stay for as long
        // as the program lives, so nothing else is ever at that place.
        unsafe { Self::new(memory.as_mut_ptr(), memory.len()) }
    }

    /// Writes `values` to the words from `first` on, and nothing past the last word, whatever
    /// `first` is.
    pub(crate) fn write(&mut self, first: usize, values: impl Iterator<Item = u32>) {
        for (word, value) in (first..self.words).zip(values) {
            let at = self.first.wrapping_add(word);
            // SAFETY: `word` is under `self.words`, so `at` is one of the words that the caller of
            // `new` promised: aligned, and nobody else's. Either it is mapped to write, or the
            // kernel has taken the screen away. Then the write traps, and that ends the program's
            // only thread, and the program with it. For a volatile write to memory outside of
            // Rust's own allocations, Rust allows that.
            unsafe { at.write_volatile(value) };
        }
    }

    /// Makes every write so far reach the screen before any later store of this thread (the fence
    /// rule of ADR-0021 Amendment 1). On another processor it does nothing: only tests run there,
    /// and their screen is ordinary memory.
    pub(crate) fn fence(&mut self) {
        #[cfg(target_arch = "x86_64")]
        {
            // `asm!`, since the bare targets have no SSE and so no `_mm_sfence`. It doesn't say
            // `nomem`, which would let the compiler move a store past it.
            //
            // SAFETY: every x86-64 processor has SFENCE. It orders this thread's own stores, does
            // nothing else and uses no stack.
            unsafe { core::arch::asm!("sfence", options(nostack)) };
        }
    }

    /// What the screen shows, word by word.
    #[cfg(test)]
    pub(crate) fn words(&self) -> Vec<u32> {
        let at = (0..self.words).map(|word| self.first.wrapping_add(word));
        // SAFETY: as in `write`. A test's screen is ordinary memory, so it can be read too, and
        // each word had a value before `in_memory` got it.
        at.map(|at| unsafe { at.read_volatile() }).collect()
    }
}

/// Its name alone: the screen shows what was typed.
impl fmt::Debug for Screen {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Screen { .. }")
    }
}

/// Something in a program's own data that is given out once, to be changed.
///
/// A program that asks the kernel for no memory has its large pieces in a `static`. Where such a
/// piece is all zeros, the program's file carries none of it.
///
/// ```
/// use intuence_lent_screen::GivenOnce;
///
/// static PICTURE: GivenOnce<[u32; 4]> = GivenOnce::new([0; 4]);
///
/// let picture = PICTURE.take().unwrap();
/// picture[0] = 7;
/// assert!(PICTURE.take().is_none());
/// ```
///
/// What can't go to another thread can't be in it:
///
/// ```compile_fail,E0277
/// use intuence_lent_screen::GivenOnce;
///
/// static SHARED: GivenOnce<Option<std::rc::Rc<u32>>> = GivenOnce::new(None);
/// ```
///
/// Only what stays until the program ends can be given out:
///
/// ```compile_fail,E0597
/// use intuence_lent_screen::GivenOnce;
///
/// let once = GivenOnce::new([0; 4]);
/// let picture = once.take();
/// ```
pub struct GivenOnce<T> {
    given: AtomicBool,
    content: UnsafeCell<T>,
}

// Why no safe form does it: a `static` gives out shared references only, and it has to be `Sync`.
// In Rust 1.100.1 `core` has no stable type that is `Sync` and makes one exclusive reference of a
// shared one. `Cell`, `RefCell` and `OnceCell` aren't `Sync`, and `SyncUnsafeCell` and `SyncView`
// are unstable.
//
// SAFETY: all that a shared reference allows is `take`, and that gives the content to one caller
// ever. So no two threads have it at once, and `T: Sync` isn't needed. The one caller may be on
// another thread than the one that made it, and that is what `T: Send` allows.
unsafe impl<T: Send> Sync for GivenOnce<T> {}

impl<T> GivenOnce<T> {
    pub const fn new(content: T) -> Self {
        Self {
            given: AtomicBool::new(false),
            content: UnsafeCell::new(content),
        }
    }

    /// The content, for whoever asks first. Everybody after that gets `None`.
    #[expect(
        clippy::mut_from_ref,
        reason = "one swap reads the flag and sets it: the caller that finds it unset gets the \
                  only reference, and every caller after that gets `None`"
    )]
    pub fn take(&'static self) -> Option<&'static mut T> {
        // One step that reads the flag and sets it, so only one caller ever finds it unset. That
        // holds with any ordering. Acquire keeps what the caller does with the content behind this
        // step, and Release keeps what its thread did before in front of it. Nothing rests on
        // either today, since the content is there from the start and never comes back. They stand
        // here for a later change that fills it first or gives it back.
        //
        // `the_memory_is_given_out_once` and `one_of_many_threads_gets_it` in `tests.rs` show that
        // a second call gets nothing, the latter with eight threads at once. If this were two
        // steps, they could still pass by luck. So that it is one is for the reader to check.
        if self.given.swap(true, Ordering::AcqRel) {
            return None;
        }
        // SAFETY: only one call ever gets here, since nothing clears the flag. No other function
        // gives out a way to the content. So this is the only reference to it that is ever made.
        // It stays good, since `self` is there until the program ends and never moves.
        Some(unsafe { &mut *self.content.get() })
    }
}

/// Its name alone: a program keeps there what was typed.
impl<T> fmt::Debug for GivenOnce<T> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("GivenOnce { .. }")
    }
}
