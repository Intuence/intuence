//! What the program and the service may hold, and the most that a program may need.

/// Bytes in a page.
pub const PAGE: u64 = 4096;

/// What a process may hold, in the fields and the order of `system.kernel`'s `process_limits`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Entries in its handle table.
    pub handles: u32,
    /// Bytes in messages that it has sent and nobody has read.
    pub message_bytes: u64,
    /// Bytes of the memory objects that it creates.
    pub committed_bytes: u64,
    /// Channels that it creates.
    pub channels: u32,
    /// Events that it creates.
    pub events: u32,
    /// Ports that it creates.
    pub ports: u32,
    /// Bindings that it makes.
    pub bindings: u32,
    /// Bindings armed at once on one port of its own.
    pub bindings_per_port: u32,
    /// Mappings in its address space.
    pub mappings: u32,
    /// Units that it can spend at once on unmapping and on changing what a mapping allows.
    pub change_burst: u32,
    /// Units that it regains each second.
    pub changes_per_second: u32,
    /// Threads.
    pub threads: u32,
}

impl Limits {
    /// One thread and nothing else.
    const LEAST: Self = Self {
        handles: 0,
        message_bytes: 0,
        committed_bytes: 0,
        channels: 0,
        events: 0,
        ports: 0,
        bindings: 0,
        bindings_per_port: 0,
        mappings: 0,
        change_burst: 0,
        changes_per_second: 0,
        threads: 1,
    };
}

/// The program that the service starts.
///
/// - **Four handles:** itself, its thread, the screen and the keyboard.
/// - **Eight mappings:** six that the service makes, the screen, and one spare, for a segment more
///   from the linker. The spare gives a program nothing: it has nothing else to map.
pub const PROGRAM: Limits = Limits {
    handles: 4,
    mappings: 8,
    ..Limits::LEAST
};

/// The service itself.
///
/// - **Five handles:** itself, its thread, the image, the program, and one object at a time.
/// - **Three mappings:** the first page of the file, the whole file, and the part that it fills. The
///   first page is unmapped before the others are made, so one is spare.
/// - **Memory:** all that it makes for a program at most, and 91 pages of room.
/// - **48 units for unmapping.** The planner works out what a program's start can cost at the most and
///   refuses a program above this, so the build finds it, and in the service `should_wait` is a failure
///   like any other. A program that needs more is a reason to look at this figure again. Letting a
///   build pass is none. The one unit a second is the least that a budget may have.
///
/// Its purse for the program is not here. It is what one program costs, and the kernel alone knows
/// that.
pub const SERVICE: Limits = Limits {
    handles: 5,
    mappings: 3,
    committed_bytes: 1408 * PAGE,
    change_burst: 48,
    changes_per_second: 1,
    ..Limits::LEAST
};

/// The most pages that a program's writable segments may have together, zeros included: 5 MiB.
pub const MAX_WRITABLE_PAGES: u64 = 1280;
/// The most pages that its stack may have.
pub const MAX_STACK_PAGES: u64 = 32;
/// The most pages that its segments that are read-only after relocation may have together.
pub const MAX_RELRO_PAGES: u64 = 4;
/// The most pages of read-only segments that are copied, since the file has something else on them
/// too, or has too little.
pub const MAX_COPIED_PAGES: u64 = 1;

/// The most page tables that a process may have (`intuence_frame::userspace::MAX_TABLES`).
pub const MAX_PAGE_TABLES: u64 = 32;
/// How many of them are kept for the screen, which the program maps itself. A screen of 1,280 by 800
/// is 1,000 pages. Wherever they come to lie, they need three tables of the last level at the most,
/// and two of each of the two levels above it. That holds up to 1,025 pages: a screen whose lines
/// have a long tail can need one table more, and then the kernel may refuse the program's own map.
pub const SCREEN_PAGE_TABLES: u64 = 7;

/// How many pages `system.core` has in a process. The kernel maps it at a random place.
pub const CORE_PAGES: u64 = 1;
/// How many pages the program's start record has. The kernel maps it at a random place.
pub const RECORD_PAGES: u64 = 1;

/// The lowest address at which the service puts anything of a program: clear of the low pages, where
/// a null pointer and a small offset land.
pub const LOWEST: u64 = 0x1000_0000;
/// One past the last address of the user half (`intuence_frame::usercopy::USER_END`).
pub const USER_END: u64 = 0x7FFF_FFFF_F000;

/// How often the service draws a place at most, for the program and for its stack each.
pub const MAX_PLACE_DRAWS: u32 = 8;

/// How many pages the kernel takes out in one round when it unmaps
/// (`framekernel::mapping::PAGES_PER_SHOOTDOWN`).
pub const PAGES_PER_ROUND: u64 = 128;

// The service can make all that a program may need.
const _: () = assert!(
    (MAX_WRITABLE_PAGES + MAX_STACK_PAGES + MAX_RELRO_PAGES + MAX_COPIED_PAGES) * PAGE
        <= SERVICE.committed_bytes
);

#[cfg(test)]
mod tests {
    use super::*;

    /// The second hand (TASKS item 247's plan, section 6). No constant of this module is used here.
    #[test]
    fn the_program_s_limits_are_these() {
        let Limits {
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
        } = PROGRAM;
        assert_eq!((handles, mappings, threads), (4, 8, 1));
        assert_eq!((message_bytes, committed_bytes), (0, 0));
        assert_eq!((channels, events, ports), (0, 0, 0));
        assert_eq!((bindings, bindings_per_port), (0, 0));
        assert_eq!((change_burst, changes_per_second), (0, 0));
    }

    #[test]
    fn the_service_s_limits_are_these() {
        let Limits {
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
        } = SERVICE;
        assert_eq!((handles, mappings, threads), (5, 3, 1));
        assert_eq!((message_bytes, committed_bytes), (0, 5_767_168));
        assert_eq!((channels, events, ports), (0, 0, 0));
        assert_eq!((bindings, bindings_per_port), (0, 0));
        assert_eq!((change_burst, changes_per_second), (48, 1));
    }

    #[test]
    fn a_program_may_need_this_much_at_most() {
        assert_eq!(MAX_WRITABLE_PAGES, 1280);
        assert_eq!(MAX_STACK_PAGES, 32);
        assert_eq!(MAX_RELRO_PAGES, 4);
        assert_eq!(MAX_COPIED_PAGES, 1);
        assert_eq!((MAX_PAGE_TABLES, SCREEN_PAGE_TABLES), (32, 7));
        assert_eq!((CORE_PAGES, RECORD_PAGES), (1, 1));
        assert_eq!((LOWEST, USER_END), (268_435_456, 140_737_488_351_232));
        assert_eq!((MAX_PLACE_DRAWS, PAGES_PER_ROUND), (8, 128));
    }
}
