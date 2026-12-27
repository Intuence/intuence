//! What a stop's report shows, before the mark and after it (ADR-0021 Amendment 2, P6; TASKS item 420). No boot sends a
//! machine check while a program runs, so these tests alone show what becomes of an RIP or an RSP that is not the
//! kernel's.

use super::*;
use crate::paging::layout::{
    Bases, DIRECT_MAP_WINDOW, DIRECT_MAP_WINDOW_END, FRAMEBUFFER_WINDOW, KERNEL_WINDOW,
    STACK_WINDOW, STACK_WINDOW_SIZE, USER_END, stack_region_base, tell,
};

/// Bases as a boot draws them, none of them its window's start.
const BASES: Bases = Bases {
    image: KERNEL_WINDOW + 0x60_0000,
    direct_map: DIRECT_MAP_WINDOW + (7 << 30),
    stack_region: stack_region_base(0x1234_5678),
};

/// Eight letters, as a program that copies text has them in a register.
const LETTERS: u64 = u64::from_le_bytes(*b"a letter");

/// Addresses in the kernel's windows: in the middle of each, and its first and its last.
const KERNELS: [u64; 9] = [
    BASES.image + 0x1f20,
    KERNEL_WINDOW,
    u64::MAX,
    BASES.stack_region + 0x1_fff8,
    STACK_WINDOW,
    STACK_WINDOW + STACK_WINDOW_SIZE - 1,
    BASES.direct_map + 0x7e5_0000,
    DIRECT_MAP_WINDOW,
    DIRECT_MAP_WINDOW_END - 1,
];

/// Numbers in none of them: letters, a program's own addresses, the devices' windows, which begin where the stacks' ends,
/// and the last number before each of the other two.
const OTHERS: [u64; 10] = [
    LETTERS,
    LETTERS.swap_bytes(),
    // Letters in one half, and one letter.
    u32::from_le_bytes(*b"text") as u64,
    b'a' as u64,
    0,
    0x40_0000,
    USER_END - 1,
    DIRECT_MAP_WINDOW - 1,
    FRAMEBUFFER_WINDOW,
    KERNEL_WINDOW - 1,
];

fn told(number: u64) -> Shown {
    Shown(tell(number, &BASES))
}

/// From the mark on a general register is never shown: not letters, and not an address of the kernel's own either. A
/// report that left out only what is no address would show that one.
#[test]
fn no_register_is_shown_from_the_mark_on() {
    for number in KERNELS.into_iter().chain(OTHERS) {
        assert_eq!(
            register(told(number), true).to_string(),
            "not shown",
            "{number:#x}"
        );
    }
}

/// RIP, RSP and a backtrace's address are shown from the mark on if they are the kernel's, as in every report, and no
/// other number is, letters in RSP among them.
#[test]
fn an_address_is_shown_from_the_mark_on_only_in_the_kernels_windows() {
    for number in KERNELS {
        let told = told(number);
        assert_eq!(
            address(told, true).to_string(),
            told.to_string(),
            "{number:#x}"
        );
    }
    for number in OTHERS {
        assert_eq!(
            address(told(number), true).to_string(),
            "not shown",
            "{number:#x}"
        );
    }
}

/// Before the mark a report shows what it always did, letters too: the boots that look for them after the mark have
/// their control in one that finds them before it.
#[test]
fn before_the_mark_every_number_is_shown() {
    for number in KERNELS.into_iter().chain(OTHERS) {
        let told = told(number);
        for reported in [register(told, false), address(told, false)] {
            assert_eq!(reported.to_string(), told.to_string(), "{number:#x}");
        }
    }
    assert_eq!(
        register(told(LETTERS), false).to_string(),
        format!("{LETTERS:#x}")
    );
}

/// The mark is not set when a boot begins, and once it is set it stays, however often it is set again. The one test that
/// touches it: the others give the answer themselves.
#[test]
fn the_mark_is_set_once_and_stays() {
    assert!(!marked());
    for _ in 0..3 {
        typed_text_from_here();
        assert!(marked());
    }
}
