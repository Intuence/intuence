//! The package in QEMU's own window on Windows, with this program in a person's place: it presses keys in that window and
//! clicks in it, and asks what came of that (TASKS item 425). On a control branch alone, never merged.
//!
//! **On this branch `cargo xtask package-ctrl-c` does this, and nothing of what it does on `main`.** Its log is no run of
//! the Ctrl+C test.
//!
//! | Start | What |
//! |---|---|
//! | 1 | The basis: keys and clicks reach our window, and no other |
//! | 2 | Control, Alt and G, a click back into the window, and Delete alone |
//! | 3 | Control and Alt let go in another window, and Delete alone |
//! | 4 | A letter held from the first moment until the first page |
//! | 5 | A plain start |
//! | 6 | Esc again and again in the same time |
//! | 7 | The picture is ended early over the pipe, and nothing else is pressed |
//!
//! **The rule for each start:** our window is in front before the first key, and it's asked again before and after each. If it
//! isn't in front, a click in it brings it there. Windows may refuse a program that only asks, once a key was pressed (the
//! look of 2027-01-02: its time for that is nearly 25 days there).
//!
//! If start 1 doesn't come through, no other start is made. A start ends in one of three ways ([`Stop`]): it holds, it's a
//! find, or a step could not be made, and then it says nothing about its question. All keys are let go at its end. Between two
//! starts this looks for what is left running, and something that is left ends the try.
//!
//! What the pictures are compared with, and what is typed, are the typed start's own ([`typed_start`]). The text is never
//! printed.

use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use framekernel::report::CHECKS_ENDED_LINE;
use pseudo_console::window::{self, Beside, Heard, Key, Point, Window};

use super::window_record::{
    Stage, Written, end_of, first_page_is_there, holds_the_mouse, keys_of, last_line, last_rows,
};
use super::{
    FOLDER, Monitor as _, OPENS, Pipe, Start, Tester, Typed, chosen, control_line, its_program,
    package, typed_picture,
};
use crate::settings::Settings;
use crate::typed_start::{self, By, Moment, STARTED, TAKEN_BACK};
use crate::{Result, alpha, system, target_dir};

/// How long QEMU's window may take to open, from the moment that the machine goes on.
const WINDOW_COMES: Duration = Duration::from_secs(60);
/// How long a window may take to come to the front, and a key or a click to be written down.
const ARRIVES: Duration = Duration::from_secs(5);
/// How long the record and the screen are left alone before they are looked at for what must not have come.
const SETTLES: Duration = Duration::from_secs(2);
/// How long a key is held that is pressed once.
const HELD: Duration = Duration::from_millis(60);
/// How often a held key comes again, as a keyboard sends it, and how far apart two presses may be at most.
const AGAIN: Duration = Duration::from_millis(30);
const GAP: Duration = Duration::from_millis(500);
/// For how long a key is held or pressed again at most, where no first page comes.
const KEYS_END: Duration = Duration::from_secs(120);
/// How long the machine may go without a line of our loader before a page of the firmware's is taken to stay.
const FIRMWARE_STAYS: Duration = Duration::from_secs(150);
/// How long behind the checks' last line the program may take to start.
const PROGRAM_COMES: Duration = Duration::from_secs(30);
/// How often a start is made at most whose first press came out of its time.
const TIMES: usize = 3;

/// The words that the record has while the picture stands, and once it was ended early.
const PICTURE_STANDS: &str = "intuence-kernel: alpha: the picture is on the screen for ";
const PICTURE_TAKEN_BACK: &str = "intuence-kernel: alpha: the picture: taken back";
/// The start file's sentences that the last two starts have to have.
const STILL_RUNNING: &str = "The typing program was still running when the window closed.";
const ENDED_EARLY: &str = "The test picture was ended early from the keyboard. That is no fault.";

/// Why a start went no further.
enum Stop {
    /// What came isn't what has to come.
    Find(String),
    /// A step could not be made, so the start says nothing about its question.
    NotRun(String),
    /// The first press came out of its time.
    Late(String),
}

type Steps<T = ()> = std::result::Result<T, Stop>;

/// An error of the test's own parts is a step that could not be made.
impl From<String> for Stop {
    fn from(why: String) -> Stop {
        Stop::NotRun(why)
    }
}

fn say(line: &str) {
    println!("xtask: own window: {line}");
}

/// Asks `holds` again and again until it says yes, for `most` at most.
fn within(most: Duration, mut holds: impl FnMut() -> Steps<bool>) -> Steps<bool> {
    let from = Instant::now();
    loop {
        if holds()? {
            return Ok(true);
        }
        if from.elapsed() >= most {
            return Ok(false);
        }
        thread::sleep(Duration::from_millis(20));
    }
}

/// The try, on the control branch's `cargo xtask package-ctrl-c`.
pub(super) fn run(settings: &Settings) -> Result {
    say("this is the control branch of TASKS item 425: no run of the Ctrl+C test");
    let package = package::build()?;
    let work = target_dir().join("package").join(FOLDER);
    let tester = Tester::unpacked(&package, settings, &work)?;
    its_program::check(&tester.folder)?;
    let one = Try {
        tester: &tester,
        pipe: format!("intuence-window-{}", std::process::id()),
        keys: target_dir().join("package").join("keys.txt"),
        picture: typed_picture(),
    };
    let mut rows = Vec::new();
    let done = tester.with_start_file(&one.changes()?, || one.starts(&mut rows));
    say("what came of it:");
    let mut holds = true;
    for (what, came) in &rows {
        holds &= came.is_ok();
        say(&match came {
            Ok(said) => format!("{what}: HOLDS: {said}"),
            Err(Stop::Find(why)) => format!("{what}: A FIND: {why}"),
            Err(Stop::NotRun(why) | Stop::Late(why)) => format!("{what}: NOT RUN: {why}"),
        });
    }
    done?;
    if !holds {
        return Err("own window: not every start holds, as the lines above say".into());
    }
    Ok(())
}

/// What a start was for, and how it came out.
type Row = (&'static str, Steps<String>);

struct Try<'a> {
    tester: &'a Tester<'a>,
    pipe: String,
    /// Where QEMU writes each key at its keyboard, and each button.
    keys: PathBuf,
    picture: PathBuf,
}

impl Try<'_> {
    /// What this try's copy of `start.cmd` has: QEMU's control line on a pipe, and QEMU's own record of keys and buttons.
    /// The window is the one that the start file chooses, and everything else is the package's own.
    fn changes(&self) -> Result<Vec<(String, String)>> {
        let keys = self
            .keys
            .to_str()
            .filter(|path| {
                path.bytes()
                    .all(|byte| byte.is_ascii_graphic() && !b"%\"^&!".contains(&byte))
            })
            .ok_or("the path of QEMU's own record can't stand in a batch file as it is")?;
        let [key, button] = Written::EVENTS;
        let ours = format!(
            "-chardev pipe,id=typed,path={} -mon chardev=typed,mode=readline -trace {key} -trace {button} -D {keys} ",
            self.pipe
        );
        say(&format!(
            "QEMU's line differs from a tester's in this: {ours}"
        ));
        Ok(vec![(
            "-display %display% -monitor none ".into(),
            format!("-display %display% {ours}"),
        )])
    }

    /// The starts, in their order. An error ends the try: something of ours was left running.
    fn starts(&self, rows: &mut Vec<Row>) -> Result {
        let basis = self.made("1, the basis", Opened::basis)?;
        let stands = basis.is_ok();
        rows.push(("1, keys and clicks reach our window alone", basis));
        if !stands {
            say(
                "start 1 did not come through, so no other start is made, and no question is settled",
            );
            return Ok(());
        }
        rows.push((
            "2, Control, Alt and G, and Delete alone",
            self.made("2, Control, Alt and G", Opened::lets_the_mouse_go)?,
        ));
        rows.push((
            "3, both let go in another window, and Delete alone",
            self.made(
                "3, both let go in another window",
                Opened::lets_go_elsewhere,
            )?,
        ));
        rows.push((
            "4, a letter held from the first moment",
            self.in_its_time("4, a letter held from the first moment", |start| {
                start.is_pressed_early(false)
            })?,
        ));
        rows.push((
            "5, a plain start behind it",
            self.made("5, a plain start", Opened::is_plain)?,
        ));
        rows.push((
            "6, Esc from the first moment",
            self.in_its_time("6, Esc from the first moment", |start| {
                start.is_pressed_early(true)
            })?,
        ));
        rows.push((
            "7, the picture's sentence, and a plain start otherwise",
            self.made("7, the picture", Opened::ends_the_picture)?,
        ));
        Ok(())
    }

    /// A start that is made again while its first press comes out of its time.
    fn in_its_time<'s>(
        &'s self,
        what: &str,
        steps: impl Fn(&mut Opened<'s>) -> Steps<String>,
    ) -> Result<Steps<String>> {
        for time in 1..TIMES {
            match self.made(what, &steps)? {
                Err(Stop::Late(why)) => say(&format!("time {time} doesn't count: {why}")),
                came => return Ok(came),
            }
        }
        self.made(what, &steps)
    }

    /// One start: it's opened, `steps` are made, and whatever is left of it is ended. An error is what was left running.
    fn made<'s>(
        &'s self,
        what: &str,
        steps: impl FnOnce(&mut Opened<'s>) -> Steps<String>,
    ) -> Result<Steps<String>> {
        say(&format!("start {what}"));
        if self.keys.exists() {
            fs::remove_file(&self.keys).map_err(|e| format!("{}: {e}", self.keys.display()))?;
        }
        let mut opened = Opened {
            start: self.tester.begin(&[], true, None)?,
            monitor: Pipe(None),
            hands: Hands::default(),
            window: None,
            process: 0,
            began: Instant::now(),
            keys: &self.keys,
            picture: &self.picture,
        };
        let came = opened.opens(&self.pipe).and_then(|()| steps(&mut opened));
        if let Err(Stop::Find(why) | Stop::NotRun(why) | Stop::Late(why)) = &came {
            eprintln!("{}", opened.start.said_in_full());
            say(&format!("start {what} went no further: {why}"));
        }
        opened.leaves_nothing()?;
        say("looked: no QEMU of this start's is left running");
        Ok(came)
    }
}

/// The keys that are held in the person's place. Each is let go when this goes, whatever happened.
#[derive(Default)]
struct Hands(Vec<Key>);

impl Hands {
    fn press(&mut self, key: Key) -> Steps {
        window::key(key, true).map_err(|e| e.to_string())?;
        if !self.0.contains(&key) {
            self.0.push(key);
        }
        Ok(())
    }

    fn let_go(&mut self, key: Key) -> Steps {
        window::key(key, false).map_err(|e| e.to_string())?;
        self.0.retain(|held| *held != key);
        Ok(())
    }
}

impl Drop for Hands {
    fn drop(&mut self) {
        for key in self.0.drain(..).rev() {
            // There is nobody left to tell.
            let _ = window::key(key, false);
        }
    }
}

/// Whether Windows takes Control and Alt for held: both, and neither.
fn both_are_down() -> bool {
    window::is_down(window::VIRTUAL_CONTROL) && window::is_down(window::VIRTUAL_ALT)
}

fn neither_is_down() -> bool {
    !window::is_down(window::VIRTUAL_CONTROL) && !window::is_down(window::VIRTUAL_ALT)
}

/// Moves the pointer to `place`, and says whether it is there then, or beside it.
fn pointer_goes_to(place: Point) -> Steps<bool> {
    window::point_at(place).map_err(|e| e.to_string())?;
    within(ARRIVES, || {
        let at = window::pointer().map_err(|e| e.to_string())?;
        Ok((at.x - place.x).abs() <= 2 && (at.y - place.y).abs() <= 2)
    })
}

/// A start of the package's, whose QEMU has its own window.
struct Opened<'a> {
    start: Start,
    monitor: Pipe,
    hands: Hands,
    window: Option<Window>,
    /// QEMU's.
    process: u32,
    /// Since when the machine runs.
    began: Instant,
    keys: &'a Path,
    picture: &'a Path,
}

impl Opened<'_> {
    /// Waits for QEMU, lets its machine go on, and finds its window. Nothing is pressed or clicked.
    fn opens(&mut self, pipe: &str) -> Steps {
        while chosen(&self.start.words()).is_none() {
            self.goes_on()?;
            thread::sleep(Duration::from_millis(100));
        }
        // Before the pipe is opened: QEMU waits there, so the time that the look takes is none of the machine's.
        self.process = self.its_qemu()?;
        self.monitor = Pipe(Some(control_line::open(pipe, OPENS)?));
        self.began = Instant::now();
        let window = loop {
            let size = |window: &Window| {
                window.place().map_or(0, |(from, to)| {
                    i64::from(to.x - from.x) * i64::from(to.y - from.y)
                })
            };
            if let Some(window) = window::of_process(self.process)
                .into_iter()
                .max_by_key(size)
            {
                break window;
            }
            if self.began.elapsed() > WINDOW_COMES {
                return Err(Stop::NotRun(format!(
                    "QEMU opened no window within {} s",
                    WINDOW_COMES.as_secs()
                )));
            }
            self.goes_on()?;
            thread::sleep(Duration::from_millis(5));
        };
        self.window = Some(window);
        say(&format!(
            "QEMU's window is there {} ms after the machine went on",
            self.began.elapsed().as_millis()
        ));
        Ok(())
    }

    /// Fails once the start file has ended, or takes too long.
    fn goes_on(&mut self) -> Steps {
        if let Some(status) = self.start.ended()? {
            return Err(Stop::NotRun(format!("the start file ended with {status}")));
        }
        Ok(self.start.in_time()?)
    }

    /// The number of the one QEMU that runs beneath the start file and stays. The start file asks QEMU some things before
    /// it starts the machine, each with a QEMU that ends at once.
    fn its_qemu(&mut self) -> Steps<u32> {
        let from = Instant::now();
        let mut before = Vec::new();
        loop {
            self.goes_on()?;
            self.start.look()?;
            let seen: Vec<u32> = self.start.qemus.iter().map(|(number, _)| *number).collect();
            let mut alive = Vec::new();
            if !seen.is_empty() {
                let mut found = system::commands(&seen)?;
                found.retain(|one| self.start.qemus.contains(one));
                alive.extend(found.into_iter().map(|(number, _)| number));
            }
            if let [one] = alive[..]
                && before == alive
            {
                return Ok(one);
            }
            before = alive;
            if from.elapsed() > OPENS {
                return Err(Stop::NotRun("no QEMU stayed beneath the start file".into()));
            }
            thread::sleep(Duration::from_millis(300));
        }
    }

    fn window(&self) -> Steps<Window> {
        self.window
            .ok_or_else(|| Stop::NotRun("the window wasn't found yet".into()))
    }

    fn is_in_front(&self) -> bool {
        self.window.is_some() && window::front() == self.window
    }

    /// Who is in front, without a name of anybody else's window.
    fn who_is_in_front(&self) -> &'static str {
        match window::front() {
            None => "nobody",
            front if front == self.window => "our window",
            Some(_) => "another program's window",
        }
    }

    /// What QEMU has written down so far.
    fn written(&self) -> Steps<Written> {
        let text = fs::read(self.keys).map_err(|e| format!("QEMU's own record of keys: {e}"))?;
        Ok(Written::of(&String::from_utf8_lossy(&text)))
    }

    /// Waits until QEMU has written down what `is_it` asks for, since `before`.
    fn writes(&self, before: Written, is_it: impl Fn(Written) -> bool) -> Steps<Written> {
        within(ARRIVES, || Ok(is_it(self.written()?.since(before))))?;
        Ok(self.written()?.since(before))
    }

    /// Fails unless our window is in front.
    fn has_the_front(&self, when: &str) -> Steps {
        if self.is_in_front() {
            return Ok(());
        }
        Err(Stop::NotRun(format!(
            "{when} a key, {} is in front, and not ours",
            self.who_is_in_front()
        )))
    }

    /// A place in the picture that can be seen and has nothing above it. The window's own rows, its title and its menus,
    /// stand at its upper edge.
    fn a_place_in_it(&self) -> Steps<Point> {
        let (from, to) = self.window()?.place().map_err(|e| e.to_string())?;
        let (width, height) = window::screen();
        let (left, top) = (from.x.max(0), from.y.max(0) + 100);
        let (right, bottom) = (to.x.min(width), to.y.min(height) - 20);
        for (across, down) in [(5, 5), (5, 7), (7, 5), (3, 7), (7, 8), (8, 3), (2, 6)] {
            let place = Point {
                x: left + (right - left) * across / 10,
                y: top + (bottom - top) * down / 10,
            };
            if right > left && bottom > top && self.owns(place) {
                return Ok(place);
            }
        }
        Err(Stop::NotRun(
            "no place of our window can be seen that a click would reach".into(),
        ))
    }

    /// Whether the topmost window at `place` is QEMU's.
    fn owns(&self, place: Point) -> bool {
        window::at(place).and_then(Window::process) == Some(self.process)
    }

    /// Clicks in the picture, as a person does to type there. It was our click and it landed in our window: right before it
    /// the topmost window at that place is QEMU's, QEMU writes down one press and one release of the left button, and then
    /// our window is in front.
    fn is_clicked(&self) -> Steps {
        let place = self.a_place_in_it()?;
        let before = self.written()?;
        if !pointer_goes_to(place)? || !self.owns(place) {
            return Err(Stop::NotRun(
                "the pointer didn't come to our window for a click".into(),
            ));
        }
        window::click().map_err(|e| e.to_string())?;
        if !within(ARRIVES, || Ok(self.is_in_front()))? {
            return Err(Stop::NotRun(format!(
                "behind a click in our window, {} is in front",
                self.who_is_in_front()
            )));
        }
        let wrote = self.writes(before, Written::is_one_click)?;
        if !wrote.is_one_click() {
            return Err(Stop::NotRun(format!(
                "QEMU didn't write down one click for the one that was made: {wrote:?}"
            )));
        }
        Ok(())
    }

    /// The rule for each start: our window is in front before the first key.
    fn comes_to_the_front(&self) -> Steps {
        if self.is_in_front() {
            say("our window is in front before the first key");
            return Ok(());
        }
        let who = self.who_is_in_front();
        self.is_clicked()?;
        say(&format!(
            "our window is in front before the first key, by a click: {who} was there"
        ));
        Ok(())
    }

    /// Presses `key` in our window once. QEMU has to write down one press and one release, and nothing else.
    fn is_pressed(&mut self, key: Key) -> Steps {
        self.has_the_front("before")?;
        let before = self.written()?;
        self.hands.press(key)?;
        thread::sleep(HELD);
        self.hands.let_go(key)?;
        let one = Written {
            presses: 1,
            releases: 1,
            ..Written::default()
        };
        let wrote = self.writes(before, |wrote| wrote == one)?;
        if wrote != one {
            return Err(Stop::NotRun(format!(
                "QEMU didn't write down one press and one release for one key: {wrote:?}"
            )));
        }
        self.has_the_front("behind")
    }

    /// Types a typed start's own orders in our window, each with its pause. What they type is said nowhere.
    fn is_typed(&mut self, orders: &[(&str, u64)]) -> Steps {
        for &(order, pause) in orders {
            self.has_the_front("before")?;
            let keys: Option<Vec<Key>> =
                keys_of(order).and_then(|names| names.into_iter().map(Key::named).collect());
            let keys = keys.ok_or_else(|| "a key of the typed text isn't known here".to_owned())?;
            for &key in &keys {
                self.hands.press(key)?;
            }
            thread::sleep(HELD);
            for &key in keys.iter().rev() {
                self.hands.let_go(key)?;
            }
            thread::sleep(Duration::from_millis(pause));
            self.has_the_front("behind")?;
        }
        Ok(())
    }

    /// Waits until the screen is the program's page of `moment`, by the typed start's own judge.
    fn shows(&mut self, moment: Moment) -> Result {
        let mut typed = Typed {
            monitor: &mut self.monitor,
            picture: self.picture,
            start: &mut self.start,
            began: self.began,
        };
        typed_start::shows(&mut typed, By::TESTER, moment)
    }

    /// Whether the screen is that page now, by the same judge.
    fn is_now(&mut self, moment: Moment) -> Steps<bool> {
        let image = self.monitor.picture(self.picture, &|_| Ok(()))?;
        let page = (By::TESTER.draws)(moment, image.width, image.height)?;
        Ok(typed_start::same_page(&image, &page).is_ok())
    }

    /// Waits for the program and its empty page. Nothing is pressed.
    fn waits_for_the_program(&mut self) -> Steps {
        self.start.says(STARTED)?;
        Ok(self.shows(Moment::Empty)?)
    }

    /// Types the whole text, and has to see it on the page.
    fn has_the_text(&mut self) -> Steps {
        self.is_typed(typed_start::KEYS)?;
        Ok(self.shows(Moment::Word)?)
    }

    /// Takes the text's last letter back and types it again. Each time the page has to follow. `missing` is what it means
    /// if it doesn't.
    fn has_a_letter(&mut self, missing: fn(String) -> Stop) -> Steps {
        for (orders, moment) in [
            (&[("sendkey backspace", 300)][..], Moment::Shorter),
            (
                &typed_start::KEYS[typed_start::KEYS.len() - 1..],
                Moment::Word,
            ),
        ] {
            self.is_typed(orders)?;
            self.shows(moment).map_err(missing)?;
        }
        Ok(())
    }

    fn is_taken_back(&self) -> bool {
        self.start.log().lines().any(|line| line == TAKEN_BACK[1])
    }

    /// Closes the window as its X does, and waits for the start file's end: its status, and all that it said.
    fn is_closed(&mut self) -> Steps<(Option<i32>, String)> {
        self.window()?
            .ask_to_close()
            .map_err(|e| format!("our window could not be asked to close: {e}"))?;
        let status = self
            .start
            .ends_soon("its window was asked to close")
            .map_err(Stop::Find)?;
        let words = self.start.words();
        say(&format!(
            "closed by its window, the start file ended with {status}. Its last rows:"
        ));
        for row in last_rows(&words, 14) {
            println!("  | {row}");
        }
        Ok((status.code(), words))
    }

    /// Ends what is left of this start, and looks that nothing of it runs any more.
    fn leaves_nothing(mut self) -> Result {
        drop(std::mem::take(&mut self.hands));
        if self.start.ended()?.is_none() {
            self.start.stop()?;
        }
        self.start.left_nothing("its start was over")
    }

    /// Start 1. Nothing is touched until the program waits, and then the text is tried without a click. What follows shows
    /// that keys and clicks go to our window alone, and that the record can have the line that starts 2 and 3 must not have.
    fn basis(&mut self) -> Steps<String> {
        self.waits_for_the_program()?;
        let (from, to) = self.window()?.place().map_err(|e| e.to_string())?;
        let (width, height) = window::screen();
        say(&format!(
            "a finding: untouched, our window goes from ({}, {}) to ({}, {}) on a screen of {width} by {height}; {} is in front; its title: {:?}",
            from.x,
            from.y,
            to.x,
            to.y,
            self.who_is_in_front(),
            self.window()?.title()
        ));
        let without = self.is_in_front();
        if without {
            self.is_typed(typed_start::KEYS)?;
            thread::sleep(SETTLES);
        }
        let came = without && self.is_now(Moment::Word)?;
        say(&format!(
            "a finding: without a click {}",
            match (without, came) {
                (true, true) => "every letter came",
                (true, false) => "not every letter came",
                (false, _) => "no letter was tried, since our window wasn't in front",
            }
        ));
        self.is_clicked()?;
        say("a click in the picture: ours, and in our window");
        let missing =
            |why: String| Stop::Find(format!("behind a click the letters don't come: {why}"));
        if came {
            self.has_a_letter(missing)?;
        } else if self.is_now(Moment::Empty)? {
            self.is_typed(typed_start::KEYS)?;
            self.shows(Moment::Word).map_err(missing)?;
        } else {
            return Err(Stop::NotRun(
                "a part of the text came without a click, so the page is none that is known".into(),
            ));
        }

        let beside = self.other_window()?;
        self.is_clicked()?;
        self.has_a_letter(Stop::NotRun)?;
        let said = beside.window().ask_for_the_front();
        let came = within(ARRIVES, || Ok(window::front() == Some(beside.window())))?;
        say(&format!(
            "a finding: right behind a letter Windows was asked for the other window: it said {}, and {} is in front",
            if said { "yes" } else { "no" },
            if came {
                "that one"
            } else {
                self.who_is_in_front()
            }
        ));
        self.is_left_for(&beside)?;
        self.keys_go_there_alone(&beside)?;
        self.is_clicked()?;
        self.has_a_letter(Stop::NotRun)?;
        say("back in our window, the letters come again");

        self.monitor.press(&[("sendkey ctrl-alt-delete", 0)])?;
        if !within(ARRIVES, || Ok(self.is_taken_back()))? {
            return Err(Stop::NotRun(
                "the three keys over the pipe brought no \"taken back\", so starts 2 and 3 could not see one either"
                    .into(),
            ));
        }
        let log = self.start.log();
        let last = self
            .monitor
            .picture(self.picture, &|image| alpha::shows_last(image, &log))?;
        alpha::shows_last(&last, &log)?;
        say(
            "the control of starts 2 and 3: the three keys over the pipe brought \"taken back\" and the last page",
        );
        self.is_closed()?;
        Ok("a letter comes behind a click, a key in another window stays there, and the record can say \"taken back\"".into())
    }

    /// Opens the other window of ours.
    fn other_window(&self) -> Steps<Beside> {
        let beside = Beside::open(&format!("intuence-other-{}", std::process::id()))
            .map_err(|e| format!("the other window: {e}"))?;
        say(
            "the other window is open. It's above all others by our wish: a tester's other window isn't",
        );
        Ok(beside)
    }

    /// Leaves our window for `beside` by a click there, as a person does.
    fn is_left_for(&self, beside: &Beside) -> Steps {
        let (from, to) = beside.window().place().map_err(|e| e.to_string())?;
        let place = Point {
            x: i32::midpoint(from.x, to.x),
            y: i32::midpoint(from.y, to.y),
        };
        let _ = beside.heard();
        if !pointer_goes_to(place)? || window::at(place) != Some(beside.window()) {
            return Err(Stop::NotRun(
                "the pointer didn't come to the other window for a click".into(),
            ));
        }
        window::click().map_err(|e| e.to_string())?;
        if !within(ARRIVES, || Ok(window::front() == Some(beside.window())))? {
            return Err(Stop::NotRun(
                "the other window didn't come to the front behind a click in it".into(),
            ));
        }
        let heard = beside.heard();
        if heard != [Heard::Clicked] {
            return Err(Stop::NotRun(format!(
                "the other window didn't get one click and nothing else: {heard:?}"
            )));
        }
        Ok(())
    }

    /// The control: a letter in the other window is heard there, and neither QEMU nor the page has it.
    fn keys_go_there_alone(&mut self, beside: &Beside) -> Steps {
        let key = Key::named("a").ok_or_else(|| "no key for a letter".to_owned())?;
        let before = self.written()?;
        self.hands.press(key)?;
        thread::sleep(HELD);
        self.hands.let_go(key)?;
        thread::sleep(SETTLES);
        let heard = beside.heard();
        let there =
            matches!(heard[..], [Heard::Pressed(one), Heard::Released(other)] if one == other);
        let wrote = self.written()?.since(before);
        let stays = self.is_now(Moment::Word)?;
        if !there || wrote != Written::default() || !stays {
            return Err(Stop::NotRun(format!(
                "the control: for a letter in the other window, that one heard {heard:?}, QEMU wrote down {wrote:?}, and our page {}",
                if stays { "stayed" } else { "changed" }
            )));
        }
        say("the control: a letter in the other window was heard there, and not in ours");
        Ok(())
    }

    /// Presses Control and Alt in our window and keeps them held. Windows has to say that they are, and QEMU that it got
    /// both.
    fn holds_both(&mut self) -> Steps {
        self.has_the_front("before")?;
        let before = self.written()?;
        self.hands.press(window::CONTROL)?;
        self.hands.press(window::ALT)?;
        if !within(ARRIVES, || Ok(both_are_down()))? {
            return Err(Stop::NotRun(
                "Windows doesn't say that Control and Alt are held".into(),
            ));
        }
        let wrote = self.writes(before, |wrote| wrote.presses == 2)?;
        if wrote.presses != 2 || wrote.releases != 0 {
            return Err(Stop::NotRun(format!(
                "QEMU didn't write down two presses for Control and Alt: {wrote:?}"
            )));
        }
        Ok(())
    }

    /// Lets both go, wherever the keys go now.
    fn lets_both_go(&mut self) -> Steps {
        self.hands.let_go(window::ALT)?;
        self.hands.let_go(window::CONTROL)?;
        if !within(ARRIVES, || Ok(neither_is_down()))? {
            return Err(Stop::NotRun(
                "Windows doesn't say that Control and Alt are up again".into(),
            ));
        }
        Ok(())
    }

    /// What starts 2 and 3 ask at their end: Delete alone, which has to do nothing but delete, and a letter behind it.
    fn deletes_alone(&mut self) -> Steps {
        if !neither_is_down() {
            return Err(Stop::NotRun(
                "Windows takes Control or Alt for held before Delete".into(),
            ));
        }
        self.is_pressed(window::DELETE)?;
        thread::sleep(SETTLES);
        if self.is_taken_back() {
            return Err(Stop::Find(
                "Delete alone took the screen back from the program".into(),
            ));
        }
        self.shows(Moment::Word).map_err(|why| {
            Stop::Find(format!(
                "behind Delete alone the page isn't as it was: {why}"
            ))
        })?;
        self.has_a_letter(|why| {
            Stop::Find(format!("behind Delete alone a letter doesn't come: {why}"))
        })
    }

    /// Start 2: Control, Alt and G, and a click back into our window.
    fn lets_the_mouse_go(&mut self) -> Steps<String> {
        self.waits_for_the_program()?;
        self.comes_to_the_front()?;
        self.has_the_text()?;
        let g = Key::named("g").ok_or_else(|| "no key for a letter".to_owned())?;
        for time in 1..=2 {
            self.holds_both()?;
            self.hands.press(g)?;
            thread::sleep(HELD);
            self.hands.let_go(g)?;
            self.lets_both_go()?;
            thread::sleep(HELD * 5);
            let title = self.window()?.title();
            say(&format!(
                "Control, Alt and G, time {time}: our window's title is {title:?}"
            ));
            if !holds_the_mouse(&title) {
                break;
            }
            if time == 2 {
                return Err(Stop::NotRun(
                    "QEMU's title says behind both times that it holds the mouse".into(),
                ));
            }
        }
        self.pointer_can_leave()?;
        self.is_clicked()?;
        self.deletes_alone()?;
        self.is_closed()?;
        Ok(
            "behind Control, Alt and G and a click back, Delete alone did nothing but delete"
                .into(),
        )
    }

    /// Whether the pointer can go to a place outside our window, where the screen has one.
    fn pointer_can_leave(&self) -> Steps {
        let (width, height) = window::screen();
        let outside = (0..=20).flat_map(|down| (0..=20).map(move |across| (across, down)));
        let outside = outside
            .map(|(across, down)| Point {
                x: (width - 1) * across / 20,
                y: (height - 1) * down / 20,
            })
            .find(|place| !self.owns(*place));
        let Some(place) = outside else {
            say(
                "our window covers the whole screen, so the title alone says that the mouse is free",
            );
            return Ok(());
        };
        if !pointer_goes_to(place)? {
            return Err(Stop::NotRun(
                "behind Control, Alt and G the pointer can't leave our window".into(),
            ));
        }
        say("the pointer left our window");
        Ok(())
    }

    /// Start 3: Control and Alt are let go in another window.
    fn lets_go_elsewhere(&mut self) -> Steps<String> {
        self.waits_for_the_program()?;
        let beside = self.other_window()?;
        self.is_clicked()?;
        self.has_the_text()?;
        self.holds_both()?;
        let before = self.written()?;
        self.is_left_for(&beside)?;
        thread::sleep(SETTLES);
        let by_itself = self.written()?.since(before);
        say(&format!(
            "a finding: with both keys still held, and our window left, QEMU wrote down {by_itself:?}"
        ));
        if !both_are_down() || window::front() != Some(beside.window()) {
            return Err(Stop::NotRun(
                "both keys weren't held any more in the other window before they were let go"
                    .into(),
            ));
        }
        self.lets_both_go()?;
        thread::sleep(HELD * 5);
        let mut heard = beside.heard();
        heard.retain(|one| matches!(one, Heard::Released(_)));
        let both = [
            Heard::Released(window::VIRTUAL_ALT),
            Heard::Released(window::VIRTUAL_CONTROL),
        ];
        if heard != both || window::front() != Some(beside.window()) {
            return Err(Stop::NotRun(format!(
                "the other window wasn't where both keys were let go: it heard {heard:?}"
            )));
        }
        say("both keys were let go in the other window, which was in front and heard both");
        self.is_clicked()?;
        self.deletes_alone()?;
        self.is_closed()?;
        Ok("with both keys let go in another window, Delete alone did nothing but delete".into())
    }

    /// Starts 4 and 6: a letter held, or Esc again and again, from the moment that our window is in front until the
    /// first page is there.
    fn is_pressed_early(&mut self, esc: bool) -> Steps<String> {
        self.comes_to_the_front()?;
        let key = if esc {
            window::ESCAPE
        } else {
            Key::named("a").ok_or_else(|| "no key for a letter".to_owned())?
        };
        let before = self.written()?;
        let (mut sent, mut gap, mut last) = (0_usize, Duration::ZERO, Instant::now());
        let mut first = None;
        let mut at = [0_usize; Stage::ALL.len()];
        loop {
            if self.start.ended()?.is_some() {
                break;
            }
            self.has_the_front("before")?;
            self.hands.press(key)?;
            sent += 1;
            gap = gap.max(last.elapsed());
            last = Instant::now();
            thread::sleep(AGAIN);
            if esc {
                self.hands.let_go(key)?;
                thread::sleep(AGAIN);
            }
            let record = self.start.log();
            let stage = Stage::of(&record);
            at[stage as usize] += 1;
            if first.is_none() && self.written()?.since(before).presses > 0 {
                say(&format!(
                    "QEMU took the first press {} ms after the machine went on, {}; the record's last line then: {}",
                    self.began.elapsed().as_millis(),
                    stage.name(),
                    last_line(&record)
                ));
                first = Some(stage);
            }
            if first_page_is_there(&record) || self.began.elapsed() > KEYS_END {
                say(&format!(
                    "the last press came {}; the record's last line then: {}",
                    stage.name(),
                    last_line(&record)
                ));
                break;
            }
        }
        self.hands.let_go(key)?;
        let wrote = self.writes(before, |wrote| wrote.releases > 0)?;
        say(&format!(
            "{sent} presses were sent in {} ms, the largest gap {} ms; QEMU wrote down {wrote:?}",
            self.began.elapsed().as_millis(),
            gap.as_millis()
        ));
        for (stage, count) in Stage::ALL.iter().zip(at) {
            say(&format!("  {count} of them {}", stage.name()));
        }
        match first {
            None => {
                return Err(Stop::NotRun(
                    "QEMU wrote down none of the keys, so nobody knows whether one came".into(),
                ));
            }
            Some(Stage::Firmware) => {}
            Some(stage) => {
                return Err(Stop::Late(format!("the first press came {}", stage.name())));
            }
        }
        if gap > GAP {
            return Err(Stop::NotRun(format!(
                "two presses were {} ms apart, which is no held key",
                gap.as_millis()
            )));
        }
        self.comes_to_an_end()
    }

    /// What a start with early keys comes to: one of the two ends that it may have ([`end_of`]), or a find.
    fn comes_to_an_end(&mut self) -> Steps<String> {
        let mut checks_ended: Option<Instant> = None;
        let at = loop {
            if let Some(status) = self.start.ended()? {
                let words = self.start.words();
                say(&format!("it ended by itself with {status}. Its last rows:"));
                for row in last_rows(&words, 14) {
                    println!("  | {row}");
                }
                let end = end_of(status.code(), &words).map_err(Stop::Find)?;
                return Ok(format!("it ended by itself in {end}"));
            }
            let record = self.start.log();
            if record.contains(STARTED) {
                self.shows(Moment::Empty).map_err(|why| {
                    Stop::Find(format!("the program's page isn't the empty one: {why}"))
                })?;
                break "the program's empty page, where no letter stands";
            }
            if record.lines().any(|line| line == CHECKS_ENDED_LINE)
                && checks_ended.get_or_insert_with(Instant::now).elapsed() > PROGRAM_COMES
            {
                break "the last page, without the typing program";
            }
            if Stage::of(&record) == Stage::Firmware && self.began.elapsed() > FIRMWARE_STAYS {
                break "a page of the firmware's, which stays";
            }
            self.start.in_time().map_err(Stop::Find)?;
            thread::sleep(Duration::from_millis(200));
        };
        say(&format!("it came to {at}"));
        let (status, words) = self.is_closed()?;
        let end = end_of(status, &words).map_err(Stop::Find)?;
        Ok(format!(
            "it came to {at}, and closed there it ended in {end}"
        ))
    }

    /// Starts 5 and 7 at their end: the program's empty page, the window closed there, and a good result.
    fn ends_as_a_plain_one(&mut self) -> Steps<String> {
        self.start.says(STARTED).map_err(Stop::Find)?;
        self.shows(Moment::Empty).map_err(Stop::Find)?;
        let (status, words) = self.is_closed()?;
        if status != Some(0) || !words.contains("Its result:") || !words.contains(STILL_RUNNING) {
            return Err(Stop::Find(format!(
                "closed at the program's empty page it ended with {status:?}, or without its result or the row on the program"
            )));
        }
        Ok(words)
    }

    /// Start 5: no key at all.
    fn is_plain(&mut self) -> Steps<String> {
        self.ends_as_a_plain_one()?;
        Ok("a normal start, with its result and status 0".into())
    }

    /// Start 7: the three keys go over the pipe while the picture stands, and nothing else is pressed.
    fn ends_the_picture(&mut self) -> Steps<String> {
        self.start.says(PICTURE_STANDS)?;
        self.monitor.press(&[("sendkey ctrl-alt-delete", 0)])?;
        self.start.says(PICTURE_TAKEN_BACK).map_err(Stop::Find)?;
        let words = self.ends_as_a_plain_one()?;
        if !words.contains(ENDED_EARLY) {
            return Err(Stop::Find(
                "the start file has no sentence on the picture that was ended early".into(),
            ));
        }
        Ok("the start file says that the picture was ended early, and the start is a normal one otherwise".into())
    }
}
