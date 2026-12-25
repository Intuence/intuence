//! The cases of the test that types Ctrl+C at the listener (TASKS items 400 and 416), and how each is read. Nothing here
//! starts anything or is Windows's own, so it is built on every system: `tests/ctrl_c_judging.rs` holds it to its table
//! on any host, and `tests/ctrl_c.rs` uses it on Windows.
//!
//! "Not ready", a listener that could not set itself up, and a Ctrl+C typed too late to count are each a STOP: none of
//! them is "Ctrl+C came", and none is "none did".

use std::time::Duration;

// The listener's own words, so that the judging can't look for others than the listener writes.
#[path = "../../src/listener_words.rs"]
pub(crate) mod words;

/// A STOP, or a fault of the test's own, is an error that says which it is.
pub(crate) type Result<T = ()> = std::result::Result<T, String>;

/// The listener's name in the test's own folder.
pub(crate) const LISTENER: &str = "ctrl-c-listener.exe";

/// How long the listener listens, at the least, from the moment its ready line is written.
const LISTENS: Duration = Duration::from_secs(words::LISTENS_SECONDS);

/// "None" counts only if the listener went on for at least this long after Ctrl+C was typed.
pub(crate) const COUNTS_FROM: Duration = Duration::from_secs(5);

/// One start of the listener.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Case {
    pub(crate) name: &'static str,
    /// What the listener is told to do about Ctrl+C before it listens.
    pub(crate) how: &'static str,
    /// Whether Ctrl+C is typed once it listens.
    pub(crate) typed: bool,
    /// Whether `cmd.exe` runs a batch file that starts it, as it runs `start.cmd`.
    pub(crate) through_cmd: bool,
    /// What the case is for, as the log says it.
    pub(crate) what: &'static str,
}

/// The first four cases, which change nothing in the process that starts them.
pub(crate) const FIRST: [Case; 4] = [
    Case {
        name: "L0",
        how: words::AS_STARTED,
        typed: false,
        through_cmd: false,
        what: "nothing is typed, so it must say none",
    },
    Case {
        name: "L1",
        how: words::AS_STARTED,
        typed: true,
        through_cmd: false,
        what: "Ctrl+C is typed: does it reach a child that this test's process starts?",
    },
    Case {
        name: "L2",
        how: words::TURNED_ON,
        typed: true,
        through_cmd: false,
        what: "as L1, and the listener first turns Ctrl+C on for itself",
    },
    Case {
        name: "L3",
        how: words::IGNORED,
        typed: true,
        through_cmd: false,
        what: "as L1, and the listener first makes itself ignore Ctrl+C, so it should say none",
    },
];

/// As L1, once the test's process has turned Ctrl+C on for itself, which its children inherit.
pub(crate) const L4: Case = Case {
    name: "L4",
    how: words::AS_STARTED,
    typed: true,
    through_cmd: false,
    what: "as L1, after this test's process turned Ctrl+C on for itself and its children",
};

/// The same chain as the package's start file.
pub(crate) const L5: Case = Case {
    name: "L5",
    how: words::AS_STARTED,
    typed: true,
    through_cmd: true,
    what: "cmd.exe runs a batch file that starts the listener, in the state the cases before it left",
};

/// What one case showed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Came {
    /// The listener says a Ctrl+C reached it.
    Printed,
    /// It says none did in its time.
    Nothing,
}

/// What follows the first four cases.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Next {
    /// Ctrl+C reaches a child only once it is turned on: the test's process turns it on for itself, then L4 and L5.
    TurnOnFirst,
    /// Ctrl+C reaches a child as it is: L5 alone.
    AsItIs,
    /// No other case runs, and why.
    Stop(&'static str),
}

/// Reads L0 to L3. Every combination has its row.
pub(crate) fn reading(first: [Came; 4]) -> Next {
    match first {
        [Came::Printed, _, _, _] => {
            Next::Stop("L0 says a Ctrl+C came, and none was typed: the test itself is wrong")
        }
        [_, _, _, Came::Printed] => Next::Stop(
            "L3 says a Ctrl+C came while it ignored them: the test itself is wrong, or Windows calls a handler even then",
        ),
        [Came::Nothing, Came::Nothing, Came::Nothing, Came::Nothing] => Next::Stop(
            "no case received Ctrl+C, so ignoring it is not the cause, or not the only one",
        ),
        [Came::Nothing, Came::Nothing, Came::Printed, Came::Nothing] => Next::TurnOnFirst,
        [Came::Nothing, Came::Printed, Came::Printed, Came::Nothing] => Next::AsItIs,
        [Came::Nothing, Came::Printed, Came::Nothing, Came::Nothing] => {
            Next::Stop("L1 received Ctrl+C and L2 did not, which nothing explains")
        }
    }
}

/// Whether Ctrl+C reached the listener in each of `last`, the cases that followed the first four. If not, the package's
/// own starts under Ctrl+C can't be read, since the console passes nothing on.
pub(crate) fn heard_in_each(last: &[(&str, Came)]) -> Result {
    let silent: Vec<&str> = last
        .iter()
        .filter(|(_, came)| *came == Came::Nothing)
        .map(|(name, _)| *name)
        .collect();
    if last.is_empty() || !silent.is_empty() {
        return Err(format!(
            "the package's starts under Ctrl+C can't be read here, since it did not reach the listener in {}",
            if silent.is_empty() {
                "any case".to_owned()
            } else {
                silent.join(" and ")
            }
        ));
    }
    Ok(())
}

/// The first line of the listener's file that begins with `what`.
fn line_of<'a>(said: &'a str, what: &str) -> Option<&'a str> {
    said.lines().find(|line| {
        line.strip_prefix(words::FRONT)
            .is_some_and(|rest| rest.starts_with(what))
    })
}

/// Whether the listener has said, on a line of its own, that it is ready.
pub(crate) fn is_ready(said: &str) -> bool {
    said.lines()
        .any(|line| line.strip_prefix(words::FRONT) == Some(words::READY))
}

/// Whether the listener has said how it ended: a Ctrl+C came, none did, or it could not set itself up.
pub(crate) fn has_ended(said: &str) -> bool {
    [words::CAME, words::NONE, words::FAULT]
        .into_iter()
        .any(|what| line_of(said, what).is_some())
}

/// The least time for which the listener can have gone on listening after Ctrl+C was typed.
///
/// `without` is when the last look began that did not find it ready, so it became ready after that, and it listens for
/// [`LISTENS`] from then. `typed` is when the typing had ended. Both are the starter's own clock, and wherever the
/// starter is held up, this only gets shorter. So a Ctrl+C that was typed late can't pass for one typed in time.
pub(crate) fn listened_on(without: Duration, typed: Duration) -> Duration {
    (without + LISTENS).saturating_sub(typed)
}

/// Judges a case by the listener's own file, by its exit code where the listener is the process that was started, and
/// by how long it must have listened after the typing (`None`: nothing was typed). Where `cmd.exe` was started, the code
/// may be its own, so it is left out. An error is a STOP.
pub(crate) fn judge(
    case: &Case,
    said: &str,
    code: Option<u32>,
    listened_on: Option<Duration>,
) -> Result<Came> {
    let name = case.name;
    let fault = line_of(said, words::FAULT);
    if fault.is_some() || (!case.through_cmd && code == Some(u32::from(words::EXIT_FAULT))) {
        return Err(format!(
            "{name}: the listener could not set itself up: {}",
            fault.unwrap_or("it wrote no line about it")
        ));
    }
    if !is_ready(said) {
        return Err(format!(
            "{name}: not ready: the listener never said it was, with the exit code {code:?}"
        ));
    }
    let (came, wanted) = match (line_of(said, words::CAME), line_of(said, words::NONE)) {
        (Some(_), None) => (Came::Printed, words::EXIT_CAME),
        (None, Some(_)) => (Came::Nothing, words::EXIT_NONE),
        (None, None) => {
            return Err(format!(
                "{name}: the listener was ready and never said how it ended, with the exit code {code:?}"
            ));
        }
        (Some(_), Some(_)) => {
            return Err(format!(
                "{name}: the listener said both that Ctrl+C came and that none did"
            ));
        }
    };
    if !case.through_cmd && code != Some(u32::from(wanted)) {
        return Err(format!(
            "{name}: the listener's file says {came:?}, which is the exit code {wanted}, and it ended with {code:?}"
        ));
    }
    if case.typed {
        let Some(listened_on) = listened_on else {
            return Err(format!(
                "{name}: the listener ended before it was seen to listen, so no Ctrl+C was typed"
            ));
        };
        if came == Came::Nothing && listened_on < COUNTS_FROM {
            return Err(format!(
                "{name}: typed too late to count: the listener may have listened for only {} ms after it",
                listened_on.as_millis()
            ));
        }
    }
    Ok(came)
}

/// The batch file of a case that goes through `cmd.exe`. It stands beside the listener, and names both files by its own
/// folder, so no path of this computer's is in it.
pub(crate) fn batch_file(case: &Case) -> String {
    format!(
        "@echo off\r\n\"%~dp0{LISTENER}\" {} \"%~dp0{}.txt\"\r\nexit %errorlevel%\r\n",
        case.how, case.name
    )
}

/// How many of a pseudo console's bytes go on one line of the log.
pub(crate) const PIECE: usize = 2048;

/// All of `bytes`, escaped, in pieces of at most [`PIECE`], each with the place of its first byte.
pub(crate) fn pieces(bytes: &[u8]) -> Vec<String> {
    bytes
        .chunks(PIECE)
        .enumerate()
        .map(|(at, piece)| format!("from byte {}: \"{}\"", at * PIECE, piece.escape_ascii()))
        .collect()
}
