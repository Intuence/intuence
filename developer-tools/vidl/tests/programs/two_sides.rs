//! Runs the two sides of what the kernel writes against each other (docs/spec/VIDL.md §4.2, §11):
//! `vidl_server` is the kernel's own crate, whose fields are closed, and `vidl_generated` holds
//! what a program links, whose fields also take a value without a name. What the kernel's types
//! write for each named value, the program's types read as `Known`, with the same value and with
//! every other field as it was written. The same goes for every named set of rights. It prints
//! each size, each place, how many values each field was tried with and each set, and
//! tests/generated.rs compares the lines with the definition.
//!
//! The kernel's own list of the objects that it has (`Object` in framekernel/src/ipc.rs) can't be
//! reached from here. Each of them gives its type as a member of `intuence-abi`'s `ObjectType`,
//! which `intuence-syscalls` tests against the definition's, and every member of that one is tried.

use vidl_generated::system_kernel::types as program;
use vidl_generated::vidl_rt::{self as program_rt, Reported};
use vidl_server::system_kernel::types as kernel;
use vidl_server::vidl_rt as kernel_rt;

/// Every member that the definition has, as the client reads a result.
const MINOR: u16 = u16::MAX;

/// What the kernel's type writes. The buffer isn't zero before, so what it leaves out shows.
fn plain<T: kernel_rt::Fixed>(value: T) -> Vec<u8> {
    let mut bytes = vec![0xAA; T::SIZE];
    value.write(&mut bytes).expect("the kernel's type writes it");
    bytes
}

fn read<T: program_rt::Fixed>(bytes: &[u8]) -> T {
    assert_eq!(bytes.len(), T::SIZE, "the two sides differ in size");
    T::read(bytes, MINOR).expect("the program's type reads it")
}

fn display(value: kernel::DisplayInfo) -> program::DisplayInfo {
    let mut bytes = vec![0xAA; kernel::DisplayInfo::SIZE as usize];
    bytes[..4].copy_from_slice(&kernel::DisplayInfo::SIZE.to_le_bytes());
    value
        .encode_fields(&mut bytes, kernel::DisplayInfo::SIZE)
        .expect("the kernel's type writes it");
    program::DisplayInfo::decode(&bytes, program::DisplayInfo::SIZE, MINOR)
        .expect("the program's type reads it")
}

/// Prints the size of a plain struct and the place of each field, the same on both sides.
macro_rules! places {
    ($name:literal $s:ident: $($field:literal $at:ident),+) => {
        let size = <program::$s as program_rt::Fixed>::SIZE;
        assert_eq!(<kernel::$s as kernel_rt::Fixed>::SIZE, size, $name);
        println!("size {} {size}", $name);
        $(
            assert_eq!(kernel::$s::$at, program::$s::$at, "{}.{}", $name, $field);
            println!("place {}.{} {}", $name, $field, program::$s::$at);
        )+
    };
}

/// Tries an enum field with every member. `$there` is what the program's type read of it.
macro_rules! each_member {
    ($name:literal, $e:ident, |$value:ident| $there:expr) => {
        let mut tried = 0;
        for $value in kernel::$e::ALL {
            match $there {
                Reported::Known(known) => {
                    assert_eq!(known.raw(), $value.raw(), $name);
                    assert_eq!(known.name(), $value.name(), $name);
                }
                Reported::Unknown(raw) => panic!("{}: {raw} has a name", $name),
            }
            tried += 1;
        }
        println!("values {} {tried}", $name);
    };
}

/// Tries a bits field with each bit alone, and with none and all of them.
macro_rules! each_bit {
    ($name:literal, $b:ident, |$value:ident| $there:expr) => {
        let all: u32 = kernel::$b::ALL.bits();
        let alone: Vec<u32> = (0..u32::BITS)
            .map(|at| 1 << at)
            .filter(|bit| all & *bit != 0)
            .collect();
        for raw in alone.iter().copied().chain([0, all]) {
            let $value = kernel::$b::from_bits(raw).expect("named bits");
            let there = $there;
            assert_eq!(there.known().bits(), raw, $name);
            assert_eq!(there.unknown(), 0, "{}: each bit has a name", $name);
        }
        println!("values {} {}", $name, alone.len());
    };
}

/// Tries each named set of rights, whole: `$there` is what the program's type read of it.
macro_rules! each_set {
    ($($name:literal $set:ident),+; |$rights:ident| $there:expr) => {
        $(
            let $rights = kernel::$set;
            let there = $there;
            assert_eq!(there.known().bits(), program::$set.bits(), $name);
            assert_eq!(there.unknown(), 0, "{}: each of its bits has a name", $name);
            println!("set {} {}", $name, $rights.bits());
        )+
    };
}

fn main() {
    let received = kernel::ReceivedHandle {
        handle: 0x1122_3344_5566_7788,
        ..<kernel::ReceivedHandle as kernel_rt::Fixed>::FILLER
    };
    let entry = kernel::StartEntry {
        handle: 0x1122_3344_5566_7788,
        ..<kernel::StartEntry as kernel_rt::Fixed>::FILLER
    };
    let packet = kernel::PortPacket {
        key: 0x1122_3344_5566_7788,
        reserved: 0x99AA_BBCC,
        data: 0xDDEE_FF00_1020_3040,
        ..<kernel::PortPacket as kernel_rt::Fixed>::FILLER
    };
    let shown = kernel::DisplayInfo {
        width: Some(1920),
        height: Some(1080),
        stride: Some(7680),
        format: None,
        length: Some(0x1122_3344_5566_7000),
    };

    // Each reads what the kernel's type wrote, and holds the fields without a name to it.
    let received_as = |value: kernel::ReceivedHandle| {
        let there: program::ReceivedHandle = read(&plain(value));
        assert_eq!(there.handle, received.handle);
        there
    };
    let entry_as = |value: kernel::StartEntry| {
        let there: program::StartEntry = read(&plain(value));
        assert_eq!(there.handle, entry.handle);
        there
    };
    let packet_as = |value: kernel::PortPacket| {
        let there: program::PortPacket = read(&plain(value));
        assert_eq!(
            (there.key, there.reserved, there.data),
            (packet.key, packet.reserved, packet.data)
        );
        there
    };
    let shown_as = |value: kernel::DisplayInfo| {
        let there = display(value);
        assert_eq!(
            (there.width, there.height, there.stride, there.length),
            (shown.width, shown.height, shown.stride, shown.length)
        );
        there
    };

    places!("received_handle" ReceivedHandle:
        "handle" HANDLE_AT, "object_type" OBJECT_TYPE_AT, "rights" RIGHTS_AT);
    each_member!("received_handle.object_type", ObjectType, |object_type| {
        received_as(kernel::ReceivedHandle {
            object_type,
            ..received
        })
        .object_type
    });
    each_bit!("received_handle.rights", Rights, |rights| {
        received_as(kernel::ReceivedHandle { rights, ..received }).rights
    });
    each_set!(
        "channel_rights" CHANNEL_RIGHTS, "process_rights" PROCESS_RIGHTS,
        "child_process_rights" CHILD_PROCESS_RIGHTS,
        "thread_rights" THREAD_RIGHTS, "memory_object_rights" MEMORY_OBJECT_RIGHTS,
        "display_rights" DISPLAY_RIGHTS, "sealed_image_rights" SEALED_IMAGE_RIGHTS,
        "keyboard_rights" KEYBOARD_RIGHTS, "event_rights" EVENT_RIGHTS,
        "port_rights" PORT_RIGHTS;
        |rights| received_as(kernel::ReceivedHandle { rights, ..received }).rights
    );

    places!("start_entry" StartEntry:
        "handle" HANDLE_AT, "object_type" OBJECT_TYPE_AT, "rights" RIGHTS_AT, "role" ROLE_AT);
    each_member!("start_entry.object_type", ObjectType, |object_type| {
        entry_as(kernel::StartEntry {
            object_type,
            ..entry
        })
        .object_type
    });
    each_bit!("start_entry.rights", Rights, |rights| {
        entry_as(kernel::StartEntry { rights, ..entry }).rights
    });
    each_member!("start_entry.role", StartRole, |role| {
        entry_as(kernel::StartEntry { role, ..entry }).role
    });

    places!("port_packet" PortPacket:
        "key" KEY_AT, "kind" KIND_AT, "trigger" TRIGGER_AT, "observed" OBSERVED_AT,
        "reserved" RESERVED_AT, "data" DATA_AT);
    each_member!("port_packet.kind", PacketKind, |kind| {
        packet_as(kernel::PortPacket { kind, ..packet }).kind
    });
    each_bit!("port_packet.trigger", Signals, |trigger| {
        packet_as(kernel::PortPacket { trigger, ..packet }).trigger
    });
    each_bit!("port_packet.observed", Signals, |observed| {
        packet_as(kernel::PortPacket { observed, ..packet }).observed
    });

    assert_eq!(kernel::DisplayInfo::SIZES, program::DisplayInfo::SIZES);
    println!("size display_info {}", program::DisplayInfo::SIZE);
    for (field, written, there) in [
        (
            "width",
            kernel::DisplayInfo::WIDTH_AT,
            program::DisplayInfo::WIDTH_AT,
        ),
        (
            "height",
            kernel::DisplayInfo::HEIGHT_AT,
            program::DisplayInfo::HEIGHT_AT,
        ),
        (
            "stride",
            kernel::DisplayInfo::STRIDE_AT,
            program::DisplayInfo::STRIDE_AT,
        ),
        (
            "format",
            kernel::DisplayInfo::FORMAT_AT,
            program::DisplayInfo::FORMAT_AT,
        ),
        (
            "length",
            kernel::DisplayInfo::LENGTH_AT,
            program::DisplayInfo::LENGTH_AT,
        ),
    ] {
        assert_eq!(written, there, "display_info.{field}");
        println!("place display_info.{field} {there}");
    }
    each_member!("display_info.format", PixelFormat, |format| {
        shown_as(kernel::DisplayInfo {
            format: Some(format),
            ..shown
        })
        .format
        .expect("this size holds it")
    });
}
