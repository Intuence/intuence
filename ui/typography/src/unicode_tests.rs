//! Reads Unicode's own test files for letters and for line breaks. Each line is a text, with `÷`
//! where there is a break and `×` where there is none:
//!
//! ```text
//! ÷ 0061 × 0308 ÷ 0062 ÷  # what the file says about it
//! ```

/// One line: the text, and the places of its `÷`, counted in bytes.
#[derive(Debug)]
pub(crate) struct Case {
    pub(crate) line: usize,
    pub(crate) text: String,
    pub(crate) breaks: Vec<usize>,
}

/// Every test of the file `name`. The number of lines read must be the number the file states, so
/// that a reader that stops early cannot pass.
pub(crate) fn read(name: &str, file: &str) -> Result<Vec<Case>, String> {
    let mut cases = Vec::new();
    let mut stated = None;
    for (at, raw) in file.lines().enumerate() {
        let line = at + 1;
        if let Some(number) = raw.strip_prefix("# Lines:") {
            let number: usize = number
                .trim()
                .parse()
                .map_err(|error| format!("{name}:{line}: {error}"))?;
            stated = Some(number);
            continue;
        }
        let body = raw.split('#').next().unwrap_or_default().trim();
        if !body.is_empty() {
            cases.push(case(body, line).map_err(|why| format!("{name}:{line}: {why}"))?);
        }
    }
    match stated {
        None => Err(format!("{name}: it does not state its number of lines")),
        Some(stated) if stated != cases.len() => Err(format!(
            "{name}: it states {stated} lines, and {} were read",
            cases.len()
        )),
        Some(_) => Ok(cases),
    }
}

fn case(body: &str, line: usize) -> Result<Case, String> {
    let mut case = Case {
        line,
        text: String::new(),
        breaks: Vec::new(),
    };
    // Signs and characters take turns, and a sign comes first and last.
    let mut sign_next = true;
    for word in body.split_whitespace() {
        match (sign_next, word) {
            (true, "÷") => case.breaks.push(case.text.len()),
            (true, "×") => {}
            (false, _) => {
                let character = u32::from_str_radix(word, 16)
                    .ok()
                    .and_then(char::from_u32)
                    .ok_or_else(|| format!("`{word}` is not a character"))?;
                case.text.push(character);
            }
            (true, _) => return Err(format!("`{word}` stands where a sign should")),
        }
        sign_next = !sign_next;
    }
    if sign_next {
        return Err("it does not end with a sign".to_string());
    }
    Ok(case)
}

#[test]
fn a_file_is_read_whole_or_refused() {
    let good =
        "# A comment\n÷ 0061 × 0308 ÷ 1F469 ÷\t#  words\n× 0062 ÷\n#\n# Lines: 2\n#\n# EOF\n";
    let cases = read("made-up", good).expect("a good file");
    assert_eq!(cases.len(), 2);
    assert_eq!(cases[0].text, "a\u{308}\u{1F469}");
    assert_eq!(cases[0].breaks, [0, 3, 7]);
    assert_eq!((cases[1].line, cases[1].breaks.as_slice()), (3, &[1][..]));
    for (bad, why) in [
        ("÷ 0061 ÷\n# Lines: 2\n", "states 2 lines, and 1 were read"),
        ("÷ 0061 ÷\n", "does not state its number of lines"),
        ("÷ 0061\n# Lines: 1\n", "does not end with a sign"),
        (
            "÷ 0061 0062 ÷\n# Lines: 1\n",
            "`0062` stands where a sign should",
        ),
        ("÷ D800 ÷\n# Lines: 1\n", "`D800` is not a character"),
    ] {
        let error = read("made-up", bad).expect_err("a refusal");
        assert!(error.contains(why), "{bad:?}: {error}");
    }
}
