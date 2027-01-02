//! What the try in QEMU's own window reads in texts (TASKS item 425): QEMU's own record of keys and clicks, how far the
//! system's record had come when a key was pressed, and how a start ended. On a control branch alone, never merged.
//!
//! The try itself runs on Windows alone ([`own_window`](super::own_window)). Its readings are here, so that every system
//! tests them.

use framekernel::bootproof::BEGINS;

use crate::package;

/// What QEMU wrote down: the keys at its keyboard, and the left button of whatever pointing device it uses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Written {
    pub(super) presses: usize,
    pub(super) releases: usize,
    pub(super) button_down: usize,
    pub(super) button_up: usize,
}

impl Written {
    /// The events that QEMU is told to write down, by its own names for them.
    pub(super) const EVENTS: [&str; 2] = ["ps2_keyboard_event", "input_event_btn"];

    /// Counts them in `text`, whose last line may have only begun.
    pub(super) fn of(text: &str) -> Written {
        let mut written = Written::default();
        let whole = text.rfind('\n').map_or("", |end| &text[..end]);
        for line in whole.lines() {
            let words: Vec<&str> = line
                .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .filter(|word| !word.is_empty())
                .collect();
            let down = words
                .windows(2)
                .find_map(|pair| (pair[0] == "down").then_some(pair[1]));
            let [key, button] = Written::EVENTS.map(|event| words.contains(&event));
            let count = match (key, button && words.contains(&"left"), down) {
                (true, false, Some("1")) => &mut written.presses,
                (true, false, Some("0")) => &mut written.releases,
                (false, true, Some("1")) => &mut written.button_down,
                (false, true, Some("0")) => &mut written.button_up,
                _ => continue,
            };
            *count += 1;
        }
        written
    }

    /// What came since `before`.
    pub(super) fn since(self, before: Written) -> Written {
        Written {
            presses: self.presses.saturating_sub(before.presses),
            releases: self.releases.saturating_sub(before.releases),
            button_down: self.button_down.saturating_sub(before.button_down),
            button_up: self.button_up.saturating_sub(before.button_up),
        }
    }

    /// Whether this is one click of the left button, and no key.
    pub(super) fn is_one_click(self) -> bool {
        self == Written {
            button_down: 1,
            button_up: 1,
            ..Written::default()
        }
    }
}

/// How far a start had come when a key was pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stage {
    /// No line of our loader yet.
    Firmware,
    /// The loader has written a line, and no check has begun.
    Loader,
    /// A check has begun.
    Checks,
}

impl Stage {
    pub(super) const ALL: [Stage; 3] = [Stage::Firmware, Stage::Loader, Stage::Checks];

    pub(super) fn of(record: &str) -> Stage {
        if record.lines().any(|line| line.starts_with(BEGINS)) {
            Stage::Checks
        } else if record
            .lines()
            .any(|line| line.starts_with(package::STOPS.loader_prefix))
        {
            Stage::Loader
        } else {
            Stage::Firmware
        }
    }

    pub(super) const fn name(self) -> &'static str {
        match self {
            Stage::Firmware => "before the first line of our loader",
            Stage::Loader => "between our loader's first line and the first check",
            Stage::Checks => "behind a \"begins: \" line",
        }
    }
}

/// Whether the first page is on the screen: it's drawn once the first checks have ended, and the next ones begin behind
/// that.
pub(super) fn first_page_is_there(record: &str) -> bool {
    record
        .lines()
        .filter(|line| line.starts_with(BEGINS))
        .count()
        > 1
}

/// The record's last line that says something, or that there is none.
pub(super) fn last_line(record: &str) -> &str {
    record
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("none yet")
}

/// The names of the keys that an order of a typed start presses together, in their order: `sendkey shift-h` has two.
pub(super) fn keys_of(order: &str) -> Option<Vec<&str>> {
    let keys: Vec<&str> = order.strip_prefix("sendkey ")?.split('-').collect();
    (!keys.iter().any(|key| key.is_empty())).then_some(keys)
}

/// Whether QEMU's title says that it holds the mouse: it then names the keys that let it go.
pub(super) fn holds_the_mouse(title: &str) -> bool {
    title.to_lowercase().contains("grab")
}

/// A start into which somebody pressed a key too early may end in two ways: as every start of ours, with its result, or with
/// status 1 and the start file's words on what happened. Which of the two it was, by `status` and by all that the start
/// file said. Whether its words are plain is for whoever reads them: the try prints them.
pub(super) fn end_of(status: Option<i32>, words: &str) -> Result<&'static str, String> {
    let result = words.contains("Its result:");
    match status {
        Some(0) if result => Ok("our normal start, with its result"),
        Some(1) if !words.trim().is_empty() => Ok("the start file's own words, with status 1"),
        _ => Err(format!(
            "it ended with {}, {} its result",
            status.map_or_else(
                || "no status".to_owned(),
                |status| format!("status {status}")
            ),
            if result { "and said" } else { "without" }
        )),
    }
}

/// The start file's last rows, `most` at most, without the empty ones.
pub(super) fn last_rows(words: &str, most: usize) -> Vec<&str> {
    let rows: Vec<&str> = words.lines().filter(|row| !row.trim().is_empty()).collect();
    rows[rows.len().saturating_sub(most)..].to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The keyboard's lines are as QEMU 11.2.0 wrote them on 2027-01-01. A click is counted by the left button alone, and a
    /// line that has only begun isn't counted.
    #[test]
    fn keys_and_clicks_are_counted_apart() {
        let key = |down: u8| {
            format!(
                "ps2_keyboard_event 0x106c19b08 lnx 30 down {down} modifier 0x0 modifiers 0x0 set 2 xlate 1\n"
            )
        };
        let button = |which: &str, down: u8| {
            format!("77@1767.5:input_event_btn con 0, button {which}, down {down}\n")
        };
        let text = [
            key(1),
            key(1),
            key(0),
            button("left", 1),
            button("left", 0),
            button("right", 1),
            "input_event_sync \n".to_owned(),
        ]
        .concat();
        let written = Written {
            presses: 2,
            releases: 1,
            button_down: 1,
            button_up: 1,
        };
        assert_eq!(Written::of(&text), written);
        assert_eq!(
            Written::of(&format!("{text}{}", key(1).trim_end())),
            written
        );
        assert_eq!(Written::of(""), Written::default());
        assert!(!written.is_one_click());
        assert!(
            written
                .since(Written::of(&text[..3 * key(1).len()]))
                .is_one_click()
        );
    }

    /// Each stage by the lines that its own words name, and the first page by the second run of checks.
    #[test]
    fn a_press_is_placed_by_the_record() {
        let loader = format!("{}UEFI loader\n", package::STOPS.loader_prefix);
        let first = format!("{loader}{BEGINS}one\n");
        let second = format!("{first}one has ended\n{BEGINS}two\n");
        for (record, stage, page) in [
            ("", Stage::Firmware, false),
            ("BdsDxe: loading\n", Stage::Firmware, false),
            (loader.as_str(), Stage::Loader, false),
            (first.as_str(), Stage::Checks, false),
            (second.as_str(), Stage::Checks, true),
        ] {
            assert_eq!(Stage::of(record), stage, "{record:?}");
            assert_eq!(first_page_is_there(record), page, "{record:?}");
        }
        assert_eq!(last_line(""), "none yet");
        assert_eq!(last_line("a\nb\n \n"), "b");
        let names: Vec<&str> = Stage::ALL.iter().map(|stage| stage.name()).collect();
        assert!(names[0] != names[1] && names[1] != names[2] && names[0] != names[2]);
    }

    /// The names of a typed start's own orders, and none of another order.
    #[test]
    fn an_order_s_keys_are_named() {
        assert_eq!(keys_of("sendkey shift-h"), Some(vec!["shift", "h"]));
        assert_eq!(keys_of("sendkey a"), Some(vec!["a"]));
        for other in ["sendkey ", "sendkey a-", "info mice", ""] {
            assert_eq!(keys_of(other), None, "{other:?}");
        }
    }

    #[test]
    fn a_title_that_names_the_way_out_holds_the_mouse() {
        assert!(holds_the_mouse("QEMU - Press Ctrl+Alt+G to release grab"));
        assert!(!holds_the_mouse("QEMU"));
    }

    /// The two ends that are allowed, and three that aren't: a good status without a result, status 1 without a word, and no
    /// status at all.
    #[test]
    fn the_two_ends_are_told_from_any_other() {
        let good = "Its result: all is well\n";
        assert!(end_of(Some(0), good).is_ok_and(|end| end.starts_with("our normal start")));
        assert!(
            end_of(Some(1), "There is no result.\n").is_ok_and(|end| end.ends_with("status 1"))
        );
        for (status, words) in [(Some(0), "no more\n"), (Some(1), " \n"), (None, good)] {
            assert!(end_of(status, words).is_err(), "{status:?} {words:?}");
        }
        assert_eq!(last_rows("a\n\nb\nc\n", 2), ["b", "c"]);
        assert_eq!(last_rows("a\n", 2), ["a"]);
    }
}
