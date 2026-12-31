//! A program that the Loader Service starts from its file (VNBF §8.3; TASKS item 247): a boot proof that
//! the boot medium has, and that the kernel judges by the number it ends with
//! (`framekernel/src/first_file.rs`).
//!
//! It has no channel, no argument, no developer's call and nothing on loan, as a program has that is
//! started from a file and hasn't been given anything. So it looks at itself, and at nothing else. Each
//! [`Check`] is one thing that the service, or the kernel behind it, has to have done.
//!
//! It ends with [`RIGHT`] if everything was as it should be. Otherwise its number is [`WRONG`] and a bit for
//! each check that failed. Both numbers are a contract with the proof, which keeps its own copy.
//!
//! **What it can't see:** what lies in its memory that it doesn't know of, and what it could write to and
//! shouldn't. The kernel looks at that before it lets the program run.
#![no_std]
#![no_main]
#![deny(unsafe_code)]

use core::hint::black_box;
use core::ptr;
use core::sync::atomic::{AtomicPtr, AtomicU64, Ordering::Relaxed};

use intuence_abi::start::role;
use intuence_kernel_client::system_kernel::kernel::client;
use intuence_rt::Start;

intuence_rt::main!(main);

/// Everything was as it should be.
const RIGHT: u64 = 0x4649_4C45;
/// Something wasn't: the low 32 bits say what.
const WRONG: u64 = 0x5752_4F4E << 32;

/// What it looks at.
#[derive(Clone, Copy)]
enum Check {
    /// Its start record names itself and its thread, and has nothing else.
    Record = 1 << 0,
    /// Constant pointers, which are read-only after relocation, lead to the words they name.
    Constants = 1 << 1,
    /// A pointer among its variables, which is relocated too, leads to its neighbour.
    Pointer = 1 << 2,
    /// The variables begin with what the file has for them, over more than a page.
    Contents = 1 << 3,
    /// What has no contents in the file is zero, over more than a page.
    Zeros = 1 << 4,
    /// Variables of both kinds can be written, and keep what was written.
    Writable = 1 << 5,
    /// The stack has the pages that its image asks for, but for the few that are in use already.
    Stack = 1 << 6,
    /// An import slot leads to the entry point that it was bound to.
    Import = 1 << 7,
    /// Its code goes on over the edge of a page: each step of one chain, longer than a page, is run.
    Code = 1 << 8,
}

/// Words behind pointers that the compiler can't work out: the linker leaves a relocation for each.
static WORDS: [&str; 3] = ["read", "only", "data"];

/// How many numbers [`FILLED`] and [`EMPTY`] have: a page and a half.
const NUMBERS: usize = 768;

/// Variables with contents, which are in the file.
static FILLED: [AtomicU64; NUMBERS] = {
    let mut all = [const { AtomicU64::new(0) }; NUMBERS];
    let mut i = 0;
    while i < NUMBERS {
        all[i] = AtomicU64::new(number(i));
        i += 1;
    }
    all
};

/// Variables without, which aren't.
static EMPTY: [AtomicU64; NUMBERS] = [const { AtomicU64::new(0) }; NUMBERS];

/// A variable that points to another one.
static POINTER: AtomicPtr<AtomicU64> = AtomicPtr::new((&raw const FILLED[1]).cast_mut());

/// Bytes of stack that it uses at once: 28 of the 32 pages that its image asks for.
const DEEP: usize = 28 * 4096;

/// What [`FILLED`] has at `i`. None is zero.
const fn number(i: usize) -> u64 {
    (i as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

/// How many steps the chain in [`code`] has. Each is instructions of its own with a constant of eight bytes,
/// 19 bytes in all when this was written. So the chain is longer than a page, and goes over the edge of one
/// wherever it lies.
const STEPS: usize = 256;

/// The step `at` of the chain. It adds its constant or takes the exclusive or with it, by turns, and then
/// rotates. So no two steps can be worked out as one.
#[inline(always)]
const fn step(n: u64, at: usize) -> u64 {
    let with = if at.is_multiple_of(2) {
        n.wrapping_add(number(at))
    } else {
        n ^ number(at)
    };
    with.rotate_left(7)
}

/// What the chain makes of [`RIGHT`], as the compiler works it out.
const AFTER: u64 = {
    let mut n = RIGHT;
    let mut at = 0;
    while at < STEPS {
        n = step(n, at);
        at += 1;
    }
    n
};

/// Takes `$n` through the steps from `$at` on, and writes each of them out: the numbers behind it are half of
/// all its steps, half of that half, and so on.
macro_rules! steps {
    ($n:ident, $at:expr;) => {
        $n = step($n, $at);
    };
    ($n:ident, $at:expr; $half:literal $($rest:literal)*) => {
        steps!($n, $at; $($rest)*);
        steps!($n, $at + $half; $($rest)*);
    };
}

fn main(start: &Start) -> u64 {
    let checks = [
        (Check::Record, record(start)),
        (Check::Constants, constants()),
        (Check::Pointer, pointer()),
        (Check::Contents, contents()),
        (Check::Zeros, zeros()),
        (Check::Writable, writable()),
        (Check::Stack, stack()),
        (Check::Import, client::clock_read().is_ok()),
        (Check::Code, code()),
    ];
    let wrong = checks
        .iter()
        .filter(|(_, right)| !right)
        .fold(0, |wrong, (check, _)| wrong | *check as u64);
    if wrong == 0 { RIGHT } else { WRONG | wrong }
}

fn record(start: &Start) -> bool {
    let roles = [role::SELF_PROCESS, role::SELF_THREAD];
    start.record.entries().map(|entry| entry.role).eq(roles)
        && start.record.args.iter().next().is_none()
        && start.record.env.iter().next().is_none()
}

fn constants() -> bool {
    let mut letters = black_box(&WORDS).iter().flat_map(|word| word.bytes());
    b"readonlydata".iter().all(|b| letters.next() == Some(*b)) && letters.next().is_none()
}

fn pointer() -> bool {
    ptr::eq(POINTER.load(Relaxed), &raw const FILLED[1])
}

fn contents() -> bool {
    (0..NUMBERS)
        .zip(black_box(&FILLED))
        .all(|(i, number_there)| number_there.load(Relaxed) == number(i))
}

fn zeros() -> bool {
    black_box(&EMPTY).iter().all(|n| n.load(Relaxed) == 0)
}

/// Changes every variable, so it comes after the two before it. The range has a number for each of them and
/// none more: one without an end could overflow, which is a panic, and this program may hold none.
fn writable() -> bool {
    let all = || {
        let variables = black_box(&FILLED).iter().chain(black_box(&EMPTY));
        variables.zip(1..=2 * NUMBERS as u64)
    };
    for (n, i) in all() {
        n.store(!i, Relaxed);
    }
    all().all(|(n, i)| n.load(Relaxed) == !i)
}

/// Uses the stack down to where its image says that it still is. If it isn't, this ends the program by a
/// fault.
fn stack() -> bool {
    let mut deep = [0u8; DEEP];
    for byte in black_box(&mut deep).iter_mut().step_by(4096) {
        *byte = 0xA5;
    }
    let touched = black_box(&deep).iter().filter(|byte| **byte == 0xA5);
    // It can't wrap: `deep` has far fewer bytes than that.
    touched.fold(0u64, |count, _| count.wrapping_add(1)) == (DEEP / 4096) as u64
}

/// Runs the whole chain. The compiler knows neither what goes in nor what comes out, so it leaves every step
/// in. A page of code that isn't the right one gives another number, and one that can't be run ends the program
/// by a fault.
fn code() -> bool {
    let mut n = black_box(RIGHT);
    steps!(n, 0; 128 64 32 16 8 4 2 1);
    black_box(n) == AFTER
}
