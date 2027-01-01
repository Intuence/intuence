//! TASKS item 448 (owner items 440 and 615; CLAUDE.md §13): the no-panic check of the programs
//! that the kernels carry, and of the one on the boot medium, each in its finished image.
//!
//! A look at a library's own object misses the code that is compiled only where it is used: generic
//! code, `Debug` code that the compiler derives, and what a caller's closure does inside the
//! library's function. All of it is in the finished program. A program that panics ends without a
//! word that a person could read, so this check says where it can.
//!
//! - **The images:** the linker's ELF of each program that a kernel carries, the Loader Service among
//!   them, and of the one that the service starts from its file (TASKS item 247), before `vnbf-pack`
//!   converts it. [`ring3::program_images`] and [`ring3::medium_image`] name them, so a new program is
//!   read from its first day. The programs of both kernels' builds are read, and a file with the same
//!   bytes only once. `system.core` is not among them: `vnbf-pack` refuses it unless it is the
//!   generated stubs alone.
//! - **The calls and their places** are found as the parent module finds them in a kernel.
//!
//! # The rules
//!
//! The parent module attributes a place in `core` by the function that holds the call. That is too
//! weak for a program, since the compiler folds most of it into `main`. So here the rule is turned
//! round:
//!
//! 1. A place in the program's own source folder is its own, whichever function holds the call.
//! 2. Any other place is refused: a library's, the runtime's, generated code's, and `core`'s.
//! 3. A call to code that panics for its caller is refused if the place it passes cannot be read.
//!    Functions of `core` and `alloc` that pass their caller's place on are left out, since the
//!    caller is judged.
//! 4. Nothing that belongs to a panic may be left over. Each place that the image holds must be
//!    passed by a call that was found, and each function of `core`'s panic code must be called by
//!    one. Otherwise a call that the reading cannot see would go by without a word.
//!
//! A program's own places are refused too, except in the programs that [`COUNTED`] names. A place
//! that is refused is mended in the code. There is no list of allowed places.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Instant;

use super::{Call, Image, Insn, Location, Shape};
use super::{folders, instructions, is_locationless, is_std_symbol};
use crate::{Result, ring3};

/// The programs whose own places are counted and printed, and not refused: three of the boot proofs'
/// and the SDK's two examples. Every other program may hold no place of its own. One more name
/// needs the Founder session's word (owner items 440 and 615). Taking one off never does, and
/// [`too_long`] refuses a name that is there for nothing.
const COUNTED: &[&str] = &[
    "first-program",
    "pin-program",
    "example-isolation",
    "example-messages",
    "typed-keys",
];

/// A program that was read.
#[derive(Debug)]
struct Program {
    package: &'static str,
    /// What messages call it.
    what: String,
    bytes: Vec<u8>,
    reading: Reading,
}

/// What a program's image says of its calls that can panic.
#[derive(Debug, Default)]
struct Reading {
    /// Each place in the program's own source, and how many calls pass it.
    own: BTreeMap<Location, usize>,
    /// What no program may hold, each with its reason.
    refused: Vec<String>,
}

/// The programs of one build: those that its kernel carries, then the one that goes on the boot medium.
/// Each is its package, its name and its ELF.
fn images(target: Option<&Path>) -> Vec<(&'static str, &'static str, PathBuf)> {
    let mut images = ring3::program_images(target);
    images.push(ring3::medium_image(target));
    images
}

/// Reads every program of both kernels' builds, prints a line for each, and returns what is refused.
/// Both kernels are built by now, and their programs with them.
pub(super) fn failures() -> Result<Vec<String>> {
    let began = Instant::now();
    let mut programs = Vec::new();
    read(&mut programs, "", images(None))?;
    let alpha = crate::alpha::target();
    let of_the_alpha = images(Some(Path::new(&alpha)));
    read(&mut programs, " of the alpha's kernel", of_the_alpha)?;
    let mut out = Vec::new();
    for program in &programs {
        let refused = program
            .reading
            .failures(&program.what, COUNTED.contains(&program.package));
        println!(
            "xtask: no-panic check of {}: {} place(s) of its own can panic, in {} call(s); {} refused",
            program.what,
            program.reading.own.len(),
            program.reading.own.values().sum::<usize>(),
            refused.len()
        );
        out.extend(refused);
    }
    out.extend(too_long(COUNTED, &programs));
    println!(
        "xtask: no-panic check of {} program(s), read in {:.1} s",
        programs.len(),
        began.elapsed().as_secs_f64()
    );
    Ok(out)
}

/// The names that the list of `counted` programs holds for nothing: no kernel carries the program, or
/// the program has no place of its own any longer. So the list gets shorter as programs are mended.
fn too_long(counted: &[&str], programs: &[Program]) -> Vec<String> {
    let mut out = Vec::new();
    for name in counted {
        let mut carried = programs.iter().filter(|p| p.package == *name).peekable();
        if carried.peek().is_none() {
            out.push(format!(
                "{name} is on the list of counted programs, and no kernel carries it"
            ));
        } else if carried.all(|p| p.reading.own.is_empty()) {
            out.push(format!(
                "{name} is on the list of counted programs and has no place of its own to count: take it off the list"
            ));
        }
    }
    out
}

/// Reads each of `images` (its package, its name in the kernel and its ELF) into `programs`, but for
/// one that is there already with the same bytes. `whose` ends its name in messages.
fn read(
    programs: &mut Vec<Program>,
    whose: &str,
    images: Vec<(&'static str, &'static str, PathBuf)>,
) -> Result {
    let packages: Vec<&str> = images.iter().map(|(package, _, _)| *package).collect();
    let folders = folders(&packages)?;
    for ((package, _, path), (_, folder)) in images.into_iter().zip(folders) {
        let what = format!("the program {package}{whose}");
        let image = Image::elf(&what, &path, false)?;
        if programs
            .iter()
            .any(|p| p.package == package && p.bytes == image.bytes)
        {
            continue;
        }
        let insns = instructions(&image.listing()?);
        let calls = image.calls(&insns);
        let reading = Reading::of(&image, &insns, &calls, &folder);
        programs.push(Program {
            package,
            what,
            bytes: image.bytes,
            reading,
        });
    }
    Ok(())
}

impl Reading {
    /// Reads a program's image by the module documentation's rules. `folder` is the program's own
    /// source folder, relative to the workspace, and ends in `/`.
    fn of(image: &Image, insns: &[Insn], calls: &[Call], folder: &str) -> Self {
        let panics = panicking(image, calls);
        let mut out = Self::default();
        let mut passed = BTreeSet::new();
        for call in calls {
            for place in &call.locations {
                passed.insert(place);
                if place.file.starts_with(folder) {
                    *out.own.entry(place.clone()).or_insert(0) += 1;
                } else {
                    out.refused.push(format!(
                        "{} is not in the program's own source ({folder}): the call at {:#x} in {}",
                        shown(place),
                        call.at,
                        call.function
                    ));
                }
            }
            if call.locations.is_empty()
                && let Some(target) = call.target
                && panics.contains(&target)
                && !starts(image, call).is_some_and(|holder| panics.contains(&holder))
            {
                out.refused.push(format!(
                    "the call at {:#x} in {} passes {} no place that can be read",
                    call.at,
                    call.function,
                    image.symbol_at(target).unwrap_or("a panic")
                ));
            }
        }
        for place in &held(image) {
            if !passed.contains(&place) {
                out.refused.push(format!(
                    "{} is in the image, and no call that passes it was found",
                    shown(place)
                ));
            }
        }
        for (at, name) in &image.symbols {
            if is_panic_code(name) && !calls.iter().any(|c| c.target == Some(*at)) {
                out.refused.push(format!(
                    "{name} at {at:#x} is panic code, and no call to it was found"
                ));
            }
        }
        out.refused.extend(image.stray_references(calls, insns));
        out
    }

    /// What `check` refuses in the program `what`. Its own places are among it unless they are only
    /// `counted`.
    fn failures(&self, what: &str, counted: bool) -> Vec<String> {
        let mut out: Vec<String> = self
            .refused
            .iter()
            .map(|why| {
                // The parent module's findings begin with the image's name already.
                if why.starts_with(what) {
                    why.clone()
                } else {
                    format!("{what}: {why}")
                }
            })
            .collect();
        if !counted {
            out.extend(self.own.iter().map(|(place, calls)| {
                format!(
                    "{what}: {} is the program's own and can panic ({calls} call(s)), and the program is not one whose places are only counted",
                    shown(place)
                )
            }));
        }
        out
    }
}

/// A place as messages show it.
fn shown(place: &Location) -> String {
    format!("{}:{}:{}", place.file, place.line, place.column)
}

/// Where the function that holds `call` starts.
fn starts(image: &Image, call: &Call) -> Option<u64> {
    let (index, _) = image.holder(call.at)?;
    image.symbols.get(index).map(|(at, _)| *at)
}

/// Whether a mangled name is a function of `core`'s panic code.
fn is_panic_code(name: &str) -> bool {
    is_std_symbol(name) && name.contains("9panicking")
}

/// The functions of `core` and `alloc` that panic for their caller, by their addresses: `core`'s
/// panic code, each one that a call passes a place to, each that takes none, and each that calls one
/// of them without a place of its own, since it passes its caller's on.
fn panicking(image: &Image, calls: &[Call]) -> BTreeSet<u64> {
    let mut out: BTreeSet<u64> = image
        .symbols
        .iter()
        .filter(|(_, name)| is_panic_code(name) || is_locationless(name))
        .map(|(at, _)| *at)
        .collect();
    out.extend(
        calls
            .iter()
            .filter(|c| !c.locations.is_empty())
            .filter_map(|c| c.target)
            .filter(|at| image.symbol_at(*at).is_some_and(is_std_symbol)),
    );
    loop {
        let more: Vec<u64> = calls
            .iter()
            .filter(|c| c.locations.is_empty() && c.target.is_some_and(|t| out.contains(&t)))
            .filter_map(|c| starts(image, c))
            .filter(|at| !out.contains(at) && image.symbol_at(*at).is_some_and(is_std_symbol))
            .collect();
        if more.is_empty() {
            return out;
        }
        out.extend(more);
    }
}

/// Every place that the image holds: each relocated pointer that begins one.
fn held(image: &Image) -> BTreeSet<Location> {
    match &image.shape {
        Shape::Elf { relocations, .. } => relocations
            .keys()
            .filter_map(|at| image.location(*at))
            .collect(),
        Shape::Pe { .. } => BTreeSet::new(),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    const FOLDER: &str = "tests/kernel/typed-keys/";
    const OWN: (&str, u32, u32) = ("tests/kernel/typed-keys/src/main.rs", 186, 12);
    const LIBRARY: (&str, u32, u32) = ("ui/rendering/src/lib.rs", 40, 9);
    const RANGE: (&str, u32, u32) = ("/rustc/abc/library/core/src/iter/range.rs", 548, 1);

    const MAIN: (u64, &str) = (0x2000, "intuence_rt_program_main");
    const DRAW: (u64, &str) = (0x2800, "_RNvCsA_18intuence_rendering4draw");
    const ADD: (u64, &str) = (
        0x3000,
        "_RNvNtNtCsB_4core9panicking11panic_const24panic_const_add_overflow",
    );
    const FMT: (u64, &str) = (0x3100, "_RNvNtCsB_4core9panicking9panic_fmt");

    /// `core`'s own call, from the overflow's function to the one that all panics end in.
    const ON: &str = "3000: \tcall\t0x3100\n";

    /// A program's image: `places`, one every 24 bytes from 0x1000 with their files' names behind
    /// them, and `functions`.
    fn image(places: &[(&str, u32, u32)], functions: &[(u64, &str)]) -> Image {
        let mut bytes = vec![0u8; 24 * places.len()];
        let mut relocations = HashMap::new();
        for (i, (file, line, column)) in places.iter().enumerate() {
            let at = 24 * i;
            relocations.insert(0x1000 + at as u64, 0x1000 + bytes.len() as u64);
            bytes[at + 8..at + 16].copy_from_slice(&(file.len() as u64).to_le_bytes());
            bytes[at + 16..at + 20].copy_from_slice(&line.to_le_bytes());
            bytes[at + 20..at + 24].copy_from_slice(&column.to_le_bytes());
            bytes.extend_from_slice(file.as_bytes());
        }
        let shape = Shape::Elf {
            sections: vec![(0x1000, 0, bytes.len() as u64)],
            relocations,
            got: (0, 0),
        };
        let functions = functions
            .iter()
            .map(|(at, name)| (*at, name.to_string()))
            .collect();
        Image::new("a program", None, bytes, shape, functions, false).unwrap()
    }

    fn reading(places: &[(&str, u32, u32)], functions: &[(u64, &str)], listing: &str) -> Reading {
        let image = image(places, functions);
        let insns = instructions(listing);
        let calls = image.calls(&insns);
        Reading::of(&image, &insns, &calls, FOLDER)
    }

    /// The one thing that a reading refuses.
    fn the_one(reading: &Reading) -> &str {
        assert_eq!(reading.refused.len(), 1, "{:?}", reading.refused);
        &reading.refused[0]
    }

    #[test]
    fn a_program_s_own_place_is_counted_or_refused_by_the_list() {
        let read = reading(
            &[OWN],
            &[MAIN, ADD, FMT],
            &format!(
                "2000: \tlea\trdi, [rip + 0x0] # 0x1000\n2007: \tcall\t0x3000\n\
                 2100: \tlea\trdi, [rip + 0x0] # 0x1000\n2107: \tcall\t0x3000\n{ON}"
            ),
        );
        assert_eq!(read.refused, [""; 0]);
        assert_eq!(read.own.values().collect::<Vec<_>>(), [&2]);
        assert_eq!(read.failures("a program", true), [""; 0]);
        let strict = read.failures("a program", false);
        assert_eq!(strict.len(), 1);
        assert!(
            strict[0].contains("tests/kernel/typed-keys/src/main.rs:186:12 is the program's own")
        );
    }

    #[test]
    fn any_other_place_is_refused_also_where_main_holds_the_call() {
        for (place, file) in [
            (LIBRARY, "ui/rendering/src/lib.rs:40:9"),
            (RANGE, "/rustc/abc/library/core/src/iter/range.rs:548:1"),
            // Not this program's folder, though its name begins the same.
            (
                ("tests/kernel/typed-keys-two/src/main.rs", 3, 4),
                "tests/kernel/typed-keys-two/src/main.rs:3:4",
            ),
        ] {
            let read = reading(
                &[place],
                &[MAIN, ADD, FMT],
                &format!("2000: \tlea\trdi, [rip + 0x0] # 0x1000\n2007: \tcall\t0x3000\n{ON}"),
            );
            assert!(read.own.is_empty());
            assert!(the_one(&read).starts_with(file), "{:?}", read.refused);
            // Refused in a program whose own places are only counted, too.
            assert_eq!(read.failures("a program", true).len(), 1);
        }
    }

    #[test]
    fn a_closure_s_place_is_the_program_s_own_inside_a_library_s_function() {
        let read = reading(
            &[OWN],
            &[MAIN, DRAW, ADD, FMT],
            &format!("2800: \tlea\trdi, [rip + 0x0] # 0x1000\n2807: \tcall\t0x3000\n{ON}"),
        );
        assert_eq!(read.refused, [""; 0]);
        assert_eq!(read.own.len(), 1);
    }

    #[test]
    fn a_call_whose_place_cannot_be_read_is_refused_and_core_s_own_calls_are_not() {
        let read = reading(
            &[OWN],
            &[MAIN, ADD, FMT],
            &format!(
                "2000: \tlea\trdi, [rip + 0x0] # 0x1000\n2007: \tcall\t0x3000\n\
                 2100: \tmov\trdi, rbx\n2103: \tcall\t0x3000\n{ON}"
            ),
        );
        let refused = the_one(&read);
        assert!(refused.starts_with("the call at 0x2103 in intuence_rt_program_main passes"));
        assert!(refused.contains("panic_const_add_overflow no place"));
    }

    #[test]
    fn a_function_of_core_that_passes_its_caller_s_place_on_leaves_its_caller_judged() {
        const COPY: (u64, &str) = (0x3200, "_RNvNtCsB_4core5slice4copy");
        let read = reading(
            &[OWN],
            &[MAIN, FMT, COPY],
            // `main` calls `copy` with its place, and once without one; `copy` calls the panic.
            "2000: \tlea\trdx, [rip + 0x0] # 0x1000\n2007: \tcall\t0x3200\n\
             2100: \tmov\trdx, rbx\n2103: \tcall\t0x3200\n3200: \tcall\t0x3100\n",
        );
        assert!(the_one(&read).starts_with("the call at 0x2103"));
        assert_eq!(read.own.len(), 1);
    }

    #[test]
    fn a_place_that_no_call_was_found_for_is_refused() {
        // Two places, and a call for the first. More instructions than the window holds lie between
        // the second place's load and its call.
        let gap: String = (0..20)
            .map(|i| format!("{:x}: \tnop\n", 0x2110 + i))
            .collect();
        let listing = format!(
            "2000: \tlea\trdi, [rip + 0x0] # 0x1000\n2007: \tcall\t0x3000\n\
             2100: \tlea\trdi, [rip + 0x0] # 0x1018\n{gap}2130: \tcall\t0x3000\n{ON}"
        );
        let read = reading(&[OWN, LIBRARY], &[MAIN, ADD, FMT], &listing);
        assert_eq!(read.refused.len(), 2, "{:?}", read.refused);
        assert!(read.refused[0].starts_with("the call at 0x2130"));
        assert!(
            read.refused[1]
                .starts_with("ui/rendering/src/lib.rs:40:9 is in the image, and no call")
        );
    }

    #[test]
    fn panic_code_that_no_call_was_found_for_is_refused() {
        // An image whose relocations this reading cannot see shows no place at all.
        let read = reading(&[], &[MAIN, FMT], "2000: \tcall\trax\n");
        assert!(the_one(&read).contains("9panic_fmt at 0x3100 is panic code, and no call"));
        // Nothing of a panic, and nothing refused.
        let read = reading(&[], &[MAIN], "2000: \tret\n");
        assert_eq!(read.refused, [""; 0]);
    }

    #[test]
    fn a_counted_name_with_nothing_to_count_is_refused() {
        let program = |package, places: &[(&str, u32, u32)]| {
            let listing = match places {
                [] => "2000: \tret\n".to_string(),
                _ => format!("2000: \tlea\trdi, [rip + 0x0] # 0x1000\n2007: \tcall\t0x3000\n{ON}"),
            };
            let functions: &[(u64, &str)] = if places.is_empty() {
                &[MAIN]
            } else {
                &[MAIN, ADD, FMT]
            };
            Program {
                package,
                what: format!("the program {package}"),
                bytes: Vec::new(),
                reading: reading(places, functions, &listing),
            }
        };
        let programs = [program("typed-keys", &[OWN]), program("first-frame", &[])];
        assert_eq!(too_long(&["typed-keys"], &programs), [""; 0]);
        let refused = too_long(&["typed-keys", "first-frame", "gone"], &programs);
        assert_eq!(refused.len(), 2, "{refused:?}");
        assert!(refused[0].starts_with("first-frame is on the list"));
        assert!(refused[0].ends_with("take it off the list"));
        assert!(refused[1].ends_with("no kernel carries it"));
    }

    #[test]
    fn every_counted_program_is_one_that_the_kernels_carry() {
        let carried: Vec<&str> = ring3::program_images(None)
            .into_iter()
            .map(|(package, _, _)| package)
            .collect();
        for name in COUNTED {
            assert!(carried.contains(name), "{name}");
        }
    }

    /// The Loader Service and the program that it starts from a file run in ring 3 like the others. In
    /// our own boots that is one program, and in the alpha's the one that a person types into (TASKS
    /// item 444). Neither build has the other's.
    #[test]
    fn the_loader_service_and_the_program_on_the_boot_medium_are_read_too() {
        let alpha = crate::alpha::target();
        let (ours, theirs) = ("file-program", "typing-program");
        for (target, its, not_its) in [
            (None, ours, theirs),
            (Some(Path::new(&alpha)), theirs, ours),
        ] {
            let packages: Vec<&str> = images(target).iter().map(|(name, _, _)| *name).collect();
            for (name, count) in [("intuence-loader-service", 1), (its, 1), (not_its, 0)] {
                let found = packages.iter().filter(|p| **p == name).count();
                assert_eq!(found, count, "{name} in {target:?}");
            }
        }
    }

    /// Prints every place of every program that can panic, for whoever writes a program or a library:
    /// `cargo test -p xtask program_panics_dump -- --ignored --nocapture`. It builds the programs, and
    /// no kernel.
    #[test]
    #[ignore]
    fn program_panics_dump() {
        ring3::programs(None).unwrap();
        let began = Instant::now();
        let mut programs = Vec::new();
        read(&mut programs, "", images(None)).unwrap();
        let took = began.elapsed().as_secs_f64();
        for program in &programs {
            println!(
                "{}: {} place(s) of its own, {}; {} refused",
                program.what,
                program.reading.own.len(),
                if COUNTED.contains(&program.package) {
                    "which are only counted"
                } else {
                    "where it may have none"
                },
                program.reading.refused.len()
            );
            for (place, calls) in &program.reading.own {
                println!("  own\t{}\t{calls} call(s)", shown(place));
            }
            for why in &program.reading.refused {
                println!("  refused\t{why}");
            }
        }
        println!("read in {took:.2} s");
    }
}
