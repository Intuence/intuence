//! No stop's message may carry a value in the keyboard's files (ADR-0021 Amendment 2, P6; TASKS item 420).
//!
//! When the kernel stops, its report begins with the reason. Once a person may have typed into a program, the
//! report leaves out the registers that can hold a key (`typed_text.rs`). The message stays, and some of Rust's own
//! messages carry the value that the code had in hand: an index with the length, the two sides of a comparison, the
//! error that an `unwrap` found. In the files that keys go through ([`FILES`]), no stop may have such a message.
//!
//! The rule has two halves, since neither sees everything:
//!
//! - **The compiled half** ([`stop_refused`]) goes over every stop that a kernel image holds, as the list of kernel
//!   stops does (`kernel_stops.rs`, in `check` and in `cargo xtask kernel-stops`). A stop belongs to these files by its
//!   source line, or by the function that holds it. This half sees the checks that the compiler puts in, which stand
//!   nowhere in the source. It doesn't see the words of a message, so it takes a written stop only on a line that was
//!   read ([`READ`]).
//! - **The source half** ([`source_problems`]) reads the files themselves, outside the host tests, in the gate on
//!   listed names. It takes a written stop only with one fixed text, and no `expect` or `unwrap` at all, since a
//!   search can't tell an error that carries a value from one that doesn't. A file of the list takes in another only
//!   by a `mod name;` outside all brackets, and that one is on the list too.
//!
//! **Two functions outside these files are given a key,** and neither half looks at their own stops:
//! `PortRange::read8`, which takes the controller's byte, and `UserSpace::copy_out`, which writes the events' bytes
//! into the program's memory. Read on 2026-12-26, with what they call.
//!
//! The source half also holds what the condition beside [`FILES`] rests on: outside its own files,
//! `keyboard_proof.rs` is called once, before the verdict.

use std::collections::BTreeMap;

use crate::lex::{self, Kind, Token};

/// The files that a person's keys go through, from the controller's byte to the bytes that a program reads.
///
/// `keyboard_proof.rs` isn't on this list. In every build without `--cfg intuence_typed_keys`, nothing in it runs
/// once the mark is set: `prove` is all that another module can call, the kernel calls it once, before the verdict,
/// and nothing sets the mark before the verdict. In the build with that flag, planted stops set the mark first and
/// then use the file. Every key there is typed by the project's own test. Whoever needs something of the file after
/// the mark in any other build moves it to a file on this list first. `keyboard_rules.rs` stands outside on the same
/// condition.
///
/// The gate holds the one call and its place in the text ([`proof_problems`]). That the text's order is the run's
/// order there was read on 2026-12-26 by the session that wrote this check, an AI.
pub(super) const FILES: [&str; 8] = [
    "framekernel/src/i8042.rs",
    "framekernel/src/kbd.rs",
    "framekernel/src/keyboard.rs",
    "framekernel/src/keyboard/keys.rs",
    "framekernel/src/keyboard/queue.rs",
    "framekernel/src/keyboard/screen.rs",
    "framekernel/src/keystroke.rs",
    "framekernel/src/ps2.rs",
];

/// The folder of the kernel's own source.
const KERNEL: &str = "framekernel/src/";

/// The system call that copies the keys' bytes out. It lies in `syscall.rs`, and the compiler may build code of these
/// files into it.
const COPIES_OUT: &str = "keyboard_read";

/// The kinds of stop, as the list of kernel stops names them, whose message is the same whatever the numbers were.
/// Every other kind is refused, and so is one that nobody has heard of.
const FIXED: [&str; 10] = [
    "overflow-add",
    "overflow-sub",
    "overflow-mul",
    "overflow-div",
    "overflow-rem",
    "overflow-neg",
    "overflow-shl",
    "overflow-shr",
    "division",
    "remainder",
];

/// Written stops that the compiler builds into these files' functions from elsewhere: the file, and the line as the
/// list of kernel stops has it. Each line was read, on 2026-12-26: its message is a fixed text.
const READ: [(&str, &str); 1] = [(
    "framekernel/frame/src/objref.rs",
    "panic!(\"intuence-frame: an object has more references than its count can hold\");",
)];

/// The macros whose message always holds the values that they compared.
const BOTH_SIDES: [&str; 6] = [
    "assert_eq",
    "assert_ne",
    "assert_matches",
    "debug_assert_eq",
    "debug_assert_ne",
    "debug_assert_matches",
];

/// The methods that stop with what they found, where it can be an error with a value in it.
const FOUND: [&str; 4] = ["expect", "expect_err", "unwrap", "unwrap_err"];

/// The module of the check that stays off the list, the one file that calls it, and what the call comes before.
const PROOF: &str = "keyboard_proof";
const CALLER: &str = "framekernel/src/kernel.rs";
const VERDICT: &str = "write_verdict";

/// Why a stop in a kernel image is refused, if it is: its kind, its file and line, and the mangled name of the
/// function that holds it.
pub(crate) fn stop_refused(
    kind: &str,
    file: &str,
    line: &str,
    holder: &str,
) -> Option<&'static str> {
    let theirs = FILES.contains(&file) || is_theirs(holder);
    if !theirs || FIXED.contains(&kind) {
        return None;
    }
    if kind != "explicit" {
        return Some(
            "a message of this kind can carry a value, and a person's keys go through here (kernel_stops_keys.rs)",
        );
    }
    (!READ.contains(&(file, line))).then_some(
        "a person's keys go through here, and nobody has read what this line's message can carry (kernel_stops_keys.rs)",
    )
}

/// Whether the function with the mangled name `holder` belongs to these files: it lies in one of their modules, it is
/// made for one of their types, or it copies the keys' bytes out.
fn is_theirs(holder: &str) -> bool {
    let names = |ident: &str| {
        let mangled = format!("{}{ident}", ident.len());
        holder
            .match_indices(&mangled)
            .any(|(at, _)| !holder[..at].ends_with(|c: char| c.is_ascii_digit()))
    };
    names(COPIES_OUT) || FILES.iter().filter_map(|file| module_of(file)).any(names)
}

/// The kernel's module that `file` belongs to: `keyboard` for `keyboard.rs` and for every file below `keyboard/`.
fn module_of(file: &str) -> Option<&str> {
    file.strip_prefix(KERNEL)?.split(['/', '.']).next()
}

/// What the source half finds wrong in the kernel's source, given by path.
pub(super) fn source_problems(kernel: &BTreeMap<String, String>) -> Vec<String> {
    let mut problems = Vec::new();
    for file in FILES {
        let Some(text) = kernel.get(file) else {
            problems.push(format!(
                "{file} is on the list of the keyboard's files and is not in the tree (kernel_stops_keys.rs)"
            ));
            continue;
        };
        let tokens = without_tests(text);
        for (at, what) in written_stops(&tokens).into_iter().chain(taken_in(&tokens)) {
            problems.push(format!(
                "{file}:{}: {what}, and a person's keys go through here (kernel_stops_keys.rs)",
                lex::line_of(text, at)
            ));
        }
        for part in parts(file, &tokens) {
            if !FILES.contains(&part.as_str()) {
                problems.push(format!(
                    "{part} is a part of {file} and is not on the list of the keyboard's files (kernel_stops_keys.rs)"
                ));
            }
        }
    }
    problems.extend(proof_problems(kernel));
    problems
}

/// Whether `token` is the identifier `word`, in its raw form too.
fn is_name(token: Option<&Token<'_>>, word: &str) -> bool {
    token.is_some_and(|t| matches!(t.kind, Kind::Ident | Kind::RawIdent) && t.text == word)
}

/// Whether `token` is the punctuation character `mark`.
fn is_mark(token: Option<&Token<'_>>, mark: char) -> bool {
    token.is_some_and(|t| t.is_punct(mark))
}

/// The marks of an item that only the host tests have, in the two forms that these files use. `all` asks for every one
/// of its conditions, so the second is for the host tests alone too. What stands under any other form is searched.
const HOST_TESTS: [&str; 2] = ["#[cfg(test)]", "#[cfg(all(test, not(loom)))]"];

/// The tokens of `text` without the items that only the host tests have. Where such an item's end isn't plain, it is
/// taken too early: then test code is searched, and never the other way round.
fn without_tests(text: &str) -> Vec<Token<'_>> {
    let marks = HOST_TESTS.map(lex::tokens);
    let tokens = lex::tokens(text);
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(token) = tokens.get(i) {
        let stands_here = |mark: &&Vec<Token<'_>>| {
            let here = tokens.get(i..i + mark.len()).unwrap_or_default();
            here.iter().map(|t| t.text).eq(mark.iter().map(|t| t.text))
        };
        if let Some(mark) = marks.iter().find(stands_here) {
            i = item_end(&tokens, i + mark.len());
        } else {
            out.push(*token);
            i += 1;
        }
    }
    out
}

/// Where the item that begins at `i` ends: behind its semicolon, its comma or its braces.
fn item_end(tokens: &[Token<'_>], mut i: usize) -> usize {
    // Its other attributes come first.
    while is_mark(tokens.get(i), '#') && is_mark(tokens.get(i + 1), '[') {
        let Some(end) = lex::closing(tokens, i + 1) else {
            return i;
        };
        i = end + 1;
    }
    while let Some(token) = tokens.get(i) {
        match lex::bracket(token) {
            Some(1) => {
                let Some(end) = lex::closing(tokens, i) else {
                    return i;
                };
                i = end + 1;
                if token.is_punct('{') {
                    return i;
                }
            }
            Some(_) => return i,
            None => {
                i += 1;
                if token.is_punct(';') || token.is_punct(',') {
                    return i;
                }
            }
        }
    }
    i
}

/// The stops written in `tokens` whose message could carry a value: where each starts, and why it is refused.
fn written_stops(tokens: &[Token<'_>]) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        if !matches!(token.kind, Kind::Ident | Kind::RawIdent) {
            continue;
        }
        let before = |back: usize| i.checked_sub(back).and_then(|at| tokens.get(at));
        let opens = tokens.get(i + 2).and_then(lex::bracket) == Some(1);
        let why = if is_mark(tokens.get(i + 1), '!') && opens {
            let arguments = lex::closing(tokens, i + 2).and_then(|end| tokens.get(i + 3..end));
            macro_refused(token.text, arguments.unwrap_or_default())
        } else {
            let of_a_type = is_mark(before(1), ':') && is_mark(before(2), ':');
            let called = is_mark(before(1), '.') || of_a_type;
            (called && FOUND.contains(&token.text)).then_some("can print the value that it finds")
        };
        if let Some(why) = why {
            out.push((token.start, format!("`{}` {why}", token.text)));
        }
    }
    out
}

/// Why the macro `name` with `arguments` is refused, if it is.
fn macro_refused(name: &str, arguments: &[Token<'_>]) -> Option<&'static str> {
    if BOTH_SIDES.contains(&name) {
        return Some("prints the values that it compares");
    }
    // How many arguments come before the message.
    let first = match name {
        "panic" | "todo" | "unimplemented" | "unreachable" => 0,
        "assert" | "debug_assert" => 1,
        _ => return None,
    };
    let mut depth = 0;
    let pieces: Vec<&[Token<'_>]> = arguments
        .split(|token| {
            depth += lex::bracket(token).unwrap_or(0);
            depth == 0 && token.is_punct(',')
        })
        .filter(|piece| !piece.is_empty())
        .collect();
    match pieces.get(first..) {
        None | Some([]) => None,
        Some([[text]])
            if matches!(text.kind, Kind::Str { .. }) && !text.text.contains(['{', '}']) =>
        {
            None
        }
        Some(_) => Some("has another message than one fixed text"),
    }
}

/// Where `tokens` take a file in by a way that [`parts`] couldn't follow, and what does it: `path` in an attribute, in a
/// `cfg_attr` too, `include!`, or a `mod name;` inside any brackets, whose file lies in a folder that they decide.
fn taken_in(tokens: &[Token<'_>]) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut attribute_ends = 0;
    let mut depth = 0;
    for (i, token) in tokens.iter().enumerate() {
        let next = tokens.get(i + 1);
        depth += lex::bracket(token).unwrap_or(0);
        if token.is_punct('#') {
            // `#[` or `#![`. One without an end goes on to the end of the file.
            let opens = i + 1 + usize::from(is_mark(next, '!'));
            if is_mark(tokens.get(opens), '[') {
                attribute_ends = lex::closing(tokens, opens).unwrap_or(tokens.len());
            }
        }
        let path = i < attribute_ends && is_name(Some(token), "path") && is_mark(next, '=');
        let include = is_name(Some(token), "include") && is_mark(next, '!');
        let module = is_name(Some(token), "mod") && is_mark(tokens.get(i + 2), ';');
        let what = if path || include {
            "takes in a file that isn't searched"
        } else if module && depth != 0 {
            "inside brackets takes in a file from a folder that isn't known here"
        } else {
            continue;
        };
        out.push((token.start, format!("`{}` {what}", token.text)));
    }
    out
}

/// The files of the modules that `file` takes in by `mod name;`, outside its tests.
fn parts(file: &str, tokens: &[Token<'_>]) -> Vec<String> {
    let folder = file.strip_suffix(".rs").unwrap_or(file);
    tokens
        .windows(3)
        .filter(|w| is_name(w.first(), "mod") && is_mark(w.last(), ';'))
        .map(|w| format!("{folder}/{}.rs", w[1].text))
        .collect()
}

/// What is wrong with the one call of `keyboard_proof::prove`, on which the condition beside [`FILES`] rests.
///
/// It counts the module's name, wherever it stands in the code of the kernel outside the module's own files. So it finds
/// a call, and a `use` line that brings one in under another name too. A comment or a string that has the name is no
/// call, and doesn't count.
fn proof_problems(kernel: &BTreeMap<String, String>) -> Vec<String> {
    let own_file = format!("{KERNEL}{PROOF}.rs");
    let own_folder = format!("{KERNEL}{PROOF}/");
    let declares = format!("{KERNEL}lib.rs");
    let mut problems = Vec::new();
    let mut calls = 0;
    for (path, text) in kernel {
        if *path == own_file || path.starts_with(&own_folder) {
            continue;
        }
        let tokens = lex::tokens(text);
        let verdict = tokens.iter().position(|t| is_name(Some(t), VERDICT));
        for i in (0..tokens.len()).filter(|&i| is_name(tokens.get(i), PROOF)) {
            let next = |ahead: usize| tokens.get(i + ahead);
            let after_mod = i > 0 && is_name(tokens.get(i - 1), "mod");
            if *path == declares && after_mod && is_mark(next(1), ';') {
                continue;
            }
            let line = lex::line_of(text, tokens[i].start);
            let call = is_mark(next(1), ':')
                && is_mark(next(2), ':')
                && is_name(next(3), "prove")
                && is_mark(next(4), '(');
            if path != CALLER || !call {
                problems.push(format!(
                    "{path}:{line} names `{PROOF}`: only {CALLER} may, once, to call `{PROOF}::prove` (kernel_stops_keys.rs)"
                ));
                continue;
            }
            calls += 1;
            // In the same function, and before the first place that writes the verdict.
            let before = verdict
                .and_then(|end| tokens.get(i..end))
                .is_some_and(|between| !between.iter().any(|t| t.is_ident("fn")));
            if !before {
                problems.push(format!(
                    "{path}:{line} calls `{PROOF}::prove`, and `{VERDICT}` doesn't come after it in the same function (kernel_stops_keys.rs)"
                ));
            }
        }
    }
    if calls != 1 {
        problems.push(format!(
            "{CALLER} calls `{PROOF}::prove` {calls} times, and not once (kernel_stops_keys.rs)"
        ));
    }
    problems
}

#[cfg(test)]
mod tests {
    //! Each control plants one thing in a small tree, or in one made-up stop, where the unchanged one passes.

    use super::*;

    /// The mangled name of a function in the keyboard's core, and one in a file that has no key.
    const OURS: &str = "_RNvMs0_Nt11framekernel8keyboardINtB5_8KeyboardKj40_E11queue_eventB7_";
    const OTHER: &str = "_RNvNt11framekernel7storage4init";
    const QUEUE: &str = "framekernel/src/keyboard/queue.rs";
    const SCREEN: &str = "framekernel/src/keyboard/screen.rs";
    const STORAGE: &str = "framekernel/src/storage.rs";
    /// A written stop that nobody read.
    const UNREAD: &str = "panic!(\"another\");";

    #[test]
    fn a_kind_whose_message_can_carry_a_value_is_refused_in_the_keyboards_files_alone() {
        for kind in FIXED {
            assert_eq!(stop_refused(kind, QUEUE, "x", OURS), None, "{kind}");
        }
        // Every other kind that the list has, and one that it doesn't have yet.
        for kind in "bounds slice range unwrap assert other new".split(' ') {
            let refused = |file, holder| stop_refused(kind, file, "x", holder).is_some();
            // By its source line, by its function, and in the system call that copies the bytes out.
            assert!(refused(QUEUE, OTHER), "{kind}");
            for holder in [
                OURS,
                "_RNvNt11framekernel3kbd14read_key_bytes",
                "_RNvNt11framekernel5i804212on_interrupt",
                "_RNvMNtNt11framekernel8keyboard4keysNtB2_4Keys3set",
                "_RNvXNt11framekernel7syscallNtNtB4_7process11UserContextNtNt3sys6server5Calls13keyboard_read",
                "_RINvNt4core3mem4swapNtNtNt11framekernel8keyboard5queue5EventEB4_",
            ] {
                assert!(refused(STORAGE, holder), "{kind} {holder}");
            }
            // The control: elsewhere the rule says nothing, and a longer name is another name.
            for holder in [
                OTHER,
                "_RNvNt11framekernel14keyboard_proof5prove",
                "_RNvNt11framekernel14keyboard_rules6broken",
                "_RNvNt11framekernel7syscall12display_info",
            ] {
                assert!(!refused(STORAGE, holder), "{kind} {holder}");
            }
        }
    }

    #[test]
    fn a_written_stop_is_taken_only_on_a_line_that_was_read() {
        let [(file, line)] = READ;
        assert_eq!(stop_refused("explicit", file, line, OURS), None);
        assert!(stop_refused("explicit", file, UNREAD, OURS).is_some());
        assert!(stop_refused("explicit", QUEUE, line, OURS).is_some());
        assert_eq!(stop_refused("explicit", STORAGE, UNREAD, OTHER), None);
        // A line that was read excuses no other kind.
        assert!(stop_refused("bounds", file, line, OURS).is_some());
    }

    /// The list of kernel stops as the repository holds it: the rule finds stops of these files there, refuses none,
    /// and needs each line that was read.
    #[test]
    fn the_list_of_kernel_stops_passes_and_has_stops_of_these_files() {
        let rows: Vec<Vec<&str>> = include_str!("kernel_stops.tsv")
            .lines()
            .filter(|line| !line.starts_with('#'))
            .map(|line| line.split('\t').collect())
            .collect();
        assert!(rows.iter().any(|c| FILES.contains(&c[1])));
        assert!(rows.iter().any(|c| is_theirs(c[4])));
        for c in &rows {
            assert_eq!(stop_refused(c[0], c[1], c[2], c[4]), None, "{c:?}");
        }
        for (file, line) in READ {
            let needs = |c: &Vec<&str>| c[..3] == ["explicit", file, line] && is_theirs(c[4]);
            assert!(
                rows.iter().any(needs),
                "no stop needs {file}'s line: take it off"
            );
        }
    }

    fn found(text: &str) -> usize {
        written_stops(&without_tests(text)).len()
    }

    #[test]
    fn a_written_stop_whose_message_could_carry_a_value_is_refused() {
        for text in [
            "panic!(\"the key {usage}\");",
            "panic!(\"the key {}\", usage);",
            "panic!(\"{}\", TEXT);",
            "core::panic!(TEXT);",
            "todo!(\"{key}\")",
            "unimplemented!(\"a key: {key:?}\")",
            "unreachable!(\"no such key {key}\")",
            "assert!(usage < 8, \"the key {usage}\");",
            "debug_assert!(usage < 8, \"the key {}\", usage);",
            "assert!(f(a, b), concat!(\"a\", \"b\"));",
            "assert_eq!(first, second);",
            "assert_ne!(first, second, \"a fixed text\");",
            "debug_assert_eq![first, second];",
            "assert_matches! { key, Key::A }",
            "table.get(usage).unwrap();",
            "table.get(usage).expect(\"a fixed text\");",
            "write(key).unwrap_err();",
            "write(key).expect_err(\"a fixed text\");",
            "keys.map(Result::unwrap)",
            "keys . r#unwrap ()",
        ] {
            assert_eq!(found(text), 1, "{text}");
        }
        for text in [
            "panic!(\"a fixed text\");",
            "panic!();",
            "todo!()",
            "unreachable!(\"a fixed text\",)",
            "assert!(usage < 8);",
            "assert!(f(a, b), \"a fixed text\");",
            "const { assert!(CAP >= 2, \"a queue holds a press and its release\") };",
            "debug_assert!(usage < 8,);",
            "table.get(usage).unwrap_or(&false);",
            "table.get(usage).copied().unwrap_or_default();",
            "#[expect(dead_code)] fn f() {}",
            "// a.unwrap() and panic!(\"{key}\")",
            "let s = \"a.unwrap() and panic!({key})\";",
            "if panic != (key) { return }",
        ] {
            assert_eq!(found(text), 0, "{text}");
        }
    }

    #[test]
    fn the_host_tests_are_left_out_and_nothing_behind_them() {
        const STOP: &str = "a.unwrap();";
        for item in [
            "mod tests { fn f() { b.unwrap(); } }",
            "mod tests;",
            "#[allow(dead_code)] pub(super) fn f(a: [u8; 2]) -> Option<u8> { b.unwrap() }",
            "const A: u8 = b.unwrap();",
            "field: Option<u8>,",
        ] {
            for mark in HOST_TESTS {
                let text = format!("{mark} {item}");
                assert_eq!(found(&text), 0, "{text}");
                assert_eq!(found(&format!("{text} {STOP}")), 1, "{text}");
                assert_eq!(found(&format!("{STOP} {text}")), 1, "{text}");
            }
        }
        // What more than the host tests have is searched.
        for mark in [
            "cfg(any(test, loom))",
            "cfg(any(test, not(loom)))",
            "cfg(all(not(test), not(loom)))",
            "cfg(not(test))",
            "cfg_attr(test, inline)",
        ] {
            let text = format!("#[{mark}] fn f() {{ {STOP} }}");
            assert_eq!(found(&text), 1, "{text}");
        }
    }

    /// A small kernel that passes: every file of the list, and the check of the keyboard called as it is.
    fn tree() -> BTreeMap<String, String> {
        let listed = FILES.map(|file| (file, "fn f() {}"));
        let more = [
            (
                "framekernel/src/keyboard.rs",
                "mod keys;\nmod queue;\nmod screen;\n#[cfg(test)]\nmod tests;",
            ),
            // The two marks of its tests as the real file has them.
            (
                SCREEN,
                "fn f() {}\n#[cfg(all(test, not(loom)))]\n#[path = \"screen/tests.rs\"]\nmod tests;",
            ),
            (
                "framekernel/src/lib.rs",
                "pub mod keyboard;\n#[cfg(target_os = \"none\")]\nmod keyboard_proof;",
            ),
            (
                "framekernel/src/keyboard_proof.rs",
                "pub(crate) fn prove() { crate::keyboard_proof::launch() }",
            ),
            (
                "framekernel/src/keyboard_proof/typed.rs",
                "use crate::keyboard_proof::launch;",
            ),
            (
                CALLER,
                "// keyboard_proof::prove comes first\nfn kernel_main() {\n    if up {\n        let k = crate::keyboard_proof::prove(a);\n    }\n    say(\"keyboard_proof::prove\");\n    proofs.write_verdict(a);\n    halt()\n}",
            ),
            (STORAGE, "fn f() { a.unwrap() }"),
        ];
        listed
            .into_iter()
            .chain(more)
            .map(|(path, text)| (path.to_string(), text.to_string()))
            .collect()
    }

    /// What is wrong once `from` in the file at `path` is `to`.
    fn planted(path: &str, from: &str, to: &str) -> Vec<String> {
        let mut files = tree();
        let text = &files[path];
        assert_eq!(text.matches(from).count(), 1, "{path}: {from}");
        let changed = text.replace(from, to);
        files.insert(path.to_string(), changed);
        source_problems(&files)
    }

    /// `problems` is one, and it says `what`.
    fn only(problems: &[String], what: &str) {
        assert!(
            problems.len() == 1 && problems[0].contains(what),
            "{what}: {problems:#?}"
        );
    }

    #[test]
    fn a_file_of_the_list_that_is_gone_or_grew_a_part_fails() {
        assert_eq!(source_problems(&tree()), Vec::<String>::new());
        for file in FILES {
            let mut files = tree();
            files.remove(file);
            only(&source_problems(&files), "is not in the tree");
        }
        let grew = planted(
            "framekernel/src/keyboard.rs",
            "mod queue;",
            "mod queue;\nmod layout;",
        );
        only(&grew, "framekernel/src/keyboard/layout.rs is a part of");
        // A stop in a file of the list, with its line. The small tree has one in a file that isn't listed.
        let stop = planted(QUEUE, "{}", "{\n a.unwrap()\n}");
        only(&stop, "framekernel/src/keyboard/queue.rs:2: `unwrap`");
        // A file taken in by another way than its module's name: that name stays on the list, and the file is another.
        for mark in [
            "#[path = \"other.rs\"]",
            "#[cfg_attr(not(loom), path = \"other.rs\")]",
        ] {
            let moved = format!("{mark}\nmod keys;");
            only(
                &planted("framekernel/src/keyboard.rs", "mod keys;", &moved),
                "framekernel/src/keyboard.rs:1: `path` takes in a file",
            );
        }
        only(
            &planted(QUEUE, "fn f() {}", "\ninclude!(\"other.rs\");"),
            "framekernel/src/keyboard/queue.rs:2: `include` takes in a file",
        );
        // This one's file is `keyboard/extra/keys.rs`, while `keyboard/keys.rs` is in the tree and on the list.
        only(
            &planted(
                "framekernel/src/keyboard.rs",
                "mod queue;",
                "mod queue;\nmod extra { mod keys; }",
            ),
            "framekernel/src/keyboard.rs:3: `mod` inside brackets takes in a file",
        );
        // The path that the tests' mark lets through is refused without that mark, and so is the file.
        let bare = planted(SCREEN, "#[cfg(all(test, not(loom)))]", "");
        assert_eq!(bare.len(), 2, "{bare:#?}");
        assert!(bare[0].contains("screen.rs:3: `path`"), "{bare:#?}");
        assert!(
            bare[1].contains("screen/tests.rs is a part of"),
            "{bare:#?}"
        );
        // The control: the same words where they take no code in.
        for text in [
            "#[inline] fn f() { let path = 1; }",
            "const A: &str = include_str!(\"other.txt\");",
            "// #[path = \"other.rs\"] and include!(\"other.rs\")",
            "mod extra { fn f() {} }",
        ] {
            assert_eq!(planted(QUEUE, "fn f() {}", text), Vec::<String>::new());
        }
    }

    #[test]
    fn the_keyboards_check_is_called_once_before_the_verdict() {
        const CALL: &str = "let k = crate::keyboard_proof::prove(a);";
        const WRITES: &str = "proofs.write_verdict(a);";
        const AGAIN: &str = "crate::keyboard_proof::prove(b);";
        let late = "doesn't come after it in the same function";
        // A second call, behind the verdict.
        let twice = planted(CALLER, "halt()", AGAIN);
        assert_eq!(twice.len(), 2, "{twice:#?}");
        assert!(twice[0].contains(late), "{twice:#?}");
        assert!(twice[1].contains("2 times"), "{twice:#?}");
        // The two change places, or the call goes into a function of its own.
        let mut files = tree();
        let swapped = files[CALLER]
            .replace(CALL, "")
            .replace(WRITES, &format!("{WRITES} {AGAIN}"));
        files.insert(CALLER.to_string(), swapped);
        only(&source_problems(&files), late);
        let apart = format!("{CALL} }} }} fn other() {{ {{");
        only(&planted(CALLER, CALL, &apart), late);
        // Nothing writes the verdict under that name.
        only(&planted(CALLER, WRITES, ""), late);
        // The control: a comment and a string are no call, so nothing is left without the call. That is a fault too.
        only(&planted(CALLER, CALL, ""), "0 times");
        // A `use` line brings the name in, for the module or for the function.
        for line in [
            "use crate::keyboard_proof::prove;",
            "use crate::keyboard_proof as other;",
            "use crate::{keyboard_proof, storage};",
            "use crate::r#keyboard_proof::prove as go;",
        ] {
            for (path, first) in [(CALLER, "fn kernel_main"), (STORAGE, "fn f")] {
                let brought = planted(path, first, &format!("{line} {first}"));
                only(&brought, "names `keyboard_proof`: only");
            }
        }
        // Another file calls it, and the caller calls something else of it.
        only(
            &planted(STORAGE, "a.unwrap()", AGAIN),
            "framekernel/src/storage.rs:1 names `keyboard_proof`: only",
        );
        only(
            &planted(CALLER, "halt()", "crate::keyboard_proof::launch()"),
            "names `keyboard_proof`: only",
        );
    }
}
