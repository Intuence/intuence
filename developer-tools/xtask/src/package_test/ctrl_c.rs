//! `cargo xtask package-ctrl-c`: on Windows, a typed Ctrl+C ends a start of the package (TASKS items 415 and 416).
//!
//! It makes seven starts without a window ([`CASES`]), each in a pseudo console of its own. It types Ctrl+C there and
//! answers the question that `cmd.exe` then asks, as a person does. A start must end in its time, say its own rows and
//! nothing untrue, and leave nothing running.
//!
//! **It is a command of its own, because it changes its whole process.** The shell that starts it may have had Ctrl+C
//! ignored, and a child inherits that. So it turns Ctrl+C on, once, after every folder is made and before the first
//! start (LC4 and LC5). That can't be undone, and each later start of `package-test` would inherit it.
//!
//! **It ends no process,** by its name or by its number (LC6 and LC7). On every path it closes its own console, which
//! ends what is in it. Then it looks again and names what is left. If something is left, or that can't be told, it
//! makes no other start (LC8).
//!
//! LC1 to LC9 are the Chief Security Architect's rules for this command, of 2026-12-22, with an addition to LC1 of
//! 2026-12-23. They are in TASKS item 416's entry.
//!
//! Every line that it prints is made by [`line_of`]. Of a process it prints the program's name and the number. On Windows
//! it knows no more of one either: the list that xtask takes there has no command lines.

use std::time::Duration;

use super::{LOG, RUN_FOLDER, Result, image, is_qemu, package, quiet_record};

/// What each line that the command prints begins with.
const PREFIX: &str = "xtask: package-ctrl-c: ";

/// The start file that all of this is about, on whichever system its text is tested.
const START: &str = "start.cmd";

/// What `cmd.exe`'s question has in it, whatever its other words are. A Windows that asks with other letters than Y and
/// N is not understood here, and its starts are red (LC3).
const QUESTION: &str = "(Y/N)?";

/// What stands directly before [`QUESTION`] in the start file's own row about it.
const OUR_WORDS: &str = "\"Terminate batch job ";

/// How long a [`QUESTION`] has to stand with no character after it before it is answered as one, from the moment its
/// question mark came. It decides when a key is typed, and never whether a start is green ([`wrong_keys`]).
const SILENCE: Duration = Duration::from_secs(1);

/// From Ctrl+C to the first answer at the earliest. A person takes that long too.
const FIRST_ANSWER: Duration = Duration::from_secs(2);

/// The least time between two answers.
const APART: Duration = Duration::from_secs(1);

/// How long after Ctrl+C a question has to come.
const QUESTION_WITHIN: Duration = Duration::from_secs(30);

/// How long everything of a start may take to be gone, once it has ended and once its console is closed.
const GONE_WITHIN: Duration = Duration::from_secs(5);

/// S3: from `run\asked` to the look for QEMU. One that did hear "quit" has ended by then.
const LOOK_AFTER_ASKED: Duration = Duration::from_secs(3);

/// S3: the bound of the record's quiet, in seconds, in place of the start file's own.
const QUIET: u64 = 10;

/// S4: from QEMU's beginning to Ctrl+C. The start file's 15 looks for the number file are over by then, also on a busy
/// computer, and its bound of quiet is still far off.
const RUNS_FOR: Duration = Duration::from_secs(45);

/// S4: where QEMU writes its number and its record in place of the start file's own names, in `run`.
const OTHER_NUMBER: &str = "number-416.txt";
const OTHER_RECORD: &str = "serial-416.txt";

/// S4: the program that runs a start file, and how many of it run while QEMU and both halves of the start do: the
/// start's own, and one for each half. QEMU beneath the start shows the machine's half, which started it. So the
/// third is the watching half. The start file starts no other one while QEMU runs.
const SHELL: &str = "cmd.exe";
const SHELLS: usize = 3;

/// S5 to S7: the watching half's own file in `run`, which it has open for as long as it lasts (TASKS item 415).
const WATCHING: &str = "watching";

/// S5 to S7: the file that the machine's half makes in `run` before it waits, and for how many seconds it then waits
/// before QEMU's line. In S5 and S6 Ctrl+C ends that wait, so it is long: the list of the processes is made before.
const WAITS: &str = "waits-415.txt";
const WAIT_FOR_CTRL_C: u64 = 15;
const WAIT_ALONE: u64 = 5;

/// S5 to S7: what an earlier start can have left in `run`, which the start file has to remove first.
const EARLIER: [&str; 3] = [WATCHING, "asked", "asked-2"];

/// S6: after how many looks without a QEMU that has begun the watching half leaves, in place of the start file's own 30.
const UNBEGUN: u64 = 10;

const STOPPED: &str = "Stopped.";
const UNFINISHED: &str = "It had not finished. Its record, ";
const UNRECORDED: &str = "It had not finished, and had written no record yet.";
const NOTHING_NEW: &str = "nothing new came in its";
const LAST_LINE: &str = "The last line it wrote there was:";
const RESULT: &str = "Its result:";
const DID_NOT_QUIT: &str = "QEMU did not quit";

/// The two rows that are never true where a person ended the start.
const UNTRUE: [&str; 2] = [
    "QEMU stopped with an error",
    "QEMU did not quit, and the start file could not make it quit. Press Ctrl+C.",
];

/// The start file's rows whose places are printed.
const ROWS: [&str; 9] = [
    STOPPED,
    UNFINISHED,
    UNRECORDED,
    NOTHING_NEW,
    LAST_LINE,
    RESULT,
    DID_NOT_QUIT,
    UNTRUE[0],
    UNTRUE[1],
];

/// What a start with planted changes is red with where it was not in the state that it is for.
const NO_PLANT: &str = "the plant did not take effect";

/// A process: its number, and what `system::commands` gives of it, which on Windows is its program's name.
type Program = (u32, String);

/// When a start is given its Ctrl+C.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Moment {
    /// The record has the kernel's first line.
    KernelBegan,
    /// The start file asked its QEMU to quit [`LOOK_AFTER_ASKED`] ago, and QEMU did not hear it.
    QuitWasAsked,
    /// QEMU has run for [`RUNS_FOR`], and the start file never saw its number file.
    NumberUnseen,
    /// The machine's half waits before QEMU's line, and the watching half's file was looked at ([`Before::held`]).
    BeforeQemu,
    /// The same wait went by, and then the record has the kernel's first line.
    KernelBeganLate,
}

impl Moment {
    /// Whether it has come `now`, by the times of `before`; `recorded` is whether the record has the kernel's line.
    fn has_come(self, now: Duration, before: &Before, recorded: bool) -> bool {
        let since = |at: Option<Duration>, wait: Duration| at.is_some_and(|at| now >= at + wait);
        match self {
            Moment::KernelBegan | Moment::KernelBeganLate => recorded,
            Moment::QuitWasAsked => since(before.asked, LOOK_AFTER_ASKED),
            Moment::NumberUnseen => since(before.said, RUNS_FOR),
            Moment::BeforeQemu => before.held.is_some(),
        }
    }

    /// For how many seconds the machine's half waits before QEMU's line, where that is planted.
    fn waits(self) -> Option<u64> {
        match self {
            Moment::BeforeQemu => Some(WAIT_FOR_CTRL_C),
            Moment::KernelBeganLate => Some(WAIT_ALONE),
            Moment::KernelBegan | Moment::QuitWasAsked | Moment::NumberUnseen => None,
        }
    }
}

/// One start: what is changed for it, when Ctrl+C is typed, what is answered, and what must come of it.
#[derive(Debug)]
struct Case {
    name: &'static str,
    what: &'static str,
    moment: Moment,
    /// The letter that each question is answered with.
    answer: char,
    /// From the first answer to the start's end, at most.
    ends_within: Duration,
    /// Its status. Where there is none, the status is printed and not judged.
    status: Option<u32>,
    /// What it must say after Ctrl+C, in this order.
    rows: &'static [&'static str],
    /// What it must not say at all, beside [`UNTRUE`].
    never: &'static [&'static str],
    /// The files that must not be in `run` afterwards.
    no_files: &'static [&'static str],
    /// Whether QEMU has to start. If not, it must not at any time.
    qemu: bool,
}

/// What the start file leaves in `run` where a quiet record, a last line or a QEMU that did not quit ended the start.
const NOT_ENDED_BY_THEM: &[&str] = &["quiet", "asked", "asked-2", "ended-nothing"];

/// The starts, in their order.
const CASES: [Case; 7] = [
    Case {
        name: "S1",
        what: "Ctrl+C while the system starts, answered with N",
        moment: Moment::KernelBegan,
        answer: 'N',
        ends_within: Duration::from_secs(30),
        status: Some(130),
        rows: &[STOPPED, UNFINISHED],
        never: &[RESULT],
        no_files: NOT_ENDED_BY_THEM,
        qemu: true,
    },
    // The start file's own row tells a person to answer so. What `cmd.exe` then leaves unsaid is Windows' to choose.
    Case {
        name: "S2",
        what: "the same, answered with Y, as the start file recommends",
        moment: Moment::KernelBegan,
        answer: 'Y',
        ends_within: Duration::from_secs(30),
        status: None,
        rows: &[],
        never: &[],
        no_files: &[],
        qemu: true,
    },
    Case {
        name: "S3",
        what: "Ctrl+C just after the start file asked QEMU to quit, answered with N",
        moment: Moment::QuitWasAsked,
        answer: 'N',
        ends_within: Duration::from_secs(10),
        status: Some(1),
        rows: &[NOTHING_NEW, LAST_LINE],
        never: &[RESULT, STOPPED, DID_NOT_QUIT],
        no_files: &["ended-nothing", "made-quit"],
        qemu: true,
    },
    Case {
        name: "S4",
        what: "Ctrl+C where the start file never saw QEMU's number file, answered with N",
        moment: Moment::NumberUnseen,
        answer: 'N',
        ends_within: Duration::from_secs(30),
        status: Some(130),
        rows: &[STOPPED, UNRECORDED],
        never: &[RESULT],
        no_files: NOT_ENDED_BY_THEM,
        qemu: true,
    },
    // In these three the machine's half waits before QEMU's line (TASKS item 415). In S5 and S6 Ctrl+C comes in that wait,
    // and no QEMU may start after it. S7 is the opposite: nothing comes in the wait, and QEMU has to start. So it shows
    // that the watching half does have its file open. Without that, S5 and S6 could be green for the wrong reason.
    Case {
        name: "S5",
        what: "Ctrl+C before QEMU's line, answered with Y, as the start file recommends",
        moment: Moment::BeforeQemu,
        answer: 'Y',
        ends_within: Duration::from_secs(30),
        status: None,
        rows: &[],
        never: &[RESULT],
        no_files: NOT_ENDED_BY_THEM,
        qemu: false,
    },
    Case {
        name: "S6",
        what: "the same, answered with N",
        moment: Moment::BeforeQemu,
        answer: 'N',
        ends_within: Duration::from_secs(30),
        status: Some(130),
        rows: &[STOPPED, UNRECORDED],
        never: &[RESULT],
        no_files: NOT_ENDED_BY_THEM,
        qemu: false,
    },
    Case {
        name: "S7",
        what: "QEMU's line comes late, with no Ctrl+C before it, and then the same as S1",
        moment: Moment::KernelBeganLate,
        answer: 'N',
        ends_within: Duration::from_secs(30),
        status: Some(130),
        rows: &[STOPPED, UNFINISHED],
        never: &[RESULT],
        no_files: NOT_ENDED_BY_THEM,
        qemu: true,
    },
];

impl Case {
    /// What is changed in the unpacked start file, in the form that `Tester::change_start_file` takes.
    fn changes(&self) -> Vec<(String, String)> {
        let mut changes = match self.moment {
            Moment::KernelBegan | Moment::KernelBeganLate => Vec::new(),
            // After Y the watching half ends at once, and counts nothing.
            Moment::BeforeQemu if self.answer == 'Y' => Vec::new(),
            Moment::BeforeQemu => vec![(
                "if %unbegun% geq 30 ".into(),
                format!("if %unbegun% geq {UNBEGUN} "),
            )],
            Moment::QuitWasAsked => quiet_record(START, QUIET)
                .into_iter()
                .map(|(from, to)| (from, to.replace("-monitor stdio", "-monitor none")))
                .collect(),
            Moment::NumberUnseen => vec![(
                format!("-pidfile {RUN_FOLDER}\\qemu.pid -monitor stdio -serial file:{LOG}"),
                format!(
                    "-pidfile {RUN_FOLDER}\\{OTHER_NUMBER} -monitor stdio -serial file:{RUN_FOLDER}\\{OTHER_RECORD}"
                ),
            )],
        };
        if let Some(seconds) = self.moment.waits() {
            // `ping` waits a second between each two of its calls.
            let calls = seconds + 1;
            changes.push((
                "\r\n:the_machine\r\n".into(),
                format!(
                    "\r\n:the_machine\r\n(echo waits)>{RUN_FOLDER}\\{WAITS}\r\n\"%system%\\ping.exe\" -n {calls} 127.0.0.1 >nul\r\n"
                ),
            ));
        }
        changes
    }

    /// The files of an earlier start that are in `run` before this one.
    fn earlier(&self) -> &'static [&'static str] {
        if self.moment.waits().is_some() {
            &EARLIER
        } else {
            &[]
        }
    }

    /// The record that is there before the start, where the start reads one of the command's own.
    fn record(&self) -> Option<String> {
        let stops = package::STOPS;
        (self.moment == Moment::QuitWasAsked).then(|| {
            format!(
                "{}firmware\r\n{}this record is package-ctrl-c's own\r\n",
                stops.loader_prefix, stops.kernel_prefix
            )
        })
    }

    /// What the log says of a start that is in the state its case is for, directly before Ctrl+C is typed. An error
    /// where it is not: then Ctrl+C is not typed, and the start is red with it.
    fn ready(&self, before: &Before) -> Result<String> {
        let qemu = before.running.iter().find(|(_, name)| is_qemu(name));
        let qemu = qemu.map(|(pid, _)| *pid);
        match self.moment {
            Moment::KernelBegan => {
                let qemu = qemu.ok_or("no QEMU ran beneath it directly before Ctrl+C")?;
                Ok(format!(
                    "QEMU {qemu} runs, and its record has the kernel's first line; {RUN_FOLDER}\\qemu-said.txt came {}",
                    at(before.said)
                ))
            }
            Moment::KernelBeganLate => {
                let qemu = qemu.ok_or("no QEMU ran beneath it directly before Ctrl+C")?;
                let shells = before.shells()?;
                Ok(format!(
                    "QEMU {qemu} and {shells} {SHELL} run, so both halves do, and its record has the kernel's first line; {}",
                    before.the_wait()
                ))
            }
            Moment::BeforeQemu => {
                let shells = before.shells()?;
                let state = format!(
                    "{shells} {SHELL} run, so both halves do; {}",
                    before.the_wait()
                );
                if qemu.is_some() || before.said.is_some() {
                    return Err(format!(
                        "{NO_PLANT}: QEMU's line was no longer to come: {state}"
                    ));
                }
                Ok(state)
            }
            Moment::QuitWasAsked => {
                let times = format!(
                    "QEMU's number file came {}, {RUN_FOLDER}\\asked {}, and the look for QEMU began {}",
                    at(before.number),
                    at(before.asked),
                    at(Some(before.looked))
                );
                let in_order = before
                    .number
                    .zip(before.asked)
                    .is_some_and(|(number, asked)| number < asked);
                if !in_order {
                    return Err(format!(
                        "the number file had not come before {RUN_FOLDER}\\asked: {times}"
                    ));
                }
                match qemu {
                    Some(qemu) => Ok(format!(
                        "QEMU {qemu} still runs, so it did not hear \"quit\": {times}"
                    )),
                    None => Err(format!(
                        "{NO_PLANT}: no QEMU runs any more, as if it had heard \"quit\": {times}"
                    )),
                }
            }
            Moment::NumberUnseen => {
                let qemu = qemu.ok_or("no QEMU ran beneath it directly before Ctrl+C")?;
                let shells = before.shells()?;
                let state = format!(
                    "QEMU {qemu} and {shells} {SHELL} run, so both halves do; {RUN_FOLDER}\\{OTHER_NUMBER} has {}; {RUN_FOLDER}\\qemu.pid came {}; {RUN_FOLDER}\\{OTHER_RECORD} has {}; {LOG} has {}",
                    before
                        .other_number
                        .map_or_else(|| "no number".into(), |number| number.to_string()),
                    at(before.number),
                    bytes(before.other_record),
                    bytes(before.record)
                );
                let planted = before.other_number == Some(qemu)
                    && before.number.is_none()
                    && before.other_record.is_some()
                    && before.record.is_none();
                if planted {
                    Ok(state)
                } else {
                    Err(format!("{NO_PLANT}: {state}"))
                }
            }
        }
    }

    /// What to do `after` Ctrl+C, with every place that `places` found and the `replies` that were given. An answer
    /// belongs to its place, and a place gets one at most. If the answers were only counted, one that a row of our own
    /// got would leave a true question without one.
    ///
    /// The processes are listed once, as soon as there is a question, and `listed` says that this was done. It can take
    /// seconds, and the mark of our own row can come in that time. So no key goes by places that were read before it.
    fn step(&self, after: Duration, places: &[Place], replies: &[Reply], listed: bool) -> Step {
        let (earliest, latest) = match (replies.first(), replies.last()) {
            (Some(first), Some(last)) => (last.after + APART, first.after + self.ends_within),
            _ => (FIRST_ANSWER, QUESTION_WITHIN),
        };
        let answered = |place: &Place| replies.iter().any(|reply| reply.place == place.byte);
        let next = places
            .iter()
            .find(|place| place.is_question() && !answered(place));
        // A first question that is there gets its answer, also where the list took the rest of its time, and also
        // where it came while the list was made. Then it can have come after the 30 s.
        if after >= latest && (next.is_none() || !replies.is_empty()) {
            return Step::GiveUp;
        }
        match next {
            Some(_) if !listed => Step::List,
            Some(question) if after >= earliest => Step::Answer(*question),
            _ => Step::Wait,
        }
    }
}

/// What to do next with a start that was given its Ctrl+C.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Wait,
    /// The processes are listed now, and then the places are read again.
    List,
    /// This question gets its answer now.
    Answer(Place),
    /// One of its bounds is over.
    GiveUp,
}

/// What a start showed before its Ctrl+C. Each time is from the start's beginning.
#[derive(Debug, Default)]
struct Before {
    /// When QEMU's number file, `run\asked` and the file of QEMU's errors were first there.
    number: Option<Duration>,
    asked: Option<Duration>,
    said: Option<Duration>,
    /// When the machine's half began to wait before QEMU's line, and what the looks at [`WATCHING`] in that wait came to:
    /// the watching half had it open, or why that is not so.
    waits: Option<Duration>,
    held: Option<Result>,
    /// When the look at its processes began, and what that found.
    looked: Duration,
    running: Vec<Program>,
    /// The number in [`OTHER_NUMBER`].
    other_number: Option<u32>,
    /// The sizes of the record under its own name, and of [`OTHER_RECORD`].
    record: Option<u64>,
    other_record: Option<u64>,
}

impl Before {
    /// Takes in the `names` that are in `run` `now`. They come from the folder's list, so that no look opens a file
    /// that the start file asks Windows about.
    fn add(&mut self, now: Duration, names: &[String]) {
        for (name, time) in [
            ("qemu.pid", &mut self.number),
            ("asked", &mut self.asked),
            ("qemu-said.txt", &mut self.said),
            (WAITS, &mut self.waits),
        ] {
            if time.is_none() && names.iter().any(|there| there == name) {
                *time = Some(now);
            }
        }
    }

    /// How many `cmd.exe` ran directly before Ctrl+C. An error where one of the start's two halves was not among them.
    fn shells(&self) -> Result<usize> {
        let shells = self
            .running
            .iter()
            .filter(|(_, name)| image(name).eq_ignore_ascii_case(SHELL))
            .count();
        if shells < SHELLS {
            return Err(format!(
                "{shells} {SHELL} ran, and not {SHELLS}: one of its two halves had ended before Ctrl+C"
            ));
        }
        Ok(shells)
    }

    /// The wait before QEMU's line as the log has it.
    fn the_wait(&self) -> String {
        let held = match &self.held {
            Some(Ok(())) => "was held open".to_owned(),
            Some(Err(why)) => format!("was not held open: {why}"),
            None => "was not looked at".to_owned(),
        };
        format!(
            "{RUN_FOLDER}\\{WAITS} came {}, {RUN_FOLDER}\\{WATCHING} {held}, and {RUN_FOLDER}\\qemu-said.txt came {}",
            at(self.waits),
            at(self.said)
        )
    }
}

/// What a start's console wrote so far.
#[derive(Clone, Debug, Default)]
struct Shown {
    bytes: Vec<u8>,
    /// For each read, the place of its first byte and its time from the start's beginning.
    reads: Vec<(usize, Duration)>,
}

impl Shown {
    /// When the byte at `place` came.
    fn came(&self, place: usize) -> Option<Duration> {
        let read = self.reads.iter().rev().find(|(first, _)| *first <= place);
        read.map(|(_, time)| *time)
    }
}

/// What a console's output puts on the screen: its text without the ends of lines, so that a row which the console
/// wrapped is found too, and where each character's byte is in the output. Escape sequences are left out, and a byte
/// outside printable ASCII is `?`. So the text is ASCII, and has one byte for each place.
#[derive(Debug)]
struct Screen {
    text: String,
    places: Vec<usize>,
}

impl Screen {
    fn of(output: &[u8]) -> Screen {
        let mut screen = Screen {
            text: String::new(),
            places: Vec::new(),
        };
        let mut at = 0;
        while at < output.len() {
            match output[at] {
                0x1b => at += escape_length(&output[at..]),
                b'\r' | b'\n' => at += 1,
                byte => {
                    let printable = (0x20..=0x7e).contains(&byte);
                    screen
                        .text
                        .push(if printable { char::from(byte) } else { '?' });
                    screen.places.push(at);
                    at += 1;
                }
            }
        }
        screen
    }

    /// The byte of the output at which each `words` on the screen begins.
    fn places_of(&self, words: &str) -> Vec<usize> {
        self.text
            .match_indices(words)
            .map(|(at, _)| self.places[at])
            .collect()
    }

    /// The text from the output's `byte` on.
    fn text_at(&self, byte: usize) -> &str {
        &self.text[self.places.partition_point(|place| *place < byte)..]
    }
}

/// How many bytes the escape sequence at the beginning of `output` has: CSI (ESC `[`) to a byte from `@` to `~`, OSC
/// (ESC `]`) to BEL or ESC `\`, and any other ESC with the one byte after it. One that was cut has all that is left.
fn escape_length(output: &[u8]) -> usize {
    match output.get(1) {
        Some(b'[') => output
            .iter()
            .skip(2)
            .position(|byte| (0x40..=0x7e).contains(byte))
            .map_or(output.len(), |last| last + 3),
        Some(b']') => {
            let bell = output.iter().position(|byte| *byte == 0x07);
            let string_end = output.windows(2).position(|two| two == [0x1b, b'\\']);
            bell.map(|last| last + 1)
                .into_iter()
                .chain(string_end.map(|last| last + 2))
                .min()
                .unwrap_or(output.len())
        }
        Some(_) => 2,
        None => 1,
    }
}

/// What a [`QUESTION`] in the output is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reading {
    /// A question, by the character after it.
    Asked,
    /// Answered as a question, since no character came after it for [`SILENCE`].
    AskedInSilence,
    /// It came before Ctrl+C was typed.
    Early,
    /// The start file's own row about the question, which a console may draw again.
    OurRow,
    /// No character has come after it yet, so it can still be the start file's own row (LC1).
    Open,
}

/// One [`QUESTION`] in the output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Place {
    /// Where it begins.
    byte: usize,
    /// When its question mark came.
    came: Option<Duration>,
    /// When the character after it came, if one did.
    next_came: Option<Duration>,
    reading: Reading,
}

impl Place {
    fn is_question(&self) -> bool {
        matches!(self.reading, Reading::Asked | Reading::AskedInSilence)
    }
}

/// Every [`QUESTION`] in `shown`, as it is to be read `now`. Ctrl+C was typed at the byte `typed_at`, if it was.
///
/// It is the start file's own row where a quotation mark stands directly before `Terminate batch job ` or directly after
/// the question mark. Windows' own question has neither. An escape sequence is no character: it isn't on the [`Screen`],
/// so it neither decides nor begins the wait again.
fn places(shown: &Shown, typed_at: Option<usize>, now: Duration) -> Vec<Place> {
    let screen = Screen::of(&shown.bytes);
    screen
        .text
        .match_indices(QUESTION)
        .map(|(at, _)| {
            let byte = screen.places[at];
            let next = at + QUESTION.len();
            let came = shown.came(screen.places[next - 1]);
            let waited = came.is_some_and(|came| now >= came + SILENCE);
            let reading = match screen.text.as_bytes().get(next) {
                _ if screen.text[..at].ends_with(OUR_WORDS) => Reading::OurRow,
                Some(b'"') => Reading::OurRow,
                _ if typed_at.is_none_or(|typed_at| byte < typed_at) => Reading::Early,
                Some(_) => Reading::Asked,
                None if waited => Reading::AskedInSilence,
                None => Reading::Open,
            };
            let next = screen.places.get(next);
            Place {
                byte,
                came,
                next_came: next.and_then(|place| shown.came(*place)),
                reading,
            }
        })
        .collect()
}

/// One answer: for the question at which byte, by which reading, how long after Ctrl+C, and why it could not be typed,
/// if it could not. A start that ended in that instant is no fault, so that alone is not one.
#[derive(Clone, Debug)]
struct Reply {
    place: usize,
    reading: Reading,
    after: Duration,
    untyped: Option<String>,
}

/// Where in the output Ctrl+C was typed, and when, from the start's beginning.
#[derive(Clone, Copy, Debug)]
struct Typed {
    at: usize,
    when: Duration,
}

/// The status of the start's own `cmd.exe`, and when it was seen to have ended, from the start's beginning.
#[derive(Clone, Copy, Debug)]
struct Ended {
    status: u32,
    when: Duration,
}

/// What still runs of a start that should be gone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
enum Left {
    #[default]
    Nothing,
    /// These, which were seen beneath it.
    Programs(Vec<Program>),
    /// None that was seen, but something has `run\process` open, which the start keeps open for as long as it lasts.
    Unnamed,
    /// The list of processes could not be made, or not read (LC8).
    Unknown,
}

impl Left {
    fn words(&self) -> Option<String> {
        match self {
            Left::Nothing => None,
            Left::Programs(programs) => Some(named(programs)),
            Left::Unnamed => Some(format!(
                "a program that was never seen beneath it, which has {RUN_FOLDER}\\process open"
            )),
            Left::Unknown => {
                Some("not known, since the list of processes could not be made or read".into())
            }
        }
    }
}

/// What one start showed. It is filled as it comes, so what was seen before a [`fault`](Seen::fault) is in it.
#[derive(Debug, Default)]
struct Seen {
    before: Before,
    typed: Option<Typed>,
    shown: Shown,
    /// The output was read to its end, and all of it was kept.
    whole: bool,
    replies: Vec<Reply>,
    ended: Option<Ended>,
    /// The names of what is in `run` afterwards. Nothing where that folder could not be read.
    files: Option<Vec<String>>,
    /// Every process that was seen beneath the start, and its own `cmd.exe`.
    programs: Vec<Program>,
    /// What still ran of it [`GONE_WITHIN`] after its end, before its console was closed.
    left: Left,
    /// And after its console was closed.
    left_closed: Left,
    /// The list of processes could not be made, or not read, at one of the looks.
    unlisted: bool,
    /// Why it was not watched to its end, if it was not.
    fault: Option<String>,
}

impl Seen {
    /// Whether another start may be made after it: nothing of it is left, and that is known (LC8).
    fn goes_on(&self) -> bool {
        !self.unlisted && self.left != Left::Unknown && self.left_closed == Left::Nothing
    }

    /// How long after its first answer it was seen to have ended.
    fn after_answer(&self) -> Option<Duration> {
        let answered = self.typed?.when + self.replies.first()?.after;
        Some(self.ended?.when.saturating_sub(answered))
    }
}

/// What is wrong with the start that `seen` is of.
fn judge(case: &Case, seen: &Seen) -> Vec<String> {
    let mut faults: Vec<String> = seen.fault.iter().cloned().collect();
    let screen = Screen::of(&seen.shown.bytes);
    for row in UNTRUE.iter().chain(case.never) {
        if !screen.places_of(row).is_empty() {
            faults.push(format!("it said \"{row}\""));
        }
    }
    faults.extend(at_qemu_s_line(case, seen));
    match seen.typed {
        Some(typed) => {
            faults.extend(wrong_keys(seen, typed));
            if seen.fault.is_none() {
                faults.extend(after_ctrl_c(case, seen, screen.text_at(typed.at)));
            }
        }
        None if seen.fault.is_none() => faults.push("Ctrl+C was not typed".into()),
        None => {}
    }
    for (what, left) in [
        ("it had ended", &seen.left),
        ("its console was closed", &seen.left_closed),
    ] {
        if let Some(left) = left.words() {
            faults.push(format!(
                "{} s after {what}, this was left of it, and it was not ended: {left}",
                GONE_WITHIN.as_secs()
            ));
        }
    }
    faults
}

/// What is wrong with how the start came to QEMU's line, and past it (TASKS item 415). `cmd.exe` makes the file of QEMU's
/// errors with that line, and nothing of the start removes it again. So whether it is there says whether QEMU's line ever
/// ran, however long nobody looked. Where QEMU was left out, the machine's half has written its own status.
fn at_qemu_s_line(case: &Case, seen: &Seen) -> Vec<String> {
    let mut faults = Vec::new();
    if case.moment.waits().is_some() {
        match &seen.before.held {
            Some(Ok(())) => {}
            Some(Err(why)) => faults.push(format!(
                "in the wait before QEMU's line, the watching half did not have {RUN_FOLDER}\\{WATCHING} open: {why}"
            )),
            None => faults.push("the wait before QEMU's line was not seen".into()),
        }
    }
    let Some(files) = &seen.files else {
        return faults;
    };
    let there = |name: &str| files.iter().any(|file| file == name);
    match (case.qemu, there("qemu-said.txt")) {
        (true, true) => {}
        (true, false) => faults.push(format!(
            "QEMU was not started: there is no {RUN_FOLDER}\\qemu-said.txt"
        )),
        (false, true) => faults.push(format!(
            "QEMU was started: there is a {RUN_FOLDER}\\qemu-said.txt"
        )),
        (false, false) if there("status") => {}
        (false, false) => faults.push(format!(
            "the machine's half never came past QEMU's line: there is no {RUN_FOLDER}\\status"
        )),
    }
    faults
}

/// The answers of `seen` that no question had asked for, judged on the whole output, after the console was closed. An
/// answer in [`SILENCE`] is a guess, and a guess may type a key, but it may not make a start green: a key too many can
/// answer a question that nobody sees, where a person would type nothing and wait. An answer that could not be typed
/// counts too, since a part of it may have been. If there is still nothing after a question, it was one.
fn wrong_keys(seen: &Seen, typed: Typed) -> Option<String> {
    let judged = places(&seen.shown, Some(typed.at), Duration::MAX);
    let asked = |byte: usize| {
        judged
            .iter()
            .any(|place| place.byte == byte && place.is_question())
    };
    let wrong: Vec<String> = seen
        .replies
        .iter()
        .filter(|reply| !asked(reply.place))
        .map(|reply| reply.place.to_string())
        .collect();
    (!wrong.is_empty()).then(|| {
        format!(
            "a key was typed where there was no question, at byte {}: this test's own fault",
            wrong.join(", ")
        )
    })
}

/// What is wrong with a start that was given its Ctrl+C and watched to its end, or to one of its bounds. `said` is what
/// was on the screen after Ctrl+C.
fn after_ctrl_c(case: &Case, seen: &Seen, said: &str) -> Vec<String> {
    let mut faults = Vec::new();
    if !seen.whole {
        faults.push("its output was not read to its end".into());
    }
    let late = format!(
        "it had not ended {} s after {}",
        case.ends_within.as_secs(),
        case.answer
    );
    let ended = match (seen.replies.is_empty(), seen.ended) {
        (true, None) => {
            faults.push(format!("no question in {} s", QUESTION_WITHIN.as_secs()));
            return faults;
        }
        (true, Some(_)) => {
            faults.push("it ended without a question".into());
            return faults;
        }
        (false, None) => {
            faults.push(late);
            return faults;
        }
        (false, Some(ended)) => ended,
    };
    if seen
        .after_answer()
        .is_none_or(|took| took > case.ends_within)
    {
        faults.push(late);
    }
    if let Some(status) = case.status
        && ended.status != status
    {
        faults.push(format!(
            "it ended with status {}, and not with {status}",
            ended.status
        ));
    }
    let mut rest = said;
    for row in case.rows {
        match rest.split_once(row) {
            Some((_, after)) => rest = after,
            None => faults.push(format!(
                "after Ctrl+C and the rows before it, it did not say \"{row}\""
            )),
        }
    }
    match &seen.files {
        Some(files) => faults.extend(
            case.no_files
                .iter()
                .filter(|name| files.iter().any(|file| file == *name))
                .map(|name| format!("there is a {RUN_FOLDER}\\{name}")),
        ),
        None => faults.push(format!("its folder {RUN_FOLDER} could not be read")),
    }
    faults
}

/// What `list` has of `pids`. It is asked for xtask's own process, `own`, as well, since that one always runs. A list
/// without it was made in a form that could not be read, and it counts as failed. Otherwise it would say that every
/// program has gone.
fn readable_list(
    pids: &[u32],
    own: u32,
    list: impl Fn(&[u32]) -> Result<Vec<Program>>,
) -> Result<Vec<Program>> {
    let asked: Vec<u32> = pids.iter().copied().chain([own]).collect();
    let mut found = list(&asked)?;
    if !found.iter().any(|(pid, _)| *pid == own) {
        return Err("the list of processes has not even xtask's own".into());
    }
    found.retain(|(pid, _)| *pid != own);
    Ok(found)
}

/// A length of time as the log has it.
fn seconds(time: Duration) -> String {
    format!("{:.1} s", time.as_secs_f64())
}

/// A moment of a start as the log has it.
fn at(time: Option<Duration>) -> String {
    time.map_or_else(|| "never".into(), |time| format!("at {}", seconds(time)))
}

/// A file's size as the log has it.
fn bytes(size: Option<u64>) -> String {
    size.map_or_else(
        || "nothing, since it is not there".into(),
        |size| format!("{size} bytes"),
    )
}

/// All that is ever printed of `programs`: each one's name and its number.
fn named(programs: &[Program]) -> String {
    if programs.is_empty() {
        return "nothing".into();
    }
    let named: Vec<String> = programs
        .iter()
        .map(|(pid, line)| format!("{} {pid}", image(line)))
        .collect();
    named.join(", ")
}

/// How many characters on the screen the log shows before a [`QUESTION`], and how many after it.
const BEFORE_IT: usize = 30;
const AFTER_IT: usize = 5;

/// The output around the [`QUESTION`] at its `byte`, escaped: [`BEFORE_IT`] characters on the screen before it, and
/// [`AFTER_IT`] after it. Every byte that stands between them is there too, and no more than [`PIECE`] in all.
fn around(output: &[u8], screen: &Screen, byte: usize) -> String {
    let at = screen.places.partition_point(|place| *place < byte);
    let place = |index: usize| screen.places.get(index).copied().unwrap_or(output.len());
    let first = place(at.saturating_sub(BEFORE_IT));
    let end = place(at + QUESTION.len() + AFTER_IT).min(first + PIECE);
    output[first..end].escape_ascii().to_string()
}

/// What the log says of each [`QUESTION`] in `shown`: where it is and what stands around it, when it came, when the
/// character after it came, and what it is. A green start has these lines too. The words tell Windows' question, drawn
/// again, from a piece of the start file's own row.
fn place_rows(shown: &Shown, places: &[Place]) -> Vec<String> {
    let screen = Screen::of(&shown.bytes);
    places
        .iter()
        .map(|place| {
            let what = match place.reading {
                Reading::Asked => "a question, by the character after it",
                Reading::AskedInSilence => "a question, since no character came after it",
                Reading::Early => "not counted: it came before Ctrl+C",
                Reading::OurRow => "not counted: the start file's own row",
                Reading::Open => "not counted yet: no character came after it",
            };
            format!(
                "\"{QUESTION}\" at byte {}, in \"{}\", which came {}; the character after it came {}: {what}",
                place.byte,
                around(&shown.bytes, &screen, place.byte),
                at(place.came),
                at(place.next_came)
            )
        })
        .collect()
}

/// What the log says of the answers: how many the start got, then each one with its place. A console that draws Windows'
/// question twice gets two, since the two can't be told apart.
fn reply_rows(case: &Case, replies: &[Reply]) -> Vec<String> {
    let mut rows = vec![format!("answers given: {}", replies.len())];
    rows.extend(replies.iter().map(|reply| {
        let why = match reply.reading {
            Reading::AskedInSilence => format!(
                "since no character had come after it for {}",
                seconds(SILENCE)
            ),
            _ => "by the character after it".to_owned(),
        };
        let typed = match &reply.untyped {
            Some(e) => format!("could not be typed ({e})"),
            None => "typed".to_owned(),
        };
        format!(
            "{} and Enter {typed} {} after Ctrl+C, for the question at byte {}, {why}",
            case.answer,
            seconds(reply.after),
            reply.place
        )
    }));
    rows
}

/// Which of [`ROWS`] are there, each with the byte at which it first begins.
fn said_rows(shown: &Shown) -> String {
    let screen = Screen::of(&shown.bytes);
    let said: Vec<String> = ROWS
        .iter()
        .filter_map(|row| {
            Some(format!(
                "\"{row}\" at byte {}",
                screen.places_of(row).first()?
            ))
        })
        .collect();
    if said.is_empty() {
        "none of the rows that are looked for".into()
    } else {
        said.join(", ")
    }
}

/// The most bytes of a start's output that are printed, and the most of them in one line.
const PRINTED: usize = 1 << 16;
const PIECE: usize = 2048;

/// `output`, byte for byte, escaped: a row for each of its lines, or for [`PIECE`] bytes of a longer one.
fn output_rows(output: &[u8]) -> Vec<String> {
    let shown = &output[..output.len().min(PRINTED)];
    let mut rows = Vec::new();
    let mut at = 0;
    for line in shown.split_inclusive(|byte| *byte == b'\n') {
        for piece in line.chunks(PIECE) {
            rows.push(format!(
                "output from byte {at}: \"{}\"",
                piece.escape_ascii()
            ));
            at += piece.len();
        }
    }
    if at < output.len() {
        rows.push(format!("{} bytes more not printed", output.len() - at));
    }
    rows
}

/// The last line of a run in which each of `cases` was as it must be.
fn passed(cases: &[Case], took: Duration) -> String {
    let own = cases
        .iter()
        .filter(|case| case.changes().is_empty())
        .count();
    format!(
        "passed: a typed Ctrl+C ended {own} starts of the package's own start file, and {} of copies with planted changes, all without a window and each in a Windows console of its own; each ended in its time, said nothing untrue and left nothing running; {} in all",
        cases.len() - own,
        seconds(took)
    )
}

/// One line of the command's: [`PREFIX`], then `text` with everything outside printable ASCII escaped, so that nothing
/// in it ends the line or begins one of its own.
fn line_of(text: &str) -> String {
    let mut line = String::from(PREFIX);
    for character in text.chars() {
        if matches!(character, ' '..='~') {
            line.push(character);
        } else {
            line.extend(character.escape_default());
        }
    }
    line
}

mod round;

#[cfg(windows)]
pub(super) use starts::run;

/// The starts themselves, which Windows alone can make.
#[cfg(windows)]
mod starts {
    use std::ffi::OsStr;
    use std::fs::{self, File, OpenOptions};
    use std::io::{self, Read as _, Write as _};
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};
    use std::thread::{self, JoinHandle};
    use std::time::{Duration, Instant};

    use pseudo_console::PseudoConsole;

    use super::super::{
        FOLDER, LOG, RUN_FOLDER, Result, Settings, Tester, package, process_tree, serial, system,
        target_dir,
    };
    use super::{
        CASES, Case, Ended, GONE_WITHIN, Left, Moment, OTHER_NUMBER, OTHER_RECORD, Program, Reply,
        START, Seen, Shown, Step, Typed, WAITS, WATCHING, judge, line_of, named, output_rows,
        passed, place_rows, places, readable_list, reply_rows, said_rows, seconds,
    };

    mod control;

    /// How long the moment for Ctrl+C may take to come.
    const MOMENT_WITHIN: Duration = Duration::from_secs(180);
    /// How long after the machine's half began to wait the watching half may take to have its file open. Both begin
    /// together, and the shortest wait is longer than this.
    const HELD_WITHIN: Duration = Duration::from_secs(3);
    /// Windows' own number for the error that a file is open elsewhere, and closed to others.
    const SHARING_VIOLATION: i32 = 32;
    /// Between two looks.
    const PAUSE: Duration = Duration::from_millis(100);
    /// How long the reader may take to end once the console is closed.
    const READER_WITHIN: Duration = Duration::from_secs(5);
    /// How many bytes of a start's output are kept. More than that means a start that went on asking.
    const KEPT: usize = 1 << 20;

    /// Prints `text` as one line, and flushes it, so that a run which is cut short leaves the lines before it.
    fn say(text: &str) -> Result {
        let mut out = io::stdout().lock();
        writeln!(out, "{}", line_of(text))
            .and_then(|()| out.flush())
            .map_err(|e| format!("standard output: {e}"))
    }

    /// `cargo xtask package-ctrl-c`, on Windows.
    pub(in super::super) fn run(settings: &Settings) -> Result {
        // The control round alone, on a branch that is never merged.
        if let Ok(name) = std::env::var("CONTROL_415") {
            return control::run(settings, &name);
        }
        let began = Instant::now();
        // LC5: every folder is made, and its start file changed, before Ctrl+C is turned on.
        let package = package::build()?;
        let mut testers = Vec::new();
        for case in &CASES {
            let work = target_dir()
                .join("package")
                .join(format!("{FOLDER}, {}", case.name));
            let tester = Tester::unpacked(&package, settings, &work)?;
            let changes = case.changes();
            if !changes.is_empty() {
                tester.change_start_file(&changes)?;
            }
            leave(case, &tester.folder)?;
            testers.push(tester);
        }
        say(&format!(
            "the package was made and unpacked {} times in {}",
            testers.len(),
            seconds(began.elapsed())
        ))?;
        say("turning Ctrl+C on for this whole process, which can't be undone")?;
        pseudo_console::turn_ctrl_c_on()
            .map_err(|e| format!("package-ctrl-c: Ctrl+C could not be turned on: {e}"))?;

        let mut red = Vec::new();
        let mut goes_on = true;
        for (case, tester) in CASES.iter().zip(&testers) {
            if !goes_on {
                let why =
                    "not run, since something of a start before it is left, or that is not known";
                say(&format!("{}: {why}", case.name))?;
                red.push(format!("{}: {why}", case.name));
                continue;
            }
            let seen = one(case, &tester.folder)?;
            let faults = judge(case, &seen);
            report(case, &seen, &faults)?;
            goes_on = seen.goes_on();
            if !faults.is_empty() {
                red.push(format!("{}: {}", case.name, faults.join("; ")));
            }
        }
        if !red.is_empty() {
            return Err(format!("package-ctrl-c: {}", red.join("\n")));
        }
        say(&passed(&CASES, began.elapsed()))
    }

    /// Puts into `folder` what an earlier start left there, as `case` has it: its record, and its files in `run`.
    fn leave(case: &Case, folder: &Path) -> Result {
        let wrong = |e: io::Error| format!("{}'s files of an earlier start: {e}", case.name);
        if let Some(record) = case.record() {
            fs::write(folder.join(LOG), record).map_err(wrong)?;
        }
        if !case.earlier().is_empty() {
            let run = folder.join(RUN_FOLDER);
            fs::create_dir(&run).map_err(wrong)?;
            for name in case.earlier() {
                fs::write(run.join(name), "an earlier start's\r\n").map_err(wrong)?;
            }
        }
        Ok(())
    }

    /// One start from `folder`: what it showed until its console was closed, and what was left of it then.
    fn one(case: &Case, folder: &Path) -> Result<Seen> {
        say(&format!("{}: begins: {}", case.name, case.what))?;
        let mut seen = Seen::default();
        if let Err(e) = drive(case, folder, &mut seen) {
            seen.fault = Some(e);
        }
        seen.left_closed = left(&seen.programs, folder);
        let run = folder.join(RUN_FOLDER);
        seen.files = names_in(&run).ok();
        // The plant's own files go, so that nobody takes them for the start file's. The start is judged without them.
        for name in [OTHER_NUMBER, OTHER_RECORD, WAITS] {
            match fs::remove_file(run.join(name)) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => {
                    say(&format!("{}: {name} could not be removed: {e}", case.name))?;
                }
                _ => {}
            }
        }
        Ok(seen)
    }

    /// Prints what `seen` has, then its `faults`, if there are any, with the start's own output.
    fn report(case: &Case, seen: &Seen, faults: &[String]) -> Result {
        let tell = |text: &str| say(&format!("{}: {text}", case.name));
        let typed_at = seen.typed.map(|typed| typed.at);
        // The output is over, so whatever would come after its last character has come.
        let found = places(&seen.shown, typed_at, Duration::MAX);
        for row in place_rows(&seen.shown, &found) {
            tell(&row)?;
        }
        for row in reply_rows(case, &seen.replies) {
            tell(&row)?;
        }
        tell(&format!("it said {}", said_rows(&seen.shown)))?;
        match (seen.ended, seen.after_answer()) {
            (Some(ended), Some(took)) => tell(&format!(
                "it ended with status {}, {} after the first {}",
                ended.status,
                seconds(took),
                case.answer
            ))?,
            (Some(ended), None) => tell(&format!("it ended with status {}", ended.status))?,
            (None, _) => tell("it had not ended when its console was closed")?,
        }
        tell(&format!(
            "left of it, now that its console is closed: {}",
            seen.left_closed.words().unwrap_or_else(|| "nothing".into())
        ))?;
        if faults.is_empty() {
            return tell("as it must be");
        }
        for fault in faults {
            tell(&format!("RED: {fault}"))?;
        }
        // Of a start that had not ended, the output was printed before its console was closed.
        if seen.ended.is_some() {
            for row in output_rows(&seen.shown.bytes) {
                tell(&row)?;
            }
        }
        Ok(())
    }

    /// `cmd.exe`, by the system's own folder, never by a search of PATH.
    fn cmd_exe() -> Result<PathBuf> {
        let system = std::env::var_os("SystemRoot").ok_or("SystemRoot is not set")?;
        Ok(Path::new(&system).join("System32").join("cmd.exe"))
    }

    /// The names of what is in `folder`, by its list alone: no file is opened.
    fn names_in(folder: &Path) -> io::Result<Vec<String>> {
        fs::read_dir(folder)?
            .map(|entry| entry.map(|one| one.file_name().to_string_lossy().into_owned()))
            .collect()
    }

    /// What was kept of a start's output, and how many bytes came after that.
    #[derive(Default)]
    struct Written {
        shown: Shown,
        more: usize,
    }

    /// A start's output, read to its end on a thread of its own.
    struct Output {
        written: Arc<Mutex<Written>>,
        reader: JoinHandle<()>,
    }

    impl Output {
        /// The output that comes from `pipe`, of the start that began at `began`.
        fn of(mut pipe: File, began: Instant) -> Output {
            let written = Arc::new(Mutex::new(Written::default()));
            let shared = Arc::clone(&written);
            let reader = thread::spawn(move || {
                let mut buffer = [0u8; 4096];
                while let Ok(read) = pipe.read(&mut buffer) {
                    if read == 0 {
                        break;
                    }
                    if let Ok(mut written) = shared.lock() {
                        let first = written.shown.bytes.len();
                        let room = KEPT.saturating_sub(first).min(read);
                        if room > 0 {
                            written.shown.reads.push((first, began.elapsed()));
                            written.shown.bytes.extend_from_slice(&buffer[..room]);
                        }
                        written.more += read - room;
                    }
                }
            });
            Output { written, reader }
        }

        fn so_far(&self) -> Shown {
            self.written
                .lock()
                .map(|written| written.shown.clone())
                .unwrap_or_default()
        }

        /// Waits until the reader has read to the end, for at most [`READER_WITHIN`], and says whether it did and
        /// everything was kept.
        fn is_whole(&self) -> bool {
            let until = Instant::now() + READER_WITHIN;
            while !self.reader.is_finished() && Instant::now() < until {
                thread::sleep(PAUSE);
            }
            self.reader.is_finished() && self.written.lock().is_ok_and(|written| written.more == 0)
        }
    }

    /// One start in a pseudo console of its own, to that console's closing. Whatever goes wrong on the way, the console
    /// is closed: dropping it does that (LC6).
    fn drive(case: &Case, folder: &Path, seen: &mut Seen) -> Result {
        let line = format!("\"{}\" /d /c .\\{START} --headless", cmd_exe()?.display());
        let began = Instant::now();
        let mut console = PseudoConsole::start(OsStr::new(&line), folder, 120, 40)
            .map_err(|e| format!("the pseudo console: {e}"))?;
        let pipe = console
            .take_output()
            .ok_or("the pseudo console gave no output")?;
        let output = Output::of(pipe, began);
        let watched = watch(case, &mut console, &output, folder, began, seen);

        // The evidence comes first, so that nothing which goes wrong after it can cost it.
        let root = console.process_id();
        let told = if seen.ended.is_some() {
            // Its own `cmd.exe` has ended, as its handle says, and may still be listed for as long as that is held.
            let mut beneath = seen.programs.clone();
            beneath.retain(|(pid, _)| *pid != root);
            seen.left = left(&beneath, folder);
            Ok(())
        } else {
            still_runs(case, root, &output, seen)
        };
        // Said before the call, which has no bound of its own: if it hangs, this is the log's last line.
        let said = say(&format!("{}: closing its console", case.name));
        drop(console);
        seen.whole = output.is_whole();
        seen.shown = output.so_far();
        watched.and(told).and(said)
    }

    /// Prints what runs of a start that has not ended, and its output so far (LC9).
    fn still_runs(case: &Case, root: u32, output: &Output, seen: &mut Seen) -> Result {
        for row in output_rows(&output.so_far().bytes) {
            say(&format!("{}: {row}", case.name))?;
        }
        let running = look(root, seen)?;
        say(&format!(
            "{}: it has not ended, and this runs: {}",
            case.name,
            named(&running)
        ))
    }

    /// The start from its `began` until its console may be closed: to its moment, through Ctrl+C and the answers, to its
    /// end or to one of its bounds. What it shows is put into `seen` as it comes.
    fn watch(
        case: &Case,
        console: &mut PseudoConsole,
        output: &Output,
        folder: &Path,
        began: Instant,
        seen: &mut Seen,
    ) -> Result {
        let ended = |console: &PseudoConsole| -> Result<Option<Ended>> {
            let status = console
                .wait(PAUSE)
                .map_err(|e| format!("waiting for its cmd.exe: {e}"))?;
            Ok(status.map(|status| Ended {
                status,
                when: began.elapsed(),
            }))
        };
        let run = folder.join(RUN_FOLDER);
        loop {
            seen.ended = ended(console)?;
            if let Some(ended) = seen.ended {
                return Err(format!(
                    "the start ended before Ctrl+C, with status {}",
                    ended.status
                ));
            }
            let now = began.elapsed();
            // Before the start file has made its folder, there is nothing in it.
            seen.before.add(now, &names_in(&run).unwrap_or_default());
            // Only while the machine's half waits, so that no look here is ever in the start file's way.
            if seen.before.held.is_none()
                && let Some(waits) = seen.before.waits
            {
                let held = is_held(&run.join(WATCHING));
                if held.is_ok() || now >= waits + HELD_WITHIN {
                    seen.before.held = Some(held);
                }
            }
            let recorded = matches!(case.moment, Moment::KernelBegan | Moment::KernelBeganLate)
                && has_the_kernel_s_line(folder);
            if case.moment.has_come(now, &seen.before, recorded) {
                break;
            }
            if now >= MOMENT_WITHIN {
                return Err(format!(
                    "its moment for Ctrl+C had not come after {}",
                    seconds(MOMENT_WITHIN)
                ));
            }
        }

        let size = |path: PathBuf| fs::metadata(path).ok().map(|file| file.len());
        seen.before.looked = began.elapsed();
        seen.before.running = look(console.process_id(), seen)?;
        // The list takes its time, and QEMU's line can have come in it.
        seen.before
            .add(began.elapsed(), &names_in(&run).unwrap_or_default());
        seen.before.record = size(folder.join(LOG));
        seen.before.other_record = size(run.join(OTHER_RECORD));
        seen.before.other_number = fs::read_to_string(run.join(OTHER_NUMBER))
            .ok()
            .and_then(|number| number.trim().parse().ok());
        say(&format!("{}: {}", case.name, case.ready(&seen.before)?))?;

        let typed = Typed {
            at: output.so_far().bytes.len(),
            when: began.elapsed(),
        };
        console
            .type_bytes(&[0x03])
            .map_err(|e| format!("typing Ctrl+C: {e}"))?;
        seen.typed = Some(typed);
        say(&format!(
            "{}: Ctrl+C typed {} after its beginning, at byte {} of its output",
            case.name,
            seconds(typed.when),
            typed.at
        ))?;
        let mut listed = false;
        loop {
            seen.ended = ended(console)?;
            if seen.ended.is_some() {
                return Ok(());
            }
            let now = began.elapsed();
            let after = now.saturating_sub(typed.when);
            let found = places(&output.so_far(), Some(typed.at), now);
            match case.step(after, &found, &seen.replies, listed) {
                Step::Wait => {}
                Step::GiveUp => return Ok(()),
                Step::List => {
                    let running = look(console.process_id(), seen)?;
                    say(&format!(
                        "{}: before the first answer, this runs: {}",
                        case.name,
                        named(&running)
                    ))?;
                    listed = true;
                }
                Step::Answer(question) => {
                    let keys = format!("{}\r", case.answer);
                    let answered = console.type_bytes(keys.as_bytes());
                    seen.replies.push(Reply {
                        place: question.byte,
                        reading: question.reading,
                        // Taken once the keys were typed.
                        after: began.elapsed().saturating_sub(typed.when),
                        untyped: answered.err().map(|e| e.to_string()),
                    });
                }
            }
        }
    }

    /// Whether a program has `file` open and closed to others, as the start file asks it of its own files. If not, why.
    fn is_held(file: &Path) -> Result {
        match OpenOptions::new().append(true).open(file) {
            Ok(_) => Err("nobody has it open".into()),
            Err(e) if e.raw_os_error() == Some(SHARING_VIOLATION) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Err("it is not there".into()),
            Err(e) => Err(format!("it does not open, for another reason: {e}")),
        }
    }

    /// Whether the start's record has a line of the kernel's. The folder is new, so there is no earlier start's record.
    fn has_the_kernel_s_line(folder: &Path) -> bool {
        fs::read(folder.join(LOG))
            .is_ok_and(|record| serial::clean(&record).contains(package::STOPS.kernel_prefix))
    }

    /// What runs beneath the start's own `cmd.exe`, `root`, and that one itself. Each is kept as seen. A failure is told
    /// in the command's own words, since what the listing wrote may be any process's.
    fn look(root: u32, seen: &mut Seen) -> Result<Vec<Program>> {
        let found = process_tree::beneath(root).and_then(|mut pids| {
            pids.push(root);
            readable_list(&pids, std::process::id(), system::commands)
        });
        let Ok(found) = found else {
            seen.unlisted = true;
            return Err("the list of processes could not be made or read".into());
        };
        for one in &found {
            if !seen.programs.contains(one) {
                seen.programs.push(one.clone());
            }
        }
        Ok(found)
    }

    /// What still runs of `programs`, which were seen beneath the start from `folder`. It waits for at most
    /// [`GONE_WITHIN`] until that is nothing, and a list that fails is made again until then. It ends none of it (LC7).
    fn left(programs: &[Program], folder: &Path) -> Left {
        let until = Instant::now() + GONE_WITHIN;
        loop {
            let left = left_now(programs, folder);
            if left == Left::Nothing || Instant::now() >= until {
                return left;
            }
            thread::sleep(PAUSE);
        }
    }

    /// The same, at one look. A process is one of `programs` by its number and its program's name, since a number may be
    /// another process's by now. Windows' list gives nothing more to go by. So another process that has both by then
    /// counts as left: that can make a start red, and never green.
    fn left_now(programs: &[Program], folder: &Path) -> Left {
        let pids: Vec<u32> = programs.iter().map(|(pid, _)| *pid).collect();
        if !pids.is_empty() {
            let Ok(mut found) = readable_list(&pids, std::process::id(), system::commands) else {
                return Left::Unknown;
            };
            found.retain(|one| programs.contains(one));
            if !found.is_empty() {
                return Left::Programs(found);
            }
        }
        let process = folder.join(RUN_FOLDER).join("process");
        match OpenOptions::new().write(true).open(process) {
            // A start that ended before it made the file has nothing open.
            Err(e) if e.kind() != io::ErrorKind::NotFound => Left::Unnamed,
            _ => Left::Nothing,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::super::{launcher, rewritten};
    use super::*;

    const S: fn(u64) -> Duration = Duration::from_secs;

    fn case(name: &str) -> &'static Case {
        static ALL: [Case; 7] = CASES;
        ALL.iter().find(|case| case.name == name).expect(name)
    }

    /// `start.cmd` as the package has it.
    fn start_file() -> String {
        let files = launcher::write(&package::texts());
        let file = files.into_iter().find(|file| file.name == START);
        String::from_utf8(file.expect(START).bytes).expect("UTF-8")
    }

    /// The start file's own row about the question, whole.
    const OUR_ROW: &str =
        "Windows may then ask you to confirm, for example \"Terminate batch job (Y/N)?\".";

    /// `text` as an output that came in one piece at 1 s.
    fn shown(text: &str) -> Shown {
        Shown {
            bytes: text.as_bytes().to_vec(),
            reads: vec![(0, S(1))],
        }
    }

    /// How each question in `text` is read `now`, where Ctrl+C was typed at the byte `typed_at`.
    fn readings(text: &str, typed_at: usize, now: Duration) -> Vec<(usize, Reading)> {
        places(&shown(text), Some(typed_at), now)
            .iter()
            .map(|place| (place.byte, place.reading))
            .collect()
    }

    /// The processes of a start that runs, as Windows' list has them: its own `cmd.exe`, one for each half, and QEMU.
    fn running() -> Vec<Program> {
        [
            (11, "cmd.exe"),
            (12, "cmd.exe"),
            (13, "cmd.exe"),
            (14, "qemu-system-x86_64.exe"),
        ]
        .map(|(pid, line)| (pid, line.to_owned()))
        .to_vec()
    }

    /// The state in which a start of `case` is given its Ctrl+C.
    fn before(case: &Case) -> Before {
        let mut before = Before {
            said: Some(S(2)),
            number: Some(S(3)),
            looked: S(16),
            running: running(),
            record: Some(100),
            ..Before::default()
        };
        match case.moment {
            Moment::KernelBegan => {}
            Moment::QuitWasAsked => before.asked = Some(S(13)),
            Moment::NumberUnseen => {
                before.number = None;
                before.other_number = Some(14);
                before.other_record = Some(5000);
                before.record = None;
            }
            Moment::KernelBeganLate => {
                before.waits = Some(S(1));
                before.held = Some(Ok(()));
            }
            Moment::BeforeQemu => {
                before.waits = Some(S(1));
                before.held = Some(Ok(()));
                before.said = None;
                before.number = None;
                before.record = None;
                before.running.pop();
            }
        }
        before
    }

    /// An answer to the question at the byte `place`, `after` seconds after Ctrl+C.
    fn reply(place: usize, after: u64) -> Reply {
        Reply {
            place,
            reading: Reading::Asked,
            after: S(after),
            untyped: None,
        }
    }

    /// An end with `status`, `when` seconds after the start's beginning.
    fn ended(status: u32, when: u64) -> Option<Ended> {
        let when = S(when);
        Some(Ended { status, when })
    }

    /// A start of `case` whose console wrote `output`, with Ctrl+C typed at the byte `typed_at`, 20 s after its
    /// beginning. Its last question was answered 2 s after that, and it ended 2 s later as it must.
    fn start_of(case: &Case, output: &str, typed_at: usize) -> Seen {
        let place = output.rfind(QUESTION).expect(QUESTION);
        let mut files = vec!["process".to_owned(), "status".to_owned()];
        if case.qemu {
            files.push("qemu-said.txt".to_owned());
        }
        Seen {
            before: before(case),
            typed: Some(Typed {
                at: typed_at,
                when: S(20),
            }),
            shown: shown(output),
            whole: true,
            replies: vec![reply(place, 2)],
            ended: ended(case.status.unwrap_or(1), 24),
            files: Some(files),
            programs: before(case).running,
            ..Seen::default()
        }
    }

    /// A start of `case` that is as it must be.
    fn good(case: &Case) -> Seen {
        let first = format!("{OUR_ROW}\r\n");
        let rows = case.rows.join("\r\n");
        let output = format!(
            "{first}^CTerminate batch job (Y/N)? {}\r\n{rows} and more\r\n",
            case.answer
        );
        start_of(case, &output, first.len())
    }

    /// The first case's start, watched as the command watches one: a look each 100 ms, for 10 s after Ctrl+C. The
    /// console sends each of `reads` at its time, in milliseconds after Ctrl+C. The list of the processes takes
    /// `list_takes` milliseconds. Nothing is looked at in that time, and the console goes on.
    fn watched_with(list_takes: u64, reads: &[(u64, &str)]) -> Seen {
        let s1 = case("S1");
        let mut seen = Seen {
            typed: Some(Typed {
                at: 0,
                when: Duration::ZERO,
            }),
            shown: Shown::default(),
            replies: Vec::new(),
            ..good(s1)
        };
        let mut to_come = reads.iter().peekable();
        let mut listed = false;
        let mut now = 0;
        while now < 10_000 {
            while let Some((at, text)) = to_come.next_if(|(at, _)| *at <= now) {
                let came = Duration::from_millis(*at);
                seen.shown.reads.push((seen.shown.bytes.len(), came));
                seen.shown.bytes.extend_from_slice(text.as_bytes());
            }
            let after = Duration::from_millis(now);
            let found = places(&seen.shown, Some(0), after);
            match s1.step(after, &found, &seen.replies, listed) {
                Step::Wait | Step::GiveUp => {}
                Step::List => {
                    listed = true;
                    now += list_takes;
                }
                Step::Answer(question) => seen.replies.push(Reply {
                    place: question.byte,
                    reading: question.reading,
                    after,
                    untyped: None,
                }),
            }
            now += 100;
        }
        seen
    }

    /// The same, with a list that takes no time.
    fn watched(reads: &[(u64, &str)]) -> Seen {
        watched_with(0, reads)
    }

    /// Where each answer went, by which reading, and how many milliseconds after Ctrl+C.
    fn answers(seen: &Seen) -> Vec<(usize, Reading, u128)> {
        let answer = |reply: &Reply| (reply.place, reply.reading, reply.after.as_millis());
        seen.replies.iter().map(answer).collect()
    }

    /// The line of run 51016801894, word for word: Windows drew the end of its question a second time.
    #[test]
    fn a_question_that_was_drawn_again_without_its_first_letter_is_found() {
        let line = "Terminate batch job (Y/N)? erminate batch job (Y/N)? ^C";
        assert_eq!(
            readings(line, 0, S(1)),
            [(20, Reading::Asked), (46, Reading::Asked)]
        );
    }

    /// The start file's own row has the question's words. It stands before Ctrl+C, and a console may draw it again after
    /// that, whole or in part: one of its two quotation marks is enough to know it by.
    #[test]
    fn the_start_file_s_own_row_is_no_question() {
        assert_eq!(
            start_file().matches(&format!("echo {OUR_ROW}\r\n")).count(),
            1
        );
        for part in [
            OUR_ROW,
            "\"Terminate batch job (Y/N)?\".",
            "Terminate batch job (Y/N)?\".",
            "(Y/N)?\".",
            "\"Terminate batch job (Y/N)?",
        ] {
            let found = readings(part, 0, S(100));
            assert_eq!(found.len(), 1, "{part}");
            assert_eq!(found[0].1, Reading::OurRow, "{part}");
        }
        // The control: without its marks, the same words are a question.
        let found = readings(&OUR_ROW.replace('"', ""), 0, S(100));
        assert_eq!(found[0].1, Reading::Asked);
    }

    /// LC1: the mark after the question can come in the next read. So a question with no character after it is answered
    /// only once it has stood for 1 s, and never with our own mark in front of it.
    #[test]
    fn a_question_is_read_by_what_comes_after_it() {
        let open = "Terminate batch job (Y/N)?";
        assert_eq!(readings(open, 0, S(1)), [(20, Reading::Open)]);
        let nearly = S(2) - Duration::from_millis(1);
        assert_eq!(readings(open, 0, nearly), [(20, Reading::Open)]);
        assert_eq!(readings(open, 0, S(2)), [(20, Reading::AskedInSilence)]);
        let mark = format!("{open}\"");
        assert_eq!(readings(&mark, 0, S(100)), [(20, Reading::OurRow)]);
        let space = format!("{open} ");
        assert_eq!(readings(&space, 0, S(1)), [(20, Reading::Asked)]);

        // The two times that the log has: of the question mark, and of the space that came later.
        let mut later = shown(&space);
        later.reads.push((26, S(7)));
        let place = places(&later, Some(0), S(7))[0];
        assert_eq!((place.came, place.next_came), (Some(S(1)), Some(S(7))));
        // The question's own time is its mark's, also where its first half came before that.
        later.reads.insert(1, (25, S(3)));
        assert_eq!(places(&later, Some(0), S(7))[0].came, Some(S(3)));
    }

    /// What `cmd.exe` and the start file say after the answer.
    const THEN: &str = "N\r\nStopped.\r\nIt had not finished. Its record, and more\r\n";

    /// A question whose space comes only with what is drawn next gets its answer after 1 s. Escape sequences are no
    /// characters: they neither decide nor begin that second again. (Without the second there is no answer at all.)
    #[test]
    fn a_question_with_nothing_after_it_is_answered_after_a_second() {
        let open = "Terminate batch job (Y/N)?";
        let then = format!(" {THEN}");
        let alone = watched(&[(1500, open), (4000, &then)]);
        let sequence = "\u{1b}[?9001l\u{1b}[1C";
        let with_sequences = watched(&[
            (1500, open),
            (1900, sequence),
            (2400, sequence),
            (4000, &then),
        ]);
        for seen in [alone, with_sequences] {
            // The second is over at 2500. That look lists the processes, and the next one gives the answer.
            assert_eq!(answers(&seen), [(20, Reading::AskedInSilence, 2600)]);
            assert_eq!(judge(case("S1"), &seen), [""; 0]);
        }
    }

    /// Our own row gets no answer where one of its marks comes in time.
    #[test]
    fn our_own_row_gets_no_answer() {
        let open = "Terminate batch job (Y/N)?";
        let marked = format!("\"{open}");
        let sequence = "\u{1b}[?25h";
        for seen in [
            watched(&[(1500, &marked)]),
            watched(&[(1500, open), (2400, "\".\r\n")]),
            watched(&[(1500, open), (1700, sequence), (2400, "\"")]),
        ] {
            assert!(seen.replies.is_empty(), "{:?}", seen.replies);
        }
    }

    /// On a busy computer the list of the processes takes its time. What comes meanwhile is read before the first key: a
    /// row that has turned out to be our own gets none, and the true question after it gets the first.
    #[test]
    fn what_comes_while_the_processes_are_listed_is_read_before_the_first_key() {
        let open = "Terminate batch job (Y/N)?";
        let then = format!("^C{open} {THEN}");
        let seen = watched_with(2000, &[(1500, open), (3000, "\".\r\n"), (5000, &then)]);
        assert_eq!(answers(&seen), [(52, Reading::Asked, 5000)]);
        assert_eq!(judge(case("S1"), &seen), [""; 0]);
    }

    /// Where the mark of our own row comes too late, the row gets an answer. The true question after it gets its own
    /// all the same, and the start is red, since that first answer can hide a question that nobody sees.
    #[test]
    fn an_answer_to_our_own_row_is_red_and_takes_no_other_s_place() {
        let open = "Terminate batch job (Y/N)?";
        let then = format!("^C{open} {THEN}");
        let seen = watched(&[(1500, open), (3000, "\".\r\n"), (3600, &then)]);
        assert_eq!(
            answers(&seen),
            [
                (20, Reading::AskedInSilence, 2600),
                (52, Reading::Asked, 3600)
            ]
        );
        assert_eq!(
            judge(case("S1"), &seen),
            ["a key was typed where there was no question, at byte 20: this test's own fault"]
        );
    }

    /// Windows' question twice in one read, the second directly behind the first one's space, as in start 2 of run
    /// 51016801894: two places, and an answer for each, 1 s apart. The second one's own space may come later.
    #[test]
    fn two_questions_one_behind_the_other_get_an_answer_each() {
        let open = "Terminate batch job (Y/N)?";
        let two = format!("^C{open} {open}");
        let two_and_space = format!("{two} ");
        let space_later = format!(" {THEN}");
        for (first, then, reading) in [
            (two_and_space.as_str(), THEN, Reading::Asked),
            (two.as_str(), space_later.as_str(), Reading::AskedInSilence),
        ] {
            let seen = watched(&[(1500, first), (3500, then)]);
            assert_eq!(
                answers(&seen),
                [(22, Reading::Asked, 2000), (49, reading, 3000)]
            );
            assert_eq!(judge(case("S1"), &seen), [""; 0]);
        }
    }

    /// What begins at the byte where Ctrl+C was typed counts, and what begins one byte before it doesn't.
    #[test]
    fn only_what_came_after_ctrl_c_is_a_question() {
        let text = "ab(Y/N)? ";
        assert_eq!(readings(text, 2, S(1)), [(2, Reading::Asked)]);
        assert_eq!(readings(text, 3, S(1)), [(2, Reading::Early)]);
        let untyped = places(&shown(text), None, S(100));
        assert_eq!(untyped[0].reading, Reading::Early);
    }

    /// LC3: another language is understood as far as its letters are Y and N, and no further.
    #[test]
    fn another_language_is_understood_by_the_letters_y_and_n_alone() {
        let found = readings("Batchvorgang abbrechen (Y/N)? ", 0, S(1));
        assert_eq!(found, [(23, Reading::Asked)]);
        let other = readings("Batchvorgang abbrechen (J/N)? ", 0, S(1));
        assert!(other.is_empty(), "{other:?}");
    }

    /// The places are the output's own bytes, whatever sequences and ends of lines stand between them.
    #[test]
    fn a_place_is_the_output_s_byte() {
        let text = "\u{1b}]0;a title\u{7}one\r\n\u{1b}[2J(Y\r\n/N)? ";
        let at = text.find("(Y").expect("the question");
        assert_eq!(readings(text, 0, S(1)), [(at, Reading::Asked)]);
        assert_eq!(Screen::of(text.as_bytes()).text_at(at), "(Y/N)? ");
        assert_eq!(escape_length(b"\x1b]0;t\x1b\\more"), 7);
        assert_eq!(escape_length(b"\x1b[12"), 4);
        assert_eq!(escape_length(b"\x1b"), 1);
    }

    /// The first answer comes 2 s after Ctrl+C at the earliest, and each other one at least 1 s after the one before;
    /// each question gets one; and each of the two bounds ends the start.
    #[test]
    fn the_answers_keep_their_times() {
        let s3 = case("S3");
        let place = |byte: usize, reading: Reading| Place {
            byte,
            came: None,
            next_came: None,
            reading,
        };
        let two = [
            place(3, Reading::Early),
            place(5, Reading::Asked),
            place(7, Reading::OurRow),
            place(9, Reading::Asked),
            place(11, Reading::Open),
        ];
        // The processes are listed at the first question, also before its answer's time, and at nothing else.
        assert_eq!(s3.step(S(1), &two[..1], &[], false), Step::Wait);
        assert_eq!(s3.step(S(1), &two, &[], false), Step::List);
        let step = |after: Duration, places: &[Place], replies: &[Reply]| {
            s3.step(after, places, replies, true)
        };
        assert_eq!(step(S(1), &two, &[]), Step::Wait);
        assert_eq!(step(S(2), &two, &[]), Step::Answer(two[1]));
        assert_eq!(step(S(29), &[], &[]), Step::Wait);
        assert_eq!(step(S(30), &[], &[]), Step::GiveUp);
        // A list that took the rest of the 30 s costs a question that is there no answer.
        assert_eq!(step(S(31), &two, &[]), Step::Answer(two[1]));
        let one = [reply(5, 2)];
        let nearly = S(3) - Duration::from_millis(1);
        assert_eq!(step(nearly, &two, &one), Step::Wait);
        assert_eq!(step(S(3), &two, &one), Step::Answer(two[3]));
        assert_eq!(step(S(12), &two, &one), Step::GiveUp);
        let both = [reply(5, 2), reply(9, 3)];
        assert_eq!(step(S(5), &two, &both), Step::Wait);
        assert_eq!(step(S(11), &two, &both), Step::Wait);
        assert_eq!(step(S(12), &two, &both), Step::GiveUp);
    }

    /// Each moment comes by its own sign and time, and by no other's.
    #[test]
    fn each_moment_comes_in_its_time() {
        let mut before = Before::default();
        let names = |names: &[&str]| -> Vec<String> {
            names.iter().map(|name| (*name).to_owned()).collect()
        };
        before.add(S(2), &names(&["process", "qemu-said.txt"]));
        before.add(S(3), &names(&["qemu-said.txt", "qemu.pid"]));
        before.add(S(13), &names(&["asked", "qemu-said.txt", "qemu.pid"]));
        // The first time counts, also once a file has gone.
        before.add(S(14), &names(&["asked", "qemu.pid"]));
        let times = (before.said, before.number, before.asked);
        assert_eq!(times, (Some(S(2)), Some(S(3)), Some(S(13))));

        let come = |moment: Moment, now: u64| moment.has_come(S(now), &before, false);
        // The wait's file alone is not enough: the looks at the watching half's have to be over.
        assert!(!come(Moment::BeforeQemu, 100) && !come(Moment::KernelBeganLate, 100));
        assert!(Moment::KernelBeganLate.has_come(S(5), &before, true));
        for held in [Ok(()), Err("it is not there".to_owned())] {
            let mut looked = Before::default();
            looked.add(S(4), &names(&["asked", WAITS]));
            assert_eq!(looked.waits, Some(S(4)));
            assert!(!Moment::BeforeQemu.has_come(S(4), &looked, true));
            looked.held = Some(held);
            assert!(Moment::BeforeQemu.has_come(S(4), &looked, false));
        }
        assert!(!come(Moment::QuitWasAsked, 15) && come(Moment::QuitWasAsked, 16));
        assert!(!come(Moment::NumberUnseen, 46) && come(Moment::NumberUnseen, 47));
        assert!(!come(Moment::KernelBegan, 100));
        assert!(Moment::KernelBegan.has_come(S(5), &before, true));
        let none = Before::default();
        assert!(!Moment::QuitWasAsked.has_come(S(100), &none, true));
        assert!(!Moment::NumberUnseen.has_come(S(100), &none, true));
    }

    /// Ctrl+C is typed only into a start that is in its case's state, and the log says how that is known.
    #[test]
    fn a_plant_that_did_not_take_effect_is_red_by_name() {
        for case in &CASES {
            let line = case.ready(&before(case));
            let words = if case.qemu {
                "QEMU 14"
            } else {
                "3 cmd.exe run, so both halves do; run\\waits-415.txt came at 1.0 s, run\\watching was held open, and run\\qemu-said.txt came never"
            };
            assert!(
                line.as_ref().is_ok_and(|line| line.contains(words)),
                "{line:?}"
            );
        }
        let refused = |name: &str, change: fn(&mut Before)| -> String {
            let mut state = before(case(name));
            change(&mut state);
            case(name).ready(&state).expect_err(name)
        };
        let no_qemu: fn(&mut Before) = |state| {
            state.running.pop();
        };
        assert!(refused("S1", no_qemu).contains("no QEMU ran"));
        assert!(refused("S3", no_qemu).starts_with(NO_PLANT));
        assert!(refused("S4", no_qemu).contains("no QEMU ran"));
        let not_before = "the number file had not come before run\\asked";
        let late: [fn(&mut Before); 2] = [
            |state| state.number = None,
            |state| state.number = state.asked,
        ];
        for change in late {
            assert!(refused("S3", change).starts_with(not_before));
        }
        let unplanted: [fn(&mut Before); 5] = [
            |state| state.number = Some(S(3)),
            |state| state.other_number = Some(15),
            |state| state.other_number = None,
            |state| state.other_record = None,
            |state| state.record = Some(0),
        ];
        for change in unplanted {
            assert!(refused("S4", change).starts_with(NO_PLANT));
        }
        let begun: [fn(&mut Before); 2] = [
            |state| state.running = running(),
            |state| state.said = Some(S(16)),
        ];
        for change in begun {
            assert!(refused("S5", change).starts_with(NO_PLANT));
            assert!(refused("S6", change).starts_with(NO_PLANT));
        }
        assert!(refused("S7", no_qemu).contains("no QEMU ran"));
        // What the looks at the watching half's file came to keeps no key from being typed. It is judged afterwards.
        let mut free = before(case("S6"));
        free.held = Some(Err("nobody has it open".into()));
        let line = case("S6").ready(&free).expect("S6");
        assert!(
            line.contains("run\\watching was not held open: nobody has it open"),
            "{line}"
        );
        let half: fn(&mut Before) = |state| {
            state.running.remove(1);
        };
        for name in ["S4", "S5", "S6", "S7"] {
            assert_eq!(
                refused(name, half),
                "2 cmd.exe ran, and not 3: one of its two halves had ended before Ctrl+C"
            );
        }
        // One more is not red. The start file starts none while QEMU runs, so the log's number would show it.
        let mut more = before(case("S4"));
        more.running.push((15, "CMD.EXE".into()));
        let line = case("S4").ready(&more).expect("S4");
        assert!(
            line.starts_with("QEMU 14 and 4 cmd.exe run, so both halves do; "),
            "{line}"
        );
    }

    /// A start that is as it must be passes, and the next one may be made. The answer Y may end with any status.
    #[test]
    fn a_good_start_passes() {
        for case in &CASES {
            let seen = good(case);
            assert_eq!(judge(case, &seen), [""; 0], "{}", case.name);
            assert!(seen.goes_on());
            assert!(case.ready(&seen.before).is_ok());
            assert_eq!(seen.programs, seen.before.running);
        }
        let mut other = good(case("S2"));
        other.ended = ended(77, 24);
        assert_eq!(judge(case("S2"), &other), [""; 0]);
    }

    /// One fault each, and each is red by its own words and by nothing else.
    #[test]
    fn each_fault_is_red_by_its_own_words() {
        fn put(seen: &mut Seen, from: &str, to: &str) {
            let text = String::from_utf8(seen.shown.bytes.clone()).expect("ASCII");
            assert_eq!(text.matches(from).count(), 1, "{from}");
            seen.shown.bytes = text.replace(from, to).into_bytes();
        }
        fn file(seen: &mut Seen, name: &str) {
            seen.files.as_mut().expect("the files").push(name.into());
        }
        fn no_file(seen: &mut Seen, name: &str) {
            let files = seen.files.as_mut().expect("the files");
            files.retain(|file| file != name);
        }
        // A start's name, what is changed in how it went, and the words that have to say so.
        type Fault = (&'static str, fn(&mut Seen), &'static str);
        let table: [Fault; 34] = [
            (
                "S1",
                |seen| seen.replies.clear(),
                "it ended without a question",
            ),
            (
                "S1",
                |seen| {
                    seen.replies.clear();
                    seen.ended = None;
                },
                "no question in 30 s",
            ),
            (
                "S1",
                |seen| seen.replies[0].place = 0,
                "a key was typed where there was no question, at byte 0",
            ),
            ("S1", |seen| seen.ended = None, "not ended 30 s after N"),
            ("S2", |seen| seen.ended = None, "not ended 30 s after Y"),
            ("S3", |seen| seen.ended = None, "not ended 10 s after N"),
            ("S3", |seen| seen.ended = ended(1, 33), "not ended 10 s"),
            (
                "S1",
                |seen| seen.ended = ended(0, 24),
                "it ended with status 0, and not with 130",
            ),
            (
                "S1",
                |seen| put(seen, "Stopped.", "Stop."),
                "it did not say \"Stopped.\"",
            ),
            (
                "S1",
                |seen| put(seen, "had not finished", "had finished"),
                "it did not say \"It had not finished. Its record, \"",
            ),
            (
                "S3",
                |seen| put(seen, "nothing new", "something new"),
                "it did not say \"nothing new came in its\"",
            ),
            (
                "S4",
                |seen| put(seen, "no record yet", "a record"),
                "it did not say \"It had not finished, and had written no record yet.\"",
            ),
            (
                "S1",
                |seen| put(seen, " and more", "Its result:"),
                "it said \"Its result:\"",
            ),
            (
                "S2",
                |seen| put(seen, " and more", "QEMU stopped with an error. It said:"),
                "it said \"QEMU stopped with an error\"",
            ),
            (
                "S1",
                |seen| put(seen, " and more", UNTRUE[1]),
                "it said \"QEMU did not quit, and the start file could not make it quit.",
            ),
            (
                "S3",
                |seen| put(seen, " and more", "QEMU did not quit when asked, so after "),
                "it said \"QEMU did not quit\"",
            ),
            (
                "S3",
                |seen| put(seen, " and more", "Stopped."),
                "it said \"Stopped.\"",
            ),
            ("S1", |seen| file(seen, "quiet"), "there is a run\\quiet"),
            ("S4", |seen| file(seen, "asked"), "there is a run\\asked"),
            (
                "S1",
                |seen| file(seen, "ended-nothing"),
                "there is a run\\ended-nothing",
            ),
            (
                "S1",
                |seen| seen.files = None,
                "its folder run could not be read",
            ),
            (
                "S1",
                |seen| seen.whole = false,
                "its output was not read to its end",
            ),
            ("S1", |seen| seen.typed = None, "Ctrl+C was not typed"),
            ("S1", |seen| seen.fault = Some("a fault".into()), "a fault"),
            (
                "S2",
                |seen| seen.left = Left::Programs(running().split_off(3)),
                "5 s after it had ended, this was left of it, and it was not ended: qemu-system-x86_64.exe 14",
            ),
            (
                "S1",
                |seen| seen.left_closed = Left::Unnamed,
                "5 s after its console was closed, this was left of it",
            ),
            (
                "S5",
                |seen| file(seen, "qemu-said.txt"),
                "QEMU was started: there is a run\\qemu-said.txt",
            ),
            (
                "S6",
                |seen| file(seen, "qemu-said.txt"),
                "QEMU was started: there is a run\\qemu-said.txt",
            ),
            (
                "S7",
                |seen| no_file(seen, "qemu-said.txt"),
                "QEMU was not started: there is no run\\qemu-said.txt",
            ),
            (
                "S5",
                |seen| no_file(seen, "status"),
                "the machine's half never came past QEMU's line: there is no run\\status",
            ),
            (
                "S6",
                |seen| seen.before.held = Some(Err("nobody has it open".into())),
                "the watching half did not have run\\watching open: nobody has it open",
            ),
            (
                "S7",
                |seen| seen.before.held = None,
                "the wait before QEMU's line was not seen",
            ),
            (
                "S6",
                |seen| seen.ended = ended(1, 24),
                "it ended with status 1, and not with 130",
            ),
            (
                "S5",
                |seen| file(seen, "asked-2"),
                "there is a run\\asked-2",
            ),
        ];
        for (name, change, words) in table {
            let mut seen = good(case(name));
            change(&mut seen);
            let faults = judge(case(name), &seen);
            assert_eq!(faults.len(), 1, "{name}, {words}: {faults:?}");
            assert!(faults[0].contains(words), "{name}, {words}: {faults:?}");
        }
    }

    /// A row counts only after Ctrl+C, and only after the row that comes before it.
    #[test]
    fn the_rows_have_to_come_after_ctrl_c_and_in_their_order() {
        let s1 = case("S1");
        let red = |output: &str, words: &str| {
            let typed_at = output.find("^C").expect("Ctrl+C");
            let faults = judge(s1, &start_of(s1, output, typed_at));
            assert_eq!(faults.len(), 1, "{faults:?}");
            assert!(faults[0].contains(words), "{faults:?}");
        };
        red(
            &format!("{STOPPED}\r\n^C(Y/N)? N\r\n{UNFINISHED}\r\n"),
            "it did not say \"Stopped.\"",
        );
        red(
            &format!("^C(Y/N)? N\r\n{UNFINISHED}\r\n{STOPPED}\r\n"),
            "it did not say \"It had not finished. Its record, \"",
        );
    }

    /// Each list is asked for xtask's own process too. One without it counts as failed, and above all an empty one, which
    /// would otherwise say that every program has gone. One with it loses it again, so that nobody takes it for a start's.
    #[test]
    fn a_list_without_xtask_s_own_process_counts_as_failed() {
        let qemu = || (14, "qemu-system-x86_64.exe".to_owned());
        let whole = |asked: &[u32]| -> Result<Vec<Program>> {
            assert_eq!(asked, [12, 14, 99]);
            Ok(vec![qemu(), (99, "xtask.exe".into())])
        };
        assert_eq!(readable_list(&[12, 14], 99, whole), Ok(vec![qemu()]));
        let empty = |_: &[u32]| -> Result<Vec<Program>> { Ok(Vec::new()) };
        let without = |_: &[u32]| -> Result<Vec<Program>> { Ok(vec![qemu()]) };
        for found in [
            readable_list(&[12, 14], 99, empty),
            readable_list(&[12, 14], 99, without),
        ] {
            assert_eq!(
                found.expect_err("a list without it"),
                "the list of processes has not even xtask's own"
            );
        }
        let failed = |_: &[u32]| -> Result<Vec<Program>> { Err("no list".into()) };
        assert_eq!(readable_list(&[12, 14], 99, failed), Err("no list".into()));
    }

    /// LC8: no other start is made where something is left after the console was closed, or where that is not known. A
    /// start that is red for another reason doesn't keep the next one from being made.
    #[test]
    fn what_is_left_or_not_known_ends_the_starts() {
        let seen = |change: fn(&mut Seen)| {
            let mut seen = good(case("S1"));
            change(&mut seen);
            seen.goes_on()
        };
        assert!(!seen(|seen| seen.left_closed = Left::Programs(running())));
        assert!(!seen(|seen| seen.left_closed = Left::Unnamed));
        assert!(!seen(|seen| seen.left_closed = Left::Unknown));
        assert!(!seen(|seen| seen.left = Left::Unknown));
        assert!(!seen(|seen| seen.unlisted = true));
        assert!(seen(|seen| seen.left = Left::Programs(running())));
        assert!(seen(|seen| seen.fault = Some("a fault".into())));
    }

    /// What the cases look for are the packaged start file's own rows, each within one line of it, and each change has
    /// its one place there, in the form that the file is packaged in.
    #[test]
    fn the_rows_and_the_plants_are_the_start_file_s() {
        let file = start_file();
        for row in ROWS {
            let said = file.lines().any(|line| {
                line.split_once("echo ")
                    .is_some_and(|(before, said)| !before.starts_with("rem ") && said.contains(row))
            });
            assert!(said, "{row}");
        }
        for case in &CASES {
            let changed = rewritten(&file, &case.changes()).expect(case.name);
            let planted = case.moment != Moment::KernelBegan;
            assert_eq!(changed != file, planted, "{}", case.name);
            assert_eq!(case.record().is_some(), case.name == "S3");
            assert!(!case.what.is_empty());
            for row in case.rows.iter().chain(case.never) {
                assert!(ROWS.contains(row), "{row}");
            }
        }
        let s3 = rewritten(&file, &case("S3").changes()).expect("S3");
        assert!(s3.contains("if %quiet% geq 10 ") && !s3.contains("-monitor stdio"));
        let s4 = rewritten(&file, &case("S4").changes()).expect("S4");
        assert!(!s4.contains("-pidfile run\\qemu.pid"));
        for name in [OTHER_NUMBER, OTHER_RECORD] {
            assert!(s4.contains(name) && !file.contains(name), "{name}");
        }

        // The wait is the machine's half's first line, before its look at the watching half's file.
        assert!(!file.contains(WAITS));
        for (name, calls, looks) in [("S5", 16, 30), ("S6", 16, 10), ("S7", 6, 30)] {
            let text = rewritten(&file, &case(name).changes()).expect(name);
            let waits = format!(
                "\r\n:the_machine\r\n(echo waits)>run\\waits-415.txt\r\n\"%system%\\ping.exe\" -n {calls} 127.0.0.1 >nul\r\nset \"left=\"\r\n"
            );
            assert!(text.contains(&waits), "{name}");
            assert!(
                text.contains(&format!(
                    "\r\nif %unbegun% geq {looks} echo quit& exit /b\r\n"
                )),
                "{name}"
            );
            assert_eq!(case(name).earlier(), EARLIER);
        }
        // The start file removes each file of an earlier start that these three find, and the watching half's is its own.
        let removes = file
            .lines()
            .find(|line| line.starts_with("del /f /q run\\test-disk.img "))
            .expect("the line that removes an earlier start's files");
        for name in EARLIER {
            let there = removes
                .split(' ')
                .any(|word| word == format!("run\\{name}"));
            assert!(there, "{name}");
        }
        assert!(file.contains(&format!("8>run\\{WATCHING} \"")));
    }

    /// Whatever a start or a process said, it is one line, and it begins with the command's own words. Of a process the
    /// name and the number are there, and nothing else.
    #[test]
    fn the_log_s_lines_are_the_command_s_own() {
        let line = line_of("S1: \r\n::error::\u{1b}[2J\u{fc}\t\"C:\\x\"");
        assert!(line.starts_with("xtask: package-ctrl-c: S1: \\r\\n::error::\\u{1b}[2J"));
        assert!(line.chars().all(|c| matches!(c, ' '..='~')), "{line}");

        let named = named(&running());
        assert_eq!(
            named,
            "cmd.exe 11, cmd.exe 12, cmd.exe 13, qemu-system-x86_64.exe 14"
        );
        assert_eq!(super::named(&[]), "nothing");
        let whole = "\"C:\\Program Files\\qemu\\qemu-system-x86_64.exe\"   -machine q35";
        assert_eq!(
            super::named(&[(14, whole.into())]),
            "qemu-system-x86_64.exe 14"
        );
    }

    /// The log lists every place with its two times and why it counts or not, each answer, each row that came, and the
    /// output whole up to its bound.
    #[test]
    fn the_log_shows_what_was_read_and_why() {
        let s1 = case("S1");
        let mut seen = good(s1);
        let typed = seen.typed.map(|typed| typed.at);
        let found = places(&seen.shown, typed, Duration::MAX);
        let rows = place_rows(&seen.shown, &found);
        assert_eq!(rows.len(), 2);
        assert!(rows[0].ends_with("not counted: the start file's own row"));
        assert!(rows[1].ends_with(
            "which came at 1.0 s; the character after it came at 1.0 s: a question, by the character after it"
        ));
        // 30 characters on the screen before each place and 5 after it, with every byte between them, none of it raw.
        for (row, words) in [
            (
                &rows[0],
                r#"" example \"Terminate batch job (Y/N)?\".\r\n^CT""#,
            ),
            (
                &rows[1],
                r#""(Y/N)?\".\r\n^CTerminate batch job (Y/N)? N\r\nSto""#,
            ),
        ] {
            assert!(row.contains(words), "{row}");
        }
        let drawn = shown("(Y/N)?\u{1b}[?9001l\u{1b}[1CN");
        let row = place_rows(&drawn, &places(&drawn, Some(0), S(1))).remove(0);
        assert!(row.contains(r#""(Y/N)?\x1b[?9001l\x1b[1CN""#), "{row}");

        let ways = [Reading::AskedInSilence, Reading::Early, Reading::Open].map(|reading| {
            let place = Place {
                byte: 7,
                came: None,
                next_came: None,
                reading,
            };
            place_rows(&shown("1234567(Y/N)?"), &[place]).remove(0)
        });
        assert!(ways[0].ends_with("a question, since no character came after it"));
        assert!(ways[1].ends_with("not counted: it came before Ctrl+C"));
        assert!(ways[2].ends_with("came never: not counted yet: no character came after it"));

        assert_eq!(reply_rows(s1, &[]), ["answers given: 0"]);
        let mut other = reply(9, 3);
        other.reading = Reading::AskedInSilence;
        other.untyped = Some("the pipe is closed".into());
        seen.replies = vec![reply(5, 2), other];
        assert_eq!(
            reply_rows(s1, &seen.replies),
            [
                "answers given: 2",
                "N and Enter typed 2.0 s after Ctrl+C, for the question at byte 5, by the character after it",
                "N and Enter could not be typed (the pipe is closed) 3.0 s after Ctrl+C, for the question at byte 9, since no character had come after it for 1.0 s",
            ]
        );
        assert!(said_rows(&seen.shown).starts_with("\"Stopped.\" at byte "));
        assert_eq!(
            said_rows(&Shown::default()),
            "none of the rows that are looked for"
        );

        let long = vec![b'a'; PRINTED + 5];
        let rows = output_rows(&long);
        assert_eq!(rows.len(), PRINTED / PIECE + 1);
        assert_eq!(rows.last().expect("a row"), "5 bytes more not printed");
        assert_eq!(
            output_rows(b"a\x1b[m\r\nb"),
            [
                "output from byte 0: \"a\\x1b[m\\r\\n\"",
                "output from byte 6: \"b\""
            ]
        );
    }

    /// The last line says how many of the starts were of the package's own start file, and how many of changed copies.
    #[test]
    fn the_last_line_tells_the_package_s_own_file_from_changed_copies() {
        let line = passed(&CASES, S(100));
        let words =
            "ended 2 starts of the package's own start file, and 5 of copies with planted changes,";
        assert!(line.contains(words), "{line}");
        assert!(line.ends_with("; 100.0 s in all"), "{line}");
    }

    /// What is wrong with how `files`, xtask's own, change this whole process for Ctrl+C (LC4): one call that turns it
    /// on, in this file, and none that ignores or counts it. The functions are safe, so the gate on `unsafe` never sees
    /// them. A fault names the file and nothing of its text.
    fn changes_the_process(files: &BTreeMap<String, String>) -> Vec<String> {
        let mut problems = Vec::new();
        for (name, text) in files {
            for verb in ["turn", "ignore", "count"] {
                let call = format!("{verb}_ctrl_c");
                let found = text
                    .lines()
                    .filter(|line| !line.trim_start().starts_with("//"))
                    .filter(|line| line.contains(&call))
                    .count();
                let wanted = usize::from(name == "package_test/ctrl_c.rs" && verb == "turn");
                if found != wanted {
                    problems.push(format!(
                        "{name}: {found} lines with {call}, and not {wanted}"
                    ));
                }
            }
        }
        problems
    }

    #[test]
    fn ctrl_c_is_turned_on_in_one_place_of_xtask() {
        let sources = crate::repo_root().join("developer-tools/xtask/src");
        let mut paths = Vec::new();
        crate::collect_files(
            &sources,
            &|_| false,
            &|name| name.ends_with(".rs"),
            &mut paths,
        )
        .expect("xtask's files");
        let mut files = BTreeMap::new();
        for path in paths {
            let name = path.strip_prefix(&sources).expect("a file of xtask's");
            let name = name.to_string_lossy().replace('\\', "/");
            let text = std::fs::read_to_string(&path).expect("a file's text");
            files.insert(name, text);
        }
        assert!(files.len() > 10, "{} files", files.len());
        assert_eq!(changes_the_process(&files), [""; 0]);

        // The controls: a call in another file, each kind by name; and no call at all.
        for verb in ["turn", "ignore", "count"] {
            let mut planted = files.clone();
            let call = format!("fn x() {{ pseudo_console::{verb}_ctrl_c(); }}");
            planted.insert("another.rs".into(), call);
            let problems = changes_the_process(&planted);
            assert_eq!(
                problems,
                [format!("another.rs: 1 lines with {verb}_ctrl_c, and not 0")]
            );
        }
        files.insert("package_test/ctrl_c.rs".into(), String::new());
        assert_eq!(changes_the_process(&files).len(), 1);
    }
}
