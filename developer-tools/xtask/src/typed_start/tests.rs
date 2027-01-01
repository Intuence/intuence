//! The steps against a machine that is made up, on a clock of its own, and the record's lines by themselves.

use framekernel::alpha_page::{Became, Memory, TYPING_PROGRAM};
use framekernel::freed::Counts;
use framekernel::heap::HeapStats;

use super::*;
use crate::screen::parse_ppm;

/// The made-up screen's size in pixels.
const SIZE: (u32, u32) = (6, 4);

/// The made-up program's pages: each has one pixel in a place of its own.
#[expect(clippy::unnecessary_wraps, reason = "it stands for a `Draws`")]
fn draws(moment: Moment, width: u32, height: u32) -> Result<Vec<u32>> {
    let mut page = vec![0xFF10_2030; width as usize * height as usize];
    page[moment as usize] = 0xFFA0_B0C0;
    Ok(page)
}

fn image(pixels: &[u32]) -> Image {
    let mut ppm = format!("P6\n{} {}\n255\n", SIZE.0, SIZE.1).into_bytes();
    for pixel in pixels {
        ppm.extend_from_slice(&pixel.to_be_bytes()[1..]);
    }
    parse_ppm(&ppm).unwrap()
}

/// What is wrong with the made-up machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Wrong {
    Nothing,
    /// The program never draws.
    Black,
    /// One of the page's pixels has another colour, which differs in one bit.
    OnePixel,
    /// One key of the word is lost.
    LostKey,
    /// The first Esc ends the program at once.
    FirstEscEnds,
    /// The program ends by itself while the question stands.
    EndsAtTheQuestion,
    /// The second Esc counts only if the question has stood for longer than the steps wait.
    LateQuestion,
    /// The kernel says that the program's memory isn't free.
    MemoryKept,
    /// The kernel says nothing of the memory.
    NoMemoryLine,
    /// The kernel stops while the program runs.
    Stops,
    /// QEMU uses the keyboard's mouse from the beginning.
    MouseFromTheStart,
    /// QEMU uses the tablet first, and that mouse once the word is typed.
    MouseLater,
    /// QEMU names two devices as the current one.
    TwoCurrent,
    /// QEMU names no pointing device.
    NoPointer,
    /// The secure attention key does nothing.
    DeafToTheKeys,
    /// Behind that key the kernel says something of the program's memory too.
    MemoryAfterTheKeys,
    /// That key ends the program, as Esc would, and doesn't take the screen back.
    KeysEndIt,
    /// QEMU's list has the tablet alone.
    NoMouse,
    /// QEMU goes on with the tablet when it's told to use the mouse.
    KeepsTheTablet,
    /// QEMU goes on with the mouse when it's told to use the tablet again.
    KeepsTheMouse,
    /// QEMU names no device as the current one when it's told to use the mouse.
    NoneForTheMouse,
    /// The first Esc ends the program, and the record says so only once the steps have waited.
    EndsLate,
    /// The line that the program was started gets its end only after the first page.
    LateLineEnd,
    /// It never gets it.
    NoLineEnd,
}

/// The steps with the made-up pages, and a program that is left with Esc.
const STEPS: By = By {
    draws,
    ..By::PACKAGE
};

/// The same, and the person leaves with the secure attention key.
const LEFT_BY_THE_KEYS: By = By {
    leaving: Leaving::Attention,
    ..STEPS
};

/// A computer in which the program runs. Its clock goes on by what the steps wait.
struct MadeUp {
    wrong: Wrong,
    now: Duration,
    record: String,
    letters: usize,
    /// When the question came to the screen.
    question: Option<Duration>,
    over: bool,
    /// The devices that QEMU was told to use, in turn.
    told: Vec<u32>,
}

impl MadeUp {
    fn new(wrong: Wrong) -> Self {
        Self {
            wrong,
            now: Duration::from_secs(5),
            record: format!("a line before\n{CHECKS_ENDED_LINE}\n{STARTED}\n"),
            letters: 0,
            question: None,
            over: false,
            told: Vec::new(),
        }
    }

    fn end(&mut self) {
        self.over = true;
        self.record += ENDS[1];
        self.record += "\n";
        match self.wrong {
            Wrong::NoMemoryLine => {}
            Wrong::MemoryKept => {
                self.record += TYPING_PROGRAM;
                self.record += Memory::NOT_ACCOUNTED_FOR;
                self.record += "\n";
            }
            _ => {
                self.record += ENDS[2];
                self.record += "\n";
            }
        }
    }

    /// The secure attention key came.
    fn attention(&mut self) {
        match self.wrong {
            Wrong::DeafToTheKeys => return,
            Wrong::KeysEndIt => return self.end(),
            _ => {}
        }
        self.over = true;
        self.record += TAKEN_BACK[1];
        self.record += "\n";
        if self.wrong == Wrong::MemoryAfterTheKeys {
            self.record += ENDS[2];
            self.record += "\n";
        }
    }
}

impl Machine for MadeUp {
    fn look(&mut self) -> Result<Image> {
        let moment = match (self.question, self.letters) {
            (Some(_), _) => Moment::Question,
            (None, 6) => Moment::Word,
            (None, _) => Moment::Empty,
        };
        let mut page = draws(moment, SIZE.0, SIZE.1)?;
        match self.wrong {
            Wrong::OnePixel => page[23] ^= 1,
            Wrong::Black => page.fill(0),
            _ if self.now < Duration::from_secs(6) || self.over => page.fill(0),
            _ => {}
        }
        if self.wrong == Wrong::EndsAtTheQuestion
            && self
                .question
                .is_some_and(|at| self.now > at + Duration::from_millis(200))
            && !self.over
        {
            self.end();
        }
        Ok(image(&page))
    }

    fn press(&mut self, keys: &[(&str, u64)]) -> Result {
        for &(key, pause) in keys {
            let stood = self.question.map(|at| self.now.saturating_sub(at));
            match (key, stood) {
                ("sendkey esc", None) => {
                    self.question = Some(self.now);
                    if self.wrong == Wrong::FirstEscEnds {
                        self.end();
                    }
                }
                ("sendkey esc", Some(stood)) => {
                    let has_to = if self.wrong == Wrong::LateQuestion {
                        QUESTION_STANDS * 2
                    } else {
                        Duration::from_millis(300)
                    };
                    if stood >= has_to && !self.over {
                        self.end();
                    }
                }
                ("sendkey ctrl-alt-delete", _) => self.attention(),
                _ if self.wrong == Wrong::LostKey && self.letters == 5 => {}
                _ => self.letters += 1,
            }
            self.now += Duration::from_millis(pause);
        }
        if self.wrong == Wrong::Stops {
            self.record += "intuence-kernel: panic: made up\n";
        }
        Ok(())
    }

    fn pointers(&mut self) -> Result<Vec<String>> {
        self.now += Duration::from_millis(10);
        let (tablet, mouse) = match (self.wrong, &self.told[..]) {
            (Wrong::NoPointer, _) => return Ok(Vec::new()),
            (Wrong::TwoCurrent, _) => ("* ", "* "),
            (Wrong::MouseFromTheStart, _) => ("", "* "),
            (Wrong::MouseLater, _) if self.letters > 0 => ("", "* "),
            (Wrong::KeepsTheTablet, _) => ("* ", ""),
            (Wrong::NoneForTheMouse, [.., 3]) => ("", ""),
            (Wrong::KeepsTheMouse, [3, ..]) | (_, [.., 3]) => ("", "* "),
            _ => ("* ", ""),
        };
        let tablet = format!("{tablet}Mouse #1: QEMU HID Tablet (absolute)");
        if self.wrong == Wrong::NoMouse {
            return Ok(vec![tablet]);
        }
        Ok(vec![format!("{mouse}Mouse #3: QEMU PS/2 Mouse"), tablet])
    }

    fn point_with(&mut self, number: u32) -> Result {
        self.now += Duration::from_millis(10);
        self.told.push(number);
        Ok(())
    }

    fn record(&mut self) -> Result<String> {
        let late = Duration::from_millis(430);
        if self.wrong == Wrong::EndsLate
            && self.question.is_some_and(|at| self.now > at + late)
            && !self.over
        {
            self.end();
        }
        let half = match self.wrong {
            Wrong::NoLineEnd => true,
            Wrong::LateLineEnd => self.now < Duration::from_secs(7),
            _ => false,
        };
        Ok(if half {
            self.record.trim_end().into()
        } else {
            self.record.clone()
        })
    }

    fn wait(&mut self, time: Duration) {
        self.now += time;
    }

    fn now(&self) -> Duration {
        self.now
    }
}

#[test]
fn a_program_that_does_what_it_should_is_typed_into_and_ended() {
    let mut machine = MadeUp::new(Wrong::Nothing);
    assert_eq!(type_into(&mut machine, STEPS), Ok(()));
    assert_eq!((machine.letters, machine.over), (6, true));
    // The mouse by hand, and then the tablet again.
    assert_eq!(machine.told, [3, 1]);
    // Nothing is wrong with a line whose end comes a second after its words.
    let mut late = MadeUp::new(Wrong::LateLineEnd);
    assert_eq!(type_into(&mut late, STEPS), Ok(()));
}

/// Left with the secure attention key, the program is typed into in the same way, and never asked whether it should end.
/// Each fault behind that key has its own words, and a start left with Esc has none of its lines.
#[test]
fn a_program_that_is_left_with_the_secure_attention_key_is_taken_back() {
    let mut machine = MadeUp::new(Wrong::Nothing);
    assert_eq!(type_into(&mut machine, LEFT_BY_THE_KEYS), Ok(()));
    assert_eq!((machine.letters, machine.over), (6, true));
    assert_eq!(machine.question, None);
    for (wrong, says) in [
        (
            Wrong::DeafToTheKeys,
            "within 180 s after the secure attention key the record got no line \"intuence-kernel: alpha: typing program: taken back\"",
        ),
        (
            Wrong::MemoryAfterTheKeys,
            "stand 3 lines, and not 2; the first too many is \"intuence-kernel: alpha: typing program: all its memory is free again\"",
        ),
        (
            Wrong::KeysEndIt,
            "stands \"intuence-kernel: alpha: typing program: ended by itself\", where \"intuence-kernel: alpha: typing program: taken back\" is due",
        ),
        (
            Wrong::LostKey,
            "the program's page with what was typed was not on the screen within 60 s: 2 of 24 pixels",
        ),
    ] {
        let said = type_into(&mut MadeUp::new(wrong), LEFT_BY_THE_KEYS).unwrap_err();
        assert!(said.contains(says), "{wrong:?}: {said}");
    }
    // The whole record goes by the same lines, and neither way of leaving has the other's.
    assert_eq!(
        TAKEN_BACK[1],
        format!("{TYPING_PROGRAM}{}", Became::TakenBack)
    );
    let (left, ended) = (record(HELD, &TAKEN_BACK), record(HELD, &ENDS));
    assert_eq!(super::check(&left, LEFT_BY_THE_KEYS), Ok(()));
    assert!(super::check(&left, STEPS).is_err());
    assert!(super::check(&ended, LEFT_BY_THE_KEYS).is_err());
    let begun = super::check(&record(HELD, &TAKEN_BACK[..1]), LEFT_BY_THE_KEYS).unwrap_err();
    assert_eq!(begun, format!("the record has no line {:?}", TAKEN_BACK[1]));
}

/// Each of these is a failure, by its own words and at its own step.
#[test]
fn each_fault_has_its_own_words() {
    for (wrong, says) in [
        (
            Wrong::Black,
            "the program's empty page was not on the screen within 60 s: 24 of 24 pixels are not the page's; the first, at 0, 0, is 0x000000 and not 0xa0b0c0",
        ),
        (
            Wrong::OnePixel,
            "the program's empty page was not on the screen within 60 s: 1 of 24 pixels are not the page's; the first, at 5, 3, is 0x102031 and not 0x102030",
        ),
        (
            Wrong::LostKey,
            "the program's page with what was typed was not on the screen within 60 s: 2 of 24 pixels",
        ),
        (
            Wrong::FirstEscEnds,
            "the program had ended when the program's question whether it should end was due on the screen",
        ),
        (
            Wrong::EndsAtTheQuestion,
            "the program had ended when the program's question whether it should end was due on the screen",
        ),
        (
            Wrong::LateQuestion,
            "within 180 s after the second Esc the record got no line \"intuence-kernel: alpha: typing program: ended by itself\"",
        ),
        (
            Wrong::MemoryKept,
            "stands \"intuence-kernel: alpha: typing program: its memory could not be fully accounted for\", where \"intuence-kernel: alpha: typing program: all its memory is free again\" is due",
        ),
        (
            Wrong::NoMemoryLine,
            "within 180 s after the second Esc the record got no line \"intuence-kernel: alpha: typing program: all its memory is free again\"",
        ),
        (
            Wrong::Stops,
            "stands \"intuence-kernel: panic: made up\", where \"intuence-kernel: alpha: typing program: ended by itself\" is due",
        ),
        (
            Wrong::MouseFromTheStart,
            "at the program's empty page, QEMU doesn't use a pointing device that says where it is, so a click in its window would take the person's own pointer: [\"* Mouse #3: QEMU PS/2 Mouse\", \"Mouse #1: QEMU HID Tablet (absolute)\"]",
        ),
        (
            Wrong::MouseLater,
            "at the program's question whether it should end, QEMU doesn't use a pointing device that says where it is",
        ),
        (
            Wrong::TwoCurrent,
            "at the program's empty page, QEMU doesn't use a pointing device that says where it is, so a click in its window would take the person's own pointer: [\"* Mouse #3: QEMU PS/2 Mouse\", \"* Mouse #1: QEMU HID Tablet (absolute)\"]",
        ),
        (
            Wrong::NoPointer,
            "at the program's empty page, QEMU doesn't use a pointing device that says where it is, so a click in its window would take the person's own pointer: []",
        ),
        (
            Wrong::NoMouse,
            "QEMU's list has no mouse of the keyboard's beside the device that it uses: [\"* Mouse #1: QEMU HID Tablet (absolute)\"]",
        ),
        (
            Wrong::KeepsTheTablet,
            "QEMU was told to use its device 3, the keyboard's mouse, and the look at its pointing device didn't name that: Ok(())",
        ),
        (
            Wrong::KeepsTheMouse,
            "at the program's question whether it should end, QEMU doesn't use a pointing device that says where it is, so a click in its window would take the person's own pointer: [\"* Mouse #3: QEMU PS/2 Mouse\", \"Mouse #1: QEMU HID Tablet (absolute)\"]",
        ),
        (
            Wrong::NoneForTheMouse,
            "QEMU was told to use its device 3, the keyboard's mouse, and the look at its pointing device didn't name that: Err(\"at the program's question",
        ),
        (
            Wrong::EndsLate,
            "the program had ended when the program's question whether it should end was due on the screen",
        ),
        (
            Wrong::NoLineEnd,
            "the program's empty page was not on the screen within 60 s: the record has no line \"intuence-kernel: alpha: typing program: started\"",
        ),
    ] {
        let said = type_into(&mut MadeUp::new(wrong), STEPS).unwrap_err();
        assert!(said.contains(says), "{wrong:?}: {said}");
    }
}

/// A screen of another size than the page is never the page, and one without pixels is none.
#[test]
fn a_page_of_another_size_is_refused() {
    let page = draws(Moment::Word, SIZE.0, SIZE.1).unwrap();
    let shown = image(&page);
    assert_eq!(same_page(&shown, &page), Ok(()));
    let longer = [page.as_slice(), &[0]].concat();
    for other in [&page[1..], &longer[..], &[][..]] {
        assert!(same_page(&shown, other).is_err(), "{}", other.len());
    }
}

/// The word's keys spell the word.
#[test]
fn the_keys_are_the_word_s() {
    let spelt: String = WORD_KEYS
        .iter()
        .map(|(key, _)| key.strip_prefix("sendkey ").unwrap())
        .collect();
    assert_eq!(spelt, WORD);
}

/// The three lines, and the form of the one before the verdict, are the kernel's own.
#[test]
fn the_lines_are_the_kernel_s() {
    let kernel_s = [
        Became::Started.to_string(),
        Became::EndedByItself.to_string(),
        Memory::Free.to_string(),
    ];
    assert_eq!(
        ENDS.map(String::from),
        kernel_s.map(|line| format!("{TYPING_PROGRAM}{line}"))
    );
    assert!(TYPING_PROGRAM.starts_with("intuence-kernel: "));

    let counts = |frames, stacks| Counts::new(&HeapStats::default(), frames, stacks, 9);
    let held = counts(10, 3).more_than(counts(17, 2));
    let record = record(&held.to_string(), &ENDS);
    assert_eq!(check(&record), Ok(()), "{record}");
}

/// A record that has all it has to, with what the ready program holds, and `behind` the checks' last line.
fn record(held: &str, behind: &[&str]) -> String {
    let mut record = format!(
        "{WAITS}{held}\n{MAPPED}3 and 10, read and write 2 and 7, read and execute 1 and 3; none to write and to execute\n{BOOT_VERDICT}passed\n{CHECKS_ENDED_LINE}\n"
    );
    for line in behind {
        record += line;
        record.push('\n');
    }
    record
}

/// [`super::check`] for the package's kernel, which has no line of its own.
fn check(record: &str) -> Result {
    super::check(record, By::PACKAGE)
}

/// What the ready program holds, as [`record`] can have it.
const HELD: &str =
    "4096 bytes of the heap, 7 frames, 1 kernel stacks and 65536 bytes that pay for processes";

/// Behind the checks' last line the three lines stand, whole, once and in their order, and no other. That last line is
/// there once. A line that has only begun to come is none yet.
#[test]
fn behind_the_last_line_stand_the_three_and_nothing_else() {
    let [started, ended, free] = ENDS;
    assert_eq!(check(&record(HELD, &ENDS)), Ok(()));
    for come in 0..=3 {
        let mut so_far = record(HELD, &ENDS[..come]);
        assert_eq!(behind(&so_far), Ok(come));
        so_far += "intuence-kernel: al";
        assert_eq!(behind(&so_far), Ok(come), "a line that has only begun");
        if come < 3 {
            let said = check(&record(HELD, &ENDS[..come])).unwrap_err();
            assert_eq!(said, format!("the record has no line {:?}", ENDS[come]));
        }
    }
    for (lines, says) in [
        (&[ended, started, free][..], "where"),
        (&[started, free, ended], "where"),
        (&[started, started, ended, free], "where"),
        (
            &[started, "intuence-kernel: something", ended, free],
            "where",
        ),
        (
            &[started, ended, free, "a"],
            "stand 4 lines, and not 3; the first too many is \"a\"",
        ),
        (&[started, ended, free, free, "a"], "stand 5 lines"),
        (
            &[started, ended, free, CHECKS_ENDED_LINE],
            "the first too many is",
        ),
        (&[CHECKS_ENDED_LINE, started, ended, free], "where"),
        (
            &["intuence-kernel: alpha: typing program: started "],
            "where",
        ),
    ] {
        let said = check(&record(HELD, lines)).unwrap_err();
        assert!(said.contains(says), "{lines:?}: {said}");
    }
    let without = record(HELD, &ENDS).replace(CHECKS_ENDED_LINE, "another line");
    assert!(behind(&without).unwrap_err().contains("has no line"));
}

/// A start whose program the kernel didn't start has nothing behind the checks' last line. One that was ended at any
/// moment may have the first of the three lines there, as many as had come. Neither may have another line, and in both the
/// program lay ready.
#[test]
fn a_start_that_ended_early_has_only_what_had_come() {
    for come in 0..=3 {
        let so_far = record(HELD, &ENDS[..come]);
        assert_eq!(check_so_far(&so_far), Ok(()));
        let said = match come {
            0 => Ok(()),
            _ => Err(format!(
                "the program was not to be started, and behind the checks' last line stand {come} lines about it"
            )),
        };
        assert_eq!(check_never_started(&so_far), said);
    }
    for check in [check_never_started, check_so_far] {
        let other = check(&record(HELD, &["intuence-kernel: something"])).unwrap_err();
        assert!(other.contains("where"), "{other}");
        let nothing_held = check(&record("nothing", &[])).unwrap_err();
        assert!(nothing_held.contains("cannot be read"), "{nothing_held}");
    }
}

/// A finished record ends with a whole line. One that breaks off in a line is refused, though all lines before that are right:
/// the kernel may have stopped there. While a start still runs, or where it was ended, such a line is only not there yet.
#[test]
fn a_finished_record_ends_with_a_whole_line() {
    let begun = "intuence-kernel: pan";
    let refused = Err("the record ends in the middle of a line".to_string());
    assert_eq!(check(&(record(HELD, &ENDS) + begun)), refused);
    assert_eq!(check_never_started(&(record(HELD, &[]) + begun)), refused);
    assert_eq!(check_so_far(&(record(HELD, &ENDS[..1]) + begun)), Ok(()));
}

/// A kernel's own lines behind the checks' last line are left out, and no other line: not one of the same words before
/// that line, not one that has only begun, and not one that its test refuses.
#[test]
fn a_kernel_s_own_lines_are_left_out_behind_the_last_line_alone() {
    let own: fn(&str) -> bool = |line| line == "its own";
    let [started, ended, free] = ENDS;
    let whole = record(HELD, &[started, "its own", ended, free, "its own"]);
    let without_them = record(HELD, &ENDS);
    assert_eq!(without(&whole, own), without_them);
    let by = |own| By { own, ..By::PACKAGE };
    assert_eq!(super::check(&whole, by(own)), Ok(()));
    // A line of the kernel's own may not have what was typed either.
    let typed: fn(&str) -> bool = |line| line == "its own" || line.contains(WORD);
    let told = format!("{whole}{WORD}\n");
    assert_eq!(without(&told, typed), without_them);
    assert!(
        super::check(&told, by(typed))
            .unwrap_err()
            .contains("what was typed")
    );
    // The control: the same record isn't right as it stands, and nothing is left out for the package's kernel.
    assert!(check(&whole).is_err());
    assert_eq!(without(&whole, By::PACKAGE.own), whole);
    // With the UART's line ends, and with the same words before the last line.
    let before = format!("its own\n{whole}");
    let kept = format!("its own\n{without_them}");
    assert_eq!(without(&before, own), kept);
    let returns = |text: &str| text.replace('\n', "\r\n");
    assert_eq!(without(&returns(&before), own), returns(&kept));
    for other in ["its own", "its own too\n", " its own\n"] {
        let more = whole.clone() + other;
        assert_eq!(without(&more, own), without_them.clone() + other);
    }
}

/// What the ready program holds is read whole: each count is there and not below zero, there is a frame for each page
/// that it can write, and the line stands once and before the verdict.
#[test]
fn what_the_ready_program_holds_is_read_whole() {
    for (held, says) in [
        (HELD.replace("4096", "-1"), "below zero"),
        (HELD.replace("7 frames", "-7 frames"), "below zero"),
        (HELD.replace("1 kernel", "-1 kernel"), "below zero"),
        (HELD.replace("65536", "-65536"), "below zero"),
        (
            HELD.replace("7 frames", "6 frames"),
            "holds 6 frames, and it has 7 pages that it can write",
        ),
        (HELD.replace("7 frames, ", ""), "cannot be read"),
        (HELD.replace("4096", "many"), "cannot be read"),
        (format!("{HELD}, and more"), "cannot be read"),
        (String::new(), "cannot be read"),
    ] {
        let said = check(&record(&held, &ENDS)).unwrap_err();
        assert!(said.contains(says), "{held:?}: {said}");
    }
    let good = record(HELD, &ENDS);
    let (first, rest) = good.split_once('\n').unwrap();
    let twice = format!("{first}\n{good}");
    assert!(
        check(&twice)
            .unwrap_err()
            .contains("has 2 lines that begin")
    );
    assert!(check(rest).unwrap_err().contains("has 0 lines that begin"));
    let late = rest.replace(CHECKS_ENDED_LINE, &format!("{first}\n{CHECKS_ENDED_LINE}"));
    assert!(check(&late).unwrap_err().contains("behind the verdict"));
}

/// What was typed is found in each form that the search knows, and a record without it passes.
#[test]
fn what_was_typed_is_found_in_every_form() {
    let good = record(HELD, &ENDS);
    assert_eq!(names_no_key(&good), Ok(()));
    for form in [
        "quartz",
        "QUARTZ",
        "aQuArTzb",
        "71756172747a",
        "71 75 61 72 74 7A",
        "71:75:61:72:74:7a",
        "0x71, 0x75, 0x61, 0x72, 0x74, 0x7a",
        "0x7a7472617571",
        "51554152545A",
        "5a:54:52:41:55:51",
        "113, 117, 97, 114, 116, 122",
        "122 116 114 97 117 113",
        "[81, 85, 65, 82, 84, 90]",
        "71,75,61,72,74,7a",
        "0x71:0x75:0x61:0x72:0x74:0x7a",
        "113-117-97-114-116-122",
        "908482658581",
        // The bytes together, the first one in the lowest place and in the highest.
        "134640553784689",
        "124748960003194",
        "99318203766097",
    ] {
        let line = format!("{good}intuence-kernel: a line with {form} in it\n");
        assert!(names_no_key(&line).is_err(), "{form:?}");
    }
    // Five of the six letters aren't the word.
    assert_eq!(
        names_no_key("quart 7175617274 113, 117, 97, 114, 116"),
        Ok(())
    );
}
