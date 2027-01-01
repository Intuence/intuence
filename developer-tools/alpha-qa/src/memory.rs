//! E5: a start with too little memory, judged by the place where it ended (TASKS item 476).
//!
//! Four places can end such a start: nothing of ours runs at all, the loader, the kernel's first tables, and the
//! kernel's measuring. The size doesn't say which: a larger kernel moves the places, and so does another version of
//! QEMU. The record says it, and it alone. Each place has its own words on the terminal.

use std::path::Path;

use crate::record::{LOADER, Record};
use crate::{PRODUCT, Result, error, start, system};

/// The MiB that the start file gives the machine.
const GIVEN: u32 = 512;

/// The most letters of the loader's line that the start file quotes. Of a longer one it says three fewer and "...".
const QUOTED: usize = 76;

/// The sizes in MiB that are started. A size only brings a start somewhere, and no row expects a place of it.
pub const SIZES: [u32; 6] = [32, 48, 56, 64, 72, 96];

/// Where a start with too little memory can end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// The record has no line of the loader and none of the kernel.
    Nothing,
    /// The loader could not read the kernel's file, or could not get the memory for the kernel.
    Loader,
    /// The kernel had no room for its first tables, so it knew only what it could use at most.
    FirstTables,
    /// The kernel had measured what was free as its checks began.
    Measuring,
}

impl Place {
    pub const ALL: [Self; 4] = [
        Self::Nothing,
        Self::Loader,
        Self::FirstTables,
        Self::Measuring,
    ];

    #[must_use]
    pub fn words(self) -> &'static str {
        match self {
            Self::Nothing => "before anything of ours ran",
            Self::Loader => "in the loader",
            Self::FirstTables => "at the kernel's first tables",
            Self::Measuring => "in the kernel's measuring",
        }
    }

    /// What the start file says of an ending at this place and of no other.
    fn marks(self) -> &'static [&'static str] {
        match self {
            Self::Nothing => &["firmware never started it", "it wrote no record in"],
            Self::Loader => &["could not get the memory it needs"],
            Self::FirstTables => &["MiB at most, where its checks need"],
            Self::Measuring => &["MiB free as its checks began"],
        }
    }
}

/// Where one start ended, and what its terminal must say of it.
#[derive(Debug, PartialEq, Eq)]
pub struct Ended {
    pub place: Place,
    /// The sentence, whole, with the record's own figures or the loader's own line.
    told: String,
    /// The loader's line as the start file quotes it, in a row of its own.
    quoted: Option<String>,
}

/// Whether a line of the loader's, without [`LOADER`], says that it could not get memory: by the rule of both start
/// files, and with words of the tool's own. Not each of these lines names a number of pages. Real starts wrote the one
/// for the kernel's pages on 2026-12-31, and the one on the kernel's file on 2026-12-23. The loader's line on the
/// program's file begins with "no program: ", and is no such line: the loader goes on after it.
fn loader_lacks(line: &str) -> bool {
    line.starts_with("cannot allocate ")
        || (line.starts_with("cannot read ") && line.contains("EFI_OUT_OF_RESOURCES"))
}

/// The place that a line of the kernel's names, and the start file's sentence for it with the line's two figures.
fn kernel_lacks(line: &str) -> Option<(Place, String)> {
    let two = |between: &str| -> Option<(u32, u32)> {
        let (has, needs) = line
            .strip_prefix("too little memory: ")?
            .split_once(between)?;
        Some((has.parse().ok()?, needs.strip_suffix(" MiB")?.parse().ok()?))
    };
    let begin = format!(
        "It ended before {PRODUCT} had finished. Its record, intuence-log.txt, says it had too little memory:"
    );
    if let Some((most, needs)) = two(" MiB at most, and the checks need ") {
        let told =
            format!("{begin} it could use {most} MiB at most, where its checks need {needs} MiB.");
        return Some((Place::FirstTables, told));
    }
    let (free, needs) = two(" MiB free as the checks began, and they need ")?;
    let told = format!("{begin} {free} MiB free as its checks began, where they need {needs} MiB.");
    Some((Place::Measuring, told))
}

/// Where the start with this record ended, by the record alone. Exactly one of the four places, and the line that names
/// it is the last one of ours. Anything else is an error, with the reason.
pub fn ended_at(record: &Record) -> std::result::Result<Ended, String> {
    let loader: Vec<&str> = record
        .lines
        .iter()
        .filter_map(|line| line.strip_prefix(LOADER))
        .collect();
    let kernel: Vec<&str> = record.kernel().collect();
    // Each line that names a place, and how many lines of ours come after it.
    let mut named: Vec<(Ended, usize)> = Vec::new();
    if loader.is_empty() && kernel.is_empty() {
        let told = if record.lines.is_empty() {
            format!(
                "It ended before {PRODUCT} had finished: it wrote no record in 2 minutes, so the start file ended it."
            )
        } else {
            format!(
                "It ended before {PRODUCT} had started: QEMU's firmware never started it. \
                 Nothing new came for 2 minutes, so the start file ended it."
            )
        };
        let ended = Ended {
            place: Place::Nothing,
            told,
            quoted: None,
        };
        named.push((ended, 0));
    }
    for (at, line) in loader.iter().enumerate() {
        if loader_lacks(line) {
            let quoted = if line.chars().count() > QUOTED {
                line.chars().take(QUOTED - 3).chain("...".chars()).collect()
            } else {
                (*line).to_owned()
            };
            let ended = Ended {
                place: Place::Loader,
                told: format!(
                    "It ended before {PRODUCT} had started: its loader could not get the memory it needs. \
                     Its record, intuence-log.txt, says: {quoted}"
                ),
                quoted: Some(quoted),
            };
            named.push((ended, loader.len() - at - 1 + kernel.len()));
        }
    }
    for (at, line) in kernel.iter().enumerate() {
        if let Some((place, told)) = kernel_lacks(line) {
            let ended = Ended {
                place,
                told,
                quoted: None,
            };
            named.push((ended, kernel.len() - at - 1));
        }
    }
    let last = kernel.last().or(loader.last()).unwrap_or(&"");
    match (named.pop(), named.len()) {
        (Some((ended, 0)), 0) => Ok(ended),
        (Some((ended, after)), 0) => Err(format!(
            "the record names an ending {}, but {after} more lines of ours come after that, the last of them {last:?}",
            ended.place.words()
        )),
        (None, _) => Err(format!(
            "the record names none of the four places; its last line of ours is {last:?}"
        )),
        (Some(_), more) => Err(format!(
            "the record names an ending {} times, and not once",
            more + 1
        )),
    }
}

impl Ended {
    /// What is wrong with the terminal of this start: nothing, if it says this place's words, no other's, and what
    /// to do next. `changed` is the number that the start file itself was given, or `None` where the memory was
    /// changed behind its back.
    #[must_use]
    pub fn wrong(&self, terminal: &str, changed: Option<u32>) -> Vec<String> {
        let mut wrong = Vec::new();
        let mut asks = |right: bool, words: String| {
            if !right {
                wrong.push(words);
            }
        };
        let says = |words: &str| start::says(terminal, words);
        asks(
            says(&self.told),
            format!("the terminal does not say {:?}", self.told),
        );
        // The line is a row of its own, so a longer one that only begins like it is not taken for it.
        if let Some(quoted) = &self.quoted {
            asks(
                terminal.lines().any(|row| row.trim() == quoted),
                format!("the terminal has no row {quoted:?}"),
            );
        }
        for place in Place::ALL {
            asks(
                place == self.place || !place.marks().iter().any(|mark| says(mark)),
                format!("the terminal speaks of an ending {}", place.words()),
            );
        }
        // Where nothing of ours ran, nobody can know that memory was the reason.
        for reason in ["memory", "should be enough"] {
            asks(
                self.place != Place::Nothing || !says(reason),
                format!("the terminal says {reason:?}, though nothing of ours ran"),
            );
        }
        let started_with = |mib: u32| {
            format!(
                "It was started with {mib} MiB. The start file gives it {GIVEN} MiB: \
                 start it again from the start file, unchanged."
            )
        };
        if let Some(mib) = changed {
            asks(
                says(&started_with(mib)),
                format!("the terminal does not say {:?}", started_with(mib)),
            );
            asks(
                !start::says_after(terminal, &self.told, "report it"),
                "the terminal asks for a report, though the start file was changed".to_owned(),
            );
        } else {
            asks(
                !says("It was started with "),
                "the terminal says that the start file was changed".to_owned(),
            );
            let next = match self.place {
                Place::Nothing => "Please try again: each start is a new one.".to_owned(),
                _ => format!("The start file gave it {GIVEN} MiB, which should be enough."),
            };
            asks(says(&next), format!("the terminal does not say {next:?}"));
        }
        wrong
    }
}

/// Gives `start.sh` in `folder` another number of MiB, as a person who edits it does, and `MANIFEST.txt` the file's
/// new checksum, since the start file would call itself damaged otherwise. The memory is shared between two nodes, so
/// an odd number is refused.
pub fn give_less(folder: &Path, mib: u32) -> Result<()> {
    if !mib.is_multiple_of(2) {
        return error(format!("{mib} MiB can't be shared between two nodes"));
    }
    let (file, manifest) = (folder.join("start.sh"), folder.join("MANIFEST.txt"));
    let sum = system::sha256(&file)?;
    let mut text = std::fs::read_to_string(&file)?;
    let half = |mib: u32| format!(",size={}M ", mib / 2);
    for (from, to, times) in [
        (format!(" -m {GIVEN}M "), format!(" -m {mib}M "), 1),
        (half(GIVEN), half(mib), 2),
    ] {
        let found = text.matches(&from).count();
        if found != times {
            return error(format!(
                "start.sh has {from:?} {found} times, and not {times}"
            ));
        }
        text = text.replace(&from, &to);
    }
    let sums = std::fs::read_to_string(&manifest)?;
    if sums.matches(&sum).count() != 1 {
        return error("MANIFEST.txt doesn't have start.sh's checksum once");
    }
    std::fs::write(&file, text)?;
    std::fs::write(&manifest, sums.replace(&sum, &system::sha256(&file)?))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::start_sh;

    /// The last lines of real records: 64 MiB on 2026-12-31, 64 MiB with an older kernel on 2026-12-30, and 96 MiB on
    /// 2026-12-31. The firmware's lines are those that lane A noted for 48 MiB on 2026-12-23.
    const IN_THE_LOADER: &str = "\
intuence-boot: kernel verified: 10 sections, boot info 0.9, entry RVA 0x6d000
intuence-boot: cannot allocate 1806 pages for the kernel
This start has stopped, for the reason above. Nothing more will happen here.
Close this window, or leave full screen. The start file then says what to do.
";
    const AT_THE_TABLES: &str = "\
intuence-boot: exiting boot services; entering the Framekernel
intuence-kernel: no usable region can hold the 737-page frame bitmap and table pool
intuence-kernel: too little memory: 50 MiB at most, and the checks need 104 MiB
";
    const IN_THE_MEASURING: &str = "\
intuence-boot: exiting boot services; entering the Framekernel
intuence-kernel: boot refused: memory objects failed; the kernel stops rather than run without them (ADR-0013)
intuence-kernel: too little memory: 79 MiB free as the checks began, and they need 104 MiB
";
    const FIRMWARE_ALONE: &str = "BdsDxe: No bootable option or device was found.\n";
    const RECORDS: [(&str, Place); 5] = [
        ("", Place::Nothing),
        (FIRMWARE_ALONE, Place::Nothing),
        (IN_THE_LOADER, Place::Loader),
        (AT_THE_TABLES, Place::FirstTables),
        (IN_THE_MEASURING, Place::Measuring),
    ];
    const LINE: &str = "cannot allocate 1806 pages for the kernel";
    /// The loader's line where it had no memory for the program's file alone. It starts the kernel after that.
    const NO_PROGRAM: &str = "intuence-boot: no program: \\EFI\\INTUENCE\\FIRST.PROGRAM: the file cannot be read: EFI_OUT_OF_RESOURCES\n";

    /// What `start.sh` says at the end of the start with the record `at` of [`RECORDS`], from its own rows. `changed`
    /// is the number that it was given itself.
    fn terminal(at: usize, changed: Option<u32>) -> String {
        let values = [
            (
                "${ended%.}",
                "It ended before Intuence Operating System had finished",
            ),
            (
                "$ended",
                "It ended before Intuence Operating System had finished.",
            ),
            ("@QUIET_WORDS@", "2 minutes"),
            ("@GIVEN_MIB@", "512"),
            ("$version", "11.2.0"),
        ];
        let rows = |rows: &[&str], figures: &[(&str, &str)]| {
            start_sh::rows(rows, &[figures, &values[..]].concat())
        };
        let how = "START-HERE.txt says how.";
        let again = "Please try again: each start is a new one.";
        let (said, next) = match at {
            0 => (
                rows(
                    &[
                        "${ended%.}: it wrote no record in",
                        "@QUIET_WORDS@, so the start file ended it.",
                    ],
                    &[],
                ),
                rows(
                    &[
                        again,
                        "If it happens again, please report it, with your QEMU's version, $version.",
                        how,
                    ],
                    &[],
                ),
            ),
            1 => (
                rows(
                    &[
                        "It ended before @NAME@ had started: QEMU's firmware never",
                        "started it. Nothing new came for @QUIET_WORDS@, so the start file ended it.",
                    ],
                    &[],
                ),
                rows(
                    &[
                        again,
                        "If it happens again, please keep @LOG@ and report it, with your",
                        "QEMU's version, $version. START-HERE.txt says how.",
                    ],
                    &[],
                ),
            ),
            _ => {
                let said = match at {
                    2 => {
                        rows(
                            &[
                                "It ended before @NAME@ had started: its loader could not",
                                "get the memory it needs. Its record, @LOG@, says:",
                            ],
                            &[],
                        ) + &format!("  {LINE}\n")
                    }
                    3 => rows(
                        &[
                            "$ended Its record,",
                            "@LOG@, says it had too little memory: it could use ${figures% *} MiB at most,",
                            "where its checks need ${figures#* } MiB.",
                        ],
                        &[("${figures% *}", "50"), ("${figures#* }", "104")],
                    ),
                    _ => rows(
                        &[
                            "$ended Its record,",
                            "@LOG@, says it had too little memory: ${figures% *} MiB free as its checks",
                            "began, where they need ${figures#* } MiB.",
                        ],
                        &[("${figures% *}", "79"), ("${figures#* }", "104")],
                    ),
                };
                let enough = [
                    "The start file gave it @GIVEN_MIB@ MiB, which should be enough. Please keep",
                    "@LOG@ and report it, with your QEMU's version, $version.",
                    how,
                ];
                (said, rows(&enough, &[]))
            }
        };
        let next = match changed {
            None => next,
            Some(mib) => rows(
                &[
                    "It was started with $given MiB. The start file gives it @GIVEN_MIB@ MiB: start it again",
                    "from the start file, unchanged.",
                ],
                &[("$given", &mib.to_string())],
            ),
        };
        format!(
            "To leave before, press Ctrl+C. If nothing happens, press it again.\n\n{said}{next}"
        )
    }

    fn ended(record: &str) -> std::result::Result<Ended, String> {
        ended_at(&Record::parse(record.as_bytes()))
    }

    /// Whether a start with this record and this terminal passes. `changed` as for [`Ended::wrong`].
    fn passes(record: &str, terminal: &str, changed: Option<u32>) -> bool {
        ended(record).is_ok_and(|ended| ended.wrong(terminal, changed).is_empty())
    }

    #[test]
    fn each_place_has_its_own_words_and_no_other_s_count() {
        // What was done to the start file, and what the terminal says of it.
        let changes = [
            (None, None),
            (Some(64), Some(64)),
            (None, Some(64)),
            (Some(64), None),
            (Some(64), Some(48)),
        ];
        for (at, (record, place)) in RECORDS.iter().enumerate() {
            assert_eq!(ended(record).unwrap().place, *place);
            for told in 0..RECORDS.len() {
                for (given, says) in changes {
                    // It passes only with its own place's words, and only if they say what was done to the start file.
                    let right = told == at && given == says;
                    let terminal = terminal(told, says);
                    assert_eq!(
                        passes(record, &terminal, given),
                        right,
                        "{place:?}, {given:?}: {terminal}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_right_words_with_wrong_ones_beside_them_fail() {
        for (at, (record, place)) in RECORDS.iter().enumerate() {
            let (right, changed) = (terminal(at, None), terminal(at, Some(64)));
            // Another place's words, in a message of their own. The two records without a line of ours are one place.
            for (other, (_, others)) in RECORDS.iter().enumerate() {
                let both = format!("{right}\n{}", terminal(other, None));
                assert_eq!(passes(record, &both, None), place == others, "{both}");
            }
            // The start file was changed, and a report is asked for. And it was not, and is said to be.
            let report = format!("{changed}Please keep intuence-log.txt and report it.\n");
            assert!(!passes(record, &report, Some(64)), "{report}");
            assert!(!passes(record, &format!("{right}\n{changed}"), None));
            // Nothing of ours ran, so nobody can know that it was the memory.
            for guess in [
                "It may have had less memory than it needs.",
                "The start file gave it 512 MiB, which should be enough.",
            ] {
                let said = format!("{right}{guess}\n");
                let ours = *place != Place::Nothing;
                assert_eq!(passes(record, &said, None), ours, "{place:?}: {guess}");
            }
        }
    }

    #[test]
    fn the_record_names_exactly_one_place_and_ends_with_it() {
        let no_place = [
            // The loader ended for another reason, though one of them has the firmware's word for memory.
            IN_THE_LOADER.replace(
                LINE,
                "cannot read \\EFI\\INTUENCE\\KERNEL.VNBF: EFI_NOT_FOUND",
            ),
            IN_THE_LOADER.replace(LINE, "made up: EFI_OUT_OF_RESOURCES"),
            // It went on after its line on the memory.
            IN_THE_LOADER.replace(LINE, &format!("{LINE}\nintuence-boot: made up")),
            // The kernel wrote a line after the loader's, or before it.
            format!("{IN_THE_LOADER}intuence-kernel: made up\n"),
            format!("intuence-kernel: made up\n{IN_THE_LOADER}"),
            // Two places, or one of them twice.
            format!("{IN_THE_LOADER}{AT_THE_TABLES}"),
            format!("{AT_THE_TABLES}{IN_THE_MEASURING}"),
            format!("{IN_THE_MEASURING}{IN_THE_MEASURING}"),
            // The kernel went on after it, or named no memory, or in words that nobody knows.
            format!("{IN_THE_MEASURING}intuence-kernel: made up\n"),
            "intuence-kernel: made up\n".to_owned(),
            AT_THE_TABLES.replace("50 MiB at most", "50 MiB"),
            // The loader had no memory for the program's file. That ends no start.
            NO_PROGRAM.to_owned(),
            format!("{NO_PROGRAM}intuence-kernel: made up\n"),
        ];
        for record in no_place {
            assert!(ended(&record).is_err(), "{record}");
        }
        // The loader's other lines on memory: on the kernel's file, and one without a number of pages.
        for other in [
            "cannot read \\EFI\\INTUENCE\\KERNEL.VNBF: EFI_OUT_OF_RESOURCES",
            "cannot allocate the kernel stack",
        ] {
            let record = IN_THE_LOADER.replace(LINE, other);
            assert_eq!(ended(&record).unwrap().place, Place::Loader, "{other}");
            assert!(passes(
                &record,
                &terminal(2, None).replace(LINE, other),
                None
            ));
        }
        // Without the program's file a start goes on, and ends where it would have ended with it.
        for (at, (record, place)) in RECORDS.iter().enumerate().skip(2) {
            let record = format!("{NO_PROGRAM}{record}");
            assert_eq!(ended(&record).unwrap().place, *place, "{record}");
            assert!(passes(&record, &terminal(at, None), None), "{record}");
        }
    }

    #[test]
    fn the_terminal_says_the_reason_and_quotes_the_record_s_own_line_or_figures() {
        let right = terminal(2, None);
        for (from, to) in [
            ("get the memory it needs", "go on"),
            (LINE, "cannot allocate 9 pages for the kernel"),
            (LINE, "cannot allocate 1806 pages for the kernel's stack"),
        ] {
            assert!(
                !passes(IN_THE_LOADER, &right.replace(from, to), None),
                "{to}"
            );
        }
        for (at, record, figure) in [(3, AT_THE_TABLES, "50"), (4, IN_THE_MEASURING, "79")] {
            for figure in [figure, "104"] {
                let other = terminal(at, None).replace(&format!("{figure} MiB"), "77 MiB");
                assert!(!passes(record, &other, None), "{other}");
            }
        }
        // Of a line that is too long, the start file says the beginning.
        let long = format!("cannot allocate 9 pages for {}", "x".repeat(60));
        let short = format!("cannot allocate 9 pages for {}...", "x".repeat(45));
        let record = IN_THE_LOADER.replace(LINE, &long);
        assert!(passes(&record, &right.replace(LINE, &short), None));
        assert!(!passes(&record, &right.replace(LINE, &long), None));
    }

    #[test]
    fn a_start_file_that_gives_less_has_its_new_checksum_in_the_manifest() {
        let folder = system::temporary("less-memory").unwrap();
        let (file, manifest) = (folder.join("start.sh"), folder.join("MANIFEST.txt"));
        let machine = "    -m 512M \\\n    -object ram,id=0,size=256M \\\n    -object ram,id=1,size=256M \\\n";
        std::fs::write(&file, machine).unwrap();
        std::fs::write(
            &manifest,
            format!("{}  start.sh\n", system::sha256(&file).unwrap()),
        )
        .unwrap();
        assert!(give_less(&folder, 65).is_err());
        give_less(&folder, 64).unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        assert_eq!(text, machine.replace("512M", "64M").replace("256M", "32M"));
        assert_eq!(
            std::fs::read_to_string(&manifest).unwrap(),
            format!("{}  start.sh\n", system::sha256(&file).unwrap())
        );
        // It is no longer the file as it came, so a second change finds nothing to change, and changes nothing.
        assert!(give_less(&folder, 48).is_err());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), text);
        // A manifest without the file's checksum.
        std::fs::write(&file, machine).unwrap();
        assert!(give_less(&folder, 64).is_err());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), machine);
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
