//! `loader`: what the Loader Service is told of its program, the block that says it, the look at the finished
//! kernel, and the service's way of filling pages against the kernel's own, from one linker output (TASKS
//! item 247).

use framekernel::first_file::Mapped;
use framekernel::mapping::Allow;
use framekernel::{core_image, program as kernel};
use intuence_loader_outcome::Outcome;
use intuence_loader_plan::{Abi, Access as PartAccess, EMPTY, Kind, Known, MARK, Plan, SIZE, Slot};
use intuence_syscalls::system_kernel::kernel::server::Pins;

use super::elf_writer::{Load, R, RELATIVE, RW, Sym, TestElf, text};
use super::imports;
use super::sign::signed_program;
use crate::carried::{Access, Carried, Segment, describe_program};
use crate::corelib::{CoreExport, CoreLib};
use crate::exe::{ExeOptions, PackedExe, Stack, pack};
use crate::loader::{
    LoaderError, check_kernel, check_no_service, figures, known, mapped, plan, write_into,
};

const PAGE: usize = 4096;

/// What the packer writes as the ABI that a program was built against.
const ABI: Abi = Abi {
    major: intuence_version::USER_ABI_MAJOR,
    oldest_minor: intuence_version::USER_ABI_MINOR,
    newest_minor: intuence_version::USER_ABI_MINOR,
};

/// A `system.core` with the three exports of [`imports::listing`], by name.
fn core() -> CoreLib {
    let export = |name: &str, offset| CoreExport {
        name: name.to_string(),
        offset,
        since: (0, 0),
    };
    CoreLib {
        span: 0x1000,
        code: vec![0xCC; 64],
        exports: vec![
            export("system_kernel_a", 0x10),
            export("system_kernel_b", 0x20),
            export("system_kernel_c", 0),
        ],
        pins: Vec::new(),
        release: imports::listing().release,
        source_digest: [0; 32],
    }
}

/// The linker output of a program with each kind of part: code, two whole pages of read-only data, one of
/// them the symbol tables', a page that is read-only after relocation and has two import slots, variables,
/// and a page that the relocations fill in part. The variables have two relocations, the second one over
/// the page's last eight bytes.
fn linked() -> Vec<u8> {
    imports::program_with_full_tables(each_kind)
}

/// What the program of [`linked`] has beside the parts of [`imports::program`].
fn each_kind(_: &mut Vec<Sym>, elf: &mut TestElf) {
    elf.loads[0] = Load::new(elf.loads[0].flags, 0x1000, text(0x740));
    let words = (0..PAGE).map(|i| (i % 251) as u8).collect();
    elf.loads[1] = Load::new(R, 0x2000, words);
    elf.loads.push(Load::new(RW, 0x4000, vec![0x5A; PAGE]));
    elf.rela.push((0x4008, RELATIVE, 0x2010));
    elf.rela.push((0x4FF8, RELATIVE, 0x4000));
}

/// Its image, with a stack that the service has room for.
fn packed(elf: &[u8]) -> PackedExe {
    let listing = imports::listing();
    let options = ExeOptions {
        stack: Stack {
            reserve: 0x2_0000,
            commit: 0x4000,
        },
        core: Some(&listing),
        ..super::exe::options()
    };
    pack(elf, &options).expect("it packs")
}

/// Its image, signed, and what the service is told of it.
fn built() -> (Vec<u8>, Known) {
    let image = packed(&linked());
    let known = known(&image.bytes, &image.imports, &core()).expect("they belong together");
    (signed_program(&image.bytes), known)
}

// ------------------------------------------------------------------------ what it is told

#[test]
fn the_service_is_told_of_the_program_that_was_packed() {
    let image = packed(&linked());
    let told = known(&image.bytes, &image.imports, &core()).unwrap();
    // `b` is named first, by a slot at 0x3010, and starts at 0x20.
    let slots = [(0x3010, 0x20), (0x3018, 0x10)].map(|(at, export)| Slot { at, export });
    assert_eq!(told.slots(), slots);
    let digest = image.bytes[48..112].try_into().unwrap();
    assert_eq!(Some(told), Known::new(digest, core().release, &slots));
    // Signing changes nothing of it.
    let signed = signed_program(&image.bytes);
    assert_eq!(known(&signed, &image.imports, &core()), Ok(told));
    assert_eq!(
        told.file_length(signed.first_chunk().unwrap()),
        Ok(signed.len() as u64)
    );
    // The service takes the program.
    let plan = plan(&signed, &told, &core(), ABI).unwrap();
    assert_eq!(plan.parts().count(), 6);
    let words = figures(&plan);
    assert!(
        words.starts_with("6 parts of at most 6, 32 pages of stack of at most 32, "),
        "{words}"
    );
    let (tables, units) = (plan.page_tables(), plan.unmapping().most);
    assert!(
        words.contains(&format!("up to {tables} page tables of at most 32, ")),
        "{words}"
    );
    assert!(
        words.ends_with(&format!("up to {units} units for unmapping of at most 48")),
        "{words}"
    );
}

/// The system's random numbers, as a real key will sign with them. Windows has no such file.
#[cfg(unix)]
struct System;

#[cfg(unix)]
impl crate::Random for System {
    fn fill(&mut self, out: &mut [u8]) -> Result<(), crate::RandomError> {
        std::fs::File::open("/dev/urandom")
            .and_then(|mut file| std::io::Read::read_exact(&mut file, out))
            .map_err(|e| crate::RandomError(e.to_string()))
    }
}

/// The program's signature doesn't reach the kernel (TASKS item 275). Two signatures with the system's random
/// numbers and one with the fixed bytes give three files. From each, the service is told the same, its block
/// has the same bytes, and the service's plan has the same words.
///
/// This is also the one host test that signs as a real key will, with the system's random numbers.
#[cfg(unix)]
#[test]
fn the_kernels_bytes_do_not_depend_on_the_programs_signature() {
    use super::sign::{OPTIONS, PROGRAM_TEST_KEY};
    use crate::sign::{HostKey, sign_program};

    let image = packed(&linked());
    let random = HostKey::from_test_seed(PROGRAM_TEST_KEY, Box::new(System));
    let fixed = HostKey::from_test_seed_with_fixed_bytes(PROGRAM_TEST_KEY);
    let files = [&random, &random, &fixed]
        .map(|key| sign_program(&image.bytes, key, "intuence-first", &OPTIONS).unwrap());
    assert!(files[0] != files[1] && files[0] != files[2] && files[1] != files[2]);

    let of = |file: &[u8], imports| {
        let told = known(file, imports, &core()).unwrap();
        let mut carried = service(0x123, &EMPTY);
        write_into(&mut carried, &told).unwrap();
        let plan = plan(file, &told, &core(), ABI).unwrap();
        (carried, figures(&plan), mapped(&plan))
    };
    let first = of(&files[0], &image.imports);
    assert_eq!(first, of(&files[1], &image.imports));
    assert_eq!(first, of(&files[2], &image.imports));

    // The control: a program with other variables gives the service another block, by the same key.
    let another = packed(&imports::program_with_full_tables(|symbols, elf| {
        each_kind(symbols, elf);
        elf.loads.pop();
        elf.loads.push(Load::new(RW, 0x4000, vec![0x5B; PAGE]));
    }));
    let file = sign_program(&another.bytes, &fixed, "intuence-first", &OPTIONS).unwrap();
    assert_ne!(first.0, of(&file, &another.imports).0);
}

/// `cargo xtask` compares the kernel's line on the mappings with the words that the build has from its plan.
/// Both say the same of the same mappings, the stack among them.
#[test]
fn the_build_and_the_kernel_have_the_same_words_for_the_mappings() {
    let (file, told) = built();
    let plan = plan(&file, &told, &core(), ABI).unwrap();
    let mut theirs = Mapped::default();
    for part in plan.parts() {
        let allow = match part.access {
            PartAccess::Read => Allow::Read,
            PartAccess::ReadExecute => Allow::ReadExecute,
            PartAccess::ReadWrite => Allow::ReadWrite,
        };
        theirs.add(allow, part.pages);
    }
    // Without the stack they differ.
    assert_ne!(mapped(&plan), theirs.to_string());
    theirs.add(Allow::ReadWrite, plan.stack_pages());
    assert_eq!(mapped(&plan), theirs.to_string());
}

#[test]
fn what_does_not_belong_together_is_refused() {
    let image = packed(&linked());
    let ask = |imports: &crate::exe::Imports, core: &CoreLib| known(&image.bytes, imports, core);

    let other = packed(&imports::program(|_, _| {}));
    assert_ne!(other.imports.build_id, image.imports.build_id);
    assert_eq!(ask(&other.imports, &core()), Err(LoaderError::AnotherImage));

    let mut later = core();
    later.release[31] ^= 1;
    assert_eq!(ask(&image.imports, &later), Err(LoaderError::Core));
    let mut unbound = image.imports.clone();
    unbound.core = None;
    assert_eq!(ask(&unbound, &core()), Err(LoaderError::Core));
    // Without imports it doesn't matter which one the service has.
    unbound.slots.clear();
    assert_eq!(ask(&unbound, &later).unwrap().slots(), []);

    let b = "system_kernel_b".to_string();
    let mut renamed = core();
    renamed.exports.swap(0, 1);
    assert_eq!(
        ask(&image.imports, &renamed),
        Err(LoaderError::Export(b.clone()))
    );
    let mut short = core();
    short.exports.truncate(1);
    assert_eq!(ask(&image.imports, &short), Err(LoaderError::Export(b)));

    let mut many = image.imports.clone();
    let slot = many.slots[0].clone();
    many.slots.resize(33, slot);
    assert_eq!(ask(&many, &core()), Err(LoaderError::Slots(33)));

    let mut broken = image.bytes.clone();
    broken[0] ^= 1;
    assert!(matches!(
        known(&broken, &image.imports, &core()),
        Err(LoaderError::Image(_))
    ));
}

/// The build finds a program that the service would refuse, with the figure.
#[test]
fn a_program_that_the_service_would_refuse_is_no_program_for_it() {
    let listing = imports::listing();
    let options = ExeOptions {
        core: Some(&listing),
        ..super::exe::options()
    };
    // 1 MiB of stack, as every program had that the kernel carries.
    let image = pack(&linked(), &options).unwrap();
    let told = known(&image.bytes, &image.imports, &core()).unwrap();
    let signed = signed_program(&image.bytes);
    let error = plan(&signed, &told, &core(), ABI).unwrap_err();
    let LoaderError::Plan(why) = &error else {
        panic!("{error:?}");
    };
    assert!(matches!(why.outcome(), Outcome::Refused(_)));
    let words = error.to_string();
    assert!(words.contains("Stack") && words.contains("256"), "{words}");

    // Two read-only pages that are full in part, which no linker leaves: one more than the service copies.
    let two = packed(&imports::program(each_kind));
    let told = known(&two.bytes, &two.imports, &core()).unwrap();
    assert_eq!(
        plan(&signed_program(&two.bytes), &told, &core(), ABI).unwrap_err(),
        LoaderError::Plan(intuence_loader_plan::PlanError::TooMany(
            intuence_loader_plan::Limit::Copied,
            2
        ))
    );

    // One that isn't signed yet, and the file of another program.
    let (file, told) = built();
    assert!(plan(&packed(&linked()).bytes, &told, &core(), ABI).is_err());
    assert_eq!(
        plan(&signed, &told, &core(), ABI).unwrap_err(),
        LoaderError::Plan(intuence_loader_plan::PlanError::Another)
    );
    assert!(plan(&file, &told, &core(), ABI).is_ok());
}

// ------------------------------------------------------------------------ the block

/// A service of three segments, with `block` in the read-only one, `at` bytes from its start.
fn service(at: usize, block: &[u8]) -> Carried {
    let segment = |rva, access, bytes| Segment {
        rva,
        size: 0x1000,
        access,
        bytes,
    };
    let mut data = vec![0x77; 0x900];
    data[at..at + block.len()].copy_from_slice(block);
    Carried {
        entry: 0x1000,
        span: 0x4000,
        segments: vec![
            segment(0x1000, Access::ReadExecute, vec![0xCC; 0x100]),
            segment(0x2000, Access::Read, data),
            segment(0x3000, Access::ReadWrite, vec![0; 0x100]),
        ],
        relocations: Vec::new(),
        imports: Vec::new(),
        core: None,
        source_digest: [0; 32],
    }
}

#[test]
fn the_block_is_written_where_the_service_reads_it() {
    let (_, told) = built();
    for at in [0, 0x123, 0x900 - SIZE] {
        let mut linked = service(at, &EMPTY);
        write_into(&mut linked, &told).unwrap();
        // What the service will read, and nothing else has changed.
        assert_eq!(linked, service(at, &told.write()));
        let block = linked.segments[1].bytes[at..].first_chunk().unwrap();
        assert_eq!(Known::read(block), Ok(told));
        // It is written once.
        assert_eq!(write_into(&mut linked, &told), Err(LoaderError::Written));
    }
}

#[test]
fn a_service_without_exactly_one_empty_block_is_refused() {
    let (_, told) = built();
    let refused = |mut service: Carried| {
        let before = service.clone();
        let error = write_into(&mut service, &told).unwrap_err();
        assert_eq!(service, before, "nothing was written");
        error
    };
    let good = service(0, &EMPTY);

    assert_eq!(refused(service(0, &[])), LoaderError::Blocks(0));
    // A second one, in the same segment and in another.
    let mut two = good.clone();
    two.segments[1].bytes.extend(EMPTY);
    assert_eq!(refused(two), LoaderError::Blocks(2));
    let mut two = good.clone();
    two.segments[2].bytes.extend(MARK);
    assert_eq!(refused(two), LoaderError::Blocks(2));

    for access in [
        Access::ReadExecute,
        Access::ReadWrite,
        Access::ReadAfterRelocation,
    ] {
        let mut elsewhere = good.clone();
        elsewhere.segments[1].access = access;
        assert_eq!(refused(elsewhere), LoaderError::Place(access));
    }

    // Something behind the mark, at the first byte and at the last one.
    for at in [MARK.len(), SIZE - 1] {
        let mut used = EMPTY;
        used[at] = 1;
        assert_eq!(refused(service(0, &used)), LoaderError::Written);
    }
    // The segment ends inside the block.
    let mut short = good;
    short.segments[1].bytes.truncate(SIZE - 1);
    assert_eq!(refused(short), LoaderError::Written);
}

#[test]
fn a_finished_kernel_has_the_block_once() {
    let (_, told) = built();
    let block = told.write();
    let kernel = |parts: &[&[u8]]| {
        let mut bytes = vec![0x11; 0x1234];
        for part in parts {
            bytes.extend(*part);
            bytes.extend([0x22; 0x77]);
        }
        check_kernel(&bytes, &told)
    };
    assert_eq!(kernel(&[&block]), Ok(()));

    assert_eq!(kernel(&[]), Err(LoaderError::KernelBlocks(0)));
    assert_eq!(kernel(&[&block, &block]), Err(LoaderError::KernelBlocks(2)));
    assert_eq!(kernel(&[&block, &MARK]), Err(LoaderError::KernelBlocks(2)));
    assert_eq!(kernel(&[&EMPTY]), Err(LoaderError::KernelEmpty));
    // Each byte counts, behind the mark.
    for at in MARK.len()..SIZE {
        let mut other = block;
        other[at] ^= 0x80;
        assert_eq!(kernel(&[&other]), Err(LoaderError::KernelBlock), "{at}");
    }
    // The digest once more, somewhere else.
    let digest = &block[MARK.len()..MARK.len() + 64];
    assert_eq!(kernel(&[&block, digest]), Err(LoaderError::KernelDigest(2)));
    assert_eq!(kernel(&[digest, &block]), Err(LoaderError::KernelDigest(2)));
    // The image ends inside the block.
    assert_eq!(
        check_kernel(&block[..SIZE - 1], &told),
        Err(LoaderError::KernelBlock)
    );
}

/// A kernel that is to carry no service has no block at all, whatever it says and wherever it is.
#[test]
fn a_kernel_without_a_service_has_no_block() {
    let (_, told) = built();
    let block = told.write();
    let ask = |parts: &[&[u8]]| check_no_service(&parts.concat());
    let other = [0x11; 0x1234];
    assert_eq!(ask(&[]), Ok(()));
    assert_eq!(ask(&[&other]), Ok(()));
    // The digest alone is no service.
    let digest = &block[MARK.len()..MARK.len() + 64];
    assert_eq!(ask(&[&other, digest]), Ok(()));
    let found = |count| Err(LoaderError::KernelService(count));
    for one in [&block[..], &EMPTY, &MARK] {
        assert_eq!(ask(&[one]), found(1));
        assert_eq!(ask(&[&other, one]), found(1));
        assert_eq!(ask(&[one, &other, one]), found(2));
    }
}

// ------------------------------------------------------------------------ the pages

/// The kernel's form of a description that this tool made.
fn for_the_kernel(carried: &Carried) -> kernel::Carried {
    let segments: Vec<kernel::Segment> = carried
        .segments
        .iter()
        .map(|s| kernel::Segment {
            rva: s.rva,
            size: s.size,
            access: match s.access {
                Access::Read => kernel::SegmentAccess::Read,
                Access::ReadExecute => kernel::SegmentAccess::ReadExecute,
                Access::ReadWrite => kernel::SegmentAccess::ReadWrite,
                Access::ReadAfterRelocation => kernel::SegmentAccess::ReadAfterRelocation,
            },
            bytes: s.bytes.clone().leak(),
        })
        .collect();
    let imports: Vec<kernel::Import> = carried
        .imports
        .iter()
        .map(|i| kernel::Import {
            slot: i.slot,
            export: i.export,
            symbol: i.symbol.clone().leak(),
        })
        .collect();
    kernel::Carried {
        name: "test",
        entry: carried.entry,
        span: carried.span,
        segments: segments.leak(),
        relocations: carried.relocations.clone().leak(),
        imports: imports.leak(),
        core: carried.core,
    }
}

/// The kernel's form of [`core`]. The launch path reads its exports and its release alone.
fn core_for_the_kernel() -> core_image::CoreImage {
    let core = core();
    let exports: Vec<core_image::CoreExport> = core
        .exports
        .iter()
        .map(|e| core_image::CoreExport {
            name: e.name.clone().leak(),
            offset: e.offset,
            since: e.since,
        })
        .collect();
    core_image::CoreImage {
        span: core.span,
        code: core.code.leak(),
        exports: exports.leak(),
        pins: Pins {
            thread_exit: 0,
            debug_report: 0,
            debug_write: 0,
            handle_close: 0,
            handle_duplicate: 0,
            channel_create: 0,
            channel_write: 0,
            channel_read: 0,
            wait_one: 0,
            event_create: 0,
            object_signal: 0,
            memory_object_create: 0,
            memory_map: 0,
            memory_unmap: 0,
            memory_protect: 0,
            port_create: 0,
            object_wait_async: 0,
            port_wait: 0,
            port_cancel: 0,
            clock_read: 0,
            display_info: 0,
            keyboard_read: 0,
            process_create: 0,
            process_start: 0,
        },
        release: core.release,
    }
}

/// Every page that `plan` maps, by its offset from the base: what the program may do with it, and what it
/// finds there. The pages of the file are taken from `file`, where the plan says that they are.
fn pages(plan: &Plan<'_>, file: &[u8], base: u64, core: u64) -> Vec<(u64, PartAccess, Vec<u8>)> {
    let mut all = Vec::new();
    for part in plan.parts() {
        let bytes = part.pages as usize * PAGE;
        let contents = match part.kind {
            Kind::File { offset } => file[offset as usize..][..bytes].to_vec(),
            Kind::Made { filled } => {
                // New memory is zero, and whoever fills it sees the filled pages alone.
                let mut memory = vec![0; bytes];
                let out = &mut memory[..filled as usize * PAGE];
                plan.fill(part, base, core, out).expect("it fills");
                memory
            }
        };
        for (page, contents) in (0..).zip(contents.chunks(PAGE)) {
            all.push((part.at + page * PAGE as u64, part.access, contents.to_vec()));
        }
    }
    all
}

/// The kernel fills the pages of the programs that it carries, and the service those of a program from a
/// file. From one linker output they make the same program: the same pages, for the same use, with the same
/// bytes, wherever it and `system.core` are.
#[test]
fn the_service_fills_a_programs_pages_as_the_kernel_does() {
    let elf = linked();
    let listing = imports::listing();
    let carried = for_the_kernel(&describe_program(&elf, Some(&listing)).unwrap());
    let image = core_for_the_kernel();
    assert_eq!(kernel::check(&carried, &image), Ok(()));

    let (file, told) = built();
    let plan = plan(&file, &told, &core(), ABI).unwrap();
    assert_eq!((plan.entry(), plan.span()), (carried.entry, carried.span));

    for (base, core) in [
        (0x1000_0000, 0x7FFF_0000_0000),
        (0x0123_4567_8000, 0x1000_0000),
        (0x7FFF_7FFE_0000, 0x0456_7000_0000),
    ] {
        let ours = pages(&plan, &file, base, core);
        let mut theirs = Vec::new();
        for (index, segment) in carried.segments.iter().enumerate() {
            let access = match segment.access {
                kernel::SegmentAccess::Read | kernel::SegmentAccess::ReadAfterRelocation => {
                    PartAccess::Read
                }
                kernel::SegmentAccess::ReadExecute => PartAccess::ReadExecute,
                kernel::SegmentAccess::ReadWrite => PartAccess::ReadWrite,
            };
            for page in 0..segment.size / PAGE as u64 {
                let mut out = vec![0xEE; PAGE];
                let at = kernel::CoreAt {
                    base: core,
                    image: &image,
                };
                kernel::fill_page(&carried, index, page, base, at, &mut out).expect("it fills");
                theirs.push((segment.rva + page * PAGE as u64, access, out));
            }
        }
        assert_eq!(ours.len(), theirs.len(), "pages at {base:#x}");
        for (ours, theirs) in ours.iter().zip(&theirs) {
            assert_eq!(ours.0, theirs.0);
            assert_eq!(ours.1, theirs.1, "the page at {:#x}", ours.0);
            assert!(ours.2 == theirs.2, "the bytes of the page at {:#x}", ours.0);
        }
        // The base and the exports are in there, so equal pages say something.
        let word = |at: u64| {
            let page = ours.iter().find(|page| page.0 == at / 4096 * 4096).unwrap();
            u64::from_le_bytes(page.2[at as usize % PAGE..][..8].try_into().unwrap())
        };
        assert_eq!(word(0x4FF8), base + 0x4000);
        assert_eq!(word(0x3000), base + 0x2008);
        assert_eq!(word(0x3010), core + 0x20);
    }
}
