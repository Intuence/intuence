//! TASKS item 339 (owner item 440; CLAUDE.md §59): the host signer's release machine code checks
//! no secret-derived value for overflow, on aarch64 and on x86-64.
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
//!   in the call's own block (`leaq <constant>(%rip), %rdi` on x86-64; `adrp x0` and
//!   `add x0, x0` on aarch64) and decoded from the file's data directives: the file name's
//!   address and length, the line and the column.
//!
//! It fails closed: on a target the toolchain does not have (it installs nothing, and names the
//! `rustup` command), on a build that fails or writes no assembly, on assembly holding no
//! function of the signer, on a reference whose place it cannot read, on a place not pinned,
//! and on a pin not found on a target.
//!
//! CI's `check` job adds the aarch64 target with one `rustup target add` step; a test holds that
//! step to [`TARGETS`] (the Founder session's condition on TASKS item 339's Q1).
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

/// A target the signer's machine code is read for.
#[derive(Clone, Copy, Debug)]
struct Target {
    triple: &'static str,
    arch: Arch,
}

/// The one list of targets. `aarch64-apple-darwin` is the aarch64 host the signer runs on (the
/// development Mac and CI's macOS runners); CI's Linux `check` job adds it for this check alone.
const TARGETS: [Target; 2] = [
    Target {
        triple: "aarch64-apple-darwin",
        arch: Arch::Aarch64,
    },
    Target {
        triple: "x86_64-unknown-linux-gnu",
        arch: Arch::X86_64,
    },
];

/// A place where an overflow check stays, on a public value, with the reason it is public.
#[derive(Debug)]
struct Pin {
    file: &'static str,
    line: u32,
    column: u32,
    panic: &'static str,
    why: &'static str,
}

/// The places allowed. A new one needs the Founder session's word (TASKS item 339, condition 1).
const PINNED: &[Pin] = &[Pin {
    file: "developer-tools/vnbf-sign/src/mldsa87.rs",
    line: 166,
    column: 13,
    panic: "panic_const_sub_overflow",
    why: "`inverse_ntt`'s position counter: it starts at N = 256 and is decremented 255 times, a \
          count that depends on N alone (the Founder session, owner item 440, 2026-12-12)",
}];

/// `cargo xtask check`'s part, at the end of `no_panic_check`.
pub(crate) fn check() -> Result {
    let sysroot = sysroot()?;
    for target in &TARGETS {
        installed(&sysroot, target.triple)?;
    }
    let base = crate::target_dir().join("xtask").join("signer-overflow");
    let mut listings = Vec::new();
    for target in &TARGETS {
        let path = emit(&base, target.triple)?;
        let bytes = crate::read_file(&path)?;
        let text = String::from_utf8(bytes).map_err(|e| format!("{}: {e}", path.display()))?;
        let listing = read(&text, target.arch)
            .map_err(|e| format!("signer overflow check ({}): {e}", target.triple))?;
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
        .map_err(|e| format!("{}: {e}", rustc.display()))?;
    if !output.status.success() {
        return Err(format!(
            "{} --print sysroot: {}",
            rustc.display(),
            output.status
        ));
    }
    let text = String::from_utf8(output.stdout).map_err(|e| format!("rustc's sysroot: {e}"))?;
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
            "signer overflow check: the pinned toolchain has no {triple} target ({} holds no core \
             library). Add it with `rustup target add {triple}`; xtask installs nothing (TASKS item 339)",
            dir.display()
        ))
    }
}

/// Builds the signer's library for `triple` and returns the path of the assembly this run wrote.
fn emit(base: &Path, triple: &str) -> Result<PathBuf> {
    let dir = base.join(triple);
    fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let stale = entry.map_err(|e| format!("{}: {e}", dir.display()))?.path();
        if stale.extension().is_some_and(|x| x == "s") {
            fs::remove_file(&stale).map_err(|e| format!("{}: {e}", stale.display()))?;
        }
    }
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let out = dir.join(format!("{}-{nanos}.s", std::process::id()));
    let mut cmd = crate::cargo();
    cmd.args([
        "rustc",
        "--locked",
        "--quiet",
        "--release",
        "--package",
        SIGNER,
        "--lib",
    ])
    .args(["--target", triple, "--target-dir"])
    .arg(base.join("build"))
    .arg("--")
    .arg(format!("--emit=asm={}", out.display()))
    .args(["-C", "codegen-units=1", "-C", "debuginfo=0"])
    .args(["-C", "symbol-mangling-version=v0"]);
    crate::run_step(&mut cmd)?;
    if out.is_file() {
        Ok(out)
    } else {
        Err(format!(
            "signer overflow check ({triple}): the build wrote no assembly at {}",
            out.display()
        ))
    }
}

/// A source place, as a `core::panic::Location` gives it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Place {
    file: String,
    line: u32,
    column: u32,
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
        for ((place, panic), functions) in &places {
            let pinned = pins.iter().any(|p| {
                p.file == place.file
                    && p.line == place.line
                    && p.column == place.column
                    && p.panic == *panic
            });
            let at = format!("{}:{}:{}", place.file, place.line, place.column);
            if pinned {
                seen.push(format!("{panic} at {at} x{} (pinned)", functions.len()));
            } else {
                refusals.push(format!(
                    "signer overflow check ({triple}): {panic} at {at}, in {}: not pinned. It checks \
                     a secret-derived value, or a public one whose pin waits for the Founder \
                     session's word (TASKS item 339)",
                    functions.join(", ")
                ));
            }
        }
        for p in pins {
            let found = places.keys().any(|(place, panic)| {
                p.file == place.file
                    && p.line == place.line
                    && p.column == place.column
                    && p.panic == *panic
            });
            if !found {
                refusals.push(format!(
                    "signer overflow check ({triple}): the pinned {} at {}:{}:{} is not in the \
                     machine code; the list must say what is there (TASKS item 339). Pinned because: {}",
                    p.panic, p.file, p.line, p.column, p.why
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
fn read(text: &str, arch: Arch) -> Result<Listing> {
    let lines: Vec<&str> = text.lines().map(|l| code(l, arch)).collect();
    let mut labels = BTreeMap::new();
    for (i, l) in lines.iter().enumerate() {
        if let Some(name) = label(l) {
            labels.insert(name, i);
        }
    }
    let functions = lines.iter().filter(|l| **l == ".cfi_startproc").count();
    if functions == 0 {
        return Err("the assembly holds no function".into());
    }
    let mut signer_functions = 0;
    let mut function = String::from("?");
    let mut references = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        if let Some(name) = label(l) {
            if !is_local(name) {
                function = name.to_string();
                let starts = lines[i + 1..].iter().find(|l| !l.is_empty());
                if name.contains("9vnbf_sign") && starts == Some(&".cfi_startproc") {
                    signer_functions += 1;
                }
            }
            continue;
        }
        let Some((mnemonic, operands)) = instruction(l) else {
            continue;
        };
        for symbol in symbols(operands) {
            if let Some(panic) = overflow_panic(symbol) {
                let place = location(&lines, i, arch).and_then(|constant| {
                    decode(&lines, &labels, &constant).ok_or_else(|| {
                        format!("its location constant {constant} is not one ({mnemonic})")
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

/// Whether a label is the assembler's own (a block, a constant, a hint), not a function's.
fn is_local(name: &str) -> bool {
    name.starts_with(".L") || name.starts_with('L') || name.starts_with('l')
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

/// Whether an instruction writes the first-argument register.
fn writes_first_argument(mnemonic: &str, operands: &str, arch: Arch) -> bool {
    let list = operand_list(operands);
    match arch {
        Arch::X86_64 => list
            .last()
            .is_some_and(|d| matches!(*d, "%rdi" | "%edi" | "%di" | "%dil")),
        Arch::Aarch64 => {
            let no_write = mnemonic.starts_with("st")
                || matches!(mnemonic, "cmp" | "cmn" | "tst" | "ccmp" | "ccmn" | "prfm");
            !no_write && list.first().is_some_and(|d| matches!(*d, "x0" | "w0"))
        }
    }
}

/// The location constant the call at `at` is given: the first write to its first argument,
/// looking back through the call's block, must be that constant's address.
fn location(lines: &[&str], at: usize, arch: Arch) -> std::result::Result<String, String> {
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
        if !writes_first_argument(mnemonic, operands, arch) {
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
    Some(Place { file, line, column })
}

/// The target CI's `check` job adds: its one `rustup` line, `rustup target add <target>` with
/// nothing else, before the job runs `check`.
#[cfg(test)]
fn ci_target(workflow: &str) -> Result<&str> {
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
        ["rustup", "target", "add", target]
            if !target.starts_with('-') && !target.contains('+') =>
        {
            Ok(target)
        }
        _ => Err(format!(
            "ci.yml's `check` job runs `{command}`: it must be `rustup target add <target>` alone, \
             with no toolchain of its own"
        )),
    }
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

    const X86_LEA: &str = "\tleaq\t.Lanon.t.1(%rip), %rdi\n";
    const AARCH64_LOAD: &str =
        "Lloh0:\n\tadrp\tx0, l_anon.t.1@PAGE\nLloh1:\n\tadd\tx0, x0, l_anon.t.1@PAGEOFF\n";

    fn the_place() -> Place {
        Place {
            file: "developer-tools/vnbf-sign/src/mldsa87.rs".into(),
            line: 166,
            column: 13,
        }
    }

    fn one(text: &str, arch: Arch) -> Reference {
        let mut listing = read(text, arch).expect("read");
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
        let r = one(&x86(X86_LEA, &call), Arch::X86_64);
        assert_eq!(r.panic, "panic_const_sub_overflow");
        assert_eq!(r.function, "_RNvNtCs0_9vnbf_sign7mldsa873ntt");
        assert_eq!(r.place, Ok(the_place()));

        let call = format!("\tbl\t_{PANIC}\n");
        let r = one(&aarch64(AARCH64_LOAD, &call), Arch::Aarch64);
        assert_eq!(r.panic, "panic_const_sub_overflow");
        assert_eq!(r.function, "__RNvNtCs0_9vnbf_sign7mldsa873ntt");
        assert_eq!(r.place, Ok(the_place()));
    }

    #[test]
    fn a_tail_jump_to_an_overflow_panic_counts() {
        let jump = format!("\tjmpq\t*{PANIC}@GOTPCREL(%rip)\n");
        assert_eq!(
            one(&x86(X86_LEA, &jump), Arch::X86_64).place,
            Ok(the_place())
        );
        let jump = format!("\tb\t_{PANIC}\n");
        assert_eq!(
            one(&aarch64(AARCH64_LOAD, &jump), Arch::Aarch64).place,
            Ok(the_place())
        );
    }

    #[test]
    fn a_place_that_cannot_be_read_is_an_error_not_a_pass() {
        let call = format!("\tcallq\t*{PANIC}@GOTPCREL(%rip)\n");
        // No load in the block: the block starts at its label.
        assert_eq!(
            one(&x86("", &call), Arch::X86_64).place,
            Err("no location is loaded in its block".into())
        );
        // Loaded, then overwritten.
        let overwritten = format!("{X86_LEA}\tmovq\t%rax, %rdi\n");
        assert!(one(&x86(&overwritten, &call), Arch::X86_64).place.is_err());
        // Two locations loaded in one block.
        let twice = format!("{X86_LEA}{X86_LEA}");
        assert_eq!(
            one(&x86(&twice, &call), Arch::X86_64).place,
            Err("two locations are loaded".into())
        );
        // On aarch64, an `add` with no `adrp` of the same page.
        let half = "\tadd\tx0, x0, l_anon.t.1@PAGEOFF\n";
        let call = format!("\tbl\t_{PANIC}\n");
        assert!(one(&aarch64(half, &call), Arch::Aarch64).place.is_err());
        // A constant that is not a location.
        let elsewhere = "\tleaq\t.Lanon.t.0(%rip), %rdi\n";
        let call = format!("\tcallq\t*{PANIC}@GOTPCREL(%rip)\n");
        assert!(one(&x86(elsewhere, &call), Arch::X86_64).place.is_err());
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
            assert_eq!(one(&text, Arch::X86_64).place, Ok(the_place()), "{form}");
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

    #[test]
    fn the_pinned_place_on_both_targets_passes_and_anything_else_is_refused() {
        let both = [
            (TARGETS[0], listing(&[the_place()])),
            (TARGETS[1], listing(&[the_place(), the_place()])),
        ];
        let (lines, refusals) = judge(&both, PINNED);
        assert_eq!(refusals, Vec::<String>::new());
        assert_eq!(lines.len(), 2);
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
        let extra = [(TARGETS[0], listing(&[other]))];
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
            (TARGETS[0], listing(&[])),
            (TARGETS[1], listing(&[the_place()])),
        ];
        let (_, refusals) = judge(&missing, PINNED);
        assert_eq!(refusals.len(), 1, "{refusals:?}");
        assert!(refusals[0].contains("(aarch64-apple-darwin)"));

        // A place that cannot be read, and assembly with no function of the signer.
        let mut unreadable = listing(&[the_place()]);
        unreadable.references[0].place = Err("no location is loaded in its block".into());
        unreadable.signer_functions = 0;
        let (_, refusals) = judge(&[(TARGETS[1], unreadable)], PINNED);
        assert!(refusals.iter().any(|r| r.contains("cannot be read")));
        assert!(
            refusals
                .iter()
                .any(|r| r.contains("no function of the signer"))
        );
    }

    #[test]
    fn ci_s_check_job_adds_exactly_the_aarch64_target_the_check_reads() {
        let path = crate::repo_root()
            .join(".github")
            .join("workflows")
            .join("ci.yml");
        let workflow = fs::read_to_string(&path).expect("ci.yml");
        let aarch64 = TARGETS
            .iter()
            .find(|t| t.arch == Arch::Aarch64)
            .expect("an aarch64 target")
            .triple;
        assert_eq!(ci_target(&workflow), Ok(aarch64));

        // The control: another target's name in a copy of the text fails it.
        let line = format!("rustup target add {aarch64}");
        assert!(workflow.contains(&line));
        let changed = workflow.replace(&line, "rustup target add aarch64-unknown-linux-gnu");
        assert_ne!(ci_target(&changed), Ok(aarch64));
        // A toolchain of its own, a second rustup line, or the step after `check`, fail too.
        for wrong in [
            format!("rustup target add --toolchain 1.99.0 {aarch64}"),
            format!("rustup +1.99.0 target add {aarch64}"),
            format!("rustup target add {aarch64} x86_64-pc-windows-msvc"),
        ] {
            assert!(
                ci_target(&workflow.replace(&line, &wrong)).is_err(),
                "{wrong}"
            );
        }
        let again = workflow.replace(&line, &format!("{line}\n      - run: rustup show"));
        assert!(ci_target(&again).is_err());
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
