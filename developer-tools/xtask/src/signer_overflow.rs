//! TASKS item 339 (owner item 440; CLAUDE.md §59): the host signer's release machine code checks
//! no secret-derived value for overflow, on each host triple it signs on: aarch64 macOS, x86-64
//! Linux and x86-64 Windows.
//!
//! Since TASKS item 22 every release build checks integer overflow, and a check is a branch. In
//! the signer's secret-handling code such a branch would depend on a secret, so the signer's
//! arithmetic on secret values wraps. This check holds it there: it reads the release machine
//! code of `vnbf-sign` (both signers, Ed25519 and ML-DSA-87) for each target of [`TARGETS`], and
//! refuses every call of an overflow panic whose place is not [`PINNED`]. Each pinned place is a
//! check on a public value, with the reason it is public; a new one needs the Founder session's
//! word, so the check has no list of its own to widen.
//!
//! - **The code read:** `cargo rustc --release` of the signer's library for each target, with
//!   `--emit=asm` and the flags `check` prints for the §59 lint's host build, into a target
//!   directory of this check's own. Nothing is linked. Each run writes its assembly to a path of
//!   its own, so the compiler runs again on every run, and the check reads only what its own run
//!   wrote. The workspace's release profile has one codegen unit and overflow checks on.
//! - **What it reads in it:** every function of the crate's emitted code, not a list of
//!   secret-handling functions: a new function is covered the day it appears. An overflow panic
//!   is a reference to one of `core::panicking::panic_const`'s `*_overflow`, `*_div_by_zero` and
//!   `*_rem_by_zero` entries or to `core::num::overflow_panic`, read from the length-prefixed
//!   identifiers of its mangled name; any other name holding both "overflow" and "panic" is
//!   treated as one too.
//! - **Its place:** the `core::panic::Location` the call is given in its first argument, loaded
//!   in the call's own block (`leaq <constant>(%rip), %rdi` on x86-64 Linux, `%rcx` on Windows;
//!   `adrp x0` and `add x0, x0` on aarch64) and decoded from the file's data directives: the
//!   file name's address and length, the line and the column. A file of the standard library is
//!   named from `library/` on, with `/` between its parts, once the check has stripped a prefix
//!   it can name: the pinned toolchain's own `rust-src` directory, found from
//!   `rustc --print sysroot`, or rustc's `/rustc/<commit>/`. Any other absolute path is refused,
//!   so no file of another place can match a pin of the standard library's.
//!
//! It fails closed: on a target the toolchain does not have (it installs nothing, and names the
//! `rustup` command), on a build that fails or writes no assembly, on assembly holding no
//! function of the signer, on a reference whose place it cannot read, on a place not pinned,
//! and on a pin not found on a target.
//!
//! CI's `check` job adds the targets the pinned toolchain does not install with one
//! `rustup target add` step; a test holds that step to [`TARGETS`] and `rust-toolchain.toml`
//! (the Founder session's conditions on TASKS item 339's Q1 and on the Windows triple).
//!
//! This part names a function by its mangled name.
//!
//! TASKS item 347 (role 16's SF-40) reads the hashing the signer runs on its secrets, which is
//! `intuence-crypto`'s, by the same criteria: see the section that starts at [`CRYPTO`]. It reads
//! v0 names ([`demangle`]), so that a function has one name on every target.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::env;
use std::fs;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::Result;

/// The signer's package.
const SIGNER: &str = "vnbf-sign";

/// An architecture the assembly is read for: each has its own syntax and first-argument register.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Arch {
    Aarch64,
    X86_64,
}

/// A target the signer's machine code is read for, and the names of its first-argument register.
#[derive(Clone, Copy, Debug)]
struct Target {
    triple: &'static str,
    arch: Arch,
    first_argument: &'static [&'static str],
}

/// The one list of targets: the hosts `cargo xtask` signs on. `aarch64-apple-darwin` is the
/// development Mac and CI's macOS runners, `x86_64-pc-windows-msvc` the package job's Windows
/// runner. CI's Linux `check` job adds both for this check alone.
const TARGETS: [Target; 3] = [
    Target {
        triple: "aarch64-apple-darwin",
        arch: Arch::Aarch64,
        first_argument: &["x0", "w0"],
    },
    Target {
        triple: "x86_64-pc-windows-msvc",
        arch: Arch::X86_64,
        first_argument: &["%rcx", "%ecx", "%cx", "%cl"],
    },
    Target {
        triple: "x86_64-unknown-linux-gnu",
        arch: Arch::X86_64,
        first_argument: &["%rdi", "%edi", "%di", "%dil"],
    },
];

/// The triples of [`TARGETS`], for the test in `toolchain` that holds `verify.sh`'s
/// `CHECK_TARGETS`, the targets its `--install` adds, to this list (TASKS item 372).
#[cfg(test)]
pub(crate) fn target_triples() -> Vec<&'static str> {
    TARGETS.iter().map(|target| target.triple).collect()
}

/// A place where an overflow check stays, on a public value, with the reason it is public, and
/// the targets it is pinned on: on each it must be found, and on any other it is refused.
#[derive(Debug)]
struct Pin {
    targets: &'static [&'static str],
    /// Whether the place is in the standard library, named from `library/` on, rather than in
    /// the repository.
    library: bool,
    file: &'static str,
    line: u32,
    column: u32,
    panic: &'static str,
    /// For a place outside the signer crate, whose location names a file but not which of the
    /// signer's code inlined it: the signer functions it may sit in, each as its path's
    /// identifiers. A place of the signer's own needs none, since its line names the code.
    functions: &'static [&'static [&'static str]],
    why: &'static str,
}

/// Every target of [`TARGETS`], for a pin found on all of them.
const ALL: &[&str] = &[
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
    "x86_64-unknown-linux-gnu",
];

/// The places allowed. A new one, or a change of one's targets or functions, needs the Founder
/// session's word (TASKS item 339, condition 1). A place in the standard library follows the
/// toolchain: a Rust upgrade (CLAUDE.md §15) reads its line and column again, and a pin that
/// moved fails closed until it is pinned again.
const PINNED: &[Pin] = &[
    Pin {
        targets: ALL,
        library: false,
        file: "developer-tools/vnbf-sign/src/mldsa87.rs",
        line: 166,
        column: 13,
        panic: "panic_const_sub_overflow",
        functions: &[],
        why: "`inverse_ntt`'s position counter: it starts at N = 256 and is decremented 255 \
              times, a count that depends on N alone (the Founder session, owner item 440, \
              2026-12-12)",
    },
    Pin {
        targets: &["x86_64-pc-windows-msvc"],
        library: true,
        file: "core/src/iter/adapters/enumerate.rs",
        line: 82,
        column: 9,
        panic: "panic_const_add_overflow",
        functions: &[&["vnbf_sign", "mldsa87", "SigningKey", "from_seed"]],
        why: "core's `Enumerate` position count, inlined into ML-DSA's key derivation from a \
              seed: its loops walk fixed-size arrays of at most 8 polynomials, so the count \
              depends on constant lengths alone and is never an element's value, the same kind \
              of public counter as the transform's (the Founder session, owner item 440, \
              2026-12-13)",
    },
];

/// `cargo xtask check`'s part, at the end of `no_panic_check`.
pub(crate) fn check() -> Result {
    let sysroot = sysroot()?;
    for target in &TARGETS {
        installed(&sysroot, target.triple)?;
    }
    // The pinned toolchain's own `rust-src` library directory: the one host prefix of a
    // standard-library file the check strips. It is never printed.
    let library = format!("{}/lib/rustlib/src/rust/library/", sysroot.display());
    let base = crate::target_dir().join("xtask").join("signer-overflow");
    let mut listings = Vec::new();
    let mut readings = Vec::new();
    for target in &TARGETS {
        let triple = target.triple;
        let text = assembly(&emit(&base, SIGNER, triple)?, triple)?;
        let listing = read(&text, target, &library)
            .map_err(|e| format!("signer overflow check ({triple}): {e}"))?;
        listings.push((*target, listing));
        // TASKS item 347: `intuence-crypto`'s own code, read from the signer's calls into it.
        let crypto = assembly(&emit(&base, CRYPTO, triple)?, triple)?;
        let reading = hashing(&text, &crypto, target, &library, CALLS)
            .map_err(|e| format!("signer hashing check ({triple}): {e}"))?;
        readings.push((*target, reading));
    }
    let (lines, mut refusals) = judge(&listings, PINNED);
    let (more, hashing_refusals) = judge_hashing(&readings, CALLS, KEPT, HASHING_PINNED);
    refusals.extend(hashing_refusals);
    for line in lines.iter().chain(&more) {
        println!("{line}");
    }
    if refusals.is_empty() {
        Ok(())
    } else {
        Err(refusals.join("\n"))
    }
}

/// The sysroot of the compiler beside the `cargo` that runs this xtask (the pinned one).
fn sysroot() -> Result<PathBuf> {
    let cargo = env::var_os("CARGO")
        .ok_or("signer overflow check: CARGO is not set; run it through `cargo xtask`")?;
    let rustc = Path::new(&cargo).with_file_name(format!("rustc{}", env::consts::EXE_SUFFIX));
    let output = Command::new(&rustc)
        .args(["--print", "sysroot"])
        .output()
        .map_err(|e| format!("signer overflow check: the pinned toolchain's rustc: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "signer overflow check: the pinned toolchain's `rustc --print sysroot`: {}",
            output.status
        ));
    }
    let text = String::from_utf8(output.stdout)
        .map_err(|_| "signer overflow check: rustc's sysroot is not UTF-8")?;
    Ok(PathBuf::from(text.trim()))
}

/// Whether the toolchain has `triple`'s `core`: the check builds for it, and installs nothing.
fn installed(sysroot: &Path, triple: &str) -> Result {
    let dir = sysroot.join("lib").join("rustlib").join(triple).join("lib");
    let has_core = fs::read_dir(&dir).is_ok_and(|entries| {
        entries.flatten().any(|e| {
            let name = e.file_name();
            let name = name.to_string_lossy();
            name.starts_with("libcore-") && name.ends_with(".rlib")
        })
    });
    if has_core {
        Ok(())
    } else {
        Err(format!(
            "signer overflow check: the pinned toolchain has no {triple} target (no core library \
             for it). Add it with `rustup target add {triple}`; xtask installs nothing (TASKS \
             item 339)"
        ))
    }
}

/// The text of the assembly at `path`.
fn assembly(path: &Path, triple: &str) -> Result<String> {
    let bytes = fs::read(path).map_err(|e| {
        format!("signer overflow check ({triple}): its assembly cannot be read: {e}")
    })?;
    String::from_utf8(bytes)
        .map_err(|_| format!("signer overflow check ({triple}): its assembly is not UTF-8"))
}

/// Builds `package`'s library for `triple`, the signer's or `intuence-crypto`'s, and returns the
/// path of the assembly this run wrote. Each package has directories of its own under `base`,
/// so neither build rebuilds the other's. The command is printed with the target directory as
/// `<target>`, so no host path is printed.
fn emit(base: &Path, package: &str, triple: &str) -> Result<PathBuf> {
    // The signer's directories are TASKS item 339's, as they were.
    let (sub, build) = if package == SIGNER {
        (triple.to_string(), "build".to_string())
    } else {
        (format!("{package}/{triple}"), format!("{package}-build"))
    };
    let dir = base.join(&sub);
    let failed = |what: &str, e: std::io::Error| {
        format!("signer overflow check ({triple}): {what} under the target directory: {e}")
    };
    fs::create_dir_all(&dir).map_err(|e| failed("its directory", e))?;
    for entry in fs::read_dir(&dir).map_err(|e| failed("its directory", e))? {
        let stale = entry.map_err(|e| failed("its directory", e))?.path();
        if stale.extension().is_some_and(|x| x == "s") {
            fs::remove_file(&stale).map_err(|e| failed("an earlier run's assembly", e))?;
        }
    }
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let run = format!("{}-{nanos}.s", std::process::id());
    let out = dir.join(&run);
    let flags = ["-C", "codegen-units=1", "-C", "debuginfo=0"];
    let mut cmd = crate::cargo();
    cmd.args([
        "rustc",
        "--locked",
        "--quiet",
        "--release",
        "--package",
        package,
    ])
    .args(["--lib", "--target", triple, "--target-dir"])
    .arg(base.join(&build))
    .arg("--")
    .arg(format!("--emit=asm={}", out.display()))
    .args(flags)
    .args(["-C", "symbol-mangling-version=v0"]);
    let shown = format!(
        "cargo rustc --locked --quiet --release --package {package} --lib --target {triple} \
         --target-dir <target>/xtask/signer-overflow/{build} -- \
         --emit=asm=<target>/xtask/signer-overflow/{sub}/{run} {} -C symbol-mangling-version=v0",
        flags.join(" ")
    );
    println!("xtask: $ {shown}");
    let status = cmd
        .status()
        .map_err(|e| format!("signer overflow check ({triple}): cargo did not start: {e}"))?;
    if !status.success() {
        return Err(format!(
            "signer overflow check ({triple}): `{shown}`: {status}"
        ));
    }
    if out.is_file() {
        Ok(out)
    } else {
        Err(format!(
            "signer overflow check ({triple}): the build wrote no assembly at \
             <target>/xtask/signer-overflow/{sub}/{run}"
        ))
    }
}

/// A source place, as a `core::panic::Location` gives it: a file of the repository, or one of
/// the standard library named from `library/` on.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Place {
    library: bool,
    file: String,
    line: u32,
    column: u32,
}

impl Place {
    /// The place as the check prints it, with no host path.
    fn shown(&self) -> String {
        let library = if self.library {
            " (in the standard library)"
        } else {
            ""
        };
        format!("{}:{}:{}{library}", self.file, self.line, self.column)
    }

    /// Whether `pin` names this place and `panic`.
    fn is(&self, pin: &Pin, panic: &str) -> bool {
        pin.library == self.library
            && pin.file == self.file
            && pin.line == self.line
            && pin.column == self.column
            && pin.panic == panic
    }
}

/// One reference to an overflow panic: the function it is in, the panic's name, and its place or
/// why that cannot be read.
#[derive(Debug, PartialEq, Eq)]
struct Reference {
    function: String,
    panic: String,
    place: std::result::Result<Place, String>,
}

/// What one target's assembly holds: its functions, those of the signer, its COFF funclets
/// (counted apart, TASKS item 355), and its overflow-panic references.
#[derive(Debug)]
struct Listing {
    functions: usize,
    signer_functions: usize,
    funclets: usize,
    references: Vec<Reference>,
}

/// Whether a mangled function name is the function `path` names: its identifiers, each with its
/// length first, in order, the last ending the name.
fn is_function(symbol: &str, path: &[&str]) -> bool {
    let mut at = 0;
    for id in path {
        let encoded = format!("{}{id}", id.len());
        match symbol.get(at..).and_then(|rest| rest.find(&encoded)) {
            Some(found) => at += found + encoded.len(),
            None => return false,
        }
    }
    !path.is_empty() && at == symbol.len()
}

/// Judges every target's references against `pins`: the lines to print, and the refusals.
fn judge(listings: &[(Target, Listing)], pins: &[Pin]) -> (Vec<String>, Vec<String>) {
    let (mut lines, mut refusals) = (Vec::new(), Vec::new());
    for (target, listing) in listings {
        let triple = target.triple;
        let before = refusals.len();
        if listing.signer_functions == 0 {
            refusals.push(format!(
                "signer overflow check ({triple}): the assembly holds no function of the signer"
            ));
        }
        let references: Vec<&Reference> = listing.references.iter().collect();
        let seen = judge_places(
            ("signer overflow check", "339"),
            triple,
            &references,
            pins,
            &mut refusals,
        );
        lines.push(format!(
            "xtask: signer overflow check ({triple}, release): {} functions, {} of the signer, {} \
             funclets; {} overflow-panic references{}; {} refused",
            listing.functions,
            listing.signer_functions,
            listing.funclets,
            listing.references.len(),
            if seen.is_empty() {
                String::new()
            } else {
                format!(": {}", seen.join("; "))
            },
            refusals.len() - before
        ));
    }
    (lines, refusals)
}

/// Judges one target's overflow-panic references against `pins`, adding a refusal for each
/// reference whose place cannot be read, each place not pinned or in a function its pin does not
/// list, and each pin not found: the places seen, with their counts. `check` and `item` name the
/// check and its TASKS item in the refusals.
fn judge_places(
    (check, item): (&str, &str),
    triple: &str,
    references: &[&Reference],
    pins: &[Pin],
    refusals: &mut Vec<String>,
) -> Vec<String> {
    let mut places: BTreeMap<(Place, &str), Vec<&str>> = BTreeMap::new();
    for r in references {
        match &r.place {
            Ok(place) => places
                .entry((place.clone(), r.panic.as_str()))
                .or_default()
                .push(&r.function),
            Err(why) => refusals.push(format!(
                "{check} ({triple}): {} in {}, whose place cannot be read: {why}",
                r.panic, r.function
            )),
        }
    }
    let mut seen = Vec::new();
    let pins: Vec<&Pin> = pins
        .iter()
        .filter(|p| p.targets.contains(&triple))
        .collect();
    for ((place, panic), functions) in &places {
        let at = place.shown();
        let Some(pin) = pins.iter().find(|p| place.is(p, panic)) else {
            refusals.push(format!(
                "{check} ({triple}): {panic} at {at}, in {}: not pinned on this target. It checks \
                 a secret-derived value, or a public one whose pin waits for the Founder \
                 session's word (TASKS item {item})",
                functions.join(", ")
            ));
            continue;
        };
        let outside: Vec<&str> = functions
            .iter()
            .copied()
            .filter(|f| {
                !pin.functions.is_empty() && !pin.functions.iter().any(|p| is_function(f, p))
            })
            .collect();
        if outside.is_empty() {
            seen.push(format!("{panic} at {at} x{} (pinned)", functions.len()));
        } else {
            refusals.push(format!(
                "{check} ({triple}): {panic} at {at}, in {}: a function its pin does not list. A \
                 new use of the same code waits for the Founder session's word (TASKS item \
                 {item})",
                outside.join(", ")
            ));
        }
    }
    for p in &pins {
        if !places.keys().any(|(place, panic)| place.is(p, panic)) {
            let pinned = Place {
                library: p.library,
                file: p.file.to_string(),
                line: p.line,
                column: p.column,
            };
            refusals.push(format!(
                "{check} ({triple}): the pinned {} at {} is not in the machine code; the list \
                 must say what is there (TASKS item {item}). Pinned because: {}",
                p.panic,
                pinned.shown(),
                p.why
            ));
        }
    }
    seen
}

/// Reads one target's assembly. Its functions are found by their labels, as TASKS item 347's
/// reading finds them ([`functions_of`]): each overflow-panic reference is filed under the
/// function whose body holds it, so a function with no `.seh_proc` line, a leaf, is named for
/// itself, and an instruction outside every body fails the reading. A COFF funclet's references
/// are filed under its own function, whose pin names it (TASKS item 355, the Founder session's Q1
/// (a)), and funclets are counted apart from functions.
fn read(text: &str, target: &Target, library: &str) -> Result<Listing> {
    let c = functions_of(text, target)?;
    let (mut functions, mut signer_functions, mut funclets) = (0, 0, 0);
    let mut references = Vec::new();
    for (symbol, body) in &c.functions {
        let function = match funclet_parent(symbol) {
            Some(function) => {
                funclets += 1;
                function
            }
            None => {
                functions += 1;
                if symbol.contains("9vnbf_sign") {
                    signer_functions += 1;
                }
                symbol
            }
        };
        for i in body.clone() {
            let Some(instruction) = operation(c.lines[i]) else {
                continue;
            };
            references.extend(panics_at(
                &c.lines,
                &c.labels,
                i,
                instruction,
                function,
                target,
                library,
            ));
        }
    }
    if functions == 0 {
        return Err("the assembly holds no function".into());
    }
    Ok(Listing {
        functions,
        signer_functions,
        funclets,
        references,
    })
}

/// The overflow-panic references of the instruction at `at`, its mnemonic and operands, in
/// `function`: each with its place, or why that cannot be read.
fn panics_at(
    lines: &[&str],
    labels: &BTreeMap<&str, usize>,
    at: usize,
    (mnemonic, operands): (&str, &str),
    function: &str,
    target: &Target,
    library: &str,
) -> Vec<Reference> {
    let mut references = Vec::new();
    for symbol in symbols(operands) {
        if let Some(panic) = overflow_panic(symbol) {
            let place = location(lines, at, target)
                .and_then(|constant| {
                    decode(lines, labels, &constant).ok_or_else(|| {
                        format!("its location constant {constant} is not one ({mnemonic})")
                    })
                })
                .and_then(|place| {
                    let (file, in_library) = normalised(&place.file, library)?;
                    Ok(Place {
                        library: in_library,
                        file,
                        ..place
                    })
                });
            references.push(Reference {
                function: function.to_string(),
                panic,
                place,
            });
        }
    }
    references
}

/// A line without its comment (`#` on x86-64, `;` on aarch64), outside quotes, trimmed.
fn code(line: &str, arch: Arch) -> &str {
    let comment = match arch {
        Arch::X86_64 => '#',
        Arch::Aarch64 => ';',
    };
    let (mut quoted, mut escaped) = (false, false);
    for (at, c) in line.char_indices() {
        if escaped {
            escaped = false;
        } else if quoted && c == '\\' {
            escaped = true;
        } else if c == '"' {
            quoted = !quoted;
        } else if !quoted && c == comment {
            return line[..at].trim();
        }
    }
    line.trim()
}

/// The name a label line defines.
fn label(line: &str) -> Option<&str> {
    let name = line.strip_suffix(':')?;
    (!name.is_empty() && !name.contains(char::is_whitespace) && !name.contains('"')).then_some(name)
}

/// Whether a label marks no block boundary: aarch64's linker-hint labels and the temporaries.
fn is_hint_label(name: &str) -> bool {
    let name = name.strip_prefix('.').unwrap_or(name);
    ["Lloh", "Ltmp"].iter().any(|p| {
        name.strip_prefix(p)
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    })
}

/// An instruction's mnemonic and operands; `None` for a directive, a label or an empty line.
fn instruction(line: &str) -> Option<(&str, &str)> {
    if line.is_empty() || line.starts_with('.') || label(line).is_some() {
        return None;
    }
    let (mnemonic, operands) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
    Some((mnemonic, operands.trim()))
}

/// The symbols an instruction's operands name, without `@` suffixes or Mach-O's `*`.
fn symbols(operands: &str) -> impl Iterator<Item = &str> {
    operands
        .split(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '.' | '@')))
        .map(|t| t.split('@').next().unwrap_or(t))
        .filter(|t| t.starts_with('_') || t.starts_with(".L") || t.starts_with('l'))
}

/// The panic an overflow-panic symbol names, or `None` for any other symbol.
fn overflow_panic(symbol: &str) -> Option<String> {
    const PANIC_CONST: &str = "4core9panicking11panic_const";
    const OVERFLOW_PANIC: &str = "4core3num14overflow_panic";
    if let Some(at) = symbol.find(PANIC_CONST) {
        let (id, _) = identifier(symbol.as_bytes(), at + PANIC_CONST.len())?;
        if id.ends_with("_overflow") || id.ends_with("_by_zero") {
            return Some(id.to_string());
        }
    }
    if let Some(at) = symbol.find(OVERFLOW_PANIC) {
        let id = identifier(symbol.as_bytes(), at + OVERFLOW_PANIC.len()).map_or("?", |(id, _)| id);
        return Some(format!("overflow_panic::{id}"));
    }
    (symbol.contains("overflow") && symbol.contains("panic")).then(|| symbol.to_string())
}

/// A mangled identifier at `at`: its length in decimal, an optional `_`, then that many bytes.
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

/// Whether an instruction ends a block: nothing before it reaches the line after it in order.
fn ends_block(mnemonic: &str, arch: Arch) -> bool {
    match arch {
        Arch::X86_64 => {
            mnemonic.starts_with('j')
                || mnemonic.starts_with("call")
                || mnemonic.starts_with("ret")
                || matches!(mnemonic, "ud2" | "int3" | "hlt")
        }
        Arch::Aarch64 => {
            mnemonic.starts_with("b.")
                || matches!(
                    mnemonic,
                    "b" | "bl" | "br" | "blr" | "ret" | "cbz" | "cbnz" | "tbz" | "tbnz" | "brk"
                )
        }
    }
}

/// The operands of an instruction, split at the commas outside brackets.
fn operand_list(operands: &str) -> Vec<&str> {
    let (mut list, mut depth, mut start) = (Vec::new(), 0i32, 0);
    for (at, c) in operands.char_indices() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                list.push(operands[start..at].trim());
                start = at + 1;
            }
            _ => {}
        }
    }
    list.push(operands[start..].trim());
    list
}

/// Whether an instruction writes the target's first-argument register.
fn writes_first_argument(mnemonic: &str, operands: &str, target: &Target) -> bool {
    let list = operand_list(operands);
    let names = target.first_argument;
    match target.arch {
        Arch::X86_64 => list.last().is_some_and(|d| names.contains(d)),
        Arch::Aarch64 => {
            let no_write = mnemonic.starts_with("st")
                || matches!(mnemonic, "cmp" | "cmn" | "tst" | "ccmp" | "ccmn" | "prfm");
            !no_write && list.first().is_some_and(|d| names.contains(d))
        }
    }
}

/// The location constant the call at `at` is given: the first write to its first argument,
/// looking back through the call's block, must be that constant's address.
fn location(lines: &[&str], at: usize, target: &Target) -> std::result::Result<String, String> {
    let arch = target.arch;
    let mut found: Option<String> = None;
    let mut page: Option<String> = None;
    for line in lines[..at].iter().rev() {
        if let Some(name) = any_label(line) {
            if is_hint_label(name) {
                continue;
            }
            break;
        }
        let Some((mnemonic, operands)) = instruction(line) else {
            continue;
        };
        if ends_block(mnemonic, arch) {
            break;
        }
        if !writes_first_argument(mnemonic, operands, target) {
            continue;
        }
        let list = operand_list(operands);
        match arch {
            Arch::X86_64 => {
                let constant = (mnemonic == "leaq")
                    .then(|| list.first().and_then(|s| s.strip_suffix("(%rip)")))
                    .flatten();
                match (constant, &found) {
                    (Some(c), None) => found = Some(c.to_string()),
                    (Some(_), Some(_)) => return Err("two locations are loaded".into()),
                    (None, None) => {
                        return Err(format!("its first argument is set by `{line}`"));
                    }
                    (None, Some(_)) => break,
                }
            }
            Arch::Aarch64 => {
                let add = (mnemonic == "add" && list.get(1) == Some(&"x0"))
                    .then(|| list.get(2).and_then(|s| s.strip_suffix("@PAGEOFF")))
                    .flatten();
                let adrp = (mnemonic == "adrp")
                    .then(|| list.get(1).and_then(|s| s.strip_suffix("@PAGE")))
                    .flatten();
                match (add, adrp, &found, &page) {
                    (Some(c), _, None, _) => found = Some(c.to_string()),
                    (_, Some(c), Some(_), None) => page = Some(c.to_string()),
                    (Some(_), _, Some(_), _) | (_, Some(_), _, Some(_)) => {
                        return Err("two locations are loaded".into());
                    }
                    (None, None, None, _) => {
                        return Err(format!("its first argument is set by `{line}`"));
                    }
                    _ => break,
                }
            }
        }
    }
    let constant = found.ok_or("no location is loaded in its block")?;
    if arch == Arch::Aarch64 && page.as_deref() != Some(constant.as_str()) {
        return Err(format!("{constant}'s page is not loaded in its block"));
    }
    if constant.contains('+') || constant.contains('-') {
        return Err(format!("{constant} is an offset into a constant"));
    }
    Ok(constant)
}

/// One item of a constant's data: a byte, or a pointer-sized reference to a symbol.
#[derive(Debug, PartialEq, Eq)]
enum Datum {
    Byte(u8),
    Symbol(String),
}

/// The data after `name`'s label, up to the next label.
fn data(lines: &[&str], labels: &BTreeMap<&str, usize>, name: &str) -> Option<Vec<Datum>> {
    let start = *labels.get(name)?;
    let mut out = Vec::new();
    for line in &lines[start + 1..] {
        if label(line).is_some() {
            break;
        }
        let (directive, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        let rest = rest.trim();
        let width = match directive {
            ".byte" => 1,
            ".short" | ".2byte" | ".hword" => 2,
            ".long" | ".4byte" | ".int" | ".word" => 4,
            ".quad" | ".8byte" | ".xword" => 8,
            ".ascii" | ".asciz" | ".string" => {
                out.extend(string(rest)?.into_iter().map(Datum::Byte));
                if directive != ".ascii" {
                    out.push(Datum::Byte(0));
                }
                continue;
            }
            ".zero" | ".space" | ".skip" => {
                let n: usize = rest.split(',').next()?.trim().parse().ok()?;
                out.extend(std::iter::repeat_with(|| Datum::Byte(0)).take(n));
                continue;
            }
            _ => continue,
        };
        for value in rest.split(',').map(str::trim) {
            match number(value) {
                Some(v) => out.extend(v.to_le_bytes()[..width].iter().map(|b| Datum::Byte(*b))),
                None if width == 8 => out.push(Datum::Symbol(value.to_string())),
                None => return None,
            }
        }
    }
    Some(out)
}

/// A number as the assembler writes it: decimal, `0x` hexadecimal, or negative.
fn number(text: &str) -> Option<u64> {
    if let Some(hex) = text.strip_prefix("0x") {
        return u64::from_str_radix(hex, 16).ok();
    }
    if let Some(negative) = text.strip_prefix('-') {
        return negative.parse::<u64>().ok().map(u64::wrapping_neg);
    }
    text.parse().ok()
}

/// The bytes of a quoted assembler string, with its escapes.
fn string(quoted: &str) -> Option<Vec<u8>> {
    let inner = quoted.strip_prefix('"')?.strip_suffix('"')?;
    let bytes = inner.as_bytes();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < bytes.len() {
        if bytes[i] != b'\\' {
            out.push(bytes[i]);
            i += 1;
            continue;
        }
        let next = *bytes.get(i + 1)?;
        if next.is_ascii_digit() {
            let digits = bytes[i + 1..]
                .iter()
                .take(3)
                .take_while(|b| (b'0'..=b'7').contains(b))
                .count();
            let text = std::str::from_utf8(&bytes[i + 1..i + 1 + digits]).ok()?;
            out.push(u8::try_from(u16::from_str_radix(text, 8).ok()?).ok()?);
            i += 1 + digits;
            continue;
        }
        out.push(match next {
            b'n' => b'\n',
            b't' => b'\t',
            b'r' => b'\r',
            b'b' => 8,
            b'f' => 12,
            other => other,
        });
        i += 2;
    }
    Some(out)
}

/// A `core::panic::Location` at `constant`: the file name's address, its length, the line and the
/// column, all little-endian.
fn decode(lines: &[&str], labels: &BTreeMap<&str, usize>, constant: &str) -> Option<Place> {
    let items = data(lines, labels, constant)?;
    let Some(Datum::Symbol(file)) = items.first() else {
        return None;
    };
    let rest: Vec<u8> = items[1..]
        .iter()
        .map(|d| match d {
            Datum::Byte(b) => Some(*b),
            Datum::Symbol(_) => None,
        })
        .collect::<Option<_>>()?;
    let fields = rest.get(..16)?;
    let len = usize::try_from(u64::from_le_bytes(fields[..8].try_into().ok()?)).ok()?;
    let line = u32::from_le_bytes(fields[8..12].try_into().ok()?);
    let column = u32::from_le_bytes(fields[12..16].try_into().ok()?);
    let name: Vec<u8> = data(lines, labels, file)?
        .into_iter()
        .map(|d| match d {
            Datum::Byte(b) => Some(b),
            Datum::Symbol(_) => None,
        })
        .collect::<Option<_>>()?;
    let file = String::from_utf8(name.get(..len)?.to_vec()).ok()?;
    Some(Place {
        library: false,
        file,
        line,
        column,
    })
}

/// A file name as a pin names it. A file of the standard library is named from `library/` on,
/// once one of the two prefixes the check can name is stripped from the string as the location
/// gives it: `library`, the pinned toolchain's own `rust-src` library directory, or
/// `/rustc/<40 hexadecimal digits>/library/`. Only then are its separators made `/`. The
/// repository's files, which rustc names relative to the workspace, are kept as they are. Any
/// other absolute path is refused, so no file of another place can match a pin of the standard
/// library's, and nothing of a host path is printed.
fn normalised(file: &str, library: &str) -> std::result::Result<(String, bool), String> {
    let rest = file.strip_prefix(library).or_else(|| {
        let (commit, path) = file.strip_prefix("/rustc/")?.split_once('/')?;
        let commit_named = commit.len() == 40 && commit.bytes().all(|b| b.is_ascii_hexdigit());
        if commit_named {
            path.strip_prefix("library/")
        } else {
            None
        }
    });
    if let Some(rest) = rest {
        return Ok((rest.replace('\\', "/"), true));
    }
    let absolute =
        file.starts_with('/') || file.starts_with('\\') || file.as_bytes().get(1) == Some(&b':');
    if absolute {
        return Err(
            "its file is an absolute path under neither the pinned toolchain's library \
                    nor `/rustc/<commit>/library/`"
                .into(),
        );
    }
    Ok((file.to_string(), false))
}

// ------------------------------------------------------------------ TASKS item 347
//
// SF-40 (role 16): the hashing the signer runs on its secrets is `intuence-crypto`'s, and it is
// read by the same criteria as the signer's own code. On each target:
// - every reference the signer's release code makes to a function of `intuence-crypto` is a
//   call, which [`CALLS`] must classify, secret-taking or public-only;
// - `intuence-crypto`'s own release assembly, emitted like the signer's into a target directory
//   of its own, is read from each secret-taking call through the crate's own references, to
//   every function of that assembly they reach;
// - a function of `intuence-crypto` compiled into the signer's own code is read too;
// - in every function read, an overflow panic needs a pin of [`HASHING_PINNED`] (as in TASKS
//   item 339), the conditional branches are counted and must equal [`KEPT`]'s count either way,
//   and a call or jump through a register must go to a symbol the function loads from the GOT.
//
// Functions are named by their v0 paths without crate disambiguators ([`demangle`]), so one
// function has one name on every target and from one build to the next.

/// The crate whose hashing the signer runs on its secrets (TASKS item 347).
const CRYPTO: &str = "intuence-crypto";

/// That crate's name, as a crate root gives it in a symbol.
const CRYPTO_CRATE: &str = "intuence_crypto";

/// Whether a call into `intuence-crypto` is given a secret.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    /// It is given a secret, or a state derived from one: it is read, with every function of
    /// `intuence-crypto`'s code it reaches.
    Secret,
    /// It is given public values only, so it is not read on its own account. A function it
    /// shares with a secret-taking call is read anyway.
    Public,
}

/// A function of `intuence-crypto` the signer's release code calls, by its path as [`demangle`]
/// writes it, with its class and why.
#[derive(Debug)]
struct Call {
    path: &'static str,
    class: Class,
    why: &'static str,
}

/// Every call the signer's release code makes into `intuence-crypto`, on every target. A call not
/// listed fails the check, and so does one listed but not made: a new call, or a change of one's
/// class, needs the Founder session's word (TASKS item 347).
const CALLS: &[Call] = &[
    Call {
        path: "<intuence_crypto::sha512::Sha512>::digest",
        class: Class::Secret,
        why: "the Ed25519 signer hashes its secret seed with it",
    },
    Call {
        path: "<intuence_crypto::sha512::Sha512>::update",
        class: Class::Secret,
        why: "it absorbs the Ed25519 nonce's secret prefix",
    },
    Call {
        path: "<intuence_crypto::sha512::Sha512>::finalize",
        class: Class::Secret,
        why: "its state comes from that prefix",
    },
    Call {
        path: "<intuence_crypto::sha3::Shake256>::update",
        class: Class::Secret,
        why: "it absorbs ML-DSA's secret seed ξ, its secret K, ρ′ and ρ″",
    },
    Call {
        path: "<intuence_crypto::sha3::Shake256>::finalize_xof",
        class: Class::Secret,
        why: "its state comes from those",
    },
    Call {
        path: "<intuence_crypto::sha3::ShakeReader>::squeeze",
        class: Class::Secret,
        why: "it squeezes the secret states above, as well as public ones",
    },
    Call {
        path: "<intuence_crypto::sha3::Shake128>::update",
        class: Class::Public,
        why: "it absorbs only ρ, which is part of the public key, and a row and column index, to \
              expand the public matrix",
    },
    Call {
        path: "<intuence_crypto::sha3::Shake128>::finalize_xof",
        class: Class::Public,
        why: "its state comes only from those",
    },
];

/// A function read, and its conditional-branch count kept on each target of [`TARGETS`], in
/// that order: `None` where it is not read.
#[derive(Debug)]
struct Kept {
    function: &'static str,
    branches: [Option<usize>; TARGETS.len()],
}

/// The functions read and their counts. A count that differs, a function read with no count
/// kept, and a count kept for a function not read all fail the check; each needs the Founder
/// session's word (TASKS item 347). The counts follow the toolchain: a Rust upgrade (CLAUDE.md
/// §15) reads them again.
///
/// These are the counts of 2026-12-13, ruled by the Founder session (owner item 440). Every
/// branch in them compares a length, a buffer's position, a block or round counter, the rate or
/// the output length. SHAKE256's update has no row: on every target its symbol is an alias of
/// SHA3-256's update, whose row this is, and if the two stop being merged, SHAKE256's update is
/// read with no count kept and SHA3-256's count is kept for a function not read, so the check
/// fails until the Founder session rules again.
const KEPT: &[Kept] = &[
    Kept {
        function: "<intuence_crypto::block::BlockBuffer::<136>>::update::<<intuence_crypto::sha3::Sponge::<136>>::update::{closure#0}>",
        branches: [Some(7), Some(7), Some(7)],
    },
    Kept {
        function: "<intuence_crypto::sha3::Sha3_256>::update",
        branches: [Some(0), Some(0), Some(0)],
    },
    Kept {
        function: "<intuence_crypto::sha3::Shake256>::finalize_xof",
        branches: [Some(0), Some(0), Some(0)],
    },
    Kept {
        function: "<intuence_crypto::sha3::ShakeReader>::squeeze",
        branches: [Some(10), Some(12), Some(12)],
    },
    Kept {
        function: "<intuence_crypto::sha3::Sponge::<136>>::finish",
        branches: [Some(2), Some(2), Some(2)],
    },
    Kept {
        function: "<intuence_crypto::sha512::Sha512>::digest",
        branches: [Some(3), Some(3), Some(3)],
    },
    Kept {
        function: "<intuence_crypto::sha512::Sha512>::finalize",
        branches: [Some(3), Some(3), Some(3)],
    },
    Kept {
        function: "<intuence_crypto::sha512::Sha512>::update",
        branches: [Some(7), Some(7), Some(7)],
    },
    Kept {
        function: "intuence_crypto::keccak::keccak_f1600",
        branches: [Some(1), Some(1), Some(1)],
    },
    Kept {
        function: "intuence_crypto::sha512::compress",
        branches: [Some(2), Some(2), Some(2)],
    },
];

/// The overflow places allowed in the hashing code read, as [`PINNED`] for the signer's own.
const HASHING_PINNED: &[Pin] = &[];

/// A v0 symbol's path, as this check writes it, and the crate the path is rooted in.
///
/// The path is written as the rustc book recommends, with these choices of the check's own:
/// crate roots without their disambiguators, an impl's own disambiguator dropped, generic
/// arguments always after `::`, a closure as `{closure#N}`, and integer constants in decimal.
#[derive(Debug, PartialEq, Eq)]
struct Name {
    path: String,
    krate: String,
}

/// Reads a v0 symbol, `_R…` or Mach-O's `__R…`, by the grammar of the rustc book's "v0 Symbol
/// Format" (read 2026-12-13). `None` for any other symbol, and for what this reading does not
/// cover: an encoding version, a Punycode identifier, a tag it does not know, a constant that
/// is not an integer, a `bool` or a `char`, and nesting deeper than [`NESTING`]. A vendor suffix
/// (`.…` or `$…`) is dropped. The instantiating crate is read and not written.
fn demangle(symbol: &str) -> Option<Name> {
    let symbol = match symbol.strip_prefix('_') {
        Some(rest) if rest.starts_with("_R") => rest,
        _ => symbol,
    };
    let mut d = Demangler {
        s: symbol.strip_prefix("_R")?.as_bytes(),
        at: 0,
        depth: 0,
    };
    if d.peek()?.is_ascii_digit() {
        return None;
    }
    let (path, krate) = d.path()?;
    if !d.ended() {
        d.path()?;
    }
    d.ended().then_some(Name { path, krate })
}

/// How deep [`demangle`] follows nested paths, types and back references.
const NESTING: usize = 64;

/// [`demangle`]'s state: the symbol after `_R`, where it reads, and how deep.
struct Demangler<'a> {
    s: &'a [u8],
    at: usize,
    depth: usize,
}

impl Demangler<'_> {
    fn peek(&self) -> Option<u8> {
        self.s.get(self.at).copied()
    }

    fn next(&mut self) -> Option<u8> {
        let b = self.peek()?;
        self.at += 1;
        Some(b)
    }

    fn eat(&mut self, b: u8) -> bool {
        let found = self.peek() == Some(b);
        if found {
            self.at += 1;
        }
        found
    }

    /// Whether the name ends here, or a vendor suffix starts.
    fn ended(&self) -> bool {
        matches!(self.peek(), None | Some(b'.' | b'$'))
    }

    /// Runs `read` one level deeper, refusing past [`NESTING`].
    fn nested<T>(&mut self, read: impl FnOnce(&mut Self) -> Option<T>) -> Option<T> {
        if self.depth >= NESTING {
            return None;
        }
        self.depth += 1;
        let out = read(self);
        self.depth -= 1;
        out
    }

    /// A base-62 number: `_` is 0; otherwise its digits, then `_`, are the value less 1.
    fn base62(&mut self) -> Option<u64> {
        if self.eat(b'_') {
            return Some(0);
        }
        let mut n: u64 = 0;
        loop {
            let digit = match self.next()? {
                b @ b'0'..=b'9' => b - b'0',
                b @ b'a'..=b'z' => b - b'a' + 10,
                b @ b'A'..=b'Z' => b - b'A' + 36,
                b'_' => return n.checked_add(1),
                _ => return None,
            };
            n = n.checked_mul(62)?.checked_add(u64::from(digit))?;
        }
    }

    /// An optional disambiguator, `s` and a base-62 number: its value, or 0.
    fn disambiguator(&mut self) -> Option<u64> {
        if self.eat(b's') {
            self.base62()?.checked_add(1)
        } else {
            Some(0)
        }
    }

    /// A decimal number: `0` alone, or digits with no leading zero.
    fn decimal(&mut self) -> Option<usize> {
        let first = self.next().filter(u8::is_ascii_digit)?;
        let mut n = usize::from(first - b'0');
        if n == 0 {
            return Some(0);
        }
        while let Some(b) = self.peek().filter(u8::is_ascii_digit) {
            self.at += 1;
            n = n.checked_mul(10)?.checked_add(usize::from(b - b'0'))?;
        }
        Some(n)
    }

    /// An undisambiguated identifier: its length, the `_` that may follow it, and its bytes.
    fn identifier(&mut self) -> Option<String> {
        if self.peek() == Some(b'u') {
            return None;
        }
        let len = self.decimal()?;
        self.eat(b'_');
        let bytes = self.s.get(self.at..self.at.checked_add(len)?)?;
        self.at += len;
        Some(std::str::from_utf8(bytes).ok()?.to_string())
    }

    /// A back reference, its `B` read: `read` at the place it names, which must come before it.
    fn backref<T>(&mut self, read: impl FnOnce(&mut Self) -> Option<T>) -> Option<T> {
        let tag = self.at.checked_sub(1)?;
        let to = usize::try_from(self.base62()?).ok()?;
        if to >= tag {
            return None;
        }
        let after = self.at;
        self.at = to;
        let out = self.nested(read);
        self.at = after;
        out
    }

    /// A path, and the crate it is rooted in: for an impl, the impl's parent's; for a trait
    /// definition, the trait's.
    fn path(&mut self) -> Option<(String, String)> {
        self.nested(|d| match d.next()? {
            b'C' => {
                d.disambiguator()?;
                let name = d.identifier()?;
                Some((name.clone(), name))
            }
            b'M' => {
                d.disambiguator()?;
                let (_, krate) = d.path()?;
                Some((format!("<{}>", d.ty()?), krate))
            }
            b'X' => {
                d.disambiguator()?;
                let (_, krate) = d.path()?;
                let ty = d.ty()?;
                let (trait_path, _) = d.path()?;
                Some((format!("<{ty} as {trait_path}>"), krate))
            }
            b'Y' => {
                let ty = d.ty()?;
                let (trait_path, krate) = d.path()?;
                Some((format!("<{ty} as {trait_path}>"), krate))
            }
            b'N' => {
                let namespace = d.next().filter(u8::is_ascii_alphabetic)?;
                let (parent, krate) = d.path()?;
                let number = d.disambiguator()?;
                let name = d.identifier()?;
                let path = if namespace.is_ascii_uppercase() {
                    let kind = match namespace {
                        b'C' => "closure".to_string(),
                        b'S' => "shim".to_string(),
                        other => char::from(other).to_string(),
                    };
                    let named = if name.is_empty() {
                        String::new()
                    } else {
                        format!(":{name}")
                    };
                    format!("{parent}::{{{kind}{named}#{number}}}")
                } else if name.is_empty() {
                    parent
                } else {
                    format!("{parent}::{name}")
                };
                Some((path, krate))
            }
            b'I' => {
                let (parent, krate) = d.path()?;
                let mut args = Vec::new();
                while !d.eat(b'E') {
                    args.push(d.generic_arg()?);
                }
                Some((format!("{parent}::<{}>", args.join(", ")), krate))
            }
            b'B' => d.backref(Self::path),
            _ => None,
        })
    }

    /// A generic argument: a lifetime, a type, or `K` and a constant.
    fn generic_arg(&mut self) -> Option<String> {
        if self.eat(b'L') {
            return self.lifetime();
        }
        if self.eat(b'K') {
            return self.constant();
        }
        self.ty()
    }

    /// A lifetime's index, its `L` read: `'_` for 0, the erased one.
    fn lifetime(&mut self) -> Option<String> {
        let index = self.base62()?;
        Some(if index == 0 {
            "'_".to_string()
        } else {
            format!("'{index}")
        })
    }

    /// A type.
    fn ty(&mut self) -> Option<String> {
        self.nested(|d| {
            let tag = d.peek()?;
            if matches!(tag, b'C' | b'M' | b'X' | b'Y' | b'N' | b'I') {
                return Some(d.path()?.0);
            }
            d.at += 1;
            Some(match tag {
                b'B' => d.backref(Self::ty)?,
                b'A' => {
                    let element = d.ty()?;
                    format!("[{element}; {}]", d.constant()?)
                }
                b'S' => format!("[{}]", d.ty()?),
                b'T' => {
                    let mut types = Vec::new();
                    while !d.eat(b'E') {
                        types.push(d.ty()?);
                    }
                    match types.as_slice() {
                        [one] => format!("({one},)"),
                        _ => format!("({})", types.join(", ")),
                    }
                }
                b'R' | b'Q' => {
                    let lifetime = if d.eat(b'L') {
                        format!("{} ", d.lifetime()?)
                    } else {
                        String::new()
                    };
                    let mutable = if tag == b'Q' { "mut " } else { "" };
                    format!("&{lifetime}{mutable}{}", d.ty()?)
                }
                b'P' => format!("*const {}", d.ty()?),
                b'O' => format!("*mut {}", d.ty()?),
                b'F' => d.fn_sig()?,
                b'D' => d.dyn_bounds()?,
                basic => basic_type(basic)?.to_string(),
            })
        })
    }

    /// A function pointer's signature, its `F` read.
    fn fn_sig(&mut self) -> Option<String> {
        if self.eat(b'G') {
            self.base62()?;
        }
        let safety = if self.eat(b'U') { "unsafe " } else { "" };
        let abi = if !self.eat(b'K') {
            String::new()
        } else if self.eat(b'C') {
            "extern \"C\" ".to_string()
        } else {
            format!("extern \"{}\" ", self.identifier()?.replace('_', "-"))
        };
        let mut inputs = Vec::new();
        while !self.eat(b'E') {
            inputs.push(self.ty()?);
        }
        let output = self.ty()?;
        let output = if output == "()" {
            String::new()
        } else {
            format!(" -> {output}")
        };
        Some(format!("{safety}{abi}fn({}){output}", inputs.join(", ")))
    }

    /// A trait object's bounds and lifetime, its `D` read.
    fn dyn_bounds(&mut self) -> Option<String> {
        if self.eat(b'G') {
            self.base62()?;
        }
        let mut bounds = Vec::new();
        while !self.eat(b'E') {
            let (mut bound, _) = self.path()?;
            let mut bindings = Vec::new();
            while self.eat(b'p') {
                let name = self.identifier()?;
                let value = if self.eat(b'K') {
                    self.constant()?
                } else {
                    self.ty()?
                };
                bindings.push(format!("{name} = {value}"));
            }
            if !bindings.is_empty() {
                bound = format!("{bound}<{}>", bindings.join(", "));
            }
            bounds.push(bound);
        }
        if !self.eat(b'L') {
            return None;
        }
        self.lifetime()?;
        Some(format!("dyn {}", bounds.join(" + ")))
    }

    /// A constant: `p`, a back reference, or a basic type and its value in hexadecimal.
    fn constant(&mut self) -> Option<String> {
        self.nested(|d| {
            let tag = d.next()?;
            match tag {
                b'p' => return Some("_".to_string()),
                b'B' => return d.backref(Self::constant),
                b'a' | b'b' | b'c' | b'h' | b'i' | b'j' | b'l' | b'm' | b'n' | b'o' | b's'
                | b't' | b'x' | b'y' => {}
                _ => return None,
            }
            let negative = d.eat(b'n');
            let mut value: u128 = 0;
            loop {
                let digit = match d.next()? {
                    b @ b'0'..=b'9' => b - b'0',
                    b @ b'a'..=b'f' => b - b'a' + 10,
                    b'_' => break,
                    _ => return None,
                };
                value = value.checked_mul(16)?.checked_add(u128::from(digit))?;
            }
            Some(match tag {
                b'b' => match (negative, value) {
                    (false, 0) => "false".to_string(),
                    (false, 1) => "true".to_string(),
                    _ => return None,
                },
                b'c' if negative => return None,
                b'c' => format!("{:?}", char::from_u32(u32::try_from(value).ok()?)?),
                _ if negative => format!("-{value}"),
                _ => value.to_string(),
            })
        })
    }
}

/// A basic type's name, by its letter.
fn basic_type(letter: u8) -> Option<&'static str> {
    Some(match letter {
        b'a' => "i8",
        b'b' => "bool",
        b'c' => "char",
        b'd' => "f64",
        b'e' => "str",
        b'f' => "f32",
        b'h' => "u8",
        b'i' => "isize",
        b'j' => "usize",
        b'l' => "i32",
        b'm' => "u32",
        b'n' => "i128",
        b'o' => "u128",
        b's' => "i16",
        b't' => "u16",
        b'u' => "()",
        b'v' => "...",
        b'x' => "i64",
        b'y' => "u64",
        b'z' => "!",
        b'p' => "_",
        _ => return None,
    })
}

/// Whether a target's assembly is Mach-O's.
fn mach_o(target: &Target) -> bool {
    target.triple.contains("-apple-")
}

/// Whether `name` is one of the assembler's own labels, not a symbol: `.L…` in ELF and COFF,
/// `L…` and `l…` in Mach-O.
fn is_local(name: &str, target: &Target) -> bool {
    name.starts_with(".L") || (mach_o(target) && (name.starts_with('L') || name.starts_with('l')))
}

/// Whether a directive changes the section: `Some(true)` to a text section, `Some(false)` to
/// another. The forms that switch back to an earlier section are another, so no instruction
/// after them is taken for part of a function.
fn section(line: &str) -> Option<bool> {
    let (directive, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
    match directive {
        ".text" => Some(true),
        ".section" => {
            let mut parts = rest.split(',').map(|p| p.trim().trim_matches('"'));
            let name = parts.next().unwrap_or("");
            Some(
                name == ".text"
                    || name.starts_with(".text.")
                    || (name == "__TEXT" && parts.next() == Some("__text")),
            )
        }
        ".data" | ".bss" | ".seh_handlerdata" => Some(false),
        _ => None,
    }
}

/// A section directive the reader refuses outright (TASKS item 355, SF-43), with the reason:
/// `.pushsection`, `.popsection`, `.previous` and `.subsection`, which can enter or return to a
/// text section the reader would not know; and a `.section` its flags mark executable under a
/// name [`section`] does not read as text. Such a section is neither read as text, which would
/// accept and judge instructions there, nor let pass.
fn refused_switch(line: &str, target: &Target) -> Option<&'static str> {
    let (directive, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
    match directive {
        ".pushsection" | ".popsection" | ".previous" | ".subsection" => {
            Some("a section directive the reader does not follow")
        }
        ".section" if section(line) == Some(false) && executable(rest, target) => {
            Some("a section executable by its flags but not named as text")
        }
        _ => None,
    }
}

/// Whether a `.section`'s operands mark it executable: an `x` in ELF's or COFF's quoted flags, or
/// Mach-O's `pure_instructions` or `some_instructions` attribute.
fn executable(operands: &str, target: &Target) -> bool {
    let parts: Vec<&str> = operands.split(',').map(str::trim).collect();
    if mach_o(target) {
        parts
            .iter()
            .skip(2)
            .flat_map(|p| p.split('+'))
            .any(|a| matches!(a.trim(), "pure_instructions" | "some_instructions"))
    } else {
        parts
            .get(1)
            .is_some_and(|flags| flags.starts_with('"') && flags.contains('x'))
    }
}

/// An assignment line, `name = value` or `.set name, value`: the name and the value.
fn assignment(line: &str) -> Option<(&str, &str)> {
    let (name, value) = match line.strip_prefix(".set") {
        Some(rest) => rest.split_once(',')?,
        None => line.split_once('=')?,
    };
    let name = name.trim();
    (!name.is_empty() && !name.contains(char::is_whitespace)).then_some((name, value.trim()))
}

/// An alias, an assignment of one symbol to another: the two names.
fn alias(line: &str) -> Option<(&str, &str)> {
    let (name, symbol) = assignment(line)?;
    let plain = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'$'))
    };
    (plain(name) && plain(symbol)).then_some((name, symbol))
}

/// The operands of a data directive that can name a symbol.
fn data_operands(line: &str) -> Option<&str> {
    let (directive, rest) = line.split_once(char::is_whitespace)?;
    matches!(
        directive,
        ".quad" | ".xword" | ".8byte" | ".long" | ".4byte" | ".word" | ".int"
    )
    .then_some(rest)
}

/// The symbols named in an instruction's or a data directive's operands: on x86-64 every bare
/// name (a register has `%`), on aarch64 every name with Mach-O's `_` prefix; each without its
/// relocation suffix (`@PLT`, `@GOTPCREL`, `@PAGEOFF` and the like, all capitals), and none of
/// the assembler's own labels.
fn names<'a>(operands: &'a str, target: &Target) -> Vec<&'a str> {
    let part = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'$' | b'@');
    let bytes = operands.as_bytes();
    let mut out = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let after = at.checked_sub(1).and_then(|i| bytes.get(i)).copied();
        let starts = (bytes[at].is_ascii_alphabetic() || matches!(bytes[at], b'_' | b'.'))
            && !after.is_some_and(|b| part(b) || b == b'%');
        if !starts {
            at += 1;
            continue;
        }
        let end = bytes[at..]
            .iter()
            .position(|b| !part(*b))
            .map_or(bytes.len(), |n| at + n);
        let token = &operands[at..end];
        let token = match token.rsplit_once('@') {
            Some((name, suffix))
                if suffix.starts_with(|c: char| c.is_ascii_uppercase())
                    && suffix
                        .bytes()
                        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit()) =>
            {
                name
            }
            _ => token,
        };
        let symbol = match target.arch {
            Arch::X86_64 => !is_local(token, target),
            Arch::Aarch64 => token.starts_with('_'),
        };
        if symbol && !token.is_empty() {
            out.push(token);
        }
        at = end;
    }
    out
}

/// An instruction's mnemonic and operands, as [`instruction`] gives them, but never an assignment
/// line's, which [`instruction`] would take for one.
fn operation(line: &str) -> Option<(&str, &str)> {
    instruction(line).filter(|_| assignment(line).is_none())
}

/// Whether a mnemonic is a conditional branch: on x86-64 every `j…` but `jmp`; on aarch64
/// `b.<cc>`, `bc.<cc>`, `cbz`, `cbnz`, `tbz` and `tbnz`.
fn is_conditional(mnemonic: &str, arch: Arch) -> bool {
    match arch {
        Arch::X86_64 => mnemonic.starts_with('j') && !mnemonic.starts_with("jmp"),
        Arch::Aarch64 => {
            mnemonic.starts_with("b.")
                || mnemonic.starts_with("bc.")
                || matches!(mnemonic, "cbz" | "cbnz" | "tbz" | "tbnz")
        }
    }
}

/// An assembly's functions and aliases.
struct Code<'a> {
    lines: Vec<&'a str>,
    labels: BTreeMap<&'a str, usize>,
    /// Each function's symbol, and its body's lines.
    functions: Vec<(&'a str, Range<usize>)>,
    /// Each alias, and the symbol it names.
    aliases: Vec<(&'a str, &'a str)>,
}

/// A label line's name: [`label`]'s, or a quoted one's (`"name":`), as COFF writes a funclet,
/// the code that unwinding runs for a function (`"?dtor$N@?0?<function>@4HA"`).
fn any_label(line: &str) -> Option<&str> {
    label(line).or_else(|| {
        line.strip_prefix('"')?
            .strip_suffix("\":")
            .filter(|name| !name.is_empty() && !name.contains('"'))
    })
}

/// The directives that may stand inside a function's body, each with the triples on which the real
/// listings hold it there (TASKS item 355, SF-43). Inside an open function, any other directive ends
/// it, so an instruction after it and before the next label belongs to no function and is refused:
/// the list fails closed, where a list of what ends a function would miss the next spelling, as it
/// missed Mach-O's shorthand section switches (`.const`, `.cstring` and the like).
///
/// Taken on 2026-12-14 by a script from the signer's and `intuence-crypto`'s release assembly on the
/// three host triples, as `check` emits them: every directive that stands in a body before its last
/// instruction. They are frame and unwind information and alignment, and none moves the location.
/// The directives found only after a body's last instruction (`.cfi_endproc`, `.seh_endproc`, `.size`,
/// `.loh`, `.type`, `.globl`, `.def`, `.scl`, `.endef`) are not listed: they may end the function, as
/// nothing of it follows them, and are on [`BETWEEN_DIRECTIVES`]. A compiler that writes a new directive inside a function makes the
/// check refuse, visibly, until the directive is judged and listed (CLAUDE.md §15). Membership is by
/// name; the triples record where each was seen.
const IN_BODY_DIRECTIVES: &[(&str, &[&str])] = &[
    (".cfi_adjust_cfa_offset", &["x86_64-unknown-linux-gnu"]),
    (".cfi_def_cfa", &["aarch64-apple-darwin"]),
    (
        ".cfi_def_cfa_offset",
        &["aarch64-apple-darwin", "x86_64-unknown-linux-gnu"],
    ),
    (".cfi_def_cfa_register", &["x86_64-unknown-linux-gnu"]),
    (
        ".cfi_lsda",
        &["aarch64-apple-darwin", "x86_64-unknown-linux-gnu"],
    ),
    (
        ".cfi_offset",
        &["aarch64-apple-darwin", "x86_64-unknown-linux-gnu"],
    ),
    (
        ".cfi_personality",
        &["aarch64-apple-darwin", "x86_64-unknown-linux-gnu"],
    ),
    (".cfi_remember_state", &["aarch64-apple-darwin"]),
    (
        ".cfi_restore",
        &["aarch64-apple-darwin", "x86_64-unknown-linux-gnu"],
    ),
    (".cfi_restore_state", &["aarch64-apple-darwin"]),
    (".cfi_same_value", &["aarch64-apple-darwin"]),
    (
        ".cfi_startproc",
        &["aarch64-apple-darwin", "x86_64-unknown-linux-gnu"],
    ),
    (".p2align", ALL),
    (".seh_endepilogue", &["x86_64-pc-windows-msvc"]),
    (".seh_endprologue", &["x86_64-pc-windows-msvc"]),
    (".seh_handler", &["x86_64-pc-windows-msvc"]),
    (".seh_proc", &["x86_64-pc-windows-msvc"]),
    (".seh_pushreg", &["x86_64-pc-windows-msvc"]),
    (".seh_savexmm", &["x86_64-pc-windows-msvc"]),
    (".seh_setframe", &["x86_64-pc-windows-msvc"]),
    (".seh_stackalloc", &["x86_64-pc-windows-msvc"]),
    (".seh_startepilogue", &["x86_64-pc-windows-msvc"]),
];

/// Whether a directive line keeps the open function open: one of [`IN_BODY_DIRECTIVES`].
fn keeps_function_open(line: &str) -> bool {
    let name = line.split(char::is_whitespace).next().unwrap_or(line);
    IN_BODY_DIRECTIVES
        .iter()
        .any(|(directive, _)| *directive == name)
}

/// The directives that may stand in a text section outside a function's body, beyond
/// [`IN_BODY_DIRECTIVES`], each with the triples on which the real listings hold them there
/// (TASKS item 355, SF-43). Inside a body, each ends the open function. In a text section, a
/// directive on neither list is refused wherever it stands, so a call written as data there
/// (`.byte`, `.long`, `.inst` and the like) is refused, not left unseen.
///
/// Taken on 2026-12-14 by a script from the same six listings as [`IN_BODY_DIRECTIVES`]: every
/// directive in a text section outside a body, the reading starting in a text section as every
/// assembler does. None carries bytes. `.prefalign`'s fill, like `.p2align`'s, is an operand the
/// check does not read.
const BETWEEN_DIRECTIVES: &[(&str, &[&str])] = &[
    (
        ".att_syntax",
        &["x86_64-pc-windows-msvc", "x86_64-unknown-linux-gnu"],
    ),
    (".build_version", &["aarch64-apple-darwin"]),
    (
        ".cfi_endproc",
        &["aarch64-apple-darwin", "x86_64-unknown-linux-gnu"],
    ),
    (".def", &["x86_64-pc-windows-msvc"]),
    (".endef", &["x86_64-pc-windows-msvc"]),
    (
        ".file",
        &["x86_64-pc-windows-msvc", "x86_64-unknown-linux-gnu"],
    ),
    (".globl", ALL),
    (".loh", &["aarch64-apple-darwin"]),
    (".prefalign", &["x86_64-unknown-linux-gnu"]),
    (".scl", &["x86_64-pc-windows-msvc"]),
    (".seh_endproc", &["x86_64-pc-windows-msvc"]),
    (".size", &["x86_64-unknown-linux-gnu"]),
    (
        ".type",
        &["x86_64-pc-windows-msvc", "x86_64-unknown-linux-gnu"],
    ),
];

/// Whether a directive line may stand in a text section outside a function's body.
fn may_stand_in_text(line: &str) -> bool {
    let name = line.split(char::is_whitespace).next().unwrap_or(line);
    IN_BODY_DIRECTIVES
        .iter()
        .chain(BETWEEN_DIRECTIVES)
        .any(|(directive, _)| *directive == name)
}

/// The statement separator: `%%` on Mach-O, `;` on the x86-64 targets (TASKS item 365 part 1).
fn separator(target: &Target) -> &'static str {
    if mach_o(target) { "%%" } else { ";" }
}

/// The lines that may end with one separator, with nothing after it: COFF's symbol-definition
/// block. Each has the triple the real listings hold it on, and the count of such lines taken by
/// script on 2026-12-14 from the six listings `check` emits (TASKS item 365 part 1). Any other
/// separator outside a string is refused, on every triple.
const SEPARATOR_ENDS: &[(&str, &str, usize)] = &[
    (".def", "x86_64-pc-windows-msvc", 86),
    (".scl", "x86_64-pc-windows-msvc", 86),
    (".type", "x86_64-pc-windows-msvc", 86),
];

/// The characters beyond letters, digits, `.` and `_` that the real listings hold in a label's
/// name, each with its triples (TASKS item 365 part 1, taken by script on 2026-12-14).
const LABEL_CHARACTERS: &[(char, &[&str])] = &[
    ('$', &["x86_64-pc-windows-msvc"]),
    ('@', &["x86_64-pc-windows-msvc"]),
];

/// The triples whose real listings hold a quoted label (COFF's funclets), and the characters beyond
/// letters, digits, `.` and `_` its name holds there (TASKS item 365 part 1).
const QUOTED_LABELS: &[&str] = &["x86_64-pc-windows-msvc"];
const QUOTED_LABEL_CHARACTERS: &[(char, &[&str])] = &[
    ('$', &["x86_64-pc-windows-msvc"]),
    ('?', &["x86_64-pc-windows-msvc"]),
    ('@', &["x86_64-pc-windows-msvc"]),
];

/// The characters beyond letters, digits, `.` and `_` that the real listings hold in an
/// assignment's name (`@feat.00`), each with its triples (TASKS item 365 part 1).
const ASSIGNMENT_CHARACTERS: &[(char, &[&str])] = &[('@', &["x86_64-pc-windows-msvc"])];

/// Whether `name` holds only letters, digits, `.`, `_` and the characters of `extra` that the real
/// listings hold on `target`. An instruction's first word takes no extra character.
fn named_as_listed(name: &str, extra: &[(char, &[&str])], target: &Target) -> bool {
    !name.is_empty()
        && name.chars().all(|c| {
            c.is_ascii_alphanumeric()
                || c == '.'
                || c == '_'
                || extra
                    .iter()
                    .any(|(e, triples)| *e == c && triples.contains(&target.triple))
        })
}

/// Refuses a line the reader's one-statement reading could misread (TASKS item 365 part 1): `raw`
/// as written, `line` after [`code`] has taken its comment off. Refused are a control character
/// but a tab, which the assembler may take as the end of a statement; quotes that do not close,
/// and a single quote outside a string, a character constant, on which the quote tracking below
/// rests; a block or line comment the reader does not read, `/*`, `*/` or `//`; and the
/// target's statement separator outside a string, but at the end of one of [`SEPARATOR_ENDS`].
fn refused_line(raw: &str, line: &str, target: &Target) -> Option<&'static str> {
    if raw.chars().any(|c| c.is_control() && c != '\t') {
        return Some("a line holding a control character");
    }
    // The line's text outside strings, each string kept as one space.
    let (mut outside, mut quoted, mut escaped) = (String::new(), false, false);
    for c in line.chars() {
        if escaped {
            escaped = false;
        } else if quoted && c == '\\' {
            escaped = true;
        } else if c == '"' {
            quoted = !quoted;
            if quoted {
                outside.push(' ');
            }
        } else if !quoted {
            outside.push(c);
        }
    }
    if quoted {
        return Some("a line whose quotes do not close");
    }
    if outside.contains('\'') {
        return Some("a single quote outside a string");
    }
    if ["/*", "*/", "//"].iter().any(|m| outside.contains(m)) {
        return Some("a comment the reader does not read");
    }
    let separator = separator(target);
    let count = outside.matches(separator).count();
    if count > 0 {
        let first = line.split(char::is_whitespace).next().unwrap_or(line);
        let ends = count == 1
            && outside.trim_end().ends_with(separator)
            && SEPARATOR_ENDS
                .iter()
                .any(|(directive, triple, _)| *directive == first && *triple == target.triple);
        if !ends {
            return Some("a line holding more than one statement");
        }
    }
    None
}

/// The function a COFF funclet belongs to: `?dtor$N@?0?<function>@4HA` and the like give
/// `<function>`.
fn funclet_parent(symbol: &str) -> Option<&str> {
    let (_, function) = symbol.strip_prefix('?')?.split_once("@?0?")?;
    function.strip_suffix("@4HA").filter(|f| !f.is_empty())
}

/// Reads an assembly's functions: a function is the label of a symbol in a text section, and its
/// body runs to the next such label, the next section directive, to text or not, or the next
/// directive that is not one of [`IN_BODY_DIRECTIVES`]. A funclet is a function of its own, named
/// as its label is. The reading starts in a text section, as every assembler does.
///
/// A text section holds only labels, the section directives [`section`] knows, assignments,
/// instructions inside a function, and the directives of [`IN_BODY_DIRECTIVES`] and
/// [`BETWEEN_DIRECTIVES`]. An instruction outside every body fails the reading, as do any other
/// directive in a text section, a section directive [`refused_switch`] names, and a symbol defined
/// twice (TASKS item 355, SF-43).
///
/// Every line is one statement or a label on a line of its own, in the compiler's line format
/// (TASKS item 365 part 1): a line [`refused_line`] names fails the reading, as do a label's or an
/// assignment's name and an instruction's first word holding a character the real listings do not.
///
/// It reads the text the compiler writes and does not decode machine code: a call hidden by
/// arithmetic on addresses, or carried by an operand of a listed directive, such as an
/// alignment's fill, is not seen.
fn functions_of<'a>(text: &'a str, target: &Target) -> Result<Code<'a>> {
    let raw: Vec<&str> = text.lines().collect();
    let lines: Vec<&str> = raw.iter().map(|l| code(l, target.arch)).collect();
    let mut labels = BTreeMap::new();
    let mut functions: Vec<(&str, Range<usize>)> = Vec::new();
    let mut aliases = Vec::new();
    // Every assembler starts in its text section (TASKS item 355, SF-43).
    let (mut text_section, mut open): (bool, Option<(&str, usize)>) = (true, None);
    for (i, l) in lines.iter().enumerate() {
        if let Some(why) = refused_line(raw[i], l, target) {
            return Err(format!("{why}: `{}`", l.escape_debug()));
        }
        if let Some(name) = any_label(l) {
            let listed = if l.starts_with('"') {
                QUOTED_LABELS.contains(&target.triple)
                    && named_as_listed(name, QUOTED_LABEL_CHARACTERS, target)
            } else {
                named_as_listed(name, LABEL_CHARACTERS, target)
            };
            if !listed {
                return Err(format!(
                    "a label written as the listings do not write one: `{l}`"
                ));
            }
            if labels.insert(name, i).is_some() {
                return Err(format!("the label {name} is defined twice"));
            }
            if text_section
                && !is_local(name, target)
                && let Some((f, start)) = open.replace((name, i + 1))
            {
                functions.push((f, start..i));
            }
            continue;
        }
        if let Some(why) = refused_switch(l, target) {
            return Err(format!("{why}: `{l}`"));
        }
        if let Some(text) = section(l) {
            // Every change of section ends the open function, to text or not: an instruction
            // before the new section's first label belongs to no function, and is refused, not
            // filed under the function before it (TASKS item 355).
            if let Some((f, start)) = open.take() {
                functions.push((f, start..i));
            }
            text_section = text;
            continue;
        }
        if let Some((name, _)) = assignment(l) {
            if !named_as_listed(name, ASSIGNMENT_CHARACTERS, target) {
                return Err(format!(
                    "an assignment's name holds a character the listings do not: `{l}`"
                ));
            }
            aliases.extend(alias(l));
            continue;
        }
        // Inside an open function, a directive keeps it open only if the real listings hold it in a
        // function's body; any other ends it. In a text section, a directive on neither list is
        // refused wherever it stands (TASKS item 355, SF-43).
        if l.starts_with('.') {
            if open.is_some() && keeps_function_open(l) {
                continue;
            }
            if let Some((f, start)) = open.take() {
                functions.push((f, start..i));
            }
            if text_section && !may_stand_in_text(l) {
                return Err(format!("a directive a text section may not hold: `{l}`"));
            }
            continue;
        }
        if let Some((first, _)) = instruction(l) {
            if !named_as_listed(first, &[], target) {
                return Err(format!(
                    "an instruction's first word holds a character the listings do not: `{l}`"
                ));
            }
            if open.is_none() || !text_section {
                return Err(format!("an instruction outside every function: `{l}`"));
            }
        }
    }
    if let Some((f, start)) = open {
        functions.push((f, start..lines.len()));
    }
    Ok(Code {
        lines,
        labels,
        functions,
        aliases,
    })
}

/// The forms of an x86-64 register that write it: `%rbx` gives `%rbx`, `%ebx`, `%bx`, `%bl`
/// and `%bh`; `%r12` gives `%r12`, `%r12d`, `%r12w` and `%r12b`.
fn x86_forms(register: &str) -> Vec<String> {
    let Some(name) = register.strip_prefix("%r") else {
        return vec![register.to_string()];
    };
    if name.starts_with(|c: char| c.is_ascii_digit()) {
        return ["", "d", "w", "b"]
            .iter()
            .map(|s| format!("%r{name}{s}"))
            .collect();
    }
    let mut forms = vec![
        register.to_string(),
        format!("%e{name}"),
        format!("%{name}"),
    ];
    match name.strip_suffix('x') {
        Some(letter) if letter.len() == 1 => {
            forms.push(format!("%{letter}l"));
            forms.push(format!("%{letter}h"));
        }
        _ => forms.push(format!("%{name}l")),
    }
    forms
}

/// Whether an aarch64 mnemonic branches to a register: `br`, `blr`, and their authenticated
/// forms (`braa`, `blraaz` and the like). `brk` is not one.
fn is_register_branch(mnemonic: &str) -> bool {
    matches!(mnemonic, "br" | "blr") || mnemonic.starts_with("bra") || mnemonic.starts_with("blra")
}

/// The calls and jumps through a register or memory in a function's body: for each, the symbols
/// the function loads into that register from the GOT, or why its target cannot be named. Every
/// other write of that register in the body, by a named operand, is such a reason, but a
/// restore from the stack (`pop` on x86-64). A write no operand names is not seen.
fn indirect(
    lines: &[&str],
    body: Range<usize>,
    target: &Target,
) -> Vec<std::result::Result<Vec<String>, String>> {
    let instructions: Vec<(&str, &str, &str)> = lines[body]
        .iter()
        .filter_map(|l| operation(l).map(|(m, o)| (*l, m, o)))
        .collect();
    let mut out = Vec::new();
    for (line, mnemonic, operands) in &instructions {
        let register = match target.arch {
            Arch::X86_64 => {
                let Some(through) = operands.strip_prefix('*') else {
                    continue;
                };
                if !(mnemonic.starts_with("call") || mnemonic.starts_with("jmp"))
                    || !names(through, target).is_empty()
                {
                    continue;
                }
                if !through.starts_with('%') || through.contains('(') {
                    out.push(Err(format!("`{line}` goes through memory no symbol names")));
                    continue;
                }
                through
            }
            Arch::Aarch64 => {
                if !is_register_branch(mnemonic) {
                    continue;
                }
                operand_list(operands).first().copied().unwrap_or("")
            }
        };
        let forms = match target.arch {
            Arch::X86_64 => x86_forms(register),
            Arch::Aarch64 => {
                let number = register.trim_start_matches(['x', 'w']);
                vec![format!("x{number}"), format!("w{number}")]
            }
        };
        let mut loaded = Vec::new();
        let mut reason = None;
        for (l, m, o) in &instructions {
            let list = operand_list(o);
            let written = match target.arch {
                Arch::X86_64 => {
                    let reads_only = [
                        "push", "cmp", "test", "bt", "call", "jmp", "ucomis", "comis",
                    ]
                    .iter()
                    .any(|p| m.starts_with(p));
                    let exchanges = ["xchg", "xadd", "cmpxchg"].iter().any(|p| m.starts_with(p));
                    (!reads_only && list.last().is_some_and(|d| forms.iter().any(|f| f == d)))
                        || (exchanges && list.iter().any(|d| forms.iter().any(|f| f == d)))
                }
                Arch::Aarch64 => {
                    let reads_only = m.starts_with("st")
                        || is_register_branch(m)
                        || matches!(
                            *m,
                            "cmp"
                                | "cmn"
                                | "tst"
                                | "ccmp"
                                | "ccmn"
                                | "prfm"
                                | "cbz"
                                | "cbnz"
                                | "tbz"
                                | "tbnz"
                                | "ret"
                        );
                    let pair = m.starts_with("ldp") || m.starts_with("ldxp");
                    let written: &[&str] = if pair {
                        list.get(..2).unwrap_or(&[])
                    } else {
                        list.get(..1).unwrap_or(&[])
                    };
                    !reads_only && written.iter().any(|d| forms.iter().any(|f| f == d))
                }
            };
            if !written {
                continue;
            }
            let from_got = match target.arch {
                Arch::X86_64 => {
                    m.starts_with("mov")
                        && list.first().is_some_and(|s| s.ends_with("@GOTPCREL(%rip)"))
                }
                Arch::Aarch64 => list
                    .get(1)
                    .is_some_and(|s| s.ends_with("@GOTPAGE") || s.ends_with("@GOTPAGEOFF]")),
            };
            if from_got {
                loaded.extend(names(o, target).iter().map(|s| (*s).to_string()));
            } else if !(target.arch == Arch::X86_64 && m.starts_with("pop")) {
                reason.get_or_insert_with(|| format!("{register} is written by `{l}`"));
            }
        }
        out.push(match reason {
            Some(why) => Err(format!("`{line}`: {why}")),
            None if loaded.is_empty() => {
                Err(format!("`{line}`: no symbol is loaded into {register}"))
            }
            None => {
                loaded.sort();
                loaded.dedup();
                Ok(loaded)
            }
        });
    }
    out
}

/// One target's reading of the hashing.
#[derive(Debug, Default)]
struct Hashing {
    /// Each call into `intuence-crypto` by its path, with the path of the function of
    /// `intuence-crypto`'s assembly it runs: its own, or the function its symbol is an alias
    /// of. `None` where the assembly has no such function.
    calls: BTreeMap<String, Option<String>>,
    /// References naming `intuence-crypto` whose names [`demangle`] cannot read.
    unread: BTreeSet<String>,
    /// Functions of `intuence-crypto`'s assembly that a function read reaches, and whose names
    /// are neither v0 paths nor a funclet's: their code would go unread.
    unnamed: BTreeSet<String>,
    /// The functions read, by path.
    read: BTreeMap<String, Read>,
    /// What the functions read name that the assembly does not define: functions of other
    /// crates, which are not read, and their data.
    outside: BTreeSet<String>,
}

/// A function read. One compiled into the signer's own code has its path followed by
/// " (in the signer)"; there, TASKS item 339's reading judges its overflow panics, with the
/// signer's.
#[derive(Debug)]
struct Read {
    why: String,
    branches: usize,
    indirect: Vec<std::result::Result<Vec<String>, String>>,
    references: Vec<Reference>,
}

/// Reads one target's hashing from the signer's assembly and `intuence-crypto`'s: the calls,
/// and every function read with what is in it. `calls` classifies the calls: a call it does not
/// list is followed, as a secret-taking one is, so that its reading is shown while the check
/// refuses it. A funclet, the code unwinding runs for a function, is read with its function, as
/// `<path>::{funclet#N}`. A function of the assembly whose name is neither a v0 path nor a
/// funclet's fails the check only if a function read reaches it.
fn hashing(
    signer: &str,
    crypto: &str,
    target: &Target,
    library: &str,
    calls: &[Call],
) -> Result<Hashing> {
    let s = functions_of(signer, target).map_err(|e| format!("the signer's assembly: {e}"))?;
    let c = functions_of(crypto, target).map_err(|e| format!("{CRYPTO}'s assembly: {e}"))?;
    let mut bodies: BTreeMap<String, usize> = BTreeMap::new();
    let mut funclets: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut unnamed = BTreeSet::new();
    for (n, (symbol, _)) in c.functions.iter().enumerate() {
        let path = if let Some(name) = demangle(symbol) {
            name.path
        } else if let Some(function) = funclet_parent(symbol).and_then(demangle) {
            let list = funclets.entry(function.path.clone()).or_default();
            let path = format!("{}::{{funclet#{}}}", function.path, list.len());
            list.push(path.clone());
            path
        } else {
            unnamed.insert(*symbol);
            continue;
        };
        if bodies.insert(path.clone(), n).is_some() {
            return Err(format!("{CRYPTO}'s assembly defines {path} twice"));
        }
    }
    let mut aliases = BTreeMap::new();
    for (name, symbol) in &c.aliases {
        let (Some(name), Some(symbol)) = (demangle(name), demangle(symbol)) else {
            return Err(format!(
                "{CRYPTO}'s assembly has an alias not read: {name} = {symbol}"
            ));
        };
        aliases.insert(name.path, symbol.path);
    }
    let resolve = |path: &str| -> Option<String> {
        if bodies.contains_key(path) {
            return Some(path.to_string());
        }
        aliases
            .get(path)
            .filter(|to| bodies.contains_key(*to))
            .cloned()
    };
    let mut out = Hashing::default();
    for l in &s.lines {
        let operands = match operation(l) {
            Some((_, operands)) => operands,
            None => match data_operands(l) {
                Some(operands) => operands,
                None => continue,
            },
        };
        for symbol in names(operands, target) {
            match demangle(symbol) {
                Some(name) if name.krate == CRYPTO_CRATE => {
                    let to = resolve(&name.path);
                    out.calls.insert(name.path, to);
                }
                Some(_) => {}
                None if symbol.contains(CRYPTO_CRATE) => {
                    out.unread.insert(symbol.to_string());
                }
                None => {}
            }
        }
    }
    for (symbol, body) in &s.functions {
        let Some(name) = demangle(symbol).filter(|n| n.krate == CRYPTO_CRATE) else {
            continue;
        };
        let branches = branch_count(&s.lines, body.clone(), target.arch);
        let read = Read {
            why: "compiled into the signer's own code".to_string(),
            branches,
            indirect: indirect(&s.lines, body.clone(), target),
            references: Vec::new(),
        };
        out.read
            .insert(format!("{} (in the signer)", name.path), read);
    }
    let mut queue = VecDeque::new();
    for (path, to) in &out.calls {
        let secret = calls
            .iter()
            .find(|call| call.path == path)
            .is_none_or(|call| call.class == Class::Secret);
        if let (true, Some(to)) = (secret, to) {
            let why = if to == path {
                "called by the signer".to_string()
            } else {
                format!("called by the signer as {path}, an alias of it")
            };
            queue.push_back((to.clone(), why));
        }
    }
    while let Some((path, why)) = queue.pop_front() {
        if out.read.contains_key(&path) {
            continue;
        }
        let (symbol, body) = &c.functions[bodies[&path]];
        let mut references = Vec::new();
        for i in body.clone() {
            let operands = match operation(c.lines[i]) {
                Some((mnemonic, operands)) => {
                    references.extend(panics_at(
                        &c.lines,
                        &c.labels,
                        i,
                        (mnemonic, operands),
                        symbol,
                        target,
                        library,
                    ));
                    operands
                }
                None => match data_operands(c.lines[i]) {
                    Some(operands) => operands,
                    None => continue,
                },
            };
            for name in names(operands, target) {
                let shown = demangle(name).map_or_else(|| name.to_string(), |n| n.path);
                match resolve(&shown) {
                    Some(to) if to != path => {
                        queue.push_back((to, format!("reached from {path}")));
                    }
                    Some(_) => {}
                    None if unnamed.contains(name) => {
                        out.unnamed.insert(name.to_string());
                    }
                    // Data of the assembly's own: constants, not code.
                    None if c.labels.contains_key(name) => {}
                    None => {
                        out.outside.insert(shown);
                    }
                }
            }
        }
        for funclet in funclets.get(&path).into_iter().flatten() {
            queue.push_back((funclet.clone(), format!("the unwinding funclet of {path}")));
        }
        let read = Read {
            why,
            branches: branch_count(&c.lines, body.clone(), target.arch),
            indirect: indirect(&c.lines, body.clone(), target),
            references,
        };
        out.read.insert(path, read);
    }
    Ok(out)
}

/// The conditional branches among a body's instructions.
fn branch_count(lines: &[&str], body: Range<usize>, arch: Arch) -> usize {
    lines[body]
        .iter()
        .filter_map(|l| operation(l))
        .filter(|(mnemonic, _)| is_conditional(mnemonic, arch))
        .count()
}

/// Judges every target's hashing: the lines to print, and the refusals.
fn judge_hashing(
    readings: &[(Target, Hashing)],
    calls: &[Call],
    kept: &[Kept],
    pins: &[Pin],
) -> (Vec<String>, Vec<String>) {
    let (mut lines, mut refusals) = (Vec::new(), Vec::new());
    for (target, h) in readings {
        let triple = target.triple;
        let column = TARGETS.iter().position(|t| t.triple == triple);
        let before = refusals.len();
        let mut refuse = |what: String| {
            refusals.push(format!("signer hashing check ({triple}): {what}"));
        };
        if h.calls.is_empty() {
            refuse(format!(
                "the signer's machine code calls nothing of {CRYPTO}; a reading that finds no \
                 call cannot be right"
            ));
        }
        for name in &h.unread {
            refuse(format!(
                "a reference naming {CRYPTO} that is not read: {name}"
            ));
        }
        for name in &h.unnamed {
            refuse(format!(
                "a function read reaches {name}, a function of {CRYPTO}'s code whose name is not \
                 read, so its code would go unread"
            ));
        }
        let mut detail = Vec::new();
        for (path, to) in &h.calls {
            let class = calls.iter().find(|call| call.path == path);
            let runs = match to {
                Some(to) if to != path => format!(", which runs {to}"),
                Some(_) => String::new(),
                None => {
                    refuse(format!(
                        "the signer calls {path}, which {CRYPTO}'s assembly does not define"
                    ));
                    String::new()
                }
            };
            let class = match class {
                Some(call) if call.class == Class::Secret => {
                    format!("secret-taking ({})", call.why)
                }
                Some(call) => format!("public-only ({})", call.why),
                None => {
                    refuse(format!(
                        "a call into {CRYPTO} that is not classified: {path}. A new call waits for \
                         the Founder session's word (TASKS item 347)"
                    ));
                    "not classified".to_string()
                }
            };
            detail.push(format!("xtask:   call {path}: {class}{runs}"));
        }
        for call in calls {
            if !h.calls.contains_key(call.path) {
                refuse(format!(
                    "the listed call {} is not in the signer's machine code; the list must say \
                     what is there (TASKS item 347)",
                    call.path
                ));
            }
        }
        let mut branches = 0;
        for (path, read) in &h.read {
            branches += read.branches;
            let count = kept
                .iter()
                .find(|k| k.function == path)
                .and_then(|k| column.and_then(|n| k.branches.get(n).copied().flatten()));
            match count {
                Some(count) if count == read.branches => {}
                Some(count) => refuse(format!(
                    "{path} has {} conditional branches where {count} are kept. A secret-dependent \
                     branch changes a count, and so does the compiler; the new count waits for the \
                     Founder session's word (TASKS item 347)",
                    read.branches
                )),
                None => refuse(format!(
                    "{path} is read ({}), with {} conditional branches, and no count is kept for \
                     it on this target (TASKS item 347)",
                    read.why, read.branches
                )),
            }
            let mut through = Vec::new();
            for transfer in &read.indirect {
                match transfer {
                    Ok(symbols) => through.extend(
                        symbols
                            .iter()
                            .map(|s| demangle(s).map_or_else(|| s.clone(), |n| n.path)),
                    ),
                    Err(why) => refuse(format!(
                        "{path}: a call or jump whose target the check cannot name: {why}"
                    )),
                }
            }
            through.sort();
            through.dedup();
            let through = if through.is_empty() {
                String::new()
            } else {
                format!(
                    "; {} calls or jumps through registers loaded from the GOT with {}",
                    read.indirect.len(),
                    through.join(", ")
                )
            };
            detail.push(format!(
                "xtask:   read {path}: {}; {} conditional branches{through}",
                read.why, read.branches
            ));
        }
        for k in kept {
            let kept_here = column.is_some_and(|n| k.branches.get(n).copied().flatten().is_some());
            if kept_here && !h.read.contains_key(k.function) {
                refuse(format!(
                    "a count is kept for {}, which is not read on this target; the list must say \
                     what is there (TASKS item 347)",
                    k.function
                ));
            }
        }
        let references: Vec<&Reference> = h.read.values().flat_map(|r| &r.references).collect();
        let seen = judge_places(
            ("signer hashing check", "347"),
            triple,
            &references,
            pins,
            &mut refusals,
        );
        let secret = h
            .calls
            .keys()
            .filter(|p| {
                calls
                    .iter()
                    .any(|call| call.path == p.as_str() && call.class == Class::Secret)
            })
            .count();
        lines.push(format!(
            "xtask: signer hashing check ({triple}, release): {} calls into {CRYPTO}, {secret} \
             secret-taking; {} functions read, with {branches} conditional branches and {} \
             overflow-panic references{}; {} refused",
            h.calls.len(),
            h.read.len(),
            references.len(),
            if seen.is_empty() {
                String::new()
            } else {
                format!(": {}", seen.join("; "))
            },
            refusals.len() - before
        ));
        lines.extend(detail);
        if !h.outside.is_empty() {
            lines.push(format!(
                "xtask:   named by the functions read and not read: {}",
                h.outside.iter().cloned().collect::<Vec<_>>().join(", ")
            ));
        }
    }
    (lines, refusals)
}

/// The targets CI's `check` job adds: its one `rustup` line, `rustup target add <target>...`
/// with nothing else, before the job runs `check`.
#[cfg(test)]
fn ci_targets(workflow: &str) -> Result<Vec<&str>> {
    let lines: Vec<&str> = workflow.lines().collect();
    let start = lines
        .iter()
        .position(|l| *l == "  check:")
        .ok_or("ci.yml has no `check` job")?;
    let end = lines[start + 1..]
        .iter()
        .position(|l| {
            let indent = l.len() - l.trim_start().len();
            !l.trim().is_empty() && indent <= 2 && !l.trim_start().starts_with('#')
        })
        .map_or(lines.len(), |n| start + 1 + n);
    let job: Vec<&str> = lines[start + 1..end]
        .iter()
        .copied()
        .filter(|l| !l.trim_start().starts_with('#'))
        .collect();
    let rustup: Vec<(usize, &str)> = job
        .iter()
        .enumerate()
        .filter(|(_, l)| l.contains("rustup"))
        .map(|(i, l)| (i, l.trim()))
        .collect();
    let [(at, line)] = rustup.as_slice() else {
        return Err(format!(
            "ci.yml's `check` job has {} lines that run rustup; it must have one",
            rustup.len()
        ));
    };
    let check = job
        .iter()
        .position(|l| l.contains("run:") && l.contains("xtask check"))
        .ok_or("ci.yml's `check` job does not run `cargo xtask check`")?;
    if *at > check {
        return Err("ci.yml's `check` job adds its target after it runs `check`".into());
    }
    let command = line
        .strip_prefix("- ")
        .unwrap_or(line)
        .strip_prefix("run:")
        .ok_or_else(|| format!("ci.yml's `check` job: `{line}` is not a `run:` line"))?
        .trim();
    let words: Vec<&str> = command.split_whitespace().collect();
    match words.as_slice() {
        ["rustup", "target", "add", targets @ ..]
            if !targets.is_empty()
                && targets
                    .iter()
                    .all(|t| !t.starts_with('-') && !t.contains('+')) =>
        {
            Ok(targets.to_vec())
        }
        _ => Err(format!(
            "ci.yml's `check` job runs `{command}`: it must be `rustup target add <target>...` \
             alone, with no toolchain of its own"
        )),
    }
}

/// The targets `rust-toolchain.toml` pins: the quoted names in its `targets` list.
#[cfg(test)]
fn pinned_targets(toolchain: &str) -> Vec<&str> {
    let Some(start) = toolchain.find("targets = [") else {
        return Vec::new();
    };
    let list = &toolchain[start..];
    let list = &list[..list.find(']').unwrap_or(list.len())];
    list.lines().filter_map(|l| l.split('"').nth(1)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PANIC: &str =
        "_RNvNtNtCs8uuN1nrGffB_4core9panicking11panic_const24panic_const_sub_overflow";

    /// An x86-64 function that checks a subtraction, in the shape rustc writes it.
    fn x86(location: &str, call: &str) -> String {
        format!(
            "\t.text\n\t.globl\t_RNvNtCs0_9vnbf_sign7mldsa873ntt\n\
             _RNvNtCs0_9vnbf_sign7mldsa873ntt:\n\t.cfi_startproc\n\
             \tsubq\t$1, %rcx\n\tjb\t.LBB0_2\n\tretq\n.LBB0_2:\n{location}{call}\
             .Lfunc_end0:\n\t.cfi_endproc\n\n\
             \t.section\t.rodata..Lanon.t.0,\"a\",@progbits\n.Lanon.t.0:\n\
             \t.ascii\t\"developer-tools/vnbf-sign/src/mldsa87.rs\"\n\
             \t.size\t.Lanon.t.0, 40\n\n\t.p2align\t3, 0x0\n.Lanon.t.1:\n\
             \t.quad\t.Lanon.t.0\n\
             \t.asciz\t\"(\\000\\000\\000\\000\\000\\000\\000\\246\\000\\000\\000\\r\\000\\000\"\n\
             \t.size\t.Lanon.t.1, 24\n"
        )
    }

    /// The same on aarch64, as rustc writes it for Mach-O.
    fn aarch64(location: &str, call: &str) -> String {
        format!(
            "\t.section\t__TEXT,__text,regular,pure_instructions\n\
             __RNvNtCs0_9vnbf_sign7mldsa873ntt:\n\t.cfi_startproc\n\
             \tsubs\tx8, x8, #1\n\tb.lo\tLBB0_2\n\tret\nLBB0_2:\n{location}{call}\
             \t.loh AdrpAdd\tLloh0, Lloh1\n\t.cfi_endproc\n\n\
             \t.section\t__TEXT,__const\nl_anon.t.0:\n\
             \t.ascii\t\"developer-tools/vnbf-sign/src/mldsa87.rs\"\n\n\
             \t.section\t__DATA,__const\n\t.p2align\t3, 0x0\nl_anon.t.1:\n\
             \t.quad\tl_anon.t.0\n\
             \t.byte\t40\n\t.space\t7\n\t.long\t166\n\t.long\t13\n"
        )
    }

    /// The pinned toolchain's library directory, as a host would give it.
    const LIBRARY: &str = "/opt/toolchain/pinned/lib/rustlib/src/rust/library/";
    const MAC: Target = TARGETS[0];
    const WINDOWS: Target = TARGETS[1];
    const LINUX: Target = TARGETS[2];

    const X86_LEA: &str = "\tleaq\t.Lanon.t.1(%rip), %rdi\n";
    const AARCH64_LOAD: &str =
        "Lloh0:\n\tadrp\tx0, l_anon.t.1@PAGE\nLloh1:\n\tadd\tx0, x0, l_anon.t.1@PAGEOFF\n";

    fn the_place() -> Place {
        Place {
            library: false,
            file: "developer-tools/vnbf-sign/src/mldsa87.rs".into(),
            line: 166,
            column: 13,
        }
    }

    fn one(text: &str, target: &Target) -> Reference {
        let mut listing = read(text, target, LIBRARY).expect("read");
        assert_eq!(listing.references.len(), 1, "{listing:?}");
        listing.references.remove(0)
    }

    #[test]
    fn an_overflow_panic_is_known_by_its_path_in_core_and_nothing_else_is() {
        for name in [
            "add_overflow",
            "sub_overflow",
            "mul_overflow",
            "div_overflow",
            "rem_overflow",
            "neg_overflow",
            "shl_overflow",
            "shr_overflow",
            "div_by_zero",
            "rem_by_zero",
        ] {
            let id = format!("panic_const_{name}");
            let v0 = format!("_RNvNtNtCs1_4core9panicking11panic_const{}{id}", id.len());
            let legacy = format!(
                "_ZN4core9panicking11panic_const{}{id}17h0123456789abcdefE",
                id.len()
            );
            assert_eq!(overflow_panic(&v0), Some(id.clone()));
            assert_eq!(overflow_panic(&format!("_{v0}")), Some(id.clone()));
            assert_eq!(overflow_panic(&legacy), Some(id));
        }
        assert_eq!(
            overflow_panic("_RNvNtNtCs1_4core3num14overflow_panic3add"),
            Some("overflow_panic::add".into())
        );
        assert_eq!(
            overflow_panic("_RNvNtCs1_4core9panicking18panic_bounds_check"),
            None
        );
        assert_eq!(overflow_panic("_RNvNtCs1_4core9panicking5panic"), None);
        assert_eq!(
            overflow_panic(
                "_RNvNtNtCs1_4core9panicking11panic_const29panic_const_coroutine_resumed"
            ),
            None
        );
        // An unknown name holding both words is one too, and is never pinned.
        assert_eq!(
            overflow_panic("_RNvCs1_5other14overflow_panic"),
            Some("_RNvCs1_5other14overflow_panic".into())
        );
    }

    #[test]
    fn a_call_s_place_is_read_from_its_block_on_each_target() {
        let call = format!("\tcallq\t*{PANIC}@GOTPCREL(%rip)\n");
        let r = one(&x86(X86_LEA, &call), &LINUX);
        assert_eq!(r.panic, "panic_const_sub_overflow");
        assert_eq!(r.function, "_RNvNtCs0_9vnbf_sign7mldsa873ntt");
        assert_eq!(r.place, Ok(the_place()));

        let call = format!("\tbl\t_{PANIC}\n");
        let r = one(&aarch64(AARCH64_LOAD, &call), &MAC);
        assert_eq!(r.panic, "panic_const_sub_overflow");
        assert_eq!(r.function, "__RNvNtCs0_9vnbf_sign7mldsa873ntt");
        assert_eq!(r.place, Ok(the_place()));
    }

    #[test]
    fn a_tail_jump_to_an_overflow_panic_counts() {
        let jump = format!("\tjmpq\t*{PANIC}@GOTPCREL(%rip)\n");
        assert_eq!(one(&x86(X86_LEA, &jump), &LINUX).place, Ok(the_place()));
        let jump = format!("\tb\t_{PANIC}\n");
        assert_eq!(
            one(&aarch64(AARCH64_LOAD, &jump), &MAC).place,
            Ok(the_place())
        );
    }

    #[test]
    fn a_place_that_cannot_be_read_is_an_error_not_a_pass() {
        let call = format!("\tcallq\t*{PANIC}@GOTPCREL(%rip)\n");
        // No load in the block: the block starts at its label.
        assert_eq!(
            one(&x86("", &call), &LINUX).place,
            Err("no location is loaded in its block".into())
        );
        // Loaded, then overwritten.
        let overwritten = format!("{X86_LEA}\tmovq\t%rax, %rdi\n");
        assert!(one(&x86(&overwritten, &call), &LINUX).place.is_err());
        // Two locations loaded in one block.
        let twice = format!("{X86_LEA}{X86_LEA}");
        assert_eq!(
            one(&x86(&twice, &call), &LINUX).place,
            Err("two locations are loaded".into())
        );
        // On aarch64, an `add` with no `adrp` of the same page.
        let half = "\tadd\tx0, x0, l_anon.t.1@PAGEOFF\n";
        let call = format!("\tbl\t_{PANIC}\n");
        assert!(one(&aarch64(half, &call), &MAC).place.is_err());
        // A constant that is not a location.
        let elsewhere = "\tleaq\t.Lanon.t.0(%rip), %rdi\n";
        let call = format!("\tcallq\t*{PANIC}@GOTPCREL(%rip)\n");
        assert!(one(&x86(elsewhere, &call), &LINUX).place.is_err());
    }

    #[test]
    fn a_location_is_decoded_from_each_form_of_data() {
        let call = format!("\tcallq\t*{PANIC}@GOTPCREL(%rip)\n");
        let base = x86(X86_LEA, &call);
        let asciz =
            "\t.asciz\t\"(\\000\\000\\000\\000\\000\\000\\000\\246\\000\\000\\000\\r\\000\\000\"\n";
        for form in [
            "\t.ascii\t\"(\\000\\000\\000\\000\\000\\000\\000\\246\\000\\000\\000\\r\\000\\000\\000\"\n",
            "\t.byte\t40,0,0,0,0,0,0,0,166,0,0,0,13,0,0,0\n",
            "\t.quad\t40\n\t.long\t166\n\t.long\t13\n",
            "\t.quad\t0x28\n\t.short\t166\n\t.short\t0\n\t.byte\t13\n\t.zero\t3\n",
        ] {
            let text = base.replace(asciz, form);
            assert_ne!(text, base);
            assert_eq!(one(&text, &LINUX).place, Ok(the_place()), "{form}");
        }
    }

    /// A listing with one subtraction check at each of `places`.
    fn listing(places: &[Place]) -> Listing {
        Listing {
            functions: 1,
            signer_functions: 1,
            funclets: 0,
            references: places
                .iter()
                .map(|p| Reference {
                    function: "f".into(),
                    panic: "panic_const_sub_overflow".into(),
                    place: Ok(p.clone()),
                })
                .collect(),
        }
    }

    /// Windows' listing as pinned: the transform's counter, and the `Enumerate` count in ML-DSA's
    /// key derivation from a seed.
    fn windows_as_pinned() -> Listing {
        let mut listing = listing(&[the_place()]);
        listing.references.extend(
            listing_in(&enumerate(), "panic_const_add_overflow", &[KEY_FROM_SEED]).references,
        );
        listing
    }

    #[test]
    fn the_pinned_place_on_every_target_passes_and_anything_else_is_refused() {
        let all = [
            (MAC, listing(&[the_place()])),
            (LINUX, listing(&[the_place(), the_place()])),
            (WINDOWS, windows_as_pinned()),
        ];
        let (lines, refusals) = judge(&all, PINNED);
        assert_eq!(refusals, Vec::<String>::new());
        assert_eq!(lines.len(), 3);
        assert!(
            lines[0].contains("mldsa87.rs:166:13 x1 (pinned); 0 refused"),
            "{lines:?}"
        );
        assert!(
            lines[1].contains("mldsa87.rs:166:13 x2 (pinned); 0 refused"),
            "{lines:?}"
        );

        // A place not pinned.
        let other = Place {
            line: 167,
            ..the_place()
        };
        let extra = [(MAC, listing(&[other]))];
        let (_, refusals) = judge(&extra, PINNED);
        assert!(
            refusals
                .iter()
                .any(|r| r.contains("mldsa87.rs:167:13") && r.contains("not pinned"))
        );
        // And the pin then missing on that target.
        assert!(
            refusals
                .iter()
                .any(|r| r.contains("pinned panic_const_sub_overflow at"))
        );

        // The pin missing on one target only.
        let missing = [
            (MAC, listing(&[])),
            (LINUX, listing(&[the_place()])),
            (WINDOWS, windows_as_pinned()),
        ];
        let (_, refusals) = judge(&missing, PINNED);
        assert_eq!(refusals.len(), 1, "{refusals:?}");
        assert!(refusals[0].contains("(aarch64-apple-darwin)"));

        // A place that cannot be read, and assembly with no function of the signer.
        let mut unreadable = listing(&[the_place()]);
        unreadable.references[0].place = Err("no location is loaded in its block".into());
        unreadable.signer_functions = 0;
        let (_, refusals) = judge(&[(LINUX, unreadable)], PINNED);
        assert!(refusals.iter().any(|r| r.contains("cannot be read")));
        assert!(
            refusals
                .iter()
                .any(|r| r.contains("no function of the signer"))
        );
    }

    #[test]
    fn ci_s_check_job_adds_exactly_the_targets_the_check_reads_that_the_toolchain_lacks() {
        let root = crate::repo_root();
        let workflow = fs::read_to_string(root.join(".github").join("workflows").join("ci.yml"))
            .expect("ci.yml");
        let toolchain =
            fs::read_to_string(root.join("rust-toolchain.toml")).expect("rust-toolchain.toml");
        let pinned = pinned_targets(&toolchain);
        assert!(pinned.contains(&"x86_64-unknown-linux-gnu"), "{pinned:?}");
        let mut wanted: Vec<&str> = TARGETS
            .iter()
            .map(|t| t.triple)
            .filter(|t| !pinned.contains(t))
            .collect();
        wanted.sort_unstable();
        let added = |text: &str| -> Result<Vec<String>> {
            let mut targets: Vec<String> =
                ci_targets(text)?.into_iter().map(String::from).collect();
            targets.sort_unstable();
            Ok(targets)
        };
        assert_eq!(wanted, ["aarch64-apple-darwin", "x86_64-pc-windows-msvc"]);
        let wanted: Vec<String> = wanted.into_iter().map(String::from).collect();
        assert_eq!(added(&workflow), Ok(wanted.clone()));

        // The controls: a copy of the text with another target's name, a target missing, or one
        // too many fails it; so do a toolchain of its own and a second rustup line.
        let line = "rustup target add aarch64-apple-darwin x86_64-pc-windows-msvc";
        assert!(workflow.contains(line));
        for (wrong, error) in [
            (
                "rustup target add aarch64-unknown-linux-gnu x86_64-pc-windows-msvc",
                false,
            ),
            ("rustup target add aarch64-apple-darwin", false),
            (
                "rustup target add aarch64-apple-darwin x86_64-pc-windows-msvc x86_64-apple-darwin",
                false,
            ),
            (
                "rustup target add --toolchain 1.99.0 aarch64-apple-darwin x86_64-pc-windows-msvc",
                true,
            ),
            (
                "rustup +1.99.0 target add aarch64-apple-darwin x86_64-pc-windows-msvc",
                true,
            ),
        ] {
            let result = added(&workflow.replace(line, wrong));
            assert_ne!(result, Ok(wanted.clone()), "{wrong}");
            assert_eq!(result.is_err(), error, "{wrong}");
        }
        let again = workflow.replace(line, &format!("{line}\n      - run: rustup show"));
        assert!(ci_targets(&again).is_err());
    }

    /// A Windows function that calls an overflow panic, in COFF's forms as rustc writes them.
    fn coff(load: &str) -> String {
        format!(
            "\t.def\t_RNvNtCs0_9vnbf_sign7mldsa873ntt;\n\t.scl\t3;\n\t.type\t32;\n\t.endef\n\
             \t.section\t.text,\"xr\",one_only,_RNvNtCs0_9vnbf_sign7mldsa873ntt,unique,0\n\
             \t.p2align\t4\n_RNvNtCs0_9vnbf_sign7mldsa873ntt:\n\
             .seh_proc _RNvNtCs0_9vnbf_sign7mldsa873ntt\n\tpushq\t%rsi\n\t.seh_pushreg %rsi\n\
             \tsubq\t$1, %rdx\n\tjb\t.LBB0_2\n\tretq\n.LBB0_2:\n.Ltmp0:\n{load}\
             \tcallq\t{PANIC}\n\tud2\n\t.seh_endproc\n\n\
             \t.section\t.rdata,\"dr\",one_only,anon.t.0,unique,1\nanon.t.0:\n\
             \t.asciz\t\"/opt/toolchain/pinned/lib/rustlib/src/rust/library/core\\\\src\\\\iter\\\\adapters\\\\enumerate.rs\"\n\
             \t.section\t.rdata,\"dr\",one_only,anon.t.1,unique,2\n\t.p2align\t3, 0x0\nanon.t.1:\n\
             \t.quad\tanon.t.0\n\t.quad\t86\n\t.long\t82\n\t.long\t9\n"
        )
    }

    #[test]
    fn a_windows_call_s_place_is_read_from_rcx_in_coff_s_forms() {
        let r = one(&coff("\tleaq\tanon.t.1(%rip), %rcx\n"), &WINDOWS);
        assert_eq!(r.function, "_RNvNtCs0_9vnbf_sign7mldsa873ntt");
        assert_eq!(
            r.place,
            Ok(Place {
                library: true,
                file: "core/src/iter/adapters/enumerate.rs".into(),
                line: 82,
                column: 9,
            })
        );
        // Loaded into Linux's first-argument register, it is not Windows' first argument.
        assert!(
            one(&coff("\tleaq\tanon.t.1(%rip), %rdi\n"), &WINDOWS)
                .place
                .is_err()
        );
        let listing =
            read(&coff("\tleaq\tanon.t.1(%rip), %rcx\n"), &WINDOWS, LIBRARY).expect("read");
        assert_eq!(
            (
                listing.functions,
                listing.signer_functions,
                listing.funclets
            ),
            (1, 1, 0)
        );
    }

    #[test]
    fn a_file_of_the_standard_library_is_named_from_library_on_and_only_under_a_known_prefix() {
        let named = |file: &str| normalised(file, LIBRARY);
        let core = Ok(("core/src/iter/adapters/enumerate.rs".to_string(), true));
        for host in [
            "/opt/toolchain/pinned/lib/rustlib/src/rust/library/core\\src\\iter\\adapters\\enumerate.rs",
            "/opt/toolchain/pinned/lib/rustlib/src/rust/library/core/src/iter/adapters/enumerate.rs",
            "/rustc/0123456789abcdef0123456789abcdef01234567/library/core/src/iter/adapters/enumerate.rs",
        ] {
            assert_eq!(named(host), core, "{host}");
        }
        // Any other absolute path is refused, so no file of another place can match a pin.
        for elsewhere in [
            "/srv/projects/library/core/src/iter/adapters/enumerate.rs",
            "/opt/toolchain/other/lib/rustlib/src/rust/library/core/src/iter/adapters/enumerate.rs",
            "/rustc/not-a-commit/library/core/src/iter/adapters/enumerate.rs",
            "/rustc/0123456789abcdef0123456789abcdef01234567/core/src/iter/adapters/enumerate.rs",
            "C:\\toolchain\\library\\core\\src\\iter\\adapters\\enumerate.rs",
        ] {
            let refused = named(elsewhere).expect_err(elsewhere);
            // A refusal names no part of the path.
            assert!(
                !refused.contains("toolchain/") && !refused.contains("projects"),
                "{refused}"
            );
        }
        // The repository's own files are named as they are, and are never the library's: a file
        // of the repository whose path ends like a library file cannot match a library pin.
        assert_eq!(
            named("developer-tools/vnbf-sign/src/mldsa87.rs"),
            Ok((
                "developer-tools/vnbf-sign/src/mldsa87.rs".to_string(),
                false
            ))
        );
        assert_eq!(
            named("core/src/iter/adapters/enumerate.rs"),
            Ok(("core/src/iter/adapters/enumerate.rs".to_string(), false))
        );
    }

    /// A place of the standard library's, as the Windows pin names it.
    fn enumerate() -> Place {
        Place {
            library: true,
            file: "core/src/iter/adapters/enumerate.rs".into(),
            line: 82,
            column: 9,
        }
    }

    /// A listing with the given panic at `place`, in each of `functions`.
    fn listing_in(place: &Place, panic: &str, functions: &[&str]) -> Listing {
        Listing {
            functions: 1,
            signer_functions: 1,
            funclets: 0,
            references: functions
                .iter()
                .map(|f| Reference {
                    function: (*f).to_string(),
                    panic: panic.into(),
                    place: Ok(place.clone()),
                })
                .collect(),
        }
    }

    const KEY_FROM_SEED: &str =
        "_RNvMs1_NtCs9XXQEGvtCIZ_9vnbf_sign7mldsa87NtB5_10SigningKey9from_seed";
    const SIGN: &str = "_RNvMs1_NtCs9XXQEGvtCIZ_9vnbf_sign7mldsa87NtB5_10SigningKey4sign";

    #[test]
    fn a_pin_holds_on_its_own_targets_and_in_its_own_functions_only() {
        let add = "panic_const_add_overflow";
        let windows = |functions: &[&str]| {
            let mut listing = listing_in(&enumerate(), add, functions);
            listing
                .references
                .extend(listing_in(&the_place(), "panic_const_sub_overflow", &["f"]).references);
            listing
        };
        // As pinned: on Windows, in ML-DSA's key derivation from a seed.
        let (lines, refusals) = judge(
            &[(WINDOWS, windows(&[KEY_FROM_SEED, KEY_FROM_SEED]))],
            PINNED,
        );
        assert_eq!(refusals, Vec::<String>::new());
        assert!(
            lines[0].contains("enumerate.rs:82:9 (in the standard library) x2 (pinned)"),
            "{lines:?}"
        );
        // In a function the pin does not list.
        let (_, refusals) = judge(&[(WINDOWS, windows(&[KEY_FROM_SEED, SIGN]))], PINNED);
        assert_eq!(refusals.len(), 1, "{refusals:?}");
        assert!(
            refusals[0].contains("a function its pin does not list") && refusals[0].contains(SIGN)
        );
        // On a target it does not list.
        let mut linux = listing_in(&enumerate(), add, &[KEY_FROM_SEED]);
        linux
            .references
            .extend(listing_in(&the_place(), "panic_const_sub_overflow", &["f"]).references);
        let (_, refusals) = judge(&[(LINUX, linux)], PINNED);
        assert_eq!(refusals.len(), 1, "{refusals:?}");
        assert!(refusals[0].contains("not pinned on this target"));
        // Missing on its own target.
        let (_, refusals) = judge(&[(WINDOWS, windows(&[]))], PINNED);
        assert_eq!(refusals.len(), 1, "{refusals:?}");
        assert!(refusals[0].contains("is not in the machine code"));
        // The same file, line and column in the repository is not the library's place.
        let repository = Place {
            library: false,
            ..enumerate()
        };
        let mut lookalike = listing_in(&repository, add, &[KEY_FROM_SEED]);
        lookalike
            .references
            .extend(listing_in(&enumerate(), add, &[KEY_FROM_SEED]).references);
        lookalike
            .references
            .extend(listing_in(&the_place(), "panic_const_sub_overflow", &["f"]).references);
        let (_, refusals) = judge(&[(WINDOWS, lookalike)], PINNED);
        assert_eq!(refusals.len(), 1, "{refusals:?}");
        assert!(refusals[0].contains("not pinned"));
    }

    #[test]
    fn every_pin_names_targets_of_the_one_list_and_a_library_pin_names_its_functions() {
        for p in PINNED {
            assert!(!p.targets.is_empty(), "{p:?}");
            assert!(
                p.targets
                    .iter()
                    .all(|t| TARGETS.iter().any(|x| x.triple == *t)),
                "{p:?}"
            );
            assert_eq!(p.library, !p.functions.is_empty(), "{p:?}");
        }
        assert!(is_function(
            KEY_FROM_SEED,
            &["vnbf_sign", "mldsa87", "SigningKey", "from_seed"]
        ));
        assert!(!is_function(
            SIGN,
            &["vnbf_sign", "mldsa87", "SigningKey", "from_seed"]
        ));
        assert!(!is_function(
            KEY_FROM_SEED,
            &["vnbf_sign", "mldsa87", "SigningKey"]
        ));
        assert!(!is_function(KEY_FROM_SEED, &[]));
    }

    #[test]
    fn a_target_the_toolchain_lacks_is_refused_with_the_command_that_adds_it() {
        let root = env::temp_dir().join(format!("xtask-signer-overflow-{}", std::process::id()));
        let lib = root
            .join("lib")
            .join("rustlib")
            .join("x86_64-unknown-linux-gnu")
            .join("lib");
        fs::create_dir_all(&lib).expect("a scratch sysroot");
        fs::write(lib.join("libcore-0123.rlib"), b"").expect("a core library");
        assert_eq!(installed(&root, "x86_64-unknown-linux-gnu"), Ok(()));
        let refused = installed(&root, "aarch64-apple-darwin").expect_err("refused");
        assert!(
            refused.contains("`rustup target add aarch64-apple-darwin`"),
            "{refused}"
        );
        fs::remove_dir_all(&root).expect("the scratch sysroot removed");
    }

    // ---------------------------------------------------------------- TASKS item 347

    /// The path [`demangle`] writes for `symbol`, and its crate.
    fn named(symbol: &str) -> Option<(String, String)> {
        demangle(symbol).map(|n| (n.path, n.krate))
    }

    #[test]
    fn demangle_reads_the_rustc_book_s_v0_examples() {
        let path = |symbol: &str| demangle(symbol).map(|n| n.path);
        for (symbol, want) in [
            (
                "_RNvMsr_NtCs3ssYzQotkvD_3std4pathNtB5_7PathBuf3newCs15kBYyAo9fc_7mycrate",
                "<std::path::PathBuf>::new",
            ),
            ("_RNvCs15kBYyAo9fc_7mycrate7example", "mycrate::example"),
            (
                "_RNvMs_Cs4Cv8Wi1oAIB_7mycrateNtB4_7Example3foo",
                "<mycrate::Example>::foo",
            ),
            (
                "_RNvXCs15kBYyAo9fc_7mycrateNtB2_7ExampleNtB2_5Trait3foo",
                "<mycrate::Example as mycrate::Trait>::foo",
            ),
            (
                "_RNvYNtCs15kBYyAo9fc_7mycrate7ExampleNtB4_5Trait7exampleB4_",
                "<mycrate::Example as mycrate::Trait>::example",
            ),
            (
                "_RNCNvCsgStHSCytQ6I_7mycrate4main0B3_",
                "mycrate::main::{closure#0}",
            ),
            (
                "_RNCNvCsgStHSCytQ6I_7mycrate4mains_0B3_",
                "mycrate::main::{closure#1}",
            ),
            (
                "_RINvCsgStHSCytQ6I_7mycrate7examplelKj1_EB2_",
                "mycrate::example::<i32, 1>",
            ),
            (
                "_RINvCs7qp2U7fqm6G_7mycrate7exampleFG0_RL1_hRL0_tEuEB2_",
                "mycrate::example::<fn(&'2 u8, &'1 u16)>",
            ),
            (
                "_RINvCs7qp2U7fqm6G_7mycrate7exampleKy12345678_EB2_",
                "mycrate::example::<305419896>",
            ),
            (
                "_RNvNvMCsd9PVOYlP1UU_7mycrateINtB4_7ExamplepKpE3foo14EXAMPLE_STATIC",
                "<mycrate::Example::<_, _>>::foo::EXAMPLE_STATIC",
            ),
            (
                "_RINvCs7qp2U7fqm6G_7mycrate7exampleAtj8_EB2_",
                "mycrate::example::<[u16; 8]>",
            ),
            (
                "_RINvCs7qp2U7fqm6G_7mycrate7exampleNtB2_7ExampleBw_EB2_",
                "mycrate::example::<mycrate::Example, mycrate::Example>",
            ),
            (
                "_RINvMsY_NtCseXNvpPnDBDp_3std4pathNtB6_4Path3neweECs7qp2U7fqm6G_7mycrate",
                "<std::path::Path>::new::<str>",
            ),
            (
                "_RNvNvNvCs7qp2U7fqm6G_7mycrate7EXAMPLE7___getit5___KEY$tlv$init",
                "mycrate::EXAMPLE::__getit::__KEY",
            ),
        ] {
            assert_eq!(path(symbol).as_deref(), Some(want), "{symbol}");
        }
        // The crate a trait definition's path is rooted in is the trait's, and an impl's is its
        // parent's, whatever crate its type is from.
        assert_eq!(
            named("_RNvXNtCs1_15intuence_crypto6sha512NtB2_6Sha512NtNtCs2_4core3fmt5Debug3fmt"),
            Some((
                "<intuence_crypto::sha512::Sha512 as core::fmt::Debug>::fmt".into(),
                "intuence_crypto".into()
            ))
        );
    }

    #[test]
    fn demangle_names_one_function_alike_on_every_target_and_refuses_what_it_does_not_read() {
        // The same function as each target's build names it: three crate disambiguators,
        // Mach-O's extra `_`, and a generic with its instantiating crate.
        let paths: Vec<Option<(String, String)>> = [
            "_RNvMs0_NtCs8j91PypZQFg_15intuence_crypto4sha3NtB5_11ShakeReader7squeeze",
            "_RNvMs0_NtCse3DQnBqmfuG_15intuence_crypto4sha3NtB5_11ShakeReader7squeeze",
            "__RNvMs0_NtCsjhv3wLOKQDr_15intuence_crypto4sha3NtB5_11ShakeReader7squeeze",
        ]
        .into_iter()
        .map(named)
        .collect();
        assert!(paths.iter().all(|p| *p == paths[0]), "{paths:?}");
        assert_eq!(
            paths[0],
            Some((
                "<intuence_crypto::sha3::ShakeReader>::squeeze".into(),
                "intuence_crypto".into()
            ))
        );
        assert_eq!(
            named(
                "_RINvMNtCs8j91PypZQFg_15intuence_crypto5blockINtB3_11BlockBufferKj88_E6update\
                 NCNvMNtB5_4sha3INtB1h_6SpongeKB10_E6update0EB5_"
            ),
            Some((
                "<intuence_crypto::block::BlockBuffer::<136>>::update::<<intuence_crypto::sha3::\
                 Sponge::<136>>::update::{closure#0}>"
                    .into(),
                "intuence_crypto".into()
            ))
        );
        // A generic of `intuence-crypto`'s instantiated in the signer is still its function.
        assert_eq!(
            named("_RINvNtCs1_15intuence_crypto5block4copyhECs2_9vnbf_sign"),
            Some((
                "intuence_crypto::block::copy::<u8>".into(),
                "intuence_crypto".into()
            ))
        );
        for refused in [
            "memcpy",
            "_memcpy",
            "_ZN15intuence_crypto6sha5126Sha5126digest17h0123456789abcdefE",
            // An encoding version, a Punycode identifier, a tag not in the grammar.
            "_R0NvCs1_7mycrate7example",
            "_RNvNtCs1_7mycrateu8gdel_5qa4bach",
            "_RNvCs1_7mycrateQ",
            // A back reference that does not point back, and one to itself.
            "_RNvB9_7example",
            "_RNvB2_7example",
            // A name cut short, and bytes after the path that are no crate and no suffix.
            "_RNvCs1_7mycrate7exam",
            "_RNvCs1_7mycrate7example!",
            // A constant this reading does not cover, and a bool that is neither value.
            "_RINvCs1_7mycrate7exampleKAhj1_EE",
            "_RINvCs1_7mycrate7exampleKb2_E",
        ] {
            assert_eq!(demangle(refused), None, "{refused}");
        }
        // Nesting past the limit is refused, not followed.
        let deep = format!(
            "_R{}Cs1_7mycrate{}",
            "Nv".repeat(NESTING + 1),
            "1f".repeat(NESTING + 1)
        );
        assert_eq!(demangle(&deep), None);
        let shallow = format!("_R{}Cs1_7mycrate{}", "Nv".repeat(8), "1f".repeat(8));
        assert_eq!(
            demangle(&shallow).map(|n| n.path),
            Some(format!("mycrate{}", "::f".repeat(8)))
        );
    }

    /// A symbol of `intuence-crypto`: a method of `ty` in `module`, or a function of `module`.
    fn crypto(module: &str, ty: Option<&str>, function: &str) -> String {
        let id = |s: &str| format!("{}{s}", s.len());
        match ty {
            // `B5_` is the module's path, at offset 6 after `_R`.
            Some(ty) => format!(
                "_RNvMs0_NtCs1_15intuence_crypto{}NtB5_{}{}",
                id(module),
                id(ty),
                id(function)
            ),
            None => format!("_RNvNtCs1_15intuence_crypto{}{}", id(module), id(function)),
        }
    }

    /// A function of the signer's.
    fn signer(function: &str) -> String {
        format!("_RNvNtCs2_9vnbf_sign7ed25519{}{function}", function.len())
    }

    /// An ELF function with `body`.
    fn elf(name: &str, body: &str) -> String {
        format!(
            "\t.section\t.text.{name},\"ax\",@progbits\n\t.globl\t{name}\n\t.type\t{name},@function\n\
             {name}:\n\t.cfi_startproc\n{body}.Lfunc_end_{name}:\n\t.cfi_endproc\n"
        )
    }

    /// A Mach-O function with `body`, its name given without Mach-O's extra `_`.
    fn macho(name: &str, body: &str) -> String {
        format!(
            "\t.globl\t_{name}\n\t.p2align\t2\n_{name}:\n\t.cfi_startproc\n{body}\t.cfi_endproc\n"
        )
    }

    /// A COFF function with `body`: with `.seh_proc` if it has a frame, without it for a leaf.
    fn coff_function(name: &str, body: &str, frame: bool) -> String {
        let (open, close) = if frame {
            (format!(".seh_proc {name}\n"), "\t.seh_endproc\n")
        } else {
            (String::new(), "")
        };
        format!(
            "\t.def\t{name};\n\t.scl\t2;\n\t.type\t32;\n\t.endef\n\
             \t.section\t.text,\"xr\",one_only,{name},unique,0\n\t.globl\t{name}\n\t.p2align\t4\n\
             {name}:\n{open}{body}{close}"
        )
    }

    const MACHO_TEXT: &str = "\t.section\t__TEXT,__text,regular,pure_instructions\n";

    #[test]
    fn functions_and_aliases_are_read_in_each_object_format() {
        let (a, b) = (
            crypto("sha512", None, "compress"),
            crypto("keccak", None, "f1600"),
        );
        // ELF: a data section between two functions ends the first; an alias.
        let text = format!(
            "\t.text\n{}\t.section\t.rodata.cst16,\"aM\",@progbits,16\n.LCPI0_0:\n\t.quad\t1\n{}\
             {b}x = {b}\n",
            elf(&a, "\tje\t.LBB0_1\n.LBB0_1:\n\tretq\n"),
            elf(&b, "\tretq\n")
        );
        let code = functions_of(&text, &LINUX).expect("read");
        let shown: Vec<(&str, usize)> = code
            .functions
            .iter()
            .map(|(n, r)| {
                (
                    *n,
                    r.clone()
                        .filter(|i| operation(code.lines[*i]).is_some())
                        .count(),
                )
            })
            .collect();
        assert_eq!(shown, [(a.as_str(), 2), (b.as_str(), 1)]);
        assert_eq!(code.aliases, [(format!("{b}x").as_str(), b.as_str())]);

        // COFF: a leaf with no `.seh_proc` is a function of its own, and `@feat.00 = 0` is an
        // assignment, not an instruction.
        let text = format!(
            "\t.text\n\t.def\t@feat.00;\n\t.scl\t3;\n\t.type\t0;\n\t.endef\n\t.globl\t@feat.00\n\
             @feat.00 = 0\n{}{}\t.section\t.rdata,\"dr\",one_only,__xmm@00ff,unique,2\n\
             __xmm@00ff:\n\t.quad\t255\n",
            coff_function(
                &a,
                "\tpushq\t%rsi\n\tje\t.LBB0_2\n.LBB0_2:\n\tpopq\t%rsi\n\tretq\n",
                true
            ),
            coff_function(&b, "\tjb\t.LBB1_1\n.LBB1_1:\n\tretq\n", false)
        );
        let code = functions_of(&text, &WINDOWS).expect("read");
        let names: Vec<&str> = code.functions.iter().map(|(n, _)| *n).collect();
        assert_eq!(names, [a.as_str(), b.as_str()]);
        // A funclet, the code unwinding runs for a function, is a function of its own; in
        // `intuence-crypto`'s code its name is not read, so the reading fails there.
        let funclet = format!("?dtor$1@?0?{a}@4HA");
        let with_funclet = format!(
            "{text}\t.text\n\t.p2align\t4\n\"{funclet}\":\n.seh_proc \"{funclet}\"\n.LBB0_9:\n\tpushq\t%rbp\n\
             \tcallq\t{b}\n\tpopq\t%rbp\n\tretq\n\t.seh_endproc\n"
        );
        let code = functions_of(&with_funclet, &WINDOWS).expect("read");
        assert_eq!(
            code.functions.last().map(|(n, _)| *n),
            Some(funclet.as_str())
        );
        assert_eq!(funclet_parent(&funclet), Some(a.as_str()));
        assert_eq!(funclet_parent("?dtor$1@?0?@4HA"), None);
        assert_eq!(funclet_parent(&a), None);
        // Read with its function, and what it calls with it.
        let h = hashing(
            &signer_calling(&WINDOWS, &[format!("callq\t{a}")]),
            &with_funclet,
            &WINDOWS,
            LIBRARY,
            CALLS,
        )
        .expect("read");
        let read: Vec<(&str, &str)> = h
            .read
            .iter()
            .map(|(p, r)| (p.as_str(), r.why.as_str()))
            .collect();
        assert_eq!(
            read,
            [
                (
                    "intuence_crypto::keccak::f1600",
                    "reached from intuence_crypto::sha512::compress::{funclet#0}"
                ),
                ("intuence_crypto::sha512::compress", "called by the signer"),
                (
                    "intuence_crypto::sha512::compress::{funclet#0}",
                    "the unwinding funclet of intuence_crypto::sha512::compress"
                ),
            ]
        );
        // The funclet of a function not read is not read, and is no error.
        let h = hashing(
            &signer_calling(&WINDOWS, &[format!("callq\t{b}")]),
            &with_funclet,
            &WINDOWS,
            LIBRARY,
            CALLS,
        )
        .expect("read");
        assert_eq!(
            h.read.keys().collect::<Vec<_>>(),
            ["intuence_crypto::keccak::f1600"]
        );
        assert_eq!(
            branch_count(&code.lines, code.functions[1].1.clone(), Arch::X86_64),
            1
        );
        assert!(code.aliases.is_empty());

        // Mach-O: `ltmp`, `L` and `l` labels are the assembler's own.
        let text = format!(
            "{MACHO_TEXT}ltmp0:\n{}{}\t.section\t__TEXT,__const\nl_anon.0:\n\t.byte\t1\n",
            macho(
                &a,
                "Lloh0:\n\tadrp\tx8, l_anon.0@PAGE\n\tcbz\tx0, LBB0_2\nLBB0_2:\n\tret\n"
            ),
            macho(&b, "\tret\n")
        );
        let code = functions_of(&text, &MAC).expect("read");
        let names: Vec<&str> = code.functions.iter().map(|(n, _)| *n).collect();
        assert_eq!(names, [format!("_{a}"), format!("_{b}")]);
        assert_eq!(
            branch_count(&code.lines, code.functions[0].1.clone(), Arch::Aarch64),
            1
        );

        // An instruction outside every function, or after a switch to data, fails the reading;
        // so does a label defined twice.
        assert!(functions_of("\t.text\n\tretq\n", &LINUX).is_err());
        let after_data = format!("{}\t.section\t.rodata,\"a\"\n\tretq\n", elf(&a, "\tretq\n"));
        assert!(functions_of(&after_data, &LINUX).is_err());
        let back = format!(
            "{}\t.pushsection\t.rodata\n\t.popsection\n\tretq\n",
            elf(&a, "")
        );
        assert!(functions_of(&back, &LINUX).is_err());
        let twice = format!("\t.text\n{}{}", elf(&a, "\tretq\n"), elf(&a, "\tretq\n"));
        assert!(functions_of(&twice, &LINUX).is_err());
    }

    #[test]
    fn branches_are_counted_by_each_architecture_s_mnemonics() {
        let x86 = "\tje\tA\n\tjne\tA\n\tjb\tA\n\tjae\tA\n\tjs\tA\n\tjrcxz\tA\n\tjmp\tA\n\tjmpq\t*%rax\n\
                   \tcallq\tf\n\tcmovneq\t%rax, %rbx\n\tretq\n";
        let lines: Vec<&str> = x86.lines().map(|l| code(l, Arch::X86_64)).collect();
        assert_eq!(branch_count(&lines, 0..lines.len(), Arch::X86_64), 6);
        let arm = "\tb.eq\tA\n\tb.ne\tA\n\tbc.lo\tA\n\tcbz\tx0, A\n\tcbnz\tw1, A\n\ttbz\tx2, #3, A\n\
                   \ttbnz\tw3, #0, A\n\tb\tA\n\tbl\tf\n\tbr\tx8\n\tblr\tx9\n\tcsel\tx0, x1, x2, eq\n\
                   \tbrk\t#0x1\n\tret\n";
        let lines: Vec<&str> = arm.lines().map(|l| code(l, Arch::Aarch64)).collect();
        assert_eq!(branch_count(&lines, 0..lines.len(), Arch::Aarch64), 7);
    }

    #[test]
    fn a_call_through_a_register_must_go_to_symbols_loaded_from_the_got() {
        let run = |body: &str, target: &Target| {
            let lines: Vec<&str> = body.lines().map(|l| code(l, target.arch)).collect();
            indirect(&lines, 0..lines.len(), target)
        };
        // x86-64: a GOT load hoisted out of the block, the register saved and restored.
        let hoisted = "\tpushq\t%r15\n\tmovq\tmemcpy@GOTPCREL(%rip), %r15\n\tcallq\t*%r15\n\
                       \tcallq\t*%r15\n\tpopq\t%r15\n\tretq\n";
        assert_eq!(
            run(hoisted, &LINUX),
            vec![
                Ok(vec!["memcpy".to_string()]),
                Ok(vec!["memcpy".to_string()])
            ]
        );
        // A call through the GOT by name, and a direct call, are not indirect.
        assert!(run("\tcallq\t*memset@GOTPCREL(%rip)\n\tcallq\tf\n", &LINUX).is_empty());
        // Written any other way, through memory, or never loaded: the target is not named.
        for body in [
            "\tmovq\tmemcpy@GOTPCREL(%rip), %rbx\n\tmovq\t(%rdi), %rbx\n\tcallq\t*%rbx\n",
            "\tmovq\tmemcpy@GOTPCREL(%rip), %rbx\n\tmovl\t%eax, %ebx\n\tcallq\t*%rbx\n",
            "\tmovq\tmemcpy@GOTPCREL(%rip), %rbx\n\txchgq\t%rbx, %rax\n\tcallq\t*%rbx\n",
            "\tmovq\tmemcpy@GOTPCREL(%rip), %rax\n\tjmpq\t*16(%rax)\n",
            "\tcallq\t*%rax\n",
        ] {
            let found = run(body, &LINUX);
            assert!(found.len() == 1 && found[0].is_err(), "{body}: {found:?}");
        }
        // aarch64: a GOT load in two steps; a restore from the stack is not one.
        let got = "\tadrp\tx8, _memcpy@GOTPAGE\n\tldr\tx8, [x8, _memcpy@GOTPAGEOFF]\n\tblr\tx8\n";
        assert_eq!(run(got, &MAC), vec![Ok(vec!["_memcpy".to_string()])]);
        let restored = format!("{got}\tldp\tx29, x8, [sp, #16]\n");
        assert!(run(&restored, &MAC)[0].is_err());
        assert!(run("\tbr\tx9\n", &MAC)[0].is_err());
        assert!(run("\tbrk\t#0x1\n\tbl\t_f\n\tb\tLBB0_1\n", &MAC).is_empty());
    }

    /// A signer that calls `calls` (each `(mnemonic and operand prefix, symbol, suffix)`) from one
    /// function, as `target` writes it.
    fn signer_calling(target: &Target, calls: &[String]) -> String {
        let body: String = calls.iter().map(|c| format!("\t{c}\n")).collect();
        let f = signer("sign");
        match target.triple {
            "aarch64-apple-darwin" => {
                format!("{MACHO_TEXT}{}", macho(&f, &format!("{body}\tret\n")))
            }
            "x86_64-pc-windows-msvc" => {
                format!(
                    "\t.text\n{}",
                    coff_function(&f, &format!("{body}\tretq\n"), true)
                )
            }
            _ => format!("\t.text\n{}", elf(&f, &format!("{body}\tretq\n"))),
        }
    }

    #[test]
    fn calls_into_intuence_crypto_are_found_in_each_target_s_forms() {
        let digest = crypto("sha512", Some("Sha512"), "digest");
        let update = crypto("sha3", Some("Shake256"), "update");
        let squeeze = crypto("sha3", Some("ShakeReader"), "squeeze");
        let other = "_RNvNtCs3_4core3ptr13drop_in_place".to_string();
        let crypto_text = |target: &Target| -> String {
            let fs = [&digest, &update, &squeeze];
            match target.arch {
                Arch::Aarch64 => {
                    let mut t = MACHO_TEXT.to_string();
                    for f in fs {
                        t += &macho(f, "\tret\n");
                    }
                    t
                }
                Arch::X86_64 => {
                    let mut t = "\t.text\n".to_string();
                    for f in fs {
                        t += &elf(f, "\tretq\n");
                    }
                    t
                }
            }
        };
        let forms: [(&Target, Vec<String>); 3] = [
            (
                &LINUX,
                vec![
                    format!("callq\t*{digest}@GOTPCREL(%rip)"),
                    format!("movq\t{update}@GOTPCREL(%rip), %rbx"),
                    "callq\t*%rbx".into(),
                    format!("jmpq\t*{squeeze}@GOTPCREL(%rip)"),
                    format!("callq\t{other}@PLT"),
                ],
            ),
            (
                &WINDOWS,
                vec![
                    format!("callq\t{digest}"),
                    format!("callq\t{update}"),
                    format!("jmp\t{squeeze}"),
                    format!("callq\t{other}"),
                ],
            ),
            (
                &MAC,
                vec![
                    format!("bl\t_{digest}"),
                    format!("adrp\tx8, _{update}@GOTPAGE"),
                    format!("ldr\tx8, [x8, _{update}@GOTPAGEOFF]"),
                    "blr\tx8".into(),
                    format!("b\t_{squeeze}"),
                    format!("bl\t_{other}"),
                ],
            ),
        ];
        for (target, calls) in forms {
            let signer_text = signer_calling(target, &calls);
            let h =
                hashing(&signer_text, &crypto_text(target), target, LIBRARY, CALLS).expect("read");
            let paths: Vec<&str> = h.calls.keys().map(String::as_str).collect();
            assert_eq!(
                paths,
                [
                    "<intuence_crypto::sha3::Shake256>::update",
                    "<intuence_crypto::sha3::ShakeReader>::squeeze",
                    "<intuence_crypto::sha512::Sha512>::digest",
                ],
                "{}",
                target.triple
            );
            assert!(h.calls.values().all(Option::is_some), "{h:?}");
            assert!(h.unread.is_empty());
        }
        // A reference naming the crate that cannot be read is kept as such, not dropped.
        let legacy = "_ZN15intuence_crypto6sha5126Sha5126digest17h0123456789abcdefE";
        let text = signer_calling(&LINUX, &[format!("callq\t*{legacy}@GOTPCREL(%rip)")]);
        let h = hashing(&text, &crypto_text(&LINUX), &LINUX, LIBRARY, CALLS).expect("read");
        assert!(h.calls.is_empty());
        assert_eq!(h.unread.iter().collect::<Vec<_>>(), [legacy]);
    }

    /// `intuence-crypto`'s code for the closure's tests, on Linux: a digest that calls its
    /// compression; an update whose symbol is an alias of another's, which uses a block buffer;
    /// a public-only update with a helper of its own; and a function nothing calls.
    fn crypto_closure_text() -> String {
        let compress = crypto("sha512", None, "compress");
        let block = crypto("block", None, "update");
        let helper = crypto("sha3", None, "helper");
        let shared = crypto("sha3", Some("Sha3_256"), "update");
        [
            elf(
                &crypto("sha512", Some("Sha512"), "digest"),
                &format!(
                    "\tje\t.LBB0_1\n\tcallq\t{compress}\n.LBB0_1:\n\tcallq\t*memcpy@GOTPCREL(%rip)\n\
                     \tleaq\t.Lanon.0(%rip), %rax\n\tretq\n"
                ),
            ),
            elf(&compress, "\tjb\t.LBB1_1\n\tja\t.LBB1_1\n.LBB1_1:\n\tretq\n"),
            elf(&shared, &format!("\tjmp\t{block}\n")),
            elf(&block, "\tjne\t.LBB3_1\n.LBB3_1:\n\tretq\n"),
            elf(
                &crypto("sha3", Some("Shake128"), "update"),
                &format!("\tcallq\t{helper}\n\tretq\n"),
            ),
            elf(&helper, "\tje\t.LBB5_1\n.LBB5_1:\n\tretq\n"),
            elf(&crypto("sha256", None, "unused"), "\tretq\n"),
            format!(
                "{} = {shared}\n\t.section\t.rodata,\"a\"\n.Lanon.0:\n\t.quad\t0\n",
                crypto("sha3", Some("Shake256"), "update")
            ),
        ]
        .concat()
    }

    /// The reading of a signer that calls `calls` into [`crypto_closure_text`], on Linux.
    fn closure_of(calls: &[&str]) -> Hashing {
        let lines: Vec<String> = calls.iter().map(|c| format!("callq\t{c}")).collect();
        hashing(
            &signer_calling(&LINUX, &lines),
            &crypto_closure_text(),
            &LINUX,
            LIBRARY,
            CALLS,
        )
        .expect("read")
    }

    #[test]
    fn the_reading_follows_secret_taking_calls_through_aliases_and_not_public_only_ones() {
        let h = closure_of(&[
            &crypto("sha512", Some("Sha512"), "digest"),
            &crypto("sha3", Some("Shake256"), "update"),
            &crypto("sha3", Some("Shake128"), "update"),
        ]);
        let read: Vec<(&str, &str, usize)> = h
            .read
            .iter()
            .map(|(p, r)| (p.as_str(), r.why.as_str(), r.branches))
            .collect();
        assert_eq!(
            read,
            [
                (
                    "<intuence_crypto::sha3::Sha3_256>::update",
                    "called by the signer as <intuence_crypto::sha3::Shake256>::update, an \
                     alias of it",
                    0
                ),
                (
                    "<intuence_crypto::sha512::Sha512>::digest",
                    "called by the signer",
                    1
                ),
                (
                    "intuence_crypto::block::update",
                    "reached from <intuence_crypto::sha3::Sha3_256>::update",
                    1
                ),
                (
                    "intuence_crypto::sha512::compress",
                    "reached from <intuence_crypto::sha512::Sha512>::digest",
                    2
                ),
            ]
        );
        // The public-only update, its helper and the function nothing calls are not read; the
        // copy routine is outside the code read, and the crate's own data is not.
        assert_eq!(h.outside.iter().collect::<Vec<_>>(), ["memcpy"]);
        assert_eq!(
            h.calls.get("<intuence_crypto::sha3::Shake256>::update"),
            Some(&Some(
                "<intuence_crypto::sha3::Sha3_256>::update".to_string()
            ))
        );
        // A call not classified is followed as a secret-taking one, so its reading is shown.
        let h = closure_of(&[&crypto("sha3", None, "helper")]);
        assert!(
            h.read.contains_key("intuence_crypto::sha3::helper"),
            "{h:?}"
        );
        // A call of a function the assembly does not define runs nothing.
        let h = closure_of(&[&crypto("sha3", None, "missing")]);
        assert_eq!(h.calls.values().collect::<Vec<_>>(), [&None]);
        assert!(h.read.is_empty());
    }

    #[test]
    fn a_function_of_intuence_crypto_in_the_signer_s_own_code_is_read() {
        let copy = "_RINvNtCs1_15intuence_crypto5block4copyhECs2_9vnbf_sign";
        let text = format!(
            "{}{}",
            signer_calling(&LINUX, &[format!("callq\t{copy}")]),
            elf(copy, "\tje\t.LBB9_1\n.LBB9_1:\n\tretq\n")
        );
        let h = hashing(&text, &crypto_closure_text(), &LINUX, LIBRARY, CALLS).expect("read");
        let read = &h.read["intuence_crypto::block::copy::<u8> (in the signer)"];
        assert_eq!(
            (read.why.as_str(), read.branches),
            ("compiled into the signer's own code", 1)
        );
    }

    /// A call list of one secret-taking call, for the judge's tests.
    const ONE_CALL: &[Call] = &[Call {
        path: "<intuence_crypto::sha512::Sha512>::digest",
        class: Class::Secret,
        why: "a test",
    }];

    /// The counts kept for [`closure_of`]'s digest, on Linux.
    const DIGEST_KEPT: &[Kept] = &[
        Kept {
            function: "<intuence_crypto::sha512::Sha512>::digest",
            branches: [None, None, Some(1)],
        },
        Kept {
            function: "intuence_crypto::sha512::compress",
            branches: [None, None, Some(2)],
        },
    ];

    #[test]
    fn calls_and_kept_counts_are_held_both_ways() {
        let digest = crypto("sha512", Some("Sha512"), "digest");
        let judged = |h: Hashing, calls: &[Call], kept: &[Kept]| {
            judge_hashing(&[(LINUX, h)], calls, kept, HASHING_PINNED)
        };
        let (lines, refusals) = judged(closure_of(&[&digest]), ONE_CALL, DIGEST_KEPT);
        assert_eq!(refusals, Vec::<String>::new());
        assert!(
            lines[0].starts_with(
                "xtask: signer hashing check (x86_64-unknown-linux-gnu, release): 1 calls into \
                 intuence-crypto, 1 secret-taking; 2 functions read, with 3 conditional branches \
                 and 0 overflow-panic references; 0 refused"
            ),
            "{lines:?}"
        );
        assert!(
            lines
                .iter()
                .any(|l| l.contains("named by the functions read and not read: memcpy"))
        );

        let refused = |h: Hashing, calls: &[Call], kept: &[Kept], words: &[&str]| {
            let (_, refusals) = judged(h, calls, kept);
            assert!(
                refusals.iter().any(|r| words.iter().all(|w| r.contains(w))),
                "{words:?}: {refusals:?}"
            );
        };
        // A count that differs; a function read with no count; a count for one not read.
        let fewer = [
            Kept {
                function: DIGEST_KEPT[0].function,
                branches: [None, None, Some(1)],
            },
            Kept {
                function: DIGEST_KEPT[1].function,
                branches: [None, None, Some(1)],
            },
        ];
        refused(
            closure_of(&[&digest]),
            ONE_CALL,
            &fewer,
            &["compress has 2 conditional branches where 1 are kept"],
        );
        refused(
            closure_of(&[&digest]),
            ONE_CALL,
            &DIGEST_KEPT[..1],
            &["compress is read", "no count is kept"],
        );
        let extra = [
            Kept {
                function: DIGEST_KEPT[0].function,
                branches: [None, None, Some(1)],
            },
            Kept {
                function: DIGEST_KEPT[1].function,
                branches: [None, None, Some(2)],
            },
            Kept {
                function: "intuence_crypto::sha3::helper",
                branches: [None, None, Some(1)],
            },
        ];
        refused(
            closure_of(&[&digest]),
            ONE_CALL,
            &extra,
            &["a count is kept for intuence_crypto::sha3::helper"],
        );
        // A count kept on another target only is not a count here.
        let elsewhere = [
            Kept {
                function: DIGEST_KEPT[0].function,
                branches: [Some(1), Some(1), None],
            },
            Kept {
                function: DIGEST_KEPT[1].function,
                branches: [None, None, Some(2)],
            },
        ];
        refused(
            closure_of(&[&digest]),
            ONE_CALL,
            &elsewhere,
            &["Sha512>::digest is read"],
        );
        // A call not classified, a listed call not made, a call of nothing, no call at all, and
        // a name that is not read.
        let helper = crypto("sha3", None, "helper");
        refused(
            closure_of(&[&digest, &helper]),
            ONE_CALL,
            DIGEST_KEPT,
            &["not classified: intuence_crypto::sha3::helper"],
        );
        refused(
            closure_of(&[&helper]),
            ONE_CALL,
            &[],
            &["the listed call <intuence_crypto::sha512::Sha512>::digest is not in"],
        );
        refused(
            closure_of(&[&digest, &crypto("sha3", None, "missing")]),
            ONE_CALL,
            DIGEST_KEPT,
            &["does not define"],
        );
        refused(
            closure_of(&[]),
            ONE_CALL,
            &[],
            &["calls nothing of intuence-crypto"],
        );
        let mut h = closure_of(&[&digest]);
        h.unread.insert("_ZN15intuence_crypto3odd".into());
        refused(
            h,
            ONE_CALL,
            DIGEST_KEPT,
            &["not read: _ZN15intuence_crypto3odd"],
        );
        // A call through a register whose target cannot be named.
        let mut h = closure_of(&[&digest]);
        h.read
            .get_mut(DIGEST_KEPT[0].function)
            .expect("read")
            .indirect
            .push(Err("`callq *%rax`: no symbol".into()));
        refused(h, ONE_CALL, DIGEST_KEPT, &["cannot name: `callq *%rax`"]);
    }

    #[test]
    fn an_overflow_panic_in_the_hashing_code_read_needs_a_pin() {
        let digest = crypto("sha512", Some("Sha512"), "digest");
        let place = Place {
            library: false,
            file: "security/crypto/src/sha512.rs".into(),
            line: 182,
            column: 15,
        };
        let mut h = closure_of(&[&digest]);
        h.read
            .get_mut("intuence_crypto::sha512::compress")
            .expect("read")
            .references
            .push(Reference {
                function: crypto("sha512", None, "compress"),
                panic: "panic_const_add_overflow".into(),
                place: Ok(place.clone()),
            });
        let (_, refusals) = judge_hashing(&[(LINUX, h)], ONE_CALL, DIGEST_KEPT, HASHING_PINNED);
        assert_eq!(refusals.len(), 1, "{refusals:?}");
        assert!(
            refusals[0].starts_with(
                "signer hashing check (x86_64-unknown-linux-gnu): panic_const_add_overflow at \
                 security/crypto/src/sha512.rs:182:15, in "
            ) && refusals[0].contains("not pinned on this target")
                && refusals[0].ends_with("(TASKS item 347)"),
            "{refusals:?}"
        );
        // Read from the machine code: the hashing code's own call of an overflow panic.
        let compress = crypto("sha512", None, "compress");
        let text = format!(
            "{}\t.section\t.rodata,\"a\",@progbits\n.Lanon.f:\n\t.ascii\t\"security/crypto/src/sha512.rs\"\n\
             .Lanon.l:\n\t.quad\t.Lanon.f\n\t.quad\t29\n\t.long\t182\n\t.long\t15\n",
            [
                elf(&digest, &format!("\tcallq\t{compress}\n\tretq\n")),
                elf(
                    &compress,
                    &format!("\taddq\t%rax, %rbx\n\tjb\t.LBB1_2\n\tretq\n.LBB1_2:\n\tleaq\t.Lanon.l(%rip), %rdi\n\tcallq\t*{PANIC_ADD}@GOTPCREL(%rip)\n"),
                ),
            ]
            .concat()
        );
        let h = hashing(
            &signer_calling(&LINUX, &[format!("callq\t{digest}")]),
            &text,
            &LINUX,
            LIBRARY,
            ONE_CALL,
        )
        .expect("read");
        let r = &h.read["intuence_crypto::sha512::compress"].references;
        assert_eq!(r.len(), 1, "{r:?}");
        assert_eq!(r[0].place, Ok(place));
    }

    #[test]
    fn shake256_s_update_read_apart_from_sha3_256_s_fails_until_it_is_kept() {
        // The kept list counts SHA3-256's update, the body SHAKE256's update runs while the
        // compiler emits the two as one, and keeps no count for SHAKE256's update itself.
        let shared = "<intuence_crypto::sha3::Sha3_256>::update";
        let own = "<intuence_crypto::sha3::Shake256>::update";
        assert!(KEPT.iter().any(|k| k.function == shared));
        assert!(KEPT.iter().all(|k| k.function != own));
        assert!(
            CALLS
                .iter()
                .any(|c| c.path == own && c.class == Class::Secret)
        );
        let sha3 = crypto("sha3", Some("Sha3_256"), "update");
        let shake = crypto("sha3", Some("Shake256"), "update");
        let block = crypto("block", None, "update");
        let bodies = [
            elf(&sha3, &format!("\tjmp\t{block}\n")),
            elf(&block, "\tjne\t.LBB3_1\n.LBB3_1:\n\tretq\n"),
        ]
        .concat();
        let merged = format!("{bodies}{shake} = {sha3}\n");
        let apart = format!("{bodies}{}", elf(&shake, &format!("\tjmp\t{block}\n")));
        let calls = [Call {
            path: own,
            class: Class::Secret,
            why: "a test",
        }];
        let kept = [
            Kept {
                function: shared,
                branches: [None, None, Some(0)],
            },
            Kept {
                function: "intuence_crypto::block::update",
                branches: [None, None, Some(1)],
            },
        ];
        let signer_text = signer_calling(&LINUX, &[format!("callq\t{shake}")]);
        let refusals = |crypto_text: &str| {
            let h = hashing(&signer_text, crypto_text, &LINUX, LIBRARY, &calls).expect("read");
            judge_hashing(&[(LINUX, h)], &calls, &kept, HASHING_PINNED).1
        };
        // The control: merged, as every target's compiler emits them today, nothing is refused.
        assert_eq!(refusals(&merged), Vec::<String>::new());
        // Apart: SHAKE256's update is read with no count kept, and SHA3-256's count is kept for a
        // function no longer read.
        let apart = refusals(&apart);
        assert!(
            apart
                .iter()
                .any(|r| r.contains(&format!("{own} is read")) && r.contains("no count is kept")),
            "{apart:?}"
        );
        assert!(
            apart
                .iter()
                .any(|r| r.contains(&format!("a count is kept for {shared}, which is not read"))),
            "{apart:?}"
        );
    }

    #[test]
    fn a_function_whose_name_is_not_read_fails_the_check_only_if_reached() {
        let digest = crypto("sha512", Some("Sha512"), "digest");
        let compress = crypto("sha512", None, "compress");
        let text = |calls_it: bool| {
            let body = if calls_it {
                "\tcallq\tlocal_helper\n\tretq\n".to_string()
            } else {
                "\tretq\n".to_string()
            };
            [
                elf(&digest, &format!("\tcallq\t{compress}\n\tretq\n")),
                elf(&compress, &body),
                elf("local_helper", "\tje\t.LBB9_1\n.LBB9_1:\n\tretq\n"),
            ]
            .concat()
        };
        let signer_text = signer_calling(&LINUX, &[format!("callq\t{digest}")]);
        let kept = [
            Kept {
                function: "<intuence_crypto::sha512::Sha512>::digest",
                branches: [None, None, Some(0)],
            },
            Kept {
                function: "intuence_crypto::sha512::compress",
                branches: [None, None, Some(0)],
            },
        ];
        let refusals = |calls_it: bool| {
            let h =
                hashing(&signer_text, &text(calls_it), &LINUX, LIBRARY, ONE_CALL).expect("read");
            judge_hashing(&[(LINUX, h)], ONE_CALL, &kept, HASHING_PINNED).1
        };
        // Not reached: the reading passes, as with a funclet of a function not read.
        assert_eq!(refusals(false), Vec::<String>::new());
        // Reached: refused, by name.
        let reached = refusals(true);
        assert_eq!(reached.len(), 1, "{reached:?}");
        assert!(
            reached[0].contains("a function read reaches local_helper")
                && reached[0].contains("whose name is not read"),
            "{reached:?}"
        );
    }

    #[test]
    fn the_call_graph_is_complete_so_a_function_not_read_is_reached_by_no_route_unrefused() {
        // The premise of the rule that a function whose name is not read fails only if reached:
        // every route out of a function read is either followed by name or refused. Each body
        // below is a function read (SHA-512's compression, which the digest calls); `local_helper`
        // is a function of the crate whose name is not read.
        let digest = crypto("sha512", Some("Sha512"), "digest");
        let compress = crypto("sha512", None, "compress");
        let refusals = |body: &str| {
            let text = [
                elf(&digest, &format!("\tcallq\t{compress}\n\tretq\n")),
                elf(&compress, &format!("{body}\tretq\n")),
                elf("local_helper", "\tretq\n"),
            ]
            .concat();
            let signer_text = signer_calling(&LINUX, &[format!("callq\t{digest}")]);
            let h = hashing(&signer_text, &text, &LINUX, LIBRARY, ONE_CALL).expect("read");
            let kept = [
                Kept {
                    function: "<intuence_crypto::sha512::Sha512>::digest",
                    branches: [None, None, Some(0)],
                },
                Kept {
                    function: "intuence_crypto::sha512::compress",
                    branches: [None, None, Some(0)],
                },
            ];
            judge_hashing(&[(LINUX, h)], ONE_CALL, &kept, HASHING_PINNED).1
        };
        let unread = "a function read reaches local_helper";
        let unnamed_target = "a call or jump whose target the check cannot name";
        let has = |refusals: &[String], words: &str| refusals.iter().any(|r| r.contains(words));

        // The controls: the function not reached, and a call through a register loaded from the
        // GOT with a named external symbol, both pass.
        assert_eq!(refusals(""), Vec::<String>::new());
        assert_eq!(
            refusals("\tmovq\tmemcpy@GOTPCREL(%rip), %rbx\n\tcallq\t*%rbx\n"),
            Vec::<String>::new()
        );

        // Reached directly, by a call or a jump: refused, by name.
        for body in ["\tcallq\tlocal_helper\n", "\tjmp\tlocal_helper\n"] {
            let r = refusals(body);
            assert!(has(&r, unread) && !has(&r, unnamed_target), "{body}: {r:?}");
        }
        // Reached through the GOT, or by its address loaded and called through a register: the
        // name is still refused, and an address not loaded from the GOT is refused as well.
        let r = refusals("\tmovq\tlocal_helper@GOTPCREL(%rip), %rax\n\tcallq\t*%rax\n");
        assert!(has(&r, unread), "{r:?}");
        let r = refusals("\tleaq\tlocal_helper(%rip), %rax\n\tcallq\t*%rax\n");
        assert!(has(&r, unread) && has(&r, unnamed_target), "{r:?}");
        // An indirect call not through the GOT, whose target no operand names: refused, though
        // no name is reached.
        for body in [
            "\tmovq\t(%rdi), %rax\n\tcallq\t*%rax\n",
            "\tcallq\t*16(%rdi)\n",
            "\tjmpq\t*%rcx\n",
        ] {
            let r = refusals(body);
            assert!(has(&r, unnamed_target) && !has(&r, unread), "{body}: {r:?}");
        }
    }

    const PANIC_ADD: &str =
        "_RNvNtNtCs8uuN1nrGffB_4core9panicking11panic_const24panic_const_add_overflow";

    #[test]
    fn every_listed_call_and_kept_count_is_one_the_reading_can_name() {
        let mut paths: Vec<&str> = CALLS.iter().map(|c| c.path).collect();
        paths.sort_unstable();
        paths.dedup();
        assert_eq!(paths.len(), CALLS.len(), "a call listed twice");
        assert!(
            CALLS
                .iter()
                .all(|c| c.path.starts_with("<intuence_crypto::"))
        );
        assert!(CALLS.iter().any(|c| c.class == Class::Secret));
        let mut kept: Vec<&str> = KEPT.iter().map(|k| k.function).collect();
        kept.sort_unstable();
        kept.dedup();
        assert_eq!(kept.len(), KEPT.len(), "a function kept twice");
        assert!(KEPT.iter().all(|k| k.branches.iter().any(Option::is_some)));
        assert!(HASHING_PINNED.iter().all(|p| !p.targets.is_empty()));
    }

    // ------------------------------------------------ the signer's dependencies (TASKS item 347)

    /// A manifest's keys: each line that sets a value, as its table's dotted parts and its key's,
    /// with the value as written; and each table header, with no value. Multi-line arrays and
    /// strings are joined. Anything this reading does not cover is an error.
    fn manifest_entries(manifest: &str) -> Result<Vec<(Vec<String>, Option<String>)>> {
        let mut out = Vec::new();
        let mut table: Vec<String> = Vec::new();
        let mut lines = manifest.lines();
        while let Some(line) = lines.next() {
            let line = uncommented(line).trim();
            if line.is_empty() {
                continue;
            }
            if let Some(header) = line.strip_prefix("[[").and_then(|l| l.strip_suffix("]]")) {
                table = toml_key(header)?;
                out.push((table.clone(), None));
                continue;
            }
            if let Some(header) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                table = toml_key(header)?;
                out.push((table.clone(), None));
                continue;
            }
            let (key, value) =
                split_key(line).ok_or_else(|| format!("a line not read: `{line}`"))?;
            let mut value = value.trim().to_string();
            while !closed(&value)? {
                let next = lines.next().ok_or("a value that does not end")?;
                value.push('\n');
                value.push_str(uncommented(next));
            }
            let mut path = table.clone();
            path.extend(toml_key(key)?);
            out.push((path, Some(value)));
        }
        Ok(out)
    }

    /// A line without its comment, outside quotes.
    fn uncommented(line: &str) -> &str {
        let (mut quote, mut escaped) = (None, false);
        for (at, c) in line.char_indices() {
            match (quote, c) {
                (Some('"'), '\\') if !escaped => {
                    escaped = true;
                    continue;
                }
                (Some(q), c) if c == q && !escaped => quote = None,
                (None, '"' | '\'') => quote = Some(c),
                (None, '#') => return &line[..at],
                _ => {}
            }
            escaped = false;
        }
        line
    }

    /// A key line's key and value, split at the first `=` outside quotes.
    fn split_key(line: &str) -> Option<(&str, &str)> {
        let mut quote = None;
        for (at, c) in line.char_indices() {
            match (quote, c) {
                (Some(q), c) if c == q => quote = None,
                (None, '"' | '\'') => quote = Some(c),
                (None, '=') => return Some((&line[..at], &line[at + 1..])),
                _ => {}
            }
        }
        None
    }

    /// Whether a value is complete: its brackets and braces closed, its strings ended.
    fn closed(value: &str) -> Result<bool> {
        for triple in ["\"\"\"", "'''"] {
            if value.starts_with(triple) {
                return Ok(value.len() >= 6 && value.matches(triple).count() >= 2);
            }
        }
        let (mut depth, mut quote) = (0i32, None);
        let mut escaped = false;
        for c in value.chars() {
            match (quote, c) {
                (Some('"'), '\\') if !escaped => {
                    escaped = true;
                    continue;
                }
                (Some(q), c) if c == q && !escaped => quote = None,
                (Some(_), _) => {}
                (None, '"' | '\'') => quote = Some(c),
                (None, '[' | '{') => depth += 1,
                (None, ']' | '}') => depth -= 1,
                _ => {}
            }
            escaped = false;
        }
        if quote.is_some() || depth < 0 {
            return Err(format!("a value not read: `{value}`"));
        }
        Ok(depth == 0)
    }

    /// A dotted key's parts, each bare or quoted.
    fn toml_key(key: &str) -> Result<Vec<String>> {
        let mut parts = Vec::new();
        let mut rest = key.trim();
        loop {
            let (part, after) =
                if let Some(quoted) = rest.strip_prefix('"').or_else(|| rest.strip_prefix('\'')) {
                    let q = &rest[..1];
                    let end = quoted
                        .find(q)
                        .ok_or_else(|| format!("a key not read: `{key}`"))?;
                    if quoted[..end].contains('\\') {
                        return Err(format!("a key not read: `{key}`"));
                    }
                    (quoted[..end].to_string(), &quoted[end + 1..])
                } else {
                    let end = rest.find('.').unwrap_or(rest.len());
                    let part = rest[..end].trim();
                    if part.is_empty()
                        || !part
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
                    {
                        return Err(format!("a key not read: `{key}`"));
                    }
                    (part.to_string(), &rest[end..])
                };
            parts.push(part);
            let after = after.trim_start();
            match after.strip_prefix('.') {
                Some(next) => rest = next.trim_start(),
                None if after.is_empty() => return Ok(parts),
                None => return Err(format!("a key not read: `{key}`")),
            }
        }
    }

    /// The kinds of dependency a manifest declares, `dev-dependencies` among them.
    const KINDS: [&str; 5] = [
        "dependencies",
        "build-dependencies",
        "build_dependencies",
        "dev-dependencies",
        "dev_dependencies",
    ];

    /// Every dependency a manifest declares through any route but `dev-dependencies`: its
    /// route (the table it is declared under, with a target's) and name, with its settings as
    /// `key = value`, sorted. A dependency given as a string is its version.
    fn dependencies(manifest: &str) -> Result<BTreeMap<(String, String), Vec<String>>> {
        let mut out: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
        for (path, value) in manifest_entries(manifest)? {
            let at = match path.as_slice() {
                [kind, ..] if KINDS.contains(&kind.as_str()) => 0,
                [target, _, kind, ..] if target == "target" && KINDS.contains(&kind.as_str()) => 2,
                _ => continue,
            };
            if path[at].starts_with("dev") {
                continue;
            }
            let route = path[..=at].join(".");
            let Some(name) = path.get(at + 1) else {
                continue;
            };
            let settings = out.entry((route, name.clone())).or_default();
            let Some(value) = value else {
                continue;
            };
            let sub = &path[at + 2..];
            if !sub.is_empty() {
                settings.push(format!("{} = {value}", sub.join(".")));
            } else if let Some(table) = value.strip_prefix('{').and_then(|v| v.strip_suffix('}')) {
                for item in table.split(',').map(str::trim).filter(|i| !i.is_empty()) {
                    let (k, v) =
                        split_key(item).ok_or_else(|| format!("a setting not read: `{item}`"))?;
                    settings.push(format!("{} = {}", k.trim(), v.trim()));
                }
            } else {
                settings.push(format!("version = {value}"));
            }
            settings.sort();
        }
        Ok(out)
    }

    /// Whether a package's manifest sets a build script (Cargo also runs a `build.rs` beside it
    /// unasked, which the test looks for on disk).
    fn build_script(manifest: &str) -> Result<Option<String>> {
        Ok(manifest_entries(manifest)?
            .into_iter()
            .find(|(path, _)| path.len() == 2 && path[0] == "package" && path[1] == "build")
            .and_then(|(_, value)| value)
            .filter(|v| v != "false"))
    }

    /// The signer's manifest: `intuence-crypto` from the workspace, and nothing else, through
    /// every route but `dev-dependencies`; and no build script.
    fn signer_manifest_holds(manifest: &str) -> Result {
        let wanted = BTreeMap::from([(
            ("dependencies".to_string(), CRYPTO.to_string()),
            vec!["workspace = true".to_string()],
        )]);
        let found = dependencies(manifest)?;
        if found != wanted {
            return Err(format!(
                "the signer's dependencies are {found:?}, not {wanted:?}"
            ));
        }
        match build_script(manifest)? {
            Some(script) => Err(format!("the signer has a build script: {script}")),
            None => Ok(()),
        }
    }

    /// `intuence-crypto`'s manifest: no dependency through any route but `dev-dependencies`, and
    /// no build script.
    fn crypto_manifest_holds(manifest: &str) -> Result {
        let found = dependencies(manifest)?;
        if !found.is_empty() {
            return Err(format!("{CRYPTO} depends on {found:?}"));
        }
        match build_script(manifest)? {
            Some(script) => Err(format!("{CRYPTO} has a build script: {script}")),
            None => Ok(()),
        }
    }

    /// The workspace's entry for `intuence-crypto`: its path in the repository, and nothing else.
    fn workspace_entry_holds(manifest: &str) -> Result {
        let entries: Vec<Option<String>> = manifest_entries(manifest)?
            .into_iter()
            .filter(|(path, _)| {
                path.len() >= 3 && path[..3] == ["workspace", "dependencies", CRYPTO]
            })
            .map(|(_, value)| value)
            .collect();
        match entries.as_slice() {
            [Some(value)] if value == "{ path = \"security/crypto\" }" => Ok(()),
            _ => Err(format!("the workspace's {CRYPTO} is {entries:?}")),
        }
    }

    #[test]
    fn the_signer_depends_on_intuence_crypto_alone_through_every_route_and_it_on_nothing() {
        let root = crate::repo_root();
        let read = |path: &str| fs::read_to_string(root.join(path)).expect(path);
        let signer = read("developer-tools/vnbf-sign/Cargo.toml");
        let crypto = read("security/crypto/Cargo.toml");
        let workspace = read("Cargo.toml");
        assert_eq!(signer_manifest_holds(&signer), Ok(()));
        assert_eq!(crypto_manifest_holds(&crypto), Ok(()));
        assert_eq!(workspace_entry_holds(&workspace), Ok(()));
        for dir in ["developer-tools/vnbf-sign", "security/crypto"] {
            assert!(
                !root.join(dir).join("build.rs").exists(),
                "{dir} has a build.rs"
            );
        }

        // The controls, each a copy of a manifest with one route more. Each fails its test.
        let line = "intuence-crypto.workspace = true";
        assert!(signer.contains(line));
        let more = "vnbf-merkle.workspace = true";
        let with = |text: &str| format!("{signer}\n{text}\n");
        for (name, copy) in [
            (
                "a second dependency",
                signer.replace(line, &format!("{line}\n{more}")),
            ),
            (
                "one in a table of its own",
                with("[dependencies.vnbf-merkle]\nworkspace = true"),
            ),
            (
                "a build dependency",
                with(&format!("[build-dependencies]\n{more}")),
            ),
            (
                "a build dependency, with `_`",
                with(&format!("[build_dependencies]\n{more}")),
            ),
            (
                "a target's dependency",
                with(&format!("[target.'cfg(unix)'.dependencies]\n{more}")),
            ),
            (
                "a target's dependency, by triple",
                with(
                    "[target.x86_64-pc-windows-msvc.dependencies]\nvnbf-merkle = { path = \"../../runtime/vnbf/merkle\" }",
                ),
            ),
            (
                "a target's dependency, dotted",
                with(&format!("[target.\"cfg(windows)\"]\ndependencies.{more}")),
            ),
            (
                "a target's build dependency",
                with(&format!("[target.'cfg(unix)'.build-dependencies]\n{more}")),
            ),
            (
                "an optional dependency a feature turns on",
                signer.replace(
                    line,
                    &format!("{line}\nvnbf-merkle = {{ workspace = true, optional = true }}"),
                ) + "\n[features]\nextra = [\"dep:vnbf-merkle\"]\n",
            ),
            (
                "intuence-crypto made optional",
                signer.replace(
                    line,
                    "intuence-crypto = { workspace = true, optional = true }",
                ),
            ),
            (
                "intuence-crypto with a feature",
                signer.replace(
                    line,
                    "intuence-crypto = { workspace = true, features = [\"x\"] }",
                ),
            ),
            (
                "a build script",
                signer.replace("[package]", "[package]\nbuild = \"build.rs\""),
            ),
        ] {
            assert_ne!(copy, signer, "{name}");
            assert!(signer_manifest_holds(&copy).is_err(), "{name}");
        }
        // Development dependencies stay allowed, in either form.
        for allowed in [
            with(&format!("[dev-dependencies]\n{more}")),
            with(&format!("[target.'cfg(unix)'.dev-dependencies]\n{more}")),
        ] {
            assert_eq!(signer_manifest_holds(&allowed), Ok(()));
        }
        // `intuence-crypto` depending on anything, and the workspace's entry changed.
        assert!(crypto_manifest_holds(&format!("{crypto}\n[dependencies]\n{more}\n")).is_err());
        assert!(
            crypto_manifest_holds(&format!(
                "{crypto}\n[target.'cfg(unix)'.build-dependencies]\n{more}\n"
            ))
            .is_err()
        );
        assert_eq!(
            crypto_manifest_holds(&format!("{crypto}\n[dev-dependencies]\n{more}\n")),
            Ok(())
        );
        let entry = "intuence-crypto = { path = \"security/crypto\" }";
        assert!(workspace.contains(entry));
        for wrong in [
            "intuence-crypto = { path = \"security/other\" }",
            "intuence-crypto = { path = \"security/crypto\", features = [\"x\"] }",
        ] {
            assert!(
                workspace_entry_holds(&workspace.replace(entry, wrong)).is_err(),
                "{wrong}"
            );
        }
    }

    // ---------------------------------------------------------------- TASKS item 355

    /// A location in COFF's form: its file name's string and the record that names it.
    fn coff_location(name: &str, file: &str, line: u32, column: u32) -> String {
        format!(
            "\t.section\t.rdata,\"dr\",one_only,{name}.f,unique,9\n{name}.f:\n\t.ascii\t\"{file}\"\n\
             \t.section\t.rdata,\"dr\",one_only,{name},unique,10\n\t.p2align\t3, 0x0\n{name}:\n\
             \t.quad\t{name}.f\n\t.quad\t{}\n\t.long\t{line}\n\t.long\t{column}\n",
            file.len()
        )
    }

    /// The two places Windows' pins name: the transform's counter, and core's position count.
    fn windows_locations() -> String {
        [
            coff_location(
                "sub.loc",
                "developer-tools/vnbf-sign/src/mldsa87.rs",
                166,
                13,
            ),
            coff_location(
                "enum.loc",
                &format!("{LIBRARY}core/src/iter/adapters/enumerate.rs"),
                82,
                9,
            ),
        ]
        .concat()
    }

    /// ML-DSA's key derivation from a seed, with a frame, holding both pinned checks.
    fn key_from_seed_body() -> String {
        format!(
            "\tpushq\t%rsi\n\t.seh_pushreg %rsi\n\tsubq\t$1, %rdx\n\tjb\t.LBB7_2\n\taddq\t$1, %rax\n\
             \tjb\t.LBB7_3\n\tpopq\t%rsi\n\tretq\n.LBB7_2:\n\tleaq\tsub.loc(%rip), %rcx\n\
             \tcallq\t{PANIC}\n.LBB7_3:\n\tleaq\tenum.loc(%rip), %rcx\n\tcallq\t{PANIC_ADD}\n\tud2\n"
        )
    }

    #[test]
    fn a_core_overflow_in_a_windows_leaf_after_a_pinned_function_is_refused_in_its_own_name() {
        // The control (T1): a leaf, with no `.seh_proc`, right after the key derivation that the
        // position count's pin lists, jumps to core's overflow panic at that pinned place.
        let text = [
            "\t.text\n".to_string(),
            coff_function(KEY_FROM_SEED, &key_from_seed_body(), true),
            coff_function(
                SIGN,
                &format!("\tleaq\tenum.loc(%rip), %rcx\n\tjmp\t{PANIC_ADD}\n"),
                false,
            ),
            windows_locations(),
        ]
        .concat();
        let listing = read(&text, &WINDOWS, LIBRARY).expect("read");
        let filed: Vec<String> = listing
            .references
            .iter()
            .map(|r| r.function.clone())
            .collect();
        let (_, refusals) = judge(&[(WINDOWS, listing)], PINNED);
        // Refused, in the leaf's own name: the pin does not list it.
        assert_eq!(refusals.len(), 1, "{refusals:?}");
        assert!(
            refusals[0].contains("a function its pin does not list") && refusals[0].contains(SIGN),
            "{refusals:?}"
        );
        assert_eq!(filed, [KEY_FROM_SEED, KEY_FROM_SEED, SIGN]);
    }

    #[test]
    fn funclets_are_counted_apart_and_filed_under_their_own_function() {
        let funclet = |n: u32| format!("?dtor${n}@?0?{KEY_FROM_SEED}@4HA");
        let with_body = |name: &str, body: &str| {
            format!("\t.p2align\t4\n\"{name}\":\n.seh_proc \"{name}\"\n{body}\t.seh_endproc\n")
        };
        let text = [
            "\t.text\n".to_string(),
            coff_function(KEY_FROM_SEED, &key_from_seed_body(), true),
            with_body(
                &funclet(3),
                &format!(
                    "\tpushq\t%rbp\n\tleaq\tenum.loc(%rip), %rcx\n\tcallq\t{PANIC_ADD}\n\tud2\n"
                ),
            ),
            with_body(&funclet(5), "\tretq\n"),
            coff_function(SIGN, "\tretq\n", false),
            windows_locations(),
        ]
        .concat();
        let listing = read(&text, &WINDOWS, LIBRARY).expect("read");
        assert_eq!(
            (
                listing.functions,
                listing.signer_functions,
                listing.funclets
            ),
            (2, 2, 2)
        );
        // The Founder session's Q1 (a): a funclet's reference is its own function's, which the
        // pin lists.
        let filed: Vec<&str> = listing
            .references
            .iter()
            .map(|r| r.function.as_str())
            .collect();
        assert_eq!(filed, [KEY_FROM_SEED, KEY_FROM_SEED, KEY_FROM_SEED]);
        let (lines, refusals) = judge(&[(WINDOWS, listing)], PINNED);
        assert_eq!(refusals, Vec::<String>::new());
        assert!(
            lines[0].contains("): 2 functions, 2 of the signer, 2 funclets; 3 overflow-panic"),
            "{lines:?}"
        );
    }

    #[test]
    fn an_instruction_outside_every_function_fails_the_reading() {
        let stray = format!(
            "\t.text\n{}\t.section\t.rdata,\"dr\"\n\tretq\n",
            coff_function(KEY_FROM_SEED, "\tretq\n", true)
        );
        assert!(read(&stray, &WINDOWS, LIBRARY).is_err());
        assert!(read("\t.text\n", &WINDOWS, LIBRARY).is_err());
        // The other triples' functions are counted as before, with no funclet.
        let call = format!("\tcallq\t*{PANIC}@GOTPCREL(%rip)\n");
        let listing = read(&x86(X86_LEA, &call), &LINUX, LIBRARY).expect("read");
        assert_eq!(
            (
                listing.functions,
                listing.signer_functions,
                listing.funclets
            ),
            (1, 1, 0)
        );
    }

    /// The coordinating session's case: after a function a core pin lists, a switch to another
    /// text section, and before that section's first label, a call of core's overflow panic at
    /// the pinned place.
    fn stray_after_a_text_section() -> String {
        [
            "\t.text\n".to_string(),
            coff_function(KEY_FROM_SEED, &key_from_seed_body(), true),
            format!(
                "\t.section\t.text,\"xr\",one_only,stray,unique,3\n\tleaq\tenum.loc(%rip), %rcx\n\
                 \tjmp\t{PANIC_ADD}\n"
            ),
            windows_locations(),
        ]
        .concat()
    }

    #[test]
    fn a_core_overflow_after_a_text_section_s_directive_and_before_its_label_is_refused() {
        // The control: before every section directive ended the open function, this stray call
        // was filed under the key derivation, which the pin lists, and passed.
        let result = read(&stray_after_a_text_section(), &WINDOWS, LIBRARY);
        assert!(
            result
                .as_ref()
                .is_err_and(|e| e.contains("an instruction outside every function")),
            "{result:?}"
        );
        // The same in ELF's form.
        let a = crypto("sha512", None, "compress");
        let elf_text = format!(
            "\t.text\n{}\t.section\t.text.stray,\"ax\",@progbits\n\tretq\n",
            elf(&a, "\tretq\n")
        );
        assert!(functions_of(&elf_text, &LINUX).is_err());
    }

    #[test]
    fn an_instruction_before_the_first_label_of_a_text_section_is_refused() {
        let early = format!(
            "\t.text\n\tretq\n{}",
            coff_function(KEY_FROM_SEED, "\tretq\n", true)
        );
        assert!(read(&early, &WINDOWS, LIBRARY).is_err());
        let early = format!(
            "{MACHO_TEXT}\tret\n{}",
            macho("__RNvCs1_7mycrate1f", "\tret\n")
        );
        assert!(functions_of(&early, &MAC).is_err());
    }

    #[test]
    fn a_funclet_of_a_function_its_pin_does_not_list_is_refused() {
        let funclet = format!("?dtor$4@?0?{SIGN}@4HA");
        let text = [
            "\t.text\n".to_string(),
            coff_function(KEY_FROM_SEED, &key_from_seed_body(), true),
            coff_function(SIGN, "\tpushq\t%rbp\n\tpopq\t%rbp\n\tretq\n", true),
            format!(
                "\t.p2align\t4\n\"{funclet}\":\n.seh_proc \"{funclet}\"\n\tpushq\t%rbp\n\
                 \tleaq\tenum.loc(%rip), %rcx\n\tcallq\t{PANIC_ADD}\n\tud2\n\t.seh_endproc\n"
            ),
            windows_locations(),
        ]
        .concat();
        let listing = read(&text, &WINDOWS, LIBRARY).expect("read");
        assert_eq!(
            (
                listing.functions,
                listing.signer_functions,
                listing.funclets
            ),
            (2, 2, 1)
        );
        let (_, refusals) = judge(&[(WINDOWS, listing)], PINNED);
        assert_eq!(refusals.len(), 1, "{refusals:?}");
        assert!(
            refusals[0].contains("a function its pin does not list") && refusals[0].contains(SIGN),
            "{refusals:?}"
        );
    }

    #[test]
    fn a_mach_o_shorthand_section_switch_ends_the_function_and_what_follows_it_is_refused() {
        // The coordinating session's case (SF-43's third): a function, then Mach-O's `.const`, then
        // a call of an overflow panic at a place pinned on every target. Before the closed list,
        // `.const` was no directive the reader knew, the call was filed under the function, and
        // the pin passed it, as it passes the same listing without `.const`.
        let call = format!("\tbl\t_{PANIC}\n");
        let plain = read(&aarch64(AARCH64_LOAD, &call), &MAC, LIBRARY).expect("the plain listing");
        let (_, refusals) = judge(&[(MAC, plain)], PINNED);
        assert_eq!(refusals, Vec::<String>::new());
        let text = aarch64(&format!("\t.const\n{AARCH64_LOAD}"), &call);
        let result = read(&text, &MAC, LIBRARY);
        // Since TASKS item 355's last rule, `.const` itself is refused: it is on neither list.
        assert!(
            result
                .as_ref()
                .is_err_and(|e| e.contains("a directive a text section may not hold")),
            "{result:?}; judged: {:?}",
            read(&text, &MAC, LIBRARY).map(|l| judge(&[(MAC, l)], PINNED))
        );
        // The other shorthand section switches Mach-O's assembler takes, each the same way.
        for shorthand in [
            ".cstring",
            ".literal4",
            ".literal8",
            ".literal16",
            ".const_data",
            ".zerofill __DATA,__bss,_x,8",
        ] {
            let text = aarch64(&format!("\t{shorthand}\n{AARCH64_LOAD}"), &call);
            assert!(read(&text, &MAC, LIBRARY).is_err(), "{shorthand}");
        }
    }

    #[test]
    fn a_directive_not_on_the_closed_list_ends_the_function() {
        // The rule, not the list: a directive that does not exist ends the open function too, and
        // in a text section is refused.
        let call = format!("\tcallq\t*{PANIC}@GOTPCREL(%rip)\n");
        let text = x86(&format!("\t.nosuchdirective\n{X86_LEA}"), &call);
        assert!(read(&text, &LINUX, LIBRARY).is_err());
        let text = coff("\t.nosuchdirective\n\tleaq\tanon.t.1(%rip), %rcx\n");
        assert!(read(&text, &WINDOWS, LIBRARY).is_err());
        // After a body's last instruction, an unlisted directive ends the function and nothing
        // is lost: the reading is as before.
        assert!(read(&x86(X86_LEA, &call), &LINUX, LIBRARY).is_ok());
    }

    #[test]
    fn every_directive_on_the_closed_list_keeps_its_function_open() {
        for (directive, triples) in IN_BODY_DIRECTIVES {
            assert!(!triples.is_empty(), "{directive}");
            assert!(
                triples
                    .iter()
                    .all(|t| TARGETS.iter().any(|x| x.triple == *t)),
                "{directive}"
            );
            assert!(
                section(directive).is_none(),
                "{directive} switches sections"
            );
            let text = format!(
                "\t.text\n{}",
                elf(
                    &crypto("sha512", None, "compress"),
                    &format!("\t{directive} 1\n\tretq\n")
                )
            );
            let code = functions_of(&text, &LINUX).expect(directive);
            assert_eq!(code.functions.len(), 1, "{directive}");
        }
        let mut names: Vec<&str> = IN_BODY_DIRECTIVES.iter().map(|(d, _)| *d).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(
            names.len(),
            IN_BODY_DIRECTIVES.len(),
            "a directive listed twice"
        );
    }

    /// A directive a text section may not hold: the reading's refusal of one.
    const NOT_IN_TEXT: &str = "a directive a text section may not hold";

    /// Asserts that `text` is refused for `reason`, showing the reading and the judge's verdict if
    /// it is not.
    fn refused_for(text: &str, target: &Target, reason: &str) {
        let result = read(text, target, LIBRARY);
        assert!(
            result.as_ref().is_err_and(|e| e.contains(reason)),
            "{result:?}; judged: {:?}",
            read(text, target, LIBRARY).map(|l| judge(&[(*target, l)], PINNED))
        );
    }

    #[test]
    fn a_call_written_as_data_after_a_pinned_function_is_refused() {
        // The coordinating session's case: after a call at a pinned place, a call of an overflow
        // panic written as data. Before every directive in a text section had to be listed, the
        // `.byte` ended the function, the `.long` was read as nothing, and the call was not seen.
        let call = format!("\tcallq\t*{PANIC}@GOTPCREL(%rip)\n");
        let elf_text = x86(
            X86_LEA,
            &format!("{call}\t.byte\t0xe8\n\t.long\t{PANIC}-.-4\n"),
        );
        refused_for(&elf_text, &LINUX, NOT_IN_TEXT);
        // COFF's form, after ML-DSA's key derivation from a seed, which core's position count's pin
        // lists.
        let coff_text = [
            "\t.text\n".to_string(),
            coff_function(KEY_FROM_SEED, &key_from_seed_body(), true),
            format!("\t.byte\t0xe8\n\t.long\t{PANIC_ADD}-.-4\n"),
            windows_locations(),
        ]
        .concat();
        refused_for(&coff_text, &WINDOWS, NOT_IN_TEXT);
    }

    #[test]
    fn an_instruction_written_as_data_on_aarch64_is_refused() {
        // `.inst` writes an instruction's word as data: here a `bl`, after a pinned call.
        let call = format!("\tbl\t_{PANIC}\n\t.inst\t0x94000000\n");
        refused_for(&aarch64(AARCH64_LOAD, &call), &MAC, NOT_IN_TEXT);
    }

    #[test]
    fn a_byte_carrying_directive_between_two_functions_is_refused() {
        // Wherever it stands in a text section, with no instruction after it.
        let (a, b) = (signer("sign"), signer("verify"));
        let between = format!(
            "\t.text\n{}\t.byte\t0xe8\n{}",
            elf(&a, "\tretq\n"),
            elf(&b, "\tretq\n")
        );
        refused_for(&between, &LINUX, NOT_IN_TEXT);
        let at_the_end = format!("\t.text\n{}\t.quad\t0\n", elf(&a, "\tretq\n"));
        refused_for(&at_the_end, &LINUX, NOT_IN_TEXT);
        // The same bytes in a data section are that section's own.
        let in_data = format!(
            "\t.text\n{}\t.section\t.rodata.x,\"a\",@progbits\n\t.quad\t0\n",
            elf(&a, "\tretq\n")
        );
        assert!(read(&in_data, &LINUX, LIBRARY).is_ok());
    }

    #[test]
    fn a_byte_carrying_directive_before_any_section_directive_is_refused() {
        // Every assembler starts in its text section, so the reading does too.
        let call = format!("\tcallq\t*{PANIC}@GOTPCREL(%rip)\n");
        let text = format!(
            "\t.byte\t0xe8\n\t.long\t{PANIC}-.-4\n{}",
            x86(X86_LEA, &call)
        );
        refused_for(&text, &LINUX, NOT_IN_TEXT);
    }

    #[test]
    fn a_section_executable_by_its_flags_under_another_name_is_refused() {
        let why = "a section executable by its flags but not named as text";
        let function = elf(&signer("sign"), "\tretq\n");
        let text =
            format!("\t.text\n{function}\t.section\t.evil,\"ax\",@progbits\n\t.byte\t0xe8\n");
        refused_for(&text, &LINUX, why);
        let coff_text = format!(
            "{}\t.section\t.evil,\"xr\"\n\t.byte\t0xe8\n",
            coff_function(SIGN, "\tretq\n", false)
        );
        refused_for(&coff_text, &WINDOWS, why);
        for directive in [
            "__DATA,__evil,regular,pure_instructions",
            "__DATA,__evil,regular,some_instructions",
            "__TEXT,__evil,regular,no_dead_strip+pure_instructions",
        ] {
            let text = format!(
                "\t.section\t__TEXT,__text,regular,pure_instructions\n{}\t.section\t{directive}\n\
                 \t.byte\t0\n",
                macho("sign", "\tret\n")
            );
            refused_for(&text, &MAC, why);
        }
    }

    #[test]
    fn the_section_stack_and_subsections_are_refused() {
        let why = "a section directive the reader does not follow";
        let function = format!("\t.text\n{}", elf(&signer("sign"), "\tretq\n"));
        for directive in [
            ".pushsection .text.x,\"ax\",@progbits",
            ".popsection",
            ".previous",
            ".subsection 1",
        ] {
            let text = format!(
                "{function}\t.section\t.rodata.x,\"a\",@progbits\n\t{directive}\n\t.byte\t0xe8\n"
            );
            refused_for(&text, &LINUX, why);
        }
    }

    #[test]
    fn every_directive_on_the_between_list_may_stand_between_functions_and_ends_a_body() {
        let (a, b) = (
            crypto("sha512", None, "compress"),
            crypto("sha512", None, "update"),
        );
        for (directive, triples) in BETWEEN_DIRECTIVES {
            assert!(!triples.is_empty(), "{directive}");
            assert!(
                triples
                    .iter()
                    .all(|t| TARGETS.iter().any(|x| x.triple == *t)),
                "{directive}"
            );
            assert!(
                section(directive).is_none(),
                "{directive} switches sections"
            );
            assert!(
                !keeps_function_open(directive),
                "{directive} is on both lists"
            );
            let between = format!(
                "\t.text\n{}\t{directive} 1\n{}",
                elf(&a, "\tretq\n"),
                elf(&b, "\tretq\n")
            );
            let code = functions_of(&between, &LINUX).expect(directive);
            assert_eq!(code.functions.len(), 2, "{directive}");
            let inside = format!(
                "\t.text\n{}",
                elf(&a, &format!("\t{directive} 1\n\tretq\n"))
            );
            assert!(functions_of(&inside, &LINUX).is_err(), "{directive}");
        }
        let mut names: Vec<&str> = BETWEEN_DIRECTIVES.iter().map(|(d, _)| *d).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(
            names.len(),
            BETWEEN_DIRECTIVES.len(),
            "a directive listed twice"
        );
    }

    /// The refusals of TASKS item 365 part 1, as the controls expect them.
    const FIRST_WORD: &str = "an instruction's first word holds a character the listings do not";
    const MORE_THAN_ONE: &str = "a line holding more than one statement";
    const LABEL_AS_NOT_LISTED: &str = "a label written as the listings do not write one";

    /// A call of core's overflow panic through the GOT, as `x86`'s callers write it.
    fn got_call() -> String {
        format!("\tcallq\t*{PANIC}@GOTPCREL(%rip)\n")
    }

    #[test]
    fn a_label_with_a_statement_after_it_is_refused() {
        // Inside a pinned function's body: a label the assembler defines, with a call after it.
        let call = got_call();
        for label in ["g:\t", "g:"] {
            let text = x86(X86_LEA, &format!("{call}{label}{}", call.trim_start()));
            refused_for(&text, &LINUX, FIRST_WORD);
        }
        let text = aarch64(
            AARCH64_LOAD,
            &format!("\tbl\t_{PANIC}\n_g:\tbl\t_{PANIC}\n"),
        );
        refused_for(&text, &MAC, FIRST_WORD);
    }

    #[test]
    fn a_separator_with_a_statement_or_a_label_after_it_is_refused() {
        let call = got_call();
        for line in [
            format!("\tnop; {}", call.trim_start()),
            format!("\tnop; g: {}", call.trim_start()),
        ] {
            refused_for(
                &x86(X86_LEA, &format!("{call}{line}")),
                &LINUX,
                MORE_THAN_ONE,
            );
            refused_for(
                &coff(&format!("\tleaq\tanon.t.1(%rip), %rcx\n{line}")),
                &WINDOWS,
                MORE_THAN_ONE,
            );
        }
    }

    #[test]
    fn a_quoted_label_with_a_statement_after_it_is_refused() {
        let text = coff(&format!(
            "\tleaq\tanon.t.1(%rip), %rcx\n\"g h\": callq\t{PANIC}\n"
        ));
        refused_for(&text, &WINDOWS, FIRST_WORD);
    }

    #[test]
    fn a_def_line_with_a_statement_after_its_separator_is_refused() {
        // The real shapes pass on Windows: `coff` opens with `.def`, `.scl` and `.type` lines, each
        // ending with one separator.
        let plain = coff("\tleaq\tanon.t.1(%rip), %rcx\n");
        assert!(read(&plain, &WINDOWS, LIBRARY).is_ok());
        for line in [
            "\t.def\tf; callq\tg\n",
            "\t.def\tf;;\n",
            "\t.scl\t2; nop\n",
            "\t.def\tf; .scl\t2;\n",
        ] {
            refused_for(&format!("{line}{plain}"), &WINDOWS, MORE_THAN_ONE);
        }
        // The same trailing separator, on a triple whose listings do not write it.
        let text = format!("\t.def\tf;\n{}", x86(X86_LEA, &got_call()));
        refused_for(&text, &LINUX, MORE_THAN_ONE);
    }

    #[test]
    fn the_mach_o_separator_with_a_statement_after_it_is_refused() {
        let text = aarch64(
            AARCH64_LOAD,
            &format!("\tbl\t_{PANIC}\n\tnop %% bl\t_{PANIC}\n"),
        );
        refused_for(&text, &MAC, MORE_THAN_ONE);
    }

    #[test]
    fn a_label_hidden_in_an_assignment_or_a_second_label_is_refused() {
        let call = got_call();
        let in_assignment = x86(X86_LEA, &format!("{call}g:x=0\n{call}"));
        refused_for(
            &in_assignment,
            &LINUX,
            "an assignment's name holds a character the listings do not",
        );
        let two_labels = x86(X86_LEA, &format!("{call}g:h:\n{call}"));
        refused_for(&two_labels, &LINUX, LABEL_AS_NOT_LISTED);
        // A quoted label, on a triple whose listings hold none.
        let quoted = x86(X86_LEA, &format!("{call}\"g\":\n{call}"));
        refused_for(&quoted, &LINUX, LABEL_AS_NOT_LISTED);
    }

    #[test]
    fn a_control_character_a_comment_or_an_open_quote_is_refused() {
        let call = got_call();
        let after = call.trim_start();
        for (line, why) in [
            (
                format!("\tnop\r{call}"),
                "a line holding a control character",
            ),
            (
                format!("\tnop /* x */ ; {after}"),
                "a comment the reader does not read",
            ),
            (
                format!("\tnop /* \" */ ; {after}"),
                "a line whose quotes do not close",
            ),
            (
                "\tnop // x\n".to_string(),
                "a comment the reader does not read",
            ),
            (
                format!(
                    "\tmovb\t$'\"', %al; {}; movb\t$'\"', %bl\n",
                    after.trim_end()
                ),
                "a single quote outside a string",
            ),
            (
                "\tnop \"x\n".to_string(),
                "a line whose quotes do not close",
            ),
        ] {
            refused_for(&x86(X86_LEA, &format!("{call}{line}")), &LINUX, why);
        }
    }

    #[test]
    fn the_line_format_lists_are_closed() {
        let known = |t: &str| TARGETS.iter().any(|x| x.triple == t);
        let mut directives = Vec::new();
        for (directive, triple, count) in SEPARATOR_ENDS {
            assert!(known(triple) && *count > 0, "{directive}");
            assert!(
                BETWEEN_DIRECTIVES.iter().any(|(d, _)| d == directive),
                "{directive}"
            );
            assert!(!directives.contains(directive), "{directive} listed twice");
            directives.push(*directive);
        }
        assert!(QUOTED_LABELS.iter().all(|t| known(t)));
        for list in [
            LABEL_CHARACTERS,
            QUOTED_LABEL_CHARACTERS,
            ASSIGNMENT_CHARACTERS,
        ] {
            let mut seen = Vec::new();
            for (c, triples) in list {
                assert!(
                    !(c.is_ascii_alphanumeric() || matches!(c, '.' | '_')),
                    "{c}"
                );
                assert!(
                    !triples.is_empty() && triples.iter().all(|t| known(t)),
                    "{c}"
                );
                // A colon, a quote, a separator and a control character are on no list.
                assert!(
                    !matches!(c, ':' | '"' | '\'' | ';' | '%') && !c.is_control(),
                    "{c}"
                );
                assert!(!seen.contains(c), "{c} listed twice");
                seen.push(*c);
            }
        }
    }
}
