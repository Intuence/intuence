//! The console's device paths, read to tell a screen from the record (TASKS item 386).
//!
//! The firmware's `ConOut` variable (UEFI 2.11 §3.3) is the device path of the console output: one
//! instance for each device that makes it up, each instance ended by an end-of-instance node, the
//! last by the end-of-entire-path node (§10.2). Under QEMU those devices are the window and the
//! serial terminal whose output is the record.
//!
//! An instance with a UART node (§10.3.4: a messaging node, sub-type 14) is a serial terminal: the
//! loader writes it every line whole, as it writes the console today. Any other instance is a
//! screen: it gets a line's rows ([`crate::wrap`]). That is the split the coordinating session
//! ruled: breaks for the screen only, the record whole.
//!
//! Every node's length is checked before it is read: at least 4 bytes, the node's header, and
//! inside the buffer. A path in any other form is `None`, and the loader then writes through the
//! console as before, with no wrap and no clear.
#![forbid(unsafe_code)]

/// The end node's type, and its two sub-types (§10.2).
pub const END: u8 = 0x7F;
/// Sub-type of [`END`]: this instance ends, another follows.
pub const END_INSTANCE: u8 = 0x01;
/// Sub-type of [`END`]: the whole path ends.
pub const END_ENTIRE: u8 = 0xFF;
/// A messaging node's type (§10.3.4).
pub const MESSAGING: u8 = 0x03;
/// The UART node's sub-type under [`MESSAGING`].
pub const UART: u8 = 0x0E;
/// A node's header: type, sub-type and a little-endian 16-bit length that counts the header too.
pub const HEADER: usize = 4;
/// The most console devices the loader writes to one by one. With more, it writes through the
/// console as before.
pub const MAX_INSTANCES: usize = 8;
/// The end-of-entire-path node, as it ends an instance copied for `LocateDevicePath`.
pub const END_ENTIRE_NODE: [u8; HEADER] = [END, END_ENTIRE, HEADER as u8, 0];

/// What a console device is to the loader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A serial terminal: every line whole, as before.
    Record,
    /// A screen: a line's rows.
    Screen,
}

/// The nodes of one instance (its end node not included), each as `(type, sub-type, node)`, or
/// `None` at the first node whose length is out of form.
fn nodes(instance: &[u8]) -> impl Iterator<Item = Option<(u8, u8, &[u8])>> {
    let mut rest = Some(instance);
    core::iter::from_fn(move || {
        let r = rest?;
        if r.is_empty() {
            rest = None;
            return None;
        }
        let node = match r {
            [t, s, lo, hi, ..] => {
                let len = usize::from(u16::from_le_bytes([*lo, *hi]));
                match (len >= HEADER).then(|| r.get(..len)).flatten() {
                    Some(node) => {
                        rest = r.get(len..);
                        Some((*t, *s, node))
                    }
                    None => None,
                }
            }
            _ => None,
        };
        if node.is_none() {
            rest = None;
        }
        Some(node)
    })
}

/// The instances of the multi-instance device path `path`, each without its end node, in `out`,
/// and their number. `None` if `path` is out of form: a node shorter than its header or running
/// past the buffer, an end node of another sub-type or length, an empty instance, bytes after the
/// end-of-entire-path node, no such node, or more than [`MAX_INSTANCES`] instances.
pub fn instances<'a>(path: &'a [u8], out: &mut [&'a [u8]; MAX_INSTANCES]) -> Option<usize> {
    let mut count = 0;
    let mut start = 0;
    let mut at = 0;
    loop {
        let header = path.get(at..at + HEADER)?;
        let (t, s) = (header.first().copied()?, header.get(1).copied()?);
        let (low, high) = (header.get(2).copied()?, header.get(3).copied()?);
        let len = usize::from(u16::from_le_bytes([low, high]));
        if len < HEADER || at.checked_add(len)? > path.len() {
            return None;
        }
        if t == END {
            if len != HEADER || at == start {
                return None;
            }
            let slot = out.get_mut(count)?;
            *slot = path.get(start..at)?;
            count += 1;
            match s {
                END_INSTANCE => start = at + HEADER,
                END_ENTIRE if at + HEADER == path.len() => return Some(count),
                _ => return None,
            }
        }
        at += len;
    }
}

/// What the device of `instance` (without its end node) is: [`Kind::Record`] if a node of it is a
/// UART, else [`Kind::Screen`]. `None` if a node's length is out of form.
pub fn kind(instance: &[u8]) -> Option<Kind> {
    let mut record = false;
    for node in nodes(instance) {
        let (t, s, _) = node?;
        if t == MESSAGING && s == UART {
            record = true;
        }
    }
    Some(if record { Kind::Record } else { Kind::Screen })
}

/// `instance` followed by the end-of-entire-path node, in `buf`, as `LocateDevicePath` takes one
/// device path; `None` if `buf` is too small.
pub fn terminated<'b>(instance: &[u8], buf: &'b mut [u8]) -> Option<&'b [u8]> {
    let n = instance.len().checked_add(HEADER)?;
    let dst = buf.get_mut(..n)?;
    let (head, tail) = dst.split_at_mut(instance.len());
    head.copy_from_slice(instance);
    tail.copy_from_slice(&END_ENTIRE_NODE);
    Some(dst)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(t: u8, s: u8, body: &[u8]) -> Vec<u8> {
        let len = u16::try_from(HEADER + body.len()).unwrap();
        let mut v = vec![t, s];
        v.extend_from_slice(&len.to_le_bytes());
        v.extend_from_slice(body);
        v
    }

    /// PciRoot(0)/Pci(0x1F,0)/Acpi(PNP0501,0)/Uart(115200,8,N,1)/VenPcAnsi(): a serial terminal, as
    /// a console device path looks (§10.3).
    fn serial() -> Vec<u8> {
        [
            node(0x02, 0x01, &[0x41, 0xD0, 0x0A, 0x03, 0, 0, 0, 0]),
            node(0x01, 0x01, &[0x00, 0x1F]),
            node(0x02, 0x01, &[0x41, 0xD0, 0x01, 0x05, 0, 0, 0, 0]),
            node(MESSAGING, UART, &[0; 15]),
            node(MESSAGING, 0x0A, &[0xAA; 16]),
        ]
        .concat()
    }

    /// PciRoot(0)/Pci(0x2,0)/AcpiAdr(…): a display, as a screen's console path looks.
    fn display() -> Vec<u8> {
        [
            node(0x02, 0x01, &[0x41, 0xD0, 0x0A, 0x03, 0, 0, 0, 0]),
            node(0x01, 0x01, &[0x00, 0x02]),
            node(0x02, 0x03, &[0x00, 0x01, 0x01, 0x80]),
        ]
        .concat()
    }

    fn path(instances: &[Vec<u8>]) -> Vec<u8> {
        let mut v = Vec::new();
        for (i, inst) in instances.iter().enumerate() {
            v.extend_from_slice(inst);
            let last = i + 1 == instances.len();
            v.extend_from_slice(&[END, if last { END_ENTIRE } else { END_INSTANCE }, 4, 0]);
        }
        v
    }

    fn split(p: &[u8]) -> Option<Vec<Vec<u8>>> {
        let mut out = [&[][..]; MAX_INSTANCES];
        let n = instances(p, &mut out)?;
        Some(out[..n].iter().map(|s| s.to_vec()).collect())
    }

    #[test]
    fn a_screen_and_a_serial_terminal() {
        let p = path(&[display(), serial()]);
        let got = split(&p).expect("in form");
        assert_eq!(got, [display(), serial()]);
        assert_eq!(kind(&got[0]), Some(Kind::Screen));
        assert_eq!(kind(&got[1]), Some(Kind::Record));
    }

    #[test]
    fn one_instance() {
        assert_eq!(split(&path(&[display()])), Some(vec![display()]));
    }

    #[test]
    fn paths_out_of_form_are_none() {
        let good = path(&[display(), serial()]);
        // Truncated anywhere.
        for n in 0..good.len() {
            assert_eq!(split(&good[..n]), None, "{n}");
        }
        // A node shorter than its header.
        let mut short = good.clone();
        short[2] = 3;
        assert_eq!(split(&short), None);
        // Bytes after the end.
        let mut long = good.clone();
        long.push(0);
        assert_eq!(split(&long), None);
        // An end node of another sub-type, or longer than its header.
        assert_eq!(split(&[display(), vec![END, 0x02, 4, 0]].concat()), None);
        assert_eq!(
            split(&[display(), vec![END, END_ENTIRE, 5, 0, 0]].concat()),
            None
        );
        // An empty instance.
        assert_eq!(
            split(&[vec![END, END_INSTANCE, 4, 0], path(&[display()])].concat()),
            None
        );
        // More instances than the loader writes to one by one.
        assert_eq!(split(&path(&vec![display(); MAX_INSTANCES + 1])), None);
        assert!(split(&path(&vec![display(); MAX_INSTANCES])).is_some());
    }

    #[test]
    fn a_node_out_of_form_has_no_kind() {
        let mut inst = display();
        inst[2] = 2;
        assert_eq!(kind(&inst), None);
        let mut inst = serial();
        inst.push(0x01);
        assert_eq!(kind(&inst), None);
    }

    #[test]
    fn terminated_adds_the_end_of_entire_path_node() {
        let mut buf = [0u8; 64];
        let t = terminated(&display(), &mut buf).expect("fits");
        assert_eq!(t, [display(), END_ENTIRE_NODE.to_vec()].concat());
        let mut small = [0u8; 8];
        assert_eq!(terminated(&display(), &mut small), None);
    }
}
