//! What is asked of every start of a run, in one row at the run's end (TASKS items 425 and 444).
//!
//! Most starts have rows of their own on something else. So a fault in what every start has to show could stand in one of
//! them and nobody would be told. Each start comes here with what was seen of it, and the row passes only if every one
//! that was asked did. A start that isn't asked is named with the reason. So none is left out in silence.

use crate::report::Outcome;

/// Why a start isn't asked: it was refused, or ended or stopped before its checks did.
pub const EARLY: &str = "it did not come to the end of its checks";
/// Why a start isn't asked: its screen is too small or too large for the pages (D9).
pub const NO_PAGES: &str = "its screen shows no pages";
/// Why a start isn't asked what stands in place of its last page: the program that comes before that page did not start.
pub const NO_PROGRAM: &str = "its typing program did not start";

/// One question, and what each start of the run gave for it.
#[derive(Debug, Default)]
pub struct Asked {
    starts: Vec<(String, Outcome, String)>,
    others: Vec<(String, &'static str)>,
}

impl Asked {
    /// Keeps what the start `label` gave.
    pub fn add(&mut self, label: &str, (outcome, words): (Outcome, String)) {
        self.starts.push((label.to_owned(), outcome, words));
    }

    /// Keeps that the start `label` isn't asked, and `why`.
    pub fn leave_out(&mut self, label: &str, why: &'static str) {
        self.others.push((label.to_owned(), why));
    }

    /// The row of all starts, or nothing if none was asked. `right` says what each of them showed.
    #[must_use]
    pub fn row(&self, right: &str) -> Option<(Outcome, String)> {
        let wrong: Vec<&(String, Outcome, String)> = self
            .starts
            .iter()
            .filter(|(_, outcome, _)| *outcome != Outcome::Passed)
            .collect();
        let asked = self.starts.len();
        let (outcome, mut words) = match (asked, wrong.as_slice()) {
            (0, _) => return None,
            (_, []) => (
                Outcome::Passed,
                format!("{right}, in each of {asked} start(s)"),
            ),
            (_, wrong) => {
                let failed = wrong
                    .iter()
                    .any(|(_, outcome, _)| *outcome == Outcome::Failed);
                let each: Vec<String> = wrong
                    .iter()
                    .map(|(label, _, words)| format!("{label}: {words}"))
                    .collect();
                (
                    if failed {
                        Outcome::Failed
                    } else {
                        Outcome::NotRun
                    },
                    format!(
                        "not so in {} of {asked} start(s): {}",
                        wrong.len(),
                        each.join(" | ")
                    ),
                )
            }
        };
        for why in [EARLY, NO_PAGES, NO_PROGRAM] {
            let labels: Vec<&str> = self
                .others
                .iter()
                .filter(|(_, its)| *its == why)
                .map(|(label, _)| label.as_str())
                .collect();
            if !labels.is_empty() {
                words += &format!("; not asked of {}, since {why}", labels.join(", "));
            }
        }
        Some((outcome, words))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The row of starts a, b and so on with these outcomes.
    fn row(outcomes: &[Outcome]) -> Option<(Outcome, String)> {
        let mut asked = Asked::default();
        for (outcome, label) in outcomes.iter().zip(["a", "b", "c"]) {
            asked.add(label, (*outcome, format!("words of {label}")));
        }
        asked.row("all is there")
    }

    #[test]
    fn a_row_passes_only_if_every_start_did() {
        use Outcome::{Failed, NotRun, Passed};
        let (outcome, words) = row(&[Passed, Passed, Passed]).unwrap();
        assert_eq!(outcome, Passed);
        assert_eq!(words, "all is there, in each of 3 start(s)");
        for (outcomes, wanted, says) in [
            (
                [Passed, Failed, Passed],
                Failed,
                "in 1 of 3 start(s): b: words of b",
            ),
            (
                [Passed, Passed, NotRun],
                NotRun,
                "in 1 of 3 start(s): c: words of c",
            ),
            (
                [NotRun, Passed, Failed],
                Failed,
                "in 2 of 3 start(s): a: words of a | c: words of c",
            ),
        ] {
            let (outcome, words) = row(&outcomes).unwrap();
            assert_eq!(outcome, wanted, "{words}");
            assert_eq!(words, format!("not so {says}"));
        }
        assert_eq!(row(&[]), None);
    }

    #[test]
    fn a_start_that_is_not_asked_is_named() {
        let mut asked = Asked::default();
        asked.leave_out("refused", EARLY);
        assert_eq!(asked.row("all is there"), None);
        asked.add("a", (Outcome::Passed, String::new()));
        asked.leave_out("small", NO_PAGES);
        asked.leave_out("closed", EARLY);
        let (outcome, words) = asked.row("all is there").unwrap();
        assert_eq!(outcome, Outcome::Passed);
        assert_eq!(
            words,
            "all is there, in each of 1 start(s); not asked of refused, closed, since it did not come to the end of its checks; not asked of small, since its screen shows no pages"
        );
    }
}
