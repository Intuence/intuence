//! The planner's tests: what comes out of a good program, each refusal with a program that breaks that
//! one rule, the places, the contents, and files that are broken anywhere.

use crate::testing::{ABI, CORE, PAGE, Program, R, RELRO, RW, RX, plain, program, seg};
use crate::{
    Access, DrawError, FillError, ImportFault, Item, Kind, Known, Limit, Part, Plan, PlanError,
    Slot, Units, Unmapped,
};
use intuence_loader_outcome::{LOWEST, MAX_PLACE_DRAWS, Outcome, Refusal, USER_END};
use vnbf_format::{Error, ExecutableError, ManifestError, RelocsError};

fn changed(change: impl FnOnce(&mut Program)) -> Program {
    let mut p = program();
    change(&mut p);
    p
}

// ------------------------------------------------------------------ the parts

#[test]
fn the_usual_program_has_these_parts() {
    program().planned(|plan| {
        let parts: Vec<_> = plan
            .parts()
            .map(|part| {
                let filled = match part.kind {
                    Kind::File { .. } => None,
                    Kind::Made { filled } => Some(filled),
                };
                (part.at, part.pages, part.access, filled)
            })
            .collect();
        assert_eq!(
            parts,
            [
                // Of a page and a half of read-only data the first page comes from the file.
                (0, 1, Access::Read, None),
                (0x1000, 1, Access::Read, Some(1)),
                (0x2000, 2, Access::ReadExecute, None),
                (0x4000, 1, Access::Read, Some(1)),
                (0x6000, 4, Access::ReadWrite, Some(2)),
            ]
        );
        assert_eq!(plan.lowest(), plan.parts().next().unwrap());
        assert_eq!(plan.entry(), 0x2010);
        assert_eq!(plan.span(), 0xB000);
        assert_eq!(plan.stack_pages(), 8);
        // One at the top, six for the image and for the stack, three for `system.core` and for the
        // start record, seven for the screen.
        assert_eq!(plan.page_tables(), 1 + 6 + 6 + 3 + 3 + 7);
    });
}

/// Pages of zeros alone aren't filled, and a segment without contents has none to fill.
#[test]
fn only_pages_with_contents_are_filled() {
    let program = plain(vec![
        seg(RX, 0, 1, 4096),
        seg(RELRO, 0x1000, 2, 0),
        seg(RW, 0x3000, 3, 1),
        seg(RW, 0x6000, 3, 4096),
        seg(RW, 0x9000, 3, 4097),
    ]);
    program.planned(|plan| {
        let filled: Vec<_> = plan
            .parts()
            .filter_map(|part| match part.kind {
                Kind::File { .. } => None,
                Kind::Made { filled } => Some(filled),
            })
            .collect();
        assert_eq!(filled, [0, 1, 1, 2]);
    });
}

/// Read-only data in every shape: whole pages, a last page that is partly full, and pages of zeros.
#[test]
fn read_only_data_is_copied_as_little_as_it_can_be() {
    for (pages, content, expected) in [
        (1, 4096, &[(0, 1, None)][..]),
        (2, 8192, &[(0, 2, None)]),
        (1, 5, &[(0, 1, Some(1))]),
        (1, 0, &[(0, 1, Some(0))]),
        (2, 4097, &[(0, 1, None), (0x1000, 1, Some(1))]),
        (3, 8192, &[(0, 2, None), (0x2000, 1, Some(0))]),
    ] {
        let program = plain(vec![seg(R, 0, pages, content), seg(RX, 0x3000, 1, 4096)]);
        program.planned(|plan| {
            let parts: Vec<_> = plan
                .parts()
                .filter(|part| part.access == Access::Read)
                .map(|part| match part.kind {
                    Kind::File { .. } => (part.at, part.pages, None),
                    Kind::Made { filled } => (part.at, part.pages, Some(filled)),
                })
                .collect();
            assert_eq!(parts, expected, "{pages} pages, {content} bytes");
        });
    }
}

// ------------------------------------------------------------------ the contents

/// What the program finds if its parts are mapped as the plan says: the file's pages, and new ones that
/// `fill` wrote or that nobody did. Where no part is, `None`.
fn mapped(plan: &Plan<'_>, file: &[u8], base: u64, core: u64) -> Vec<Option<u8>> {
    let mut memory = vec![None; plan.span() as usize];
    for part in plan.parts() {
        let mut bytes = vec![0; part.bytes() as usize];
        match part.kind {
            Kind::File { offset } => {
                bytes.copy_from_slice(&file[offset as usize..][..part.bytes() as usize]);
            }
            Kind::Made { filled } => {
                // Whatever is in the pages before, nothing of it stays.
                let pages = &mut bytes[..(filled * PAGE) as usize];
                pages.fill(0xEE);
                plan.fill(part, base, core, pages).unwrap();
            }
        }
        for (to, from) in memory[part.at as usize..].iter_mut().zip(bytes) {
            assert_eq!(to.replace(from), None, "two parts at one place");
        }
    }
    memory
}

#[test]
fn the_parts_together_are_the_program() {
    let whole = plain(vec![
        seg(R, 0x1000, 3, 12288),
        seg(RX, 0x4000, 1, 100),
        seg(RELRO, 0x5000, 4, 9000),
        seg(RW, 0x9000, 2, 0),
    ]);
    for p in [program(), whole] {
        let file = p.file();
        let known = p.known(&file);
        let plan = Plan::new(&file, &known, &CORE, ABI).unwrap();
        for (base, core) in [
            (LOWEST, 0x7FFF_0000_0000),
            (0x5A5A_1234_5000, 0x1234_5678_9000),
            (USER_END - p.span, LOWEST),
        ] {
            let has = mapped(&plan, &file, base, core);
            let wants = p.memory(base, core);
            for (at, (has, wants)) in has.into_iter().zip(wants).enumerate() {
                // Between the segments and behind the last one nothing is mapped at all.
                let segment = p
                    .segments
                    .iter()
                    .find(|s| (s.at..s.at + s.pages * PAGE).contains(&(at as u64)));
                assert_eq!(has, segment.map(|_| wants), "{at:#x} at {base:#x}");
            }
        }
    }
}

#[test]
fn what_cannot_be_filled_is_refused() {
    program().planned(|plan| {
        let parts: Vec<Part> = plan.parts().copied().collect();
        let mut page = [0; 4096];
        let (base, core) = (LOWEST, 0x2000_0000);
        // From the file, and nowhere in the program.
        assert_eq!(
            plan.fill(&parts[0], base, core, &mut page),
            Err(FillError::Part)
        );
        let nowhere = Part {
            at: 0x5000,
            ..parts[3]
        };
        assert_eq!(
            plan.fill(&nowhere, base, core, &mut page),
            Err(FillError::Part)
        );
        // A page and not two, a byte too few, and one too many.
        assert_eq!(
            plan.fill(&parts[4], base, core, &mut page),
            Err(FillError::Length)
        );
        assert_eq!(
            plan.fill(&parts[3], base, core, &mut page[..4095]),
            Err(FillError::Length)
        );
        assert_eq!(
            plan.fill(&parts[3], base, core, &mut [0; 4097]),
            Err(FillError::Length)
        );
        // Values that run over: the first relocation there, and the last import slot.
        assert_eq!(
            plan.fill(&parts[3], u64::MAX, core, &mut page),
            Err(FillError::Slot(0x4000))
        );
        assert_eq!(
            plan.fill(&parts[3], base, u64::MAX - 0xFFE, &mut page),
            Err(FillError::Slot(0x4208))
        );
        assert_eq!(
            plan.fill(&parts[3], base, u64::MAX - 0xFFF, &mut page),
            Ok(())
        );
    });
}

// ------------------------------------------------------------------ the refusals

/// One program for each reason that the service has, and each breaks one rule.
#[test]
fn each_rule_has_its_own_refusal() {
    let slot = |at, export| {
        changed(|p| {
            p.slots = vec![Slot { at, export }];
        })
    };
    let import = PlanError::Import;
    let cases = [
        (
            changed(|p| p.signed = false),
            PlanError::Image(Error::UnsignedNotAllowed),
            Refusal::Image,
        ),
        // The usual rules of the manifest, and the two that need the image.
        (
            changed(|p| p.entry = 0x4000),
            PlanError::Manifest(ManifestError::EntryNotExecutable(0x4000)),
            Refusal::Manifest,
        ),
        (
            changed(|p| p.span = 0x9000),
            PlanError::Manifest(ManifestError::SegmentPastSpan {
                end: 0xA000,
                span: 0x9000,
            }),
            Refusal::Manifest,
        ),
        (
            changed(|p| p.abi = (1, 1)),
            PlanError::Abi((1, 1)),
            Refusal::Abi,
        ),
        (
            changed(|p| p.abi = (1, 5)),
            PlanError::Abi((1, 5)),
            Refusal::Abi,
        ),
        (
            changed(|p| p.abi = (2, 3)),
            PlanError::Abi((2, 3)),
            Refusal::Abi,
        ),
        (
            changed(|p| p.abi = (0, 3)),
            PlanError::Abi((0, 3)),
            Refusal::Abi,
        ),
        (
            changed(|p| p.cpu_features = 1),
            PlanError::CpuFeatures(1),
            Refusal::CpuFeatures,
        ),
        (changed(|p| p.core[31] ^= 1), PlanError::Core, Refusal::Core),
        (
            changed(|p| p.segments[0].flags = RX),
            PlanError::Code(ExecutableError::Segments(2)),
            Refusal::Code,
        ),
        (
            changed(|p| p.segments[1].content.truncate(4096)),
            PlanError::Code(ExecutableError::Memory {
                memory: 8192,
                pages: 4096,
            }),
            Refusal::Code,
        ),
        // Relocations in read-only data, half a word, and a bitmap with no address before it.
        (
            changed(|p| p.relocations.insert(0, 0x10)),
            PlanError::Relocations(RelocsError::Target(0x10)),
            Refusal::Relocations,
        ),
        (
            changed(|p| p.raw_relocations = Some(vec![0; 7])),
            PlanError::Relocations(RelocsError::Length(7)),
            Refusal::Relocations,
        ),
        (
            changed(|p| p.raw_relocations = Some(vec![3, 0, 0, 0, 0, 0, 0, 0])),
            PlanError::Relocations(RelocsError::BitmapFirst),
            Refusal::Relocations,
        ),
        // Two values that could run over: the first is named.
        (
            changed(|p| {
                p.put(0x4008, u64::MAX - USER_END + 1);
                p.put(0x6FF8, u64::MAX);
            }),
            PlanError::Addend(0x4008),
            Refusal::Relocations,
        ),
        (
            changed(|p| p.slots.swap(0, 1)),
            import(0x4010, ImportFault::Order),
            Refusal::Imports,
        ),
        (
            changed(|p| p.slots[2] = p.slots[1]),
            import(0x4018, ImportFault::Order),
            Refusal::Imports,
        ),
        (
            slot(0x4014, 0),
            import(0x4014, ImportFault::Misaligned),
            Refusal::Imports,
        ),
        // In read-only data, in the code, in data that the program can write, in a gap, behind the
        // contents, and outside the program.
        (
            slot(0x10, 0),
            import(0x10, ImportFault::Place),
            Refusal::Imports,
        ),
        (
            slot(0x2008, 0),
            import(0x2008, ImportFault::Place),
            Refusal::Imports,
        ),
        (
            slot(0x6010, 0),
            import(0x6010, ImportFault::Place),
            Refusal::Imports,
        ),
        (
            slot(0x5000, 0),
            import(0x5000, ImportFault::Place),
            Refusal::Imports,
        ),
        (
            slot(0x4210, 0),
            import(0x4210, ImportFault::Place),
            Refusal::Imports,
        ),
        (
            slot(u64::MAX - 7, 0),
            import(u64::MAX - 7, ImportFault::Place),
            Refusal::Imports,
        ),
        // Half of it in the contents.
        (
            changed(|p| p.segments[2].content.truncate(0x20C)),
            import(0x4208, ImportFault::Place),
            Refusal::Imports,
        ),
        (
            changed(|p| p.put(0x4018, 1 << 56)),
            import(0x4018, ImportFault::NotZero),
            Refusal::Imports,
        ),
        (
            changed(|p| p.relocations.insert(2, 0x4010)),
            import(0x4010, ImportFault::Relocated),
            Refusal::Imports,
        ),
        (
            changed(|p| p.relocations.insert(3, 0x4208)),
            import(0x4208, ImportFault::Relocated),
            Refusal::Imports,
        ),
        (
            slot(0x4010, 4096),
            import(0x4010, ImportFault::Export),
            Refusal::Imports,
        ),
        (
            changed(|p| {
                p.segments.push(seg(RW, 0xB000, 1, 8));
                p.segments.push(seg(RW, 0xC000, 1, 8));
                p.span = 0xD000;
            }),
            PlanError::TooMany(Limit::Parts, 7),
            Refusal::Mappings,
        ),
        (
            changed(|p| {
                p.segments[3].pages = 1281;
                p.span = 0x6000 + 1281 * PAGE;
            }),
            PlanError::TooMany(Limit::Writable, 1281),
            Refusal::Writable,
        ),
        (
            changed(|p| p.stack = 33 * PAGE),
            PlanError::TooMany(Limit::Stack, 33),
            Refusal::Stack,
        ),
        (
            plain(vec![seg(RX, 0, 1, 1), seg(RELRO, 0x1000, 5, 8)]),
            PlanError::TooMany(Limit::AfterRelocation, 5),
            Refusal::AfterRelocation,
        ),
        (
            plain(vec![seg(R, 0, 3, 4097), seg(RX, 0x3000, 1, 4096)]),
            PlanError::TooMany(Limit::Copied, 2),
            Refusal::Copied,
        ),
        (
            scattered(2),
            PlanError::TooMany(Limit::PageTables, 33),
            Refusal::PageTables,
        ),
        // One page more of code than `a_program_at_a_limit_is_taken` has. By hand: 2 for the first
        // page of the file, 28 for the filled pages, 7 for the stack, and 7 times 2 for the code.
        (
            much_to_unmap(129),
            PlanError::Unmapping(Units {
                most: 51,
                largest: Item {
                    what: Unmapped::Lowest,
                    pages: 129,
                    units: 14,
                },
            }),
            Refusal::Unmapping,
        ),
    ];
    for (program, error, refusal) in &cases {
        assert_eq!(program.refused(), Some(*error));
        assert_eq!(error.outcome(), Outcome::Refused(*refusal), "{error:?}");
    }
    for refusal in Refusal::ALL {
        let shown = cases.iter().any(|(_, _, of)| *of == refusal);
        assert!(shown, "no program is refused for {refusal:?}");
    }
}

/// Six parts of two pages each, 4 MiB apart, the last one of `last` pages. At the worst a border of
/// 2 MiB runs through each part of two pages, and no two parts share a table.
fn scattered(last: u64) -> Program {
    let at = |i: u64| i << 22;
    let mut p = plain(vec![
        seg(R, 0, 2, 8192),
        seg(RX, at(1), 2, 8192),
        seg(RELRO, at(2), 2, 8),
        seg(RW, at(3), 2, 8),
        seg(RW, at(4), 2, 8),
        seg(RW, at(5), last, 8),
    ]);
    p.stack = PAGE;
    p
}

/// `code` pages of code, and as many pages as a program may write, in five parts and full to the last
/// byte. The parts are cut so that filling them takes the most rounds: 3, 3, 3, 3 and 2.
fn much_to_unmap(code: u64) -> Program {
    let full = |flags, at, pages: u64| seg(flags, at, pages, (pages * PAGE) as usize);
    let mut segments = vec![full(RX, 0, code)];
    let mut at = code * PAGE;
    for pages in [257, 257, 257, 257, 252] {
        segments.push(full(RW, at, pages));
        at += pages * PAGE;
    }
    plain(segments)
}

/// Exactly as much as a program may have of each.
#[test]
fn a_program_at_a_limit_is_taken() {
    let at_the_limit = [
        changed(|p| {
            p.segments.push(seg(RW, 0xB000, 1, 8));
            p.span = 0xC000;
        }),
        changed(|p| {
            p.segments[3].pages = 1280;
            p.span = 0x6000 + 1280 * PAGE;
        }),
        changed(|p| p.stack = 32 * PAGE),
        plain(vec![seg(RX, 0, 1, 1), seg(RELRO, 0x1000, 4, 8)]),
        plain(vec![seg(R, 0, 2, 4097), seg(RX, 0x2000, 1, 4096)]),
        changed(|p| p.abi = (1, 2)),
        changed(|p| p.abi = (1, 4)),
        // The largest value that no base makes run over, and the last byte of `system.core`.
        changed(|p| p.put(0x4008, u64::MAX - USER_END)),
        changed(|p| p.slots[1].export = 4095),
        // Nothing but code. Its page is full, since the signature stands right behind it in the file.
        plain(vec![seg(RX, 0x7000, 1, 4096)]),
    ];
    for p in at_the_limit {
        p.planned(|_| ());
    }
    scattered(1).planned(|plan| assert_eq!(plan.page_tables(), 32));
    // The most that it can cost the service to unmap while a program's lowest part has one round.
    for code in [1, 128] {
        much_to_unmap(code).planned(|plan| assert_eq!(plan.unmapping().most, 2 + 28 + 7 + 7));
    }
    // The whole budget: nine rounds to fill, and three of the lowest part.
    let budget = plain(vec![
        seg(RX, 0, 384, 384 * 4096),
        seg(RW, 384 * PAGE, 1152, 1152 * 4096),
    ]);
    budget.planned(|plan| assert_eq!(plan.unmapping().most, 48));
}

/// All the pages that a program may write, in one part and full. Filling them alone takes ten rounds,
/// so 16 units, which the service had once, were too few for a program that is within every other limit.
#[test]
fn a_program_that_fills_all_it_may_write_is_taken() {
    let one_part = plain(vec![seg(RX, 0, 1, 1), seg(RW, 0x1000, 1280, 1280 * 4096)]);
    one_part.planned(|plan| {
        let largest = Item {
            what: Unmapped::Filled,
            pages: 1280,
            units: 20,
        };
        let most = 2 + 20 + 7 + 7;
        assert_eq!(*plan.unmapping(), Units { most, largest });
    });
}

/// What unmapping can cost, worked out by hand.
#[test]
fn unmapping_costs_this_much_at_most() {
    let item = |what, pages, units| Item { what, pages, units };
    // Of the usual program three parts have a page or two to fill, and its lowest part has one page.
    program().planned(|plan| {
        let largest = item(Unmapped::Stack, 8, 7);
        let most = 2 + 2 + 2 + 2 + 7 + 7;
        assert_eq!(*plan.unmapping(), Units { most, largest });
    });
    // Many pages without contents: nobody maps them to fill them.
    let nothing_to_fill = plain(vec![seg(RX, 0, 1, 1), seg(RW, 0x1000, 1280, 0)]);
    nothing_to_fill.planned(|plan| assert_eq!(plan.unmapping().most, 2 + 7 + 7));
    // The longest lowest part that the page tables have room for: 41 rounds, seven times.
    let mut long = plain(vec![seg(RX, 0, 5121, 5121 * 4096)]);
    long.stack = PAGE;
    let largest = item(Unmapped::Lowest, 5121, 287);
    let most = 2 + 7 + 287;
    let refused = PlanError::Unmapping(Units { most, largest });
    assert_eq!(long.refused(), Some(refused));
}

#[test]
fn as_many_imports_as_the_block_holds_are_taken() {
    let p = changed(|p| {
        p.relocations.truncate(1);
        p.slots = (0..32)
            .map(|i| Slot {
                at: 0x4100 + 8 * i,
                export: 16 * i,
            })
            .collect();
        for slot in p.slots.clone() {
            p.put(slot.at, 0);
        }
    });
    p.planned(|plan| {
        let part = plan.parts().nth(3).unwrap();
        let mut page = [0; 4096];
        plan.fill(part, LOWEST, 0x7000_0000, &mut page).unwrap();
        for i in 0..32 {
            let word = page[0x100 + 8 * i..][..8].try_into().unwrap();
            assert_eq!(u64::from_le_bytes(word), 0x7000_0000 + 16 * i as u64);
        }
    });
}

// ------------------------------------------------------------------ the digest first

#[test]
fn another_file_is_another_program_and_nothing_else_of_it_is_read() {
    let good = program().file();
    let known = program().known(&good);
    for bit in 0..512 {
        let mut other = good.clone();
        other[48 + bit / 8] ^= 1 << (bit % 8);
        // Nothing else about it is right, and still the reason is the digest.
        other[0] = 0;
        other.truncate(128);
        let error = Plan::new(&other, &known, &CORE, ABI).unwrap_err();
        assert_eq!(error, PlanError::Another, "bit {bit}");
        assert_eq!(error.outcome(), Outcome::Another);
    }
    // With the right digest, the same file is refused for what it breaks.
    let mut broken = good.clone();
    broken[0] = 0;
    assert_eq!(
        Plan::new(&broken, &known, &CORE, ABI).unwrap_err(),
        PlanError::Image(Error::BadMagic)
    );
    // Too short for a header.
    for length in [0, 1, 112, 127] {
        assert_eq!(
            Plan::new(&good[..length], &known, &CORE, ABI).unwrap_err(),
            PlanError::Image(Error::Truncated)
        );
    }
}

/// What the service asks of the first page, before it maps the others: whether it is the program, and how
/// long the file is. It never says anything that the plan of the whole file doesn't hold.
#[test]
fn the_first_bytes_say_how_long_the_file_is() {
    let p = program();
    let good = p.file();
    let known = p.known(&good);
    let ask = |file: &[u8]| known.file_length(file.first_chunk().expect("128 bytes"));
    let all = good.len() as u64;
    assert_eq!(ask(&good), Ok(all));

    let (mut refused, mut other_lengths) = (0, 0);
    for bit in 0..128 * 8 {
        let mut other = good.clone();
        other[bit / 8] ^= 1 << (bit % 8);
        let planned = Plan::new(&other, &known, &CORE, ABI);
        match ask(&other) {
            Err(error) => {
                refused += 1;
                assert_eq!(planned.unwrap_err(), error, "bit {bit}");
                assert_eq!(error == PlanError::Another, (384..896).contains(&bit));
            }
            Ok(length) if length != all => {
                other_lengths += 1;
                assert!(planned.is_err(), "bit {bit}");
            }
            Ok(_) => {}
        }
    }
    // The digest's bits at the least, and a length that isn't the file's.
    assert!(refused >= 512, "{refused}");
    assert!(other_lengths > 0);

    let unsigned = changed(|p| p.signed = false);
    let file = unsigned.file();
    let first = file.first_chunk().expect("128 bytes");
    assert_eq!(
        unsigned.known(&file).file_length(first),
        Err(PlanError::Image(Error::UnsignedNotAllowed))
    );
}

// ------------------------------------------------------------------ the places

/// Draws the image's place out of `places`, one after another: the result, and what was unmapped. When
/// none is left, the kernel refuses with -7.
fn drawn(plan: &Plan<'_>, core: u64, places: &[u64]) -> (Result<u64, DrawError<i64>>, Vec<u64>) {
    let mut left = places.iter();
    let mut dropped = Vec::new();
    let place = plan.draw_image(
        core,
        |part| {
            assert_eq!(part, plan.lowest());
            left.next().copied().ok_or(-7)
        },
        |at, part| {
            assert_eq!(part, plan.lowest());
            dropped.push(at);
            Ok(())
        },
    );
    (place, dropped)
}

const FAR: u64 = 0x6000_0000_0000;

#[test]
fn a_place_with_room_for_the_whole_image_is_taken() {
    // One whose lowest part isn't at its base.
    let p = plain(vec![seg(RX, 0x3000, 1, 1), seg(RW, 0x8000, 2, 8)]);
    assert_eq!(p.span, 0xA000);
    p.planned(|plan| {
        let core = 0x4000_0000;
        let taken = [
            LOWEST,
            USER_END - 0xA000,
            // Right behind `system.core`, and right before it.
            core + PAGE,
            core - 0xA000,
        ];
        for base in taken {
            assert_eq!(drawn(plan, core, &[base + 0x3000]), (Ok(base), vec![]));
        }
        let refused = [
            LOWEST - PAGE,
            USER_END - 0xA000 + PAGE,
            // With `system.core` in its first page, in its last one, and in the gap between its parts.
            core,
            core - 0xA000 + PAGE,
            core - 0x5000,
        ];
        for base in refused {
            let at = base + 0x3000;
            assert_eq!(
                drawn(plan, core, &[at, FAR]),
                (Ok(FAR - 0x3000), vec![at]),
                "{base:#x}"
            );
        }
        // No kernel gives these: below its base, not a page, and at the end of all addresses.
        for at in [0, 0x2000, FAR + 8, u64::MAX - 0xFFF] {
            assert_eq!(drawn(plan, core, &[at, FAR]), (Ok(FAR - 0x3000), vec![at]));
        }
    });
}

#[test]
fn a_place_is_drawn_eight_times_and_no_more() {
    program().planned(|plan| {
        let core = 0x4000_0000;
        let mut places = vec![core; 7];
        places.push(FAR);
        assert_eq!(drawn(plan, core, &places), (Ok(FAR), vec![core; 7]));
        places.insert(0, core);
        assert_eq!(MAX_PLACE_DRAWS, 8);
        assert_eq!(
            drawn(plan, core, &places),
            (Err(DrawError::NoPlace), vec![core; 8])
        );
        // What the kernel says goes to the caller.
        assert_eq!(drawn(plan, core, &[]), (Err(DrawError::Map(-7)), vec![]));
        assert_eq!(
            plan.draw_image(core, |_| Ok(core), |_, _| Err(-3)),
            Err(DrawError::Unmap(-3))
        );
        assert_eq!(
            plan.draw_stack(FAR, core, || Err(-7), |_| Ok(())),
            Err(DrawError::Map(-7))
        );
        assert_eq!(
            plan.draw_stack(FAR, core, || Ok(core), |_| Err(-3)),
            Err(DrawError::Unmap(-3))
        );
        let mut tries = 0;
        let never = plan.draw_stack(
            FAR,
            core,
            || {
                tries += 1;
                Ok::<_, i64>(FAR)
            },
            |_| Ok(()),
        );
        assert_eq!((never, tries), (Err(DrawError::NoPlace), 8));
    });
}

/// A page on each side of the stack belongs to nothing.
#[test]
fn a_stack_has_a_free_page_on_each_side() {
    program().planned(|plan| {
        let (base, core, elsewhere) = (FAR, 0x4000_0000, 0x5000_0000_0000);
        let (end, size) = (base + plan.span(), 8 * PAGE);
        let draw = |at: u64| {
            let mut places = [at, elsewhere].into_iter();
            let mut dropped = 0;
            let place = plan.draw_stack(
                base,
                core,
                || places.next().ok_or(-7),
                |unmapped| {
                    assert_eq!(unmapped, at);
                    dropped += 1;
                    Ok(())
                },
            );
            (place, dropped)
        };
        for at in [
            end + PAGE,
            base - size - PAGE,
            core + 2 * PAGE,
            core - size - PAGE,
            LOWEST + PAGE,
            USER_END - size - PAGE,
        ] {
            assert_eq!(draw(at), (Ok(at), 0), "{at:#x}");
        }
        for at in [
            end,
            base - size,
            base,
            // Where the program has a gap.
            base + 0x5000,
            core + PAGE,
            core - size,
            core,
            LOWEST,
            USER_END - size,
            0,
            FAR * 2 + 8,
            u64::MAX - 0xFFF,
        ] {
            assert_eq!(draw(at), (Ok(elsewhere), 1), "{at:#x}");
        }
    });
}

// ------------------------------------------------------------------ files that are broken anywhere

/// What the caller may rely on for every plan, whatever file it came from.
fn holds(plan: &Plan<'_>, file: &[u8]) {
    let mut free = 0;
    let mut parts = 0;
    for part in plan.parts() {
        assert!(part.at >= free && part.at.is_multiple_of(PAGE) && part.pages != 0);
        free = part.end();
        parts += 1;
        match part.kind {
            Kind::File { offset } => {
                assert!(offset.is_multiple_of(PAGE) && part.access != Access::ReadWrite);
                assert!(offset + part.bytes() <= (file.len() as u64).next_multiple_of(PAGE));
            }
            Kind::Made { filled } => {
                assert!(filled <= part.pages && part.access != Access::ReadExecute);
                for base in [LOWEST, USER_END - plan.span()] {
                    let mut pages = vec![0; (filled * PAGE) as usize];
                    plan.fill(part, base, USER_END - PAGE, &mut pages).unwrap();
                }
            }
        }
    }
    assert!((1..=6).contains(&parts) && free <= plan.span());
    assert!(plan.entry() < plan.span());
    assert!((1..=32).contains(&plan.stack_pages()) && plan.page_tables() <= 32);
    assert!(plan.unmapping().most <= 48);
}

#[test]
fn a_file_with_one_wrong_bit_is_refused_or_still_has_a_right_plan() {
    let p = program();
    let good = p.file();
    let known = p.known(&good);
    holds(&Plan::new(&good, &known, &CORE, ABI).unwrap(), &good);
    let (mut taken, mut refused) = (0, 0);
    // The header, the table with the first bytes behind it, and the manifest.
    for at in (0..48).chain(112..1288).chain(4096..4320) {
        for bit in 0..8 {
            let mut file = good.clone();
            file[at] ^= 1 << bit;
            match Plan::new(&file, &known, &CORE, ABI) {
                Ok(plan) => {
                    holds(&plan, &file);
                    taken += 1;
                }
                Err(error) => {
                    assert_ne!(error, PlanError::Another, "byte {at}");
                    refused += 1;
                }
            }
        }
    }
    // The boot loader's check of the digest finds each of the first kind. This one doesn't, so there
    // are some.
    assert!(taken != 0 && refused != 0, "{taken} and {refused}");
}

#[test]
fn a_file_that_is_cut_off_is_refused() {
    let p = program();
    let good = p.file();
    let known = p.known(&good);
    for length in (0..2048).chain((2048..good.len()).step_by(61)) {
        let error = Plan::new(&good[..length], &known, &CORE, ABI).unwrap_err();
        assert!(matches!(error, PlanError::Image(_)), "{length}: {error:?}");
    }
    let mut longer = good;
    longer.push(0);
    assert!(matches!(
        Plan::new(&longer, &known, &CORE, ABI).unwrap_err(),
        PlanError::Image(_)
    ));
}

/// The block that the build writes is what the planner reads.
#[test]
fn a_block_from_the_service_plans_the_same_program() {
    let p = program();
    let file = p.file();
    let known = Known::read(&p.known(&file).write()).unwrap();
    let plan = Plan::new(&file, &known, &CORE, ABI).unwrap();
    assert_eq!(plan.slots, p.slots);
}
