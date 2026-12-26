//! TASKS items 350 and 367 (SF-42, SF-46; owner item 440): every located stop in the kernels that
//! `check` builds, on one closed list, and the walk from each image's roots that says which kinds
//! of root reach each of them.
//!
//! A *stop* is a call that passes a panic location: an overflow check, a bounds or slice check, a
//! range report, a division or remainder by zero, an explicit `panic!`, an `assert!`, an `unwrap`
//! or an `expect`. The kernel halts on each. The allocation-error handlers take no location; the
//! growth edges below hold them.
//!
//! # What `check` holds in each kernel image, on every run
//!
//! - **The stops** (`kernel_stops.tsv`): every located stop's kind, place (the file, the source
//!   line's trimmed text, the column), holder, count in each kernel, class, the kinds of root
//!   that reach it in each kernel, and its reason. A stop on no line, at another count, or
//!   reached by other kinds than its line says fails.
//! - **The classes** hold against the walk. "No path" (`NP`) is reached by nothing. "The
//!   kernel's own work, unread" (`KW`) is reached, but not from the calls and faults. "Test code
//!   (boot proofs)" (`TC`) is reached only by the boot processor after its first launch, in a
//!   holder on the closed list of proofs. Every stop the calls and faults reach was read: `U`
//!   (unreachable, with its bound), `I` (an invariant stop) or `NT` (no path, by type).
//! - **The indirect sites** (`kernel_stops_sites.tsv`): every indirect call or jump of a function
//!   the walk reaches is listed with its ordinal, its instruction, its holder's digest and the
//!   rule that gives its targets. The targets are computed from the image every run, by the rules
//!   the Founder session accepted in piece 1. A site on no line, a changed instruction, a changed
//!   holder, or a rule whose targets come out empty fails.
//! - **The growth edges:** every edge from a function the calls and faults reach into the
//!   allocation machinery that can end in `handle_alloc_error` or `capacity_overflow`, taken from
//!   the walk's full edges (indirect sites' targets included), is one of the listed reserved
//!   growths, whose holders and the functions their reading rests on are held by digest.
//! - **The digests** (`kernel_stops_digests.tsv`): the functions the list rests on by a digest of
//!   their whole normalised body: the one that sends the shootdown interrupts, which bounds
//!   `stack::reclaim`'s counts, every boot proof, and every function with a stop that was read
//!   (`read`; TASKS item 413). A function named like a proof that is not on the list fails, and so
//!   does one with a stop that was read and no digest here: nothing else would say that its body
//!   changed since.
//! - **The keyboard's files** (`kernel_stops_keys.rs`; TASKS item 420): no stop there has a message
//!   that can carry a value, whatever its line here says.
//!
//! The reaching definitions behind an `exact` site are not recomputed: they were read once, and
//! its holder's digest, with its callers' where the reading went through them, holds them.
//!
//! # A kernel change, step by step
//!
//! `check` refuses a kernel that needs other rows than the tables have. `cargo xtask kernel-stops`
//! (TASKS item 413, [`propose`]) makes the same comparison alone, in minutes, and writes the rows.
//! It never changes the tables in the tree.
//!
//! 1. **`cargo xtask kernel-stops --propose a`** writes into the new folder `a`: the three tables,
//!    `report.txt`, and what each kernel says by itself. "Nothing changes" ends it here.
//! 2. **If it says that calls must be read first,** each of them stands in
//!    `a/kernel_stops_sites.tsv` with the rule `?`. Read it in the kernel's listing. Write its rule,
//!    its targets and its reason, and take the mark away. Where a function's body changed, the
//!    report has its old rows beside today's. They are there for comparison alone, since nothing
//!    tells which old call is which new one.
//! 3. **`--tables a --propose b`** goes on from there. A rule can lead to functions that nothing
//!    reached before, so step 2 can come again.
//! 4. **Read every row that begins its last column with [`MARK`]**, in all three tables, and write
//!    what you found there: what changed, and why the class still holds. A stop with the class `?`
//!    is one that a system call or a fault reaches and that nobody has read. It is `U`, `I` or `NT`
//!    with its reason, or the kernel has to change. If a program, a device, the network or the
//!    firmware can set it off, nothing about it goes into a public text before the fix is on
//!    `main`: report it as `SECURITY.md` says.
//! 5. **`--tables b`** alone must say that both kernels hold the list. Then the three files replace
//!    those beside this one, in the commit that changes the kernel, and `check` has the last word.
//!
//! Four things to know:
//!
//! - **The tool takes no mark away.** A mark says that nobody has read the row since its facts
//!   changed, and [`table_failures`] refuses it.
//! - **More can change than you touched.** The compiler can build the callers of a changed function
//!   anew, with no trace in the source.
//! - **A digest covers one function.** If you change a check that a bound below rests on, read the
//!   rows that name the bound again.
//! - **A tidy report is no proof.** The proposal says what the images show under the list's rules.
//!   Whether a rule or a reason is right, only its reader can say.
//!
//! # The bounds that reasons name
//!
//! Some reasons rest on a bound that many rows share, by a name. Each holds for the files named
//! here.
//!
//! - **B-geometry** (`fbconsole.rs`): a `Screen` is 1 to 16,384 pixels wide and high, and a line of
//!   it has at least 4 bytes for each pixel. Its scale is at least 1, and it has at least one column
//!   and one row, which all fit the display at that scale.
//! - **B-cell** (`fbconsole.rs`): the row of a cell that is painted is below the rows, and its
//!   column at most the columns, and below them for a glyph.
//! - **B-stroke** (`fbconsole.rs`): while a stroke is painted, its `x` lies between its left and its
//!   right end and its `y` between its top and its bottom, and all four lie on the display. A
//!   glyph's stroke is one cell wide.
//! - **B-queue** (`linequeue.rs`): the start of a line queue is below its size `N`, and its length
//!   at most `N`. Text goes in only where `has_room` has said that it fits.
//! - **B-run** (`userspace.rs`): a range of pages is checked against the end of the user half before
//!   anything is done with it, so each record's page ends there at the latest.
//! - **B-records** (`userspace.rs`): a place among a space's records is at most their number, and
//!   one round takes at most `CHUNK` of them.
//! - **B-cursor** (`userspace.rs`): a round starts at the end of its range at the latest, so the
//!   last record that it takes doesn't come before the first.
//! - **B-sealed** (`userspace.rs`): the pages mapped from a sealed image are pages that the image
//!   has.
//! - **B-display** (`userspace.rs`): the display's memory ends at 2^52 at the latest, and the place
//!   where it is mapped is 0 or a checked run.
//! - **B-slot** (`stack.rs`): the number of a kernel stack's slot is one of the region's, and the
//!   whole region lies in its window, which ends far below 2^64.
//! - **B-pages** (`stack.rs`): a kernel stack has at most `MAX_PAGES` pages, which is half of its
//!   slot.
//! - **B-live** (`heap.rs`): the heap counts pages and bytes only while they are given out, so never
//!   more than the machine has.
//! - **B-slab** (`heap.rs`): the count of slabs is at most the table's size, a slab has at most as
//!   many blocks in use as it holds, and its page is a frame's address.
//! - **B-bit** (`heap.rs`): a block's bit is set for as long as the block is given out, and the
//!   counts rise and fall with it.
//! - **I-layout** (`heap.rs`): memory is freed with the layout that it was asked for with, which is
//!   `GlobalAlloc`'s contract, so what comes off a count was added before.
//! - **B-frames** (`frames.rs`): a frame's number is below `frames`, which is itself below 2^52,
//!   since it is an address divided by 4,096, and `free` is the number of frames whose bit is clear.
//! - **L-place** (`launch.rs`): the pages that get a random place fit between it and the end of
//!   their region: `PROGRAM_HIGH` for `system.core`, a program and a stack, and `RECORD_HIGH` for a
//!   start record.
//! - **L-check** (`launch.rs`, `program.rs`): a program's segments, slots and entry lie within its
//!   span, in order, and the span is at most 2 GiB.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;

use super::{Call, Image, Insn, Shape, ends_block, u16_at, u32_at, u64_at};
use crate::listed_names::keys;

#[path = "kernel_stops_propose.rs"]
pub(super) mod propose;

/// The list of stops.
const STOPS: &str = include_str!("kernel_stops.tsv");
/// The indirect sites of the reached functions, and the reserved growths.
const SITES: &str = include_str!("kernel_stops_sites.tsv");
/// The functions the list rests on, by digest.
const DIGESTS: &str = include_str!("kernel_stops_digests.tsv");

/// The list's three tables.
#[derive(Clone, Copy)]
pub(super) struct Data<'d> {
    pub(super) stops: &'d str,
    pub(super) sites: &'d str,
    pub(super) digests: &'d str,
}

impl Data<'static> {
    /// The tables as the repository holds them.
    pub(super) fn builtin() -> Self {
        Self {
            stops: STOPS,
            sites: SITES,
            digests: DIGESTS,
        }
    }
}

/// How the last column of a row begins that nobody has read since its facts changed (TASKS item 413).
/// The tool that proposes rows writes it, and only a person or a session that read the row takes it
/// away. It is not the word "unread", which reasons of the class `KW` have.
pub(super) const MARK: &str = "[NOT READ]";

/// Each table's name, its number of columns, and how many of the first ones are a row's key.
const TABLES: [(&str, usize, usize); 3] = [
    ("kernel_stops.tsv", 12, 5),
    ("kernel_stops_sites.tsv", 10, 3),
    ("kernel_stops_digests.tsv", 5, 2),
];

/// The three tables' names in the tree: the stops, the indirect sites and the digests.
pub(super) fn table_names() -> [&'static str; 3] {
    TABLES.map(|(name, _, _)| name)
}

impl<'d> Data<'d> {
    /// The three tables' texts, in [`TABLES`]' order.
    fn texts(&self) -> [&'d str; 3] {
        [self.stops, self.sites, self.digests]
    }
}

/// What the tables themselves get wrong, before any image is looked at (TASKS item 413): a row with
/// another number of columns, of a kernel there is not, that stands twice, or that gives no reason,
/// all of which the walk would skip or take in silence; and a row that still holds [`MARK`].
pub(super) fn table_failures(data: &Data<'_>) -> Vec<String> {
    let mut out = Vec::new();
    for ((name, columns, key), text) in TABLES.into_iter().zip(data.texts()) {
        let mut seen = BTreeSet::new();
        for c in rows(text) {
            let row = c[..key.min(c.len())].join(" ");
            if c.len() != columns {
                out.push(format!(
                    "{name}: a row with {} columns, and not {columns}: {row}",
                    c.len()
                ));
                continue;
            }
            // The stops' table has one row for both kernels; the other two name theirs first.
            if name != TABLES[0].0 && Which::of(c[0]).is_none() {
                out.push(format!("{name}: no kernel `{}`: {row}", c[0]));
            }
            if !seen.insert(c[..key].to_vec()) {
                out.push(format!("{name}: a row that stands twice: {row}"));
            }
            if c[columns - 1].trim().is_empty() {
                out.push(format!("{name}: a row without a reason: {row}"));
            }
            if c.iter().any(|cell| cell.contains(MARK)) {
                out.push(format!(
                    "{name}: nobody has read this row since it changed: read it, write the reason, take the mark {MARK} away: {row}"
                ));
            }
        }
    }
    out
}

/// Which kernel image: the list keeps a count and a reach for each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Which {
    Release,
    Alpha,
}

impl Which {
    const ALL: [Self; 2] = [Which::Release, Which::Alpha];

    /// The kernel that a table calls `name`.
    fn of(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|which| which.name() == name)
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Which::Release => "release",
            Which::Alpha => "alpha",
        }
    }

    fn slot(self) -> usize {
        match self {
            Which::Release => 0,
            Which::Alpha => 1,
        }
    }
}

/// The kinds of root, in the order the list writes them.
const ROOT_KINDS: [&str; 7] = ["R1", "R2", "R3", "R4", "R5", "R6ap", "R6bsp"];

// ---------------------------------------------------------------------------------------------
// Names
// ---------------------------------------------------------------------------------------------

/// A name with the crates' disambiguators (`Cs`, base-62 digits, `_`) left out.
pub(super) fn plain(name: &str) -> String {
    let b = name.as_bytes();
    let mut out = String::with_capacity(name.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'C' && b.get(i + 1) == Some(&b's') {
            let mut j = i + 2;
            while j < b.len() && b[j].is_ascii_alphanumeric() {
                j += 1;
            }
            if j > i + 2 && b.get(j) == Some(&b'_') {
                i = j + 1;
                continue;
            }
        }
        out.push(char::from(b[i]));
        i += 1;
    }
    out
}

/// The occurrences of `needle` in `name` not preceded by a digit.
fn ident_starts<'n>(name: &'n str, needle: &'n str) -> impl Iterator<Item = usize> + 'n {
    let b = name.as_bytes();
    name.match_indices(needle)
        .map(|(at, _)| at)
        .filter(move |&at| at == 0 || !b[at - 1].is_ascii_digit())
}

/// Whether `rest` is empty, a v0 crate root to the end (`C`, an optional `s…_`, a length, an
/// identifier), or a back-reference to the end (`B…_`).
fn crate_tail(rest: &str) -> bool {
    let b = rest.as_bytes();
    if b.is_empty() {
        return true;
    }
    let alnum_to = |mut j: usize| {
        while j < b.len() && b[j].is_ascii_alphanumeric() {
            j += 1;
        }
        j
    };
    if b[0] == b'B' {
        let j = alnum_to(1);
        return j + 1 == b.len() && b[j] == b'_';
    }
    if b[0] != b'C' {
        return false;
    }
    let digits_ident = |mut j: usize| -> bool {
        let d = j;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        j > d
            && j < b.len()
            && (b[j].is_ascii_alphabetic() || b[j] == b'_')
            && b[j..]
                .iter()
                .all(|c| c.is_ascii_alphanumeric() || *c == b'_')
    };
    if b.get(1) == Some(&b's') {
        let j = alnum_to(2);
        if b.get(j) == Some(&b'_') && digits_ident(j + 1) {
            return true;
        }
    }
    digits_ident(1)
}

/// A formatting trait's method: the identifier `fmt` last, but for an instantiating crate.
fn is_fmt(name: &str) -> bool {
    ident_starts(name, "3fmt").any(|at| crate_tail(&name[at + 4..]))
}

/// A method of `core::fmt::Write`, by its identifiers.
fn is_write(name: &str) -> bool {
    ["5Write9write_str", "5Write10write_char", "5Write9write_fmt"]
        .iter()
        .any(|w| name.contains(w))
}

/// A method of `Fn`, `FnMut` or `FnOnce`, by its identifiers.
fn fn_method(name: &str) -> bool {
    ["6FnOnce", "5FnMut", "2Fn"].iter().any(|t| {
        ident_starts(name, t).any(|at| {
            let rest = &name[at + t.len()..];
            ["9call_once", "8call_mut", "4call"]
                .iter()
                .any(|m| rest.contains(m))
        })
    })
}

/// A closure's body, or a method of `Fn`, `FnMut` or `FnOnce`.
fn fn_family(name: &str) -> bool {
    name.starts_with("_RNC") || name.starts_with("_RINC") || fn_method(name)
}

/// A function of the random crates (rule R-random).
fn is_random(name: &str) -> bool {
    name.contains("15intuence_random") || name.contains("14intuence_frame6random")
}

/// A per-CPU static's `FnOnce()` closure shim (rule P-percpu).
fn is_percpu_shim(name: &str) -> bool {
    const TAIL: &str = "_4core3ops8function6FnOnceuE9call_once";
    let b = name.as_bytes();
    name.starts_with("_RNvYNCNv")
        && name.match_indices("0INtNtNtCs").any(|(at, _)| {
            let (start, mut j) = (at + 10, at + 10);
            while j < b.len() && b[j].is_ascii_alphanumeric() {
                j += 1;
            }
            at >= 9 && j > start && name[j..].starts_with(TAIL)
        })
}

/// Named like a boot proof: the universe the closed list of proofs must cover.
fn proof_named(plain_name: &str) -> bool {
    plain_name.contains("proof") || plain_name.contains("prove")
}

/// The crate of a symbol's own path: its first crate root, if that is well formed.
fn first_crate(name: &str) -> Option<&str> {
    let b = name.as_bytes();
    let digits = |mut j: usize| -> Option<(usize, usize)> {
        let d = j;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        (j > d).then_some((d, j))
    };
    for (at, _) in name.match_indices('C') {
        let mut found = None;
        if b.get(at + 1) == Some(&b's') {
            let mut j = at + 2;
            while j < b.len() && b[j].is_ascii_alphanumeric() {
                j += 1;
            }
            if b.get(j) == Some(&b'_') {
                found = digits(j + 1);
            }
        }
        if found.is_none() {
            found = digits(at + 1);
        }
        let Some((d, e)) = found else { continue };
        let n: usize = name[d..e].parse().ok()?;
        let ident = name.get(e..e + n)?;
        let well_formed = ident
            .bytes()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == b'_')
            && ident
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'_');
        return well_formed.then_some(ident);
    }
    None
}

fn in_alloc_or_core(name: &str) -> bool {
    matches!(first_crate(name), Some("alloc" | "core"))
}

// ---------------------------------------------------------------------------------------------
// The model of an image
// ---------------------------------------------------------------------------------------------

/// One indirect call or jump: its ordinal among its function's, and its instruction's text.
#[derive(Clone, Debug)]
struct Site {
    ordinal: usize,
    at: u64,
    text: String,
    insn: usize,
}

/// A vtable's slots: each one's offset and function (the drop at 0, the methods from `0x18`).
type Slots = Vec<(u64, usize)>;

/// The image as the walk reads it.
struct Model<'a> {
    image: &'a Image,
    insns: &'a [Insn],
    names: Vec<String>,
    plain_names: Vec<String>,
    by_name: HashMap<String, usize>,
    by_plain: HashMap<String, Vec<usize>>,
    ranges: Vec<Option<(usize, usize)>>,
    edges: Vec<BTreeSet<usize>>,
    callers: Vec<BTreeSet<usize>>,
    /// Each function's direct calls and outgoing jumps: their address and target.
    calls_at: Vec<Vec<(u64, usize)>>,
    /// The address of the first call to each function.
    first_call: Vec<Option<u64>>,
    sites: Vec<Vec<Site>>,
    /// The functions whose address each function's code computes.
    taken: Vec<BTreeSet<usize>>,
    /// The vtables whose address each function's code computes.
    vt_refs: Vec<BTreeSet<u64>>,
    vtables: BTreeMap<u64, Slots>,
    /// The vtables code or a relocation names.
    vt_any: BTreeSet<u64>,
    /// Each relocation outside the vtables' slots that names a function, by its place.
    data_fn_place: BTreeMap<u64, usize>,
    data_fns: BTreeSet<usize>,
    /// The functions whose address code stores into a field at each offset.
    field_store: BTreeMap<u64, BTreeSet<usize>>,
    /// The functions whose address a data object holds at each offset.
    data_at_offset: BTreeMap<u64, BTreeSet<usize>>,
    /// Every symbol's name, by its address.
    names_at: HashMap<u64, Vec<String>>,
    digests: Vec<Option<String>>,
}

/// The ELF symbol table: each entry's address, size, type and name.
fn symbol_table(bytes: &[u8]) -> Vec<(u64, u64, u8, String)> {
    let mut out = Vec::new();
    let (Some(table), Some(entry), Some(count)) = (
        u64_at(bytes, 0x28),
        u16_at(bytes, 0x3A),
        u16_at(bytes, 0x3C),
    ) else {
        return out;
    };
    let entry = u64::from(entry);
    for i in 0..u64::from(count) {
        let h = table + i * entry;
        if u32_at(bytes, h + 4) != Some(2) {
            continue;
        }
        let (Some(offset), Some(size), Some(link)) = (
            u64_at(bytes, h + 24),
            u64_at(bytes, h + 32),
            u32_at(bytes, h + 40),
        ) else {
            continue;
        };
        let Some(strings) = u64_at(bytes, table + u64::from(link) * entry + 24) else {
            continue;
        };
        for k in 0..size / 24 {
            let at = offset + 24 * k;
            let (Some(name), Some(info), Some(value), Some(length)) = (
                u32_at(bytes, at),
                usize::try_from(at + 4).ok().and_then(|i| bytes.get(i)),
                u64_at(bytes, at + 8),
                u64_at(bytes, at + 16),
            ) else {
                continue;
            };
            let Some(rest) = usize::try_from(strings + u64::from(name))
                .ok()
                .and_then(|s| bytes.get(s..))
            else {
                continue;
            };
            let end = rest.iter().position(|&c| c == 0).unwrap_or(0);
            out.push((
                value,
                length,
                info & 0xF,
                String::from_utf8_lossy(&rest[..end]).into_owned(),
            ));
        }
    }
    out
}

impl<'a> Model<'a> {
    fn new(image: &'a Image, insns: &'a [Insn], calls: &[Call]) -> Self {
        let n = image.symbols.len();
        let names: Vec<String> = image.symbols.iter().map(|(_, s)| s.clone()).collect();
        let plain_names: Vec<String> = names.iter().map(|s| plain(s)).collect();
        let by_name = names
            .iter()
            .enumerate()
            .map(|(i, s)| (s.clone(), i))
            .collect();
        let mut by_plain: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, p) in plain_names.iter().enumerate() {
            by_plain.entry(p.clone()).or_default().push(i);
        }
        let func_at = |a: u64| image.symbols.binary_search_by_key(&a, |(s, _)| *s).ok();
        let mut ranges: Vec<Option<(usize, usize)>> = vec![None; n];
        let mut holder_of = Vec::with_capacity(insns.len());
        for (i, insn) in insns.iter().enumerate() {
            let f = image.holder(insn.at).map(|(f, _)| f);
            holder_of.push(f);
            if let Some(f) = f {
                let r = ranges[f].get_or_insert((i, i + 1));
                r.1 = i + 1;
            }
        }
        let mut edges = vec![BTreeSet::new(); n];
        let mut calls_at = vec![Vec::new(); n];
        let mut first_call: Vec<Option<u64>> = vec![None; n];
        for c in calls {
            let (Some((f, _)), Some(g)) = (image.holder(c.at), c.target.and_then(func_at)) else {
                continue;
            };
            edges[f].insert(g);
            calls_at[f].push((c.at, g));
            let first = first_call[g].get_or_insert(c.at);
            *first = (*first).min(c.at);
        }
        let mut callers = vec![BTreeSet::new(); n];
        for (f, ts) in edges.iter().enumerate() {
            for &t in ts {
                callers[t].insert(f);
            }
        }
        let mut sites: Vec<Vec<Site>> = vec![Vec::new(); n];
        for (i, insn) in insns.iter().enumerate() {
            if insn.op != "call" && insn.op != "jmp" {
                continue;
            }
            let Some(f) = holder_of[i] else { continue };
            if image.target(insns, i, f).is_some()
                || (insn.op == "jmp" && insn.operands.starts_with("0x"))
            {
                continue;
            }
            let ordinal = sites[f].len();
            sites[f].push(Site {
                ordinal,
                at: insn.at,
                text: format!("{} {}", insn.op, insn.operands),
                insn: i,
            });
        }
        // Vtables, as piece 1 read them: a base with no relocation in its size and alignment
        // words, plausible values there, a drop or none at 0, and a method at `0x18`.
        let empty = HashMap::new();
        let relocations = match &image.shape {
            Shape::Elf { relocations, .. } => relocations,
            Shape::Pe { .. } => &empty,
        };
        let relocated = |at: u64| relocations.contains_key(&at);
        let function_at = |at: u64| relocations.get(&at).and_then(|a| func_at(*a));
        let plausible = |base: u64| -> bool {
            if !base.is_multiple_of(8) || relocated(base + 8) || relocated(base + 16) {
                return false;
            }
            let (Some(size), Some(align)) = (image.pointer(base + 8), image.pointer(base + 16))
            else {
                return false;
            };
            let drop_ok = match image.pointer(base) {
                Some(0) => true,
                Some(a) => relocated(base) && func_at(a).is_some(),
                None => false,
            };
            drop_ok
                && align.is_power_of_two()
                && align <= 4096
                && size.is_multiple_of(align)
                && size < (1 << 32)
        };
        let mut bases: Vec<u64> = relocations
            .keys()
            .filter_map(|p| p.checked_sub(24))
            .filter(|b| function_at(b + 24).is_some() && plausible(*b))
            .collect();
        bases.sort_unstable();
        bases.dedup();
        let mut vtables = BTreeMap::new();
        let mut in_vtable = BTreeSet::new();
        for &b in &bases {
            let mut slots = Vec::new();
            if let Some(d) = function_at(b) {
                slots.push((0, d));
                in_vtable.insert(b);
            }
            let mut k = 24;
            while let Some(f) = function_at(b + k) {
                slots.push((k, f));
                in_vtable.insert(b + k);
                k += 8;
            }
            vtables.insert(b, slots);
        }
        let mut taken = vec![BTreeSet::new(); n];
        let mut vt_refs = vec![BTreeSet::new(); n];
        let mut field_store: BTreeMap<u64, BTreeSet<usize>> = BTreeMap::new();
        for (i, insn) in insns.iter().enumerate() {
            if (insn.op != "lea" && insn.op != "mov") || !insn.operands.contains("[rip") {
                continue;
            }
            let Some(a) = insn.computed else { continue };
            let g = func_at(a);
            if let Some(f) = holder_of[i] {
                if let Some(g) = g {
                    taken[f].insert(g);
                }
                if vtables.contains_key(&a) {
                    vt_refs[f].insert(a);
                }
            }
            // A function's address loaded, then stored into a field within 12 instructions.
            if insn.op == "lea"
                && let Some(g) = g
                && let Some((reg, _)) = insn.operands.split_once(", ")
            {
                for next in insns[i + 1..].iter().take(12) {
                    if next.op != "mov" {
                        continue;
                    }
                    let Some((dst, src)) = next.operands.split_once(", ") else {
                        continue;
                    };
                    if src == reg
                        && dst.starts_with("qword ptr [")
                        && !(next.computed.is_some() && dst.contains("[rip"))
                    {
                        let k = dst
                            .strip_suffix(']')
                            .and_then(|d| d.rsplit_once("+ 0x"))
                            .and_then(|(_, h)| u64::from_str_radix(h, 16).ok())
                            .unwrap_or(0);
                        field_store.entry(k).or_default().insert(g);
                    }
                    if dst == reg {
                        break;
                    }
                }
            }
        }
        let mut vt_any: BTreeSet<u64> = vt_refs.iter().flatten().copied().collect();
        let mut data_fn_place = BTreeMap::new();
        for (place, addend) in relocations {
            if vtables.contains_key(addend) {
                vt_any.insert(*addend);
            } else if !in_vtable.contains(place)
                && let Some(g) = func_at(*addend)
            {
                data_fn_place.insert(*place, g);
            }
        }
        let data_fns = data_fn_place.values().copied().collect();
        let table = symbol_table(&image.bytes);
        let mut objects: Vec<(u64, u64)> = table
            .iter()
            .filter(|(_, _, kind, _)| *kind == 1)
            .map(|(v, s, _, _)| (*v, *s))
            .collect();
        objects.sort_unstable();
        let mut data_at_offset: BTreeMap<u64, BTreeSet<usize>> = BTreeMap::new();
        for (&place, &g) in &data_fn_place {
            let i = objects.partition_point(|(s, _)| *s <= place);
            if let Some(&(start, size)) = i.checked_sub(1).and_then(|i| objects.get(i))
                && place < start + size.max(1)
            {
                data_at_offset.entry(place - start).or_default().insert(g);
            }
        }
        let mut names_at: HashMap<u64, Vec<String>> = HashMap::new();
        for (value, _, _, name) in table {
            if value != 0 {
                names_at.entry(value).or_default().push(name);
            }
        }
        Self {
            image,
            insns,
            names,
            plain_names,
            by_name,
            by_plain,
            ranges,
            edges,
            callers,
            calls_at,
            first_call,
            sites,
            taken,
            vt_refs,
            vtables,
            vt_any,
            data_fn_place,
            data_fns,
            field_store,
            data_at_offset,
            names_at,
            digests: vec![None; n],
        }
    }

    fn func_at(&self, a: u64) -> Option<usize> {
        self.image
            .symbols
            .binary_search_by_key(&a, |(s, _)| *s)
            .ok()
    }

    fn body(&self, f: usize) -> &'a [Insn] {
        match self.ranges.get(f).copied().flatten() {
            Some((a, b)) => &self.insns[a..b],
            None => &[],
        }
    }

    /// One instruction of `f`, normalised: its operation and operands, with a branch inside the
    /// function as its distance from the start, a branch out as its target's plain name, a
    /// `rip`-relative operand as `[rip]` with the function it names (or whose address its slot
    /// holds), and no address otherwise.
    fn normal(&self, f: usize, insn: &Insn) -> String {
        let body = self.body(f);
        let start = body.first().map_or(0, |i| i.at);
        let end = body.last().map_or(0, |i| i.at + 1);
        let name = |a: u64| self.func_at(a).map(|g| self.plain_names[g].clone());
        let mut ops = insn.operands.clone();
        if let Some(hex) = ops.strip_prefix("0x") {
            let addr =
                u64::from_str_radix(hex.split_whitespace().next().unwrap_or(""), 16).unwrap_or(0);
            ops = if (start..end).contains(&addr) {
                format!("+{:#x}", addr - start)
            } else {
                format!("<{}>", name(addr).unwrap_or_else(|| "?".into()))
            };
        } else if let Some(at) = ops.find("[rip") {
            let close = ops[at..].find(']').map_or(ops.len(), |c| at + c + 1);
            let named = insn
                .computed
                .and_then(|a| {
                    name(a).or_else(|| {
                        self.image
                            .pointer(a)
                            .and_then(name)
                            .map(|n| format!("*{n}"))
                    })
                })
                .unwrap_or_default();
            ops = format!("{}[rip {named}]{}", &ops[..at], &ops[close..]);
        }
        format!("{} {ops}", insn.op)
    }

    /// The function's body, each instruction [normalised](Self::normal), one to a line.
    fn normalised(&self, f: usize) -> String {
        self.body(f)
            .iter()
            .map(|insn| self.normal(f, insn) + "\n")
            .collect()
    }

    /// A site's instruction, as the list holds it.
    fn site_text(&self, f: usize, site: &Site) -> String {
        self.normal(f, &self.insns[site.insn])
    }

    /// The digest of [`normalised`](Self::normalised): SHA-256's first 16 hexadecimal digits.
    fn digest(&mut self, f: usize) -> String {
        if let Some(d) = &self.digests[f] {
            return d.clone();
        }
        let d = intuence_crypto::Sha256::digest(self.normalised(f).as_bytes());
        let d: String = d.iter().take(8).map(|b| format!("{b:02x}")).collect();
        self.digests[f] = Some(d.clone());
        d
    }

    /// The functions whose name ends with `suffix`.
    fn named(&self, suffix: &str) -> BTreeSet<usize> {
        self.names
            .iter()
            .enumerate()
            .filter(|(_, n)| n.ends_with(suffix))
            .map(|(i, _)| i)
            .collect()
    }

    /// The one function with this plain name, or why not.
    fn unique(&self, plain_name: &str) -> std::result::Result<usize, &'static str> {
        match self.by_plain.get(plain_name).map(Vec::as_slice) {
            Some([f]) => Ok(*f),
            Some(_) => Err("names more than one function"),
            None => Err("is not in the image"),
        }
    }

    fn ancestors(&self, f: usize) -> BTreeSet<usize> {
        let mut seen = BTreeSet::from([f]);
        let mut todo = vec![f];
        while let Some(g) = todo.pop() {
            for &c in &self.callers[g] {
                if seen.insert(c) {
                    todo.push(c);
                }
            }
        }
        seen
    }

    /// The functions that call `f`, directly or through callers, up to `depth` levels.
    fn callers_within(&self, f: usize, depth: usize) -> BTreeSet<usize> {
        let mut out = BTreeSet::new();
        let mut front = BTreeSet::from([f]);
        for _ in 0..depth {
            front = front
                .iter()
                .flat_map(|g| self.callers[*g].iter().copied())
                .filter(|c| !out.contains(c))
                .collect();
            out.extend(front.iter().copied());
        }
        out
    }

    fn plain_reach(&self, roots: &BTreeSet<usize>) -> BTreeSet<usize> {
        let mut seen = roots.clone();
        let mut todo: Vec<usize> = roots.iter().copied().collect();
        while let Some(f) = todo.pop() {
            for &t in &self.edges[f] {
                if seen.insert(t) {
                    todo.push(t);
                }
            }
        }
        seen
    }

    fn vtable_fns(&self) -> BTreeSet<usize> {
        self.vtables.values().flatten().map(|(_, f)| *f).collect()
    }

    fn slot_names(&self, base: u64) -> impl Iterator<Item = &str> {
        self.vtables
            .get(&base)
            .into_iter()
            .flatten()
            .map(|(_, f)| self.names[*f].as_str())
    }

    fn slot_fns(&self, base: u64) -> impl Iterator<Item = usize> + '_ {
        self.vtables
            .get(&base)
            .into_iter()
            .flatten()
            .map(|(_, f)| *f)
    }
}

// ---------------------------------------------------------------------------------------------
// The escape analysis (piece 1's `escape.py` and `data_escape.py`)
// ---------------------------------------------------------------------------------------------

/// A register's 64-bit name.
fn reg64(s: &str) -> Option<&'static str> {
    const REGS: [(&str, &[&str]); 16] = [
        ("rax", &["rax", "eax", "ax", "al"]),
        ("rbx", &["rbx", "ebx", "bx", "bl"]),
        ("rcx", &["rcx", "ecx", "cx", "cl"]),
        ("rdx", &["rdx", "edx", "dx", "dl"]),
        ("rsi", &["rsi", "esi", "si", "sil"]),
        ("rdi", &["rdi", "edi", "di", "dil"]),
        ("rbp", &["rbp", "ebp", "bp"]),
        ("rsp", &["rsp", "esp", "sp"]),
        ("r8", &["r8", "r8d", "r8w", "r8b"]),
        ("r9", &["r9", "r9d", "r9w", "r9b"]),
        ("r10", &["r10", "r10d", "r10w", "r10b"]),
        ("r11", &["r11", "r11d", "r11w", "r11b"]),
        ("r12", &["r12", "r12d", "r12w", "r12b"]),
        ("r13", &["r13", "r13d", "r13w", "r13b"]),
        ("r14", &["r14", "r14d", "r14w", "r14b"]),
        ("r15", &["r15", "r15d", "r15w", "r15b"]),
    ];
    let s = s.trim();
    REGS.iter()
        .find(|(_, aliases)| aliases.contains(&s))
        .map(|(r, _)| *r)
}

const ARGS: [&str; 6] = ["rdi", "rsi", "rdx", "rcx", "r8", "r9"];
const CALLER_SAVED: [&str; 9] = ["rax", "rcx", "rdx", "rsi", "rdi", "r8", "r9", "r10", "r11"];
/// The parameters a summary covers: the argument registers in piece 1's order, and the first
/// four stack slots.
const PARAMS: [&str; 10] = [
    "r8", "r9", "rcx", "rdi", "rdx", "rsi", "stack0", "stack1", "stack2", "stack3",
];

/// The inside of an operand's first `[…]`.
fn mem(s: &str) -> Option<&str> {
    let a = s.find('[')?;
    let b = s[a..].find(']')? + a;
    (b > a + 1).then(|| &s[a + 1..b])
}

/// The base register of a memory operand's inside: its first word.
fn base_register(m: &str) -> Option<&'static str> {
    m.trim().split([' ', '+', '-', '*']).next().and_then(reg64)
}

/// A slot of the function's own frame: `rbp` or `rsp`, plus or minus a constant.
fn frame_slot(m: &str) -> bool {
    let m = m.trim();
    let Some(rest) = m.strip_prefix("rbp").or_else(|| m.strip_prefix("rsp")) else {
        return false;
    };
    if rest.is_empty() {
        return true;
    }
    let Some(k) = rest
        .strip_prefix(" + ")
        .or_else(|| rest.strip_prefix(" - "))
    else {
        return false;
    };
    match k.strip_prefix("0x") {
        Some(h) => {
            !h.is_empty()
                && h.bytes()
                    .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
        }
        None => !k.is_empty() && k.bytes().all(|c| c.is_ascii_digit()),
    }
}

/// An operand list split at the commas outside brackets.
fn operands(ops: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut depth, mut start) = (0i32, 0);
    for (i, c) in ops.char_indices() {
        match c {
            '[' => depth += 1,
            ']' => depth -= 1,
            ',' if depth == 0 => {
                out.push(ops[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    if !ops.trim().is_empty() {
        out.push(ops[start..].trim());
    }
    out
}

/// The registers the operands name: whole words of lower-case letters and digits.
fn registers_in(ops: &str) -> BTreeSet<&'static str> {
    ops.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter(|w| {
            !w.is_empty()
                && w.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
        .filter_map(reg64)
        .collect()
}

/// A stack argument slot `rsp`, or `rsp + 0x…`, as its parameter's number.
fn stack_param(x: &str) -> Option<u64> {
    if x == "rsp" {
        return Some(0);
    }
    let k = x.strip_prefix("rsp + 0x")?;
    u64::from_str_radix(k, 16).ok().map(|k| k / 8)
}

fn param_key(x: &str) -> String {
    if ARGS.contains(&x) {
        x.to_string()
    } else {
        format!("stack{}", stack_param(x).unwrap_or(0))
    }
}

/// What may hold the tracked value: registers and frame slots, by their text.
type Held = BTreeSet<String>;

/// Whether a value held at the start of `body` (in `init`), or loaded at `body[from]`, may leave
/// the function's frame: stored through any base but the frame, returned, passed to an indirect
/// call or jump, passed to a function the image does not list, or passed to one whose summary
/// keeps it. A use the analysis can't place counts as leaving.
fn escapes(
    m: &Model<'_>,
    body: &[Insn],
    from: Option<usize>,
    init: Held,
    keeps: &HashMap<usize, BTreeSet<&'static str>>,
) -> bool {
    let addr_i: HashMap<u64, usize> = body.iter().enumerate().map(|(i, x)| (x.at, i)).collect();
    let target_of = |insn: &Insn| -> Option<u64> {
        let hex = insn.operands.strip_prefix("0x")?;
        u64::from_str_radix(hex.split_whitespace().next()?, 16).ok()
    };
    let succ = |i: usize| -> Vec<usize> {
        let insn = &body[i];
        let next: Vec<usize> = if i + 1 < body.len() {
            vec![i + 1]
        } else {
            vec![]
        };
        let inside = target_of(insn).and_then(|t| addr_i.get(&t).copied());
        if insn.op == "jmp" {
            inside.into_iter().collect()
        } else if insn.op.starts_with('j') && target_of(insn).is_some() {
            next.into_iter().chain(inside).collect()
        } else if insn.op.starts_with("ret") || insn.op == "ud2" || insn.op == "int3" {
            vec![]
        } else {
            next
        }
    };
    // Whether the callee at `t` keeps the parameter `key`: one with no body, or an address that
    // starts no function, does.
    let keeps_param = |t: u64, key: &str| -> bool {
        match m.func_at(t) {
            Some(g) if !m.body(g).is_empty() => keeps.get(&g).is_some_and(|k| k.contains(key)),
            _ => true,
        }
    };
    let start = from.map_or(0, |i| i + 1);
    if start >= body.len() {
        return false;
    }
    let mut seen_in: HashMap<usize, Held> = HashMap::from([(start, init)]);
    let mut work = vec![start];
    while let Some(i) = work.pop() {
        let cur = seen_in.get(&i).cloned().unwrap_or_default();
        if cur.is_empty() {
            continue;
        }
        let insn = &body[i];
        let op = insn.op.as_str();
        let opnds = operands(&insn.operands);
        let mut out = cur.clone();
        let uses: BTreeSet<&str> = registers_in(&insn.operands)
            .into_iter()
            .filter(|r| cur.contains(*r))
            .collect();
        let slots_used = opnds.iter().filter_map(|o| mem(o)).any(|s| cur.contains(s));
        let passed: Vec<&String> = cur
            .iter()
            .filter(|x| ARGS.contains(&x.as_str()) || stack_param(x).is_some())
            .collect();
        let through = reg64(&insn.operands).is_some_and(|r| cur.contains(r));
        match op {
            "mov" | "movq" | "movabs" if opnds.len() == 2 => {
                let (d, s) = (opnds[0], opnds[1]);
                if let Some(dm) = mem(d) {
                    if reg64(s).is_some_and(|r| cur.contains(r)) {
                        if !frame_slot(dm) {
                            return true;
                        }
                        out.insert(dm.to_string());
                    } else if cur.contains(dm) && frame_slot(dm) {
                        out.remove(dm);
                    }
                } else if let Some(dr) = reg64(d) {
                    // A load through a tracked pointer may load the value: a struct that holds
                    // it was passed by its address (the correction to piece 1, owner item 440).
                    let through_pointer = mem(s)
                        .and_then(base_register)
                        .is_some_and(|b| b != "rbp" && b != "rsp" && cur.contains(b));
                    if reg64(s).is_some_and(|r| cur.contains(r))
                        || mem(s).is_some_and(|x| cur.contains(x))
                        || through_pointer
                    {
                        out.insert(dr.to_string());
                    } else {
                        out.remove(dr);
                    }
                }
            }
            "lea" if opnds.len() == 2 => {
                if let Some(dr) = reg64(opnds[0]) {
                    // The address of any frame slot while one is tracked may be the address of a
                    // struct around it (the same correction).
                    let frame_tracked = cur
                        .iter()
                        .any(|x| x.starts_with("rbp") || x.starts_with("rsp"));
                    if mem(opnds[1])
                        .is_some_and(|x| cur.contains(x) || (frame_tracked && frame_slot(x)))
                    {
                        out.insert(dr.to_string());
                    } else {
                        out.remove(dr);
                    }
                }
            }
            "push" => {
                if through {
                    out.insert("push".to_string());
                }
            }
            "cmp" | "test" => {}
            "call" => {
                match target_of(insn).filter(|t| m.func_at(*t).is_some()) {
                    Some(t) => {
                        if passed.iter().any(|x| keeps_param(t, &param_key(x))) {
                            return true;
                        }
                    }
                    None => {
                        if !passed.is_empty() && !through {
                            return true;
                        }
                    }
                }
                for r in CALLER_SAVED {
                    out.remove(r);
                }
            }
            "jmp" => match target_of(insn) {
                Some(t) if !addr_i.contains_key(&t) => {
                    if passed.iter().any(|x| keeps_param(t, &param_key(x))) {
                        return true;
                    }
                }
                Some(_) => {}
                None => {
                    if !passed.is_empty() && !through {
                        return true;
                    }
                }
            },
            _ if op.starts_with("ret") => {
                if cur.contains("rax") {
                    return true;
                }
            }
            _ => {
                let dr = opnds.first().and_then(|o| reg64(o));
                let used: BTreeSet<&str> = uses
                    .iter()
                    .copied()
                    .filter(|r| *r != "rbp" && *r != "rsp")
                    .collect();
                if !used.is_empty() || slots_used {
                    let arithmetic = [
                        "xor", "sub", "add", "and", "or", "shl", "shr", "sar", "imul", "not",
                        "neg", "cmov", "xchg", "bt", "set", "movzx", "movsx",
                    ]
                    .iter()
                    .any(|p| op.starts_with(p));
                    // Arithmetic on the address itself, and nothing else tracked: no longer a
                    // code address.
                    let only_dst = dr.is_some_and(|d| {
                        let mut want = BTreeSet::new();
                        if cur.contains(d) {
                            want.insert(d);
                        }
                        used == want
                    });
                    if arithmetic && op != "xchg" && only_dst {
                        if let Some(d) = dr {
                            out.remove(d);
                        }
                    } else if op.starts_with("cmov") || op.starts_with("xchg") {
                        return true;
                    } else if let Some(dm) = opnds.first().and_then(|o| mem(o)) {
                        if opnds[1..]
                            .iter()
                            .any(|o| reg64(o).is_some_and(|r| cur.contains(r)))
                            && !frame_slot(dm)
                        {
                            return true;
                        }
                    } else if let Some(d) = dr {
                        out.remove(d);
                    }
                } else if let Some(d) = dr {
                    out.remove(d);
                }
            }
        }
        for j in succ(i) {
            let entry = seen_in.entry(j).or_default();
            let before = entry.len();
            entry.extend(out.iter().cloned());
            if entry.len() != before {
                work.push(j);
            }
        }
    }
    false
}

/// Every closure body or `Fn`-family method whose address leaves the frame of the function that
/// takes it, in code or in data.
fn escaping(m: &Model<'_>) -> BTreeSet<usize> {
    let fn_vt: BTreeSet<u64> = m
        .vtables
        .keys()
        .copied()
        .filter(|b| m.slot_names(*b).any(fn_family))
        .collect();
    let init_of = |k: &str| -> Held {
        match k.strip_prefix("stack") {
            Some(n) => {
                let n: u64 = n.parse().unwrap_or(0);
                BTreeSet::from([format!("rbp + {:#x}", 16 + 8 * n)])
            }
            None => BTreeSet::from([k.to_string()]),
        }
    };
    let mut keeps: HashMap<usize, BTreeSet<&'static str>> = HashMap::new();
    for _round in 0..8 {
        let mut changed = false;
        for f in 0..m.names.len() {
            let body = m.body(f);
            if body.is_empty() {
                continue;
            }
            for k in PARAMS {
                if keeps.get(&f).is_some_and(|s| s.contains(k)) {
                    continue;
                }
                if escapes(m, body, None, init_of(k), &keeps) {
                    keeps.entry(f).or_default().insert(k);
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    let rip = |s: &str| {
        s.strip_prefix("[rip + 0x")
            .or_else(|| s.strip_prefix("[rip - 0x"))
            .is_some_and(|h| h.ends_with(']'))
    };
    let mut out = BTreeSet::new();
    for f in 0..m.names.len() {
        let body = m.body(f);
        for (i, insn) in body.iter().enumerate() {
            let Some((dst, src)) = insn.operands.split_once(", ") else {
                continue;
            };
            let mut taken = Vec::new();
            if insn.op == "lea" && rip(src) {
                if let Some(g) = insn
                    .computed
                    .and_then(|a| m.func_at(a))
                    .filter(|g| fn_family(&m.names[*g]))
                {
                    taken.push(g);
                } else if let Some(a) = insn.computed.filter(|a| fn_vt.contains(a)) {
                    taken.extend(m.slot_fns(a));
                }
            } else if insn.op == "mov"
                && src.strip_prefix("qword ptr ").is_some_and(rip)
                && let Some(g) = insn
                    .computed
                    .and_then(|a| m.data_fn_place.get(&a).copied())
                    .filter(|g| fn_family(&m.names[*g]))
            {
                taken.push(g);
            }
            let Some(r) = reg64(dst) else { continue };
            if !taken.is_empty()
                && escapes(m, body, Some(i), BTreeSet::from([r.to_string()]), &keeps)
            {
                out.extend(taken);
            }
        }
    }
    // In data: a relocation outside the GOT and outside every vtable's span.
    if let Shape::Elf {
        relocations, got, ..
    } = &m.image.shape
    {
        let spans: Vec<(u64, u64)> = m
            .vtables
            .iter()
            .map(|(b, slots)| {
                let top = slots.iter().map(|(k, _)| *k).max().map_or(24, |k| k + 8);
                (*b, b + top)
            })
            .collect();
        for (place, addend) in relocations {
            if (got.0 <= *place && *place < got.1)
                || spans.iter().any(|(lo, hi)| (*lo..*hi).contains(place))
            {
                continue;
            }
            if fn_vt.contains(addend) {
                out.extend(m.slot_fns(*addend));
            } else if let Some(name) = m
                .names_at
                .get(addend)
                .and_then(|ns| ns.iter().find(|n| fn_family(n)))
                && let Some(&g) = m.by_name.get(name)
            {
                out.insert(g);
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------
// The rules and the roots
// ---------------------------------------------------------------------------------------------

/// The rules' target sets, computed from the image by identifiers (piece 1's rules, accepted
/// under owner item 440).
struct Rules {
    fmt: BTreeSet<usize>,
    random: BTreeSet<usize>,
    percpu: BTreeSet<usize>,
    /// Every function whose address code computes, or a relocation outside the vtables holds.
    coarse: BTreeSet<usize>,
    escaping: BTreeSet<usize>,
    /// The vtables with a closure's method or an `Fn`-family method.
    closure_vt: BTreeSet<u64>,
}

impl Rules {
    fn new(m: &Model<'_>) -> Self {
        let taken: BTreeSet<usize> = m.taken.iter().flatten().copied().collect();
        let coarse: BTreeSet<usize> = taken.union(&m.data_fns).copied().collect();
        let mut named = coarse.clone();
        named.extend(m.vtable_fns());
        let mut fmt: BTreeSet<usize> = named
            .iter()
            .copied()
            .filter(|&f| is_fmt(&m.names[f]) || is_write(&m.names[f]))
            .collect();
        let mut random = BTreeSet::new();
        let mut closure_vt = BTreeSet::new();
        for &base in m.vtables.keys() {
            if m.slot_names(base).any(|n| is_fmt(n) || is_write(n)) {
                fmt.extend(m.slot_fns(base));
            }
            if m.slot_names(base).any(is_random) {
                random.extend(m.slot_fns(base));
            }
            if m.slot_names(base)
                .any(|n| n.starts_with("_RNC") || fn_method(n))
            {
                closure_vt.insert(base);
            }
        }
        let mut universe = named;
        universe.extend((0..m.names.len()).filter(|&f| m.first_call[f].is_some()));
        let percpu = universe
            .into_iter()
            .filter(|&f| is_percpu_shim(&m.names[f]))
            .collect();
        Self {
            fmt,
            random,
            percpu,
            coarse,
            escaping: escaping(m),
            closure_vt,
        }
    }

    /// Rule C-closure for a site whose closure comes from `anchor` or its callers: the closure
    /// vtables they take, the `Fn`-family functions they take, and every escaping one.
    fn closures(&self, m: &Model<'_>, anchor: usize) -> BTreeSet<usize> {
        let mut out = self.escaping.clone();
        for a in m.ancestors(anchor) {
            for vt in m.vt_refs[a].intersection(&self.closure_vt) {
                out.extend(m.slot_fns(*vt));
            }
            out.extend(
                m.taken[a]
                    .iter()
                    .copied()
                    .filter(|&g| fn_family(&m.names[g])),
            );
        }
        out
    }

    /// The per-offset rule for a load at offset `k`: slot `k` of every vtable code or data names,
    /// every function code stores into a field at `k`, and every function data holds at `k` of an
    /// object.
    fn per_offset(m: &Model<'_>, k: u64) -> BTreeSet<usize> {
        let mut out: BTreeSet<usize> = m
            .vt_any
            .iter()
            .filter_map(|v| m.vtables.get(v))
            .flat_map(|slots| slots.iter().filter(|(o, _)| *o == k).map(|(_, f)| *f))
            .collect();
        out.extend(m.field_store.get(&k).into_iter().flatten());
        out.extend(m.data_at_offset.get(&k).into_iter().flatten());
        out
    }
}

/// The roots of each kind (TASKS item 350, piece 1).
struct Roots {
    kinds: BTreeMap<&'static str, BTreeSet<usize>>,
    hooks: BTreeSet<usize>,
    irqs: BTreeSet<usize>,
    kernel_main: Option<usize>,
    first_launch: Option<u64>,
}

fn roots(m: &Model<'_>) -> Roots {
    let installs = [
        "5sched16spawn_with_parts",
        "4trap7install",
        "3irq8register",
        "5sched5spawn",
    ];
    let (mut hooks, mut irqs, mut spawned) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    let mut wrappers = BTreeSet::new();
    for f in 0..m.names.len() {
        let body = m.body(f);
        for (at, target) in &m.calls_at[f] {
            let Some(kind) = installs.iter().find(|k| m.names[*target].contains(*k)) else {
                continue;
            };
            let Some(i) = body.iter().position(|x| x.at == *at) else {
                continue;
            };
            let mut loaded = BTreeSet::new();
            for back in body[..i].iter().rev().take(64) {
                if ends_block(&back.op) {
                    break;
                }
                if (back.op == "lea" || back.op == "mov")
                    && back.operands.contains("[rip")
                    && let Some(g) = back.computed.and_then(|a| m.func_at(a))
                {
                    loaded.insert(g);
                }
            }
            match *kind {
                "4trap7install" => hooks.extend(loaded),
                "3irq8register" => irqs.extend(loaded),
                _ if loaded.is_empty() => {
                    wrappers.insert(f);
                }
                _ => spawned.extend(loaded),
            }
        }
    }
    for &w in &wrappers {
        for &c in &m.callers[w] {
            spawned.extend(m.taken[c].iter().copied().filter(|&t| {
                m.names[t].contains("11framekernel") || m.names[t].contains("14intuence_frame")
            }));
        }
    }
    let launchers: BTreeSet<usize> = [
        "11framekernel6launch12load_program",
        "11framekernel6launch13start_program",
        "11framekernel6launch18start_program_with",
        "11framekernel6launch5start",
    ]
    .iter()
    .flat_map(|s| m.named(s))
    .collect();
    let kernel_main = m.named("6kernel11kernel_main").into_iter().next();
    let (mut r6_bsp, mut first_launch) = (BTreeSet::new(), None);
    if let Some(km) = kernel_main {
        let mut calls = m.calls_at[km].clone();
        calls.sort_unstable();
        first_launch = calls
            .iter()
            .find(|(_, t)| !m.plain_reach(&BTreeSet::from([*t])).is_disjoint(&launchers))
            .map(|(at, _)| *at);
        if let Some(first) = first_launch {
            r6_bsp = calls
                .iter()
                .filter(|(at, _)| *at >= first)
                .map(|(_, t)| *t)
                .collect();
        }
    }
    let mut calls_and_faults: BTreeSet<usize> = hooks
        .iter()
        .copied()
        .filter(|&f| {
            m.names[f].ends_with("7syscall3run") || m.names[f].ends_with("7syscall10user_fault")
        })
        .collect();
    calls_and_faults.extend(m.named("14intuence_frame3cpu8dispatch"));
    let mut loader = m.named("11framekernel6launch12load_program");
    loader.extend(m.named("11framekernel7program5check"));
    let kinds = BTreeMap::from([
        ("R1", calls_and_faults),
        ("R2", hooks.clone()),
        ("R3", irqs.clone()),
        ("R4", spawned),
        ("R5", loader),
        ("R6ap", m.named("11framekernel5sched6run_ap")),
        ("R6bsp", r6_bsp),
    ]);
    Roots {
        kinds,
        hooks,
        irqs,
        kernel_main,
        first_launch,
    }
}

// ---------------------------------------------------------------------------------------------
// The list's rows
// ---------------------------------------------------------------------------------------------

fn rows(text: &str) -> impl Iterator<Item = Vec<&str>> {
    text.lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| l.split('\t').collect())
}

fn list(s: &str) -> Vec<&str> {
    s.split(';')
        .filter(|x| !x.is_empty() && *x != "-")
        .collect()
}

/// A listed indirect site, or a reserved growth.
#[derive(Clone, Debug)]
struct SiteRow<'d> {
    holder: &'d str,
    /// The site's ordinal; for a growth, the callee.
    ordinal: &'d str,
    text: &'d str,
    digest: &'d str,
    rule: &'d str,
    exact: Vec<&'d str>,
    offsets: Vec<u64>,
    rests: &'d str,
}

fn site_rows<'d>(data: &Data<'d>, which: Which) -> Vec<SiteRow<'d>> {
    rows(data.sites)
        .filter(|c| c.len() >= 9 && c[0] == which.name())
        .map(|c| SiteRow {
            holder: c[1],
            ordinal: c[2],
            text: c[3],
            digest: c[4],
            rule: c[5],
            exact: list(c[6]),
            offsets: list(c[7])
                .iter()
                .filter_map(|k| u64::from_str_radix(k.trim_start_matches("0x"), 16).ok())
                .collect(),
            rests: c[8],
        })
        .collect()
}

/// A listed stop place's counts, class and reach.
#[derive(Clone, Debug)]
struct StopRow<'d> {
    counts: [usize; 2],
    class: [&'d str; 2],
    reached: [&'d str; 2],
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct StopKey {
    kind: String,
    file: String,
    text: String,
    column: u32,
    holder: String,
}

fn stop_rows<'d>(data: &Data<'d>) -> BTreeMap<StopKey, StopRow<'d>> {
    rows(data.stops)
        .filter(|c| c.len() >= 12)
        .map(|c| {
            (
                StopKey {
                    kind: c[0].to_string(),
                    file: c[1].to_string(),
                    text: c[2].to_string(),
                    column: c[3].parse().unwrap_or(0),
                    holder: c[4].to_string(),
                },
                StopRow {
                    counts: [c[5].parse().unwrap_or(0), c[6].parse().unwrap_or(0)],
                    class: [c[7], c[8]],
                    reached: [c[9], c[10]],
                },
            )
        })
        .collect()
}

/// A stop's kind, from the panic entry it calls.
fn stop_kind(callee: &str) -> String {
    let c = plain(callee);
    for op in ["add", "sub", "mul", "shl", "shr", "neg", "div", "rem"] {
        if c.contains(&format!("panic_const_{op}_overflow")) {
            return format!("overflow-{op}");
        }
    }
    let table = [
        ("div_by_zero", "division"),
        ("rem_by_zero", "remainder"),
        ("panic_bounds_check", "bounds"),
        ("RangeError", "range"),
        ("5slice", "slice"),
        ("assert_failed", "assert"),
        ("unwrap_failed", "unwrap"),
        ("expect_failed", "unwrap"),
        ("panic", "explicit"),
    ];
    table
        .iter()
        .find(|(needle, _)| c.contains(needle))
        .map_or("other", |(_, kind)| kind)
        .to_string()
}

/// Reads a located stop's source line: the repository's, and `core`'s and `alloc`'s from the
/// pinned toolchain's `rust-src`.
struct Sources {
    root: PathBuf,
    library: Option<PathBuf>,
    cache: HashMap<String, Option<Vec<String>>>,
}

impl Sources {
    fn new() -> Self {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let library = std::env::var_os("CARGO")
            .map(|cargo| {
                PathBuf::from(cargo)
                    .with_file_name(format!("rustc{}", std::env::consts::EXE_SUFFIX))
            })
            .and_then(|rustc| {
                std::process::Command::new(rustc)
                    .args(["--print", "sysroot"])
                    .output()
                    .ok()
            })
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .map(|s| PathBuf::from(s.trim()).join("lib/rustlib/src/rust/library"));
        Self {
            root,
            library,
            cache: HashMap::new(),
        }
    }

    /// The file's name as the list keeps it, and its line `line`, trimmed.
    fn line(&mut self, file: &str, line: u32) -> (String, String) {
        let (key, path) = match file.split_once("/library/") {
            Some((prefix, rest)) if prefix.starts_with("/rustc/") => (
                format!("rust:{rest}"),
                self.library.as_ref().map(|l| l.join(rest)),
            ),
            _ => (file.to_string(), Some(self.root.join(file))),
        };
        let lines = self.cache.entry(key.clone()).or_insert_with(|| {
            path.and_then(|p| std::fs::read_to_string(p).ok())
                .map(|t| t.lines().map(|l| l.trim().to_string()).collect())
        });
        let text = lines
            .as_ref()
            .and_then(|l| l.get(usize::try_from(line.checked_sub(1)?).ok()?).cloned())
            .unwrap_or_else(|| format!("(line {line} not read)"));
        (key, text)
    }
}

// ---------------------------------------------------------------------------------------------
// The facts: what an image says by itself
// ---------------------------------------------------------------------------------------------

/// A stop's place, and each call there: the function that holds it, and its address.
#[derive(Clone, Debug)]
struct StopFact {
    key: StopKey,
    calls: Vec<(usize, u64)>,
}

/// Every place with a located stop, in the image's order. No table is among the arguments (TASKS item
/// 413), so what `check` and the tool compare with the list comes from the image and the source alone.
fn stop_facts(m: &Model<'_>, calls: &[Call], sources: &mut Sources) -> Vec<StopFact> {
    let mut out: Vec<StopFact> = Vec::new();
    let mut at: HashMap<StopKey, usize> = HashMap::new();
    for c in calls {
        let (Some(first), Some((f, _))) = (c.locations.first(), m.image.holder(c.at)) else {
            continue;
        };
        let callee = c.target.and_then(|t| m.image.symbol_at(t)).unwrap_or("?");
        let (file, text) = sources.line(&first.file, first.line);
        let key = StopKey {
            kind: stop_kind(callee),
            file,
            text,
            column: first.column,
            holder: m.plain_names[f].clone(),
        };
        let i = *at.entry(key.clone()).or_insert_with(|| {
            out.push(StopFact {
                key,
                calls: Vec::new(),
            });
            out.len() - 1
        });
        out[i].calls.push((f, c.at));
    }
    out
}

/// An indirect call or jump, as the list would hold it.
#[derive(Clone, Debug)]
struct SiteFact {
    holder: String,
    ordinal: usize,
    text: String,
    digest: String,
}

/// All that the tool takes from one image before it looks at a table.
struct Facts {
    stops: Vec<StopFact>,
    /// Every indirect call or jump of every function, whether a root reaches it or not.
    sites: Vec<SiteFact>,
    /// Every function with a body: its name and its body's digest.
    functions: Vec<(String, String)>,
}

impl Facts {
    /// The image's own facts, each kind in the image's order. No table is among the arguments.
    fn of(m: &mut Model<'_>, calls: &[Call]) -> Self {
        let stops = stop_facts(m, calls, &mut Sources::new());
        let (mut sites, mut functions) = (Vec::new(), Vec::new());
        for f in 0..m.names.len() {
            if m.body(f).is_empty() {
                continue;
            }
            let digest = m.digest(f);
            let holder = m.plain_names[f].clone();
            sites.extend(m.sites[f].iter().map(|site| SiteFact {
                holder: holder.clone(),
                ordinal: site.ordinal,
                text: m.site_text(f, site),
                digest: digest.clone(),
            }));
            functions.push((holder, digest));
        }
        Self {
            stops,
            sites,
            functions,
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The walk
// ---------------------------------------------------------------------------------------------

/// One kernel image's analysis.
struct Walk<'a> {
    m: Model<'a>,
    rules: Rules,
    roots: Roots,
    which: Which,
    /// Each listed site's targets, by function and ordinal.
    targets: HashMap<(usize, usize), BTreeSet<usize>>,
    /// The reach of each kind of root.
    reached: BTreeMap<&'static str, BTreeSet<usize>>,
    /// Reached sites on no line.
    missing: BTreeSet<(usize, usize)>,
    failures: Vec<String>,
}

impl<'a> Walk<'a> {
    fn new(
        image: &'a Image,
        insns: &'a [Insn],
        calls: &[Call],
        which: Which,
        data: &Data<'_>,
    ) -> Self {
        let m = Model::new(image, insns, calls);
        let rules = Rules::new(&m);
        let roots = roots(&m);
        let mut walk = Self {
            m,
            rules,
            roots,
            which,
            targets: HashMap::new(),
            reached: BTreeMap::new(),
            missing: BTreeSet::new(),
            failures: Vec::new(),
        };
        walk.resolve(data);
        for kind in ROOT_KINDS {
            let roots = walk.roots.kinds.get(kind).cloned().unwrap_or_default();
            if roots.is_empty() {
                walk.fail(format!("no root of kind {kind} found"));
            }
            let reached = walk.reach(&roots);
            walk.reached.insert(kind, reached);
        }
        walk
    }

    fn fail(&mut self, why: String) {
        self.failures
            .push(format!("{} kernel: {why}", self.which.name()));
    }

    /// Each listed site's targets under its rule.
    fn resolve(&mut self, data: &Data<'_>) {
        for row in site_rows(data, self.which)
            .iter()
            .filter(|r| r.rule != "growth")
        {
            let f = match self.m.unique(row.holder) {
                Ok(f) => f,
                Err(why) => {
                    self.fail(format!("the listed site's holder {} {why}", row.holder));
                    continue;
                }
            };
            let Some(site) = row
                .ordinal
                .parse::<usize>()
                .ok()
                .and_then(|o| self.m.sites[f].get(o))
                .cloned()
            else {
                self.fail(format!(
                    "{} has no site {}: read the list again",
                    row.holder, row.ordinal
                ));
                continue;
            };
            let text = self.m.site_text(f, &site);
            if text != row.text {
                self.fail(format!(
                    "{} site {} reads `{text}`, and the list holds `{}`",
                    row.holder, site.ordinal, row.text
                ));
                continue;
            }
            let digest = self.m.digest(f);
            if digest != row.digest {
                self.fail(format!(
                    "{}'s body changed (digest {digest}, listed {}): read its sites again",
                    row.holder, row.digest
                ));
                continue;
            }
            if !self.rests_hold(f, row) {
                continue;
            }
            let mut why = Vec::new();
            let set = rule_targets(&self.m, &self.rules, &self.roots, f, &site, row, &mut why);
            for w in why {
                self.fail(w);
            }
            if set.is_empty() && row.rule != "jumptable" {
                self.fail(format!(
                    "{} site {} at {:#x}: its rule `{}` names no function, and an empty set never passes",
                    row.holder, site.ordinal, site.at, row.rule
                ));
            }
            self.targets.insert((f, site.ordinal), set);
        }
    }

    /// The functions a row rests on beyond its holder: each one's digest, and, for a reading
    /// that went through callers (`callers<N>:`), the holder's callers to that depth, exactly.
    fn rests_hold(&mut self, f: usize, row: &SiteRow<'_>) -> bool {
        let (depth, pairs) = match row.rests.split_once(':') {
            Some((d, rest)) if d.starts_with("callers") => (d[7..].parse::<usize>().ok(), rest),
            _ => (None, row.rests),
        };
        let mut ok = true;
        let mut named = BTreeSet::new();
        for pair in list(pairs) {
            let Some((name, want)) = pair.split_once('=') else {
                self.fail(format!("{}: `{pair}` is not name=digest", row.holder));
                ok = false;
                continue;
            };
            match self.m.unique(name) {
                Ok(g) => {
                    named.insert(g);
                    let got = self.m.digest(g);
                    if got != want {
                        self.fail(format!(
                            "{name}, on which {}'s row rests, changed (digest {got}, listed {want})",
                            row.holder
                        ));
                        ok = false;
                    }
                }
                Err(why) => {
                    self.fail(format!(
                        "{name}, on which {}'s row rests, {why}",
                        row.holder
                    ));
                    ok = false;
                }
            }
        }
        if let Some(depth) = depth
            && self.m.callers_within(f, depth) != named
        {
            self.fail(format!(
                "{}'s callers to depth {depth} are not the ones its reading went through: read it again",
                row.holder
            ));
            ok = false;
        }
        ok
    }

    /// Everything `roots` reach: direct edges, and each reached site's targets. A reached site
    /// on no line is noted, and gives nothing.
    fn reach(&mut self, roots: &BTreeSet<usize>) -> BTreeSet<usize> {
        let mut reached = self.m.plain_reach(roots);
        loop {
            let mut add = BTreeSet::new();
            for &f in &reached {
                for site in &self.m.sites[f] {
                    match self.targets.get(&(f, site.ordinal)) {
                        Some(t) => add.extend(t.iter().copied()),
                        None => {
                            self.missing.insert((f, site.ordinal));
                        }
                    }
                }
            }
            let all: BTreeSet<usize> = reached.union(&add).copied().collect();
            let next = self.m.plain_reach(&all);
            if next == reached {
                return reached;
            }
            reached = next;
        }
    }

    /// The kinds of root that reach a stop in `f` at `at`.
    fn kinds_of(&self, f: usize, at: u64) -> BTreeSet<&'static str> {
        let mut kinds: BTreeSet<&'static str> = self
            .reached
            .iter()
            .filter(|(_, r)| r.contains(&f))
            .map(|(k, _)| *k)
            .collect();
        if Some(f) == self.roots.kernel_main
            && self.roots.first_launch.is_some_and(|first| at >= first)
        {
            kinds.insert("R6bsp");
        }
        kinds
    }

    /// The kinds of root that reach any of `calls`.
    fn kinds_of_all(&self, calls: &[(usize, u64)]) -> BTreeSet<&'static str> {
        calls
            .iter()
            .flat_map(|&(f, at)| self.kinds_of(f, at))
            .collect()
    }

    /// The allocation machinery: every function of `alloc` or `core` from which either
    /// allocation-error handler is reached by direct edges.
    fn machinery(&self) -> BTreeSet<usize> {
        let m = &self.m;
        let handlers: BTreeSet<usize> = (0..m.names.len())
            .filter(|&f| !m.callers[f].is_empty())
            .filter(|&f| {
                let p = &m.plain_names[f];
                p.ends_with("5alloc5alloc18handle_alloc_error")
                    || p.ends_with("7raw_vec17capacity_overflow")
            })
            .collect();
        let mut h = handlers.clone();
        let mut todo: Vec<usize> = handlers.into_iter().collect();
        while let Some(g) = todo.pop() {
            for &c in &m.callers[g] {
                if in_alloc_or_core(&m.names[c]) && h.insert(c) {
                    todo.push(c);
                }
            }
        }
        h
    }

    /// Every edge into the machinery from a function the calls and faults reach (not itself of
    /// `alloc` or `core`): its caller, its callee, and whether an indirect site gave it.
    fn growth_edges(&self) -> BTreeSet<(usize, usize, bool)> {
        let machinery = self.machinery();
        let mut out = BTreeSet::new();
        for &f in self.reached.get("R1").into_iter().flatten() {
            if machinery.contains(&f) || in_alloc_or_core(&self.m.names[f]) {
                continue;
            }
            for &t in self.m.edges[f].intersection(&machinery) {
                out.insert((f, t, false));
            }
            for site in &self.m.sites[f] {
                for &t in self
                    .targets
                    .get(&(f, site.ordinal))
                    .into_iter()
                    .flatten()
                    .filter(|t| machinery.contains(t))
                {
                    out.insert((f, t, true));
                }
            }
        }
        out
    }
}

/// A listed site's targets under its rule, with what went wrong in `why`.
fn rule_targets(
    m: &Model<'_>,
    rules: &Rules,
    roots: &Roots,
    f: usize,
    site: &Site,
    row: &SiteRow<'_>,
    why: &mut Vec<String>,
) -> BTreeSet<usize> {
    let mut set: BTreeSet<usize> = match row.rule {
        "exact" => BTreeSet::new(),
        "coarse" => rules.coarse.clone(),
        "fmt" => rules.fmt.clone(),
        "random" => rules.random.clone(),
        "percpu" => rules.percpu.clone(),
        "hooks" => roots.hooks.clone(),
        "irqs" => roots.irqs.clone(),
        "closure" => rules.closures(m, f),
        "jumptable" => {
            if let Err(e) = jump_table(m, f, site) {
                why.push(format!(
                    "{} site {} at {:#x}: listed as a jump table, but {e}",
                    row.holder, site.ordinal, site.at
                ));
            }
            return BTreeSet::new();
        }
        rule => match rule.strip_prefix("closure@") {
            // The anchor is the first function called whose name ends so, as piece 1 took it.
            Some(anchor) => match m
                .named(anchor)
                .into_iter()
                .filter(|g| m.first_call[*g].is_some())
                .min_by_key(|g| m.first_call[*g])
            {
                Some(a) => rules.closures(m, a),
                None => {
                    why.push(format!(
                        "{}: the rule's anchor {anchor} is never called",
                        row.holder
                    ));
                    BTreeSet::new()
                }
            },
            None => {
                why.push(format!(
                    "{} site {}: no rule `{rule}`",
                    row.holder, site.ordinal
                ));
                BTreeSet::new()
            }
        },
    };
    for name in &row.exact {
        match m.by_plain.get(*name) {
            Some(gs) => set.extend(gs.iter().copied()),
            None => why.push(format!(
                "{} site {}: its listed target {name} is not in the image",
                row.holder, site.ordinal
            )),
        }
    }
    for k in &row.offsets {
        set.extend(Rules::per_offset(m, *k));
    }
    set
}

/// The four conditions of a relative jump table, as the Founder session accepted them: its index
/// bounded by a `cmp` and `ja`, or masked by an `and`; the bounded register is the table's
/// index, with no other write between; every entry read lands inside the function; and nothing
/// branches into the dispatch after the bound.
fn jump_table(m: &Model<'_>, f: usize, site: &Site) -> std::result::Result<(), String> {
    let body = m.body(f);
    let Some((start, _)) = m.ranges[f] else {
        return Err("its function has no body".into());
    };
    let i = site.insn - start;
    let window = &body[i.saturating_sub(10)..i];
    let bound_at = window
        .iter()
        .rposition(|x| x.op == "cmp" || x.op == "and")
        .ok_or("nothing bounds it")?;
    let bound = &window[bound_at];
    let ops = operands(&bound.operands);
    let (reg, n) = match (ops.first(), ops.get(1)) {
        (Some(r), Some(k)) => {
            let k = k
                .strip_prefix("0x")
                .map_or_else(
                    || k.parse::<u64>().ok(),
                    |h| u64::from_str_radix(h, 16).ok(),
                )
                .ok_or("its bound is not a constant")?;
            (reg64(r).ok_or("its bound is not a register")?, k + 1)
        }
        _ => return Err("its bound has no operands".into()),
    };
    if bound.op == "cmp" {
        if window.get(bound_at + 1).map(|x| x.op.as_str()) != Some("ja") {
            return Err("its `cmp` is not followed by `ja`".into());
        }
    } else if !n.is_power_of_two() {
        return Err("its mask is not one less than a power of two".into());
    }
    let after = &window[bound_at + 1..];
    let table = after
        .iter()
        .find(|x| x.op == "lea" && x.operands.contains("[rip"))
        .and_then(|x| x.computed)
        .ok_or("no table address")?;
    let load = after
        .iter()
        .find(|x| x.op == "movsxd" && x.operands.contains("+ 4*"))
        .ok_or("no table load")?;
    let index = load
        .operands
        .rsplit("4*")
        .next()
        .and_then(|s| s.split(']').next())
        .and_then(reg64)
        .ok_or("no index register")?;
    let defines =
        |x: &Insn, r: &str| operands(&x.operands).first().and_then(|o| reg64(o)) == Some(r);
    let mut source = (index == reg).then_some(reg);
    for x in after.iter().take_while(|x| x.at < load.at) {
        if defines(x, reg) && x.op != "and" {
            return Err(format!(
                "`{} {}` writes the bounded register",
                x.op, x.operands
            ));
        }
        if index != reg && defines(x, index) {
            if x.op == "mov" && operands(&x.operands).get(1).and_then(|o| reg64(o)) == Some(reg) {
                source = Some(reg);
            } else {
                return Err(format!("`{} {}` writes the index", x.op, x.operands));
            }
        }
    }
    if source != Some(reg) {
        return Err("the index is not the bounded register".into());
    }
    let (lo, hi) = (
        body.first().map_or(0, |x| x.at),
        body.last().map_or(0, |x| x.at),
    );
    let dispatch: BTreeSet<u64> = after.iter().map(|x| x.at).chain([site.at]).collect();
    for k in 0..n {
        let b = m
            .image
            .read(table + 4 * k, 4)
            .ok_or_else(|| format!("entry {k} is not in the image"))?;
        let off = i64::from(i32::from_le_bytes(
            b.try_into().map_err(|_| "a short entry".to_string())?,
        ));
        let target = table.wrapping_add_signed(off);
        if target < lo || target > hi {
            return Err(format!("entry {k} leaves the function"));
        }
        if dispatch.contains(&target) {
            return Err(format!("entry {k} lands in the dispatch"));
        }
    }
    for x in m.insns {
        if x.op.starts_with('j')
            && let Some(hex) = x.operands.strip_prefix("0x")
            && let Ok(t) = u64::from_str_radix(hex.split_whitespace().next().unwrap_or(""), 16)
            && dispatch.contains(&t)
        {
            return Err(format!("the branch at {:#x} lands in the dispatch", x.at));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// The judgement
// ---------------------------------------------------------------------------------------------

/// A class that somebody gave by reading.
pub(super) fn by_reading(class: &str) -> bool {
    matches!(class, "U" | "I" | "NT")
}

/// Whether a class contradicts the kinds of root that reach the stop.
fn class_refused(class: &str, kinds: &BTreeSet<&str>, proof_holder: bool) -> Option<&'static str> {
    match class {
        "NP" if !kinds.is_empty() => Some("says no path, and the walk reaches it"),
        "TC" if kinds.len() != 1 || !kinds.contains("R6bsp") => Some(
            "says test code, and another kind of root than the boot processor's after its first launch reaches it",
        ),
        "TC" if !proof_holder => {
            Some("says test code, and its holder is not a proof listed as test code (`proof-tc`)")
        }
        "KW" if kinds.contains("R1") => {
            Some("says the kernel's own work, and the calls and faults reach it")
        }
        "KW" if kinds.is_empty() => Some("says the kernel's own work, and nothing reaches it"),
        "U" | "I" | "NT" | "NP" | "TC" | "KW" => None,
        _ => Some("is not a class the list knows"),
    }
}

fn kinds_text(kinds: &BTreeSet<&str>) -> String {
    if kinds.is_empty() {
        return "-".to_string();
    }
    ROOT_KINDS
        .iter()
        .filter(|k| kinds.contains(*k))
        .copied()
        .collect::<Vec<_>>()
        .join(",")
}

/// What the list adds to `check`'s failures for one kernel image.
pub(super) fn judge(
    image: &Image,
    insns: &[Insn],
    calls: &[Call],
    which: Which,
    data: &Data<'_>,
) -> Vec<String> {
    let mut walk = Walk::new(image, insns, calls, which, data);
    for (f, ordinal) in walk.missing.clone() {
        // With its digest: for a function that the compiler renamed, no other line gives it (TASKS item 413).
        let digest = walk.m.digest(f);
        let site = &walk.m.sites[f][ordinal];
        let why = format!(
            "{} site {ordinal} at {:#x} (`{}`) is reached and on no line of the sites' list (digest {digest})",
            walk.m.plain_names[f], site.at, site.text
        );
        walk.fail(why);
    }
    // The digests, and the closed list of proofs. A proof whose stops may be test code is
    // `proof-tc`: no deciding value it holds can come from state a program makes or leaves, by
    // the script the list's reading records. Every other proof is `proof`, and its stops `KW`.
    let (mut proofs, mut test_code) = (BTreeSet::new(), BTreeSet::new());
    // Every function whose digest the list holds, and those that it holds for a reading alone.
    let (mut held, mut held_to_read) = (BTreeSet::new(), BTreeSet::new());
    for c in rows(data.digests).filter(|c| c.len() >= 4 && c[0] == which.name()) {
        let (name, want, role) = (c[1], c[2], c[3]);
        held.insert(name);
        match walk.m.unique(name) {
            Ok(f) => {
                let got = walk.m.digest(f);
                if got != want {
                    walk.fail(format!(
                        "{name} ({role}) changed (digest {got}, listed {want}): read the rows that rest on it again"
                    ));
                }
                match role {
                    "proof" => {
                        proofs.insert(f);
                    }
                    "proof-tc" => {
                        proofs.insert(f);
                        test_code.insert(f);
                    }
                    "read" => {
                        held_to_read.insert(name);
                    }
                    "tie" => {}
                    _ => walk.fail(format!("{name}: no role `{role}`")),
                }
            }
            Err(why) => walk.fail(format!(
                "{name} ({role}), whose digest the list holds, {why}"
            )),
        }
    }
    for f in 0..walk.m.names.len() {
        if proof_named(&walk.m.plain_names[f]) && !walk.m.body(f).is_empty() && !proofs.contains(&f)
        {
            let why = format!(
                "{} is named like a proof and is not on the list of proofs: read it",
                walk.m.plain_names[f]
            );
            walk.fail(why);
        }
    }
    // The growth edges.
    let growth: BTreeMap<(String, String), SiteRow<'_>> = site_rows(data, which)
        .into_iter()
        .filter(|r| r.rule == "growth")
        .map(|r| ((r.holder.to_string(), r.ordinal.to_string()), r))
        .collect();
    let edges = walk.growth_edges();
    let indirect = edges.iter().filter(|(_, _, i)| *i).count();
    let mut seen = BTreeSet::new();
    for &(f, t, through_site) in &edges {
        let key = (walk.m.plain_names[f].clone(), walk.m.plain_names[t].clone());
        match growth.get(&key) {
            Some(row) if !through_site => {
                seen.insert(key.clone());
                let digest = walk.m.digest(f);
                if digest != row.digest {
                    walk.fail(format!(
                        "the growth {} → {}: its holder changed (digest {digest}, listed {}): read it again",
                        key.0, key.1, row.digest
                    ));
                }
                walk.rests_hold(f, row);
            }
            _ => walk.fail(format!(
                "{} reaches {} {}: an edge into the allocation-error handlers that is not a listed reserved growth",
                key.0,
                key.1,
                if through_site {
                    "through an indirect site"
                } else {
                    "directly"
                }
            )),
        }
    }
    for key in growth.keys().filter(|k| !seen.contains(*k)) {
        walk.fail(format!(
            "the listed growth {} → {} is not among the edges the calls and faults reach",
            key.0, key.1
        ));
    }
    println!(
        "xtask: kernel stops ({}): {} growth edges into the allocation-error handlers, {indirect} of them through indirect sites",
        which.name(),
        edges.len()
    );
    // The stops.
    let counts: BTreeMap<StopKey, (usize, BTreeSet<&'static str>, usize)> =
        stop_facts(&walk.m, calls, &mut Sources::new())
            .into_iter()
            .map(|fact| {
                let kinds = walk.kinds_of_all(&fact.calls);
                (fact.key, (fact.calls.len(), kinds, fact.calls[0].0))
            })
            .collect();
    let listed = stop_rows(data);
    let slot = which.slot();
    for (key, (n, kinds, f)) in &counts {
        let place = format!(
            "{} {}:{} `{}` in {}",
            key.kind, key.file, key.column, key.text, key.holder
        );
        if let Some(why) = keys::stop_refused(&key.kind, &key.file, &key.text, &key.holder) {
            walk.fail(format!("{place}: {why}"));
        }
        let Some(row) = listed.get(key) else {
            walk.fail(format!("a stop on no line: {place} ({n} call(s))"));
            continue;
        };
        if row.counts[slot] != *n {
            walk.fail(format!(
                "{place}: {n} call(s), and the list holds {}",
                row.counts[slot]
            ));
        }
        let found = kinds_text(kinds);
        if found != row.reached[slot] {
            walk.fail(format!(
                "{place}: reached by {found}, and the list says {}: read it again",
                row.reached[slot]
            ));
        }
        if let Some(why) = class_refused(row.class[slot], kinds, test_code.contains(f)) {
            walk.fail(format!("{place}: class {} {why}", row.class[slot]));
        }
    }
    for (key, row) in &listed {
        if row.counts[slot] > 0 && !counts.contains_key(key) {
            walk.fail(format!(
                "the listed stop {} {}:{} `{}` in {} is not in the image",
                key.kind, key.file, key.column, key.text, key.holder
            ));
        }
    }
    // A reading is of a body, so the list holds the digest of each function with a stop that was read, and of no other
    // for that reason alone. `?` is a stop that waits for its reader, whose function's digest is there already.
    let holders = |of: fn(&str) -> bool| -> BTreeSet<&str> {
        listed
            .iter()
            .filter(|(_, row)| row.counts[slot] > 0 && of(row.class[slot]))
            .map(|(key, _)| key.holder.as_str())
            .collect()
    };
    for name in holders(by_reading).difference(&held) {
        walk.fail(format!(
            "{name}: a stop in it was read, and the list holds no digest of it"
        ));
    }
    for name in held_to_read.difference(&holders(|class| by_reading(class) || class == "?")) {
        walk.fail(format!(
            "{name} (read): no stop in it was read, so its digest goes"
        ));
    }
    walk.failures
}

/// The generator's view, for the maintainer who writes the list's data: every function's digest
/// and direct edges, every site, each kind's roots and reach, the rules' sets, each listed site's
/// targets, the growth edges, and every located stop with the kinds that reach it.
#[cfg(test)]
pub(super) fn dump(image: &Image, insns: &[Insn], calls: &[Call], which: Which, data: &Data<'_>) {
    let mut walk = Walk::new(image, insns, calls, which, data);
    let w = which.name();
    for f in 0..walk.m.names.len() {
        if walk.m.body(f).is_empty() {
            continue;
        }
        let digest = walk.m.digest(f);
        let name = walk.m.plain_names[f].clone();
        println!("KS-FN\t{w}\t{name}\t{digest}");
        for site in &walk.m.sites[f] {
            println!(
                "KS-SITE\t{w}\t{name}\t{}\t{}\t{digest}\t{:#x}",
                site.ordinal,
                walk.m.site_text(f, site),
                site.at
            );
        }
        for &t in &walk.m.edges[f] {
            println!("KS-EDGE\t{w}\t{name}\t{}", walk.m.plain_names[t]);
        }
    }
    for (kind, roots) in &walk.roots.kinds {
        for &f in roots {
            println!("KS-ROOT\t{w}\t{kind}\t{}", walk.m.plain_names[f]);
        }
    }
    for (kind, reached) in &walk.reached {
        for &f in reached {
            println!("KS-REACH\t{w}\t{kind}\t{}", walk.m.plain_names[f]);
        }
    }
    let sets = [
        ("fmt", &walk.rules.fmt),
        ("random", &walk.rules.random),
        ("percpu", &walk.rules.percpu),
        ("coarse", &walk.rules.coarse),
        ("escaping", &walk.rules.escaping),
        ("hooks", &walk.roots.hooks),
        ("irqs", &walk.roots.irqs),
    ];
    for (set, members) in sets {
        for &f in members {
            println!("KS-SET\t{w}\t{set}\t{}", walk.m.names[f]);
        }
    }
    let mut targets: Vec<_> = walk.targets.iter().collect();
    targets.sort();
    for ((f, ordinal), set) in targets {
        let mut names: Vec<&str> = set.iter().map(|g| walk.m.names[*g].as_str()).collect();
        names.sort_unstable();
        println!(
            "KS-TGT\t{w}\t{}\t{ordinal}\t{}\t{}",
            walk.m.plain_names[*f],
            set.len(),
            names.join(";")
        );
    }
    for (f, t, through_site) in walk.growth_edges() {
        println!(
            "KS-GROWTH\t{w}\t{}\t{}\t{}",
            walk.m.plain_names[f],
            walk.m.plain_names[t],
            if through_site { "indirect" } else { "direct" }
        );
    }
    let mut sources = Sources::new();
    for c in calls {
        let (Some(first), Some((f, _))) = (c.locations.first(), image.holder(c.at)) else {
            continue;
        };
        let callee = c.target.and_then(|t| image.symbol_at(t)).unwrap_or("?");
        let (file, text) = sources.line(&first.file, first.line);
        println!(
            "KS-STOP\t{w}\t{}\t{file}\t{text}\t{}\t{}\t{}\t{:#x}\t{}:{}",
            stop_kind(callee),
            first.column,
            walk.m.plain_names[f],
            kinds_text(&walk.kinds_of(f, c.at)),
            c.at,
            first.file,
            first.line
        );
    }
    for (f, ordinal) in &walk.missing {
        println!("KS-MISSING\t{w}\t{}\t{ordinal}", walk.m.plain_names[*f]);
    }
    for failure in &walk.failures {
        println!("KS-FAIL\t{failure}");
    }
}

#[cfg(test)]
mod tests {
    //! The list's controls (piece 2's plan, section 4), on a small image built here: each plants
    //! one change and shows that `judge` refuses it, where the unchanged image passes.

    use std::collections::{BTreeSet, HashMap};

    use super::super::{Call, Image, Location, Shape, instruction};
    use super::{DIGESTS, Data, MARK, Model, SITES, STOPS, Which, escaping, judge, table_failures};

    /// The synthetic kernel's functions.
    pub(super) const SYMBOLS: &[(u64, &str)] = &[
        (0x1000, "_RNvNtCs1_14intuence_frame3cpu8dispatch"),
        (0x2000, "_RNvNtCs2_11framekernel6kernel11kernel_main"),
        (0x3000, "_RNvNtCs3_11framekernel7syscall3run"),
        (0x3800, "_RNvNtCs3_11framekernel7syscall10user_fault"),
        (0x4000, "_RNvNtCs1_14intuence_frame4trap7install"),
        (0x4100, "_RNvNtCs2_11framekernel6launch12load_program"),
        (0x4200, "_RNvNtCs2_11framekernel5sched6run_ap"),
        (0x4300, "_RNvNtCs1_14intuence_frame3irq8register"),
        (0x4400, "_RNvNtCs2_11framekernel5sched5spawn"),
        (0x4500, "_RNvNtCs2_11framekernel3irq7handler"),
        (0x4600, "_RNvNtCs2_11framekernel6worker3run"),
        (0x5000, "_RNvNtCs2_11framekernel4work6helper"),
        (0x5800, "_RNvNtCs2_11framekernel4work5spare"),
        (
            0x6000,
            "_RNvNtNtCs4_4core9panicking11panic_const24panic_const_add_overflow",
        ),
        (0x7000, "_RNvNtCs2_11framekernel9ipc_proof5prove"),
    ];

    /// The listing: kernel_main installs the hooks, registers an IRQ, spawns a thread, launches
    /// and then runs its proof; the system call's hook calls `helper` through a register; the
    /// dispatch calls the hooks through a table.
    pub(super) fn listing(helper_feed: &str, site: &str) -> Vec<String> {
        [
            "1000: call qword ptr [rip + 0x2000] # 0x3006".to_string(),
            "1006: ret".to_string(),
            "2000: lea rdi, [rip + 0xffa] # 0x3000".to_string(),
            "2007: call 0x4000 <install>".to_string(),
            "200c: lea rdi, [rip + 0x24ed] # 0x4500".to_string(),
            "2013: call 0x4300 <register>".to_string(),
            "2018: lea rdi, [rip + 0x25e1] # 0x4600".to_string(),
            "201f: call 0x4400 <spawn>".to_string(),
            "2024: call 0x4100 <load_program>".to_string(),
            "2029: call 0x7000 <prove>".to_string(),
            "202e: ret".to_string(),
            format!("3000: {helper_feed}"),
            format!("3007: {site}"),
            "3009: ret".to_string(),
            "3800: ret".to_string(),
            "4000: ret".to_string(),
            "4100: ret".to_string(),
            "4200: ret".to_string(),
            "4300: ret".to_string(),
            "4400: ret".to_string(),
            "4500: ret".to_string(),
            "4600: ret".to_string(),
            "5000: call 0x6000 <panic>".to_string(),
            "5005: ret".to_string(),
            "5800: call 0x6000 <panic>".to_string(),
            "5805: ret".to_string(),
            "6000: ud2".to_string(),
            "7000: call 0x6000 <panic>".to_string(),
            "7005: ret".to_string(),
        ]
        .into()
    }

    fn image() -> Image {
        Image::new(
            "test",
            None,
            Vec::new(),
            Shape::Elf {
                sections: Vec::new(),
                relocations: HashMap::new(),
                got: (0, 0),
            },
            SYMBOLS
                .iter()
                .map(|(a, n)| (*a, (*n).to_string()))
                .collect(),
            true,
        )
        .unwrap()
    }

    /// The located calls: `helper`'s, `spare`'s (which nothing reaches) and the proof's.
    fn located(image: &Image, insns: &[super::super::Insn], extra: usize) -> Vec<Call> {
        let mut calls = image.calls(insns);
        for c in &mut calls {
            let line = match c.at {
                0x5000 => 10,
                0x5800 => 20,
                0x7000 => 30,
                _ => continue,
            };
            c.locations.push(Location {
                file: "framekernel/src/planted.rs".into(),
                line,
                column: 9,
            });
        }
        for k in 0..extra {
            calls.push(Call {
                at: 0x5001 + k as u64,
                function: SYMBOLS[11].1.to_string(),
                target: Some(0x6000),
                locations: vec![Location {
                    file: "framekernel/src/planted.rs".into(),
                    line: 10,
                    column: 9,
                }],
            });
        }
        calls
    }

    /// What `judge` says of the image, with the tables `tables` builds from today's digests.
    fn run(
        helper_feed: &str,
        site: &str,
        extra: usize,
        tables: &dyn Fn(&Probe) -> (String, String, String),
    ) -> Vec<String> {
        let image = image();
        let lines = listing(helper_feed, site);
        let insns: Vec<_> = lines.iter().filter_map(|l| instruction(l)).collect();
        let calls = located(&image, &insns, extra);
        let probe = Probe::of(&image, &insns, &calls);
        let (stops, sites, digests) = tables(&probe);
        let data = Data {
            stops: &stops,
            sites: &sites,
            digests: &digests,
        };
        judge(&image, &insns, &calls, Which::Release, &data)
    }

    /// Today's digests, for the tables a control writes.
    struct Probe {
        digests: HashMap<String, String>,
    }

    impl Probe {
        fn of(image: &Image, insns: &[super::super::Insn], calls: &[Call]) -> Self {
            let mut m = super::Model::new(image, insns, calls);
            let digests = (0..m.names.len())
                .map(|f| (m.plain_names[f].clone(), m.digest(f)))
                .collect();
            Self { digests }
        }

        fn digest(&self, plain: &str) -> &str {
            &self.digests[plain]
        }
    }

    pub(super) const FEED: &str = "mov rax, qword ptr [rdi + 0x18]";
    pub(super) const SITE: &str = "call rax";
    pub(super) const HELPER: &str = "_RNvNt11framekernel4work6helper";
    pub(super) const RUN: &str = "_RNvNt11framekernel7syscall3run";
    pub(super) const DISPATCH: &str = "_RNvNt14intuence_frame3cpu8dispatch";
    pub(super) const PROOF: &str = "_RNvNt11framekernel9ipc_proof5prove";

    /// The tables of a clean image: the hook's site resolved exactly to `helper`, the dispatch's
    /// to the hooks, and the three stops as the walk finds them. `helper`'s was read, so its digest is there.
    fn clean(p: &Probe, helper_count: usize) -> (String, String, String) {
        let file = "framekernel/src/planted.rs\t(line {} not read)\t9";
        let stops = [
            format!(
                "overflow-add\t{}\t{HELPER}\t{helper_count}\t0\tU\t-\tR1,R2\t-\ta bound",
                file.replace("{}", "10")
            ),
            format!(
                "overflow-add\t{}\t_RNvNt11framekernel4work5spare\t1\t0\tNP\t-\t-\t-\tno path",
                file.replace("{}", "20")
            ),
            format!(
                "overflow-add\t{}\t{PROOF}\t1\t0\tTC\t-\tR6bsp\t-\ttest code",
                file.replace("{}", "30")
            ),
        ]
        .join("\n");
        let sites = [
            format!(
                "release\t{RUN}\t0\tcall rax\t{}\texact\t{HELPER}\t-\t-\tread",
                p.digest(RUN)
            ),
            format!(
                "release\t{DISPATCH}\t0\tcall qword ptr [rip ]\t{}\thooks\t-\t-\t-\tread",
                p.digest(DISPATCH)
            ),
        ]
        .join("\n");
        let digests = [(HELPER, "read"), (PROOF, "proof-tc")]
            .map(|(name, role)| format!("release\t{name}\t{}\t{role}\tread", p.digest(name)))
            .join("\n");
        (stops, sites, digests)
    }

    /// The failures that are about the planted change: the clean image's own (roots the small
    /// image lacks) are left out.
    fn planted(clean: &[String], got: Vec<String>) -> Vec<String> {
        got.into_iter().filter(|f| !clean.contains(f)).collect()
    }

    fn baseline() -> Vec<String> {
        run(FEED, SITE, 0, &|p| clean(p, 1))
    }

    #[test]
    fn the_clean_image_has_no_failure_but_its_missing_roots() {
        let failures = baseline();
        assert!(
            failures.iter().all(|f| f.contains("no root of kind")),
            "{failures:#?}"
        );
    }

    #[test]
    fn a_new_stop_on_no_line_is_refused() {
        let base = baseline();
        let got = planted(
            &base,
            run(FEED, SITE, 0, &|p| {
                let (stops, sites, digests) = clean(p, 1);
                let stops = stops
                    .lines()
                    .filter(|l| !l.contains("\tNP\t"))
                    .collect::<Vec<_>>()
                    .join("\n");
                (stops, sites, digests)
            }),
        );
        assert!(
            got.iter().any(|f| f.contains("a stop on no line")),
            "{got:#?}"
        );
    }

    #[test]
    fn a_changed_count_is_refused() {
        let base = baseline();
        let got = planted(&base, run(FEED, SITE, 1, &|p| clean(p, 1)));
        assert!(
            got.iter()
                .any(|f| f.contains("2 call(s), and the list holds 1")),
            "{got:#?}"
        );
    }

    #[test]
    fn a_no_path_stop_newly_reached_is_refused() {
        let base = baseline();
        // The hook's site now resolves to `spare` as well: its NP stop is reached.
        let got = planted(
            &base,
            run(FEED, SITE, 0, &|p| {
                let (stops, sites, digests) = clean(p, 1);
                (
                    stops,
                    sites.replace(
                        &format!("exact\t{HELPER}"),
                        &format!("exact\t{HELPER};_RNvNt11framekernel4work5spare"),
                    ),
                    digests,
                )
            }),
        );
        assert!(
            got.iter()
                .any(|f| f.contains("says no path, and the walk reaches it")),
            "{got:#?}"
        );
    }

    #[test]
    fn a_reached_site_on_no_line_is_refused() {
        let base = baseline();
        let got = planted(
            &base,
            run(FEED, SITE, 0, &|p| {
                let (stops, sites, digests) = clean(p, 1);
                (
                    stops,
                    sites
                        .lines()
                        .filter(|l| !l.contains(RUN))
                        .collect::<Vec<_>>()
                        .join("\n"),
                    digests,
                )
            }),
        );
        assert!(
            got.iter().any(|f| f.contains("is reached and on no line")),
            "{got:#?}"
        );
    }

    #[test]
    fn a_changed_site_instruction_is_refused() {
        let base = baseline();
        let got = planted(&base, run(FEED, "call rcx", 0, &|p| clean(p, 1)));
        assert!(
            got.iter().any(|f| f.contains("reads `call rcx`")),
            "{got:#?}"
        );
    }

    #[test]
    fn a_changed_feeding_instruction_is_refused_by_the_digest() {
        // The call line and its ordinal stay; the instruction that loads the register changes.
        let base = baseline();
        let digest_before = {
            let image = image();
            let lines = listing(FEED, SITE);
            let insns: Vec<_> = lines.iter().filter_map(|l| instruction(l)).collect();
            Probe::of(&image, &insns, &located(&image, &insns, 0))
                .digest(RUN)
                .to_string()
        };
        let got = planted(
            &base,
            run("mov rax, qword ptr [rdi + 0x20]", SITE, 0, &|p| {
                let (stops, sites, digests) = clean(p, 1);
                (stops, sites.replace(p.digest(RUN), &digest_before), digests)
            }),
        );
        assert!(
            got.iter().any(|f| f.contains("syscall3run's body changed")),
            "{got:#?}"
        );
    }

    #[test]
    fn a_rule_that_names_nothing_is_refused() {
        let base = baseline();
        // No closure, and no escaping one, is in the image: the rule's set is empty.
        let got = planted(
            &base,
            run(FEED, SITE, 0, &|p| {
                let (stops, sites, digests) = clean(p, 1);
                (
                    stops,
                    sites.replace(&format!("exact\t{HELPER}"), "closure\t-"),
                    digests,
                )
            }),
        );
        assert!(
            got.iter().any(|f| f.contains("names no function")),
            "{got:#?}"
        );
    }

    #[test]
    fn a_jump_table_without_its_bound_is_refused() {
        let base = baseline();
        let got = planted(
            &base,
            run(FEED, SITE, 0, &|p| {
                let (stops, sites, digests) = clean(p, 1);
                (
                    stops,
                    sites.replace(&format!("exact\t{HELPER}"), "jumptable\t-"),
                    digests,
                )
            }),
        );
        assert!(
            got.iter()
                .any(|f| f.contains("listed as a jump table, but nothing bounds it")),
            "{got:#?}"
        );
    }

    #[test]
    fn test_code_outside_the_listed_proofs_is_refused() {
        let base = baseline();
        let got = planted(
            &base,
            run(FEED, SITE, 0, &|p| {
                let (stops, sites, digests) = clean(p, 1);
                (stops, sites, digests.replace("proof-tc", "proof"))
            }),
        );
        assert!(
            got.iter()
                .any(|f| f.contains("not a proof listed as test code")),
            "{got:#?}"
        );
    }

    #[test]
    fn a_proof_off_the_list_is_refused() {
        let base = baseline();
        let got = planted(
            &base,
            run(FEED, SITE, 0, &|p| {
                let (stops, sites, _) = clean(p, 1);
                (stops.replace("\tTC\t", "\tKW\t"), sites, String::new())
            }),
        );
        assert!(
            got.iter()
                .any(|f| f.contains("named like a proof and is not on the list")),
            "{got:#?}"
        );
    }

    #[test]
    fn the_kernels_own_work_reached_by_a_call_is_refused() {
        let base = baseline();
        let got = planted(
            &base,
            run(FEED, SITE, 0, &|p| {
                let (stops, sites, digests) = clean(p, 1);
                (
                    stops.replace("\tU\t-\tR1,R2", "\tKW\t-\tR1,R2"),
                    sites,
                    digests,
                )
            }),
        );
        assert!(
            got.iter()
                .any(|f| f.contains("the calls and faults reach it")),
            "{got:#?}"
        );
    }

    #[test]
    fn a_listed_function_that_changes_is_refused() {
        let base = baseline();
        let got = planted(
            &base,
            run(FEED, SITE, 0, &|p| {
                let (stops, sites, digests) = clean(p, 1);
                (
                    stops,
                    sites,
                    digests.replace(p.digest(PROOF), "0000000000000000"),
                )
            }),
        );
        assert!(
            got.iter().any(|f| f.contains("(proof-tc) changed")),
            "{got:#?}"
        );
    }

    /// What the gate adds once `change` was made to the clean tables' stops and digests.
    fn with_tables(change: &dyn Fn(&Probe, String, String) -> (String, String)) -> Vec<String> {
        planted(
            &baseline(),
            run(FEED, SITE, 0, &|p| {
                let (stops, sites, digests) = clean(p, 1);
                let (stops, digests) = change(p, stops, digests);
                (stops, sites, digests)
            }),
        )
    }

    /// The fault that the list had: a function with a stop that was read could change its body, and nothing said so
    /// where the list held no digest of it.
    #[test]
    fn a_read_stop_holds_its_function_s_digest() {
        let without = |digests: &str, name: &str| -> String {
            let left: Vec<&str> = digests.lines().filter(|l| !l.contains(name)).collect();
            assert_eq!(left.len() + 1, digests.lines().count());
            left.join("\n")
        };
        let missing = format!(
            "release kernel: {HELPER}: a stop in it was read, and the list holds no digest of it"
        );
        for class in ["U", "I", "NT"] {
            let got = with_tables(&|_, stops, digests| {
                let stops = stops.replace("\tU\t-\tR1,R2", &format!("\t{class}\t-\tR1,R2"));
                (stops, without(&digests, HELPER))
            });
            assert_eq!(got, [missing.as_str()], "{class}");
        }
        // Another body than the one that was read.
        let got = with_tables(&|p, stops, digests| {
            let row = format!("{HELPER}\t{}", p.digest(HELPER));
            assert!(digests.contains(&row));
            (
                stops,
                digests.replace(&row, &format!("{HELPER}\t{}", "0".repeat(16))),
            )
        });
        assert_eq!(got.len(), 1, "{got:#?}");
        assert!(
            got[0].starts_with(&format!("release kernel: {HELPER} (read) changed (digest ")),
            "{got:#?}"
        );
        // A digest that no reading needs any more.
        let got = with_tables(&|p, stops, digests| {
            let spare = "_RNvNt11framekernel4work5spare";
            let more = format!(
                "{digests}\nrelease\t{spare}\t{}\tread\tread",
                p.digest(spare)
            );
            (stops, more)
        });
        assert_eq!(
            got,
            [
                "release kernel: _RNvNt11framekernel4work5spare (read): no stop in it was read, so its digest goes"
            ]
        );
        // A proof's own line holds what was read in it.
        let got = with_tables(&|_, stops, digests| {
            (stops.replace("\tTC\t-\tR6bsp", "\tU\t-\tR6bsp"), digests)
        });
        assert_eq!(got, Vec::<String>::new());
    }

    // ---- The tables' own form (TASKS item 413): what the walk would skip or take in silence.

    /// Small tables in their form: two stops, a site of each kernel and a digest.
    const FORM: [&str; 3] = [
        "# a comment\nbounds\ta.rs\tx[i]\t5\tf\t1\t1\tU\tU\tR1\tR1\ta bound\nbounds\ta.rs\tx[i]\t9\tf\t1\t0\tKW\t-\tR3\t-\tunread",
        "release\tf\t0\tcall rax\t00\tcoarse\t-\t-\t-\tread\nalpha\tf\t0\tcall rax\t00\tcoarse\t-\t-\t-\tread",
        "release\tprove\t00\tproof\tread",
    ];

    /// What [`table_failures`] says once `from` in the table at `which` is `to`.
    fn form(which: usize, from: &str, to: &str) -> Vec<String> {
        let mut tables = FORM.map(str::to_string);
        assert!(tables[which].contains(from), "{from:?}");
        tables[which] = tables[which].replacen(from, to, 1);
        table_failures(&Data {
            stops: &tables[0],
            sites: &tables[1],
            digests: &tables[2],
        })
    }

    #[test]
    fn tables_in_their_form_are_not_refused() {
        // "unread" is a word of reasons, and not the mark.
        assert_eq!(form(0, "unread", "unread"), Vec::<String>::new());
        assert_eq!(table_failures(&Data::builtin()), Vec::<String>::new());
    }

    #[test]
    fn the_mark_of_an_unread_row_is_refused_in_each_table() {
        for (which, from, name) in [
            (0, "a bound", "kernel_stops.tsv"),
            (1, "read", "kernel_stops_sites.tsv"),
            (2, "\tread", "kernel_stops_digests.tsv"),
        ] {
            let to = format!("{}{MARK} was: read", if which == 2 { "\t" } else { "" });
            let got = form(which, from, &to);
            assert_eq!(got.len(), 1, "{got:#?}");
            assert!(
                got[0].starts_with(name)
                    && got[0].contains("read it, write the reason, take the mark"),
                "{got:#?}"
            );
        }
        // Anywhere in the row, and not only where the tool puts it.
        assert_eq!(form(0, "a bound", &format!("a bound {MARK}")).len(), 1);
    }

    #[test]
    fn a_row_out_of_form_is_refused_and_not_skipped() {
        for (which, from, to, want) in [
            (0, "\tR1\tR1\t", "\tR1\t", "with 11 columns, and not 12"),
            (
                1,
                "\tcoarse\t",
                "\t\tcoarse\t",
                "with 11 columns, and not 10",
            ),
            (0, "x[i]\t9\tf", "x[i]\t5\tf", "stands twice"),
            (1, "alpha", "release", "stands twice"),
            (1, "alpha", "beta", "no kernel `beta`"),
            (2, "release", "Release", "no kernel `Release`"),
            (0, "a bound", " ", "without a reason"),
        ] {
            let got = form(which, from, to);
            assert_eq!(got.len(), 1, "{want}: {got:#?}");
            assert!(got[0].contains(want), "{want}: {got:#?}");
        }
    }

    // ---- The escape analysis's forms (owner item 440: nine planted forms, each with its negative).

    /// The closure the forms take, at 0x4000; `escaping` says whether its address leaves.
    fn closure_escapes(lines: &[&str]) -> bool {
        let symbols: &[(u64, &str)] = &[
            (0x1000, "_RNvNtCs2_11framekernel4test5taker"),
            (0x2000, "_RNvNtCs2_11framekernel4test6callee"),
            (0x4000, "_RNCNvNtCs2_11framekernel4test5taker0B3_"),
            (0x5000, "memcpy"),
            (0x6000, "_RNvNtCs2_11framekernel4test5alloc"),
        ];
        let image = Image::new(
            "forms",
            None,
            Vec::new(),
            Shape::Elf {
                sections: Vec::new(),
                relocations: HashMap::new(),
                got: (0, 0),
            },
            symbols
                .iter()
                .map(|(a, n)| (*a, (*n).to_string()))
                .collect(),
            true,
        )
        .unwrap();
        let insns: Vec<_> = lines.iter().filter_map(|l| instruction(l)).collect();
        let calls = image.calls(&insns);
        let m = Model::new(&image, &insns, &calls);
        escaping(&m).contains(&2)
    }

    const TAKE_RDI: &str = "1000: lea rdi, [rip + 0x2ff9] # 0x4000";
    const TAKE_RAX: &str = "1000: lea rax, [rip + 0x2ff9] # 0x4000";

    #[test]
    fn form_1_in_a_register_to_a_callee_that_stores_it() {
        let taker = [TAKE_RDI, "1007: call 0x2000 <callee>", "100c: ret"];
        let stores = [
            "2000: mov qword ptr [rip + 0x100], rdi # 0x2107",
            "2007: ret",
        ];
        let keeps = ["2000: mov qword ptr [rsp + 0x8], rdi", "2005: ret"];
        assert!(closure_escapes(&[&taker[..], &stores[..]].concat()));
        assert!(!closure_escapes(&[&taker[..], &keeps[..]].concat()));
    }

    #[test]
    fn form_2_inside_a_struct_passed_by_its_address() {
        let taker = [
            TAKE_RAX,
            "1007: mov qword ptr [rsp + 0x10], rax",
            "100c: mov eax, 0x1",
            "1011: lea rdi, [rsp + 0x8]",
            "1016: call 0x2000 <callee>",
            "101b: ret",
        ];
        let stores = [
            "2000: mov rax, qword ptr [rdi + 0x8]",
            "2004: mov qword ptr [rip + 0x100], rax # 0x210b",
            "200b: ret",
        ];
        let calls_it = [
            "2000: mov rcx, qword ptr [rdi + 0x8]",
            "2004: call rcx",
            "2006: ret",
        ];
        assert!(closure_escapes(&[&taker[..], &stores[..]].concat()));
        assert!(!closure_escapes(&[&taker[..], &calls_it[..]].concat()));
    }

    #[test]
    fn form_3_in_a_struct_nested_two_deep() {
        let taker = [
            TAKE_RAX,
            "1007: mov qword ptr [rsp + 0x20], rax",
            "100c: lea rcx, [rsp + 0x18]",
            "1011: mov qword ptr [rsp + 0x8], rcx",
            "1016: mov eax, 0x1",
            "101b: lea rdi, [rsp]",
            "101f: call 0x2000 <callee>",
            "1024: ret",
        ];
        let stores = [
            "2000: mov rax, qword ptr [rdi + 0x8]",
            "2004: mov rcx, qword ptr [rax + 0x8]",
            "2008: mov qword ptr [rip + 0x100], rcx # 0x210f",
            "200f: ret",
        ];
        let calls_it = [
            "2000: mov rax, qword ptr [rdi + 0x8]",
            "2004: mov rcx, qword ptr [rax + 0x8]",
            "2008: call rcx",
            "200a: ret",
        ];
        assert!(closure_escapes(&[&taker[..], &stores[..]].concat()));
        assert!(!closure_escapes(&[&taker[..], &calls_it[..]].concat()));
    }

    #[test]
    fn form_4_written_through_an_out_pointer_into_the_callers_frame() {
        // The taking is in the callee; the caller passes its own frame's slot and stores what
        // comes back. The write through the out-pointer leaves the callee's frame.
        let caller = [
            "1000: lea rdi, [rsp + 0x8]",
            "1005: call 0x2000 <callee>",
            "100a: mov rax, qword ptr [rsp + 0x8]",
            "100f: mov qword ptr [rip + 0x100], rax # 0x1116",
            "1016: ret",
        ];
        let writes = [
            "2000: lea rax, [rip + 0x1ff9] # 0x4000",
            "2007: mov qword ptr [rdi], rax",
            "200a: xor eax, eax",
            "200c: ret",
        ];
        let own_frame = [
            "2000: lea rax, [rip + 0x1ff9] # 0x4000",
            "2007: mov qword ptr [rsp + 0x8], rax",
            "200c: xor eax, eax",
            "200e: ret",
        ];
        assert!(closure_escapes(&[&caller[..], &writes[..]].concat()));
        assert!(!closure_escapes(&[&caller[..], &own_frame[..]].concat()));
    }

    #[test]
    fn form_5_returned_by_value() {
        assert!(closure_escapes(&[TAKE_RAX, "1007: ret"]));
        assert!(!closure_escapes(&[
            TAKE_RAX,
            "1007: mov qword ptr [rsp + 0x8], rax",
            "100c: xor eax, eax",
            "100e: ret",
        ]));
    }

    #[test]
    fn form_6_stored_into_a_heap_object() {
        let heap = [
            "1000: call 0x6000 <alloc>",
            "1005: lea rcx, [rip + 0x2ff4] # 0x4000",
            "100c: mov qword ptr [rax + 0x8], rcx",
            "1010: ret",
        ];
        let frame = [
            "1000: call 0x6000 <alloc>",
            "1005: lea rcx, [rip + 0x2ff4] # 0x4000",
            "100c: mov qword ptr [rsp + 0x8], rcx",
            "1011: ret",
        ];
        assert!(closure_escapes(&heap));
        assert!(!closure_escapes(&frame));
    }

    /// Forms 7 and 8: the gap-closed form treats every indirect callee, a GOT call's too, as
    /// unknown (owner item 440), so a value passed to one escapes, and the negative does too:
    /// an over-approximation, never a miss. Calling through the value itself stays.
    #[test]
    fn form_7_through_an_indirect_call() {
        assert!(closure_escapes(&[
            TAKE_RDI,
            "1007: call qword ptr [rbx + 0x18]",
            "100a: ret"
        ]));
        assert!(!closure_escapes(&[TAKE_RDI, "1007: call rdi", "1009: ret"]));
    }

    #[test]
    fn form_8_through_a_got_call() {
        assert!(closure_escapes(&[
            TAKE_RDI,
            "1007: call qword ptr [rip + 0x7ff3] # 0x9000",
            "100d: ret",
        ]));
    }

    #[test]
    fn form_9_copied_by_a_memcpy_of_its_struct() {
        let taker = [
            TAKE_RAX,
            "1007: mov qword ptr [rsp + 0x10], rax",
            "100c: mov eax, 0x1",
            "1011: lea rsi, [rsp + 0x8]",
            "1016: lea rdi, [rsp + 0x40]",
            "101b: mov edx, 0x18",
            "1020: call 0x5000 <memcpy>",
            "1025: ret",
        ];
        let memcpy = [
            "5000: mov rax, qword ptr [rsi + 0x8]",
            "5004: mov qword ptr [rdi + 0x8], rax",
            "5008: ret",
        ];
        assert!(closure_escapes(&[&taker[..], &memcpy[..]].concat()));
        assert!(!closure_escapes(&[
            TAKE_RAX,
            "1007: mov qword ptr [rsp + 0x10], rax",
            "100c: mov eax, 0x1",
            "1011: ret",
        ]));
    }

    // --- the bounds that reasons name ---

    /// The names of bounds in `text`: `B-`, `I-` or `L-` and small letters, where a word begins.
    fn bounds_in(text: &str) -> BTreeSet<&str> {
        let begins = |at: usize| {
            !text[..at].ends_with(|c: char| c.is_alphanumeric() || c == '-' || c == '_')
        };
        ["B-", "I-", "L-"]
            .into_iter()
            .flat_map(|kind| text.match_indices(kind))
            .filter(|&(at, _)| begins(at))
            .filter_map(|(at, kind)| {
                let word = &text[at + kind.len()..];
                let end = word
                    .find(|c: char| !c.is_ascii_lowercase())
                    .unwrap_or(word.len());
                (end > 0).then(|| &text[at..at + kind.len() + end])
            })
            .collect()
    }

    /// What is out of step between the bounds that the last column of `tables` names and those that
    /// `head` explains.
    fn bounds_out_of_step(tables: &[&str], head: &str) -> Vec<String> {
        let named: BTreeSet<&str> = tables
            .iter()
            .flat_map(|table| table.lines())
            .filter(|line| !line.starts_with('#'))
            .filter_map(|line| line.rsplit('\t').next())
            .flat_map(bounds_in)
            .collect();
        let explained: BTreeSet<&str> = head
            .lines()
            .filter_map(|line| line.strip_prefix("//! - **")?.split_once("** ("))
            .map(|(name, _)| name)
            .filter(|name| bounds_in(name).contains(name))
            .collect();
        let unexplained = named
            .difference(&explained)
            .map(|name| format!("{name} has no sentence"));
        let unused = explained
            .difference(&named)
            .map(|name| format!("no reason names {name}"));
        unexplained.chain(unused).collect()
    }

    /// A reason may rest on a bound by its name only if this file's head says what the name means,
    /// and the head explains none that no reason names (TASKS item 413).
    #[test]
    fn every_bound_that_a_reason_names_is_explained() {
        let head = include_str!("kernel_stops.rs");
        assert_eq!(
            bounds_out_of_step(&[STOPS, SITES, DIGESTS], head),
            Vec::<String>::new()
        );
        // The controls: a name that nobody explained, and a sentence that nobody needs.
        let row = "a\tb\tB-queue: below `N`, by L-place.\n#\tB-comment\nc\tSUB-word and B-\n";
        let both = "//! - **B-queue** (`a.rs`): x.\n//! - **L-place** (`b.rs`): y.\n";
        assert_eq!(bounds_out_of_step(&[row], both), Vec::<String>::new());
        let one = "//! - **B-queue** (`a.rs`): x.\n//! - **B-older** (`b.rs`): y.\n";
        assert_eq!(
            bounds_out_of_step(&[row], one),
            ["L-place has no sentence", "no reason names B-older"]
        );
    }
}
