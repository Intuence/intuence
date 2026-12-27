//! What `process_create` and `process_start` accept, as pure rules (ADR-0005 K2 to K4 and the notes
//! of 2026-12-04; TASKS item 246): the limits a creator gives a child, and the addresses and roles
//! of a start. Each rule refuses before anything is made or changed.
//!
//! What needs the objects is elsewhere: the handles' rights and types are the handle table's
//! ([`crate::handles`]), and whether the child holds its memory alone is `intuence_sync::stage`'s.
#![forbid(unsafe_code)]

use intuence_abi::{Error, start::role};
use intuence_frame::usercopy::{USER_END, USER_START};

use crate::quota::Limits;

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
pub const fn limits(limits: &Limits) -> Result<(), Error> {
    if limits.threads == 0 || limits.memory.changes.per_second > MOST_CHANGES_A_SECOND {
        return Err(Error::InvalidArgs);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mapping::{PAGE, Rate};
    use crate::quota::{MemoryLimits, ObjectLimits};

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
        for good in [&[][..], &[b], &[d], &[b, d], &[d, b]] {
            assert_eq!(roles(good.len(), good), Ok(()), "{good:?}");
        }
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
            keyboard: false,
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
        for (per_second, good) in [
            (0, true),
            (MOST_CHANGES_A_SECOND, true),
            (MOST_CHANGES_A_SECOND + 1, false),
            (u32::MAX, false),
        ] {
            asked.memory.changes = Rate {
                burst: u32::MAX,
                per_second,
            };
            assert_eq!(limits(&asked).is_ok(), good, "{per_second}");
        }
    }
}
