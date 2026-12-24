//! Reads the form that Unicode's property files share: on each line a character or a range, then
//! the property's fields, parted by `;`, and a comment after `#`.
//!
//! The value of every character a file does not list stands in special comments, `# @missing:`,
//! in the same form. They are part of the data: a file that states no default for every character
//! is refused where one is needed. A later one takes the place of an earlier one.

/// How many code points there are: U+0000 to U+10FFFF.
pub const CODE_POINTS: usize = 0x11_0000;

/// One line's statement about the code points `first` to `last`, both included.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub first: u32,
    pub last: u32,
    pub fields: Vec<String>,
    /// The line it stands on, counted from 1.
    pub line: usize,
}

/// A property file, read and not yet interpreted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PropertyFile {
    name: String,
    /// The `@missing` lines, in the file's order.
    defaults: Vec<Entry>,
    entries: Vec<Entry>,
}

const MISSING: &str = "# @missing:";

impl PropertyFile {
    /// Reads `bytes`, the file called `name`.
    pub fn read(name: &str, bytes: &[u8]) -> Result<Self, String> {
        let text = str::from_utf8(bytes).map_err(|error| format!("{name}: {error}"))?;
        let mut file = Self {
            name: name.to_string(),
            defaults: Vec::new(),
            entries: Vec::new(),
        };
        for (at, raw) in text.lines().enumerate() {
            let line = at + 1;
            let (list, rest) = match raw.strip_prefix(MISSING) {
                Some(rest) => (&mut file.defaults, rest),
                // A default in a spelling this tool does not know would otherwise be skipped as a
                // comment, and its characters would get the wrong value.
                None if raw.starts_with('#') && raw.contains("@missing") => {
                    return Err(format!("{name}:{line}: a default in an unknown form"));
                }
                None => (&mut file.entries, raw),
            };
            let body = rest.split('#').next().unwrap_or_default().trim();
            if body.is_empty() && !raw.starts_with(MISSING) {
                continue;
            }
            list.push(entry(body, line).map_err(|why| format!("{name}:{line}: {why}"))?);
        }
        Ok(file)
    }

    /// The value of a property for every code point. With `property` given, only the lines whose
    /// first field is that name count, and the value is the second field. Without it the file
    /// holds one property, and the value is the only field. `value` turns the file's word into the
    /// caller's value.
    pub fn values<T: Copy>(
        &self,
        property: Option<&str>,
        value: impl Fn(&str) -> Option<T>,
    ) -> Result<Vec<T>, String> {
        let defaults = self.of(property, &self.defaults, &value)?;
        let mut rest = defaults.into_iter();
        let mut all = match rest.next() {
            Some((entry, default)) if covers_all(entry) => vec![default; CODE_POINTS],
            _ => {
                return Err(format!(
                    "{}: no default for every code point{}",
                    self.name,
                    of_property(property)
                ));
            }
        };
        for (entry, default) in rest {
            all[entry.range()].fill(default);
        }
        let mut stated = vec![false; CODE_POINTS];
        for (entry, value) in self.of(property, &self.entries, &value)? {
            self.state_once(&mut stated, entry)?;
            all[entry.range()].fill(value);
        }
        Ok(all)
    }

    /// Which code points have the yes-or-no property `property`. A name that no line holds is an
    /// error and not an empty set.
    pub fn holds(&self, property: &str) -> Result<Vec<bool>, String> {
        let mut all = vec![false; CODE_POINTS];
        let mut any = false;
        for entry in &self.entries {
            if entry.fields.len() == 1 && entry.fields[0] == property {
                self.state_once(&mut all, entry)?;
                any = true;
            }
        }
        if any {
            Ok(all)
        } else {
            Err(format!("{}: no line for {property}", self.name))
        }
    }

    /// The lines of `list` that speak of `property`, each with its value.
    fn of<'a, T>(
        &self,
        property: Option<&str>,
        list: &'a [Entry],
        value: &impl Fn(&str) -> Option<T>,
    ) -> Result<Vec<(&'a Entry, T)>, String> {
        let mut found = Vec::new();
        for entry in list {
            let word = match (property, entry.fields.as_slice()) {
                (None, [word]) => word,
                (Some(property), [name, word]) if name == property => word,
                (Some(property), [name, ..]) if name != property => continue,
                _ => {
                    return Err(format!(
                        "{}:{}: {} fields{}",
                        self.name,
                        entry.line,
                        entry.fields.len(),
                        of_property(property)
                    ));
                }
            };
            let value = value(word)
                .ok_or_else(|| format!("{}:{}: unknown value `{word}`", self.name, entry.line))?;
            found.push((entry, value));
        }
        Ok(found)
    }

    /// Marks the entry's code points as stated, or says which was stated before.
    fn state_once(&self, stated: &mut [bool], entry: &Entry) -> Result<(), String> {
        for (at, stated) in entry.range().zip(&mut stated[entry.range()]) {
            if *stated {
                return Err(format!(
                    "{}:{}: U+{at:04X} is stated twice",
                    self.name, entry.line
                ));
            }
            *stated = true;
        }
        Ok(())
    }
}

impl Entry {
    fn range(&self) -> std::ops::Range<usize> {
        // Both are at most U+10FFFF: `code_point` refuses anything else.
        self.first as usize..self.last as usize + 1
    }
}

fn covers_all(entry: &Entry) -> bool {
    entry.range() == (0..CODE_POINTS)
}

fn of_property(property: Option<&str>) -> String {
    property.map_or_else(String::new, |name| format!(" of {name}"))
}

fn entry(body: &str, line: usize) -> Result<Entry, String> {
    let mut fields = body.split(';').map(str::trim);
    let points = fields.next().unwrap_or_default();
    let (first, last) = match points.split_once("..") {
        Some((first, last)) => (code_point(first)?, code_point(last)?),
        None => (code_point(points)?, code_point(points)?),
    };
    if first > last {
        return Err(format!("the range `{points}` runs backwards"));
    }
    let fields: Vec<String> = fields.map(str::to_string).collect();
    if fields.is_empty() || fields.iter().any(String::is_empty) {
        return Err("a field is missing".to_string());
    }
    Ok(Entry {
        first,
        last,
        fields,
        line,
    })
}

/// The general category of every code point, by its two letters, from `UnicodeData.txt`: its third
/// field. A code point the file does not list is unassigned, `Cn`. A long range stands as two
/// lines, whose names end in `, First>` and `, Last>`.
pub fn general_categories(name: &str, bytes: &[u8]) -> Result<Vec<[u8; 2]>, String> {
    let text = str::from_utf8(bytes).map_err(|error| format!("{name}: {error}"))?;
    let mut all = vec![*b"Cn"; CODE_POINTS];
    let mut next = 0;
    let mut open: Option<(usize, [u8; 2])> = None;
    for (at, line) in text.lines().enumerate() {
        let wrong = |why: &str| format!("{name}:{}: {why}", at + 1);
        let mut fields = line.split(';');
        let (Some(point), Some(called), Some(category)) =
            (fields.next(), fields.next(), fields.next())
        else {
            return Err(wrong("fewer than three fields"));
        };
        let point = code_point(point).map_err(|why| wrong(&why))? as usize;
        let category: [u8; 2] = category
            .as_bytes()
            .try_into()
            .map_err(|_| wrong("the category is not two letters"))?;
        if point < next {
            return Err(wrong("not in the order of the code points"));
        }
        let first = match open.take() {
            Some((first, same)) if called.ends_with(", Last>") && same == category => first,
            Some(_) => return Err(wrong("a range without its last line")),
            None if called.ends_with(", Last>") => {
                return Err(wrong("a range without a first line"));
            }
            None => point,
        };
        if called.ends_with(", First>") {
            open = Some((point, category));
        } else {
            all[first..=point].fill(category);
        }
        next = point + 1;
    }
    if open.is_some() {
        return Err(format!("{name}: a range without its last line"));
    }
    Ok(all)
}

/// A code point as Unicode's files write it: four to six hexadecimal digits.
fn code_point(word: &str) -> Result<u32, String> {
    let digits = (4..=6).contains(&word.len()) && word.bytes().all(|b| b.is_ascii_hexdigit());
    u32::from_str_radix(word, 16)
        .ok()
        .filter(|point| digits && (*point as usize) < CODE_POINTS)
        .ok_or_else(|| format!("`{word}` is not a code point"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn number(word: &str) -> Option<u8> {
        match word {
            "None" => Some(0),
            "One" => Some(1),
            "Two" => Some(2),
            _ => None,
        }
    }

    fn read(text: &str) -> PropertyFile {
        PropertyFile::read("made-up.txt", text.as_bytes()).expect("a good file")
    }

    fn refused(text: &str) -> String {
        PropertyFile::read("made-up.txt", text.as_bytes())
            .and_then(|file| file.values(None, number))
            .unwrap_err()
    }

    #[test]
    fn lines_then_later_defaults_then_the_first_default() {
        let file = read(
            "# A comment.\n\
             # @missing: 0000..10FFFF; None\n\
             # @missing: 0100..01FF; Two\n\
             \n\
             0041          ; One # a letter\n\
             0110..0112    ; One\n",
        );
        let all = file.values(None, number).expect("values");
        assert_eq!(all.len(), CODE_POINTS);
        assert_eq!((all[0x40], all[0x41], all[0x42]), (0, 1, 0));
        assert_eq!(
            (all[0xFF], all[0x100], all[0x1FF], all[0x200]),
            (0, 2, 2, 0)
        );
        assert_eq!(
            (all[0x10F], all[0x110], all[0x112], all[0x113]),
            (2, 1, 1, 2)
        );
        assert_eq!(all[0x10_FFFF], 0);
    }

    #[test]
    fn a_file_with_several_properties_gives_the_one_asked_for() {
        let file = read(
            "# @missing: 0000..10FFFF; Kind; None\n\
             0041..0042 ; Loud\n\
             0042 ; Kind; Two\n",
        );
        let kind = file.values(Some("Kind"), number).expect("values");
        assert_eq!((kind[0x41], kind[0x42], kind[0x43]), (0, 2, 0));
        let loud = file.holds("Loud").expect("a set");
        assert_eq!(loud.iter().filter(|holds| **holds).count(), 2);
        assert!(loud[0x41] && loud[0x42]);
        assert!(
            file.holds("Quiet")
                .unwrap_err()
                .contains("no line for Quiet")
        );
    }

    #[test]
    fn categories_of_single_lines_and_of_ranges() {
        let text = "0041;LATIN CAPITAL LETTER A;Lu;0\n\
                    4E00;<CJK Ideograph, First>;Lo;0\n\
                    9FFF;<CJK Ideograph, Last>;Lo;0\n";
        let all = general_categories("made-up.txt", text.as_bytes()).expect("categories");
        assert_eq!((all[0x40], all[0x41], all[0x42]), (*b"Cn", *b"Lu", *b"Cn"));
        assert_eq!((all[0x4DFF], all[0x4E00]), (*b"Cn", *b"Lo"));
        assert_eq!(
            (all[0x7000], all[0x9FFF], all[0xA000]),
            (*b"Lo", *b"Lo", *b"Cn")
        );
    }

    #[test]
    fn broken_categories_are_refused_and_named() {
        const FIRST: &str = "4E00;<X, First>;Lo;0\n";
        for (text, why) in [
            ("0041;A\n".to_string(), ":1: fewer than three fields"),
            (
                "0041;A;L;0\n".to_string(),
                ":1: the category is not two letters",
            ),
            (
                "0042;B;Lu;0\n0041;A;Lu;0\n".to_string(),
                ":2: not in the order",
            ),
            (
                "0041;A;Lu;0\n0041;A;Lu;0\n".to_string(),
                ":2: not in the order",
            ),
            (FIRST.to_string(), "a range without its last line"),
            (
                format!("{FIRST}4E01;Y;Lo;0\n"),
                ":2: a range without its last line",
            ),
            (
                format!("{FIRST}4E09;<X, Last>;Lu;0\n"),
                ":2: a range without its last line",
            ),
            (
                "4E09;<X, Last>;Lo;0\n".to_string(),
                ":1: a range without a first line",
            ),
        ] {
            let error = general_categories("made-up.txt", text.as_bytes()).unwrap_err();
            assert!(error.contains(why), "{text:?}: {error}");
        }
    }

    #[test]
    fn what_it_does_not_know_is_refused_and_named() {
        const ALL: &str = "# @missing: 0000..10FFFF; None\n";
        for (text, why) in [
            (
                "0041 ; One\n".to_string(),
                "no default for every code point",
            ),
            (
                "# @missing: 0000..FFFF; None\n".to_string(),
                "no default for every code point",
            ),
            (
                "#  @missing: 0000..10FFFF; None\n".to_string(),
                ":1: a default in an unknown form",
            ),
            (format!("{ALL}0041 ; Three\n"), ":2: unknown value `Three`"),
            (format!("{ALL}0041\n"), ":2: a field is missing"),
            (format!("{ALL}0041 ;\n"), ":2: a field is missing"),
            (format!("{ALL}0041 ; One ; Two\n"), ":2: 2 fields"),
            (format!("{ALL}0042..0041 ; One\n"), "runs backwards"),
            (
                format!("{ALL}110000 ; One\n"),
                "`110000` is not a code point",
            ),
            (format!("{ALL}41 ; One\n"), "`41` is not a code point"),
            (format!("{ALL}+041 ; One\n"), "`+041` is not a code point"),
            (
                format!("{ALL}0041..0043 ; One\n0043 ; Two\n"),
                ":3: U+0043 is stated twice",
            ),
        ] {
            let error = refused(&text);
            assert!(error.contains(why), "{text:?}: {error}");
        }
    }
}
