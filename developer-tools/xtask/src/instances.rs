//! TASKS item 337 (owner item 440; SF-31; CLAUDE.md §13 and §14): the no-panic check of the
//! libraries' code as it is compiled inside the kernel and the loader.
//!
//! `no_panic_check` builds each library of `FREESTANDING_LIBS` alone, as one object. A library's
//! generic code, and its code that another crate inlines, is compiled only where it is used, so
//! that check does not see it. This one reads the images themselves, and is called at the end of
//! `no_panic_check`.
//!
//! - **The images:** the kernel as `build_kernel` builds it, the alpha's kernel
//!   (`alpha::build_unsigned`), and the loader in each of the three ways the reproducible gate
//!   builds it: with no feature, with `test-trust-store` and with `developer-mode`.
//! - **Their symbols:**
//!   - The kernel's ELF keeps its symbol table (only its debug information is stripped), and is
//!     read as built.
//!   - The loader's PE has none, so the check builds it once more for itself alone, into its own
//!     target directory, with one more link argument: lld-link's `/MAP:` (the flag
//!     `stack_depth`'s measurement build uses, without that build's `cfg`). The map gives every
//!     function's address and mangled name, and leaves the image as it was: the check requires
//!     the mapped image to be the shipped one, byte for byte, on every run, so the map always
//!     describes what ships. Each run's map has a path of its own, so each run links again and
//!     reads only the map its own link wrote. The shipped builds, `.cargo/config.toml` and item
//!     31's gate are untouched.
//! - **What is read:** only the linker's kernel ELF, the loader's PE and its map, never a VNBF
//!   image (the coordinating session's condition 1).
//!
//! # A call and its panic location
//!
//! A call that can panic for its caller passes the caller's `&Location`: file, line and column,
//! in the image's read-only data. For each `call`, and each `jmp` that leaves its function, the
//! check takes the `lea`s of the call's block that load a valid `Location`, and attributes the
//! call by it, not by the function it sits in:
//!
//! - **In a library's own source:** the library's call. It fails the check unless [`ALLOWED`]
//!   lists its place.
//! - **In `core` or `alloc`** (the remapped `/rustc/<commit>/library/` path): the call is the
//!   crate's whose function holds it, the first crate in the function's mangled path. So
//!   `Enumerate`'s count in a library function is the library's. Library code that reaches
//!   `core`'s panic code through an inline into a kernel function counts as the kernel's: the
//!   limit the Founder session accepted (D2). A reader of DWARF would be a new item.
//! - **No location:** `alloc`'s `handle_error` and `handle_alloc_error`, and the sort's
//!   `panic_on_ord_violation`, which take none, are the crate's whose function calls them, and so
//!   is a call to an entry that other calls pass a location to, made without one.
//!
//! # It fails closed
//!
//! It fails on an image with no symbols, on a mapped loader that is not the shipped one, on an
//! instruction that names a panic entry, or its GOT slot, and is not a call, on a data word or
//! relocation that names one outside the GOT, and on a listed place that holds another number
//! of calls than [`ALLOWED`] says, in each kernel (none in a loader).
//!
//! Nothing here demangles: the pinned toolchain's `llvm-tools` has no demangler for loose
//! strings, and `xtask` has none. Messages name a function by its mangled name.
//!
//! # The programs that the kernels carry
//!
//! [`program_panics`] reads each program's ELF in the same way, by stricter rules of its own (TASKS
//! item 448).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::json::Json;
use crate::{FREESTANDING_LIBS, KERNEL_PACKAGE, KERNEL_TARGET, Loader, Result, UEFI_TARGET};

#[path = "kernel_stops.rs"]
mod kernel_stops;
#[path = "program_panics.rs"]
mod program_panics;

/// A place whose calls the check allows, each with its reason, and how many calls it must hold
/// in each kernel (in a loader, none).
#[derive(Debug)]
struct Allowed {
    file: &'static str,
    line: u32,
    calls: usize,
    why: &'static str,
}

/// The one list of places allowed (TASKS item 337): `shootdown.rs` stays as it is, by TASKS item
/// 224's provenance rule, and its two checks stay checks.
const ALLOWED: &[Allowed] = &[
    Allowed {
        file: "framekernel/frame/sync/src/shootdown.rs",
        line: 766,
        calls: 1,
        why: SHOOTDOWN,
    },
    Allowed {
        file: "framekernel/frame/sync/src/shootdown.rs",
        line: 786,
        calls: 1,
        why: SHOOTDOWN,
    },
];

/// Why [`ALLOWED`]'s two places are: the u64 generation and the count of processors.
const SHOOTDOWN: &str = "TASKS 224's rule; SF-31 fail-closed; role 16's ruling of 2026-12-12";

/// The entries that take no location, by their identifiers as a mangled name holds them, each
/// with its length first, in `core` or `alloc`.
const LOCATIONLESS: &[&str] = &[
    "12handle_error",
    "18handle_alloc_error",
    "22panic_on_ord_violation",
];

/// How far back from a call its block is looked at for a `lea` of a location.
const WINDOW: usize = 16;

/// `cargo xtask check`'s part, at the end of `no_panic_check`.
pub(crate) fn check() -> Result {
    let libraries = libraries()?;
    let mut images = vec![
        Image::elf("the kernel", &crate::build_kernel()?, true)?,
        Image::elf("the alpha's kernel", &alpha_kernel()?, true)?,
    ];
    for (name, feature) in [
        ("no feature", None),
        ("test-trust-store", Some(Loader::Verifying.feature())),
        ("developer-mode", Some(Loader::Developer.feature())),
    ] {
        images.push(loader(name, feature)?);
    }
    // TASKS item 413: what the list's own tables get wrong, a row that nobody has read among it.
    let mut failures = kernel_stops::table_failures(&kernel_stops::Data::builtin());
    for image in &images {
        let insns = instructions(&image.listing()?);
        let calls = image.calls(&insns);
        let found = judge(image, &calls, &libraries);
        let at_places = places(&found);
        for allowed in ALLOWED {
            let held = at_places
                .get(&(allowed.file.to_string(), allowed.line))
                .copied()
                .unwrap_or(0);
            let want = if image.kernel { allowed.calls } else { 0 };
            if held != want {
                failures.push(format!(
                    "{}: {}:{} holds {held} call(s), and the list allows {want} ({})",
                    image.what, allowed.file, allowed.line, allowed.why
                ));
            }
        }
        if image.kernel {
            // TASKS items 350 and 367: the closed list of the kernel's stops and the walk.
            let which = if image.what == "the kernel" {
                kernel_stops::Which::Release
            } else {
                kernel_stops::Which::Alpha
            };
            let data = kernel_stops::Data::builtin();
            failures.extend(kernel_stops::judge(image, &insns, &calls, which, &data));
        }
        let refused: Vec<&Finding> = found.iter().filter(|f| !f.allowed()).collect();
        failures.extend(refused.iter().map(|f| format!("{}: {f}", image.what)));
        failures.extend(image.stray_references(&calls, &insns));
        println!(
            "xtask: no-panic check of the libraries' code in {}: {} calls pass a location, {} are the libraries' ({} at listed places), {} refused",
            image.what,
            calls.iter().filter(|c| !c.locations.is_empty()).count(),
            found.len(),
            found.len() - refused.len(),
            refused.len()
        );
    }
    // TASKS item 448: the programs that both kernels carry, which were built with them above. One that
    // cannot be read is a failure beside the others, so that it hides none of them.
    let programs = program_panics::failures().unwrap_or_else(|why| vec![why]);
    let mut refused = Vec::new();
    if !failures.is_empty() {
        refused.push(format!(
            "no-panic check of the libraries' code in the kernel and the loader (TASKS item 337):\n  {}",
            failures.join("\n  ")
        ));
    }
    if !programs.is_empty() {
        refused.push(format!(
            "no-panic check of the programs that the kernels carry (TASKS item 448):\n  {}",
            programs.join("\n  ")
        ));
    }
    if refused.is_empty() {
        Ok(())
    } else {
        Err(refused.join("\n"))
    }
}

/// `cargo xtask kernel-stops` (TASKS item 413): the comparison of both kernels with the list of their
/// stops, by itself, in place of the whole of `check`.
///
/// - `--tables <folder>` takes the three tables from that folder, by their names in the tree.
/// - `--propose <folder>` writes there, into a folder that must not exist yet, the tables as the kernels need
///   them, a report with each old row beside its new one, and what each kernel says by itself. It
///   changes nothing in the tree, and marks every row that must be read ([`kernel_stops::MARK`]).
pub(crate) fn kernel_stops_command(args: &[&str]) -> Result {
    const USAGE: &str =
        "usage: cargo xtask kernel-stops [--tables <folder>] [--propose <new folder>]";
    let (mut tables, mut propose) = (None, None);
    let mut rest = args.iter();
    while let Some(option) = rest.next() {
        let place = match *option {
            "--tables" => &mut tables,
            "--propose" => &mut propose,
            _ => return Err(format!("{USAGE}\nno option `{option}`")),
        };
        let folder = rest.next().ok_or(USAGE)?;
        if place.replace(PathBuf::from(folder)).is_some() {
            return Err(format!("{USAGE}\n`{option}` twice"));
        }
    }
    let names = kernel_stops::table_names();
    let given = match &tables {
        Some(folder) => {
            let mut texts = Vec::new();
            for name in names {
                let path = folder.join(name);
                texts.push(
                    std::fs::read_to_string(&path)
                        .map_err(|e| format!("{}: {e}", path.display()))?,
                );
            }
            Some(texts)
        }
        None => None,
    };
    let data = match given.as_deref() {
        Some([stops, sites, digests]) => kernel_stops::Data {
            stops,
            sites,
            digests,
        },
        _ => kernel_stops::Data::builtin(),
    };
    // Before anything is built, so that a folder that is there already costs no build.
    if let Some(folder) = &propose {
        std::fs::create_dir(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    }
    let kernels = [
        kernel(
            "the kernel",
            &crate::build_kernel()?,
            kernel_stops::Which::Release,
        )?,
        kernel(
            "the alpha's kernel",
            &alpha_kernel()?,
            kernel_stops::Which::Alpha,
        )?,
    ];
    let Some(folder) = propose else {
        let mut failures = kernel_stops::table_failures(&data);
        for k in &kernels {
            failures.extend(kernel_stops::judge(
                &k.image, &k.insns, &k.calls, k.which, &data,
            ));
        }
        if failures.is_empty() {
            println!("xtask: kernel-stops: both kernels hold the list");
            return Ok(());
        }
        return Err(format!(
            "the kernels and the list of their stops differ:\n  {}",
            failures.join("\n  ")
        ));
    };
    let proposal = kernel_stops::propose::propose(&kernels, &data)?;
    let write = |name: &str, text: &str| {
        let path = folder.join(name);
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))
    };
    let [stops_name, sites_name, digests_name] = names;
    write(stops_name, &proposal.stops)?;
    write(sites_name, &proposal.sites)?;
    write(digests_name, &proposal.digests)?;
    write("report.txt", &proposal.report)?;
    for (k, facts) in kernels.iter().zip(&proposal.facts) {
        write(&format!("facts-{}.tsv", k.which.name()), facts)?;
    }
    if proposal.first != 0 {
        println!(
            "xtask: kernel-stops: {} indirect call(s) must be read before the stops can be proposed; {} says which",
            proposal.first,
            folder.join("report.txt").display()
        );
        return Ok(());
    }
    let whole = kernel_stops::Data {
        stops: &proposal.stops,
        sites: &proposal.sites,
        digests: &proposal.digests,
    };
    let refused = kernel_stops::propose::refused(&kernels, &whole);
    if !refused.is_empty() {
        return Err(format!(
            "the proposal in {} does not hold beyond its marks. Where its report.txt gives no reason for a line below, that is a fault of this tool:\n  {}",
            folder.display(),
            refused.join("\n  ")
        ));
    }
    println!(
        "xtask: kernel-stops: {} in {}",
        if proposal.changes {
            "the proposal is written; every row that differs is marked, and report.txt has them,"
        } else {
            "nothing changes; the same tables are"
        },
        folder.display()
    );
    Ok(())
}

/// A kernel's ELF, listed and with its calls found.
fn kernel(
    what: &str,
    elf: &Path,
    which: kernel_stops::Which,
) -> Result<kernel_stops::propose::Kernel> {
    let image = Image::elf(what, elf, true)?;
    let insns = instructions(&image.listing()?);
    let calls = image.calls(&insns);
    Ok(kernel_stops::propose::Kernel {
        image,
        insns,
        calls,
        which,
    })
}

/// The alpha's kernel ELF, built as the package builds it.
fn alpha_kernel() -> Result<PathBuf> {
    crate::alpha::build_unsigned()?;
    let elf = crate::alpha::target()
        .join(KERNEL_TARGET)
        .join("release")
        .join(KERNEL_PACKAGE);
    if elf.is_file() {
        Ok(elf)
    } else {
        Err(format!("{} was not built", elf.display()))
    }
}

/// The loader as the reproducible gate builds it with `feature`, read through its link map, after
/// the mapped image is found to be the shipped one.
fn loader(name: &str, feature: Option<&str>) -> Result<Image> {
    let shipped = crate::read_file(&crate::build_loader_in(feature, None)?)?;
    let directory = crate::target_dir()
        .join("xtask")
        .join("no-panic")
        .join(format!("loader-{}", feature.unwrap_or("release")));
    std::fs::create_dir_all(&directory).map_err(|e| format!("{}: {e}", directory.display()))?;
    // A map of its own for each run: its path is in the flags, so they differ from the last
    // run's, Cargo builds the loader again (a few seconds) and the linker writes this map. Neither
    // removing the image nor keeping an earlier map would do: Cargo puts back an image it still
    // holds without linking it again, and a map an earlier link left could describe another image.
    for entry in
        std::fs::read_dir(&directory).map_err(|e| format!("{}: {e}", directory.display()))?
    {
        let stale = entry
            .map_err(|e| format!("{}: {e}", directory.display()))?
            .path();
        if stale.extension().is_some_and(|x| x == "map") {
            std::fs::remove_file(&stale).map_err(|e| format!("{}: {e}", stale.display()))?;
        }
    }
    let run = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let map = directory.join(format!("intuence-boot-{run}.map"));
    let mut config = crate::toolchain::image_config()?;
    config.extend(map_entries(&map));
    let mapped_path = crate::build_loader_with(feature, Some(&directory), &config)?;
    let mapped = crate::read_file(&mapped_path)?;
    if mapped != shipped {
        return Err(format!(
            "the loader with {name}, built with a link map ({}), is not the shipped one: its map would not describe what ships",
            mapped_path.display()
        ));
    }
    let text = std::fs::read_to_string(&map).map_err(|e| format!("{}: {e}", map.display()))?;
    Image::pe(&format!("the loader with {name}"), mapped, &text)
}

/// The one `--config` entry that adds the link map, joined by Cargo to the image's own flags.
fn map_entries(map: &Path) -> [String; 2] {
    let path = map
        .display()
        .to_string()
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    [
        "--config".to_string(),
        format!("target.{UEFI_TARGET}.rustflags=[\"-C\",\"link-arg=/MAP:{path}\"]"),
    ]
}

/// Each no-panic library's crate name and directory, relative to the workspace, ending in `/`.
fn libraries() -> Result<Vec<(String, String)>> {
    let folders = folders(FREESTANDING_LIBS)?;
    Ok(folders
        .into_iter()
        .map(|(package, folder)| (package.replace('-', "_"), folder))
        .collect())
}

/// Each of `names`, a package of the workspace, and its directory, relative to the workspace and
/// ending in `/`, in the order of `names`.
fn folders(names: &[&str]) -> Result<Vec<(String, String)>> {
    let metadata = crate::image_inputs::workspace_metadata()?;
    let json = Json::parse(&metadata).map_err(|e| format!("cargo metadata: {e}"))?;
    let root = json
        .get("workspace_root")
        .and_then(Json::as_str)
        .ok_or("cargo metadata: no workspace_root")?;
    let packages = json
        .get("packages")
        .and_then(Json::as_array)
        .ok_or("cargo metadata: no packages")?;
    let mut out = Vec::new();
    for &name in names {
        let manifest = packages
            .iter()
            .find(|p| p.get("name").and_then(Json::as_str) == Some(name))
            .and_then(|p| p.get("manifest_path").and_then(Json::as_str))
            .ok_or_else(|| format!("cargo metadata: no package {name}"))?;
        let directory = Path::new(manifest)
            .parent()
            .and_then(|d| d.strip_prefix(root).ok())
            .ok_or_else(|| format!("cargo metadata: {name}'s manifest is outside the workspace"))?;
        out.push((name.to_string(), format!("{}/", directory.display())));
    }
    Ok(out)
}

/// A panic location: file, line and column.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Location {
    file: String,
    line: u32,
    column: u32,
}

/// One call, or a `jmp` out of its function, and what its block passes.
#[derive(Debug)]
struct Call {
    at: u64,
    /// The function that holds it, by its mangled name.
    function: String,
    /// What it calls, where that is known.
    target: Option<u64>,
    locations: Vec<Location>,
}

/// One call the check attributes to a library.
#[derive(Debug)]
struct Finding {
    library: String,
    location: Option<Location>,
    why: &'static str,
    at: u64,
    function: String,
}

impl Finding {
    fn allowed(&self) -> bool {
        self.location
            .as_ref()
            .is_some_and(|l| ALLOWED.iter().any(|a| a.file == l.file && a.line == l.line))
    }
}

impl std::fmt::Display for Finding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.location {
            Some(l) => write!(f, "{}:{}:{}", l.file, l.line, l.column)?,
            None => f.write_str("no location")?,
        }
        write!(
            f,
            " ({}, {}) at {:#x} in {}",
            self.library, self.why, self.at, self.function
        )
    }
}

/// How many attributed calls each `(file, line)` holds.
fn places(found: &[Finding]) -> BTreeMap<(String, u32), usize> {
    let mut out = BTreeMap::new();
    for f in found {
        if let Some(l) = &f.location {
            *out.entry((l.file.clone(), l.line)).or_insert(0) += 1;
        }
    }
    out
}

/// Whether a location is in `core` or `alloc`, whose source path the build remaps.
fn in_std(file: &str) -> bool {
    file.starts_with("/rustc/")
        || file.contains("/library/core/")
        || file.contains("/library/alloc/")
}

/// The library whose source holds `file`, if one does.
fn library_of<'a>(file: &str, libraries: &'a [(String, String)]) -> Option<&'a str> {
    libraries
        .iter()
        .filter(|(_, directory)| file.starts_with(directory.as_str()))
        .max_by_key(|(_, directory)| directory.len())
        .map(|(name, _)| name.as_str())
}

/// The calls of `image` attributed to a library, by the rules of the module documentation.
fn judge(image: &Image, calls: &[Call], libraries: &[(String, String)]) -> Vec<Finding> {
    let library = |name: &str| libraries.iter().any(|(n, _)| n == name);
    // The entries a location is passed to somewhere in the image.
    let located: BTreeSet<u64> = calls
        .iter()
        .filter(|c| !c.locations.is_empty())
        .filter_map(|c| c.target)
        .collect();
    let mut out = Vec::new();
    for call in calls {
        let own = crate_of(&call.function).unwrap_or_default();
        let mut push = |owner: &str, location: Option<Location>, why| {
            out.push(Finding {
                library: owner.to_string(),
                location,
                why,
                at: call.at,
                function: call.function.clone(),
            });
        };
        if !call.locations.is_empty() {
            let mut any = false;
            for l in &call.locations {
                if let Some(name) = library_of(&l.file, libraries) {
                    push(name, Some(l.clone()), "located in the library's source");
                    any = true;
                }
            }
            if !any && library(own) && call.locations.iter().any(|l| in_std(&l.file)) {
                let first = call.locations.first().cloned();
                push(
                    own,
                    first,
                    "located in core or alloc, in the library's function",
                );
            }
            continue;
        }
        if !library(own) {
            continue;
        }
        let Some(target) = call.target else {
            continue;
        };
        let name = image.symbol_at(target).unwrap_or_default();
        if is_locationless(name) {
            push(
                own,
                None,
                "an entry that takes no location, in the library's function",
            );
        } else if located.contains(&target) && is_std_symbol(name) {
            push(
                own,
                None,
                "a call that passes no location, in the library's function",
            );
        }
    }
    out
}

/// Whether a mangled name is one of [`LOCATIONLESS`].
fn is_locationless(name: &str) -> bool {
    is_std_symbol(name) && LOCATIONLESS.iter().any(|id| name.contains(id))
}

/// Whether a mangled name is a function of `core` or `alloc`.
fn is_std_symbol(name: &str) -> bool {
    matches!(crate_of(name), Some("core" | "alloc"))
}

/// The crate of a mangled function's own path: the first crate root, past what wraps it. For a
/// v0 name (`_R`), past `N` and its namespace, `M` and `X` (an impl, with its disambiguator),
/// `Y` (with a basic type) and `I` (generic arguments), which all put the path they wrap first;
/// for a legacy one (`_ZN`), its first identifier. `None` for anything else.
fn crate_of(name: &str) -> Option<&str> {
    let bytes = name.as_bytes();
    if let Some(rest) = name.strip_prefix("_ZN") {
        return identifier(rest.as_bytes(), 0).map(|(id, _)| id);
    }
    let mut at = name.strip_prefix("_R").map(|_| 2)?;
    loop {
        match *bytes.get(at)? {
            b'N' => at += 2,
            b'M' | b'X' => at = disambiguator(bytes, at + 1),
            b'I' => at += 1,
            b'Y' => {
                at += 1;
                if bytes.get(at).is_some_and(u8::is_ascii_lowercase) {
                    at += 1;
                }
            }
            b'C' => {
                let after = disambiguator(bytes, at + 1);
                return identifier(bytes, after).map(|(id, _)| id);
            }
            _ => return None,
        }
    }
}

/// Past an optional disambiguator, `s`, base 62 digits and `_`, at `at`.
fn disambiguator(bytes: &[u8], at: usize) -> usize {
    if bytes.get(at) != Some(&b's') {
        return at;
    }
    let mut end = at + 1;
    while bytes.get(end).is_some_and(u8::is_ascii_alphanumeric) {
        end += 1;
    }
    if bytes.get(end) == Some(&b'_') {
        end + 1
    } else {
        at
    }
}

/// An identifier at `at`: its length in decimal, an optional `_`, then that many bytes. Returns
/// it and where it ends.
fn identifier(bytes: &[u8], at: usize) -> Option<(&str, usize)> {
    let digits = bytes
        .get(at..)?
        .iter()
        .take_while(|b| b.is_ascii_digit())
        .count();
    let len: usize = std::str::from_utf8(bytes.get(at..at + digits)?)
        .ok()?
        .parse()
        .ok()?;
    let mut start = at + digits;
    if bytes.get(start) == Some(&b'_') {
        start += 1;
    }
    let id = bytes.get(start..start.checked_add(len)?)?;
    Some((std::str::from_utf8(id).ok()?, start + len))
}

/// One instruction of `llvm-objdump -d -M intel`: where, what, and the rest of its line, with the
/// address in the comment `# 0x…` that it computes, if it has one.
#[derive(Debug, PartialEq, Eq)]
struct Insn {
    at: u64,
    op: String,
    operands: String,
    computed: Option<u64>,
}

/// The instructions of a listing; label, section and file lines are left out.
fn instructions(listing: &str) -> Vec<Insn> {
    listing.lines().filter_map(instruction).collect()
}

fn instruction(line: &str) -> Option<Insn> {
    let (at, rest) = line.split_once(':')?;
    let at = u64::from_str_radix(at.trim(), 16).ok()?;
    let (code, comment) = match rest.split_once('#') {
        Some((code, comment)) => (code, Some(comment)),
        None => (rest, None),
    };
    let mut words = code.split_whitespace();
    let op = words.next()?.to_string();
    let operands = words.collect::<Vec<_>>().join(" ");
    let computed = comment
        .and_then(|c| c.trim().strip_prefix("0x"))
        .and_then(|c| c.split(|ch: char| !ch.is_ascii_hexdigit()).next())
        .and_then(|h| u64::from_str_radix(h, 16).ok());
    Some(Insn {
        at,
        op,
        operands,
        computed,
    })
}

/// Whether `op` ends a block for the window: nothing before it is this call's.
fn ends_block(op: &str) -> bool {
    matches!(op, "call" | "jmp" | "ret" | "int3" | "ud2") || op.starts_with("ret")
}

/// What a linked image is: an ELF's sections and relocations, or a PE's base and sections.
#[derive(Debug)]
enum Shape {
    Elf {
        /// `(address, offset in the file, size)` of each section with contents.
        sections: Vec<(u64, u64, u64)>,
        /// Each relative relocation's place and addend.
        relocations: HashMap<u64, u64>,
        /// The GOT's span.
        got: (u64, u64),
    },
    Pe {
        base: u64,
        /// `(virtual address, size in memory, offset in the file, size in the file, whether it
        /// holds code)`.
        sections: Vec<(u64, u64, u64, u64, bool)>,
    },
}

/// A linked image, its symbols and its bytes.
#[derive(Debug)]
struct Image {
    what: String,
    path: Option<PathBuf>,
    bytes: Vec<u8>,
    shape: Shape,
    /// Functions by address, with their mangled names.
    symbols: Vec<(u64, String)>,
    kernel: bool,
}

fn u16_at(b: &[u8], at: u64) -> Option<u16> {
    let at = usize::try_from(at).ok()?;
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(b: &[u8], at: u64) -> Option<u32> {
    let at = usize::try_from(at).ok()?;
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

fn u64_at(b: &[u8], at: u64) -> Option<u64> {
    let at = usize::try_from(at).ok()?;
    Some(u64::from_le_bytes(b.get(at..at + 8)?.try_into().ok()?))
}

impl Image {
    /// A kernel ELF: its sections, its relative relocations and its function symbols.
    fn elf(what: &str, path: &Path, kernel: bool) -> Result<Self> {
        let bytes = crate::read_file(path)?;
        let bad = || format!("{what} ({}): not an ELF64 image this reads", path.display());
        if bytes.get(..5) != Some(b"\x7fELF\x02") {
            return Err(bad());
        }
        let table = u64_at(&bytes, 0x28).ok_or_else(bad)?;
        let entry = u64::from(u16_at(&bytes, 0x3A).ok_or_else(bad)?);
        let count = u16_at(&bytes, 0x3C).ok_or_else(bad)?;
        let names = u16_at(&bytes, 0x3E).ok_or_else(bad)?;
        let header = |i: u64| table.checked_add(i.checked_mul(entry)?);
        let field = |i: u64, at: u64| header(i).and_then(|h| u64_at(&bytes, h + at));
        let word = |i: u64, at: u64| header(i).and_then(|h| u32_at(&bytes, h + at));
        let name_of = |i: u64| -> Option<String> {
            let strings = field(u64::from(names), 24)?;
            let start = usize::try_from(strings + u64::from(word(i, 0)?)).ok()?;
            let rest = bytes.get(start..)?;
            let end = rest.iter().position(|&b| b == 0)?;
            String::from_utf8(rest.get(..end)?.to_vec()).ok()
        };
        let mut sections = Vec::new();
        let mut relocations = HashMap::new();
        let mut got = (0, 0);
        let mut symbols = Vec::new();
        for i in 0..u64::from(count) {
            let kind = word(i, 4).ok_or_else(bad)?;
            let (address, offset, size) = (
                field(i, 16).ok_or_else(bad)?,
                field(i, 24).ok_or_else(bad)?,
                field(i, 32).ok_or_else(bad)?,
            );
            if kind != 8 && address != 0 {
                sections.push((address, offset, size));
            }
            if name_of(i).as_deref() == Some(".got") {
                got = (address, address + size);
            }
            match kind {
                // SHT_RELA: R_X86_64_RELATIVE's place and addend.
                4 => {
                    for k in 0..size / 24 {
                        let at = offset + 24 * k;
                        let place = u64_at(&bytes, at).ok_or_else(bad)?;
                        let info = u64_at(&bytes, at + 8).ok_or_else(bad)?;
                        let addend = u64_at(&bytes, at + 16).ok_or_else(bad)?;
                        if info & 0xFFFF_FFFF == 8 {
                            relocations.insert(place, addend);
                        }
                    }
                }
                // SHT_SYMTAB: the functions.
                2 => {
                    let link = u64::from(word(i, 40).ok_or_else(bad)?);
                    let strings = field(link, 24).ok_or_else(bad)?;
                    for k in 0..size / 24 {
                        let at = offset + 24 * k;
                        let info = bytes
                            .get(usize::try_from(at + 4).map_err(|_| bad())?)
                            .copied();
                        let value = u64_at(&bytes, at + 8).ok_or_else(bad)?;
                        if info.map(|i| i & 0xF) != Some(2) || value == 0 {
                            continue;
                        }
                        let start = usize::try_from(
                            strings + u64::from(u32_at(&bytes, at).ok_or_else(bad)?),
                        )
                        .map_err(|_| bad())?;
                        let rest = bytes.get(start..).ok_or_else(bad)?;
                        let end = rest.iter().position(|&b| b == 0).ok_or_else(bad)?;
                        let name = String::from_utf8_lossy(&rest[..end]).into_owned();
                        symbols.push((value, name));
                    }
                }
                _ => {}
            }
        }
        Self::new(
            what,
            Some(path.to_path_buf()),
            bytes,
            Shape::Elf {
                sections,
                relocations,
                got,
            },
            symbols,
            kernel,
        )
    }

    /// A loader PE and its lld-link map.
    fn pe(what: &str, bytes: Vec<u8>, map: &str) -> Result<Self> {
        let bad = || format!("{what}: not a PE32+ image this reads");
        let pe = u64::from(u32_at(&bytes, 0x3C).ok_or_else(bad)?);
        if bytes
            .get(usize::try_from(pe).map_err(|_| bad())?..)
            .and_then(|b| b.get(..4))
            != Some(b"PE\0\0")
        {
            return Err(bad());
        }
        let count = u16_at(&bytes, pe + 6).ok_or_else(bad)?;
        let optional = pe + 24;
        if u16_at(&bytes, optional) != Some(0x20B) {
            return Err(bad());
        }
        let size = u64::from(u16_at(&bytes, pe + 20).ok_or_else(bad)?);
        let base = u64_at(&bytes, optional + 24).ok_or_else(bad)?;
        let mut sections = Vec::new();
        for i in 0..u64::from(count) {
            let at = optional + size + 40 * i;
            sections.push((
                u64::from(u32_at(&bytes, at + 12).ok_or_else(bad)?),
                u64::from(u32_at(&bytes, at + 8).ok_or_else(bad)?),
                u64::from(u32_at(&bytes, at + 20).ok_or_else(bad)?),
                u64::from(u32_at(&bytes, at + 16).ok_or_else(bad)?),
                // IMAGE_SCN_CNT_CODE.
                u32_at(&bytes, at + 36).ok_or_else(bad)? & 0x20 != 0,
            ));
        }
        let symbols = map.lines().filter_map(map_symbol).collect();
        Self::new(
            what,
            None,
            bytes,
            Shape::Pe { base, sections },
            symbols,
            false,
        )
    }

    fn new(
        what: &str,
        path: Option<PathBuf>,
        bytes: Vec<u8>,
        shape: Shape,
        mut symbols: Vec<(u64, String)>,
        kernel: bool,
    ) -> Result<Self> {
        symbols.sort();
        symbols.dedup_by_key(|(at, _)| *at);
        if symbols.is_empty() {
            return Err(format!("{what}: no symbols, so nothing could be checked"));
        }
        Ok(Self {
            what: what.to_string(),
            path,
            bytes,
            shape,
            symbols,
            kernel,
        })
    }

    /// `n` bytes at the address `at`, as the image holds them.
    fn read(&self, at: u64, n: u64) -> Option<&[u8]> {
        let offset = match &self.shape {
            Shape::Elf { sections, .. } => sections
                .iter()
                .find(|(a, _, s)| *a <= at && at + n <= a + s)
                .map(|(a, o, _)| o + (at - a))?,
            Shape::Pe { base, sections } => {
                let rva = at.checked_sub(*base)?;
                sections
                    .iter()
                    .find(|(va, vs, _, fs, _)| *va <= rva && rva + n <= va + (*vs).min(*fs))
                    .map(|(va, _, fo, _, _)| fo + (rva - va))?
            }
        };
        let start = usize::try_from(offset).ok()?;
        self.bytes.get(start..start + usize::try_from(n).ok()?)
    }

    /// The pointer at `at`, as it is once the image is loaded at the address it was linked at: a
    /// relative relocation's addend, or the bytes.
    fn pointer(&self, at: u64) -> Option<u64> {
        if let Shape::Elf { relocations, .. } = &self.shape
            && let Some(&addend) = relocations.get(&at)
        {
            return Some(addend);
        }
        u64_at(self.read(at, 8)?, 0)
    }

    /// The panic location at `at`, if one is there: a pointer to a file name ending in `.rs`, its
    /// length, a line and a column.
    fn location(&self, at: u64) -> Option<Location> {
        let file = self.pointer(at)?;
        let rest = self.read(at.checked_add(8)?, 16)?;
        let (len, line, column) = (u64_at(rest, 0)?, u32_at(rest, 8)?, u32_at(rest, 12)?);
        if !(1..=1024).contains(&len) || line == 0 {
            return None;
        }
        let name = std::str::from_utf8(self.read(file, len)?).ok()?;
        (name.ends_with(".rs") && !name.chars().any(char::is_control)).then(|| Location {
            file: name.to_string(),
            line,
            column,
        })
    }

    /// The function at `at`, if one starts there.
    fn symbol_at(&self, at: u64) -> Option<&str> {
        let i = self.symbols.binary_search_by_key(&at, |(a, _)| *a).ok()?;
        self.symbols.get(i).map(|(_, n)| n.as_str())
    }

    /// The function that holds `at`.
    fn holder(&self, at: u64) -> Option<(usize, &str)> {
        let i = self
            .symbols
            .partition_point(|(a, _)| *a <= at)
            .checked_sub(1)?;
        self.symbols.get(i).map(|(_, n)| (i, n.as_str()))
    }

    /// Its disassembly.
    fn listing(&self) -> Result<String> {
        let objdump = crate::llvm_tool("llvm-objdump")?;
        let scratch;
        let path = match &self.path {
            Some(path) => path.clone(),
            None => {
                scratch = crate::target_dir()
                    .join("xtask")
                    .join("no-panic")
                    .join("loader.efi");
                std::fs::write(&scratch, &self.bytes)
                    .map_err(|e| format!("{}: {e}", scratch.display()))?;
                scratch.clone()
            }
        };
        let output = Command::new(&objdump)
            .args(["-d", "--no-show-raw-insn", "-M", "intel"])
            .arg(&path)
            .output()
            .map_err(|e| format!("cannot run {}: {e}", objdump.display()))?;
        if !output.status.success() {
            return Err(format!(
                "llvm-objdump of {} failed: {}",
                self.what,
                String::from_utf8_lossy(&output.stderr)
            ));
        }
        String::from_utf8(output.stdout)
            .map_err(|_| format!("llvm-objdump of {}: not UTF-8", self.what))
    }

    /// Every call, and every `jmp` that leaves its function, with the locations its block passes.
    fn calls(&self, insns: &[Insn]) -> Vec<Call> {
        let mut out = Vec::new();
        for (i, insn) in insns.iter().enumerate() {
            if insn.op != "call" && insn.op != "jmp" {
                continue;
            }
            let Some((function, name)) = self.holder(insn.at) else {
                continue;
            };
            let target = self.target(insns, i, function);
            if insn.op == "jmp"
                && target.is_none_or(|t| self.holder(t).map(|(f, _)| f) == Some(function))
            {
                continue;
            }
            let mut locations = Vec::new();
            for back in insns[..i].iter().rev().take(WINDOW) {
                if ends_block(&back.op) || self.holder(back.at).map(|(f, _)| f) != Some(function) {
                    break;
                }
                if back.op == "lea"
                    && back.operands.contains("[rip")
                    && let Some(location) = back.computed.and_then(|at| self.location(at))
                    && !locations.contains(&location)
                {
                    locations.push(location);
                }
            }
            out.push(Call {
                at: insn.at,
                function: name.to_string(),
                target,
                locations,
            });
        }
        out
    }

    /// Where the call or `jmp` at `insns[i]` goes: its address, its GOT slot's, or, through a
    /// register, the slot or address last loaded into it in the same function.
    fn target(&self, insns: &[Insn], i: usize, function: usize) -> Option<u64> {
        let insn = insns.get(i)?;
        let operand = insn.operands.as_str();
        if let Some(hex) = operand.strip_prefix("0x") {
            return u64::from_str_radix(hex.split_whitespace().next()?, 16).ok();
        }
        if operand.contains("[rip") {
            return self.pointer(insn.computed?);
        }
        if !operand.chars().all(|c| c.is_ascii_alphanumeric()) {
            return None;
        }
        for back in insns[..i].iter().rev() {
            if self.holder(back.at).map(|(f, _)| f) != Some(function) {
                return None;
            }
            if back.operands.starts_with(&format!("{operand},")) {
                return match back.op.as_str() {
                    "mov" if back.operands.contains("ptr [rip") => self.pointer(back.computed?),
                    "lea" if back.operands.contains("[rip") => back.computed,
                    _ => None,
                };
            }
        }
        None
    }

    /// What names a panic entry and is not a call: an instruction that loads its address or its
    /// GOT slot into a register or memory, and a data word or relocation outside the GOT.
    fn stray_references(&self, calls: &[Call], insns: &[Insn]) -> Vec<String> {
        let mut entries: BTreeSet<u64> = calls
            .iter()
            .filter(|c| !c.locations.is_empty())
            .filter_map(|c| c.target)
            .filter(|t| self.symbol_at(*t).is_some_and(is_std_symbol))
            .collect();
        entries.extend(
            self.symbols
                .iter()
                .filter(|(_, n)| is_locationless(n))
                .map(|(a, _)| *a),
        );
        let mut out = Vec::new();
        let named = |at: u64| -> bool {
            entries.contains(&at) || self.pointer(at).is_some_and(|p| entries.contains(&p))
        };
        for insn in insns {
            if insn.op == "call" || insn.op == "jmp" {
                continue;
            }
            if let Some(at) = insn.computed
                && named(at)
            {
                out.push(format!(
                    "{}: {:#x} `{} {}` names a panic entry and is not a call",
                    self.what, insn.at, insn.op, insn.operands
                ));
            }
        }
        match &self.shape {
            Shape::Elf {
                relocations, got, ..
            } => {
                for (&place, addend) in relocations {
                    if entries.contains(addend) && !(got.0 <= place && place < got.1) {
                        out.push(format!(
                            "{}: a relocation at {place:#x}, outside the GOT, names the panic entry at {addend:#x}",
                            self.what
                        ));
                    }
                }
            }
            Shape::Pe { base, sections } => {
                for &(va, vs, fo, fs, code) in sections {
                    if code {
                        continue;
                    }
                    let n = vs.min(fs);
                    for k in 0..n / 8 {
                        let word = self
                            .bytes
                            .get(usize::try_from(fo + 8 * k).unwrap_or(usize::MAX)..)
                            .and_then(|b| u64_at(b, 0));
                        if let Some(w) = word
                            && entries.contains(&w)
                        {
                            out.push(format!(
                                "{}: a data word at {:#x} names the panic entry at {w:#x}",
                                self.what,
                                base + va + 8 * k
                            ));
                        }
                    }
                }
            }
        }
        out
    }
}

/// One function of an lld-link map's "Publics by Value" or "Static symbols": its name and its
/// address, `Rva+Base`.
fn map_symbol(line: &str) -> Option<(u64, String)> {
    let mut words = line.split_whitespace();
    let place = words.next()?;
    let (section, offset) = place.split_once(':')?;
    if section.len() != 4 || offset.len() != 8 {
        return None;
    }
    u32::from_str_radix(section, 16).ok()?;
    let name = words.next()?;
    let address = words.next()?;
    if address.len() != 16 {
        return None;
    }
    Some((u64::from_str_radix(address, 16).ok()?, name.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mangled_name_s_crate_is_the_first_crate_root_past_what_wraps_it() {
        let cases = [
            (
                "_RNvNtNtCs1a2B3c_4core9panicking11panic_const24panic_const_add_overflow",
                Some("core"),
            ),
            (
                "_RNvNtCs7ZMXViV1q0p_15intuence_random5drive10start_root",
                Some("intuence_random"),
            ),
            (
                "_RNvMNtCs7ZMXViV1q0p_15intuence_random6healthNtB2_6Health5offer",
                Some("intuence_random"),
            ),
            (
                "_RINvNtCsX_13intuence_sync7balance7busiestNCNvNtNtCsY_11framekernel5sched4pull8periodic0E",
                Some("intuence_sync"),
            ),
            (
                "_RNvXs_NtCsA_11framekernel4mainNtB4_5ThingNtNtCsB_4core3ops4Drop4drop",
                Some("framekernel"),
            ),
            ("_RNCNvCsQ_15intuence_paging4slot0", Some("intuence_paging")),
            ("_RNvYhNtNtCsC_4core3ops3Add3add", Some("core")),
            ("_ZN4core9panicking5panic17h0123456789abcdefE", Some("core")),
            ("efi_main", None),
            ("_RB3_", None),
        ];
        for (name, want) in cases {
            assert_eq!(crate_of(name), want, "{name}");
        }
    }

    #[test]
    fn the_location_less_entries_are_found_in_core_and_alloc_only() {
        assert!(is_locationless("_RNvNtCsZ_5alloc7raw_vec12handle_error"));
        assert!(is_locationless(
            "_RNvNtCsZ_5alloc5alloc18handle_alloc_error"
        ));
        assert!(is_locationless(
            "_RNvNtNtNtNtCsZ_4core5slice4sort6shared9smallsort22panic_on_ord_violation"
        ));
        assert!(!is_locationless(
            "_RNvNtCsZ_13intuence_paging12handle_error"
        ));
        assert!(!is_locationless("_RNvNtCsZ_5alloc7raw_vec4grow"));
    }

    #[test]
    fn objdump_lines_give_the_address_the_operation_and_what_they_compute() {
        assert_eq!(
            instruction("   5abf1:      \tlea\trdi, [rip + 0x2d0f5]          # 0x7bcb0 <x>"),
            Some(Insn {
                at: 0x5abf1,
                op: "lea".into(),
                operands: "rdi, [rip + 0x2d0f5]".into(),
                computed: Some(0x7bcb0),
            })
        );
        let call =
            instruction("   5015d:      \tcall\tqword ptr [rip + 0x23bf3d] # 0x28c0a0").unwrap();
        assert_eq!((call.op.as_str(), call.computed), ("call", Some(0x28c0a0)));
        let direct = instruction("140001000: \tcall\t0x140003870").unwrap();
        assert_eq!(
            (direct.operands.as_str(), direct.computed),
            ("0x140003870", None)
        );
        assert_eq!(instruction("Disassembly of section .text:"), None);
        assert_eq!(instruction(""), None);
    }

    #[test]
    fn a_map_line_gives_a_function_s_address_and_name() {
        assert_eq!(
            map_symbol(
                " 0001:00002870       _RNvCs5W_7___rustc17rust_begin_unwind 0000000140003870     intuence_boot.o"
            ),
            Some((
                0x1_4000_3870,
                "_RNvCs5W_7___rustc17rust_begin_unwind".into()
            ))
        );
        assert_eq!(
            map_symbol(" 0001:00000000 00031cbcH .text                   CODE"),
            None
        );
        assert_eq!(map_symbol("  Address         Publics by Value"), None);
    }

    /// A PE of one section, `.rdata` at RVA 0x1000, holding a file name and a location pointing
    /// at it.
    fn pe_with_a_location(line: u32) -> Image {
        let mut b = vec![0u8; 0x400];
        b[0x3C..0x40].copy_from_slice(&0x40u32.to_le_bytes());
        b[0x40..0x44].copy_from_slice(b"PE\0\0");
        b[0x46..0x48].copy_from_slice(&1u16.to_le_bytes());
        b[0x54..0x56].copy_from_slice(&0xF0u16.to_le_bytes());
        b[0x58..0x5A].copy_from_slice(&0x20Bu16.to_le_bytes());
        b[0x70..0x78].copy_from_slice(&0x1_4000_0000u64.to_le_bytes());
        let section = 0x58 + 0xF0;
        b[section + 8..section + 12].copy_from_slice(&0x100u32.to_le_bytes());
        b[section + 12..section + 16].copy_from_slice(&0x1000u32.to_le_bytes());
        b[section + 16..section + 20].copy_from_slice(&0x100u32.to_le_bytes());
        b[section + 20..section + 24].copy_from_slice(&0x200u32.to_le_bytes());
        let file = b"framekernel/paging/src/lib.rs";
        b[0x200..0x200 + file.len()].copy_from_slice(file);
        b[0x240..0x248].copy_from_slice(&0x1_4000_1000u64.to_le_bytes());
        b[0x248..0x250].copy_from_slice(&(file.len() as u64).to_le_bytes());
        b[0x250..0x254].copy_from_slice(&line.to_le_bytes());
        b[0x254..0x258].copy_from_slice(&9u32.to_le_bytes());
        Image::pe(
            "a test PE",
            b,
            " 0001:00000000       efi_main 0000000140001000     x.o",
        )
        .unwrap()
    }

    #[test]
    fn a_location_is_read_with_its_file_line_and_column_and_nothing_else_is() {
        let image = pe_with_a_location(374);
        assert_eq!(
            image.location(0x1_4000_1040),
            Some(Location {
                file: "framekernel/paging/src/lib.rs".into(),
                line: 374,
                column: 9,
            })
        );
        // Not a location: the file name itself, and a line of 0.
        assert_eq!(image.location(0x1_4000_1000), None);
        assert_eq!(pe_with_a_location(0).location(0x1_4000_1040), None);
        // Outside the image.
        assert_eq!(image.location(0x1_4000_2000), None);
    }

    #[test]
    fn calls_are_attributed_by_location_and_the_rest_by_their_function() {
        let libraries = vec![
            (
                "intuence_paging".to_string(),
                "framekernel/paging/".to_string(),
            ),
            (
                "intuence_sync".to_string(),
                "framekernel/frame/sync/".to_string(),
            ),
        ];
        let image = pe_with_a_location(374);
        let at = |file: &str, line| Location {
            file: file.into(),
            line,
            column: 1,
        };
        let call = |function: &str, locations: Vec<Location>| Call {
            at: 0,
            function: function.into(),
            target: None,
            locations,
        };
        let calls = [
            // A library's own location, in a kernel function it was inlined into.
            call(
                "_RNvCsA_11framekernel4main",
                vec![at("framekernel/paging/src/lib.rs", 374)],
            ),
            // The kernel's own location.
            call(
                "_RNvCsA_11framekernel4main",
                vec![at("framekernel/src/main.rs", 5)],
            ),
            // Core's, in a library function, and in a kernel function.
            call(
                "_RINvNtCsX_13intuence_sync7balance7busiestE",
                vec![at(
                    "/rustc/abc/library/core/src/iter/adapters/enumerate.rs",
                    82,
                )],
            ),
            call(
                "_RNvCsA_11framekernel4main",
                vec![at("/rustc/abc/library/core/src/iter/traits/accum.rs", 206)],
            ),
            // An allowed place.
            call(
                "_RNvCsA_11framekernel4main",
                vec![at("framekernel/frame/sync/src/shootdown.rs", 766)],
            ),
        ];
        let found = judge(&image, &calls, &libraries);
        let seen: Vec<(&str, bool)> = found
            .iter()
            .map(|f| (f.library.as_str(), f.allowed()))
            .collect();
        assert_eq!(
            seen,
            [
                ("intuence_paging", false),
                ("intuence_sync", false),
                ("intuence_sync", true)
            ]
        );
        assert_eq!(
            places(&found).get(&("framekernel/frame/sync/src/shootdown.rs".to_string(), 766)),
            Some(&1)
        );
    }

    #[test]
    fn the_map_flag_is_given_to_the_uefi_target_alone_with_its_path_escaped() {
        let [flag, value] = map_entries(Path::new("/t/a \"b\"\\c.map"));
        assert_eq!(flag, "--config");
        assert_eq!(
            value,
            "target.x86_64-unknown-uefi.rustflags=[\"-C\",\"link-arg=/MAP:/t/a \\\"b\\\"\\\\c.map\"]"
        );
    }

    /// TASKS items 350 and 367: what the list of kernel stops is built from, for its maintainer.
    /// It prints, in each kernel, every function's digest, every indirect site, each kind's
    /// reach, and every located stop with the kinds of root that reach it. Run it after a change
    /// that `check` refuses, and read each changed line again before the list takes it. The
    /// tables are the repository's, or those `KS_STOPS`, `KS_SITES` and `KS_DIGESTS` name.
    #[test]
    #[ignore]
    fn kernel_stops_dump() {
        let read = |var: &str| {
            std::env::var(var)
                .ok()
                .map(|p| std::fs::read_to_string(p).unwrap())
        };
        let (stops, sites, digests) = (read("KS_STOPS"), read("KS_SITES"), read("KS_DIGESTS"));
        let builtin = kernel_stops::Data::builtin();
        let data = kernel_stops::Data {
            stops: stops.as_deref().unwrap_or(builtin.stops),
            sites: sites.as_deref().unwrap_or(builtin.sites),
            digests: digests.as_deref().unwrap_or(builtin.digests),
        };
        for (what, path, which) in [
            (
                "the kernel",
                crate::build_kernel().unwrap(),
                kernel_stops::Which::Release,
            ),
            (
                "the alpha's kernel",
                alpha_kernel().unwrap(),
                kernel_stops::Which::Alpha,
            ),
        ] {
            let image = Image::elf(what, &path, true).unwrap();
            let insns = instructions(&image.listing().unwrap());
            let calls = image.calls(&insns);
            kernel_stops::dump(&image, &insns, &calls, which, &data);
            for failure in kernel_stops::judge(&image, &insns, &calls, which, &data) {
                println!("KS-JUDGE\t{failure}");
            }
        }
    }
}
