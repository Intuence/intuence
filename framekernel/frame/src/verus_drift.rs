//! The drift test of Verus's copy of the frame allocator (CLAUDE.md §73; owner items 366 and 561;
//! TASKS item 149, stage 1: the coordinating session's condition 2 and the Founder session's
//! addition of 2026-12-17).
//!
//! Verus proves `tests/verus/frames/frames.rs`, a copy of `frames.rs`, in CI only
//! (`.github/ci/verus.sh`; owner item 366). This test, which `cargo xtask check` runs on every
//! change, ties the copy to the real code, so that what Verus proves is what the kernel runs:
//!
//! - **The compared items** must be the same token for token, once comments are taken out of both
//!   files and Verus's ghost code out of the copy by one fixed rule (below). They are the methods
//!   of [`COMPARED`], the constants of [`CONSTS`], `FrameAllocator`'s fields, `FrameError`, and
//!   `reserved_frames`. `allocatable`, `kept` and `reserved_frames` are trusted in the copy (the
//!   closed list in `tests/verus/check.py`), so their bodies here are the real ones.
//! - **Every method** of `FrameAllocator` in `frames.rs` is compared or listed in
//!   [`OUT_OF_SCOPE`], so a new method cannot escape the test. The copy holds no executable method
//!   that is not compared.
//! - **The copy's stubs** of `intuence-boot-info` are the real items.
//! - **Assumption (b)** of the specification's section 2: what can set or change the fields
//!   `allocatable` reads ([`A_FIELDS`]) is exactly [`WRITERS`], and no compared method names one
//!   of those functions.
//!
//! **The rule that strips the copy** takes out only what Verus's grammar makes ghost:
//! - a function's clauses: from the first clause keyword after its parameters to its body's `{`.
//!   A named return, `-> (r: T)`, becomes `-> T`;
//! - a loop's clauses: from the first clause keyword after `while`, `for` or `loop` to the loop
//!   body's `{`;
//! - `proof { … }` blocks, and `let ghost x …;` and `let tracked x …;` statements;
//! - `#[verifier::…]` attributes, and `spec fn` and `proof fn` items.
//!
//! Nothing else. Verus's `assert(…)` outside a `proof` block is not taken out, so it fails the test
//! (the copy keeps its asserts inside `proof` blocks), and Rust's `assert!` is executable and is
//! compared. The copy writes no `{` inside a clause: one there would end the strip early and fail
//! the test, never pass it. Verus's mode checking refuses executable code inside a `proof` block,
//! a clause or a ghost binding, so what the rule takes out cannot change what the code does.
#![forbid(unsafe_code)]

/// The real code.
const REAL: &str = include_str!("frames.rs");
/// Verus's copy, read when a test runs, not built in with `include_str!`: only this test reads
/// it, and the package is not made from it, so `package.yml` need not name it (the package's path
/// gate, TASKS items 293 and 306; the coordinating session's ruling of 2026-12-17 on PR 501). A
/// copy that is missing or cannot be read fails every test that reads it, naming its path.
fn copy() -> &'static str {
    static COPY: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    COPY.get_or_init(|| {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/verus/frames/frames.rs");
        std::fs::read_to_string(&path).unwrap_or_else(|e| {
            panic!(
                "the drift test cannot read Verus's copy at {}: {e}",
                path.display()
            )
        })
    })
}
/// `intuence-boot-info`, whose items the copy stubs.
const BOOT_INFO: &str = include_str!("../../../boot/info/src/lib.rs");
const CIT: &str = include_str!("../../../boot/info/src/cit.rs");

/// The methods of `FrameAllocator` that the copy holds and Verus checks, compared token for token.
const COMPARED: &[&str] = &[
    "set_free",
    "free_frames",
    "allocate",
    "kept",
    "allocatable",
    "is_free",
    "frame_is_free",
    "claim",
    "allocate_run",
    "free_run",
    "free",
];

/// The methods of `FrameAllocator` that stage 1 leaves out, each with why.
const OUT_OF_SCOPE: &[(&str, &str)] = &[
    ("new", "it establishes the invariant: stage 2"),
    ("reclaim", "it takes a kind of region over: stage 2"),
    ("reclaim_except", "it takes a kind of region over: stage 2"),
    (
        "keeps",
        "it reads the kept ranges, which no stage-1 method does: stage 2",
    ),
];

/// The constants the compared items name.
const CONSTS: &[&str] = &["FRAME", "BITS", "MAX_RESERVED", "MAX_KEPT"];

/// The fields `allocatable` reads (the specification's section 2).
const A_FIELDS: &[&str] = &["regions", "reclaimed", "reserved", "kept", "kept_count"];

/// What can set or change [`A_FIELDS`]: each function, with the field. `new`'s struct literal,
/// `reclaim` and `reclaim_except`, at `0c567011`.
const WRITERS: &[(&str, &str)] = &[
    ("new", "kept"),
    ("new", "kept_count"),
    ("new", "reclaimed"),
    ("new", "regions"),
    ("new", "reserved"),
    ("reclaim", "reclaimed"),
    ("reclaim_except", "kept"),
    ("reclaim_except", "kept_count"),
];

/// Verus's clause keywords.
const CLAUSES: &[&str] = &[
    "requires",
    "ensures",
    "recommends",
    "decreases",
    "invariant",
    "invariant_except_break",
    "invariant_ensures",
    "returns",
    "opens_invariants",
    "no_unwind",
];

/// The assignment operators.
const ASSIGN: &[&str] = &[
    "=", "+=", "-=", "*=", "/=", "%=", "^=", "&=", "|=", "<<=", ">>=",
];

/// Methods through which a call changes the value it is called on.
const MUT_METHODS: &[&str] = &[
    "iter_mut",
    "get_mut",
    "fill",
    "copy_from_slice",
    "clone_from_slice",
    "swap",
    "as_mut",
    "as_mut_slice",
    "first_mut",
    "last_mut",
    "split_at_mut",
    "sort",
    "sort_unstable",
    "reverse",
    "rotate_left",
    "rotate_right",
    "take",
    "replace",
    "set",
];

/// One token, with its line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Token<'a> {
    text: &'a str,
    line: usize,
}

/// The tokens of `source`, its comments left out. It reads the Rust these files hold and refuses
/// any character it does not.
fn lex(source: &str) -> Result<Vec<Token<'_>>, String> {
    const PUNCT: &[&str] = &[
        "<<=", ">>=", "...", "..=", "::", "->", "=>", "==", "!=", "<=", ">=", "&&", "||", "+=",
        "-=", "*=", "/=", "%=", "^=", "&=", "|=", "<<", ">>", "..",
    ];
    let bytes = source.as_bytes();
    let word = |b: u8| b == b'_' || b.is_ascii_alphanumeric();
    let mut tokens = Vec::new();
    let mut at = 0;
    let mut line = 1;
    while let Some(&c) = bytes.get(at) {
        let start = at;
        let rest = &bytes[at..];
        if c == b'\n' {
            line += 1;
            at += 1;
            continue;
        }
        if c.is_ascii_whitespace() {
            at += 1;
            continue;
        }
        if rest.starts_with(b"//") {
            while bytes.get(at).is_some_and(|&b| b != b'\n') {
                at += 1;
            }
            continue;
        }
        if rest.starts_with(b"/*") {
            let mut depth = 0usize;
            while at < bytes.len() {
                if bytes[at..].starts_with(b"/*") {
                    depth += 1;
                    at += 2;
                } else if bytes[at..].starts_with(b"*/") {
                    depth -= 1;
                    at += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    if bytes[at] == b'\n' {
                        line += 1;
                    }
                    at += 1;
                }
            }
            if depth != 0 {
                return Err(format!("line {line}: a comment is not closed"));
            }
            continue;
        }
        let token_line = line;
        if word(c) {
            while bytes.get(at).is_some_and(|&b| word(b)) {
                at += 1;
            }
        } else if c == b'"' {
            at += 1;
            while let Some(&b) = bytes.get(at) {
                if b == b'"' {
                    break;
                }
                if b == b'\\' {
                    at += 1;
                }
                if bytes.get(at) == Some(&b'\n') {
                    line += 1;
                }
                at += 1;
            }
            if at >= bytes.len() {
                return Err(format!("line {token_line}: a string is not closed"));
            }
            at += 1;
        } else if c == b'\'' {
            // A character ('x' or '\n') or a lifetime ('a).
            if bytes.get(at + 1) == Some(&b'\\') {
                at += 2;
                while bytes.get(at).is_some_and(|&b| b != b'\'') {
                    at += 1;
                }
                at += 1;
            } else if bytes.get(at + 2) == Some(&b'\'') {
                at += 3;
            } else {
                at += 1;
                while bytes.get(at).is_some_and(|&b| word(b)) {
                    at += 1;
                }
            }
        } else if let Some(p) = PUNCT.iter().find(|p| rest.starts_with(p.as_bytes())) {
            at += p.len();
        } else if b"+-*/%^!&|=<>@.,;:#$?~{}[]()".contains(&c) {
            at += 1;
        } else {
            return Err(format!(
                "line {line}: a character the drift test does not read (byte {c:#04x})"
            ));
        }
        let text = source
            .get(start..at)
            .ok_or_else(|| format!("line {token_line}: a token that is not whole characters"))?;
        tokens.push(Token {
            text,
            line: token_line,
        });
    }
    Ok(tokens)
}

/// Whether `text` is an identifier or a keyword.
fn is_word(text: &str) -> bool {
    text.bytes()
        .next()
        .is_some_and(|b| b == b'_' || b.is_ascii_alphabetic())
}

/// The index of the token that closes the bracket at `open`.
fn closing(tokens: &[Token<'_>], open: usize) -> Option<usize> {
    let (o, c) = match tokens.get(open)?.text {
        "{" => ("{", "}"),
        "(" => ("(", ")"),
        "[" => ("[", "]"),
        _ => return None,
    };
    let mut depth = 0usize;
    for (at, token) in tokens.iter().enumerate().skip(open) {
        if token.text == o {
            depth += 1;
        } else if token.text == c {
            depth -= 1;
            if depth == 0 {
                return Some(at);
            }
        }
    }
    None
}

/// Where each occurrence of `pattern` starts.
fn find(tokens: &[Token<'_>], pattern: &[&str]) -> Vec<usize> {
    (0..tokens.len())
        .filter(|&at| {
            pattern
                .iter()
                .enumerate()
                .all(|(k, p)| tokens.get(at + k).is_some_and(|t| t.text == *p))
        })
        .collect()
}

/// The one place `pattern` stands in `tokens`, or why there is not one.
fn find_one(tokens: &[Token<'_>], pattern: &[&str], file: &str) -> Result<usize, String> {
    match find(tokens, pattern).as_slice() {
        [one] => Ok(*one),
        found => Err(format!(
            "{file}: `{}` stands {} times, not once",
            pattern.join(" "),
            found.len()
        )),
    }
}

/// `tokens` without its `#[verifier::…]` and `#![verifier::…]` attributes.
fn without_verifier_attributes<'a>(tokens: &[Token<'a>]) -> Vec<Token<'a>> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(token) = tokens.get(at) {
        if token.text == "#" {
            let open = if tokens.get(at + 1).is_some_and(|t| t.text == "!") {
                at + 2
            } else {
                at + 1
            };
            if tokens.get(open).is_some_and(|t| t.text == "[")
                && tokens.get(open + 1).is_some_and(|t| t.text == "verifier")
                && let Some(close) = closing(tokens, open)
            {
                at = close + 1;
                continue;
            }
        }
        out.push(*token);
        at += 1;
    }
    out
}

/// Where the item whose keyword (`fn`, `const`, `struct`, `enum`) stands at `at` starts: back over
/// its qualifiers.
fn item_start(tokens: &[Token<'_>], mut at: usize) -> usize {
    let text = |p: Option<usize>| p.and_then(|p| tokens.get(p)).map(|t| t.text);
    loop {
        match text(at.checked_sub(1)) {
            Some(
                "pub" | "const" | "open" | "closed" | "spec" | "proof" | "uninterp" | "broadcast",
            ) => at -= 1,
            Some(")")
                if text(at.checked_sub(4)) == Some("pub")
                    && text(at.checked_sub(3)) == Some("(") =>
            {
                at -= 4;
            }
            _ => return at,
        }
    }
}

/// The index of the first token at or after `from` whose text is one of `want`.
fn next_of(tokens: &[Token<'_>], from: usize, want: &[&str]) -> Option<usize> {
    tokens
        .get(from..)?
        .iter()
        .position(|t| want.contains(&t.text))
        .map(|p| p + from)
}

/// The last token of the function whose `fn` stands at `at`: its body's `}`, or the `;` of one
/// with no body.
fn fn_end(tokens: &[Token<'_>], at: usize) -> Option<usize> {
    let open = next_of(tokens, at, &["("])?;
    let close = closing(tokens, open)?;
    let next = next_of(tokens, close, &["{", ";"])?;
    if tokens[next].text == ";" {
        Some(next)
    } else {
        closing(tokens, next)
    }
}

/// The last token of the item whose keyword stands at `at`: a `const`'s `;`, a `struct`'s or an
/// `enum`'s `}`.
fn item_end(tokens: &[Token<'_>], at: usize) -> Option<usize> {
    let next = next_of(tokens, at, &["{", ";"])?;
    if tokens[next].text == ";" {
        Some(next)
    } else {
        closing(tokens, next)
    }
}

/// The texts of `tokens[from..=to]`.
fn texts<'a>(tokens: &[Token<'a>], from: usize, to: usize) -> Vec<&'a str> {
    tokens
        .get(from..=to)
        .unwrap_or_default()
        .iter()
        .map(|t| t.text)
        .collect()
}

/// The first token at bracket depth 0 in `tokens[from..]` whose text is one of `want`.
fn at_depth_zero(tokens: &[Token<'_>], from: usize, want: &[&str]) -> Option<usize> {
    let mut depth = 0i64;
    for (at, token) in tokens.iter().enumerate().skip(from) {
        match token.text {
            "(" | "[" => depth += 1,
            ")" | "]" => depth -= 1,
            text if depth == 0 && want.contains(&text) => return Some(at),
            _ => {}
        }
    }
    None
}

/// A function of the copy, `tokens[start..=end]`, its ghost code taken out by the rule in this
/// module's documentation.
fn stripped_fn<'a>(tokens: &[Token<'a>], start: usize, end: usize) -> Result<Vec<&'a str>, String> {
    let item = tokens.get(start..=end).unwrap_or_default();
    let line = item.first().map_or(0, |t| t.line);
    let open = next_of(item, 0, &["("])
        .ok_or_else(|| format!("line {line}: a function with no parameters' list"))?;
    let close = closing(item, open).ok_or_else(|| format!("line {line}: parameters not closed"))?;
    let body = next_of(item, close, &["{"])
        .ok_or_else(|| format!("line {line}: a function with no body"))?;
    let mut out = texts(item, 0, close);
    // The header's tail: a return type, then clauses.
    let tail = &item[close + 1..body];
    let named = tail.len() >= 4
        && tail[0].text == "->"
        && tail[1].text == "("
        && is_word(tail[2].text)
        && tail[3].text == ":";
    let rest = if named {
        let end = closing(tail, 1).ok_or_else(|| format!("line {line}: a return not closed"))?;
        out.push("->");
        out.extend(tail[4..end].iter().map(|t| t.text));
        &tail[end + 1..]
    } else {
        tail
    };
    let clause = rest
        .iter()
        .position(|t| CLAUSES.contains(&t.text))
        .unwrap_or(rest.len());
    out.extend(rest[..clause].iter().map(|t| t.text));
    // The body.
    let body = &item[body..];
    let mut at = 0;
    while let Some(token) = body.get(at) {
        let next = |n: usize| body.get(at + n).map(|t| t.text);
        if token.text == "proof" && next(1) == Some("{") {
            at = closing(body, at + 1)
                .ok_or_else(|| format!("line {}: a proof block not closed", token.line))?
                + 1;
            continue;
        }
        if token.text == "let"
            && matches!(next(1), Some("ghost" | "tracked"))
            && next(2).is_some_and(is_word)
        {
            at = at_depth_zero(body, at, &[";"])
                .ok_or_else(|| format!("line {}: a ghost binding not ended", token.line))?
                + 1;
            continue;
        }
        if matches!(token.text, "while" | "for" | "loop") {
            let open = next_of(body, at, &["{"])
                .ok_or_else(|| format!("line {}: a loop with no body", token.line))?;
            let clause = at_depth_zero(&body[..open], at, CLAUSES).unwrap_or(open);
            out.extend(body[at..clause].iter().map(|t| t.text));
            at = open;
            continue;
        }
        out.push(token.text);
        at += 1;
    }
    Ok(out)
}

/// One function of an `impl`.
#[derive(Debug, Clone)]
struct Function {
    name: String,
    /// Neither `spec` nor `proof`.
    exec: bool,
    /// Its first token (its first qualifier), and its last.
    start: usize,
    end: usize,
}

/// Each function of the `impl` whose `{` stands at `open`.
fn functions_of(tokens: &[Token<'_>], open: usize) -> Result<Vec<Function>, String> {
    let close = closing(tokens, open).ok_or("an impl not closed")?;
    let mut found = Vec::new();
    let mut at = open + 1;
    while at < close {
        if tokens[at].text == "#" {
            let bracket = if tokens.get(at + 1).is_some_and(|t| t.text == "!") {
                at + 2
            } else {
                at + 1
            };
            at = closing(tokens, bracket)
                .ok_or_else(|| format!("line {}: an attribute not closed", tokens[at].line))?
                + 1;
            continue;
        }
        let f = next_of(tokens, at, &["fn", "{", ";"])
            .filter(|&k| k < close && tokens[k].text == "fn")
            .ok_or_else(|| {
                format!(
                    "line {}: an item of the impl that is not a function",
                    tokens[at].line
                )
            })?;
        let name = tokens
            .get(f + 1)
            .map(|t| t.text.to_string())
            .ok_or("a function with no name")?;
        let ghost = tokens[at..f]
            .iter()
            .any(|t| matches!(t.text, "spec" | "proof"));
        let end = fn_end(tokens, f).ok_or_else(|| format!("`{name}` is not closed"))?;
        found.push(Function {
            name,
            exec: !ghost,
            start: at,
            end,
        });
        at = end + 1;
    }
    Ok(found)
}

/// The fields of [`A_FIELDS`] that the tokens of one function set or change.
fn writes<'a>(t: &[Token<'a>]) -> Vec<&'a str> {
    let text = |k: Option<usize>| k.and_then(|k| t.get(k)).map(|x| x.text);
    let mut found = Vec::new();
    for (i, token) in t.iter().enumerate() {
        if token.text == "."
            && let Some(field) = text(Some(i + 1)).filter(|f| A_FIELDS.contains(f))
        {
            // Past an index, `x.field[…]`.
            let mut k = i + 2;
            if text(Some(k)) == Some("[") {
                k = closing(t, k).map_or(k, |c| c + 1);
            }
            let assigned = text(Some(k)).is_some_and(|n| ASSIGN.contains(&n));
            let mutated = text(Some(k)) == Some(".")
                && text(Some(k + 1)).is_some_and(|m| MUT_METHODS.contains(&m));
            // `&mut a.b.field`: back over the place to its start.
            let mut s = i;
            while text(s.checked_sub(1)).is_some_and(is_word) {
                if text(s.checked_sub(2)) == Some(".") {
                    s -= 2;
                } else {
                    s -= 1;
                    break;
                }
            }
            let borrowed =
                text(s.checked_sub(1)) == Some("mut") && text(s.checked_sub(2)) == Some("&");
            // `(…, x.field, …) = …`: the innermost bracket around it, closed and assigned.
            let mut depth = 0usize;
            let mut tuple = false;
            for (k, before) in t.iter().enumerate().take(i).rev() {
                match before.text {
                    ")" | "]" => depth += 1,
                    "(" | "[" if depth > 0 => depth -= 1,
                    "(" => {
                        tuple = closing(t, k).is_some_and(|c| text(Some(c + 1)) == Some("="));
                        break;
                    }
                    ";" | "{" | "}" => break,
                    _ => {}
                }
            }
            if assigned || mutated || borrowed || tuple {
                found.push(field);
            }
        }
        // A struct literal: `Self { … }` or `FrameAllocator { … }`, not a definition.
        if matches!(token.text, "Self" | "FrameAllocator")
            && text(Some(i + 1)) == Some("{")
            && text(i.checked_sub(1)) != Some("struct")
            && let Some(close) = closing(t, i + 1)
        {
            let mut depth = 0usize;
            for (k, inside) in t.iter().enumerate().take(close).skip(i + 2) {
                match inside.text {
                    "{" | "(" | "[" => depth += 1,
                    "}" | ")" | "]" => depth -= 1,
                    f if depth == 0
                        && A_FIELDS.contains(&f)
                        && matches!(text(k.checked_sub(1)), Some("{" | ","))
                        && matches!(text(Some(k + 1)), Some(":" | "," | "}")) =>
                    {
                        found.push(f);
                    }
                    _ => {}
                }
            }
        }
    }
    found
}

/// How `real` and `copy`, two items' tokens, differ: nothing, if they do not.
fn difference(what: &str, real: &[&str], copy: &[&str]) -> Option<String> {
    if real == copy {
        return None;
    }
    let at = real.iter().zip(copy).take_while(|(r, c)| r == c).count();
    let show = |v: &[&str]| {
        v.get(at..)
            .unwrap_or_default()
            .iter()
            .take(8)
            .copied()
            .collect::<Vec<_>>()
            .join(" ")
    };
    Some(format!(
        "{what}: the copy differs from the real code at token {at}: `{}` in the real code, `{}` in the copy",
        show(real),
        show(copy)
    ))
}

/// The tokens of the item that `pattern` (its keyword first) names, once, in `tokens`.
fn item<'a>(tokens: &[Token<'a>], pattern: &[&str], file: &str) -> Result<Vec<&'a str>, String> {
    let at = find_one(tokens, pattern, file)?;
    let end = item_end(tokens, at)
        .ok_or_else(|| format!("{file}: `{}` is not closed", pattern.join(" ")))?;
    Ok(texts(tokens, item_start(tokens, at), end))
}

/// What differs between `real` (`frames.rs`) and `copy` (Verus's), with `boot_info` and `cit` the
/// boot-info crate's `lib.rs` and `cit.rs`: nothing, if they agree.
fn drift(real: &str, copy: &str, boot_info: &str, cit: &str) -> Vec<String> {
    drift_or_unreadable(real, copy, boot_info, cit).unwrap_or_else(|e| vec![e])
}

fn drift_or_unreadable(
    real: &str,
    copy: &str,
    boot_info: &str,
    cit: &str,
) -> Result<Vec<String>, String> {
    let real_tokens = lex(real).map_err(|e| format!("frames.rs: {e}"))?;
    let copy_tokens =
        without_verifier_attributes(&lex(copy).map_err(|e| format!("the copy: {e}"))?);
    let boot_tokens = lex(boot_info).map_err(|e| format!("boot info: {e}"))?;
    let cit_tokens = lex(cit).map_err(|e| format!("cit.rs: {e}"))?;
    let mut problems = Vec::new();

    // The constants, the error type, the struct and the stubs: their tokens, as they stand.
    for &name in CONSTS {
        let pattern = ["const", name, ":"];
        problems.extend(difference(
            &format!("the constant `{name}`"),
            &item(&real_tokens, &pattern, "frames.rs")?,
            &item(&copy_tokens, &pattern, "the copy")?,
        ));
    }
    for (pattern, what) in [
        (["enum", "FrameError"], "`FrameError`"),
        (["struct", "FrameAllocator"], "`FrameAllocator`'s fields"),
    ] {
        problems.extend(difference(
            what,
            &item(&real_tokens, &pattern, "frames.rs")?,
            &item(&copy_tokens, &pattern, "the copy")?,
        ));
    }
    for (pattern, original, file) in [
        (
            &["struct", "MemoryRegion"][..],
            &boot_tokens,
            "boot/info/src/lib.rs",
        ),
        (
            &["enum", "RegionKind"][..],
            &boot_tokens,
            "boot/info/src/lib.rs",
        ),
        (
            &["const", "MAX_CIT_ROOTS", ":"][..],
            &cit_tokens,
            "boot/info/src/cit.rs",
        ),
    ] {
        problems.extend(difference(
            &format!("the stub `{}`", pattern[1]),
            &item(original, pattern, file)?,
            &item(&copy_tokens, pattern, "the copy")?,
        ));
    }

    // `reserved_frames`, a free function.
    let r_at = find_one(&real_tokens, &["fn", "reserved_frames"], "frames.rs")?;
    let c_at = find_one(&copy_tokens, &["fn", "reserved_frames"], "the copy")?;
    let r_end = fn_end(&real_tokens, r_at).ok_or("frames.rs: `reserved_frames` is not closed")?;
    let c_end = fn_end(&copy_tokens, c_at).ok_or("the copy: `reserved_frames` is not closed")?;
    problems.extend(difference(
        "`reserved_frames`",
        &texts(&real_tokens, item_start(&real_tokens, r_at), r_end),
        &stripped_fn(&copy_tokens, item_start(&copy_tokens, c_at), c_end)?,
    ));

    // The methods.
    let header = [
        "impl",
        "<",
        "'a",
        ">",
        "FrameAllocator",
        "<",
        "'a",
        ">",
        "{",
    ];
    let real_impl = find_one(&real_tokens, &header, "frames.rs")? + header.len() - 1;
    let copy_impl = find_one(&copy_tokens, &header, "the copy")? + header.len() - 1;
    let real_methods = functions_of(&real_tokens, real_impl)?;
    let copy_methods = functions_of(&copy_tokens, copy_impl)?;
    for method in &real_methods {
        let name = method.name.as_str();
        if !COMPARED.contains(&name) && !OUT_OF_SCOPE.iter().any(|(n, _)| *n == name) {
            problems.push(format!(
                "frames.rs: the method `{name}` of FrameAllocator is neither compared nor listed as out of stage 1's scope (COMPARED and OUT_OF_SCOPE in verus_drift.rs)"
            ));
        }
    }
    for method in copy_methods.iter().filter(|m| m.exec) {
        if !COMPARED.contains(&method.name.as_str()) {
            problems.push(format!(
                "the copy: the executable method `{}` is not one the drift test compares",
                method.name
            ));
        }
    }
    for &name in COMPARED {
        let real = real_methods.iter().find(|m| m.name == name);
        let copy = copy_methods.iter().find(|m| m.name == name && m.exec);
        match (real, copy) {
            (Some(r), Some(c)) => problems.extend(difference(
                &format!("the method `{name}`"),
                &texts(&real_tokens, r.start, r.end),
                &stripped_fn(&copy_tokens, c.start, c.end)?,
            )),
            (None, _) => problems.push(format!("frames.rs: no method `{name}`")),
            (_, None) => problems.push(format!("the copy: no executable method `{name}`")),
        }
    }

    // Assumption (b): what sets or changes what `allocatable` reads, outside the tests.
    let tests = find(&real_tokens, &["mod", "tests", "{"]);
    let test_span = tests
        .first()
        .and_then(|&at| closing(&real_tokens, at + 2).map(|end| at..=end));
    let mut written: Vec<(String, String)> = Vec::new();
    for at in find(&real_tokens, &["fn"]) {
        if test_span.as_ref().is_some_and(|span| span.contains(&at)) {
            continue;
        }
        let (Some(name), Some(end)) = (real_tokens.get(at + 1), fn_end(&real_tokens, at)) else {
            continue;
        };
        for field in writes(real_tokens.get(at..=end).unwrap_or_default()) {
            written.push((name.text.to_string(), field.to_string()));
        }
    }
    written.sort();
    written.dedup();
    let mut expected: Vec<(String, String)> = WRITERS
        .iter()
        .map(|(f, x)| (f.to_string(), x.to_string()))
        .collect();
    expected.sort();
    if written != expected {
        problems.push(format!(
            "frames.rs: what can set or change the fields `allocatable` reads is {written:?}, not WRITERS ({expected:?}): assumption (b) of TASKS item 149's specification, section 2"
        ));
    }
    for method in real_methods
        .iter()
        .filter(|m| COMPARED.contains(&m.name.as_str()))
    {
        let body = real_tokens
            .get(method.start..=method.end)
            .unwrap_or_default();
        let mut after_path = false;
        for token in body {
            if matches!(token.text, "reclaim" | "reclaim_except")
                || (token.text == "new" && after_path)
            {
                problems.push(format!(
                    "frames.rs: the method `{}` names `{}`, which changes what `allocatable` reads (line {})",
                    method.name, token.text, token.line
                ));
            }
            after_path = token.text == "::";
        }
    }
    Ok(problems)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `text` with `from`, found exactly once, made `to`.
    fn edited(text: &str, from: &str, to: &str) -> String {
        assert_eq!(text.matches(from).count(), 1, "{from:?}");
        text.replacen(from, to, 1)
    }

    fn problems(real: &str, copy: &str) -> Vec<String> {
        drift(real, copy, BOOT_INFO, CIT)
    }

    /// The one that holds every one of `words`.
    fn holds(problems: &[String], words: &[&str]) -> bool {
        problems.iter().any(|p| words.iter().all(|w| p.contains(w)))
    }

    #[test]
    fn the_copy_is_the_real_code() {
        assert_eq!(problems(REAL, copy()), Vec::<String>::new());
    }

    /// Control: one token of a compared method's executable line.
    #[test]
    fn a_changed_token_in_a_compared_method_is_found() {
        let real = edited(REAL, "self.next = frame + 1;", "self.next = frame + 2;");
        let found = problems(&real, copy());
        assert!(holds(&found, &["the method `allocate`"]), "{found:#?}");
    }

    /// Control: a field's type.
    #[test]
    fn a_changed_field_type_is_found() {
        let real = edited(
            REAL,
            "    kept_count: usize,\n    frames: u64,",
            "    kept_count: usize,\n    frames: u32,",
        );
        let found = problems(&real, copy());
        assert!(holds(&found, &["`FrameAllocator`'s fields"]), "{found:#?}");
    }

    /// Control: a method of the real code that is neither compared nor listed.
    #[test]
    fn a_new_method_is_found() {
        let real = edited(
            REAL,
            "    /// Returns the frame at `addr` to the allocator.",
            "    pub fn spare(&self) -> u64 {\n        self.free\n    }\n\n    /// Returns the frame at `addr` to the allocator.",
        );
        let found = problems(&real, copy());
        assert!(
            holds(&found, &["`spare`", "neither compared"]),
            "{found:#?}"
        );
    }

    /// Control (the Founder session's): a new writer of what `allocatable` reads, in `free`.
    #[test]
    fn a_new_writer_of_what_allocatable_reads_is_found() {
        let real = edited(
            REAL,
            "        self.set_free(frame, true);\n        Ok(())",
            "        self.set_free(frame, true);\n        self.kept_count += 1;\n        Ok(())",
        );
        let found = problems(&real, copy());
        assert!(
            holds(&found, &["\"free\"", "\"kept_count\"", "assumption (b)"]),
            "{found:#?}"
        );
    }

    /// Control: a compared method that calls a writer.
    #[test]
    fn a_writer_reached_from_stage_1_is_found() {
        let real = edited(
            REAL,
            "        self.set_free(addr / FRAME, false);\n        true",
            "        self.set_free(addr / FRAME, false);\n        self.reclaim(RegionKind::Usable);\n        true",
        );
        let found = problems(&real, copy());
        assert!(holds(&found, &["`claim`", "names `reclaim`"]), "{found:#?}");
    }

    /// Control: Rust's `assert!` in the copy is executable, and compared.
    #[test]
    fn an_assert_macro_in_the_copy_is_found() {
        let copy = edited(
            copy(),
            "        self.set_free(frame, true);\n        Ok(())",
            "        self.set_free(frame, true);\n        assert!(self.free > 0);\n        Ok(())",
        );
        let found = problems(REAL, &copy);
        assert!(holds(&found, &["the method `free`"]), "{found:#?}");
    }

    /// Control: Verus's `assert(…)` outside a `proof` block is not taken out.
    #[test]
    fn a_verus_assert_outside_a_proof_block_is_found() {
        let copy = edited(
            copy(),
            "        self.set_free(frame, true);\n        Ok(())",
            "        self.set_free(frame, true);\n        assert(self.free > 0);\n        Ok(())",
        );
        let found = problems(REAL, &copy);
        assert!(holds(&found, &["the method `free`"]), "{found:#?}");
    }

    /// Control: a constant of the copy.
    #[test]
    fn a_changed_constant_is_found() {
        let copy = edited(
            copy(),
            "pub const FRAME: u64 = 4096;",
            "pub const FRAME: u64 = 4097;",
        );
        let found = problems(REAL, &copy);
        assert!(holds(&found, &["the constant `FRAME`"]), "{found:#?}");
    }

    /// Control: `allocatable`'s trusted body in the copy.
    #[test]
    fn a_changed_trusted_body_is_found() {
        let copy = edited(
            copy(),
            "        frame != 0\n            && self",
            "        frame != 1\n            && self",
        );
        let found = problems(REAL, &copy);
        assert!(holds(&found, &["the method `allocatable`"]), "{found:#?}");
    }

    /// Control: a stub of the boot-info crate.
    #[test]
    fn a_changed_stub_is_found() {
        let copy = edited(
            copy(),
            "        pub reserved: u32,",
            "        pub reserved: u64,",
        );
        let found = problems(REAL, &copy);
        assert!(holds(&found, &["the stub `MemoryRegion`"]), "{found:#?}");
    }

    /// Control: an executable method in the copy that is not compared.
    #[test]
    fn an_extra_method_in_the_copy_is_found() {
        let copy = edited(
            copy(),
            "    /// Returns the frame at `addr` to the allocator.",
            "    fn extra(&self) -> u64 {\n        self.free\n    }\n\n    /// Returns the frame at `addr` to the allocator.",
        );
        let found = problems(REAL, &copy);
        assert!(
            holds(&found, &["`extra`", "not one the drift test compares"]),
            "{found:#?}"
        );
    }

    /// The copy's trusted specification of `u64::div_ceil` (TASKS item 149, D1; the Founder
    /// session's condition) is the one reviewed, word for word, and the real function meets it: on
    /// the edge values the Founder session named, every pair of them, and a sample of 100,000 pairs.
    #[test]
    fn div_ceil_meets_the_copy_s_trusted_specification() {
        let copy = lex(copy()).unwrap();
        let path = ["assume_specification", "[", "u64", "::", "div_ceil", "]"];
        let at = find_one(&copy, &path, "the copy").unwrap();
        let end = next_of(&copy, at, &[";"]).unwrap();
        let reviewed = lex(
            "assume_specification[ u64::div_ceil ](x: u64, y: u64) -> (r: u64) \
             requires y > 0, ensures r as int == (x as int + y as int - 1) / (y as int), ;",
        )
        .unwrap();
        let reviewed: Vec<&str> = reviewed.iter().map(|t| t.text).collect();
        assert_eq!(texts(&copy, at, end), reviewed);
        // The specification's value, in 128 bits so that x + y - 1 does not overflow.
        let spec = |x: u64, y: u64| {
            u64::try_from((u128::from(x) + u128::from(y) - 1) / u128::from(y)).unwrap()
        };
        let edges = [
            0,
            1,
            2,
            63,
            64,
            65,
            4095,
            4096,
            4097,
            u64::MAX / 2,
            u64::MAX - 64,
            u64::MAX - 63,
            u64::MAX - 1,
            u64::MAX,
        ];
        for x in edges {
            for y in edges.into_iter().filter(|&y| y > 0) {
                assert_eq!(x.div_ceil(y), spec(x, y), "{x}.div_ceil({y})");
            }
        }
        let mut s = 0x9E37_79B9_7F4A_7C15u64;
        let mut next = || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s
        };
        for _ in 0..100_000 {
            let x = next();
            let r = next();
            // Divisors of every size, from 1 up.
            let y = (r >> (r % 64)).max(1);
            assert_eq!(x.div_ceil(y), spec(x, y), "{x}.div_ceil({y})");
        }
    }

    /// The rule takes out Verus's clauses, a named return, `proof` blocks, ghost bindings, loop
    /// clauses, `#[verifier::…]` attributes and spec and proof functions, and nothing else.
    #[test]
    fn the_rule_takes_out_ghost_code_alone() {
        let real = "impl<'a> FrameAllocator<'a> {\n    fn f(&mut self, n: u64) -> u64 {\n        let mut i = 0;\n        while i < n {\n            i += 1;\n        }\n        i\n    }\n}\n";
        let copy = "impl<'a> FrameAllocator<'a> {\n    spec fn s(&self) -> bool { self.free > 0 }\n    proof fn p(&self) ensures true {}\n    #[verifier::rlimit(20)]\n    fn f(&mut self, n: u64) -> (r: u64)\n        requires n < 10,\n        ensures r == n,\n    {\n        let mut i = 0;\n        let ghost before = self.free;\n        proof { assert(i == 0); }\n        while i < n\n            invariant i <= n,\n            decreases n - i,\n        {\n            i += 1;\n        }\n        i\n    }\n}\n";
        let r = lex(real).unwrap();
        let c = without_verifier_attributes(&lex(copy).unwrap());
        let rm = functions_of(&r, 8).unwrap();
        let cm = functions_of(&c, 8).unwrap();
        assert_eq!(rm.len(), 1);
        assert_eq!(cm.iter().filter(|m| m.exec).count(), 1, "{cm:?}");
        let f = cm.iter().find(|m| m.exec).unwrap();
        assert_eq!(
            texts(&r, rm[0].start, rm[0].end),
            stripped_fn(&c, f.start, f.end).unwrap()
        );
        // A binding named `ghost` is executable, and stays.
        let plain = lex("fn g() { let ghost = 1; ghost }").unwrap();
        let end = fn_end(&plain, 0).unwrap();
        assert!(stripped_fn(&plain, 0, end).unwrap().contains(&"ghost"));
    }

    /// The writers' search finds each form of a write, and no read.
    #[test]
    fn the_writers_search_finds_writes_and_not_reads() {
        for (code, field) in [
            (
                "fn w(&mut self) { self.kept_count += 1; }",
                Some("kept_count"),
            ),
            ("fn w(&mut self) { self.kept[0] = (1, 1); }", Some("kept")),
            (
                "fn w(&mut self) { self.reserved.fill((0, 0)); }",
                Some("reserved"),
            ),
            (
                "fn w(&mut self) { core::mem::swap(&mut self.reclaimed, &mut x); }",
                Some("reclaimed"),
            ),
            (
                "fn w(&mut self) { (self.kept, self.kept_count) = (k, n); }",
                Some("kept"),
            ),
            (
                "fn w(r: &'a [u64]) -> Self { Self { regions: r, free: 0 } }",
                Some("regions"),
            ),
            (
                "fn r(&self) -> bool { self.regions.iter().any(|x| x.kind == 1) }",
                None,
            ),
            ("fn r(&self) -> u32 { self.reclaimed & 1 }", None),
            ("fn r(&self) -> bool { self.kept_count == 0 }", None),
        ] {
            let tokens = lex(code).unwrap();
            let found = writes(&tokens);
            match field {
                Some(f) => assert!(found.contains(&f), "{code}: {found:?}"),
                None => assert!(found.is_empty(), "{code}: {found:?}"),
            }
        }
    }
}
