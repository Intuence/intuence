//! What the drift tests share: the files read when a test runs, a lexer for the Rust they hold,
//! the items and functions found in its tokens, and the fixed rule that takes Verus's ghost code
//! out of a copy.
//!
//! **The rule** takes out only what Verus's grammar makes ghost:
//! - a function's clauses: from the first clause keyword after its parameters to its body's `{`,
//!   or to the `;` of a function with no body. A named return, `-> (r: T)`, becomes `-> T`;
//! - a loop's clauses: from the first clause keyword after `while`, `for` or `loop` to the loop
//!   body's `{`;
//! - `proof { … }` blocks, and `let ghost x …;` and `let tracked x …;` statements;
//! - `#[verifier::…]` attributes, and `spec fn` and `proof fn` items.
//!
//! Nothing else. Verus's `assert(…)` outside a `proof` block is not taken out, so it fails the
//! test, and Rust's `assert!` is executable and is compared. A copy that writes a `{` inside a
//! clause ends the strip early and fails the test, never passes it. Verus's mode checking refuses
//! executable code inside a `proof` block, a clause or a ghost binding, so what the rule takes out
//! cannot change what the code does.
//!
//! **One form is read alike in both files:** the `,` after a match arm's block (`=> { … },`), which
//! Rust makes optional and the copy's formatter writes. [`without_arm_commas`] leaves it out of the
//! real code and the copy both, and it cannot change what either does.
//!
//! This is the machinery of TASKS item 149's drift test (`framekernel/frame/src/verus_drift.rs`,
//! which keeps its own until it moves here), with what TASKS item 382's copy needs added: functions
//! with no body, constants in an `impl`, a file's items, the attributes before an item, and the arm
//! comma.

use std::fs;
use std::path::Path;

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
pub(crate) const ASSIGN: &[&str] = &[
    "=", "+=", "-=", "*=", "/=", "%=", "^=", "&=", "|=", "<<=", ">>=",
];

/// The text of `path`, from the repository's root, framekernel's parent folder, read when a test
/// runs. These files are only read by a test, and nothing is built from them, so no package names
/// them. A file that is missing or cannot be read fails the test that reads it, naming its path.
pub(crate) fn read(path: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let full = root.join(path);
    fs::read_to_string(&full)
        .unwrap_or_else(|e| panic!("the drift test cannot read {}: {e}", full.display()))
}

/// One token, with its line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Token<'a> {
    pub(crate) text: &'a str,
    pub(crate) line: usize,
}

/// The tokens of `source`, its comments left out. It reads the Rust these files hold and refuses
/// any character it does not.
pub(crate) fn lex(source: &str) -> Result<Vec<Token<'_>>, String> {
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
pub(crate) fn is_word(text: &str) -> bool {
    text.bytes()
        .next()
        .is_some_and(|b| b == b'_' || b.is_ascii_alphabetic())
}

/// The index of the token that closes the bracket at `open`.
pub(crate) fn closing(tokens: &[Token<'_>], open: usize) -> Option<usize> {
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
pub(crate) fn find(tokens: &[Token<'_>], pattern: &[&str]) -> Vec<usize> {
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
pub(crate) fn find_one(
    tokens: &[Token<'_>],
    pattern: &[&str],
    file: &str,
) -> Result<usize, String> {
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
pub(crate) fn without_verifier_attributes<'a>(tokens: &[Token<'a>]) -> Vec<Token<'a>> {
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

/// Where the item whose keyword (`fn`, `const`, `struct`, `enum`, `type`) stands at `at` starts:
/// back over its qualifiers.
pub(crate) fn item_start(tokens: &[Token<'_>], mut at: usize) -> usize {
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

/// Where the outer attributes directly before `start` begin: back over each `#[…]`.
pub(crate) fn attributes_start(tokens: &[Token<'_>], start: usize) -> usize {
    let mut at = start;
    while at > 0 && tokens[at - 1].text == "]" {
        let mut depth = 0usize;
        let mut k = at - 1;
        let open = loop {
            match tokens[k].text {
                "]" => depth += 1,
                "[" => {
                    depth -= 1;
                    if depth == 0 {
                        break Some(k);
                    }
                }
                _ => {}
            }
            if k == 0 {
                break None;
            }
            k -= 1;
        };
        match open {
            Some(open) if open > 0 && tokens[open - 1].text == "#" => at = open - 1,
            _ => break,
        }
    }
    at
}

/// The index of the first token at or after `from` whose text is one of `want`.
pub(crate) fn next_of(tokens: &[Token<'_>], from: usize, want: &[&str]) -> Option<usize> {
    tokens
        .get(from..)?
        .iter()
        .position(|t| want.contains(&t.text))
        .map(|p| p + from)
}

/// The first `;` at or after `from` outside every bracket.
pub(crate) fn semicolon_end(tokens: &[Token<'_>], from: usize) -> Option<usize> {
    let mut depth = 0i64;
    for (at, token) in tokens.iter().enumerate().skip(from) {
        match token.text {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" => depth -= 1,
            ";" if depth == 0 => return Some(at),
            _ => {}
        }
    }
    None
}

/// The last token of the function whose `fn` stands at `at`: its body's `}`, or the `;` of one
/// with no body.
pub(crate) fn fn_end(tokens: &[Token<'_>], at: usize) -> Option<usize> {
    let open = next_of(tokens, at, &["("])?;
    let close = closing(tokens, open)?;
    let next = next_of(tokens, close, &["{", ";"])?;
    if tokens[next].text == ";" {
        Some(next)
    } else {
        closing(tokens, next)
    }
}

/// The last token of the item whose keyword stands at `at`: a `const`'s, a `type`'s or a `use`'s
/// `;`, a `struct`'s or an `enum`'s `}` (or the `;` after a tuple struct's fields).
pub(crate) fn item_end(tokens: &[Token<'_>], at: usize) -> Option<usize> {
    match tokens.get(at)?.text {
        "const" | "static" | "type" | "use" => semicolon_end(tokens, at),
        _ => {
            let next = next_of(tokens, at, &["{", "(", ";"])?;
            match tokens[next].text {
                ";" => Some(next),
                "(" => semicolon_end(tokens, at),
                _ => closing(tokens, next),
            }
        }
    }
}

/// The texts of `tokens[from..=to]`.
pub(crate) fn texts<'a>(tokens: &[Token<'a>], from: usize, to: usize) -> Vec<&'a str> {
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
/// module's documentation. A function with no body keeps its signature and its `;`.
pub(crate) fn stripped_fn<'a>(
    tokens: &[Token<'a>],
    start: usize,
    end: usize,
) -> Result<Vec<&'a str>, String> {
    let item = tokens.get(start..=end).unwrap_or_default();
    let line = item.first().map_or(0, |t| t.line);
    let open = next_of(item, 0, &["("])
        .ok_or_else(|| format!("line {line}: a function with no parameters' list"))?;
    let close = closing(item, open).ok_or_else(|| format!("line {line}: parameters not closed"))?;
    let body = next_of(item, close, &["{", ";"])
        .ok_or_else(|| format!("line {line}: a function with no body and no `;`"))?;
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

/// `texts` without the `,` after a match arm's block: `=> { … },` and `=> { … }` are one arm in
/// Rust, and the copy's formatter writes the comma that `rustfmt` leaves out.
pub(crate) fn without_arm_commas<'a>(texts: &[&'a str]) -> Vec<&'a str> {
    let mut out = Vec::with_capacity(texts.len());
    // For each `{` still open, whether it opens a match arm's block.
    let mut opened = Vec::new();
    let mut after_arm = false;
    for (k, &text) in texts.iter().enumerate() {
        if std::mem::take(&mut after_arm) && text == "," {
            continue;
        }
        match text {
            "{" => opened.push(k.checked_sub(1).and_then(|p| texts.get(p)) == Some(&"=>")),
            "}" => after_arm = opened.pop() == Some(true),
            _ => {}
        }
        out.push(text);
    }
    out
}

/// What an item of an `impl` or a `trait` is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A function that is neither `spec` nor `proof`.
    Exec,
    /// A `spec` or `proof` function.
    Ghost,
    /// A constant.
    Const,
}

/// One item of an `impl` or a `trait`.
#[derive(Debug, Clone)]
pub(crate) struct Member {
    pub(crate) name: String,
    pub(crate) kind: Kind,
    /// Its first token (its first qualifier), and its last.
    pub(crate) start: usize,
    pub(crate) end: usize,
}

/// Each item of the block whose `{` stands at `open`: functions and constants. Attributes are
/// passed over; any other item is refused.
pub(crate) fn members_of(tokens: &[Token<'_>], open: usize) -> Result<Vec<Member>, String> {
    let close = closing(tokens, open).ok_or("a block not closed")?;
    let text = |k: usize| tokens.get(k).map(|t| t.text);
    let mut found = Vec::new();
    let mut at = open + 1;
    while at < close {
        if tokens[at].text == "#" {
            let bracket = if text(at + 1) == Some("!") {
                at + 2
            } else {
                at + 1
            };
            at = closing(tokens, bracket)
                .ok_or_else(|| format!("line {}: an attribute not closed", tokens[at].line))?
                + 1;
            continue;
        }
        let mut k = at;
        let mut constant = false;
        loop {
            match text(k) {
                Some("pub") if text(k + 1) == Some("(") => {
                    k = closing(tokens, k + 1).ok_or("a `pub(…)` not closed")? + 1;
                }
                Some("const") => {
                    constant = true;
                    k += 1;
                }
                Some("pub" | "open" | "closed" | "spec" | "proof" | "unsafe" | "async") => k += 1,
                _ => break,
            }
        }
        let line = tokens[at].line;
        let member = match text(k) {
            Some("fn") => {
                let name = text(k + 1).ok_or("a function with no name")?.to_string();
                let ghost = tokens[at..k]
                    .iter()
                    .any(|t| matches!(t.text, "spec" | "proof"));
                let end = fn_end(tokens, k).ok_or_else(|| format!("`{name}` is not closed"))?;
                Member {
                    name,
                    kind: if ghost { Kind::Ghost } else { Kind::Exec },
                    start: at,
                    end,
                }
            }
            Some(name) if constant && is_word(name) => Member {
                name: name.to_string(),
                kind: Kind::Const,
                start: at,
                end: semicolon_end(tokens, k)
                    .ok_or_else(|| format!("line {line}: `{name}` is not ended"))?,
            },
            _ => return Err(format!("line {line}: an item the drift test does not read")),
        };
        at = member.end + 1;
        found.push(member);
    }
    Ok(found)
}

/// One item at the top of a file.
#[derive(Debug, Clone)]
pub(crate) struct TopItem {
    /// Its keyword: `use`, `const`, `static`, `type`, `fn`, `struct`, `enum`, `union`, `trait`,
    /// `impl`, `mod` or `macro_rules`.
    pub(crate) kind: &'static str,
    /// Its name; for a `use`, the whole item, and for an `impl`, its header, each as its tokens
    /// joined by spaces.
    pub(crate) name: String,
    /// The `cfg` attribute before it, as its tokens joined by spaces, if it has one.
    pub(crate) cfg: Option<String>,
    /// Its keyword's token, and its last.
    pub(crate) at: usize,
    pub(crate) end: usize,
}

/// The items at the top of a file, in order. Inner attributes are passed over; anything that is
/// not an item is refused.
pub(crate) fn top_items(tokens: &[Token<'_>]) -> Result<Vec<TopItem>, String> {
    const KINDS: &[&str] = &[
        "use",
        "const",
        "static",
        "type",
        "fn",
        "struct",
        "enum",
        "union",
        "trait",
        "impl",
        "mod",
        "macro_rules",
    ];
    let text = |k: usize| tokens.get(k).map(|t| t.text);
    let mut items = Vec::new();
    let mut at = 0;
    while at < tokens.len() {
        let mut cfg = None;
        while text(at) == Some("#") {
            let inner = text(at + 1) == Some("!");
            let bracket = if inner { at + 2 } else { at + 1 };
            let close = closing(tokens, bracket)
                .ok_or_else(|| format!("line {}: an attribute not closed", tokens[at].line))?;
            if !inner && text(bracket + 1) == Some("cfg") {
                cfg = Some(texts(tokens, bracket + 1, close - 1).join(" "));
            }
            at = close + 1;
        }
        if at >= tokens.len() {
            break;
        }
        let line = tokens[at].line;
        loop {
            match text(at) {
                Some("pub") if text(at + 1) == Some("(") => {
                    at = closing(tokens, at + 1).ok_or("a `pub(…)` not closed")? + 1;
                }
                Some("const") if matches!(text(at + 1), Some("fn" | "unsafe")) => at += 1,
                Some("pub" | "unsafe" | "async" | "extern") => at += 1,
                _ => break,
            }
        }
        let kind = text(at)
            .and_then(|k| KINDS.iter().copied().find(|&kind| kind == k))
            .ok_or_else(|| format!("line {line}: a top-level item the drift test does not read"))?;
        let end = match kind {
            "fn" => fn_end(tokens, at),
            "impl" | "trait" => next_of(tokens, at, &["{"]).and_then(|o| closing(tokens, o)),
            "mod" => next_of(tokens, at, &["{", ";"]).and_then(|o| {
                if tokens[o].text == ";" {
                    Some(o)
                } else {
                    closing(tokens, o)
                }
            }),
            "macro_rules" => next_of(tokens, at, &["{", "(", "["]).and_then(|o| closing(tokens, o)),
            _ => item_end(tokens, at),
        }
        .ok_or_else(|| format!("line {line}: a `{kind}` not closed"))?;
        let name = match kind {
            "use" => texts(tokens, at, end).join(" "),
            "impl" => {
                let open = next_of(tokens, at, &["{"]).unwrap_or(end);
                texts(tokens, at, open.saturating_sub(1)).join(" ")
            }
            "macro_rules" => text(at + 2).unwrap_or_default().to_string(),
            _ => text(at + 1).unwrap_or_default().to_string(),
        };
        items.push(TopItem {
            kind,
            name,
            cfg,
            at,
            end,
        });
        at = end + 1;
    }
    Ok(items)
}

/// How `real` and `copy`, two items' tokens, differ: nothing, if they do not.
pub(crate) fn difference(what: &str, real: &[&str], copy: &[&str]) -> Option<String> {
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

/// The tokens of the item that `pattern` (its keyword first) names, once, in `tokens`, with its
/// qualifiers and the attributes directly before it.
pub(crate) fn item<'a>(
    tokens: &[Token<'a>],
    pattern: &[&str],
    file: &str,
) -> Result<Vec<&'a str>, String> {
    let at = find_one(tokens, pattern, file)?;
    let end = item_end(tokens, at)
        .ok_or_else(|| format!("{file}: `{}` is not closed", pattern.join(" ")))?;
    Ok(texts(
        tokens,
        attributes_start(tokens, item_start(tokens, at)),
        end,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rule takes out Verus's clauses, a named return, `proof` blocks, ghost bindings, loop
    /// clauses, `#[verifier::…]` attributes and spec and proof functions, and nothing else.
    #[test]
    fn the_rule_takes_out_ghost_code_alone() {
        let real = "impl<T> Table<T> {\n    fn f(&mut self, n: u64) -> u64 {\n        let mut i = 0;\n        while i < n {\n            i += 1;\n        }\n        i\n    }\n}\n";
        let copy = "impl<T> Table<T> {\n    spec fn s(&self) -> bool { self.free > 0 }\n    proof fn p(&self) ensures true {}\n    #[verifier::rlimit(20)]\n    fn f(&mut self, n: u64) -> (r: u64)\n        requires n < 10,\n        ensures r == n,\n    {\n        let mut i = 0;\n        let ghost before = self.free;\n        proof { assert(i == 0); }\n        while i < n\n            invariant i <= n,\n            decreases n - i,\n        {\n            i += 1;\n        }\n        i\n    }\n}\n";
        let r = lex(real).unwrap();
        let c = without_verifier_attributes(&lex(copy).unwrap());
        let open = |t: &[Token<'_>]| next_of(t, 0, &["{"]).unwrap();
        let rm = members_of(&r, open(&r)).unwrap();
        let cm = members_of(&c, open(&c)).unwrap();
        assert_eq!(rm.len(), 1);
        let exec: Vec<_> = cm.iter().filter(|m| m.kind == Kind::Exec).collect();
        assert_eq!(exec.len(), 1, "{cm:?}");
        assert_eq!(
            texts(&r, rm[0].start, rm[0].end),
            stripped_fn(&c, exec[0].start, exec[0].end).unwrap()
        );
        // A binding named `ghost` is executable, and stays.
        let plain = lex("fn g() { let ghost = 1; ghost }").unwrap();
        let end = fn_end(&plain, 0).unwrap();
        assert!(stripped_fn(&plain, 0, end).unwrap().contains(&"ghost"));
    }

    /// A function with no body keeps its signature and its `;`, its named return made plain and
    /// its clauses taken out.
    #[test]
    fn a_function_with_no_body_keeps_its_signature() {
        let copy = lex("fn object_type(&self) -> (r: u32)\n    ensures r == self.spec_type(),\n;")
            .unwrap();
        let end = fn_end(&copy, 0).unwrap();
        assert_eq!(
            stripped_fn(&copy, 0, end).unwrap(),
            ["fn", "object_type", "(", "&", "self", ")", "->", "u32", ";"]
        );
    }

    /// The comma after a match arm's block is left out, and no other comma is: not one in a
    /// generic list, a `where` list, a call's arguments, a tuple, a struct literal, or after an arm
    /// whose body is not a block, and not one after a `}` that no `=> {` opened (the coordinating
    /// session's condition on the rule).
    #[test]
    fn only_the_comma_after_an_arm_s_block_is_left_out() {
        fn all<'a>(t: &[Token<'a>]) -> Vec<&'a str> {
            texts(t, 0, t.len() - 1)
        }
        let with = lex("fn f<T, U>(t: T) -> U where T: A, U: B, { match t { A => { g(a, b) }, B => (c, d), C => S { a: S { b }, c }, D => x, E => { y }, } }").unwrap();
        // The same, without the commas after the arms `A` and `E`, whose bodies are blocks.
        let without = lex("fn f<T, U>(t: T) -> U where T: A, U: B, { match t { A => { g(a, b) } B => (c, d), C => S { a: S { b }, c }, D => x, E => { y } } }").unwrap();
        let kept = without_arm_commas(&all(&with));
        assert_eq!(kept, all(&without));
        assert_eq!(all(&with).len() - kept.len(), 2, "{kept:?}");
        // With no arm's block, nothing is left out.
        assert_eq!(without_arm_commas(&all(&without)), all(&without));
    }

    /// The items of a file, with their `cfg`, a constant whose value holds braces, and a header.
    #[test]
    fn a_file_s_items_are_read_whole() {
        let file = lex("use a::{B, C};\npub const X: S = S { a: 1 };\n#[derive(Debug)]\nstruct D(u8);\nimpl<T: Q> E<T> { fn f(&self) {} }\n#[cfg(test)]\nmod tests { fn t() {} }\n#[cfg(kani)]\nmod proofs;\n").unwrap();
        let items = top_items(&file).unwrap();
        let named: Vec<(&str, &str, Option<&str>)> = items
            .iter()
            .map(|i| (i.kind, i.name.as_str(), i.cfg.as_deref()))
            .collect();
        assert_eq!(
            named,
            [
                ("use", "use a :: { B , C } ;", None),
                ("const", "X", None),
                ("struct", "D", None),
                ("impl", "impl < T : Q > E < T >", None),
                ("mod", "tests", Some("cfg ( test )")),
                ("mod", "proofs", Some("cfg ( kani )")),
            ]
        );
        // An item's attributes come with it.
        assert_eq!(
            item(&file, &["struct", "D"], "f").unwrap(),
            [
                "#", "[", "derive", "(", "Debug", ")", "]", "struct", "D", "(", "u8", ")", ";"
            ]
        );
    }

    /// A file that cannot be read fails, naming its path.
    #[test]
    #[should_panic(expected = "the drift test cannot read")]
    fn a_missing_file_fails_naming_its_path() {
        read("tests/verus/handles/no-such-file.rs");
    }
}
