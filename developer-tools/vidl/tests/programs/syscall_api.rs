//! Exercises the syscall-transport outputs on the host: the kernel-side decoders' values, a
//! sized struct's version rules, and the safe client through the C ABI against a mock kernel.
//! Compiled and run by tests/generated.rs.

use std::sync::Mutex;

use vidl_generated::vidl_rt as rt;
use vidl_generated::intuence_fixture_calls as f;
use vidl_generated::intuence_fixture_calls::calls::server as cs;
use vidl_generated::system_kernel as k;
use vidl_generated::system_kernel::kernel::client as kc;
use vidl_generated::system_kernel::kernel::server as ks;

// --- The mock kernel: the C entry points the safe client links against -------------------------

#[derive(Debug, Default, Clone)]
struct Log {
    calls: Vec<String>,
    /// What the next channel_read should do: the message's bytes, and a record of each handle
    /// (its value, object type and rights).
    next_read: Option<(Vec<u8>, Vec<(u64, u32, u32)>)>,
    /// The writer the next channel_read reports: (process, principal).
    sender: (u64, u64),
    /// What the next wait_one should report: (status, observed).
    next_wait: (i64, u32),
    /// The status the next call should return.
    status: i64,
    /// What the last `records_in` passed: its count, the records' bytes and the array's bytes.
    records_in: Option<(u64, Vec<u8>, Vec<u8>)>,
    /// What the next `records_out` writes: the records' bytes, `n` and the array's bytes.
    next_records: Option<(Vec<u8>, u32, Vec<u8>)>,
    /// What the next `results` writes for its boolean, its enumeration and its flags.
    next_results: Option<(u8, i32, u16)>,
    /// What the next port_wait writes: a packet's 32 bytes.
    next_packet: Option<[u8; 32]>,
    /// What the next clock_read writes.
    clock: u64,
    /// What the next display_info writes after the caller's `size`.
    next_display: Option<[u8; 28]>,
    /// The events the next keyboard_read writes, each as the kernel writes it.
    next_keys: Vec<[u8; 16]>,
    /// What the last process_create passed: its request's bytes.
    limits: Option<[u8; 64]>,
    /// What the last process_start passed: its request's bytes and its grants' bytes.
    start: Option<([u8; 32], Vec<u8>)>,
}

static MOCK: Mutex<Option<Log>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut Log) -> R) -> R {
    let mut guard = MOCK.lock().expect("lock");
    f(guard.get_or_insert_with(Log::default))
}

fn reset() {
    *MOCK.lock().expect("lock") = Some(Log::default());
}

#[unsafe(no_mangle)]
pub extern "C" fn system_kernel_thread_exit(_code: u64) -> ! {
    unreachable!()
}
#[unsafe(no_mangle)]
pub extern "C" fn system_kernel_debug_report(value: u64) -> i64 {
    with(|m| {
        m.calls.push(format!("debug_report {value}"));
        m.status
    })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn system_kernel_debug_write(text: *const u8, count: u64) -> i64 {
    let bytes = unsafe { core::slice::from_raw_parts(text, count as usize) };
    let shown = String::from_utf8_lossy(bytes).into_owned();
    with(|m| {
        m.calls.push(format!("debug_write {shown}"));
        m.status
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn system_kernel_handle_close(handle: u64) -> i64 {
    with(|m| {
        m.calls.push(format!("handle_close {handle}"));
        m.status
    })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn system_kernel_handle_duplicate(handle: u64, rights: u32, out: *mut u64) -> i64 {
    with(|m| {
        m.calls.push(format!("handle_duplicate {handle} {rights}"));
        if m.status == 0 {
            unsafe { out.write(handle + 1000) };
        }
        m.status
    })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn system_kernel_channel_create(out: *mut u64) -> i64 {
    with(|m| {
        m.calls.push("channel_create".to_string());
        if m.status == 0 {
            // Values above 32 bits, so a client that kept half of one would be seen (E1).
            unsafe {
                out.write(0xFFFF_FF00_0000_004D);
                out.add(1).write(0x0000_0100_0000_004E);
            }
        }
        m.status
    })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn system_kernel_channel_write(
    end: u64,
    bytes: *const u8,
    bytes_count: u64,
    handles: *const u64,
    handles_count: u64,
) -> i64 {
    let payload = unsafe { core::slice::from_raw_parts(bytes, bytes_count as usize) }.to_vec();
    let moved = unsafe { core::slice::from_raw_parts(handles, handles_count as usize) }.to_vec();
    with(|m| {
        m.calls.push(format!("channel_write {end} {payload:?} {moved:?}"));
        m.status
    })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn system_kernel_channel_read(
    end: u64,
    bytes: *mut u8,
    bytes_capacity: u64,
    handles: *mut u8,
    handles_capacity: u64,
    sizes: *mut u8,
) -> i64 {
    with(|m| {
        m.calls.push(format!("channel_read {end} {bytes_capacity} {handles_capacity}"));
        // The kernel reads the `size` the client set.
        let declared = unsafe { (sizes as *const u32).read_unaligned() };
        assert_eq!(declared, k::ReadSizes::SIZE, "the client sets size");
        let Some((message, list)) = m.next_read.clone() else {
            return k::Error::ShouldWait.raw();
        };
        // The counts and the writer, also when the buffers are too small (ADR-0005 C2).
        let (process, principal) = m.sender;
        unsafe {
            (sizes.add(4) as *mut u32).write_unaligned(message.len() as u32);
            (sizes.add(8) as *mut u32).write_unaligned(list.len() as u32);
            (sizes.add(k::ReadSizes::SENDER_PROCESS_AT) as *mut u64).write_unaligned(process);
            (sizes.add(k::ReadSizes::SENDER_PRINCIPAL_AT) as *mut u64).write_unaligned(principal);
        }
        if message.len() > bytes_capacity as usize || list.len() > handles_capacity as usize {
            return k::Error::BufferTooSmall.raw();
        }
        unsafe {
            core::ptr::copy_nonoverlapping(message.as_ptr(), bytes, message.len());
            // A record per handle: a little-endian u64 and two u32s, 16 bytes (ADR-0005 B3,
            // Amendment 6 E1).
            for (index, (value, object, rights)) in list.iter().enumerate() {
                let record = handles.add(index * 16);
                (record as *mut u64).write_unaligned(*value);
                (record.add(8) as *mut u32).write_unaligned(*object);
                (record.add(12) as *mut u32).write_unaligned(*rights);
            }
        }
        0
    })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn system_kernel_wait_one(
    handle: u64,
    signals: u32,
    deadline: u64,
    observed: *mut u32,
) -> i64 {
    with(|m| {
        m.calls.push(format!("wait_one {handle} {signals} {deadline}"));
        let (status, seen) = m.next_wait;
        unsafe { observed.write(seen) };
        status
    })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn system_kernel_event_create(out: *mut u64) -> i64 {
    with(|m| {
        m.calls.push("event_create".to_string());
        unsafe { out.write(21) };
        m.status
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn system_kernel_object_signal(object: u64, clear: u32, set: u32) -> i64 {
    with(|m| {
        m.calls.push(format!("object_signal {object} {clear} {set}"));
        m.status
    })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn system_kernel_port_wait(port: u64, deadline: u64, packet: *mut u8) -> i64 {
    with(|m| {
        m.calls.push(format!("port_wait {port} {deadline}"));
        if let Some(bytes) = m.next_packet {
            unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), packet, bytes.len()) };
        }
        m.status
    })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn system_kernel_clock_read(nanos: *mut u64) -> i64 {
    with(|m| {
        m.calls.push("clock_read".to_string());
        unsafe { nanos.write(m.clock) };
        m.status
    })
}

/// Writes the fields after `size`, which is the caller's, as the kernel does.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn system_kernel_display_info(display: u64, info: *mut u8) -> i64 {
    with(|m| {
        let size = unsafe { info.cast::<u32>().read() };
        m.calls.push(format!("display_info {display} {size}"));
        if let Some(bytes) = m.next_display {
            unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), info.add(4), bytes.len()) };
        }
        m.status
    })
}

/// Writes as many of the next events as fit, and their count after the caller's `size`, as the kernel does.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn system_kernel_keyboard_read(
    keyboard: u64,
    events: *mut u8,
    capacity: u64,
    sizes: *mut u8,
) -> i64 {
    with(|m| {
        let size = unsafe { (sizes as *const u32).read_unaligned() };
        m.calls.push(format!("keyboard_read {keyboard} {capacity} {size}"));
        if m.status != 0 {
            return m.status;
        }
        let n = m.next_keys.len().min(usize::try_from(capacity).unwrap_or(0));
        for (i, key) in m.next_keys.iter().take(n).enumerate() {
            unsafe { std::ptr::copy_nonoverlapping(key.as_ptr(), events.add(16 * i), 16) };
        }
        unsafe { (sizes.add(4) as *mut u32).write_unaligned(n as u32) };
        0
    })
}

/// Writes a handle and an address on success alone, as the kernel does.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn system_kernel_process_create(limits: *const u8, process: *mut u64, core: *mut u64) -> i64 {
    with(|m| {
        m.calls.push("process_create".to_string());
        let mut bytes = [0u8; 64];
        unsafe { std::ptr::copy_nonoverlapping(limits, bytes.as_mut_ptr(), bytes.len()) };
        m.limits = Some(bytes);
        if m.status == 0 {
            unsafe {
                process.write(31);
                core.write(0x1234_5678_9000);
            }
        }
        m.status
    })
}

/// Four bytes a grant, whatever the caller calls them.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn system_kernel_process_start(
    process: u64,
    request: *const u8,
    handles: *const u64,
    handles_count: u64,
    grants: *const u8,
    grants_count: u64,
) -> i64 {
    let given = unsafe { core::slice::from_raw_parts(handles, handles_count as usize) }.to_vec();
    let roles = unsafe { core::slice::from_raw_parts(grants, 4 * grants_count as usize) }.to_vec();
    with(|m| {
        m.calls.push(format!("process_start {process} {given:?} {grants_count}"));
        let mut bytes = [0u8; 32];
        unsafe { std::ptr::copy_nonoverlapping(request, bytes.as_mut_ptr(), bytes.len()) };
        m.start = Some((bytes, roles));
        m.status
    })
}

// The fixture's entry points. Only the records calls run here; the others exist for the link.
#[unsafe(no_mangle)]
pub extern "C" fn intuence_fixture_calls_scalars(_a: u8, _b: i16, _c: u32, _d: i64, _e: u8, _f: i32) -> i64 {
    unreachable!()
}
#[unsafe(no_mangle)]
pub extern "C" fn intuence_fixture_calls_modes(_g: u16, _h: u64, _n: u64) -> i64 {
    unreachable!()
}
#[unsafe(no_mangle)]
pub extern "C" fn intuence_fixture_calls_buffers(
    _text: *const u8,
    _text_count: u64,
    _data: *const u32,
    _data_count: u64,
    _opt: u64,
    _p: *const u8,
) -> i64 {
    unreachable!()
}
#[unsafe(no_mangle)]
pub extern "C" fn intuence_fixture_calls_struct_io(
    _input: *const u8,
    _output: *mut u8,
    _buffer: *mut u8,
    _buffer_capacity: u64,
) -> i64 {
    unreachable!()
}
#[unsafe(no_mangle)]
pub extern "C" fn intuence_fixture_calls_gated() -> i64 {
    unreachable!()
}
#[unsafe(no_mangle)]
pub extern "C" fn intuence_fixture_calls_rights(_h: u64) -> i64 {
    unreachable!()
}
#[unsafe(no_mangle)]
pub extern "C" fn intuence_fixture_calls_newer(_x: u64) -> i64 {
    unreachable!()
}
#[unsafe(no_mangle)]
pub extern "C" fn intuence_fixture_calls_unimplemented() -> i64 {
    unreachable!()
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn intuence_fixture_calls_results(
    r_bool: *mut u8,
    r_kind: *mut i32,
    r_mode: *mut u16,
    r_handle: *mut u64,
    r_opt: *mut u64,
    r_num: *mut u64,
) -> i64 {
    let (a_bool, a_kind, a_mode) = with(|m| m.next_results).expect("the test gives the results");
    unsafe {
        r_bool.write(a_bool);
        r_kind.write(a_kind);
        r_mode.write(a_mode);
        r_handle.write(7);
        r_opt.write(0);
        r_num.write(99);
    }
    0
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn intuence_fixture_calls_records_in(
    input: *const u8,
    input_count: u64,
    two: *const u8,
) -> i64 {
    let size = <f::Record as rt::Fixed>::SIZE;
    let records = unsafe { core::slice::from_raw_parts(input, input_count as usize * size) }.to_vec();
    let pair = unsafe { core::slice::from_raw_parts(two, 2 * size) }.to_vec();
    with(|m| {
        m.calls.push(format!("records_in {input_count}"));
        m.records_in = Some((input_count, records, pair));
        m.status
    })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn intuence_fixture_calls_records_out(
    output: *mut u8,
    output_capacity: u64,
    pair_out: *mut u8,
    sizes: *mut u8,
) -> i64 {
    with(|m| {
        m.calls.push(format!("records_out {output_capacity}"));
        let Some((records, n, pair)) = m.next_records.clone() else {
            return k::Error::NotSupported.raw();
        };
        // Never more than the capacity the client passed.
        let room = output_capacity as usize * <f::Record as rt::Fixed>::SIZE;
        let written = records.len().min(room);
        unsafe {
            assert_eq!((sizes as *const u32).read_unaligned(), f::Options::SIZE, "the client sets size");
            core::ptr::copy_nonoverlapping(records.as_ptr(), output, written);
            core::ptr::copy_nonoverlapping(pair.as_ptr(), pair_out, pair.len());
            (sizes.add(f::Options::N_AT) as *mut u32).write_unaligned(n);
        }
        m.status
    })
}

fn handle(raw: u64) -> rt::Handle {
    rt::Handle::from_abi(raw)
}

/// Bits that all have names, as the kernel reports them.
fn named<B: rt::NamedBits>(bits: B) -> rt::ReportedBits<B> {
    let zero = <B::Raw as rt::Fixed>::FILLER;
    rt::ReportedBits::of(bits.join(zero), u16::MAX)
}

fn client_paths() {
    reset();
    assert_eq!(kc::debug_report(7), Ok(()));
    with(|m| m.status = k::Error::NotSupported.raw());
    assert_eq!(kc::debug_report(7), Err(rt::CallError::Method(ks::DebugReportError::NotSupported)));
    with(|m| m.status = -99);
    assert_eq!(kc::debug_report(7), Err(rt::CallError::Undeclared(-99)), "a status no method declares");
    with(|m| m.status = 0);
    assert_eq!(kc::debug_write(b"hello"), Ok(()));
    assert_eq!(kc::handle_close(handle(5)), Ok(()));
    let rights = k::Rights::READ.union(k::Rights::WRITE);
    assert_eq!(kc::handle_duplicate(handle(5), rights), Ok(handle(1005)));
    assert_eq!(
        kc::channel_create(),
        Ok([handle(0xFFFF_FF00_0000_004D), handle(0x0000_0100_0000_004E)])
    );
    // A handle fills its register: all 64 bits reach the kernel (E1).
    assert_eq!(kc::handle_close(handle(0xFFFF_FFFF_0000_0005)), Ok(()));
    assert_eq!(kc::channel_write(handle(3), b"abc", &[handle(4), handle(5)]), Ok(()));

    // channel_read: success fills the buffers and reports the counts through @count, and each
    // handle arrives as a checked record of its value, object type and rights (ADR-0005 B3).
    let channel = k::ObjectType::Channel.raw();
    let rights_of_a_channel = k::CHANNEL_RIGHTS.bits();
    // The writer's identity comes with the sizes, all 64 bits of each (ADR-0005 B1, C2).
    with(|m| m.sender = (0x0000_0001_0000_0029, 0xA11C_E000_0000_0001));
    with(|m| {
        m.next_read = Some((b"xyz".to_vec(), vec![(0xABCD_0000_0000_0009, channel, rights_of_a_channel)]))
    });
    let filler = <k::ReceivedHandle as rt::Fixed>::FILLER;
    let mut bytes = [0u8; 8];
    let mut handles = [filler; 2];
    let out = kc::channel_read(handle(3), &mut bytes, &mut handles).expect("read");
    assert_eq!(out.bytes, 3);
    assert_eq!(out.handles, 1);
    assert_eq!(
        out.sizes,
        k::ReadSizes {
            bytes: 3,
            handles: 1,
            sender_process: Some(0x0000_0001_0000_0029),
            sender_principal: Some(0xA11C_E000_0000_0001),
        }
    );
    assert_eq!(&bytes[..3], b"xyz");
    assert_eq!(
        handles[0],
        k::ReceivedHandle {
            handle: 0xABCD_0000_0000_0009,
            object_type: rt::Reported::Known(k::ObjectType::Channel),
            rights: named(k::CHANNEL_RIGHTS)
        }
    );
    // A handle of a type that this definition doesn't name, between two that it can use: all three
    // arrive with their values, so that the program can close the one and keep the others (§4.2).
    let one_more = 1 << 20;
    assert_eq!(k::Rights::ALL.bits() & one_more, 0, "a right that has no name");
    with(|m| {
        m.next_read = Some((
            b"xy".to_vec(),
            vec![
                (9, channel, rights_of_a_channel),
                (0x0000_0001_0000_000A, 99, one_more),
                (11, channel, k::Rights::READ.bits() | one_more),
            ],
        ))
    });
    let mut three = [filler; 3];
    let out = kc::channel_read(handle(3), &mut bytes, &mut three).expect("a new type is no error");
    assert_eq!((out.bytes, out.handles), (2, 3));
    assert_eq!(three.map(|h| h.handle), [9, 0x0000_0001_0000_000A, 11]);
    let of_a_channel = rt::Reported::Known(k::ObjectType::Channel);
    assert_eq!(three.map(|h| h.object_type), [of_a_channel, rt::Reported::Unknown(99), of_a_channel]);
    // A right without a name stands apart, and answers no question for one that is needed.
    assert_eq!(three[0].rights, named(k::CHANNEL_RIGHTS));
    assert_eq!((three[1].rights.known(), three[1].rights.unknown()), (k::Rights::NONE, one_more));
    assert_eq!((three[2].rights.known(), three[2].rights.unknown()), (k::Rights::READ, one_more));
    for right in [k::Rights::READ, k::Rights::WRITE, k::Rights::TRANSFER] {
        assert!(!three[1].rights.known().contains(right), "{right:?} is not there");
    }
    assert!(!three[2].rights.known().contains(k::Rights::READ.union(k::Rights::WRITE)));

    // channel_read: too small writes the sizes (@also_on).
    with(|m| m.next_read = Some((vec![1; 20], vec![(1, channel, 1), (2, channel, 1), (3, channel, 1)])));
    let mut bytes = [0u8; 8];
    let mut handles = [filler; 2];
    let failure = kc::channel_read(handle(3), &mut bytes, &mut handles).expect_err("too small");
    assert_eq!(
        failure,
        rt::CallError::Method(kc::ChannelReadFailure {
            error: ks::ChannelReadError::BufferTooSmall,
            sizes: Some(k::ReadSizes {
                bytes: 20,
                handles: 3,
                sender_process: Some(0x0000_0001_0000_0029),
                sender_principal: Some(0xA11C_E000_0000_0001),
            }),
        })
    );

    // An error the method declares but which writes nothing has no sizes.
    with(|m| m.next_read = None);
    let failure = kc::channel_read(handle(3), &mut bytes, &mut handles).expect_err("empty");
    assert_eq!(
        failure,
        rt::CallError::Method(kc::ChannelReadFailure {
            error: ks::ChannelReadError::ShouldWait,
            sizes: None,
        })
    );

    // wait_one: signals on success and, by @also_on, on a timeout.
    with(|m| m.next_wait = (0, k::Signals::READABLE.bits()));
    assert_eq!(kc::wait_one(handle(3), k::Signals::READABLE, 123), Ok(named(k::Signals::READABLE)));
    with(|m| m.next_wait = (k::Error::TimedOut.raw(), k::Signals::PEER_CLOSED.bits()));
    assert_eq!(
        kc::wait_one(handle(3), k::Signals::READABLE, 0),
        Err(rt::CallError::Method(kc::WaitOneFailure {
            error: ks::WaitOneError::TimedOut,
            observed: Some(named(k::Signals::PEER_CLOSED)),
        }))
    );
    // A signal without a name stands beside the known ones, on success and with an error (§4.2).
    let nameless = !k::Signals::ALL.bits();
    with(|m| m.next_wait = (0, k::Signals::READABLE.bits() | nameless));
    let observed = kc::wait_one(handle(3), k::Signals::READABLE, 0).expect("a new signal is no error");
    assert_eq!((observed.known(), observed.unknown()), (k::Signals::READABLE, nameless));
    with(|m| m.next_wait = (0, nameless));
    let observed = kc::wait_one(handle(3), k::Signals::READABLE, 0).expect("a new signal alone");
    assert_eq!((observed.known(), observed.unknown()), (k::Signals::NONE, nameless));
    with(|m| m.next_wait = (k::Error::Canceled.raw(), 0xFFFF_FFFF));
    let failure = kc::wait_one(handle(3), k::Signals::READABLE, 0).expect_err("canceled");
    let rt::CallError::Method(kc::WaitOneFailure { error: ks::WaitOneError::Canceled, observed: Some(all) }) =
        failure
    else {
        panic!("{failure:?}");
    };
    assert_eq!((all.known(), all.unknown()), (k::Signals::ALL, nameless));
    // event_create, object_signal (ADR-0005 Amendment 7, F5, F17): a handle back; a status.
    with(|m| m.status = 0);
    assert_eq!(kc::event_create(), Ok(handle(21)));
    assert_eq!(kc::object_signal(handle(21), k::Signals::NONE, k::Signals::SIGNALED), Ok(()));
    with(|m| m.status = k::Error::WrongType.raw());
    assert_eq!(
        kc::object_signal(handle(3), k::Signals::NONE, k::Signals::SIGNALED),
        Err(rt::CallError::Method(ks::ObjectSignalError::WrongType))
    );
    // port_wait's packet is a plain 32-byte record the kernel writes (F1), decoded field by field.
    with(|m| m.status = 0);
    let mut packet = [0u8; 32];
    packet[0..8].copy_from_slice(&0x0123_4567_89AB_CDEFu64.to_le_bytes());
    packet[8..12].copy_from_slice(&2u32.to_le_bytes());
    packet[12..16].copy_from_slice(&k::Signals::SIGNALED.bits().to_le_bytes());
    packet[16..20].copy_from_slice(&k::Signals::TERMINATED.bits().to_le_bytes());
    with(|m| m.next_packet = Some(packet));
    assert_eq!(
        kc::port_wait(handle(22), 99),
        Ok(k::PortPacket {
            key: 0x0123_4567_89AB_CDEF,
            kind: rt::Reported::Known(k::PacketKind::Canceled),
            trigger: named(k::Signals::SIGNALED),
            observed: named(k::Signals::TERMINATED),
            reserved: 0,
            data: 0,
        })
    );
    // A kind that this definition doesn't name, 0 among them: the packet arrives whole, as the
    // kernel wrote it. A new kind may use `reserved` and `data`, so they are not zero here, and
    // that is no reason to refuse it. It is never taken for a kind that has a name (§4.2).
    packet[20..24].copy_from_slice(&0x5EED_0001u32.to_le_bytes());
    packet[24..32].copy_from_slice(&0xDA7A_0000_0000_0002u64.to_le_bytes());
    for kind in [0u32, 3, u32::MAX] {
        packet[8..12].copy_from_slice(&kind.to_le_bytes());
        with(|m| m.next_packet = Some(packet));
        assert_eq!(
            kc::port_wait(handle(22), 0),
            Ok(k::PortPacket {
                key: 0x0123_4567_89AB_CDEF,
                kind: rt::Reported::Unknown(kind),
                trigger: named(k::Signals::SIGNALED),
                observed: named(k::Signals::TERMINATED),
                reserved: 0x5EED_0001,
                data: 0xDA7A_0000_0000_0002,
            }),
            "kind {kind}"
        );
    }
    with(|m| m.status = k::Error::Canceled.raw());
    assert_eq!(
        kc::port_wait(handle(22), 0),
        Err(rt::CallError::Method(ks::PortWaitError::Canceled))
    );
    // clock_read: the nanoseconds the kernel wrote (F10).
    with(|m| {
        m.status = 0;
        m.clock = 1_234_567_890;
    });
    assert_eq!(kc::clock_read(), Ok(1_234_567_890));
    // display_info (ADR-0005 Amendment 12): the binding and the structure share a name, and the
    // client decodes what the kernel wrote after the caller's own `size`.
    let mut display = [0u8; 28];
    display[0..4].copy_from_slice(&1366u32.to_le_bytes());
    display[4..8].copy_from_slice(&768u32.to_le_bytes());
    display[8..12].copy_from_slice(&5504u32.to_le_bytes());
    display[12..16].copy_from_slice(&2u32.to_le_bytes());
    display[20..28].copy_from_slice(&0x40_9000u64.to_le_bytes());
    with(|m| m.next_display = Some(display));
    assert_eq!(
        kc::display_info(handle(23)),
        Ok(k::DisplayInfo {
            width: Some(1366),
            height: Some(768),
            stride: Some(5504),
            format: Some(rt::Reported::Known(k::PixelFormat::Rgbx)),
            length: Some(0x40_9000),
        })
    );
    // No format, and one that this definition doesn't name: the program gets its number and the
    // display's size, and says that this display isn't supported.
    for format in [0u32, 3] {
        display[12..16].copy_from_slice(&format.to_le_bytes());
        with(|m| m.next_display = Some(display));
        let info = kc::display_info(handle(23)).expect("a new format is no error");
        assert_eq!(info.format, Some(rt::Reported::Unknown(format)));
        assert_eq!((info.width, info.height, info.stride), (Some(1366), Some(768), Some(5504)));
        assert_eq!(info.length, Some(0x40_9000));
    }
    with(|m| m.status = k::Error::WrongType.raw());
    assert_eq!(
        kc::display_info(handle(23)),
        Err(rt::CallError::Method(ks::DisplayInfoError::WrongType))
    );
    let log = with(|m| m.calls.clone());
    assert!(log.contains(&"object_signal 21 0 8".to_string()), "{log:?}");
    assert!(log.contains(&"port_wait 22 99".to_string()), "{log:?}");
    assert!(log.contains(&"display_info 23 32".to_string()), "{log:?}");

    // keyboard_read (ADR-0022 I1, I3): the client gives its capacity and its own `size`, and
    // decodes as many events as the kernel says it wrote.
    let key = |time: u64, usage: u16, kind: u8| {
        let mut bytes = [0u8; 16];
        bytes[0..8].copy_from_slice(&time.to_le_bytes());
        bytes[8..10].copy_from_slice(&7u16.to_le_bytes());
        bytes[10..12].copy_from_slice(&usage.to_le_bytes());
        bytes[12] = kind;
        bytes[13] = 0x02;
        bytes
    };
    with(|m| {
        m.status = 0;
        m.next_keys = vec![key(10, 0x04, 1), key(11, 0x04, 2)];
    });
    let none = k::KeyEvent {
        time: 0,
        page: 0,
        usage: 0,
        kind: 0,
        modifiers: 0,
        flags: 0,
        reserved: 0,
    };
    let mut events = [none; 4];
    let read = kc::keyboard_read(handle(24), &mut events).expect("two events");
    assert_eq!(read.events, 2);
    assert_eq!(
        events[1],
        k::KeyEvent {
            time: 11,
            page: 7,
            usage: 0x04,
            kind: 2,
            modifiers: 0x02,
            flags: 0,
            reserved: 0,
        }
    );
    assert_eq!(events[2], none, "nothing past the count");
    with(|m| m.status = k::Error::LoanEnded.raw());
    assert_eq!(
        kc::keyboard_read(handle(24), &mut events).map(|read| read.events),
        Err(rt::CallError::Method(ks::KeyboardReadError::LoanEnded))
    );

    // process_create (ADR-0005 K2): twelve figures of which no two are alike, each at its own place after
    // the client's own `size`, and zeros behind the last. A handle and an address come back.
    let limits = k::ProcessLimits {
        handles: Some(101),
        message_bytes: Some(0x1_0000_0066),
        committed_bytes: Some(0x2_0000_0067),
        channels: Some(104),
        events: Some(105),
        ports: Some(106),
        bindings: Some(107),
        bindings_per_port: Some(108),
        mappings: Some(109),
        change_burst: Some(110),
        changes_per_second: Some(111),
        threads: Some(112),
    };
    with(|m| m.status = 0);
    let made = kc::process_create(&limits).expect("a process");
    assert_eq!(made.process, handle(31));
    assert_eq!(made.core, 0x1234_5678_9000);
    let mut wanted = Vec::new();
    for figure in [64u32, 101] {
        wanted.extend(figure.to_le_bytes());
    }
    for figure in [0x1_0000_0066_u64, 0x2_0000_0067] {
        wanted.extend(figure.to_le_bytes());
    }
    for figure in [104u32, 105, 106, 107, 108, 109, 110, 111, 112, 0] {
        wanted.extend(figure.to_le_bytes());
    }
    let sent = with(|m| m.limits).expect("called");
    assert_eq!(sent.as_slice(), wanted.as_slice());
    with(|m| m.status = k::Error::Limit.raw());
    assert_eq!(
        kc::process_create(&limits).map(|made| made.core),
        Err(rt::CallError::Method(ks::ProcessCreateError::Limit))
    );

    // process_start (ADR-0005 K3): the process, the request, then the handles and the grants, each list
    // with its own count, a grant being its role in 4 bytes.
    let request = k::StartRequest {
        entry: Some(0x1111_2222_3333),
        stack: Some(0x4444_5555_6660),
        thread_pointer: Some(0x7777_8888_9999),
    };
    let grant = |role| k::StartGrant { role };
    with(|m| m.status = 0);
    assert_eq!(
        kc::process_start(
            handle(31),
            &request,
            &[handle(41), handle(42)],
            &[grant(k::StartRole::Bootstrap), grant(k::StartRole::Directory)],
        ),
        Ok(())
    );
    let mut wanted = Vec::new();
    // Four bytes of size and four of padding.
    for word in [32u64, 0x1111_2222_3333, 0x4444_5555_6660, 0x7777_8888_9999] {
        wanted.extend(word.to_le_bytes());
    }
    let (request_sent, roles) = with(|m| m.start.clone()).expect("called");
    assert_eq!(request_sent.as_slice(), wanted.as_slice());
    assert_eq!(roles, [1, 0, 0, 0, 5, 0, 0, 0]);
    with(|m| m.status = k::Error::ShouldWait.raw());
    assert_eq!(
        kc::process_start(handle(31), &request, &[], &[]),
        Err(rt::CallError::Method(ks::ProcessStartError::ShouldWait))
    );
    // One grant more than a start takes never reaches the kernel.
    let calls = with(|m| m.calls.len());
    assert_eq!(
        kc::process_start(handle(31), &request, &[], &[grant(k::StartRole::Bootstrap); 65]),
        Err(rt::CallError::Protocol(rt::WireError::Count))
    );
    assert_eq!(with(|m| m.calls.len()), calls);

    let log = with(|m| m.calls.clone());
    assert!(log.contains(&"process_create".to_string()), "{log:?}");
    assert!(log.contains(&"process_start 31 [41, 42] 2".to_string()), "{log:?}");
    assert!(log.contains(&"process_start 31 [] 0".to_string()), "{log:?}");
    assert!(log.contains(&"keyboard_read 24 4 8".to_string()), "{log:?}");
    assert!(log.contains(&"handle_duplicate 5 3".to_string()), "{log:?}");
    assert!(log.contains(&"channel_write 3 [97, 98, 99] [4, 5]".to_string()), "{log:?}");
    assert!(log.contains(&"channel_read 3 8 2".to_string()), "{log:?}");
    assert!(log.contains(&"wait_one 3 1 123".to_string()), "{log:?}");
    assert!(log.contains(&"handle_close 18446744069414584325".to_string()), "{log:?}");
}

// --- The kernel-side decoders: what `dispatch` hands the kernel ---------------------------------

#[derive(Default)]
struct Calls {
    holds: bool,
    log: Mutex<Vec<String>>,
}

impl Calls {
    fn push(&self, line: String) {
        self.log.lock().expect("lock").push(line);
    }
}

impl cs::Calls for Calls {
    fn holds(&self, _capability: f::Capability) -> bool {
        self.holds
    }
    fn scalars(&self, a: u8, b: i16, c: u32, d: i64, e: bool, g: f::Kind) -> Result<(), cs::ScalarsError> {
        self.push(format!("scalars {a} {b} {c} {d} {e} {g:?}"));
        Ok(())
    }
    fn modes(&self, g: f::Mode, h: u64, n: u64) -> Result<(), cs::ModesError> {
        self.push(format!("modes {} {h} {n}", g.bits()));
        Ok(())
    }
    fn buffers(
        &self,
        text: rt::UserSlice<u8>,
        data: rt::UserSlice<u32>,
        opt: Option<rt::HandleArg>,
        p: rt::UserRef<f::Pair>,
    ) -> Result<(), cs::BuffersError> {
        self.push(format!(
            "buffers {:x} {} {:x} {} {} {:?} {:x}",
            text.addr(),
            text.count(),
            data.addr(),
            data.count(),
            data.byte_len(),
            opt.map(|h| (h.value(), h.need_rights(), h.need_object())),
            p.addr()
        ));
        Ok(())
    }
    fn struct_io(
        &self,
        input: rt::UserRef<f::Options>,
        output: rt::UserRef<f::Options>,
        buffer: rt::UserBuffer<u8>,
    ) -> Result<(), cs::StructIoError> {
        self.push(format!(
            "struct_io {:x} {:x} {:x} {} {}",
            input.addr(),
            output.addr(),
            buffer.addr(),
            buffer.capacity(),
            buffer.byte_len()
        ));
        Ok(())
    }
    fn gated(&self) -> Result<(), cs::GatedError> {
        self.push("gated".to_string());
        Ok(())
    }
    fn rights(&self, h: rt::HandleArg) -> Result<(), cs::RightsError> {
        self.push(format!("rights {} {} {}", h.value(), h.need_rights(), h.need_object()));
        Ok(())
    }
    fn newer(&self, x: u64) -> Result<(), cs::NewerError> {
        self.push(format!("newer {x}"));
        Ok(())
    }
    fn records_in(&self, input: rt::UserSlice<f::Record>, two: rt::UserRef<[f::Record; 2]>) -> Result<(), cs::RecordsInError> {
        self.push(format!("records_in {:x} {} {} {:x}", input.addr(), input.count(), input.byte_len(), two.addr()));
        Ok(())
    }
    fn records_out(
        &self,
        output: rt::UserBuffer<f::ReportedRecord>,
        pair_out: rt::UserRef<[f::ReportedRecord; 2]>,
        sizes: rt::UserRef<f::Options>,
    ) -> Result<(), cs::RecordsOutError> {
        self.push(format!(
            "records_out {:x} {} {} {:x} {:x}",
            output.addr(),
            output.capacity(),
            output.byte_len(),
            pair_out.addr(),
            sizes.addr()
        ));
        Ok(())
    }
    fn results(
        &self,
        _a: rt::UserRef<bool>,
        _b: rt::UserRef<f::Kind>,
        _c: rt::UserRef<f::Mode>,
        _d: rt::UserRef<rt::Handle>,
        _e: rt::UserRef<rt::Handle>,
        _f: rt::UserRef<u64>,
    ) -> Result<(), cs::ResultsError> {
        self.push("results".to_string());
        Ok(())
    }
}

fn status(outcome: cs::Outcome) -> i64 {
    match outcome {
        cs::Outcome::Status(status) => status,
        cs::Outcome::ThreadExit => panic!("no call here exits"),
    }
}

/// Vectors and arrays of structs through the safe client (ADR-0005 C3): encoded and decoded
/// field by field, each record checked, never more than the bound or the caller's slice.
fn records() {
    use vidl_generated::intuence_fixture_calls::calls::client as fc;
    let filler = <f::ReportedRecord as rt::Fixed>::FILLER;
    reset();
    let first = f::Record { a: 0x0102_0304, m: f::Mode::READ_ONLY.union(f::Mode::FAST), k: f::Kind::Minus };
    let second = f::Record { a: 7, m: f::Mode::LATER, k: f::Kind::One };
    // In: each record's fields in place, its padding zero.
    assert_eq!(fc::records_in(&[first, second], &[second, first]), Ok(()));
    let (count, bytes, pair) = with(|m| m.records_in.clone()).expect("called");
    assert_eq!(count, 2, "the count is in records, not bytes");
    assert_eq!(&bytes[..12], &[4, 3, 2, 1, 0x11, 0, 0, 0, 0xFB, 0xFF, 0xFF, 0xFF]);
    assert_eq!(&bytes[12..], &[7, 0, 0, 0, 0, 2, 0, 0, 1, 0, 0, 0]);
    assert_eq!(&pair[..12], &bytes[12..]);
    assert_eq!(&pair[12..], &bytes[..12]);
    // More records than the bound never reach the kernel.
    with(|m| m.calls.clear());
    assert_eq!(
        fc::records_in(&[first; 5], &[first, first]),
        Err(rt::CallError::Protocol(rt::WireError::Count))
    );
    assert!(with(|m| m.calls.is_empty()), "refused before the call");

    // Out: decoded into the caller's slice. The kernel writes the same twelve bytes, and the client
    // reads them into the struct whose fields may hold a value without a name (§4.2).
    let reported = |r: f::Record| f::ReportedRecord { a: r.a, m: named(r.m), k: rt::Reported::Known(r.k) };
    let mut raw = Vec::new();
    for record in [first, second, first] {
        let mut encoded = [0u8; 12];
        rt::Fixed::write(record, &mut encoded).expect("encode");
        raw.extend_from_slice(&encoded);
    }
    let mut pair_raw = [0u8; 24];
    rt::Fixed::write([second, second], &mut pair_raw).expect("encode");
    with(|m| m.next_records = Some((raw.clone(), 3, pair_raw.to_vec())));
    let mut out = [filler; 4];
    let got = fc::records_out(&mut out).expect("records_out");
    assert_eq!(got.output, 3);
    assert_eq!(&out[..3], &[first, second, first].map(reported));
    assert_eq!(got.pair_out, [second, second].map(reported));
    assert_eq!(got.sizes.n, 3);
    // Written back, a reported record is the same bytes.
    let mut again = [0u8; 12];
    rt::Fixed::write(out[1], &mut again).expect("encode");
    assert_eq!(again, raw[12..24]);
    // The capacity passed is the caller's slice, and never more than the bound.
    let mut short = [filler; 2];
    with(|m| m.next_records = Some((raw[..24].to_vec(), 2, pair_raw.to_vec())));
    assert_eq!(fc::records_out(&mut short).expect("short").output, 2);
    let mut long = [filler; 6];
    with(|m| m.next_records = Some((raw.clone(), 3, pair_raw.to_vec())));
    assert_eq!(fc::records_out(&mut long).expect("long").output, 3);
    let log = with(|m| m.calls.clone());
    assert!(log.contains(&"records_out 2".to_string()), "{log:?}");
    assert!(log.contains(&"records_out 4".to_string()), "the bound, not 6: {log:?}");
    // Padding that is not zero is damage, and stays a protocol error.
    let mut padded = raw.clone();
    padded[6] = 1;
    with(|m| m.next_records = Some((padded, 3, pair_raw.to_vec())));
    assert_eq!(fc::records_out(&mut out), Err(rt::CallError::Protocol(rt::WireError::Padding)));
    // A value without a name is none: the record arrives with it, and so do the ones beside it.
    let mut unknown = raw.clone();
    unknown[8..12].copy_from_slice(&9i32.to_le_bytes());
    let mut new_flag = pair_raw;
    new_flag[17] |= 0x80; // bit 15 of the second record's flags: not declared
    with(|m| m.next_records = Some((unknown.clone(), 3, new_flag.to_vec())));
    let got = fc::records_out(&mut out).expect("a new value is no error");
    assert_eq!(out[0], f::ReportedRecord { k: rt::Reported::Unknown(9), ..reported(first) });
    assert_eq!(&out[1..3], &[second, first].map(reported));
    assert_eq!(got.pair_out[0], reported(second));
    let flags = got.pair_out[1].m;
    assert_eq!((flags.known(), flags.unknown()), (f::Mode::LATER, 0x8000));
    // With its number: written back, it is what the kernel wrote.
    rt::Fixed::write(out[0], &mut again).expect("encode");
    assert_eq!(again, unknown[..12]);
    // The struct that a program writes refuses both, as it did.
    use rt::Fixed;
    assert_eq!(f::Record::read(&unknown[..12], u16::MAX), Err(rt::WireError::Enum));
    assert_eq!(f::Record::read(&new_flag[12..], u16::MAX), Err(rt::WireError::Bits));
    // A name that a later minor gave is unknown to a reader of the earlier one, and its bit too.
    let mut later = raw[12..24].to_vec();
    later[8..12].copy_from_slice(&f::Kind::Later.raw().to_le_bytes());
    let earlier = f::ReportedRecord::read(&later, 0).expect("no error");
    assert_eq!(earlier.k, rt::Reported::Unknown(f::Kind::Later.raw()));
    assert_eq!((earlier.m.known(), earlier.m.unknown()), (f::Mode::NONE, f::Mode::LATER.bits()));
    let newest = f::ReportedRecord::read(&later, 1).expect("no error");
    assert_eq!((newest.k, newest.m), (rt::Reported::Known(f::Kind::Later), named(f::Mode::LATER)));
}

/// Each scalar result (§4.2): an enum and a bits may hold what the definition doesn't name, and
/// a `bool` may not.
fn scalar_results() {
    use vidl_generated::intuence_fixture_calls::calls::client as fc;
    reset();
    let results = |r_bool: u8, r_kind: i32, r_mode: u16| {
        with(|m| m.next_results = Some((r_bool, r_kind, r_mode)));
        fc::results()
    };
    let got = results(1, -5, 0x11).expect("results");
    assert!(got.r_bool);
    assert_eq!(got.r_kind, rt::Reported::Known(f::Kind::Minus));
    assert_eq!(got.r_mode, named(f::Mode::READ_ONLY.union(f::Mode::FAST)));
    assert_eq!((got.r_handle, got.r_opt, got.r_num), (handle(7), None, 99));
    for kind in [0, 9, -1, i32::MIN] {
        let got = results(0, kind, 0x8001).expect("a new value is no error");
        assert_eq!(got.r_kind, rt::Reported::Unknown(kind));
        assert_eq!((got.r_mode.known(), got.r_mode.unknown()), (f::Mode::READ_ONLY, 0x8000));
        assert_eq!((got.r_handle, got.r_opt, got.r_num), (handle(7), None, 99), "beside it");
    }
    assert_eq!(results(2, 1, 0), Err(rt::CallError::Protocol(rt::WireError::Bool)));
}

fn decoded_values() {
    let calls = Calls { holds: true, log: Mutex::new(Vec::new()) };
    let run = |number: u64, args: [u64; 6]| status(cs::dispatch(&calls, number, args));
    // Scalars keep their types: the signed value arrives sign-extended.
    let minus_two = -2i64 as u64;
    assert_eq!(run(1, [200, minus_two, 7, minus_two, 1, 1]), 0);
    assert_eq!(run(1, [200, 40_000, 7, 0, 1, 1]), k::Error::InvalidArgs.raw(), "i16 out of range");
    assert_eq!(run(1, [200, minus_two, 7, 0, 1, (-5i64) as u64]), 0, "a negative enum value");
    // What a program passes stays closed (§4.2): an enum value without a name is refused, 0 too.
    for kind in [0u64, 3, 9, (-1i64) as u64] {
        assert_eq!(run(1, [200, minus_two, 7, 0, 1, kind]), k::Error::InvalidArgs.raw(), "kind {kind:#x}");
    }
    assert_eq!(run(2, [0x11, 5, 9, 0, 0, 0]), 0);
    assert_eq!(run(2, [0, 5, 9, 0, 0, 0]), k::Error::InvalidArgs.raw(), "@nonzero bits");
    assert_eq!(run(2, [0x11, 5, 0, 0, 0, 0]), k::Error::InvalidArgs.raw(), "@nonzero u64");
    assert_eq!(run(2, [0x201, 5, 9, 0, 0, 0]), 0, "bit 9, from minor 1");
    assert_eq!(run(2, [0x400, 5, 9, 0, 0, 0]), k::Error::InvalidArgs.raw(), "an undeclared bit");
    // Pointers and counts.
    assert_eq!(run(3, [0x1000, 32, 0x2000, 8, 0, 0x3000]), 0);
    assert_eq!(run(3, [0x1000, 33, 0x2000, 8, 0, 0x3000]), k::Error::InvalidArgs.raw(), "over the string bound");
    assert_eq!(run(3, [0x1000, 32, 0x2000, 9, 0, 0x3000]), k::Error::InvalidArgs.raw(), "over the vector bound");
    assert_eq!(run(3, [0x1000, 32, 0x2000, 8, 7, 0x3000]), 0, "a handle; zero is absent");
    // A handle fills its register (ADR-0005 Amendment 6, E1): no value is refused by decoding.
    assert_eq!(run(3, [0x1000, 32, 0x2000, 8, 1 << 32, 0x3000]), 0, "above 32 bits");
    assert_eq!(run(3, [0x1000, 32, 0x2000, 8, u64::MAX, 0x3000]), 0, "every bit");
    // A result buffer's capacity is clamped, never refused.
    assert_eq!(run(4, [0x1000, 0x2000, 0x3000, 100, 0, 0]), 0);
    assert_eq!(run(6, [5, 0, 0, 0, 0, 0]), 0);
    assert_eq!(run(6, [0xFFFF_FFFF_0000_0005, 0, 0, 0, 0, 0]), 0, "a handle's top half");
    // Vectors and arrays of structs: lengths in bytes are the wire size of each record.
    assert_eq!(run(10, [0x1000, 4, 0x2000, 0, 0, 0]), 0);
    assert_eq!(run(10, [0x1000, 5, 0x2000, 0, 0, 0]), k::Error::InvalidArgs.raw(), "over the vector bound");
    assert_eq!(run(11, [0x1000, 100, 0x2000, 0x3000, 0, 0]), 0);
    let log = calls.log.lock().expect("lock").clone();
    assert!(log.contains(&"records_in 1000 4 48 2000".to_string()), "{log:?}");
    assert!(log.contains(&"records_out 1000 4 48 2000 3000".to_string()), "clamped to the bound: {log:?}");
    assert!(log.contains(&format!("scalars 200 -2 7 -2 true One")), "{log:?}");
    assert!(log.contains(&format!("scalars 200 -2 7 0 true Minus")), "{log:?}");
    assert!(log.contains(&"modes 17 5 9".to_string()), "{log:?}");
    assert!(log.contains(&"modes 513 5 9".to_string()), "{log:?}");
    assert!(log.contains(&"buffers 1000 32 2000 8 32 None 3000".to_string()), "{log:?}");
    assert!(log.contains(&"buffers 1000 32 2000 8 32 Some((7, 0, 0)) 3000".to_string()), "{log:?}");
    assert!(log.contains(&"struct_io 1000 2000 3000 16 16".to_string()), "the capacity 100 is clamped to the bound 16: {log:?}");
    assert!(log.contains(&"rights 5 3 4".to_string()), "need read|write and a channel: {log:?}");
    // The whole register reaches the kernel's table, never a part of it (E1).
    let whole = [
        "rights 18446744069414584325 3 4",
        "buffers 1000 32 2000 8 32 Some((4294967296, 0, 0)) 3000",
        "buffers 1000 32 2000 8 32 Some((18446744073709551615, 0, 0)) 3000",
    ];
    for line in whole {
        assert!(log.contains(&line.to_string()), "a handle's top half was lost: {line}: {log:?}");
    }

    // A @reserved number answers not_supported without any implementation.
    assert_eq!(run(8, [0; 6]), k::Error::NotSupported.raw());
    assert_eq!(run(99, [0; 6]), k::Error::NotSupported.raw(), "an unknown number");
    // The capability gate.
    let denied = Calls { holds: false, log: Mutex::new(Vec::new()) };
    assert_eq!(status(cs::dispatch(&denied, 5, [0; 6])), k::Error::AccessDenied.raw());
    assert!(denied.log.lock().expect("lock").is_empty());
    assert_eq!(run(5, [0; 6]), 0);
}

fn sized_structs() {
    // `options`: u32 size, u16 a, u32 n, then from minor 1 a u64 b.
    assert_eq!(f::Options::BASE_SIZE, 12);
    assert_eq!(f::Options::SIZE, 24);
    assert_eq!(f::Options::SIZES, [12, 24]);
    assert_eq!(f::Options::SIZE_AT, 0);
    assert_eq!(f::Options::A_AT, 4);
    assert_eq!(f::Options::N_AT, 8);
    assert_eq!(f::Options::B_AT, 16);
    // A parameter's size must be exactly a version's.
    assert!(f::Options::accepts_param_size(12));
    assert!(f::Options::accepts_param_size(24));
    assert!(!f::Options::accepts_param_size(11));
    assert!(!f::Options::accepts_param_size(13));
    assert!(!f::Options::accepts_param_size(25));
    // A result only needs the oldest version's fields.
    assert!(f::Options::accepts_result_size(12));
    assert!(f::Options::accepts_result_size(100));
    assert!(!f::Options::accepts_result_size(11));
    assert_eq!(f::Options::writable(12), 12);
    assert_eq!(f::Options::writable(100), 24);

    // Padding is zeroed even over a buffer that held something else (§5.2).
    let value = f::Options { a: 0x0102, n: 7, b: Some(0x0102_0304_0506_0708) };
    let mut dirty = [0xFFu8; 24];
    dirty[0..4].copy_from_slice(&24u32.to_le_bytes());
    value.encode_fields(&mut dirty, 24).unwrap();
    assert_eq!(f::Options::decode(&dirty, 24, u16::MAX).unwrap(), value);
    assert_eq!(&dirty[6..8], &[0, 0], "the padding after `a`");

    // Encode then decode at both versions.
    let mut buffer = [0u8; 24];
    buffer[0..4].copy_from_slice(&24u32.to_le_bytes());
    value.encode_fields(&mut buffer, 24).unwrap();
    assert_eq!(f::Options::decode(&buffer, 24, u16::MAX).unwrap(), value);
    // The older caller's fields only; b stays absent and the kernel writes nothing past 12.
    let mut short = [0u8; 24];
    value.encode_fields(&mut short, 12).unwrap();
    assert_eq!(&short[12..], &[0u8; 12], "nothing past the caller's size");
    assert_eq!(
        f::Options::decode(&short, 12, u16::MAX).unwrap(),
        f::Options { a: 0x0102, n: 7, b: None }
    );
    // Padding is checked in the version it belongs to.
    let mut padded = buffer;
    padded[6] = 1;
    assert_eq!(f::Options::decode(&padded, 12, u16::MAX), Err(rt::WireError::Padding));
    let mut padded = buffer;
    padded[12] = 1;
    assert_eq!(f::Options::decode(&padded, 12, u16::MAX).map(|_| ()), Ok(()), "beyond this version");
    assert_eq!(f::Options::decode(&padded, 24, u16::MAX), Err(rt::WireError::Padding), "inside this version");
    // A short buffer or a size under the base is refused.
    assert_eq!(f::Options::decode(&buffer[..11], 11, u16::MAX), Err(rt::WireError::Size));
    assert_eq!(f::Options::decode(&buffer[..23], 24, u16::MAX), Err(rt::WireError::Size));

    // A plain struct is checked as a Fixed: its padding and size are exact.
    use vidl_generated::vidl_rt::Fixed;
    let pair = f::Pair { x: 0x0102, y: 3 };
    let mut bytes = [0u8; 4];
    pair.write(&mut bytes).unwrap();
    assert_eq!(bytes, [2, 1, 3, 0]);
    assert_eq!(f::Pair::read(&bytes, 0), Ok(pair));
    bytes[3] = 1;
    assert_eq!(f::Pair::read(&bytes, 0), Err(rt::WireError::Padding));
    assert_eq!(f::Pair::read(&bytes[..3], 0), Err(rt::WireError::Size));
    // An enum is closed, and a bits type's undeclared bits are refused.
    assert_eq!(f::Kind::read(&5i32.to_le_bytes(), 0), Err(rt::WireError::Enum));
    assert_eq!(f::Kind::read(&(-5i32).to_le_bytes(), 0), Ok(f::Kind::Minus));
    assert_eq!(f::Mode::read(&0x0200u16.to_le_bytes(), 0), Err(rt::WireError::Bits), "bit 9 arrived in minor 1");
    assert_eq!(f::Mode::read(&0x0200u16.to_le_bytes(), 1).map(|m| m.bits()), Ok(0x0200));
}

fn strings_are_checked_after_the_copy() {
    assert_eq!(rt::check_string(b"hello"), Ok("hello"));
    assert_eq!(rt::check_string(b""), Ok(""));
    assert_eq!(rt::check_string(&[0xFF, 0xFE]), Err(rt::WireError::Utf8));
    assert_eq!(rt::check_string(b"a\0b"), Err(rt::WireError::Nul));
}

fn main() {
    client_paths();
    records();
    scalar_results();
    strings_are_checked_after_the_copy();
    decoded_values();
    sized_structs();
    println!("syscall api: all checks passed");
}
