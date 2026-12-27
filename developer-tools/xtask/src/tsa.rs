//! `cargo xtask tsa-gate`: the kernel's VERW against the Transient Scheduler Attacks stands where
//! ADR-0017 Amendment 3 puts it, in the exact sequences it allows (decision item 482; TASKS item
//! 272). Part of `cargo xtask check`.
//!
//! It reads every Rust file under `framekernel/`, test code included, with xtask's lexer, and
//! takes the template strings of every `asm!`, `naked_asm!` and `global_asm!`, whatever its
//! delimiter, in order. It reads them as the assembler does, as `asmflags` and `mnemonics` do: it
//! decodes each string's escapes first, leaves out each line's comment, splits it at line breaks and
//! `;`, takes each label apart from the instruction after it, and lowercases the instructions. An
//! argument it cannot read (`concat!`, a macro's fragment, an escape it does not know, a block
//! comment) is refused, never put aside (the review of TASKS item 272, its first finding). So is a
//! line that holds one of the gate's words otherwise than as its first, since the rules below go by
//! the first word of a line ([`hidden_word`]; TASKS item 439). It holds:
//!
//! 1. **One return to ring 3.** IRETQ appears in one block only, `cpu.rs`'s trap exit, and that
//!    block ends with [`EXIT`] exactly: the word's test, the ring's and the vector's before the
//!    `add rsp, 16`, and in each path that executes VERW nothing between it and the IRETQ but
//!    SWAPGS (condition E). None of [`FORBIDDEN`] exists, the other ways out to ring 3 (SYSRET,
//!    SYSEXIT, the other IRETs, the far returns, FRED's ERETU and ERETS, the VM entries) and into
//!    a wait (MONITOR, MWAIT, MONITORX, MWAITX, TPAUSE, UMWAIT): when one is built, this gate
//!    must hold it too (condition G; the review's second finding).
//!
//!    One IRETQ more is allowed, exactly where [`PROGRAM`] says (TASKS item 439). It is no way out
//!    of the kernel: it stands in a program of the boot proof, whose bytes the image holds as data
//!    in a section that is not executable, and what runs is the program's own copy, in ring 3.
//! 2. **A VERW before every HLT,** in one of [`HALTS`]: interrupts off, the word's test, the VERW,
//!    and an STI, if any, right before its HLT (condition D); or the start-up page's park loop,
//!    whose VERW runs whatever the word says (condition G).
//! 3. **In a block with a HLT, every STI is right before a HLT** (condition D): an STI before the
//!    VERW would let an interrupt in before the HLT and lose its wake-up.
//! 4. **Two forms of VERW only:** of the kernel's selector, RIP-relative, in a block that binds
//!    `selector` to `VERW_SELECTOR`; and the park loop's, of the word in its own page that holds
//!    the kernel's data selector. A block that tests the word binds `tsa` to `TSA_VERW`.
//! 5. **No `preserves_flags`** on a block with a VERW: VERW writes ZF (decision item 110).
//!
//! What it cannot see: that the word is decided as the amendment says (`speculation.rs`'s host
//! tests hold that), that VERW clears anything (no run can show it), or an instruction given as
//! bytes.

use crate::lex::{self, Kind, Token};
use crate::{Result, collect_files, repo_root};

/// The tree the gate reads.
const ROOT: &str = "framekernel";
/// The file of the trap exit, `cpu::halt` and the idle functions.
const CPU: &str = "framekernel/frame/src/cpu.rs";
/// The file of the start-up page's park loop.
const SMP: &str = "framekernel/frame/src/smp.rs";
/// The kernel's VERW.
const VERW: &str = "verw word ptr [rip + {selector}]";
/// The park loop's VERW.
const VERW_PARK: &str = "verw intuence_ap_trampoline_selector(%rip)";
/// The word's test.
const TEST: &str = "cmp byte ptr [rip + {tsa}], 0";
/// How the trap exit ends, from the word's test on, after its registers are restored.
const EXIT: [&str; 27] = [
    TEST,
    "je 5f",
    "test byte ptr [rsp + 24], 3",
    "jnz 6f",
    "cmp qword ptr [rsp], 2",
    "je 7f",
    "cmp qword ptr [rsp], 18",
    "je 7f",
    "5:",
    "add rsp, 16",
    "test byte ptr [rsp + 8], 3",
    "jz 4f",
    "swapgs",
    "4:",
    "iretq",
    "int3",
    "6:",
    "add rsp, 16",
    VERW,
    "swapgs",
    "iretq",
    "int3",
    "7:",
    "add rsp, 16",
    VERW,
    "iretq",
    "int3",
];
/// The sequences that may end in a HLT.
const HALTS: [&[&str]; 3] = [
    &["cli", TEST, "je 2f", VERW, "2:", "hlt"],
    &["cli", TEST, "je 2f", VERW, "2:", "sti", "hlt"],
    &["cli", VERW_PARK, "hlt"],
];
/// The kernel's one far return: after `lgdt`, `cpu::init` reloads CS with the kernel's own code
/// selector and returns to the next instruction, so it never leaves ring 0. It must stay in `CPU`,
/// stay this sequence, and push `code = in(reg) u64::from(KERNEL_CODE)`: a far return that pushed a
/// selector of ring 3 would be a way out to it.
const RELOAD: [&str; 6] = [
    "push {code}",
    "lea {tmp}, [rip + 2f]",
    "push {tmp}",
    "retfq",
    "int3",
    "2:",
];
/// What the far return's selector must be bound to, without spaces.
const RELOAD_CODE: &str = "code=in(reg)u64::from(KERNEL_CODE)";
/// The file of the boot proof's ring-3 programs.
const PROGRAMS: &str = "framekernel/frame/src/proof_programs.rs";
/// The first and the last line of the block that holds those programs. The section's flags are "a"
/// alone, so nothing in it is executable: the kernel only reads those bytes, to copy them.
const PROGRAMS_SECTION: [&str; 2] = [
    ".pushsection .rodata.ipc_programs,\"a\",@progbits",
    ".popsection",
];
/// The only directive that may stand between the two, whatever follows it, and the only other line
/// that may begin with one. So nothing changes the section, and the only instruction that is given
/// as a byte there is INT1: the assembler does not take its name.
const PROGRAMS_DIRECTIVE: &str = ".globl";
const PROGRAMS_BYTE: &str = ".byte 0xf1";
/// The labels of the one program that may have an IRETQ, one alone and between the two, with an
/// INT3 behind it as behind the trap exit's (ADR-0017, Z10). It asks IRETQ for flags that ring 3
/// may not change, and reports what it got.
const PROGRAM: [&str; 2] = ["ipc_iret_start:", "ipc_iret_end:"];
/// Instructions that would be another way out to ring 3, or another way to idle. The guidance's
/// list of idle instructions names HLT, MWAIT and an I/O C-state; MONITORX and MWAITX (AMD's),
/// and TPAUSE and UMWAIT (Intel's), wait as well.
const FORBIDDEN: [&str; 28] = [
    "sysret", "sysretq", "sysretl", "sysexit", "sysexitq", "sysexitl", "iret", "iretd", "iretl",
    "iretw", "retf", "retfq", "retfw", "lret", "lretq", "lretl", "lretw", "eretu", "erets",
    "monitor", "mwait", "monitorx", "mwaitx", "tpause", "umwait", "vmrun", "vmlaunch", "vmresume",
];
/// The other instructions that the rules go by.
const WORDS: [&str; 4] = ["iretq", "hlt", "sti", "verw"];

pub(crate) fn gate() -> Result {
    let root = repo_root();
    let mut files = Vec::new();
    collect_files(
        &root.join(ROOT),
        &|_| false,
        &|name| name.ends_with(".rs"),
        &mut files,
    )
    .map_err(|e| format!("reading {ROOT}: {e}"))?;
    let mut sources = Vec::new();
    for path in files {
        let rel = path
            .strip_prefix(&root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("reading {rel}: {e}"))?;
        sources.push((rel, text));
    }
    let problems = check(&sources);
    if problems.is_empty() {
        println!(
            "xtask: tsa gate: in {} files under {ROOT}/, one return to ring 3 with VERW right before each IRETQ that needs it, a VERW before every HLT, every STI of an idle right before its HLT, and two forms of VERW (ADR-0017 Amendment 3; TASKS item 272)",
            sources.len()
        );
        return Ok(());
    }
    Err(format!(
        "the TSA gate (ADR-0017 Amendment 3; developer-tools/xtask/src/tsa.rs):\n  {}",
        problems.join("\n  ")
    ))
}

/// One assembly block: where it is, its instructions and labels, and its other arguments.
struct Block {
    rel: String,
    line: usize,
    lines: Vec<String>,
    rest: String,
}

/// The top-level arguments of the macro between `open` and `close`, as token ranges.
fn arguments(tokens: &[Token<'_>], open: usize, close: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut depth = 0;
    let mut from = open + 1;
    for (i, token) in tokens.iter().enumerate().take(close).skip(open + 1) {
        depth += lex::bracket(token).unwrap_or(0);
        if depth == 0 && token.is_punct(',') {
            out.push((from, i));
            from = i + 1;
        }
    }
    if from < close {
        out.push((from, close));
    }
    out
}

/// A template's tokens without the outer attributes before it (`#[cfg(...)] "text"`). The gate reads
/// such a template as though every configuration were on at once: a forbidden instruction or a halt
/// under any configuration is seen, and a line that only some configurations have, placed inside a
/// sequence, breaks that sequence.
fn without_attributes<'a, 'b>(part: &'b [Token<'a>]) -> &'b [Token<'a>] {
    let mut rest = part;
    while let [hash, open, ..] = rest
        && hash.is_punct('#')
        && open.is_punct('[')
        && let Some(close) = lex::closing(rest, 1)
    {
        rest = &rest[close + 1..];
    }
    rest
}

/// Whether `text`, before a colon, is a label: a name or a number, nothing else.
fn is_label(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '$'))
}

/// A line without its comment, from `//` or `#` on. With a quote in front of either, it may be part
/// of a string and no comment: the line stays whole then, so that nothing is lost.
fn without_comment(line: &str) -> &str {
    let end = [line.find("//"), line.find('#')]
        .into_iter()
        .flatten()
        .min()
        .unwrap_or(line.len());
    let code = &line[..end];
    if code.contains(['"', '\'']) {
        line
    } else {
        code
    }
}

/// A template's text, its escapes decoded, as statements: each line without its comment, split at
/// `;`, each label apart from what follows it, spaces made single, and lowercased, as the assembler
/// reads mnemonics in any case.
fn statements(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for piece in text
        .split(['\n', '\r'])
        .flat_map(|line| without_comment(line).split(';'))
    {
        let mut rest = piece.trim();
        while let Some((label, after)) = rest.split_once(':')
            && is_label(label.trim())
            && !after.starts_with(':')
        {
            out.push(format!("{}:", label.trim().to_lowercase()));
            rest = after.trim();
        }
        let line = rest.split_whitespace().collect::<Vec<_>>().join(" ");
        if !line.is_empty() {
            out.push(line.to_lowercase());
        }
    }
    out
}

/// Every assembly block of one file, and what the gate could not read of them.
fn blocks(rel: &str, source: &str) -> (Vec<Block>, Vec<String>) {
    let tokens = lex::tokens(source);
    let mut out = Vec::new();
    let mut problems = Vec::new();
    for (i, window) in tokens.windows(3).enumerate() {
        let [name, bang, open_token] = window else {
            continue;
        };
        let named = ["asm", "naked_asm", "global_asm"]
            .iter()
            .any(|n| name.is_ident(n));
        if !named || !bang.is_punct('!') || lex::bracket(open_token) != Some(1) {
            continue;
        }
        let line = lex::line_of(source, name.start);
        let open = i + 2;
        let Some(close) = lex::closing(&tokens, open) else {
            problems.push(format!(
                "{rel}:{line}: `{}!` is never closed: the gate cannot read it",
                name.text
            ));
            continue;
        };
        let mut lines = Vec::new();
        let mut rest = Vec::new();
        let mut templates = true;
        for (from, to) in arguments(&tokens, open, close) {
            let part = &tokens[from..to];
            let shown = part
                .iter()
                .map(|t| t.text.to_string())
                .collect::<Vec<_>>()
                .join(" ");
            match without_attributes(part) {
                [one] if templates && matches!(one.kind, Kind::Str { .. }) => {
                    let text = match one.kind {
                        Kind::Str { raw: true } => Some(one.text.to_string()),
                        _ => lex::unescape(one.text),
                    };
                    match text {
                        Some(text) if text.contains("/*") => problems.push(format!(
                            "{rel}:{line}: a template with a block comment, which the gate cannot read past"
                        )),
                        Some(text) => lines.extend(statements(&text)),
                        None => problems.push(format!(
                            "{rel}:{line}: a template with an escape the gate cannot read: \"{}\"",
                            one.text
                        )),
                    }
                }
                _ => {
                    templates = false;
                    // `name = in(reg) value`: the name is not what the operand is.
                    let head = match part {
                        [first, equals, head, ..]
                            if matches!(first.kind, Kind::Ident | Kind::RawIdent)
                                && equals.is_punct('=') =>
                        {
                            Some(head)
                        }
                        [head, ..] => Some(head),
                        [] => None,
                    };
                    let operand = head.is_some_and(|h| {
                        h.kind == Kind::Ident && crate::asmflags::OPERAND_HEADS.contains(&h.text)
                    });
                    if !operand {
                        problems.push(format!(
                            "{rel}:{line}: an argument the gate cannot read, `{shown}`: a template must be a plain string literal, and `concat!` or a macro's fragment is refused"
                        ));
                    }
                    rest.push(shown);
                }
            }
        }
        out.push(Block {
            rel: rel.to_string(),
            line,
            lines,
            rest: rest.join(", "),
        });
    }
    (out, problems)
}

/// The mnemonic of an instruction, or `None` for a label or a directive.
fn mnemonic(line: &str) -> Option<&str> {
    line.split_whitespace()
        .next()
        .filter(|word| !word.ends_with(':') && !word.starts_with('.'))
}

/// The first of the gate's words, [`WORDS`] and [`FORBIDDEN`], that stands in `line` otherwise than
/// as its first word. The rules go by that one, so they would not see it: behind a prefix, for
/// example. A word here is a run of letters, digits and underscores.
fn hidden_word(line: &str) -> Option<&str> {
    let ours = |word: &str| WORDS.contains(&word) || FORBIDDEN.contains(&word);
    let first = line.split_whitespace().next().filter(|word| ours(word));
    line[first.map_or(0, str::len)..]
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .find(|word| ours(word))
}

/// Whether the block binds `operand` to `value` (`selector = sym VERW_SELECTOR`).
fn binds(block: &Block, operand: &str, value: &str) -> bool {
    block.rest.split(", ").any(|argument| {
        argument.split_whitespace().collect::<Vec<_>>() == [operand, "=", "sym", value]
    })
}

fn check(sources: &[(String, String)]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut exits = 0;
    let mut parks = 0;
    let mut reloads = 0;
    for (rel, source) in sources {
        let (found, unread) = blocks(rel, source);
        problems.extend(unread);
        // `is_program` looks at one block. Its two labels may stand once each in the whole file.
        let labels_once = PROGRAM.iter().all(|label| {
            let lines = found.iter().flat_map(|block| &block.lines);
            lines.filter(|line| line == label).count() == 1
        });
        for block in found {
            let at = format!("{}:{}", block.rel, block.line);
            for (i, line) in block.lines.iter().enumerate() {
                if let Some(word) = hidden_word(line) {
                    problems.push(format!(
                        "{at}: `{line}`: `{word}` stands otherwise than as its line's first word, where the gate cannot hold it"
                    ));
                }
                if let Some(m) = mnemonic(line)
                    && FORBIDDEN.contains(&m)
                {
                    if is_reload(&block, i) {
                        reloads += 1;
                        continue;
                    }
                    problems.push(format!(
                        "{at}: `{line}`: another way out to ring 3 or into idle; ADR-0017 Amendment 3 must hold it, and this gate with it, before it is built"
                    ));
                }
            }
            let verws: Vec<&String> = block
                .lines
                .iter()
                .filter(|l| mnemonic(l) == Some("verw"))
                .collect();
            for line in &verws {
                let park = block.rel == SMP && line.as_str() == VERW_PARK;
                if line.as_str() != VERW && !park {
                    problems.push(format!(
                        "{at}: `{line}`: a VERW must be `{VERW}`, or the park loop's `{VERW_PARK}` in {SMP}"
                    ));
                }
            }
            if !verws.is_empty() && block.rest.contains("preserves_flags") {
                problems.push(format!(
                    "{at}: a block with a VERW declares `preserves_flags`, but VERW writes ZF"
                ));
            }
            if block.lines.iter().any(|l| l == VERW) && !binds(&block, "selector", "VERW_SELECTOR")
            {
                problems.push(format!(
                    "{at}: the block's VERW must read `selector = sym VERW_SELECTOR`"
                ));
            }
            if block.lines.iter().any(|l| l == TEST) && !binds(&block, "tsa", "TSA_VERW") {
                problems.push(format!(
                    "{at}: the block's test must read `tsa = sym TSA_VERW`"
                ));
            }
            if !(labels_once && is_program(&block)) {
                check_exit(&block, &at, &mut exits, &mut problems);
            }
            check_halts(&block, &at, &mut parks, &mut problems);
        }
    }
    if exits != 1 {
        problems.push(format!(
            "{CPU}: the trap exit must be the kernel's one block with IRETQ, ending as ADR-0017 Amendment 3 allows; {exits} such blocks were found"
        ));
    }
    if reloads > 1 {
        problems.push(format!(
            "{CPU}: the far return that reloads CS may be there once; {reloads} were found"
        ));
    }
    if parks != 1 {
        problems.push(format!(
            "{SMP}: the park loop must halt once, after its own VERW; {parks} such halts were found"
        ));
    }
    problems
}

/// Whether line `i` of `block` is the far return of `cpu::init`'s CS reload (`RELOAD`).
fn is_reload(block: &Block, i: usize) -> bool {
    let at = RELOAD.iter().position(|l| *l == "retfq").unwrap_or(0);
    let Some(from) = i.checked_sub(at) else {
        return false;
    };
    block.rel == CPU
        && block
            .lines
            .get(from..from + RELOAD.len())
            .is_some_and(|lines| lines.iter().zip(RELOAD).all(|(line, want)| line == want))
        && block
            .rest
            .split(", ")
            .any(|a| a.split_whitespace().collect::<String>() == RELOAD_CODE)
}

/// Whether `block` holds the boot proof's programs, and its one IRETQ is the one that rule 1 allows
/// there: the whole block in the section that is not executable, and the IRETQ in its program, with
/// an INT3 right behind it.
fn is_program(block: &Block) -> bool {
    let [first, between @ .., last] = block.lines.as_slice() else {
        return false;
    };
    // Each line is INT1's byte, or begins with a label, the one directive, or an instruction, which
    // is letters and digits. A template's operand as a label is none of them: a directive could
    // stand behind it.
    let in_section = between.iter().all(|line| {
        let word = line.split_whitespace().next().unwrap_or("");
        word.strip_suffix(':').is_some_and(is_label)
            || word == PROGRAMS_DIRECTIVE
            || line == PROGRAMS_BYTE
            || word.chars().all(|c| c.is_ascii_alphanumeric())
    });
    let only = |wanted: &dyn Fn(&str) -> bool| {
        let mut found = between.iter().enumerate().filter(|(_, line)| wanted(line));
        match (found.next(), found.next()) {
            (Some((i, _)), None) => Some(i),
            _ => None,
        }
    };
    let (Some(start), Some(iretq), Some(end)) = (
        only(&|line| line == PROGRAM[0]),
        only(&|line| mnemonic(line) == Some("iretq")),
        only(&|line| line == PROGRAM[1]),
    ) else {
        return false;
    };
    block.rel == PROGRAMS
        && [first.as_str(), last.as_str()] == PROGRAMS_SECTION
        && in_section
        && start < iretq
        && iretq < end
        && between[iretq + 1] == "int3"
}

/// Rule 1, for one block.
fn check_exit(block: &Block, at: &str, exits: &mut usize, problems: &mut Vec<String>) {
    if !block.lines.iter().any(|l| mnemonic(l) == Some("iretq")) {
        return;
    }
    let tail = &EXIT[..];
    let ends = block.lines.len() >= tail.len()
        && block.lines[block.lines.len() - tail.len()..]
            .iter()
            .zip(tail)
            .all(|(line, want)| line == want);
    let before = block.lines.len().checked_sub(tail.len() + 1);
    let restored = before.is_some_and(|i| block.lines[i] == "pop rax");
    let iretqs = block
        .lines
        .iter()
        .filter(|l| mnemonic(l) == Some("iretq"))
        .count();
    if block.rel != CPU || !ends || !restored || iretqs != 3 {
        problems.push(format!(
            "{at}: an IRETQ must be in {CPU}'s trap exit, which must end, after `pop rax`, with exactly {tail:?} (condition E); or the only one in {PROGRAMS}, between {PROGRAM:?}, each there once, with `int3` right behind it, in a block from {:?} to {:?} with no directive between but `{PROGRAMS_DIRECTIVE}` and `{PROGRAMS_BYTE}` (TASKS item 439)",
            PROGRAMS_SECTION[0], PROGRAMS_SECTION[1]
        ));
    } else {
        *exits += 1;
    }
}

/// Rules 2 and 3, for one block.
fn check_halts(block: &Block, at: &str, parks: &mut usize, problems: &mut Vec<String>) {
    let lines = &block.lines;
    let halts: Vec<usize> = (0..lines.len())
        .filter(|&i| mnemonic(&lines[i]) == Some("hlt"))
        .collect();
    if halts.is_empty() {
        return;
    }
    for (i, line) in lines.iter().enumerate() {
        if mnemonic(line) == Some("sti") && lines.get(i + 1).map(String::as_str) != Some("hlt") {
            problems.push(format!(
                "{at}: an STI in a block that halts must be right before its HLT; this one is before `{}` (condition D)",
                lines.get(i + 1).map_or("nothing", String::as_str)
            ));
        }
    }
    for h in halts {
        let form = HALTS.iter().position(|form| {
            h + 1 >= form.len()
                && lines[h + 1 - form.len()..=h]
                    .iter()
                    .zip(form.iter())
                    .all(|(line, want)| line == want)
        });
        match form {
            Some(2) if block.rel == SMP => *parks += 1,
            Some(0 | 1) => {}
            _ => problems.push(format!(
                "{at}: a HLT must follow one of {HALTS:?}; here it follows {:?} (conditions D and G)",
                &lines[h.saturating_sub(6)..=h]
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXIT_GOOD: &str = r#"
#[unsafe(naked)]
extern "sysv64" fn exception_saved() {
    naked_asm!(
        "push rax", "call {dispatch}", "mov rsp, rax", "pop rbx", "pop rax",
        "cmp byte ptr [rip + {tsa}], 0", "je 5f", "test byte ptr [rsp + 24], 3", "jnz 6f",
        "cmp qword ptr [rsp], 2", "je 7f", "cmp qword ptr [rsp], 18", "je 7f",
        "5:", "add rsp, 16", "test byte ptr [rsp + 8], 3", "jz 4f", "swapgs", "4:", "iretq", "int3",
        "6:", "add rsp, 16", "verw word ptr [rip + {selector}]", "swapgs", "iretq", "int3",
        "7:", "add rsp, 16", "verw word ptr [rip + {selector}]", "iretq", "int3",
        dispatch = sym dispatch,
        tsa = sym TSA_VERW,
        selector = sym VERW_SELECTOR,
    );
}
pub fn halt() -> ! {
    loop {
        unsafe {
            asm!("cli", "cmp byte ptr [rip + {tsa}], 0", "je 2f", "verw word ptr [rip + {selector}]",
                "2:", "hlt", tsa = sym TSA_VERW, selector = sym VERW_SELECTOR, options(nostack));
        }
    }
}
pub fn idle() {
    unsafe {
        asm!("cli", "cmp byte ptr [rip + {tsa}], 0", "je 2f", "verw word ptr [rip + {selector}]",
            "2:", "sti", "hlt", tsa = sym TSA_VERW, selector = sym VERW_SELECTOR, options(nostack));
    }
}
pub fn enable() {
    unsafe { asm!("sti", options(nostack)) };
}
"#;

    const PARK_GOOD: &str = r#"
global_asm!(
    "callq *%rax",
    "1:",
    "cli",
    "verw intuence_ap_trampoline_selector(%rip)",
    "hlt",
    "jmp 1b",
    "intuence_ap_trampoline_selector:",
    ".word {kernel_data}",
    kernel_data = const crate::descriptors::KERNEL_DATA,
    options(att_syntax),
);
"#;

    fn run(cpu: &str, smp: &str, other: &str) -> Vec<String> {
        check(&[
            (CPU.to_string(), cpu.to_string()),
            (SMP.to_string(), smp.to_string()),
            ("framekernel/src/other.rs".to_string(), other.to_string()),
        ])
    }

    fn fails(cpu: &str, smp: &str, other: &str, part: &str) {
        let problems = run(cpu, smp, other);
        assert!(
            problems.iter().any(|p| p.contains(part)),
            "wanted {part:?} in {problems:#?}"
        );
    }

    #[test]
    fn assembly_written_another_way_is_read_as_the_assembler_reads_it() {
        // The review's four forms: an escape that hides a line break, a label before the HLT,
        // capitals, and another delimiter. The others are named beside them.
        for (other, part) in [
            (
                r#"fn f() { unsafe { asm!("sti\n hlt") } }"#,
                "a HLT must follow",
            ),
            (
                r#"fn f() { unsafe { asm!("1: hlt") } }"#,
                "a HLT must follow",
            ),
            (r#"fn f() { unsafe { asm!("HLT") } }"#, "a HLT must follow"),
            // A comment behind an instruction, with a colon at its end.
            (
                r#"fn f() { unsafe { asm!("hlt // idle:") } }"#,
                "a HLT must follow",
            ),
            (
                r#"fn f() { unsafe { asm!{"iretq"} } }"#,
                "an IRETQ must be in",
            ),
            (
                r#"fn f() { unsafe { asm!["Sti", "x: Hlt"] } }"#,
                "a HLT must follow",
            ),
            // A label or a semicolon before it.
            (
                r#"fn f() { unsafe { asm!("again: iretq") } }"#,
                "an IRETQ must be in",
            ),
            (
                r#"fn f() { unsafe { asm!("nop; iretq") } }"#,
                "an IRETQ must be in",
            ),
            // A comment right behind it, with either sign.
            (
                r#"fn f() { unsafe { asm!("iretq//x") } }"#,
                "an IRETQ must be in",
            ),
            (
                r#"fn f() { unsafe { asm!("iretq#x") } }"#,
                "an IRETQ must be in",
            ),
            // A comment that a carriage return ends, before it.
            (
                r#"fn f() { unsafe { asm!("nop // x\r iretq") } }"#,
                "an IRETQ must be in",
            ),
        ] {
            fails(EXIT_GOOD, PARK_GOOD, other, part);
        }
        assert_eq!(
            statements("1: 2:hlt ; mov rax, qword ptr fs:[0]\n {x:e}: nop"),
            ["1:", "2:", "hlt", "mov rax, qword ptr fs:[0]", "{x:e}: nop"]
        );
        // A comment goes to the line's end, whatever it holds.
        assert_eq!(
            statements("cli # a; hlt\n// iretq\r.ascii \"#\"; nop"),
            ["cli", ".ascii \"#\"", "nop"]
        );
    }

    #[test]
    fn a_word_of_the_gates_that_is_not_its_lines_first_is_refused() {
        // Behind a prefix, in small and in capital letters; behind a label that the gate does not
        // read as one; and with a suffix or a macro's argument at its end.
        for line in [
            "data16 iretq",
            "DATA16 IRETQ",
            "rex.w sysretq",
            "rep hlt",
            "cs sti",
            "data16 verw ax",
            "{x}: hlt",
            "iretq.d32",
            "sysretq.d32",
            r"iret\\a",
        ] {
            let other = format!("fn f() {{ unsafe {{ asm!(\"{line}\") }} }}");
            fails(
                EXIT_GOOD,
                PARK_GOOD,
                &other,
                "stands otherwise than as its line's first word",
            );
        }
        // Not in a comment, and not as a part of another word.
        for line in [
            "nop // no iretq, hlt",
            "nop # no sti",
            "call hlt_loop",
            "jmp ipc_iret_start",
        ] {
            let other = format!("fn f() {{ unsafe {{ asm!(\"{line}\") }} }}");
            assert_eq!(run(EXIT_GOOD, PARK_GOOD, &other), Vec::<String>::new());
        }
    }

    #[test]
    fn a_template_under_a_configuration_is_read_under_every_one() {
        // A HLT that only one configuration assembles is still a HLT.
        fails(
            EXIT_GOOD,
            PARK_GOOD,
            r#"fn f() { unsafe { asm!("nop", #[cfg(x)] "hlt") } }"#,
            "a HLT must follow",
        );
        // The trampoline's form: lines behind `#[cfg]` among plain ones, operands after them.
        let other = r#"global_asm!("cli", #[cfg(a)] "2:", #[cfg(a)] #[cfg(b)] "pause", "nop", x = const 1);"#;
        assert_eq!(run(EXIT_GOOD, PARK_GOOD, other), Vec::<String>::new());
        let (found, unread) = blocks("x.rs", other);
        assert!(unread.is_empty(), "{unread:#?}");
        assert_eq!(found[0].lines, ["cli", "2:", "pause", "nop"]);
    }

    #[test]
    fn only_the_kernels_own_far_return_is_allowed() {
        let reload = |code: &str| {
            format!(
                r#"fn init() {{ unsafe {{ asm!("lgdt [{{gdt}}]", "push {{code}}", "lea {{tmp}}, [rip + 2f]", "push {{tmp}}", "retfq", "int3", "2:", "mov ds, {{data:x}}", gdt = in(reg) &raw const gdt_ptr, code = in(reg) u64::from({code}), data = in(reg) u64::from(KERNEL_DATA), tmp = out(reg) _) }} }}"#
            )
        };
        let good = format!("{EXIT_GOOD}{}", reload("KERNEL_CODE"));
        assert_eq!(run(&good, PARK_GOOD, ""), Vec::<String>::new());
        // A selector of ring 3, the same block outside cpu.rs, a second one, or another sequence.
        fails(
            &format!("{EXIT_GOOD}{}", reload("USER_CODE")),
            PARK_GOOD,
            "",
            "another way out to ring 3",
        );
        fails(
            EXIT_GOOD,
            PARK_GOOD,
            &reload("KERNEL_CODE"),
            "another way out to ring 3",
        );
        fails(
            &format!("{good}{}", reload("KERNEL_CODE")),
            PARK_GOOD,
            "",
            "may be there once",
        );
        fails(
            &format!(
                "{EXIT_GOOD}{}",
                reload("KERNEL_CODE").replace(r#""push {tmp}", "#, "")
            ),
            PARK_GOOD,
            "",
            "another way out to ring 3",
        );
    }

    /// The block of the boot proof's programs, cut short.
    const PROGRAMS_GOOD: &str = r##"
global_asm!(
    r#"
    .pushsection .rodata.ipc_programs,"a",@progbits
    .globl ipc_int1_start
ipc_int1_start:
    .byte 0xF1
ipc_int1_end:

    // Asks `iretq` for other flags than a program has.
ipc_iret_start:
    lea rax, [rip + .Liret_back]
    push rax
    iretq
    int3
.Liret_back:
    syscall
ipc_iret_end:
    nop
    .popsection
"#,
    FLAGS_ASKED = const FLAGS_ASKED,
);
"##;

    /// What the gate says with `programs` as the file `rel`, beside a good trap exit and park loop.
    fn with_programs(rel: &str, programs: &str) -> Vec<String> {
        check(&[
            (CPU.to_string(), EXIT_GOOD.to_string()),
            (SMP.to_string(), PARK_GOOD.to_string()),
            (rel.to_string(), programs.to_string()),
        ])
    }

    /// [`PROGRAMS_GOOD`] with `to` in place of `from`, which it must hold once.
    fn programs_with(from: &str, to: &str) -> String {
        assert_eq!(PROGRAMS_GOOD.matches(from).count(), 1, "{from:?}");
        PROGRAMS_GOOD.replacen(from, to, 1)
    }

    #[test]
    fn one_program_of_the_boot_proof_may_have_an_iretq() {
        assert_eq!(with_programs(PROGRAMS, PROGRAMS_GOOD), Vec::<String>::new());
        let refused = |what: &str, rel: &str, programs: &str| {
            let problems = with_programs(rel, programs);
            assert!(
                !problems.is_empty() && problems.iter().all(|p| p.contains("an IRETQ must be in")),
                "{what}: {problems:#?}"
            );
        };
        refused("another file", "framekernel/src/other.rs", PROGRAMS_GOOD);
        refused(
            "the same block twice",
            PROGRAMS,
            &format!("{PROGRAMS_GOOD}{PROGRAMS_GOOD}"),
        );
        for label in PROGRAM {
            refused(
                "a label once more in the file",
                PROGRAMS,
                &format!("{PROGRAMS_GOOD}global_asm!(\"{label}\");"),
            );
        }
        for (what, from, to) in [
            (
                "behind the two labels",
                "    iretq\n    int3\n.Liret_back:\n    syscall\nipc_iret_end:\n",
                ".Liret_back:\n    syscall\nipc_iret_end:\n    iretq\n    int3\n",
            ),
            (
                "before the two labels",
                "ipc_iret_start:\n    lea rax, [rip + .Liret_back]\n    push rax\n    iretq\n    int3\n",
                "    iretq\n    int3\nipc_iret_start:\n    lea rax, [rip + .Liret_back]\n    push rax\n",
            ),
            ("no INT3", "    int3\n", ""),
            (
                "an INT3, but not right behind it",
                "    int3\n",
                "    nop\n    int3\n",
            ),
            ("a second one outside", "    nop\n", "    iretq\n"),
            (
                "a second one inside",
                "    iretq\n",
                "    iretq\n    iretq\n",
            ),
            (
                "a second one before a comment",
                "    syscall\n",
                "    iretq // again:\n",
            ),
            (
                "an executable section",
                "\"a\",@progbits",
                "\"ax\",@progbits",
            ),
            (
                "no section",
                "    .pushsection .rodata.ipc_programs,\"a\",@progbits\n",
                "",
            ),
            ("a section left open", "    .popsection\n", ""),
            (
                "the kernel's code in between",
                "    push rax\n",
                "    push rax\n    .text\n",
            ),
            (
                "another section in between",
                "    push rax\n",
                "    push rax\n    .section .text.other,\"ax\",@progbits\n",
            ),
            (
                "the section left in between",
                "    push rax\n",
                "    push rax\n    .popsection\n",
            ),
            (
                "a section behind a semicolon",
                "    push rax\n",
                "    push rax; .text\n",
            ),
            (
                "a section before a comment",
                "    push rax\n",
                "    push rax\n    .text // again:\n",
            ),
            (
                "a section behind an operand as a label",
                "    push rax\n",
                "    push rax\n    {x}: .text\n",
            ),
            (
                "an instruction as bytes",
                "    syscall\n",
                "    .byte 0x0F, 0x05\n",
            ),
            (
                "bytes behind INT1's",
                "    .byte 0xF1\n",
                "    .byte 0xF1, 0x0F, 0x05\n",
            ),
            ("no first label", "ipc_iret_start:\n", ""),
            ("no second label", "ipc_iret_end:\n", ""),
        ] {
            refused(what, PROGRAMS, &programs_with(from, to));
        }
        // Another way out in the program's place.
        let problems = with_programs(PROGRAMS, &programs_with("    syscall\n", "    iretd\n"));
        assert!(
            problems.len() == 1 && problems[0].contains("another way out to ring 3"),
            "{problems:#?}"
        );
        // Beside a good program, a second IRETQ in `cpu.rs` outside the trap exit.
        for second in ["iretq", "IRETQ"] {
            let cpu = format!("{EXIT_GOOD}fn f() {{ unsafe {{ asm!(\"{second}\") }} }}");
            let problems = check(&[
                (CPU.to_string(), cpu),
                (SMP.to_string(), PARK_GOOD.to_string()),
                (PROGRAMS.to_string(), PROGRAMS_GOOD.to_string()),
            ]);
            assert!(
                problems.len() == 1 && problems[0].contains("an IRETQ must be in"),
                "{second}: {problems:#?}"
            );
        }
    }

    #[test]
    fn the_kernel_as_it_stands_passes() {
        if let Err(problems) = gate() {
            panic!("{problems}");
        }
        // The exception is in use: it names the program that the proof has.
        let text = std::fs::read_to_string(repo_root().join(PROGRAMS)).expect("the programs");
        let (found, _) = blocks(PROGRAMS, &text);
        assert_eq!(found.iter().filter(|block| is_program(block)).count(), 1);
    }

    #[test]
    fn a_template_the_gate_cannot_read_is_refused() {
        for other in [
            r#"fn f() { unsafe { asm!(concat!("h", "lt")) } }"#,
            r#"macro_rules! m { ($t:expr) => { unsafe { core::arch::asm!($t) } } }"#,
            r#"fn f() { unsafe { asm!("nop", "\q") } }"#,
            r#"fn f() { unsafe { asm!("/* idle */ hlt") } }"#,
        ] {
            let problems = run(EXIT_GOOD, PARK_GOOD, other);
            assert!(
                problems.iter().any(|p| p.contains("the gate cannot read")),
                "{other}: {problems:#?}"
            );
        }
    }

    #[test]
    fn every_other_way_out_or_into_a_wait_is_refused() {
        for name in [
            "retf", "lret", "lretq", "lretl", "iretl", "iretw", "eretu", "erets", "monitorx",
            "mwaitx", "tpause", "umwait", "vmrun", "vmlaunch", "vmresume", "sysretq", "mwait",
        ] {
            let other = format!(
                "fn f() {{ unsafe {{ asm!(\"{}\") }} }}",
                name.to_uppercase()
            );
            fails(
                EXIT_GOOD,
                PARK_GOOD,
                &other,
                "another way out to ring 3 or into idle",
            );
        }
    }

    #[test]
    fn the_kernels_sequences_pass() {
        assert_eq!(run(EXIT_GOOD, PARK_GOOD, "fn f() {}"), Vec::<String>::new());
        // Several instructions in one string count one by one.
        let joined = EXIT_GOOD.replacen("\"2:\", \"sti\", \"hlt\"", "\"2:\", \"sti; hlt\"", 1);
        assert_eq!(run(&joined, PARK_GOOD, ""), Vec::<String>::new());
    }

    #[test]
    fn an_exit_without_its_verw_or_with_more_between_fails() {
        // C272-1's shape: the VERW before the return to ring 3 removed.
        let removed = EXIT_GOOD.replacen(
            "\"verw word ptr [rip + {selector}]\", \"swapgs\"",
            "\"swapgs\"",
            1,
        );
        fails(&removed, PARK_GOOD, "", "trap exit, which must end");
        // Something between VERW and IRETQ other than SWAPGS.
        let between =
            EXIT_GOOD.replacen("\"swapgs\", \"iretq\"", "\"swapgs\", \"nop\", \"iretq\"", 1);
        fails(&between, PARK_GOOD, "", "trap exit, which must end");
        // The vector read after it is dropped.
        let late = EXIT_GOOD.replacen(
            "\"cmp qword ptr [rsp], 2\"",
            "\"cmp qword ptr [rsp - 16], 2\"",
            1,
        );
        fails(&late, PARK_GOOD, "", "trap exit, which must end");
        // A second IRETQ elsewhere, or a SYSRET.
        fails(
            EXIT_GOOD,
            PARK_GOOD,
            "fn f() { unsafe { asm!(\"iretq\") } }",
            "an IRETQ must be",
        );
        fails(
            EXIT_GOOD,
            PARK_GOOD,
            "fn f() { unsafe { asm!(\"sysretq\") } }",
            "another way out",
        );
        fails(
            EXIT_GOOD,
            PARK_GOOD,
            "fn f() { unsafe { asm!(\"mwait\") } }",
            "another way out",
        );
    }

    #[test]
    fn a_halt_without_its_verw_or_an_sti_before_the_verw_fails() {
        // C272-2's shape: `halt`'s VERW removed.
        let removed = EXIT_GOOD.replacen(
            "\"je 2f\", \"verw word ptr [rip + {selector}]\",\n                \"2:\", \"hlt\"",
            "\"je 2f\",\n                \"2:\", \"hlt\"",
            1,
        );
        assert_ne!(removed, EXIT_GOOD);
        fails(&removed, PARK_GOOD, "", "a HLT must follow");
        // C272-5's shape: a VERW between STI and HLT.
        let sti_first = EXIT_GOOD.replacen(
            "\"je 2f\", \"verw word ptr [rip + {selector}]\",\n            \"2:\", \"sti\", \"hlt\"",
            "\"je 2f\", \"sti\", \"verw word ptr [rip + {selector}]\",\n            \"2:\", \"hlt\"",
            1,
        );
        assert_ne!(sti_first, EXIT_GOOD);
        fails(&sti_first, PARK_GOOD, "", "right before its HLT");
        // A park loop without its VERW.
        let park = PARK_GOOD.replacen(
            "    \"verw intuence_ap_trampoline_selector(%rip)\",\n",
            "",
            1,
        );
        fails(EXIT_GOOD, &park, "", "the park loop must halt once");
        // A HLT anywhere else.
        fails(
            EXIT_GOOD,
            PARK_GOOD,
            "fn f() { unsafe { asm!(\"cli\", \"hlt\") } }",
            "a HLT must follow",
        );
    }

    #[test]
    fn another_verw_or_flags_kept_or_operands_unbound_fail() {
        fails(
            EXIT_GOOD,
            PARK_GOOD,
            "fn f() { unsafe { asm!(\"verw ax\", options(nostack)) } }",
            "a VERW must be",
        );
        let kept = EXIT_GOOD.replacen(
            "options(nostack));\n        }\n    }",
            "options(nostack, preserves_flags));\n        }\n    }",
            1,
        );
        assert_ne!(kept, EXIT_GOOD);
        fails(&kept, PARK_GOOD, "", "preserves_flags");
        let unbound = EXIT_GOOD.replacen(
            "selector = sym VERW_SELECTOR,\n    );",
            "selector = sym OTHER,\n    );",
            1,
        );
        assert_ne!(unbound, EXIT_GOOD);
        fails(&unbound, PARK_GOOD, "", "`selector = sym VERW_SELECTOR`");
        let untested = EXIT_GOOD.replacen(
            "tsa = sym TSA_VERW,\n        selector",
            "tsa = sym OTHER,\n        selector",
            1,
        );
        assert_ne!(untested, EXIT_GOOD);
        fails(&untested, PARK_GOOD, "", "`tsa = sym TSA_VERW`");
        // The park loop's form anywhere but the start-up page.
        fails(
            EXIT_GOOD,
            PARK_GOOD,
            "fn f() { unsafe { asm!(\"verw intuence_ap_trampoline_selector(%rip)\") } }",
            "a VERW must be",
        );
    }
}
