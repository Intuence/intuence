//! What the service knows of its one program: a block of 632 bytes that the build writes into it.
//!
//! | Bytes | What |
//! |---|---|
//! | 0 to 15 | [`MARK`], by which the build finds the block |
//! | 16 to 79 | The content digest of the program's file |
//! | 80 to 111 | The release fingerprint of the `system.core` that its imports were bound against |
//! | 112 to 119 | How many import slots there are |
//! | 120 to 631 | 32 slots of 16 bytes: where the slot is, and where the export is |
//!
//! Every number is little-endian, and what isn't used is zero. An EXE has no section for its imports
//! yet (VNBF errata EX3), so the build carries the slots here.

use crate::PlanError;
use vnbf_format::{Error, Header, KnownError};

/// The block's first bytes: drawn at random, once, so that nothing else in a kernel has them.
///
/// The service doesn't compare them, and holds them once, in its block. The build looks for exactly
/// one place that has them, so a second use in the service would make the build refuse the kernel.
pub const MARK: [u8; 16] = [
    0xD5, 0x45, 0x94, 0x1A, 0x94, 0xB0, 0xA5, 0xB2, 0x7C, 0x5C, 0x78, 0xFA, 0x8D, 0xDD, 0x12, 0x1E,
];

/// The most import slots that a program may have.
pub const MAX_SLOTS: usize = 32;

/// How many bytes the block has.
pub const SIZE: usize = 632;

/// The block as the service is compiled with it: the mark, and nothing known.
pub const EMPTY: [u8; SIZE] = {
    let mut block = [0; SIZE];
    if let Some(mark) = block.first_chunk_mut::<16>() {
        *mark = MARK;
    }
    block
};

/// An import slot: eight bytes of the program that get the address of an export.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot {
    /// Where they are, from the program's base.
    pub at: u64,
    /// Where the export is, from the base of `system.core`.
    pub export: u64,
}

const NO_SLOT: Slot = Slot { at: 0, export: 0 };

/// Why a block is refused. None of them is about the program's file: they are faults of the build.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnownFault {
    /// Nobody has written it: its digest is zero.
    Empty,
    /// It says that it has more slots than it has room for.
    Count(u64),
    /// A slot that it doesn't count isn't zero.
    Unused,
}

/// What is known of the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Known {
    /// The content digest of its file.
    pub digest: [u8; 64],
    /// The release fingerprint of the `system.core` that its imports were bound against.
    pub core: [u8; 32],
    slots: [Slot; MAX_SLOTS],
    count: usize,
}

impl Known {
    /// For the build: a program with this digest, bound against this `system.core`, with these
    /// import slots. `None` if there are more than [`MAX_SLOTS`]. Nothing else is checked here:
    /// [`crate::Plan::new`] holds the slots against the file.
    pub fn new(digest: [u8; 64], core: [u8; 32], slots: &[Slot]) -> Option<Self> {
        if slots.len() > MAX_SLOTS {
            return None;
        }
        let mut all = [NO_SLOT; MAX_SLOTS];
        for (to, from) in all.iter_mut().zip(slots) {
            *to = *from;
        }
        Some(Self {
            digest,
            core,
            slots: all,
            count: slots.len(),
        })
    }

    /// Reads a block.
    ///
    /// **It doesn't look at the mark.** Then the service would hold those bytes twice.
    ///
    /// # Errors
    ///
    /// [`KnownFault`].
    pub fn read(block: &[u8; SIZE]) -> Result<Self, KnownFault> {
        // Every length is a constant, and their sum is `SIZE`, so no `take` can fail.
        let mut rest: &[u8] = block;
        let empty = KnownFault::Empty;
        let _mark = take::<16>(&mut rest).ok_or(empty)?;
        let digest = take::<64>(&mut rest).ok_or(empty)?;
        let core = take::<32>(&mut rest).ok_or(empty)?;
        let count = u64::from_le_bytes(take(&mut rest).ok_or(empty)?);
        if digest.iter().all(|byte| *byte == 0) {
            return Err(empty);
        }
        let used = usize::try_from(count)
            .ok()
            .filter(|used| *used <= MAX_SLOTS)
            .ok_or(KnownFault::Count(count))?;
        let mut slots = [NO_SLOT; MAX_SLOTS];
        // `enumerate` would bring a check of its count, and with it a panic.
        for (slot, i) in slots.iter_mut().zip(0..MAX_SLOTS) {
            slot.at = u64::from_le_bytes(take(&mut rest).ok_or(empty)?);
            slot.export = u64::from_le_bytes(take(&mut rest).ok_or(empty)?);
            if i >= used && *slot != NO_SLOT {
                return Err(KnownFault::Unused);
            }
        }
        Ok(Self {
            digest,
            core,
            slots,
            count: used,
        })
    }

    /// For the build: the block that [`read`](Self::read) makes this of.
    pub fn write(&self) -> [u8; SIZE] {
        let mut block = EMPTY;
        let mut rest: &mut [u8] = &mut block;
        put(&mut rest, MARK);
        put(&mut rest, self.digest);
        put(&mut rest, self.core);
        put(&mut rest, (self.count as u64).to_le_bytes());
        for slot in &self.slots {
            put(&mut rest, slot.at.to_le_bytes());
            put(&mut rest, slot.export.to_le_bytes());
        }
        block
    }

    /// Its import slots.
    pub fn slots(&self) -> &[Slot] {
        self.slots.get(..self.count).unwrap_or(&[])
    }

    /// How long the program's file is, by `first`, its first 128 bytes: how much of it has to be
    /// mapped. The digest is compared before anything else is read.
    ///
    /// The digest doesn't cover the length (VNBF §4.5), so this is a claim. [`crate::Plan::new`]
    /// takes no file of another length than its header says.
    ///
    /// # Errors
    ///
    /// [`PlanError::Another`] and [`PlanError::Image`], as [`crate::Plan::new`] gives them for a file
    /// that begins like this.
    pub fn file_length(&self, first: &[u8; 128]) -> Result<u64, PlanError> {
        self.header(first)?
            .signed_file_len()
            .ok_or(PlanError::Image(Error::UnsignedNotAllowed))
    }

    /// The header in `first`, if the file is this program's.
    pub(crate) fn header(&self, first: &[u8; 128]) -> Result<Header, PlanError> {
        Header::parse_known(first, &self.digest).map_err(|error| match error {
            KnownError::Another => PlanError::Another,
            KnownError::Header(error) => PlanError::Image(error),
        })
    }
}

/// The next `N` bytes of `rest`, which then starts behind them.
fn take<const N: usize>(rest: &mut &[u8]) -> Option<[u8; N]> {
    let (head, tail) = rest.split_first_chunk::<N>()?;
    *rest = tail;
    Some(*head)
}

/// Writes `bytes` at the beginning of `rest`, which then starts behind them.
fn put<const N: usize>(rest: &mut &mut [u8], bytes: [u8; N]) {
    if let Some((head, tail)) = core::mem::take(rest).split_first_chunk_mut::<N>() {
        *head = bytes;
        *rest = tail;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slots(count: u64) -> Vec<Slot> {
        (0..count)
            .map(|i| Slot {
                at: 0x2000 + 8 * i,
                export: 0x100 + 16 * i,
            })
            .collect()
    }

    fn known(count: u64) -> Known {
        let digest = core::array::from_fn(|i| i as u8);
        Known::new(digest, [0xC0; 32], &slots(count)).unwrap()
    }

    #[test]
    fn a_block_reads_as_what_was_written() {
        for count in 0..=32 {
            let known = known(count);
            assert_eq!(known.slots(), slots(count));
            assert_eq!(Known::read(&known.write()), Ok(known));
        }
        assert_eq!(Known::new([1; 64], [0; 32], &slots(33)), None);
    }

    /// The places are written out: the build's script finds the rows by them.
    #[test]
    fn each_field_is_at_its_place() {
        let block = known(2).write();
        assert_eq!(block.len(), 632);
        assert_eq!(block[..16], MARK);
        assert_eq!(block[16], 0);
        assert_eq!(block[79], 63);
        assert_eq!(block[80..112], [0xC0; 32]);
        assert_eq!(block[112..120], [2, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(block[120..128], [0, 0x20, 0, 0, 0, 0, 0, 0]);
        assert_eq!(block[128..136], [0, 1, 0, 0, 0, 0, 0, 0]);
        assert_eq!(block[136..144], [8, 0x20, 0, 0, 0, 0, 0, 0]);
        assert_eq!(block[144..152], [0x10, 1, 0, 0, 0, 0, 0, 0]);
        assert!(block[152..].iter().all(|b| *b == 0));
    }

    #[test]
    fn a_block_that_nobody_wrote_is_refused() {
        assert_eq!(EMPTY[..16], MARK);
        assert!(EMPTY[16..].iter().all(|b| *b == 0));
        assert_eq!(Known::read(&EMPTY), Err(KnownFault::Empty));
        // One bit of the digest anywhere is a digest.
        for bit in 0..512 {
            let mut block = EMPTY;
            block[16 + bit / 8] = 1 << (bit % 8);
            assert!(Known::read(&block).is_ok(), "{bit}");
        }
        // Whatever else it says, without a digest it is empty.
        let mut block = known(3).write();
        block[16..80].fill(0);
        assert_eq!(Known::read(&block), Err(KnownFault::Empty));
    }

    #[test]
    fn a_count_past_the_room_is_refused() {
        let mut block = known(32).write();
        for count in [33, 256, 1 << 32, u64::MAX] {
            block[112..120].copy_from_slice(&count.to_le_bytes());
            assert_eq!(Known::read(&block), Err(KnownFault::Count(count)));
        }
    }

    #[test]
    fn a_byte_behind_the_last_slot_is_refused() {
        let good = known(5).write();
        for at in 120 + 5 * 16..SIZE {
            let mut block = good;
            block[at] = 1;
            assert_eq!(Known::read(&block), Err(KnownFault::Unused), "{at}");
        }
    }

    /// The service's own block is the one place that has the mark, so nobody compares it.
    #[test]
    fn the_mark_is_not_looked_at() {
        let known = known(1);
        let mut block = known.write();
        block[..16].fill(0xAA);
        assert_eq!(Known::read(&block), Ok(known));
    }
}
