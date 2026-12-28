//! A value that is set once and then only read, from any processor, without a lock.
//!
//! Interrupt and exception paths read these: they must never wait on a lock that a processor
//! it interrupted may hold. So a reader sees either the finished value or nothing at all.
//!
//! The value goes with its cell: a cell inside an object drops what it holds when the object goes.
//! A `static` one never goes, and neither does its value.

use core::cell::UnsafeCell;
use core::mem::MaybeUninit;
use core::sync::atomic::{AtomicU8, Ordering};

const EMPTY: u8 = 0;
const WRITING: u8 = 1;
const READY: u8 = 2;

/// A cell written at most once. Readers that find it unset see `None`; once [`set`] has
/// returned, every reader sees the value, on every processor.
///
/// [`set`]: SetOnce::set
#[derive(Debug)]
pub struct SetOnce<T> {
    state: AtomicU8,
    value: UnsafeCell<MaybeUninit<T>>,
}

// SAFETY: the value is written by the one caller of `set` that wins the `EMPTY` to `WRITING`
// transition, before `READY` is published, and never again; after that it is only read, through
// shared references, which needs `T: Sync` (and `Send`, because whichever processor reads it may
// not be the one that wrote it).
unsafe impl<T: Send + Sync> Sync for SetOnce<T> {}

impl<T> SetOnce<T> {
    /// An empty cell.
    pub const fn new() -> Self {
        Self {
            state: AtomicU8::new(EMPTY),
            value: UnsafeCell::new(MaybeUninit::uninit()),
        }
    }

    /// Stores `value`, or gives it back if the cell was already set (or is being set).
    pub fn set(&self, value: T) -> Result<(), T> {
        if self
            .state
            .compare_exchange(EMPTY, WRITING, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            return Err(value);
        }
        // SAFETY: this caller alone won the EMPTY to WRITING transition, so nothing else writes
        // `value`, and no reader looks at it before READY is published below.
        unsafe { (*self.value.get()).write(value) };
        self.state.store(READY, Ordering::Release);
        Ok(())
    }

    /// The value, if it has been set.
    pub fn get(&self) -> Option<&T> {
        if self.state.load(Ordering::Acquire) != READY {
            return None;
        }
        // SAFETY: READY was published after the value was written and nothing writes it again,
        // so this shared reference aliases no mutation; the Acquire load above orders the
        // value's initialization before this read.
        let slot = unsafe { &*self.value.get() };
        // SAFETY: as above: READY means `set` finished writing a valid `T`.
        Some(unsafe { slot.assume_init_ref() })
    }
}

impl<T> Default for SetOnce<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Drop for SetOnce<T> {
    /// Drops the value, if there is one.
    fn drop(&mut self) {
        if *self.state.get_mut() != READY {
            return;
        }
        // SAFETY: READY means `set` finished writing a valid `T`. Any other state is EMPTY here, and
        // never WRITING with a value half made: `set` holds a shared reference to the cell for as
        // long as it writes, and the write can't panic, so nobody drops the cell meanwhile.
        // `&mut self` says that no reference to the value is left, and the cell goes now, so the
        // value is dropped once and never read again.
        unsafe { self.value.get_mut().assume_init_drop() };
    }
}

#[cfg(test)]
mod tests {
    use core::sync::atomic::AtomicU32;

    use super::*;

    #[test]
    fn empty_until_set_and_set_only_once() {
        let cell = SetOnce::new();
        assert_eq!(cell.get(), None);
        assert_eq!(cell.set(1), Ok(()));
        assert_eq!(cell.get(), Some(&1));
        assert_eq!(cell.set(2), Err(2));
        assert_eq!(cell.get(), Some(&1));
    }

    #[test]
    fn set_from_many_threads_stores_exactly_one_value() {
        let cell = SetOnce::new();
        let wins: u32 = std::thread::scope(|s| {
            let handles: Vec<_> = (0..8u32)
                .map(|i| {
                    s.spawn({
                        let cell = &cell;
                        move || cell.set(i).map_or(0, |()| 1)
                    })
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).sum()
        });
        assert_eq!(wins, 1);
        let value = *cell.get().expect("someone set it");
        assert!(value < 8);
    }

    /// Counts how often a value of it is dropped.
    struct Counted<'a>(&'a AtomicU32);

    impl Drop for Counted<'_> {
        fn drop(&mut self) {
            self.0.fetch_add(1, Ordering::Relaxed);
        }
    }

    #[test]
    fn a_cell_that_goes_drops_its_value_once() {
        let (first, second) = (AtomicU32::new(0), AtomicU32::new(0));
        let drops = || {
            (
                first.load(Ordering::Relaxed),
                second.load(Ordering::Relaxed),
            )
        };

        // An empty one has nothing to drop.
        drop(SetOnce::<Counted<'_>>::new());
        assert_eq!(drops(), (0, 0));

        let cell = SetOnce::new();
        assert!(cell.set(Counted(&first)).is_ok());
        assert!(cell.get().is_some());
        assert_eq!(drops(), (0, 0));
        drop(cell);
        assert_eq!(drops(), (1, 0));

        // A refused value is its caller's, so the cell drops only the one that it kept.
        let cell = SetOnce::new();
        assert!(cell.set(Counted(&first)).is_ok());
        let refused = cell.set(Counted(&second));
        assert!(refused.is_err());
        assert_eq!(drops(), (1, 0));
        drop(refused);
        assert_eq!(drops(), (1, 1));
        drop(cell);
        assert_eq!(drops(), (2, 1));
    }
}
