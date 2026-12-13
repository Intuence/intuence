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
//! Nothing here demangles: messages name a function by its mangled name.

use std::collections::BTreeMap;
use std::env;
use std::fs;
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
    for target in &TARGETS {
        let triple = target.triple;
        let path = emit(&base, triple)?;
        let bytes = fs::read(&path).map_err(|e| {
            format!("signer overflow check ({triple}): its assembly cannot be read: {e}")
        })?;
        let text = String::from_utf8(bytes)
            .map_err(|_| format!("signer overflow check ({triple}): its assembly is not UTF-8"))?;
        let listing = read(&text, target, &library)
            .map_err(|e| format!("signer overflow check ({triple}): {e}"))?;
        listings.push((*target, listing));
    }
    let (lines, refusals) = judge(&listings, PINNED);
    for line in &lines {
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

/// Builds the signer's library for `triple` and returns the path of the assembly this run wrote.
/// The command is printed with the target directory as `<target>`, so no host path is printed.
fn emit(base: &Path, triple: &str) -> Result<PathBuf> {
    let dir = base.join(triple);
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
        SIGNER,
    ])
    .args(["--lib", "--target", triple, "--target-dir"])
    .arg(base.join("build"))
    .arg("--")
    .arg(format!("--emit=asm={}", out.display()))
    .args(flags)
    .args(["-C", "symbol-mangling-version=v0"]);
    let shown = format!(
        "cargo rustc --locked --quiet --release --package {SIGNER} --lib --target {triple} \
         --target-dir <target>/xtask/signer-overflow/build -- \
         --emit=asm=<target>/xtask/signer-overflow/{triple}/{run} {} -C symbol-mangling-version=v0",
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
             <target>/xtask/signer-overflow/{triple}/{run}"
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

/// What one target's assembly holds.
#[derive(Debug)]
struct Listing {
    functions: usize,
    signer_functions: usize,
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
        let mut places: BTreeMap<(Place, &str), Vec<&str>> = BTreeMap::new();
        for r in &listing.references {
            match &r.place {
                Ok(place) => places
                    .entry((place.clone(), r.panic.as_str()))
                    .or_default()
                    .push(&r.function),
                Err(why) => refusals.push(format!(
                    "signer overflow check ({triple}): {} in {}, whose place cannot be read: {why}",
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
                    "signer overflow check ({triple}): {panic} at {at}, in {}: not pinned on this \
                     target. It checks a secret-derived value, or a public one whose pin waits for \
                     the Founder session's word (TASKS item 339)",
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
                    "signer overflow check ({triple}): {panic} at {at}, in {}: a function its pin \
                     does not list. A new use of the same code waits for the Founder session's \
                     word (TASKS item 339)",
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
                    "signer overflow check ({triple}): the pinned {} at {} is not in the machine \
                     code; the list must say what is there (TASKS item 339). Pinned because: {}",
                    p.panic,
                    pinned.shown(),
                    p.why
                ));
            }
        }
        lines.push(format!(
            "xtask: signer overflow check ({triple}, release): {} functions, {} of the signer; {} \
             overflow-panic references{}; {} refused",
            listing.functions,
            listing.signer_functions,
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

/// Reads one target's assembly.
fn read(text: &str, target: &Target, library: &str) -> Result<Listing> {
    let arch = target.arch;
    let lines: Vec<&str> = text.lines().map(|l| code(l, arch)).collect();
    let mut labels = BTreeMap::new();
    for (i, l) in lines.iter().enumerate() {
        if let Some(name) = label(l) {
            labels.insert(name, i);
        }
    }
    let functions = lines.iter().filter(|l| starts_function(l)).count();
    if functions == 0 {
        return Err("the assembly holds no function".into());
    }
    let mut signer_functions = 0;
    let mut function = String::from("?");
    let mut last_label = "?";
    let mut references = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        if let Some(name) = label(l) {
            if !name.trim_start_matches('.').starts_with("Lfunc_begin") {
                last_label = name;
            }
            continue;
        }
        if starts_function(l) {
            // COFF's `.seh_proc` names its function; DWARF's `.cfi_startproc` follows its label.
            let name = l
                .strip_prefix(".seh_proc")
                .map(str::trim)
                .filter(|n| !n.is_empty())
                .unwrap_or(last_label);
            function = name.to_string();
            if name.contains("9vnbf_sign") {
                signer_functions += 1;
            }
            continue;
        }
        let Some((mnemonic, operands)) = instruction(l) else {
            continue;
        };
        for symbol in symbols(operands) {
            if let Some(panic) = overflow_panic(symbol) {
                let place = location(&lines, i, target)
                    .and_then(|constant| {
                        decode(&lines, &labels, &constant).ok_or_else(|| {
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
                    function: function.clone(),
                    panic,
                    place,
                });
            }
        }
    }
    Ok(Listing {
        functions,
        signer_functions,
        references,
    })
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

/// Whether a line starts a function: DWARF's `.cfi_startproc`, or COFF's `.seh_proc`.
fn starts_function(line: &str) -> bool {
    line == ".cfi_startproc" || line.starts_with(".seh_proc")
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
        if let Some(name) = label(line) {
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
        assert_eq!((listing.functions, listing.signer_functions), (1, 1));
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
}
