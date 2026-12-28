//! The drift test of Verus's copy of the per-process handle table (CLAUDE.md §73; owner items 366,
//! 561 and 571; TASKS item 382, to the specification the coordinating session accepted on
//! 2026-12-17).
//!
//! Verus proves `tests/verus/handles/handles.rs`, a copy of `framekernel/src/handles.rs`, in CI only
//! (`.github/ci/verus.sh`). This test, which `cargo xtask check` runs on every change, ties the copy
//! to the real code, so that what Verus proves is what the kernel runs:
//!
//! - **The compared items** must be the same token for token, once comments are taken out of both
//!   files and Verus's ghost code out of the copy by the fixed rule ([`super::source`]). Two commas
//!   that Rust makes optional are left out of both sides, and no other: the one after a match
//!   arm's block, and the one that may end a function's parameter list
//!   ([`without_parameter_comma`]). They are
//!   the constants of [`CONSTS`], the structs of [`STRUCTS`], `Need`'s `impl`, the `Typed` trait,
//!   `split` and `join`, and the methods of [`COMPARED`], each in an `impl` with the same header.
//! - **Every item** at the top of `handles.rs`, outside its `#[cfg(test)]` and `#[cfg(kani)]`
//!   modules, is one [`REAL_ITEMS`] names, and every method of the table is compared or listed in
//!   [`OUT_OF_SCOPE`], so a new item or method cannot escape the test. The copy holds no executable
//!   function that is not compared ([`COPY_EXEC`]), and its `use` items are the real file's.
//! - **The stubs** of `intuence-abi` (`Handle`, `Error`) are the real items, attributes and all.
//! - **The stub of `nospec::index`** is compared by its types and its promise: its qualifiers, its
//!   parameters' and its return's types are the real function's, and its clauses, its parameters
//!   renamed to the real function's in their order, are [`INDEX_PROMISE`], the promise the closed
//!   list reviewed. Its body is not compared: it is the trusted stand-in.
//! - **3.12, every path that empties or rewrites a slot** ([`SLOT_WRITERS`]): the sites in
//!   `handles.rs` that could empty or rewrite a slot, and the calls to the functions holding them,
//!   followed to any depth, are exactly the ones the specification's table names, each at the
//!   function it names ([`slot_sites`]).

use std::collections::{BTreeMap, BTreeSet};

use super::source::{
    ASSIGN, Kind, Member, Token, TopItem, closing, difference, find, find_one, fn_end, is_word,
    item, item_start, lex, members_of, next_of, read, semicolon_end, stripped_fn, texts, top_items,
    without_arm_commas, without_verifier_attributes,
};

#[cfg(test)]
mod tests;

/// The real code.
const REAL_PATH: &str = "framekernel/src/handles.rs";
/// Verus's copy.
const COPY_PATH: &str = "tests/verus/handles/handles.rs";
/// `intuence-abi`, whose `Handle` and `Error` the copy stubs.
const ABI_PATH: &str = "runtime/abi/src/lib.rs";
/// `intuence-frame`'s `nospec`, whose `index` the copy stubs.
const NOSPEC_PATH: &str = "framekernel/frame/src/nospec.rs";

/// The constants the compared items name.
const CONSTS: &[&str] = &[
    "SLOT_BITS",
    "GENERATION_BITS",
    "LAST_GENERATION",
    "MAX_HANDLES",
];

/// The structs, compared with the attributes before them.
const STRUCTS: &[&str] = &["Need", "Slot", "HandleTable"];

/// The methods of `HandleTable` that the copy holds and Verus checks, compared token for token.
const COMPARED: &[&str] = &[
    "new",
    "len",
    "is_empty",
    "free_slots",
    "reserve",
    "ensure_free_room",
    "insert",
    "empty",
    "kept",
    "put_back",
    "remove_aside",
    "get",
    "remove",
    "named",
    "take_rights",
    "check_all",
    "take_all",
    "keep",
    "set_aside",
    "duplicate",
];

/// The items of `HandleTable`'s `impl`s that the copy leaves out, each with why (the
/// specification's section 5).
const OUT_OF_SCOPE: &[(&str, &str)] = &[
    (
        "into_objects",
        "F11's teardown: it consumes the table, so no handle of it can be looked up after; 3.12 names it",
    ),
    (
        "ELEMENTS",
        "the sizes of `Slot<T>` and `u32` that ADR-0005 G5's bound uses, not an operation",
    ),
];

/// The items at the top of `handles.rs`, outside its `#[cfg(test)]` and `#[cfg(kani)]` modules: each
/// keyword, with the item's name (for a `use`, the item; for an `impl`, its header).
const REAL_ITEMS: &[(&str, &str)] = &[
    ("use", "use alloc :: vec :: Vec ;"),
    ("use", "use intuence_abi :: { Error , Handle } ;"),
    ("use", "use intuence_frame :: nospec ;"),
    ("const", "SLOT_BITS"),
    ("const", "GENERATION_BITS"),
    ("const", "LAST_GENERATION"),
    ("const", "MAX_HANDLES"),
    ("struct", "Need"),
    ("impl", "impl Need"),
    ("trait", "Typed"),
    ("struct", "Slot"),
    ("struct", "HandleTable"),
    // Out of the copy: it formats the count and the quota alone, and reaches no entry.
    (
        "impl",
        "impl < T > core :: fmt :: Debug for HandleTable < T >",
    ),
    ("fn", "split"),
    ("fn", "join"),
    ("impl", "impl < T > HandleTable < T >"),
    ("impl", "impl < T : Typed > HandleTable < T >"),
    ("impl", "impl < T : Typed + Clone > HandleTable < T >"),
];

/// The `use` item only the real file holds: the copy has `Vec` from vstd's prelude.
const REAL_ONLY_USE: &str = "use alloc :: vec :: Vec ;";
/// The `use` item only the copy holds.
const COPY_ONLY_USE: &str = "use vstd :: prelude :: * ;";

/// The executable functions the copy may hold: the compared methods, `split` and `join`, `Need`'s
/// `rights`, the `Typed` trait's `object_type`, and the stub `index`.
const COPY_EXEC: &[&str] = &["split", "join", "rights", "object_type", "index"];

/// The promise of the copy's stub of `nospec::index`, as the closed list reviewed it (TASKS item
/// 382's specification, 2 (b); `tests/verus/handles/settings.py`), written with the real function's
/// parameters, `index` and `len`, in their order.
const INDEX_PROMISE: &str = "ensures index < len ==> r == Some(index), index >= len ==> r is None,";

/// 3.12's table: each function of `handles.rs` that may empty or rewrite a slot, with each site it
/// holds and each call it makes to a function that holds one (TASKS item 382's specification,
/// 3.12). `insert`, `remove`, `take_all` and `into_objects` are the specification's four. Following
/// calls adds `duplicate`, which calls `insert` and empties no slot: `insert` only fills one (3.5).
///
/// TASKS item 246 adds handles set aside. `empty` is what `remove` did to its slot, now for
/// `remove_aside` too: it alone moves a slot on. `keep` takes the object out for `set_aside` and
/// `put_back` puts one in, each at the slot's generation, and `take_rights` leaves the object.
const SLOT_WRITERS: &[(&str, &str)] = &[
    ("HandleTable::duplicate", "calls `HandleTable::insert`"),
    ("HandleTable::empty", "`object.take`"),
    ("HandleTable::empty", "`slots.get_mut`"),
    ("HandleTable::empty", "a write to `generation`"),
    ("HandleTable::empty", "a write to `kept`"),
    ("HandleTable::insert", "`slots.get_mut`"),
    ("HandleTable::insert", "`slots.push`"),
    ("HandleTable::insert", "a `Slot` literal"),
    ("HandleTable::insert", "a write to `object`"),
    ("HandleTable::insert", "a write to `rights`"),
    ("HandleTable::into_objects", "`slots.into_iter`"),
    ("HandleTable::keep", "`object.take`"),
    ("HandleTable::keep", "`slots.get_mut`"),
    ("HandleTable::keep", "a write to `kept`"),
    ("HandleTable::put_back", "`slots.get_mut`"),
    ("HandleTable::put_back", "a write to `kept`"),
    ("HandleTable::put_back", "a write to `object`"),
    ("HandleTable::remove", "calls `HandleTable::empty`"),
    ("HandleTable::remove_aside", "calls `HandleTable::empty`"),
    ("HandleTable::set_aside", "calls `HandleTable::keep`"),
    ("HandleTable::take_all", "calls `HandleTable::remove`"),
    ("HandleTable::take_rights", "`slots.get_mut`"),
    ("HandleTable::take_rights", "a write to `rights`"),
];

/// Methods of `slots` that only read it, or only take memory for it.
const SLOTS_READS: &[&str] = &[
    "len",
    "is_empty",
    "get",
    "iter",
    "first",
    "last",
    "capacity",
    "try_reserve",
    "try_reserve_exact",
];

/// A slot's fields: what [`slot_sites`] follows.
const SLOT_FIELDS: &[&str] = &["generation", "object", "rights", "kept"];

/// Methods of a slot's field that only read it.
const FIELD_READS: &[&str] = &[
    "is_some",
    "is_none",
    "is_some_and",
    "is_none_or",
    "as_ref",
    "map",
    "iter",
];

/// What differs between the real code and the copy, with `abi` and `nospec` the files the copy's
/// stubs stand for: nothing, if they agree.
pub(crate) fn drift(real: &str, copy: &str, abi: &str, nospec: &str) -> Vec<String> {
    drift_or_unreadable(real, copy, abi, nospec).unwrap_or_else(|e| vec![e])
}

/// The files as they are in the tree.
pub(crate) fn files() -> [String; 4] {
    [
        read(REAL_PATH),
        read(COPY_PATH),
        read(ABI_PATH),
        read(NOSPEC_PATH),
    ]
}

fn drift_or_unreadable(
    real: &str,
    copy: &str,
    abi: &str,
    nospec: &str,
) -> Result<Vec<String>, String> {
    let real_tokens = lex(real).map_err(|e| format!("handles.rs: {e}"))?;
    let copy_tokens =
        without_verifier_attributes(&lex(copy).map_err(|e| format!("the copy: {e}"))?);
    let abi_tokens = lex(abi).map_err(|e| format!("{ABI_PATH}: {e}"))?;
    let nospec_tokens = lex(nospec).map_err(|e| format!("{NOSPEC_PATH}: {e}"))?;
    let real_items: Vec<TopItem> = top_items(&real_tokens)
        .map_err(|e| format!("handles.rs: {e}"))?
        .into_iter()
        .filter(|i| !matches!(i.cfg.as_deref(), Some("cfg ( test )" | "cfg ( kani )")))
        .collect();
    let mut problems = Vec::new();

    // Every item at the top of the real file is one the test names.
    let mut found: Vec<(&str, &str)> = real_items
        .iter()
        .map(|i| (i.kind, i.name.as_str()))
        .collect();
    let mut named = REAL_ITEMS.to_vec();
    found.sort_unstable();
    named.sort_unstable();
    for item in &found {
        if !named.contains(item) {
            problems.push(format!(
                "handles.rs: the {} `{}` is neither compared nor listed (REAL_ITEMS in framekernel/src/verus_drift/handles.rs)",
                item.0, item.1
            ));
        }
    }
    for item in &named {
        if !found.contains(item) {
            problems.push(format!(
                "handles.rs: no {} `{}`, which REAL_ITEMS names",
                item.0, item.1
            ));
        }
    }
    if problems.is_empty() && found != named {
        problems.push(format!(
            "handles.rs: an item REAL_ITEMS names stands more than once: {found:?}"
        ));
    }

    // The `use` items.
    let mut real_uses: Vec<&str> = real_items
        .iter()
        .filter(|i| i.kind == "use" && i.name != REAL_ONLY_USE)
        .map(|i| i.name.as_str())
        .collect();
    let copy_uses: Vec<String> = find(&copy_tokens, &["use"])
        .into_iter()
        .filter_map(|at| {
            let end = semicolon_end(&copy_tokens, at)?;
            Some(texts(&copy_tokens, at, end).join(" "))
        })
        .filter(|u| u != COPY_ONLY_USE)
        .collect();
    let mut copy_uses: Vec<&str> = copy_uses.iter().map(String::as_str).collect();
    real_uses.sort_unstable();
    copy_uses.sort_unstable();
    if real_uses != copy_uses {
        problems.push(format!(
            "the `use` items: {real_uses:?} in the real code, {copy_uses:?} in the copy"
        ));
    }

    // The constants and the structs, as they stand.
    for &name in CONSTS {
        let pattern = ["const", name, ":"];
        problems.extend(difference(
            &format!("the constant `{name}`"),
            &item(&real_tokens, &pattern, "handles.rs")?,
            &item(&copy_tokens, &pattern, "the copy")?,
        ));
    }
    for &name in STRUCTS {
        let pattern = ["struct", name];
        problems.extend(difference(
            &format!("the struct `{name}`"),
            &item(&real_tokens, &pattern, "handles.rs")?,
            &item(&copy_tokens, &pattern, "the copy")?,
        ));
    }

    // The stubs of `intuence-abi`.
    for (pattern, what) in [
        (&["type", "Handle", "="][..], "the stub `Handle`"),
        (&["enum", "Error"][..], "the stub `Error`"),
    ] {
        problems.extend(difference(
            what,
            &item(&abi_tokens, pattern, ABI_PATH)?,
            &item(&copy_tokens, pattern, "the copy")?,
        ));
    }

    // `Need`'s `impl` and the `Typed` trait, their ghost items left out.
    for (pattern, what) in [
        (&["impl", "Need", "{"][..], "`impl Need`"),
        (&["trait", "Typed", "{"][..], "the trait `Typed`"),
    ] {
        let real_at = find_one(&real_tokens, pattern, "handles.rs")?;
        let copy_at = find_one(&copy_tokens, pattern, "the copy")?;
        problems.extend(difference(
            what,
            &block(&real_tokens, real_at, pattern.len() - 1, false)?,
            &block(&copy_tokens, copy_at, pattern.len() - 1, true)?,
        ));
    }

    // `split` and `join`, free functions.
    for name in ["split", "join"] {
        let r_at = find_one(&real_tokens, &["fn", name, "("], "handles.rs")?;
        let c_at = find_one(&copy_tokens, &["fn", name, "("], "the copy")?;
        let r_end = fn_end(&real_tokens, r_at).ok_or("handles.rs: a function not closed")?;
        let c_end = fn_end(&copy_tokens, c_at).ok_or("the copy: a function not closed")?;
        problems.extend(difference(
            &format!("the function `{name}`"),
            &as_compared(&texts(&real_tokens, item_start(&real_tokens, r_at), r_end)),
            &as_compared(&stripped_fn(
                &copy_tokens,
                item_start(&copy_tokens, c_at),
                c_end,
            )?),
        ));
    }

    // The methods, each in an `impl` with the same header.
    let real_methods = table_members(&real_tokens, &real_items)?;
    let mut copy_methods = Vec::new();
    for header in real_methods
        .iter()
        .map(|(h, _)| h.as_str())
        .collect::<BTreeSet<_>>()
    {
        let mut pattern: Vec<&str> = header.split(' ').collect();
        pattern.push("{");
        match find(&copy_tokens, &pattern).as_slice() {
            [at] => {
                let open = at + pattern.len() - 1;
                for member in members_of(&copy_tokens, open)? {
                    copy_methods.push((header.to_string(), member));
                }
            }
            found => problems.push(format!(
                "the copy: `{header}` stands {} times, not once",
                found.len()
            )),
        }
    }
    for (_, method) in &real_methods {
        let name = method.name.as_str();
        if !COMPARED.contains(&name) && !OUT_OF_SCOPE.iter().any(|(n, _)| *n == name) {
            problems.push(format!(
                "handles.rs: the item `{name}` of HandleTable is neither compared nor listed as out of the copy (COMPARED and OUT_OF_SCOPE in framekernel/src/verus_drift/handles.rs)"
            ));
        }
    }
    for &name in COMPARED {
        let real = real_methods.iter().find(|(_, m)| m.name == name);
        let copy = copy_methods
            .iter()
            .find(|(_, m)| m.name == name && m.kind == Kind::Exec);
        match (real, copy) {
            (Some((rh, r)), Some((ch, c))) => {
                if rh != ch {
                    problems.push(format!(
                        "the method `{name}`: in `{rh}` in the real code, in `{ch}` in the copy"
                    ));
                }
                problems.extend(difference(
                    &format!("the method `{name}`"),
                    &as_compared(&texts(&real_tokens, r.start, r.end)),
                    &as_compared(&stripped_fn(&copy_tokens, c.start, c.end)?),
                ));
            }
            (None, _) => problems.push(format!("handles.rs: no method `{name}`")),
            (_, None) => problems.push(format!("the copy: no executable method `{name}`")),
        }
    }

    // The copy's executable functions are the compared ones.
    for at in find(&copy_tokens, &["fn"]) {
        let qualifiers = &copy_tokens[item_start(&copy_tokens, at)..at];
        if qualifiers
            .iter()
            .any(|t| matches!(t.text, "spec" | "proof"))
        {
            continue;
        }
        let name = copy_tokens.get(at + 1).map_or("", |t| t.text);
        if !COMPARED.contains(&name) && !COPY_EXEC.contains(&name) {
            problems.push(format!(
                "the copy: the executable function `{name}` (line {}) is not one the drift test compares",
                copy_tokens[at].line
            ));
        }
    }

    // The stub of `nospec::index`: its types, and its promise.
    problems.extend(index_problems(&nospec_tokens, &copy_tokens)?);

    // 3.12.
    problems.extend(slot_writer_problems(&real_tokens, &real_items)?);
    Ok(problems)
}

/// The block whose keyword stands at `at` and whose `{` is `open_after` tokens later: its header,
/// and each item, a function with its ghost code taken out if `copy` (and a ghost one left out), a
/// constant as it stands. Attributes inside it are left out of both sides. Each function is read
/// by [`without_parameter_comma`], as [`as_compared`] reads one.
fn block<'a>(
    tokens: &[Token<'a>],
    at: usize,
    open_after: usize,
    copy: bool,
) -> Result<Vec<&'a str>, String> {
    let open = at + open_after;
    let close = closing(tokens, open).ok_or("a block not closed")?;
    let mut out = texts(tokens, item_start(tokens, at), open);
    for member in members_of(tokens, open)? {
        let member_texts = match (member.kind, copy) {
            (Kind::Ghost, _) => continue,
            (Kind::Exec, true) => stripped_fn(tokens, member.start, member.end)?,
            _ => texts(tokens, member.start, member.end),
        };
        out.extend(without_parameter_comma(&member_texts));
    }
    out.push(tokens[close].text);
    Ok(without_arm_commas(&out))
}

/// A compared function's texts, from its first qualifier, as the comparison reads them on either
/// side: without the `,` that may end its parameter list ([`without_parameter_comma`]), then
/// without the `,` after a match arm's block ([`without_arm_commas`]).
fn as_compared<'a>(texts: &[&'a str]) -> Vec<&'a str> {
    without_arm_commas(&without_parameter_comma(texts))
}

/// `texts`, a function's tokens from its first qualifier, without the `,` that may end its
/// parameter list: `(a: u32,)` and `(a: u32)` are one list in Rust, and `rustfmt` writes the
/// comma when it breaks a signature over lines. No other comma is left out: not one in the
/// generics, a parameter's own type, the return type, the body, a call, a tuple or an arm.
/// Anything that is not a function, or that the rule cannot read, is left as it stands.
fn without_parameter_comma<'a>(texts: &[&'a str]) -> Vec<&'a str> {
    let mut out = texts.to_vec();
    if let Some(comma) = parameter_comma(texts) {
        out.remove(comma);
    }
    out
}

/// Where the `,` that ends a function's parameter list stands, if one does: the last token inside
/// the parentheses that open right after the function's name and, if it has them, its whole
/// generics ([`generics_end`]), found by bracket matching. The function's `fn` is the first at
/// bracket depth 0, so not one inside an attribute.
fn parameter_comma(texts: &[&str]) -> Option<usize> {
    let mut depth = 0usize;
    let mut fn_at = None;
    for (k, &text) in texts.iter().enumerate() {
        match text {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" => depth = depth.checked_sub(1)?,
            "fn" if depth == 0 => {
                fn_at = Some(k);
                break;
            }
            _ => {}
        }
    }
    let name = fn_at? + 1;
    if !texts.get(name).copied().is_some_and(is_word) {
        return None;
    }
    let mut open = name + 1;
    if texts.get(open) == Some(&"<") {
        open = generics_end(texts, open)? + 1;
    }
    if texts.get(open) != Some(&"(") {
        return None;
    }
    let last = parenthesis_end(texts, open)?.checked_sub(1)?;
    (last > open && texts[last] == ",").then_some(last)
}

/// The index of the token that closes the generics whose `<` stands at `open`: `<` and `<<` open
/// one and two, `>` and `>>` close one and two, each counted only outside the brackets inside the
/// generics. A `->` is one token, so its `>` closes nothing, and a tuple or an `Fn(…)` inside the
/// generics is inside their brackets.
fn generics_end(texts: &[&str], open: usize) -> Option<usize> {
    let mut angles = 0usize;
    let mut brackets = 0usize;
    for (k, &text) in texts.iter().enumerate().skip(open) {
        match text {
            "(" | "[" | "{" => brackets += 1,
            ")" | "]" | "}" => brackets = brackets.checked_sub(1)?,
            _ if brackets > 0 => {}
            "<" => angles += 1,
            "<<" => angles += 2,
            ">" => angles = angles.checked_sub(1)?,
            ">>" => angles = angles.checked_sub(2)?,
            _ => {}
        }
        if angles == 0 {
            return Some(k);
        }
    }
    None
}

/// The index of the `)` that closes the `(` at `open`.
fn parenthesis_end(texts: &[&str], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (k, &text) in texts.iter().enumerate().skip(open) {
        match text {
            "(" => depth += 1,
            ")" => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(k);
                }
            }
            _ => {}
        }
    }
    None
}

/// Each item of the real file's `impl`s of `HandleTable` (not a trait's), with its `impl`'s header.
fn table_members(tokens: &[Token<'_>], items: &[TopItem]) -> Result<Vec<(String, Member)>, String> {
    let mut found = Vec::new();
    for item in items.iter().filter(|i| is_table_impl(i)) {
        let open = next_of(tokens, item.at, &["{"]).ok_or("an impl with no body")?;
        for member in members_of(tokens, open)? {
            found.push((item.name.clone(), member));
        }
    }
    Ok(found)
}

/// Whether `item` is an `impl` of `HandleTable` itself, not of a trait for it.
fn is_table_impl(item: &TopItem) -> bool {
    item.kind == "impl"
        && item.name.ends_with("HandleTable < T >")
        && !item.name.split(' ').any(|w| w == "for")
}

/// A function's parameters, each as its name and its type's tokens, and its return type's tokens
/// (a named return's type alone), from its `fn` at `at`; and the tokens between its return type and
/// its body (its clauses, in the copy).
struct Signature<'a> {
    qualifiers: Vec<&'a str>,
    params: Vec<(&'a str, Vec<&'a str>)>,
    returns: Vec<&'a str>,
    clauses: Vec<&'a str>,
}

fn signature<'a>(tokens: &[Token<'a>], at: usize) -> Option<Signature<'a>> {
    let open = next_of(tokens, at, &["("])?;
    let close = closing(tokens, open)?;
    let body = next_of(tokens, close, &["{", ";"])?;
    let mut params = Vec::new();
    let mut depth = 0i64;
    let mut current: Vec<&str> = Vec::new();
    for token in tokens.get(open + 1..close)? {
        match token.text {
            "(" | "[" | "{" | "<" => depth += 1,
            ")" | "]" | "}" | ">" => depth -= 1,
            _ => {}
        }
        if token.text == "," && depth == 0 {
            params.push(std::mem::take(&mut current));
        } else {
            current.push(token.text);
        }
    }
    if !current.is_empty() {
        params.push(current);
    }
    let params = params
        .into_iter()
        .map(|p| match p.as_slice() {
            [name, ":", ty @ ..] => Some((*name, ty.to_vec())),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    let tail = texts(tokens, close + 1, body - 1);
    let (returns, clauses) = match tail.as_slice() {
        ["->", "(", name, ":", rest @ ..] if is_word(name) => {
            // The named return's `)`: the first one its type does not open.
            let mut depth = 0usize;
            let end = rest.iter().position(|&t| match t {
                "(" => {
                    depth += 1;
                    false
                }
                ")" if depth == 0 => true,
                ")" => {
                    depth -= 1;
                    false
                }
                _ => false,
            })?;
            (rest[..end].to_vec(), rest[end + 1..].to_vec())
        }
        ["->", rest @ ..] => (rest.to_vec(), Vec::new()),
        _ => (Vec::new(), tail.clone()),
    };
    Some(Signature {
        qualifiers: texts(tokens, item_start(tokens, at), at),
        params,
        returns,
        clauses,
    })
}

/// How the copy's stub of `nospec::index` differs from the real function in its types, and from
/// [`INDEX_PROMISE`] in its promise once its parameters are named as the real function's.
fn index_problems(nospec: &[Token<'_>], copy: &[Token<'_>]) -> Result<Vec<String>, String> {
    let real_at = find_one(nospec, &["fn", "index", "("], NOSPEC_PATH)?;
    let stub_at = find_one(copy, &["fn", "index", "("], "the copy")?;
    let real = signature(nospec, real_at).ok_or("nospec.rs: `index`'s signature is not read")?;
    let stub = signature(copy, stub_at).ok_or("the copy: `index`'s signature is not read")?;
    let mut problems = Vec::new();
    let real_types: Vec<&Vec<&str>> = real.params.iter().map(|(_, t)| t).collect();
    let stub_types: Vec<&Vec<&str>> = stub.params.iter().map(|(_, t)| t).collect();
    if real.qualifiers != stub.qualifiers
        || real_types != stub_types
        || real.returns != stub.returns
    {
        problems.push(format!(
            "the stub `nospec::index`: the types differ: {:?} {real_types:?} -> {:?} in the real code, {:?} {stub_types:?} -> {:?} in the copy",
            real.qualifiers, real.returns, stub.qualifiers, stub.returns
        ));
    }
    let renamed: BTreeMap<&str, &str> = stub
        .params
        .iter()
        .map(|(n, _)| *n)
        .zip(real.params.iter().map(|(n, _)| *n))
        .collect();
    let promise: Vec<&str> = stub
        .clauses
        .iter()
        .map(|&t| renamed.get(t).copied().unwrap_or(t))
        .collect();
    let reviewed = lex(INDEX_PROMISE)?;
    let reviewed: Vec<&str> = reviewed.iter().map(|t| t.text).collect();
    problems.extend(difference(
        "the stub `nospec::index`'s promise, its parameters named as the real function's (INDEX_PROMISE)",
        &reviewed,
        &promise,
    ));
    Ok(problems)
}

/// Where `dot`, a `.` before a field, starts its place: back over `a.b.` to `a`.
fn place_start(t: &[Token<'_>], dot: usize) -> usize {
    let text = |k: Option<usize>| k.and_then(|k| t.get(k)).map(|x| x.text);
    let mut s = dot;
    while text(s.checked_sub(1)).is_some_and(is_word) {
        if text(s.checked_sub(2)) == Some(".") {
            s -= 2;
        } else {
            s -= 1;
            break;
        }
    }
    s
}

/// Whether the field after `dot` is borrowed: `Some(true)` for `&mut`, `Some(false)` for `&`.
fn borrowed(t: &[Token<'_>], dot: usize) -> Option<bool> {
    let text = |k: Option<usize>| k.and_then(|k| t.get(k)).map(|x| x.text);
    let s = place_start(t, dot);
    match (text(s.checked_sub(2)), text(s.checked_sub(1))) {
        (Some("&"), Some("mut")) => Some(true),
        (_, Some("&")) => Some(false),
        _ => None,
    }
}

/// Whether the field after `dot` is assigned in a tuple: `(…, x.field, …) = …`.
fn tuple_assigned(t: &[Token<'_>], dot: usize) -> bool {
    let mut depth = 0usize;
    for (k, before) in t.iter().enumerate().take(dot).rev() {
        match before.text {
            ")" | "]" => depth += 1,
            "(" | "[" if depth > 0 => depth -= 1,
            "(" => {
                return closing(t, k)
                    .and_then(|c| t.get(c + 1))
                    .is_some_and(|n| n.text == "=");
            }
            ";" | "{" | "}" => return false,
            _ => {}
        }
    }
    false
}

/// Each site in `t`, a function's tokens from its `fn` to its end, that could empty or rewrite a
/// slot, with its line. The search is of tokens, so it reads alike what the code does to a slot and
/// what it could:
/// - **`slots`:** every use, but one of [`SLOTS_READS`] called on it, a shared borrow, and the
///   empty list a new table starts with (`slots: Vec::new()`). Taking an element by an index or by
///   `get_mut`, `iter_mut` or `into_iter`, emptying or rewriting the list (`clear`, `truncate`,
///   `pop`, `remove`, `retain`, `drain`, `set_len`, `push` …), a mutable borrow, an assignment, and
///   a binding of the field (`let Self { slots, .. } = self`) are each a site.
/// - **a field of [`SLOT_FIELDS`]:** a write to it, an assignment in a tuple, a mutable borrow, and
///   any of its methods but those of [`FIELD_READS`] (`take`, `replace`, `insert`, `as_mut` …).
/// - **`Slot`:** a literal, and the type named at all (in a signature too), so a helper that takes
///   the slots by any name is a site.
/// - **`self`:** handed whole to a call, and `*self` assigned; and a `ref mut` binding.
pub(crate) fn slot_sites(t: &[Token<'_>]) -> Vec<(String, usize)> {
    let text = |k: Option<usize>| k.and_then(|k| t.get(k)).map(|x| x.text);
    // Where the body starts: before it, in the signature, only `Slot` is a site.
    let body = next_of(t, 0, &["("])
        .and_then(|o| closing(t, o))
        .and_then(|c| next_of(t, c, &["{", ";"]))
        .unwrap_or(0);
    let mut found = Vec::new();
    for (i, token) in t.iter().enumerate() {
        let prev = text(i.checked_sub(1));
        let next = |n: usize| text(Some(i + n));
        let site: Option<String> = match token.text {
            "Slot" if next(1) == Some("{") => Some("a `Slot` literal".into()),
            "Slot" => Some("the type `Slot` named".into()),
            _ if i < body => None,
            "slots" if prev == Some(".") => match next(1) {
                Some(".") => {
                    let method = next(2).unwrap_or_default();
                    let read = SLOTS_READS.contains(&method) && next(3) == Some("(");
                    (!read).then(|| format!("`slots.{method}`"))
                }
                Some("[") => Some("an index of `slots`".into()),
                Some(n) if ASSIGN.contains(&n) => Some("a write to `slots`".into()),
                _ => match borrowed(t, i - 1) {
                    Some(true) => Some("`slots` borrowed mutably".into()),
                    Some(false) => None,
                    None => Some("`slots` named otherwise".into()),
                },
            },
            "slots" => {
                let empty_list = [":", "Vec", "::", "new", "(", ")"]
                    .iter()
                    .enumerate()
                    .all(|(k, w)| next(k + 1) == Some(*w));
                (!empty_list).then(|| "`slots` named otherwise".into())
            }
            field if prev == Some(".") && SLOT_FIELDS.contains(&field) => match next(1) {
                // `self.kept(…)`: the method of that name.
                Some("(") => None,
                Some(".") => {
                    let method = next(2).unwrap_or_default();
                    let read = FIELD_READS.contains(&method) && next(3) == Some("(");
                    (!read).then(|| format!("`{field}.{method}`"))
                }
                Some(n) if ASSIGN.contains(&n) => Some(format!("a write to `{field}`")),
                _ if tuple_assigned(t, i - 1) => Some(format!("a write to `{field}`")),
                _ => (borrowed(t, i - 1) == Some(true))
                    .then(|| format!("`{field}` borrowed mutably")),
            },
            "self" if prev == Some("*") && next(1) == Some("=") => Some("`*self` assigned".into()),
            "self" if matches!(prev, Some("(" | ",")) && matches!(next(1), Some(")" | ",")) => {
                Some("`self` handed to a call".into())
            }
            "ref" if next(1) == Some("mut") => Some("a `ref mut` binding".into()),
            _ => None,
        };
        if let Some(site) = site {
            found.push((site, token.line));
        }
    }
    found
}

/// The functions each function of `t` calls, by the names `names` holds: `self.f(…)`, `x.f(…)`,
/// `Self::f(…)` and `HandleTable::f(…)` for the table's methods, and `f(…)` for the file's free
/// functions. A method called on any value counts, so a call this search cannot tell apart counts
/// too.
fn calls(t: &[Token<'_>], methods: &BTreeSet<String>, free: &BTreeSet<String>) -> BTreeSet<String> {
    let text = |k: Option<usize>| k.and_then(|k| t.get(k)).map(|x| x.text);
    let mut found = BTreeSet::new();
    for (i, token) in t.iter().enumerate().skip(1) {
        if text(Some(i + 1)) != Some("(") {
            continue;
        }
        let name = token.text;
        let path = text(i.checked_sub(2));
        match text(i.checked_sub(1)) {
            Some(".") if methods.contains(name) => {
                found.insert(format!("HandleTable::{name}"));
            }
            Some("::")
                if matches!(path, Some("Self" | "HandleTable" | ">")) && methods.contains(name) =>
            {
                found.insert(format!("HandleTable::{name}"));
            }
            Some(p) if p != "." && p != "::" && p != "fn" && free.contains(name) => {
                found.insert(name.to_string());
            }
            _ => {}
        }
    }
    found
}

/// How the real file's paths that empty or rewrite a slot differ from [`SLOT_WRITERS`]: each
/// function's own sites, and its calls to a function that reaches one, at any depth.
fn slot_writer_problems(tokens: &[Token<'_>], items: &[TopItem]) -> Result<Vec<String>, String> {
    // Each function outside the tests, by name: `HandleTable::f` for the table's own methods, `f`
    // for a free function, and the block's header before `::f` for one of any other `impl` or a
    // trait. A constant of an `impl` is not read: each is listed by name in OUT_OF_SCOPE.
    let mut functions: Vec<(String, usize, usize)> = Vec::new();
    for item in items {
        match item.kind {
            "fn" => functions.push((item.name.clone(), item.at, item.end)),
            "impl" | "trait" => {
                let open = next_of(tokens, item.at, &["{"])
                    .ok_or_else(|| format!("handles.rs: `{}` has no body", item.name))?;
                let owner = if is_table_impl(item) {
                    "HandleTable".to_string()
                } else {
                    format!("{} {}", item.kind, item.name)
                };
                for member in members_of(tokens, open)? {
                    if member.kind == Kind::Const {
                        continue;
                    }
                    let at = next_of(tokens, member.start, &["fn"])
                        .ok_or_else(|| format!("handles.rs: `{}` has no `fn`", member.name))?;
                    functions.push((format!("{owner}::{}", member.name), at, member.end));
                }
            }
            _ => {}
        }
    }
    let methods: BTreeSet<String> = functions
        .iter()
        .filter_map(|(n, _, _)| n.strip_prefix("HandleTable::").map(str::to_string))
        .collect();
    let free: BTreeSet<String> = items
        .iter()
        .filter(|i| i.kind == "fn")
        .map(|i| i.name.clone())
        .collect();
    // Each function's own sites, and the functions it calls, by its index in `functions`.
    let mut sites = Vec::new();
    let mut edges = Vec::new();
    for (_, at, end) in &functions {
        let body = tokens.get(*at..=*end).unwrap_or_default();
        sites.push(slot_sites(body));
        edges.push(calls(body, &methods, &free));
    }
    // Which functions reach a site, at any depth.
    let mut reach: BTreeSet<&str> = functions
        .iter()
        .zip(&sites)
        .filter(|(_, s)| !s.is_empty())
        .map(|((n, _, _), _)| n.as_str())
        .collect();
    loop {
        let more: Vec<&str> = functions
            .iter()
            .zip(&edges)
            .filter(|((n, _, _), e)| {
                !reach.contains(n.as_str()) && e.iter().any(|c| reach.contains(c.as_str()))
            })
            .map(|((n, _, _), _)| n.as_str())
            .collect();
        if more.is_empty() {
            break;
        }
        reach.extend(more);
    }
    let mut found: BTreeMap<(String, String), usize> = BTreeMap::new();
    for (((name, at, _), own), called) in functions.iter().zip(&sites).zip(&edges) {
        for (site, line) in own {
            found.entry((name.clone(), site.clone())).or_insert(*line);
        }
        for callee in called {
            if reach.contains(callee.as_str()) {
                found
                    .entry((name.clone(), format!("calls `{callee}`")))
                    .or_insert(tokens[*at].line);
            }
        }
    }
    let expected: BTreeSet<(String, String)> = SLOT_WRITERS
        .iter()
        .map(|(f, s)| (f.to_string(), s.to_string()))
        .collect();
    let mut problems = Vec::new();
    for ((function, site), line) in &found {
        if !expected.contains(&(function.clone(), site.clone())) {
            problems.push(format!(
                "handles.rs: `{function}` (line {line}): {site}, a path that may empty or rewrite a slot, which 3.12's table does not name (SLOT_WRITERS in framekernel/src/verus_drift/handles.rs; TASKS item 382's specification, 3.12)"
            ));
        }
    }
    for (function, site) in &expected {
        if !found.contains_key(&(function.clone(), site.clone())) {
            problems.push(format!(
                "handles.rs: 3.12's table names `{function}`: {site}, which the code no longer holds (SLOT_WRITERS)"
            ));
        }
    }
    Ok(problems)
}
