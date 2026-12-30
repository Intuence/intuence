//! Programs for the tests: a small writer of EXE files, and a second way to say what a program's
//! memory holds. `vnbf-pack` has the real writer, and nothing here is shared with it.

use crate::{Abi, Known, Plan, PlanError, Slot};
use vnbf_format::{Flags, NO_MERKLE, merkle_hash_blocks};

pub(crate) const PAGE: u64 = 4096;
pub(crate) const R: u32 = Flags::READ;
pub(crate) const RX: u32 = Flags::READ | Flags::EXECUTE;
pub(crate) const RW: u32 = Flags::READ | Flags::WRITE;
pub(crate) const RELRO: u32 = Flags::READ | Flags::WRITE | Flags::RELRO;

/// The `system.core` that everything here is bound against.
pub(crate) const CORE: [u8; 32] = [0xC0; 32];
/// What the release has.
pub(crate) const ABI: Abi = Abi {
    major: 1,
    oldest_minor: 2,
    newest_minor: 4,
};

/// One segment.
#[derive(Clone)]
pub(crate) struct Seg {
    pub(crate) flags: u32,
    pub(crate) at: u64,
    pub(crate) pages: u64,
    pub(crate) content: Vec<u8>,
}

/// Bytes that differ from place to place, none of them zero.
pub(crate) fn bytes(len: usize, seed: u8) -> Vec<u8> {
    (0..len)
        .map(|i| ((i.wrapping_mul(31) >> 3) as u8 ^ seed) | 1)
        .collect()
}

pub(crate) fn seg(flags: u32, at: u64, pages: u64, content: usize) -> Seg {
    let content = bytes(content, (at >> 12) as u8 ^ flags as u8);
    Seg {
        flags,
        at,
        pages,
        content,
    }
}

/// A program, and what the build says of it.
#[derive(Clone)]
pub(crate) struct Program {
    pub(crate) profile: u16,
    pub(crate) segments: Vec<Seg>,
    /// Each slot of the relocations, ascending. [`Program::put`] sets the number that it starts with.
    pub(crate) relocations: Vec<u64>,
    /// In place of the encoded `relocations`.
    pub(crate) raw_relocations: Option<Vec<u8>>,
    pub(crate) slots: Vec<Slot>,
    pub(crate) entry: u64,
    pub(crate) abi: (u16, u16),
    pub(crate) cpu_features: u64,
    pub(crate) span: u64,
    pub(crate) stack: u64,
    pub(crate) signed: bool,
    pub(crate) core: [u8; 32],
}

/// The usual program: read-only data of a page and a half, two pages of code, a page that is read-only
/// after relocation, a free page, and data of two pages with contents and two without.
pub(crate) fn program() -> Program {
    let mut p = Program {
        profile: 1,
        segments: vec![
            seg(R, 0, 2, 6000),
            seg(RX, 0x2000, 2, 8192),
            seg(RELRO, 0x4000, 1, 0x210),
            seg(RW, 0x6000, 4, 0x1230),
        ],
        relocations: vec![0x4000, 0x4008, 0x41F0, 0x6000, 0x6FF8, 0x7000, 0x7228],
        raw_relocations: None,
        slots: [(0x4010, 0), (0x4018, 0x30), (0x4208, 0xFFF)]
            .map(|(at, export)| Slot { at, export })
            .to_vec(),
        entry: 0x2010,
        abi: (1, 3),
        cpu_features: 0,
        span: 0xB000,
        stack: 8 * PAGE,
        signed: true,
        core: CORE,
    };
    for (i, at) in p.relocations.clone().into_iter().enumerate() {
        p.put(at, 0x2000 + 0x11 * i as u64);
    }
    for slot in p.slots.clone() {
        p.put(slot.at, 0);
    }
    p
}

/// A program of these segments alone, with no relocation and no import. It starts where its code does,
/// and spans to the end of the last one.
pub(crate) fn plain(segments: Vec<Seg>) -> Program {
    let code = segments.iter().find(|s| s.flags == RX).expect("some code");
    let last = segments.last().expect("a segment");
    Program {
        entry: code.at,
        span: last.at + last.pages * PAGE,
        relocations: vec![],
        slots: vec![],
        segments,
        ..program()
    }
}

impl Program {
    /// Puts a number into the contents at `at`.
    pub(crate) fn put(&mut self, at: u64, value: u64) {
        let home = self
            .segments
            .iter_mut()
            .find(|s| at >= s.at && at + 8 <= s.at + s.content.len() as u64)
            .expect("a segment with contents there");
        let into = (at - home.at) as usize;
        home.content[into..into + 8].copy_from_slice(&value.to_le_bytes());
    }

    /// The file.
    pub(crate) fn file(&self) -> Vec<u8> {
        file(self)
    }

    /// What the build writes into the service for `file`.
    pub(crate) fn known(&self, file: &[u8]) -> Known {
        let digest = file[48..112].try_into().unwrap();
        Known::new(digest, self.core, &self.slots).expect("not too many slots")
    }

    /// Why it is refused. `None` if it is taken.
    pub(crate) fn refused(&self) -> Option<PlanError> {
        let file = self.file();
        let known = self.known(&file);
        Plan::new(&file, &known, &CORE, ABI).err()
    }

    /// Whether it is taken, and what comes out of `look` then.
    pub(crate) fn planned<T>(&self, look: impl FnOnce(&Plan<'_>) -> T) -> T {
        let file = self.file();
        let known = self.known(&file);
        look(&Plan::new(&file, &known, &CORE, ABI).expect("a program that is taken"))
    }

    /// What the program finds at each byte from its base on, by the rules of VNBF §8.3 taken one after
    /// another over the whole of it: no parts, no pages, and no stream of relocations.
    pub(crate) fn memory(&self, base: u64, core: u64) -> Vec<u8> {
        let mut memory = vec![0; self.span as usize];
        for s in &self.segments {
            memory[s.at as usize..][..s.content.len()].copy_from_slice(&s.content);
        }
        let mut change = |at: u64, new: &dyn Fn(u64) -> u64| {
            let word = &mut memory[at as usize..][..8];
            let value = u64::from_le_bytes(word.try_into().unwrap());
            word.copy_from_slice(&new(value).to_le_bytes());
        };
        for at in &self.relocations {
            change(*at, &|value| value + base);
        }
        for slot in &self.slots {
            change(slot.at, &|_| core + slot.export);
        }
        memory
    }
}

// ------------------------------------------------------------------ the file

fn head(major: u8, value: u64) -> Vec<u8> {
    let major = major << 5;
    match value {
        0..=23 => vec![major | value as u8],
        24..=0xFF => vec![major | 24, value as u8],
        0x100..=0xFFFF => [&[major | 25][..], &(value as u16).to_be_bytes()].concat(),
        0x1_0000..=0xFFFF_FFFF => [&[major | 26][..], &(value as u32).to_be_bytes()].concat(),
        _ => [&[major | 27][..], &value.to_be_bytes()].concat(),
    }
}

fn uint(value: u64) -> Vec<u8> {
    head(0, value)
}

fn string(major: u8, bytes: &[u8]) -> Vec<u8> {
    [head(major, bytes.len() as u64), bytes.to_vec()].concat()
}

/// A map whose keys are 0, 1, 2 and so on.
fn map(values: &[Vec<u8>]) -> Vec<u8> {
    let mut out = head(5, values.len() as u64);
    for (key, value) in values.iter().enumerate() {
        out.extend(uint(key as u64));
        out.extend(value);
    }
    out
}

fn manifest(p: &Program) -> Vec<u8> {
    let toolchain = map(&[
        string(3, b"1.100.1"),
        string(3, b"0123456789abcdef0123456789abcdef01234567"),
        string(3, b"23.1.1"),
        string(2, &[0x22; 32]),
    ]);
    let (major, minor) = (u64::from(p.abi.0), u64::from(p.abi.1));
    map(&[
        uint(1),
        string(2, &[0x11; 32]),
        toolchain,
        uint(p.cpu_features),
        // Shadow stacks, and no IBT.
        map(&[vec![0xF5], vec![0xF4]]),
        uint(p.entry),
        [head(4, 2), uint(major), uint(minor)].concat(),
        uint(p.span),
        map(&[uint(p.stack), uint(p.stack)]),
    ])
}

/// The slots as addresses and bitmaps, the only way that VNBF allows (errata A24, P5 and P7).
pub(crate) fn encode(slots: &[u64]) -> Vec<u8> {
    let mut words = Vec::new();
    let mut base: Option<u64> = None;
    let mut rest = slots;
    while let Some((&at, behind)) = rest.split_first() {
        if let Some(from) = base {
            let covered = rest.partition_point(|slot| *slot < from + 63 * 8);
            let bits = rest[..covered]
                .iter()
                .fold(0u64, |bits, slot| bits | (1u64 << ((slot - from) / 8)));
            if bits != 0 {
                words.push((bits << 1) | 1);
                base = Some(from + 63 * 8);
                rest = &rest[covered..];
                continue;
            }
        }
        words.push(at);
        base = Some(at + 8);
        rest = behind;
    }
    words
        .iter()
        .flat_map(|word: &u64| word.to_le_bytes())
        .collect()
}

struct Sec {
    kind: u32,
    flags: u32,
    stored: Vec<u8>,
    memory: Option<(u64, u64)>,
    integrity: u8,
    merkle: u32,
    digest: [u8; 32],
}

fn section(kind: u32, integrity: u8, digest: u8, stored: Vec<u8>) -> Sec {
    Sec {
        kind,
        flags: Flags::REQUIRED,
        stored,
        memory: None,
        integrity,
        merkle: NO_MERKLE,
        digest: [digest; 32],
    }
}

fn file(p: &Program) -> Vec<u8> {
    let mut sections = vec![section(0x0001, 0, 0x33, manifest(p))];
    for s in &p.segments {
        let mut segment = section(0x0010, 1, 0x44, s.content.clone());
        segment.flags |= Flags::MAPPABLE | s.flags;
        segment.memory = Some((s.at, s.pages * PAGE));
        let blocks = merkle_hash_blocks(s.content.len() as u64);
        if blocks != 0 {
            segment.merkle = sections.len() as u32 + 1;
        }
        sections.push(segment);
        if blocks != 0 {
            let hashes = vec![0x55; (blocks * PAGE) as usize];
            sections.push(section(0x00F0, 2, 0, hashes));
        }
    }
    let relocations = p
        .raw_relocations
        .clone()
        .unwrap_or_else(|| encode(&p.relocations));
    if !relocations.is_empty() {
        sections.push(section(0x0011, 0, 0x66, relocations));
    }

    let mut table = Vec::new();
    let mut body = Vec::new();
    let start = (128 + 128 * sections.len()).next_multiple_of(4096);
    for s in &sections {
        let align = if s.memory.is_some() { 4096 } else { 8 };
        body.resize(body.len().next_multiple_of(align), 0);
        let size = s.stored.len() as u64;
        let (at, bytes) = s.memory.unwrap_or((0, size));
        table.extend(s.kind.to_le_bytes());
        table.extend(s.flags.to_le_bytes());
        for value in [(start + body.len()) as u64, size, size, at, bytes] {
            table.extend(value.to_le_bytes());
        }
        table.extend([0, s.integrity, 0, 0]);
        table.extend(s.merkle.to_le_bytes());
        table.extend([0; 8]);
        table.extend(s.digest);
        table.extend([0; 32]);
        body.extend(&s.stored);
    }
    let mut signature = (0, 0);
    if p.signed {
        body.resize(body.len().next_multiple_of(8), 0);
        signature = ((start + body.len()) as u64, 64);
        body.extend([0x5A; 64]);
    }

    let mut first = b"\x89VNBF\r\n\x1A".to_vec();
    first.extend([1, 0, 0, 0]);
    first.extend(p.profile.to_le_bytes());
    first.extend(128u16.to_le_bytes());
    first.extend(0u32.to_le_bytes());
    first.extend((sections.len() as u32).to_le_bytes());
    first.extend(128u64.to_le_bytes());
    let mut last = vec![1, 0];
    last.resize(16, 0);
    let mut digest = intuence_crypto::Sha512::new();
    for part in [&first, &last, &table] {
        digest.update(part);
    }

    let mut out = first;
    out.extend(u64::to_le_bytes(signature.0));
    out.extend(u64::to_le_bytes(signature.1));
    out.extend(digest.finalize());
    out.extend(last);
    out.extend(table);
    out.resize(start, 0);
    out.extend(body);
    out
}
