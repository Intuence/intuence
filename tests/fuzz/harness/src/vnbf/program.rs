//! The Loader Service's planner (VNBF §8.3; TASKS item 247): what `intuence-loader-plan` makes of any
//! file, held against the file itself.
//!
//! The first byte of an input says what the rest is. With [`WRITTEN`] set, the rest are the choices for
//! [`program`], which writes a program that the planner mostly takes. Otherwise the low six bits say
//! how many import slots follow, of six bytes each, and behind them stands the file. The planner always
//! gets the file's own digest, since another one is refused before anything is read.
//!
//! The judge parses the file a second time and works out every page from the segments, the relocations
//! and the import slots. It reads the relocations with the same reader as the planner
//! (`vnbf_format::read_relocs`), which the target `vnbf_image` judges.

use arbitrary::{Result, Unstructured};
use intuence_loader_outcome::{
    LOWEST, MAX_COPIED_PAGES, MAX_PAGE_TABLES, MAX_RELRO_PAGES, MAX_STACK_PAGES,
    MAX_WRITABLE_PAGES, Outcome, SERVICE, USER_END,
};
use intuence_loader_plan::{Abi, Access, Known, KnownFault, MAX_SLOTS, Plan, PlanError, Slot};
use std::collections::{BTreeMap, BTreeSet};
use vnbf_format::{Flags, Image, Kind, ParseOptions, Section, merkle_hash_blocks, read_relocs};

use super::{
    EXE, EXECUTE, MANIFEST, MAPPABLE, MERKLE, NO_MERKLE, PAGE, PAGE64, READ, RELRO, REQUIRED,
    SEGMENT, WRITE, content, greedy_relocs, layout, n64, put, round_up,
};
use crate::fixed_bytes;
use crate::vcbor::{ExeFields, exe_manifest};

/// Set in the first byte of an input whose rest are choices for [`program`].
pub const WRITTEN: u8 = 0x80;

/// Bytes of an import slot in an input: where it is, and where its export is.
const SLOT: usize = 6;

/// Bytes of choices for one of the harness's own programs. One segment's contents can take 256 of them.
const CHOICES: usize = 2048;

const CORE: [u8; 32] = [0xC0; 32];
const ABI: Abi = Abi {
    major: 1,
    oldest_minor: 0,
    newest_minor: 9,
};

/// The target `loader_plan`. Whether the planner took the program.
pub fn exercise(data: &[u8]) -> bool {
    let Some((&first, rest)) = data.split_first() else {
        return false;
    };
    if first & WRITTEN != 0 {
        return program(&mut Unstructured::new(rest))
            .is_ok_and(|(file, slots)| judge(&file, &slots));
    }
    let count = usize::from(first & 0x3F).min(MAX_SLOTS);
    let Some((slots, file)) = rest.split_at_checked(count * SLOT) else {
        return false;
    };
    let slots: Vec<Slot> = slots
        .as_chunks::<SLOT>()
        .0
        .iter()
        .map(|&[a, b, c, d, e, f]| Slot {
            at: u32::from_le_bytes([a, b, c, d]).into(),
            export: u16::from_le_bytes([e, f]).into(),
        })
        .collect();
    judge(file, &slots)
}

/// Writes a program from `u`'s choices, and says where its import slots are. Now and then one rule or
/// another is broken, and a few bytes are flipped. Once `u` has nothing left, `ratio` always says yes, so
/// each of these breaks is asked for as the rare no.
pub fn program(u: &mut Unstructured<'_>) -> Result<(Vec<u8>, Vec<Slot>)> {
    let mut plans = vec![super::Plan::plain(MANIFEST, Vec::new(), 0)];
    let mut slots = Vec::new();
    let mut writable = Vec::new();
    let mut rva = PAGE64 * u.int_in_range(0..=2u64)?;
    let mut entry = 0;
    let code = u.int_in_range(0..=2usize)?;
    for k in 0..=code + u.int_in_range(0..=3usize)? {
        let perm = if k == code {
            READ | EXECUTE
        } else {
            *u.choose(&[READ, READ | WRITE, READ | WRITE | RELRO])?
        };
        let whole = if perm & EXECUTE != 0 { 15 } else { 4 };
        let len = if u.ratio(whole, 16)? {
            PAGE * u.int_in_range(1..=2usize)?
        } else {
            u.int_in_range(usize::from(k == code)..=9000)?
        };
        let mut stored = content(u, len)?;
        let more = u.ratio(if perm & WRITE != 0 { 8 } else { 1 }, 16)?;
        let pages = n64(len.max(1).div_ceil(PAGE)) + u64::from(more);
        if k == code {
            entry = rva + u.int_in_range(0..=n64(len) - 1)?;
        }
        if perm & RELRO != 0 && len >= 32 {
            // Relocations in the first half, imports in the second, so that no slot is both.
            let half = (len / 2).next_multiple_of(8);
            writable.push((rva, n64(half)));
            let mut at = half;
            while at + 8 <= len && u.ratio(3, 4)? && slots.len() < MAX_SLOTS {
                put(&mut stored, at, &[0; 8]);
                let export = if u.ratio(63, 64)? {
                    u.int_in_range(0..=PAGE64 - 1)?
                } else {
                    u.arbitrary()?
                };
                let at_rva = rva + n64(at);
                slots.push(Slot { at: at_rva, export });
                at += 8 * u.int_in_range(1..=8usize)?;
            }
        } else if perm & WRITE != 0 && len >= 8 {
            writable.push((rva, n64(len)));
        }
        plans.push(super::Plan {
            kind: SEGMENT,
            flags: REQUIRED | MAPPABLE | perm,
            stored,
            mem_offset: rva,
            mem_size: pages * PAGE64,
            integrity: 1,
            merkle_index: NO_MERKLE,
        });
        rva += pages * PAGE64;
        // Beside each other, with a small gap, or 2 MiB and more apart, for the page tables.
        rva += PAGE64
            * if u.ratio(1, 8)? {
                512 * u.int_in_range(1..=3u64)?
            } else {
                u.int_in_range(0..=1u64)?
            };
    }
    if !writable.is_empty() && u.ratio(7, 8)? {
        plans.push(greedy_relocs(u, &writable)?);
    }

    let mut pages = |most: u64| -> Result<u64> { Ok(PAGE64 * u.int_in_range(1..=most)?) };
    let stack = (pages(MAX_STACK_PAGES + 1)?, PAGE64);
    let fields = ExeFields {
        // Neither is checked by the planner (errata EX5).
        build_id: [0x11; 32],
        cpu_features: u64::from(!u.ratio(31, 32)?),
        cet: (true, false),
        entry,
        abi: (u16::from(u.ratio(31, 32)?), u.int_in_range(0..=10)?),
        image_span: rva + PAGE64,
        stack,
    };
    plans[0] = super::Plan::plain(MANIFEST, exe_manifest(u, &fields)?, 0);

    // Hash blocks of the right number. What they hold is the kernel's to check, and not the planner's.
    for i in 0..plans.len() {
        let blocks = merkle_hash_blocks(n64(plans[i].stored.len()));
        if plans[i].kind == SEGMENT && blocks != 0 {
            plans[i].merkle_index = u32::try_from(plans.len()).unwrap_or(NO_MERKLE);
            let blocks = usize::try_from(blocks).unwrap_or(0);
            plans.push(super::Plan::plain(MERKLE, vec![0; blocks * PAGE], 2));
        }
    }
    let mut file = layout(EXE, &plans);
    if u.ratio(31, 32)? {
        let at = round_up(file.len(), 8);
        file.resize(at + 64, 0x5A);
        file[at - at % 8..at].iter_mut().for_each(|byte| *byte = 0);
        put(&mut file, 32, &n64(at).to_le_bytes());
        put(&mut file, 40, &64u64.to_le_bytes());
    }
    if !u.ratio(3, 4)? {
        for _ in 0..u.int_in_range(1..=3)? {
            let at = u.choose_index(file.len())?;
            file[at] ^= u.int_in_range(1..=255u8)?;
        }
    }
    Ok((file, slots))
}

/// Plans `file` and judges what came of it. Whether it was taken.
fn judge(file: &[u8], slots: &[Slot]) -> bool {
    let digest = file
        .get(48..112)
        .and_then(|digest| digest.try_into().ok())
        .unwrap_or([0; 64]);
    let known = Known::new(digest, CORE, slots).expect("no more slots than a block holds");
    let read = Known::read(&known.write());
    if digest == [0; 64] {
        assert_eq!(read, Err(KnownFault::Empty));
    } else {
        assert_eq!(read, Ok(known), "a block reads as something else");
    }
    let plan = match Plan::new(file, &known, &CORE, ABI) {
        Ok(plan) => plan,
        Err(error) => {
            assert_ne!(error, PlanError::Another, "the digest is the file's own");
            let outcome = error.outcome();
            assert!(matches!(outcome, Outcome::Refused(_)));
            assert_eq!(Outcome::from_code(outcome.code()), Some(outcome));
            return false;
        }
    };
    parts(&plan, file, slots);
    places(&plan, &digest);
    true
}

/// Each segment is mapped whole, once, with no more rights than it has, and holds what it has to.
fn parts(plan: &Plan<'_>, file: &[u8], slots: &[Slot]) {
    let image = Image::parse(file, ParseOptions::default()).expect("the planner parsed it");
    let segments: Vec<Section<'_>> = image
        .sections()
        .filter(|section| section.entry.kind() == Kind::Segment)
        .collect();
    let mut relocated = BTreeSet::new();
    for section in image.sections() {
        if section.entry.kind() == Kind::Relocs {
            read_relocs(&image, &section, |at| {
                relocated.insert(at);
            })
            .expect("the planner read them");
        }
    }
    let imports: BTreeMap<u64, u64> = slots.iter().map(|slot| (slot.at, slot.export)).collect();
    assert_eq!(imports.len(), slots.len());

    let bases = [LOWEST, USER_END - plan.span()];
    let core = USER_END - PAGE64;
    let (mut free, mut count, mut mapped) = (0, 0, 0);
    let (mut writable, mut after_relocation, mut copied) = (0, 0, 0);
    let mut written = 0;
    // What unmapping can cost, worked out again: 128 pages a round, two units for a round in the
    // service's own space, and seven dropped places of the stack and of the lowest part.
    let rounds = |pages: u64| (0..pages).step_by(128).fold(0, |rounds, _| rounds + 1);
    let mut units = 2 + 7 * (rounds(plan.stack_pages()) + rounds(plan.lowest().pages));
    for part in plan.parts() {
        assert!(part.at >= free && part.at.is_multiple_of(PAGE64) && part.pages != 0);
        free = part.end();
        count += 1;
        mapped += part.pages;
        let segment = segments
            .iter()
            .find(|s| {
                let end = s.entry.mem_offset + s.entry.mem_size.next_multiple_of(PAGE64);
                s.entry.mem_offset <= part.at && part.end() <= end
            })
            .expect("a part lies in one segment");
        let flags = segment.entry.flags;
        let relro = flags.has(Flags::RELRO);
        let access = if flags.has(Flags::EXECUTE) {
            Access::ReadExecute
        } else if flags.has(Flags::WRITE) && !relro {
            Access::ReadWrite
        } else {
            Access::Read
        };
        assert_eq!(part.access, access);

        let into = usize::try_from(part.at - segment.entry.mem_offset).expect("within 2 GiB");
        let content = segment.stored.get(into..).unwrap_or(&[]);
        let filled = match part.kind {
            intuence_loader_plan::Kind::File { offset } => {
                assert!(offset.is_multiple_of(PAGE64) && access != Access::ReadWrite);
                let from = usize::try_from(offset).expect("inside the file");
                let bytes = usize::try_from(part.bytes()).expect("inside the file");
                let pages = &file[from..from + bytes];
                let (own, behind) = pages.split_at(content.len().min(bytes));
                assert!(content.starts_with(own) && behind.iter().all(|byte| *byte == 0));
                continue;
            }
            intuence_loader_plan::Kind::Made { filled } => filled,
        };
        assert!(access != Access::ReadExecute && filled <= part.pages);
        assert!(n64(content.len()) <= filled * PAGE64);
        units += 2 * rounds(filled);
        match access {
            Access::ReadWrite => writable += part.pages,
            _ if relro => after_relocation += part.pages,
            _ => copied += part.pages,
        }
        for base in bases {
            let bytes = usize::try_from(filled * PAGE64).expect("not more than the file has");
            // Whatever the pages held before is gone.
            let mut pages = vec![0xEE; bytes];
            plan.fill(part, base, core, &mut pages)
                .expect("a part of the plan can be filled");
            for (i, word) in pages.as_chunks::<8>().0.iter().enumerate() {
                let at = part.at + 8 * n64(i);
                let mut was = [0; 8];
                for (to, from) in was.iter_mut().zip(content.iter().skip(8 * i)) {
                    *to = *from;
                }
                let was = u64::from_le_bytes(was);
                let wants = match imports.get(&at) {
                    Some(export) => {
                        assert!(relro && was == 0 && !relocated.contains(&at));
                        written += 1;
                        core + export
                    }
                    None if relocated.contains(&at) => {
                        written += 1;
                        was + base
                    }
                    None => was,
                };
                assert_eq!(u64::from_le_bytes(*word), wants, "{at:#x} at {base:#x}");
            }
        }
    }
    assert_eq!(written, 2 * (imports.len() + relocated.len()));
    assert!((1..=6).contains(&count) && free <= plan.span() && plan.entry() < plan.span());
    let all = segments
        .iter()
        .map(|segment| segment.entry.mem_size.div_ceil(PAGE64));
    assert_eq!(mapped, all.sum::<u64>());
    assert!(writable <= MAX_WRITABLE_PAGES && after_relocation <= MAX_RELRO_PAGES);
    assert!(copied <= MAX_COPIED_PAGES && plan.page_tables() <= MAX_PAGE_TABLES);
    assert!((1..=MAX_STACK_PAGES).contains(&plan.stack_pages()));
    assert_eq!(plan.unmapping().most, units, "what unmapping can cost");
    assert!(units <= SERVICE.change_burst.into());
}

/// The places that are taken, out of some near `system.core` and near the program.
fn places(plan: &Plan<'_>, digest: &[u8; 64]) {
    let near = |to: u64, by: u8| to.wrapping_add_signed(i64::from(by.cast_signed()) * 4096);
    let apart = |one: (u64, u64), other: (u64, u64)| one.1 <= other.0 || other.1 <= one.0;
    let inside = |(from, to): (u64, u64)| from >= LOWEST && to <= USER_END;
    let core = LOWEST + 100 * PAGE64;
    let core_at = (core, core + PAGE64);
    let lowest = plan.lowest().at;

    let mut draws = digest.iter();
    let mut held = 0;
    let base = plan.draw_image(
        core,
        |_| {
            held += 1;
            draws.next().map(|by| near(core + lowest, *by)).ok_or(())
        },
        |_, _| Ok(()),
    );
    assert!((1..=8).contains(&held));
    let base = base.unwrap_or(core + PAGE64);
    let image = (base, base + plan.span());
    assert!(inside(image) && apart(image, core_at));

    let stack = plan.stack_pages() * PAGE64;
    let drawn = plan.draw_stack(
        base,
        core,
        || draws.next().map(|by| near(base, *by)).ok_or(()),
        |_| Ok(()),
    );
    if let Ok(at) = drawn {
        let room = (at - PAGE64, at + stack + PAGE64);
        assert!(inside(room) && apart(room, image) && apart(room, core_at));
    }
}

/// The committed seeds: four programs that are taken, each as its file and as the choices that wrote it.
pub fn seeds() -> Vec<Vec<u8>> {
    let mut seeds = Vec::new();
    for start in 0..2000 {
        if seeds.len() == 8 {
            break;
        }
        let data = fixed_bytes(start, CHOICES);
        let Ok((file, slots)) = program(&mut Unstructured::new(&data)) else {
            continue;
        };
        // With imports, and not large.
        if slots.is_empty() || file.len() > 40 * 1024 || !judge(&file, &slots) {
            continue;
        }
        let mut seed = vec![u8::try_from(slots.len()).unwrap_or(0)];
        for slot in &slots {
            seed.extend_from_slice(&slot.at.to_le_bytes()[..4]);
            seed.extend_from_slice(&slot.export.to_le_bytes()[..2]);
        }
        seed.extend_from_slice(&file);
        seeds.push(seed);
        seeds.push([&[WRITTEN][..], &data].concat());
    }
    seeds
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_committed_seeds_are_current() {
        crate::devices::check_seeds("loader_plan", &seeds());
    }

    #[test]
    fn every_seed_is_a_program_that_is_taken() {
        let seeds = seeds();
        assert_eq!(seeds.len(), 8);
        for (i, seed) in seeds.iter().enumerate() {
            assert!(exercise(seed), "seed {i}");
        }
    }

    /// A program whose choices run out has none of the breaks that [`program`] makes itself: no flipped byte, no
    /// processor feature, and the ABI's own major version. It isn't taken all the same, since the manifest's
    /// writer still breaks things there.
    #[test]
    fn a_program_whose_choices_run_out_is_not_broken_here() {
        assert!(Unstructured::new(&[]).ratio(1, 32).unwrap());
        let (file, slots) = program(&mut Unstructured::new(&[])).unwrap();
        assert!(slots.is_empty());
        assert_eq!(file[..8], super::super::MAGIC, "a byte is flipped");

        let image = Image::parse(&file, ParseOptions::default()).expect("the file is whole");
        let manifest = image
            .sections()
            .find(|section| section.entry.kind() == Kind::Manifest)
            .expect("it has a manifest");
        // One segment of two pages, and 2 MiB behind it.
        let fields = ExeFields {
            build_id: [0x11; 32],
            cpu_features: 0,
            cet: (true, false),
            entry: 0,
            abi: (1, 0),
            image_span: (2 + 512 + 1) * PAGE64,
            stack: (PAGE64, PAGE64),
        };
        let whole = exe_manifest(&mut Unstructured::new(&[]), &fields).unwrap();
        assert_eq!(manifest.stored, whole, "a field of the manifest is broken");
    }

    /// The writer's programs get past the first checks often enough, and every one is judged.
    #[test]
    fn written_programs_are_mostly_taken() {
        let (mut written, mut taken) = (0u64, 0u64);
        for start in 0..300 {
            let data = fixed_bytes(start, CHOICES);
            if let Ok((file, slots)) = program(&mut Unstructured::new(&data)) {
                written += 1;
                taken += u64::from(judge(&file, &slots));
            }
        }
        println!("the program writer: {written} written, {taken} taken");
        assert!(
            written >= 200 && taken * 4 >= written,
            "{taken} of {written}"
        );
    }

    /// Any bytes at all, short and long, with and without the writer.
    #[test]
    fn any_bytes_are_judged() {
        for start in 0..300 {
            let mut data = fixed_bytes(start, usize::try_from(start).unwrap() * 7);
            exercise(&data);
            for byte in data.iter_mut().take(1) {
                *byte &= !WRITTEN;
            }
            exercise(&data);
        }
    }
}
