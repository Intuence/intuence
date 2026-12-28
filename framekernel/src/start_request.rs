//! What `process_create` and `process_start` accept, as pure rules (ADR-0005 K2 to K4 and the notes
//! of 2026-12-04; TASKS item 246): the limits a creator gives a child, and the addresses and roles
//! of a start. Each rule refuses before anything is made or changed. With them is what the two calls
//! have to agree on about the child's start record: how large it can get, who pays for it, and where
//! it goes.
//!
//! What needs the objects is elsewhere: the handles' rights and types are the handle table's
//! ([`crate::handles`]), and whether the child holds its memory alone is `intuence_sync::stage`'s.
#![forbid(unsafe_code)]

use intuence_abi::Error;
use intuence_abi::start::{self, role};
use intuence_frame::sync::stage;
use intuence_frame::usercopy::{USER_END, USER_START};
use intuence_syscalls::system_kernel::types as vidl;

use crate::mapping::{PAGE, Rate, place_at_random};
use crate::quota::{LaunchPages, Limits, MemoryLimits, ObjectLimits};
use crate::runqueue::QueueError;

/// The stack pointer's alignment at a program's entry (ADR-0005 P6).
const STACK_ALIGNMENT: u64 = 16;

/// The most changes of mappings a second that a rate can name: one a nanosecond
/// (`mapping::Budget`).
const MOST_CHANGES_A_SECOND: u32 = 1_000_000_000;

/// Whether `address` is a canonical address in a process's user range.
const fn in_user_range(address: u64) -> bool {
    USER_START <= address && address < USER_END
}

/// Whether a first thread can start with these registers (K3): its entry point, its stack pointer
/// and its thread pointer, the last of which may be 0 for none.
///
/// [`Error::InvalidArgs`] for an address outside the user range, so that no such value reaches a
/// return to ring 3, and for a stack pointer that is not aligned as P6 promises the program. A
/// stack pointer at the range's end is outside it: the last page of the range holds no stack's top.
/// [`Error::NotSupported`] for a good thread pointer, since the kernel sets no FS base yet (the note
/// to K3). It comes last, so it says that everything else about the registers was good.
pub const fn registers(entry: u64, stack: u64, thread_pointer: u64) -> Result<(), Error> {
    if !in_user_range(entry)
        || !in_user_range(stack)
        || !stack.is_multiple_of(STACK_ALIGNMENT)
        || (thread_pointer != 0 && !in_user_range(thread_pointer))
    {
        return Err(Error::InvalidArgs);
    }
    if thread_pointer != 0 {
        return Err(Error::NotSupported);
    }
    Ok(())
}

/// The most handles that a start can give, by the rule of [`roles`]: one for each role that it allows.
pub const MOST_GIVEN: usize = 2;

/// Whether a start may give `handles` handles for `roles`, one role for each, in order: in this
/// version `bootstrap` and `directory`, each at most once, and each a channel (which the handle
/// table checks). The kernel itself adds the child's handles to itself and to its first thread, and
/// it alone lends the display and the keyboard and gives a program's image, so a request that names
/// one of those is refused, and so is any role this kernel does not know.
pub fn roles(handles: usize, roles: &[u32]) -> Result<(), Error> {
    if handles != roles.len() {
        return Err(Error::InvalidArgs);
    }
    let (mut bootstrap, mut directory) = (false, false);
    for &given in roles {
        let seen = match given {
            role::BOOTSTRAP => &mut bootstrap,
            role::DIRECTORY => &mut directory,
            _ => return Err(Error::InvalidArgs),
        };
        if *seen {
            return Err(Error::InvalidArgs);
        }
        *seen = true;
    }
    Ok(())
}

/// Whether a child can be made with `limits`: it may have at least its first thread, and its rate
/// of changes to its mappings is one the kernel can keep. Whether its creator can pay for them is
/// the purse's answer.
///
/// A budget that is never refilled is no rate the kernel can keep: it takes 0 a second as 1
/// (`mapping::Budget::new`), and nothing is filled in for a creator (D4, G6). With no burst either, the
/// child may change nothing, and that is allowed.
pub const fn limits(limits: &Limits) -> Result<(), Error> {
    let changes = limits.memory.changes;
    if limits.threads == 0
        || changes.per_second > MOST_CHANGES_A_SECOND
        || (changes.per_second == 0 && changes.burst != 0)
    {
        return Err(Error::InvalidArgs);
    }
    Ok(())
}

/// The limits that a `process_create` asks for (K2), if a child can be made with them ([`limits`]).
///
/// The request and the kernel's limits are both written out field by field, so a new one on either side
/// doesn't compile until somebody has decided what it means on the other. Two of the kernel's have no
/// field in the request, since no call can give them: the debug calls, and money for processes of the
/// child's own. The rights to launch and to be lent the keyboard are no limits: the kernel gives each by
/// a name of its own (`Process::let_launch`, `Process::let_keyboard`).
pub fn limits_of(asked: &vidl::ProcessLimits) -> Result<Limits, Error> {
    let vidl::ProcessLimits {
        handles,
        message_bytes,
        committed_bytes,
        channels,
        events,
        ports,
        bindings,
        bindings_per_port,
        mappings,
        change_burst,
        changes_per_second,
        threads,
    } = *asked;
    let given = Limits {
        handles: size(handles)?,
        channels: size(channels)?,
        message_bytes: size(message_bytes)?,
        debug_calls: false,
        memory: MemoryLimits {
            committed: size(committed_bytes)?,
            mappings: size(mappings)?,
            changes: Rate {
                burst: change_burst.ok_or(Error::InvalidArgs)?,
                per_second: changes_per_second.ok_or(Error::InvalidArgs)?,
            },
        },
        objects: ObjectLimits {
            events: size(events)?,
            ports: size(ports)?,
            bindings: size(bindings)?,
            bindings_per_port: size(bindings_per_port)?,
        },
        threads: size(threads)?,
        children: 0,
    };
    limits(&given)?;
    Ok(given)
}

/// One figure of a request, in the kernel's own width. Each fits on this processor, and each is there in
/// the one version that the request has.
fn size<T>(asked: Option<T>) -> Result<usize, Error>
where
    usize: TryFrom<T>,
{
    let asked = asked.ok_or(Error::InvalidArgs)?;
    usize::try_from(asked).map_err(|_| Error::InvalidArgs)
}

/// The pages of the start record of a child that a process starts: one.
///
/// It always holds the record, because a request carries neither arguments nor an environment, and one
/// page has room for as many handles as any record may have. The assertion below keeps that true. **If a
/// request ever carries either of the two, it is decided first who pays for the further pages, and in
/// which of the two calls; that decision goes to the Founder session.** The kernel's own launches carry
/// both, so they pay for the largest record and give the rest back (`launch::launch_ahead`).
pub const RECORD_PAGES: u64 = 1;

const _: () = assert!(
    (start::HEADER + start::MAX_HANDLES * start::ENTRY) as u64 <= RECORD_PAGES * PAGE,
    "one page holds a start record with every handle it may have"
);

/// The pages that a `process_create` maps or pays for ahead, besides what the child's limits cost
/// ([`Limits::child_cost`]): the page of its start record, which `process_start` maps, and
/// `system.core`'s `core_pages`, whose frames are shared. The image and the stack aren't among them:
/// the creator maps those itself, out of memory objects that it has paid for.
pub const fn paid_ahead(core_pages: u64) -> LaunchPages {
    LaunchPages {
        own: RECORD_PAGES,
        shared: core_pages,
    }
}

/// How a process starts its child (K1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// The child runs at once.
    Start,
    /// The child is put into its launcher's one place. The kernel starts it from there once it has lent
    /// it the display and the keyboard.
    Ready,
}

impl Form {
    /// How many handles the child needs room for when `given` are given to it: those, its handles to
    /// itself and to its first thread, and in the form [`Ready`](Self::Ready) the two loans. Those come
    /// later, when nobody is left to whom the kernel could say that they don't fit, so the start makes
    /// room for them. A number that can't be counted is more than any table has room for.
    #[must_use]
    pub const fn handles(self, given: usize) -> usize {
        let loans = match self {
            Self::Start => 0,
            Self::Ready => 2,
        };
        given.saturating_add(2 + loans)
    }
}

/// What a start says when the child's address space can't be closed for it (K4 (2), (5) and (6)). The
/// interface promises `invalid_args` for a process that is being started, has started or has ended, and
/// each of them comes here as [`stage::Refused::Started`]: a process that ran keeps the space it ran in.
/// So a start settles this before it asks for anything else of the child, and the scheduler's answer to
/// its thread ([`no_thread`]) never has to say it.
pub const fn not_closed(refused: stage::Refused<Error>) -> Error {
    match refused {
        stage::Refused::Started => Error::InvalidArgs,
        stage::Refused::Busy => Error::ShouldWait,
        stage::Refused::Shared(compared) => compared,
    }
}

/// What a start says when the scheduler refuses its first thread: a want of memory by that name, and a
/// place that is missing as the bound it is (the interface's `no_memory` and `limit`). The two others
/// speak of a frame that the kernel itself built wrongly and of the boot flow. No request can cause
/// them, and no thread was started, so they are `limit` too.
pub const fn no_thread(refused: QueueError) -> Error {
    match refused {
        QueueError::NoMemory => Error::NoMemory,
        QueueError::Full | QueueError::BadContext(_) | QueueError::BootContext => Error::Limit,
    }
}

/// Finds the page for a child's start record at random (C4), and keeps the place in `kept`: a start that
/// fails is tried again at the same one. `draw` gives a random number, and `take` is given a place and
/// maps the page there, as [`place_at_random`] has it.
///
/// The space keeps the page tables of a place that a start has tried, and it may have only so many. If
/// each try drew a new place, a few failed starts would use them up, and the child could never start. So
/// a new place is drawn only when something else lies at the kept one, which then costs no table there.
///
/// # Errors
///
/// As [`place_at_random`]. The place stays kept on an error of `take`.
pub fn record_place(
    kept: &mut Option<u64>,
    draw: impl FnMut() -> Option<u64>,
    mut take: impl FnMut(u64) -> Result<bool, Error>,
) -> Result<u64, Error> {
    let before = *kept;
    let mut try_at = |place| -> Result<bool, Error> {
        *kept = Some(place);
        let took = take(place)?;
        if !took {
            *kept = None;
        }
        Ok(took)
    };
    if let Some(place) = before
        && try_at(place)?
    {
        return Ok(place);
    }
    place_at_random(RECORD_PAGES, draw, try_at)
}

/// The place that stays kept ([`record_place`]) after a start that failed has taken its page out again.
/// If a processor hasn't `confirmed` that, it may still reach the lost frame by that address, with the
/// old record in it. The next start's page would lie there too, so its place is drawn anew.
pub const fn place_after_unmap(kept: Option<u64>, confirmed: bool) -> Option<u64> {
    if confirmed { kept } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mapping::{PLACE_HIGH, PLACE_LOW, PLACEMENT_TRIES};
    use core::cell::{Cell, RefCell};
    use intuence_abi::process_limits as abi;

    const GOOD: u64 = 0x0000_1234_5678_9000;

    /// Every address a check must refuse: below the range, past it, in the hole between the two
    /// halves, and in the kernel's own.
    const OUTSIDE: [u64; 9] = [
        1,
        USER_START - 1,
        USER_END,
        USER_END + PAGE,
        0x0000_8000_0000_0000,
        0x7FFF_FFFF_FFFF_FFF0,
        0xFFFF_7FFF_FFFF_FFF0,
        0xFFFF_8000_0000_0000,
        u64::MAX,
    ];

    #[test]
    fn a_good_start_is_accepted() {
        assert_eq!(registers(GOOD, GOOD, 0), Ok(()));
        // The range's own first and last addresses, and an entry at any byte.
        assert_eq!(registers(USER_START, USER_START, 0), Ok(()));
        assert_eq!(registers(USER_END - 1, USER_END - 16, 0), Ok(()));
        assert_eq!(registers(GOOD + 1, GOOD, 0), Ok(()));
    }

    #[test]
    fn an_address_outside_the_range_is_refused_for_each_register() {
        for outside in OUTSIDE {
            assert_eq!(
                registers(outside, GOOD, 0),
                Err(Error::InvalidArgs),
                "entry {outside:#x}"
            );
            assert_eq!(
                registers(GOOD, outside & !15, 0),
                Err(Error::InvalidArgs),
                "stack {:#x}",
                outside & !15
            );
            assert_eq!(
                registers(GOOD, GOOD, outside),
                Err(Error::InvalidArgs),
                "thread pointer {outside:#x}"
            );
        }
        // 0 is an answer for the thread pointer alone.
        assert_eq!(registers(0, GOOD, 0), Err(Error::InvalidArgs));
        assert_eq!(registers(GOOD, 0, 0), Err(Error::InvalidArgs));
    }

    #[test]
    fn a_stack_the_program_was_not_promised_is_refused() {
        for off in 1..16 {
            assert_eq!(registers(GOOD, GOOD + off, 0), Err(Error::InvalidArgs));
        }
        assert_eq!(registers(GOOD, GOOD + 16, 0), Ok(()));
    }

    /// The note to K3: a good thread pointer is not supported yet, and that answer never hides
    /// another fault.
    #[test]
    fn a_thread_pointer_is_not_supported_and_the_last_thing_said() {
        for good in [USER_START, GOOD, GOOD + 1, USER_END - 1] {
            assert_eq!(registers(GOOD, GOOD, good), Err(Error::NotSupported));
            assert_eq!(registers(USER_END, GOOD, good), Err(Error::InvalidArgs));
            assert_eq!(registers(GOOD, GOOD + 8, good), Err(Error::InvalidArgs));
        }
    }

    #[test]
    fn each_role_of_this_version_is_given_at_most_once() {
        let (b, d) = (role::BOOTSTRAP, role::DIRECTORY);
        let good = [&[][..], &[b], &[d], &[b, d], &[d, b]];
        for good in good {
            assert_eq!(roles(good.len(), good), Ok(()), "{good:?}");
        }
        // What the kernel makes room for in a start is the longest of them.
        assert_eq!(good.map(<[u32]>::len).iter().max(), Some(&MOST_GIVEN));
        for twice in [&[b, b][..], &[d, d], &[b, d, b], &[d, b, d]] {
            assert_eq!(
                roles(twice.len(), twice),
                Err(Error::InvalidArgs),
                "{twice:?}"
            );
        }
    }

    /// Every other value is refused, beside a good one too: the roles the kernel gives itself, the
    /// retired one, and any the enum does not have.
    #[test]
    fn every_other_role_is_refused() {
        for other in (0..=64).chain([u32::MAX, 1 << 31]) {
            if matches!(other, role::BOOTSTRAP | role::DIRECTORY) {
                continue;
            }
            assert_eq!(roles(1, &[other]), Err(Error::InvalidArgs), "{other}");
            assert_eq!(
                roles(2, &[role::BOOTSTRAP, other]),
                Err(Error::InvalidArgs),
                "{other}"
            );
        }
    }

    #[test]
    fn there_is_one_role_for_each_handle() {
        let both = [role::BOOTSTRAP, role::DIRECTORY];
        for handles in [0, 1, 3, usize::MAX] {
            assert_eq!(roles(handles, &both), Err(Error::InvalidArgs), "{handles}");
        }
        assert_eq!(roles(1, &[]), Err(Error::InvalidArgs));
    }

    #[test]
    fn a_child_has_a_thread_and_a_rate_the_kernel_can_keep() {
        let mut asked = Limits {
            handles: 0,
            channels: 0,
            message_bytes: 0,
            debug_calls: false,
            memory: MemoryLimits::NONE,
            objects: ObjectLimits::NONE,
            threads: 1,
            children: 0,
        };
        assert_eq!(limits(&asked), Ok(()), "a child that may hold nothing else");
        asked.threads = 0;
        assert_eq!(limits(&asked), Err(Error::InvalidArgs));
        asked.threads = usize::MAX;
        assert_eq!(
            limits(&asked),
            Ok(()),
            "what it costs is the purse's answer"
        );
        for (burst, per_second, good) in [
            // A budget to spend once and never again, which the kernel would refill all the same.
            (u32::MAX, 0, false),
            (1, 0, false),
            // No budget at all, and one that is refilled.
            (0, 0, true),
            (0, 1, true),
            (1, 1, true),
            (u32::MAX, 1, true),
            (u32::MAX, MOST_CHANGES_A_SECOND, true),
            (u32::MAX, MOST_CHANGES_A_SECOND + 1, false),
            (u32::MAX, u32::MAX, false),
            (0, MOST_CHANGES_A_SECOND + 1, false),
        ] {
            asked.memory.changes = Rate { burst, per_second };
            assert_eq!(
                limits(&asked).is_ok(),
                good,
                "{burst} at once, {per_second} a second"
            );
        }
    }

    /// A request as a program writes it, at the places that the ABI gives, with twelve figures of which no
    /// two are alike. The two in bytes don't fit in 32 bits.
    fn request() -> [u8; abi::SIZE as usize] {
        let mut bytes = [0; abi::SIZE as usize];
        for (at, value) in [
            (abi::SIZE_AT, abi::SIZE),
            (abi::HANDLES_AT, 101),
            (abi::CHANNELS_AT, 104),
            (abi::EVENTS_AT, 105),
            (abi::PORTS_AT, 106),
            (abi::BINDINGS_AT, 107),
            (abi::BINDINGS_PER_PORT_AT, 108),
            (abi::MAPPINGS_AT, 109),
            (abi::CHANGE_BURST_AT, 110),
            (abi::CHANGES_PER_SECOND_AT, 111),
            (abi::THREADS_AT, 112),
        ] {
            bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
        }
        for (at, value) in [
            (abi::MESSAGE_BYTES_AT, 0x1_0000_0066_u64),
            (abi::COMMITTED_BYTES_AT, 0x2_0000_0067),
        ] {
            bytes[at..at + 8].copy_from_slice(&value.to_le_bytes());
        }
        bytes
    }

    /// What the kernel makes of `bytes`.
    fn made_of(bytes: &[u8; abi::SIZE as usize]) -> Result<Limits, Error> {
        let asked = vidl::ProcessLimits::decode(bytes, abi::SIZE, vidl::VERSION.1)
            .map_err(|_| Error::InvalidArgs)?;
        limits_of(&asked)
    }

    /// Each figure reaches the limit that it names and no other, and what a request can't name is not given.
    #[test]
    fn each_figure_of_a_request_reaches_its_own_limit() {
        let wanted = Limits {
            handles: 101,
            message_bytes: 0x1_0000_0066,
            channels: 104,
            debug_calls: false,
            memory: MemoryLimits {
                committed: 0x2_0000_0067,
                mappings: 109,
                changes: Rate {
                    burst: 110,
                    per_second: 111,
                },
            },
            objects: ObjectLimits {
                events: 105,
                ports: 106,
                bindings: 107,
                bindings_per_port: 108,
            },
            threads: 112,
            children: 0,
        };
        assert_eq!(made_of(&request()), Ok(wanted));
    }

    #[test]
    fn a_request_that_no_child_can_be_made_with_is_refused() {
        let mut none = request();
        none[abi::THREADS_AT..abi::THREADS_AT + 4].fill(0);
        assert_eq!(made_of(&none), Err(Error::InvalidArgs), "no thread");
        let mut fast = request();
        let at = abi::CHANGES_PER_SECOND_AT;
        fast[at..at + 4].copy_from_slice(&(MOST_CHANGES_A_SECOND + 1).to_le_bytes());
        assert_eq!(made_of(&fast), Err(Error::InvalidArgs), "the rate");
        let mut once = request();
        once[at..at + 4].fill(0);
        assert_eq!(made_of(&once), Err(Error::InvalidArgs), "a burst, no rate");
        // The four bytes after the last field are zero, each of them.
        for at in abi::THREADS_AT + 4..abi::SIZE as usize {
            let mut dirty = request();
            dirty[at] = 1;
            assert_eq!(made_of(&dirty), Err(Error::InvalidArgs), "byte {at}");
        }
    }

    /// With 0 for every kind but its one thread, a child holds none of them (G6).
    #[test]
    fn nothing_is_filled_in_for_a_request() {
        let mut bytes = [0; abi::SIZE as usize];
        bytes[abi::SIZE_AT..abi::SIZE_AT + 4].copy_from_slice(&abi::SIZE.to_le_bytes());
        bytes[abi::THREADS_AT] = 1;
        let given = made_of(&bytes).unwrap();
        assert_eq!((given.handles, given.channels, given.threads), (0, 0, 1));
        assert_eq!(given.message_bytes, 0);
        assert_eq!(given.objects, ObjectLimits::NONE);
        assert_eq!((given.memory.committed, given.memory.mappings), (0, 0));
        assert_eq!(given.memory.changes.burst, 0);
        assert!(!given.debug_calls);
        assert_eq!(given.children, 0);
    }

    /// The largest record a start can write is one page's, by the record's own size and not by the sum
    /// in the assertion.
    #[test]
    fn a_start_record_fits_in_the_page_that_was_paid_for() {
        let largest = start::size_of(start::MAX_HANDLES, &[], &[]).unwrap();
        assert!(largest as u64 <= RECORD_PAGES * PAGE);
        let given = [role::BOOTSTRAP, role::DIRECTORY].len();
        assert!(Form::Ready.handles(given) <= start::MAX_HANDLES);
    }

    /// `process_create` pays for the record's page as one of the child's own, and for `system.core`'s as
    /// shared ones.
    #[test]
    fn a_child_s_creator_pays_ahead_for_its_record_and_its_core() {
        for core in [0, 1, 7] {
            let pages = LaunchPages {
                own: 1,
                shared: core,
            };
            assert_eq!(paid_ahead(core), pages);
        }
    }

    #[test]
    fn a_start_makes_room_for_all_that_the_child_will_hold() {
        for given in 0..=2 {
            assert_eq!(Form::Start.handles(given), given + 2, "itself, its thread");
            assert_eq!(Form::Ready.handles(given), given + 4, "and the two loans");
        }
        for form in [Form::Start, Form::Ready] {
            assert_eq!(form.handles(usize::MAX), usize::MAX, "no table has it");
        }
    }

    /// A program must never read "limit" for a child that runs or has ended: it would try again for ever.
    #[test]
    fn a_process_that_has_started_is_no_bound_that_was_reached() {
        assert_eq!(not_closed(stage::Refused::Started), Error::InvalidArgs);
        assert_eq!(not_closed(stage::Refused::Busy), Error::ShouldWait);
        for compared in [Error::InvalidArgs, Error::NoMemory] {
            assert_eq!(not_closed(stage::Refused::Shared(compared)), compared);
        }
    }

    /// The two answers that a program can tell apart, and has to: it can try again after one of them.
    #[test]
    fn a_thread_without_memory_and_one_without_a_place_are_told_apart() {
        assert_eq!(no_thread(QueueError::NoMemory), Error::NoMemory);
        assert_eq!(no_thread(QueueError::Full), Error::Limit);
        assert_eq!(no_thread(QueueError::BadContext(8)), Error::Limit);
        assert_eq!(no_thread(QueueError::BootContext), Error::Limit);
    }

    /// Any number of failed starts try one place, which is drawn once.
    #[test]
    fn a_child_s_record_keeps_its_place_until_something_lies_there() {
        let draws = Cell::new(0);
        let draw = || {
            draws.set(draws.get() + 1);
            Some(draws.get() * 1000)
        };
        let mut kept = None;
        let first = record_place(&mut kept, draw, |_| Ok(true)).unwrap();
        assert!((PLACE_LOW..PLACE_HIGH).contains(&first) && first.is_multiple_of(PAGE));
        for _ in 0..12 {
            assert_eq!(record_place(&mut kept, draw, |_| Ok(true)), Ok(first));
        }
        assert_eq!((draws.get(), kept), (1, Some(first)));
        // The page can't be mapped for another reason: the next start tries there again.
        let refused = record_place(&mut kept, draw, |_| Err(Error::NoMemory));
        assert_eq!(refused, Err(Error::NoMemory));
        assert_eq!((draws.get(), kept), (1, Some(first)));
        // Its creator maps something there: the next one that is free is kept.
        let second = record_place(&mut kept, draw, |at| Ok(at != first)).unwrap();
        assert_ne!(second, first);
        assert_eq!((draws.get(), kept), (2, Some(second)));
    }

    /// An address by which a processor may still reach the old record gets no new one.
    #[test]
    fn a_place_whose_unmap_nobody_confirmed_is_not_used_again() {
        let mut random = 0;
        let mut draw = || {
            random += 1;
            Some(random)
        };
        let mut kept = None;
        let first = record_place(&mut kept, &mut draw, |_| Ok(true)).unwrap();
        kept = place_after_unmap(kept, true);
        assert_eq!(
            record_place(&mut kept, &mut draw, |_| Ok(true)),
            Ok(first),
            "every processor has confirmed the unmap"
        );
        kept = place_after_unmap(kept, false);
        assert_eq!(kept, None);
        let second = record_place(&mut kept, &mut draw, |_| Ok(true)).unwrap();
        assert_ne!(second, first);
        assert_eq!(kept, Some(second));
    }

    /// A child's first start keeps its place too if it fails there.
    #[test]
    fn a_place_whose_page_could_not_be_mapped_is_kept_from_the_first() {
        let mut kept = None;
        let refused = record_place(&mut kept, || Some(5), |_| Err(Error::Limit));
        assert_eq!(refused, Err(Error::Limit));
        assert_eq!(kept, crate::mapping::place(5, 1));
    }

    /// The kept place and eight more, and then the start is refused with nothing kept.
    #[test]
    fn a_start_gives_up_after_eight_new_places() {
        let kept_before = crate::mapping::place(0, 1);
        let mut kept = kept_before;
        let mut random = 0;
        let tried = RefCell::new(Vec::new());
        let refused = record_place(
            &mut kept,
            || {
                random += 1;
                Some(random)
            },
            |at| {
                tried.borrow_mut().push(Some(at));
                Ok(false)
            },
        );
        assert_eq!((refused, kept), (Err(Error::Limit), None));
        let wanted: Vec<_> = (0..=u64::from(PLACEMENT_TRIES))
            .map(|random| crate::mapping::place(random, 1))
            .collect();
        assert_eq!(tried.take(), wanted);
        // Without a generator there is no place, and none that could be foretold.
        let refused = record_place(&mut kept, || None, |_| Ok(true));
        assert_eq!((refused, kept), (Err(Error::NotSupported), None));
    }
}
