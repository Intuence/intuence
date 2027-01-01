//! QEMU's control line on Windows, for the typed start (TASKS item 444): pictures of the screen, keys, the pointing devices,
//! and the end.
//!
//! QEMU gets `-chardev pipe,id=typed,path=NAME -mon chardev=typed,mode=readline`, and Windows then has the pipe
//! `\\.\pipe\NAME`. **There is one connection for a whole start:** QEMU makes one place at the pipe, waits at its start until
//! somebody takes it, and refuses everybody after that. This end is `std` alone, with no `unsafe`, no network port and no
//! other program.
//!
//! **Each question has a limit, and nothing hangs.** A read of `std`'s cannot be broken off, and while one waits, a write on
//! the same pipe would wait too. So each question runs in a thread of its own, which has the connection for that time. Once
//! the limit is over, the line is given up: that thread keeps the connection until QEMU ends, and every later question says
//! at once that the line is given up, and why.
//!
//! An answer ends with QEMU's prompt. One that has the prompt in its middle would end too early if a piece of it stopped
//! right there. None of the questions here has such an answer.
//!
//! Only `open` needs Windows. All the rest is tried on every host, with a stand-in for QEMU.

use std::fs;
use std::io::{self, Read, Write};
use std::path::Path;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

#[cfg(windows)]
use std::fs::{File, OpenOptions};

/// What QEMU writes once it is ready for the next question.
const PROMPT: &[u8] = b"(qemu) ";

/// How often something that is not there yet is looked for.
const LOOKS: Duration = Duration::from_millis(50);

/// How long QEMU's first prompt may take at least, once somebody has the pipe.
#[cfg(windows)]
const GREETS: Duration = Duration::from_secs(15);

/// This end of one QEMU's control line. `C` is the connection: a pipe of Windows', or a test's stand-in for QEMU.
pub(super) struct ControlLine<C> {
    /// `None` once the line is given up, or has closed.
    connection: Option<C>,
    /// Why that is, for every question after it.
    gone: String,
}

/// How a read of the line ended.
enum End {
    /// At QEMU's next prompt, with all that came before it.
    Prompt(Vec<u8>),
    /// The line closed, with what the system says of that.
    Closed(String),
}

/// Takes the one place at the pipe `name`, and waits for QEMU's first prompt. The pipe is there once QEMU has begun, so `limit`
/// has to cover all that comes before that too. An error where the pipe was never there leaves nobody at it, and a QEMU that
/// begins later waits for good.
#[cfg(windows)]
pub(super) fn open(name: &str, limit: Duration) -> Result<ControlLine<File>, String> {
    let from = Instant::now();
    let path = format!(r"\\.\pipe\{name}");
    loop {
        match OpenOptions::new().read(true).write(true).open(&path) {
            Ok(pipe) => {
                // The prompt has some seconds in any case, also where the pipe came at the last moment.
                let rest = limit.saturating_sub(from.elapsed());
                return ControlLine::over(pipe, rest.max(GREETS));
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound && from.elapsed() < limit => {
                thread::sleep(LOOKS);
            }
            Err(e) => return Err(format!("the pipe {name} could not be opened: {e}")),
        }
    }
}

impl<C: Read + Write + Send + 'static> ControlLine<C> {
    /// The line over `connection`, once QEMU has greeted and is ready for the first question.
    fn over(connection: C, limit: Duration) -> Result<Self, String> {
        let mut line = ControlLine {
            connection: Some(connection),
            gone: String::new(),
        };
        line.ask("", limit)?;
        Ok(line)
    }

    /// Removes the picture that is at `to`, and has QEMU put one of its screen there, as it is now. Good once that one is
    /// whole. So an old picture cannot pass for a new one.
    pub(super) fn new_picture(&mut self, to: &Path, limit: Duration) -> Result<(), String> {
        let from = Instant::now();
        let path = in_quotation_marks(to)?;
        let order = format!("screendump {path}");
        if let Err(e) = fs::remove_file(to)
            && e.kind() != io::ErrorKind::NotFound
        {
            return Err(format!("the old picture could not be removed: {e}"));
        }
        // Where QEMU can't write the file it can name it, and a log is no place for its path.
        self.tell(&order, limit)
            .map_err(|said| said.replace(path.trim_matches('"'), "the picture"))?;
        loop {
            let seen = match fs::read(to) {
                Ok(picture) if is_whole(&picture) => return Ok(()),
                Ok(picture) => format!("{} bytes", picture.len()),
                Err(e) => e.to_string(),
            };
            if from.elapsed() >= limit {
                return Err(format!("no whole picture came: {seen}"));
            }
            thread::sleep(LOOKS);
        }
    }

    /// Presses each key, by QEMU's name for it, and waits so many milliseconds behind it. `limit` is for each answer of
    /// QEMU's, and not for the waits. No key is sent unless every name is one: letters, digits, `_` and `-` alone.
    pub(super) fn keys(&mut self, keys: &[(&str, u64)], limit: Duration) -> Result<(), String> {
        let part = |byte: u8| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-');
        let is_name = |key: &str| !key.is_empty() && key.bytes().all(part);
        if let Some((key, _)) = keys.iter().find(|(key, _)| !is_name(key)) {
            return Err(format!("{key:?} is no name of a key"));
        }
        for (place, (key, pause)) in (1..).zip(keys) {
            self.tell(&format!("sendkey {key}"), limit)
                .map_err(|e| format!("key {place} of {}, \"{key}\": {e}", keys.len()))?;
            thread::sleep(Duration::from_millis(*pause));
        }
        Ok(())
    }

    /// QEMU's pointing devices: its bytes to `info mice` as they came, with the terminal's marks in them, but without the
    /// line in which it writes the question back.
    pub(super) fn pointers(&mut self, limit: Duration) -> Result<Vec<u8>, String> {
        let said = self.ask("info mice", limit)?;
        Ok(behind_the_echo(&said).to_vec())
    }

    /// Has QEMU take the pointing device of this number for its current one. The numbers are those that `pointers` shows.
    pub(super) fn point_with(&mut self, number: u32, limit: Duration) -> Result<(), String> {
        self.tell(&format!("mouse_set {number}"), limit)
    }

    /// Tells QEMU to quit, behind which the line has to close. A crash closes it as well, so whether QEMU ended well is for
    /// the start file to say, which goes on only once QEMU has ended, and judges its status.
    pub(super) fn quit(mut self, limit: Duration) -> Result<(), String> {
        match self.exchange("quit", limit)? {
            None => Ok(()),
            Some(_) => Err("the control line is still open behind \"quit\"".to_owned()),
        }
    }

    /// Gives QEMU an order. It says nothing to one that it carries out, so any word is an error.
    fn tell(&mut self, order: &str, limit: Duration) -> Result<(), String> {
        let said = self.ask(order, limit)?;
        let words = behind_the_echo(&said).trim_ascii();
        if words.is_empty() {
            return Ok(());
        }
        Err(format!("QEMU says: {}", words.escape_ascii()))
    }

    /// All that QEMU says to `question` before its next prompt. A line that closes is an error.
    fn ask(&mut self, question: &str, limit: Duration) -> Result<Vec<u8>, String> {
        let said = self.exchange(question, limit)?;
        said.ok_or_else(|| self.gone.clone())
    }

    /// Sends `question`, and reads up to QEMU's next prompt: `None` where the line closes before that. An empty question is
    /// not sent, since QEMU's first prompt comes by itself.
    fn exchange(&mut self, question: &str, limit: Duration) -> Result<Option<Vec<u8>>, String> {
        let Some(mut connection) = self.connection.take() else {
            return Err(self.gone.clone());
        };
        // Without the path that an order can have: a log is no place for it.
        let what = match question.split('"').next().unwrap_or_default().trim_end() {
            "" => "QEMU's first prompt".to_owned(),
            words => format!("QEMU's answer to \"{words}\""),
        };
        let sent = (!question.is_empty()).then(|| format!("{question}\n"));
        let (tells, told) = mpsc::channel();
        thread::spawn(move || {
            let end = up_to_the_prompt(&mut connection, sent.as_deref());
            // Nobody listens any more once the limit is over.
            let _ = tells.send((connection, end));
        });
        let why = match told.recv_timeout(limit) {
            Ok((connection, Ok(End::Prompt(said)))) => {
                self.connection = Some(connection);
                return Ok(Some(said));
            }
            Ok((_, Ok(End::Closed(why)))) => {
                self.gone = format!("the control line closed before {what}: {why}");
                return Ok(None);
            }
            Ok((_, Err(e))) => format!("{what} cannot come, since nothing could be sent: {e}"),
            Err(RecvTimeoutError::Timeout) => {
                format!("{what} did not come within {} ms", limit.as_millis())
            }
            Err(RecvTimeoutError::Disconnected) => {
                format!("{what} did not come, since its reader broke off")
            }
        };
        self.gone = format!("the control line is given up: {why}");
        Err(self.gone.clone())
    }
}

/// Sends `sent`, if there is something to send, and reads up to QEMU's next prompt. An error is one of the sending.
fn up_to_the_prompt(line: &mut (impl Read + Write), sent: Option<&str>) -> io::Result<End> {
    if let Some(sent) = sent {
        line.write_all(sent.as_bytes())?;
    }
    let mut said = Vec::new();
    let mut piece = [0; 4096];
    while !said.ends_with(PROMPT) {
        match line.read(&mut piece) {
            Ok(0) => return Ok(End::Closed("nothing more comes".to_owned())),
            Ok(count) => said.extend_from_slice(&piece[..count]),
            Err(e) => return Ok(End::Closed(e.to_string())),
        }
    }
    said.truncate(said.len() - PROMPT.len());
    Ok(End::Prompt(said))
}

/// What stands behind the first line of an answer. QEMU writes back what it is sent, and that is the first line. An answer
/// without a line's end is all words.
fn behind_the_echo(said: &[u8]) -> &[u8] {
    let echo = said.iter().position(|byte| *byte == b'\n');
    &said[echo.map_or(0, |at| at + 1)..]
}

/// `path` as an order to QEMU has it: in quotation marks, so that it may have a space. Between them a `\` begins a special
/// character for QEMU, so `/` stands in its place. `\\?\`, which `fs::canonicalize` puts before a path on Windows, goes: no `/`
/// counts behind it.
pub(super) fn in_quotation_marks(path: &Path) -> Result<String, String> {
    let taken = |byte: u8| (b' '..=b'~').contains(&byte) && byte != b'"';
    let text = path
        .to_str()
        .filter(|text| text.bytes().all(taken))
        .ok_or("the picture's path has a character that QEMU does not take")?;
    let plain = text.strip_prefix(r"\\?\").unwrap_or(text);
    Ok(format!("\"{}\"", plain.replace('\\', "/")))
}

/// Whether these bytes are one whole picture, with nothing missing and nothing more.
fn is_whole(picture: &[u8]) -> bool {
    length_by_its_head(picture).is_some_and(|length| length == picture.len())
}

/// How long a picture of `screendump`'s has to be by its own head: "P6", the width, the height and "255", each with one white
/// space behind it, and then three bytes for each pixel. `None` where it has no such head yet, or no pixel.
fn length_by_its_head(picture: &[u8]) -> Option<usize> {
    let mut fields = Vec::new();
    let mut at = 0;
    while fields.len() < 4 {
        let length = picture
            .get(at..)?
            .iter()
            .position(u8::is_ascii_whitespace)?;
        fields.push(std::str::from_utf8(&picture[at..at + length]).ok()?);
        at += length + 1;
    }
    let (width, height) = (fields[1].parse().ok()?, fields[2].parse().ok()?);
    let pixels = usize::checked_mul(width, height)?.checked_mul(3)?;
    if fields[0] != "P6" || fields[3] != "255" || pixels == 0 {
        return None;
    }
    at.checked_add(pixels)
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::iter;
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex};

    use super::*;

    /// A limit for what has to come. It is long, since a computer that builds beside the tests can be slow.
    const ENOUGH: Duration = Duration::from_secs(20);

    const GREETING: &[u8] = b"QEMU 11.2.0 monitor - type 'help' for more information\r\n(qemu) ";

    /// QEMU's own answer to `info mice` from the run on Windows of 2026-12-31, behind the echo.
    const MICE: &str =
        "  Mouse #3: QEMU Virtio Tablet (absolute)\r\n* Mouse #2: QEMU PS/2 Mouse\r\n";

    const OBJECTION: &str = "Error: it does not go\r\n";

    /// Two pixels beside each other, as `screendump` writes them.
    const PICTURE: &[u8] = b"P6\n2 1\n255\nabcdef";

    /// What stands in QEMU's place.
    #[derive(Default)]
    struct StandIn {
        /// What it says, one piece for each read.
        says: VecDeque<Vec<u8>>,
        /// Whether it closes the line behind that. If not, it is silent for good.
        closes: bool,
        /// Whether it takes no question.
        refuses: bool,
        /// What it writes at the first question, and where to.
        draws: Option<(PathBuf, Vec<u8>)>,
        /// All that it was sent.
        heard: Arc<Mutex<Vec<u8>>>,
    }

    impl Read for StandIn {
        fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
            match self.says.pop_front() {
                Some(piece) => {
                    into[..piece.len()].copy_from_slice(&piece);
                    Ok(piece.len())
                }
                None if self.closes => Ok(0),
                None => loop {
                    thread::park();
                },
            }
        }
    }

    impl Write for StandIn {
        fn write(&mut self, sent: &[u8]) -> io::Result<usize> {
            if self.refuses {
                return Err(io::ErrorKind::BrokenPipe.into());
            }
            self.heard.lock().expect("no other holder").extend(sent);
            if let Some((to, picture)) = self.draws.take() {
                fs::write(to, picture)?;
            }
            Ok(sent.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// One that greets and then says `pieces`.
    fn says(pieces: &[Vec<u8>]) -> StandIn {
        let greeting = iter::once(GREETING.to_vec());
        StandIn {
            says: greeting.chain(pieces.iter().cloned()).collect(),
            ..StandIn::default()
        }
    }

    fn started(stand_in: StandIn) -> ControlLine<StandIn> {
        ControlLine::over(stand_in, ENOUGH).expect("its first prompt")
    }

    /// What QEMU writes back to a question: the line so far, anew for each character of it.
    fn echo(question: &str) -> Vec<u8> {
        let mut echo = Vec::new();
        for length in 1..=question.len() {
            echo.extend(b"\x1b[D".repeat(length - 1));
            echo.extend(question[..length].bytes());
            echo.extend(b"\x1b[K");
        }
        echo.extend(b"\r\n");
        echo
    }

    fn answer(question: &str, words: &str) -> Vec<u8> {
        [&echo(question)[..], words.as_bytes(), PROMPT].concat()
    }

    fn text(bytes: &[u8]) -> String {
        String::from_utf8_lossy(bytes).into_owned()
    }

    fn heard(by: &Arc<Mutex<Vec<u8>>>) -> String {
        text(&by.lock().expect("no other holder"))
    }

    /// A folder of one test's own, which goes with it. Its name has a space.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Folder {
            let name = format!("control line {} {name}", std::process::id());
            let folder = std::env::temp_dir().join(name);
            fs::create_dir(&folder).expect("a folder for the test");
            Folder(folder)
        }

        fn picture(&self) -> PathBuf {
            self.0.join("typed.ppm")
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// The beginning and the end of the echo of "info mice", from the run on Windows of 2026-12-31.
    #[test]
    fn the_stand_in_writes_back_as_qemu_does() {
        let echo = text(&echo("info mice"));
        let begins = "i\x1b[K\x1b[Din\x1b[K\x1b[D\x1b[Dinf\x1b[K\x1b[D\x1b[D\x1b[Dinfo\x1b[K";
        assert!(echo.starts_with(begins), "{echo:?}");
        let back = "\x1b[D".repeat(8);
        let ends = format!("info mic\x1b[K{back}info mice\x1b[K\r\n");
        assert!(echo.ends_with(&ends), "{echo:?}");
    }

    #[test]
    fn an_answer_ends_before_its_prompt() {
        let mut line = started(says(&[answer("info mice", MICE)]));
        assert_eq!(
            line.pointers(ENOUGH).map(|said| text(&said)),
            Ok(MICE.to_owned())
        );
    }

    #[test]
    fn an_answer_in_pieces_is_the_same() {
        let whole = answer("info mice", MICE);
        let bytes: Vec<Vec<u8>> = whole.iter().map(|byte| vec![*byte]).collect();
        let cuts = (1..whole.len()).map(|at| vec![whole[..at].to_vec(), whole[at..].to_vec()]);
        for pieces in iter::once(bytes).chain(cuts) {
            let mut line = started(says(&pieces));
            assert_eq!(
                line.pointers(ENOUGH).map(|said| text(&said)),
                Ok(MICE.to_owned()),
                "{} pieces, the first of {} bytes",
                pieces.len(),
                pieces[0].len()
            );
        }
    }

    /// The first piece stops behind "b", so it has a whole prompt, and more behind that.
    #[test]
    fn a_prompt_with_more_behind_it_ends_no_answer() {
        let words = "a (qemu) b\r\nc\r\n";
        let whole = answer("info mice", words);
        let at = whole.len() - "\r\nc\r\n(qemu) ".len();
        let mut line = started(says(&[whole[..at].to_vec(), whole[at..].to_vec()]));
        assert_eq!(
            line.pointers(ENOUGH).map(|said| text(&said)),
            Ok(words.to_owned())
        );
    }

    #[test]
    fn keys_go_out_one_by_one_with_their_pauses() {
        let stand_in = says(&[
            answer("sendkey a", ""),
            answer("sendkey shift-b", ""),
            answer("sendkey ret", ""),
        ]);
        let sent = Arc::clone(&stand_in.heard);
        let mut line = started(stand_in);
        let from = Instant::now();
        let keys = [("a", 200), ("shift-b", 0), ("ret", 200)];
        assert_eq!(line.keys(&keys, ENOUGH), Ok(()));
        assert!(
            from.elapsed() >= Duration::from_millis(400),
            "a pause was left out"
        );
        assert_eq!(heard(&sent), "sendkey a\nsendkey shift-b\nsendkey ret\n");
    }

    #[test]
    fn a_name_with_a_line_break_goes_nowhere_and_no_key_before_it() {
        let stand_in = says(&[answer("sendkey a", ""), answer("sendkey b", "")]);
        let sent = Arc::clone(&stand_in.heard);
        let mut line = started(stand_in);
        assert_eq!(
            line.keys(&[("a", 0), ("b\nquit", 0)], ENOUGH),
            Err("\"b\\nquit\" is no name of a key".to_owned())
        );
        assert_eq!(heard(&sent), "");
    }

    /// QEMU says nothing to the first number, and objects to the second.
    #[test]
    fn the_pointing_device_is_the_one_asked_for() {
        let takes = answer("mouse_set 2", "");
        let objects = answer("mouse_set 7", OBJECTION);
        let stand_in = says(&[takes, objects]);
        let sent = Arc::clone(&stand_in.heard);
        let mut line = started(stand_in);
        assert_eq!(line.point_with(2, ENOUGH), Ok(()));
        let objection = "QEMU says: Error: it does not go";
        assert_eq!(line.point_with(7, ENOUGH), Err(objection.to_owned()));
        assert_eq!(heard(&sent), "mouse_set 2\nmouse_set 7\n");
    }

    #[test]
    fn what_qemu_objects_to_is_an_error() {
        let stand_in = says(&[answer("sendkey a", OBJECTION), answer("sendkey b", "")]);
        let sent = Arc::clone(&stand_in.heard);
        let mut line = started(stand_in);
        assert_eq!(
            line.keys(&[("a", 0), ("b", 0)], ENOUGH),
            Err("key 1 of 2, \"a\": QEMU says: Error: it does not go".to_owned())
        );
        assert_eq!(heard(&sent), "sendkey a\n");

        // A picture comes all the same, so only the words speak against it.
        let folder = Folder::new("objection");
        let mut stand_in = says(&[answer("screendump", OBJECTION)]);
        stand_in.draws = Some((folder.picture(), PICTURE.to_vec()));
        assert_eq!(
            started(stand_in).new_picture(&folder.picture(), ENOUGH),
            Err("QEMU says: Error: it does not go".to_owned())
        );

        // Words that name the picture's file come without its path.
        let path = in_quotation_marks(&folder.picture()).expect("a path for QEMU");
        let names_it = format!("Error: no place for '{}'\r\n", path.trim_matches('"'));
        let mut line = started(says(&[answer("screendump", &names_it)]));
        assert_eq!(
            line.new_picture(&folder.picture(), ENOUGH),
            Err("QEMU says: Error: no place for \\'the picture\\'".to_owned())
        );
    }

    #[test]
    fn an_old_picture_does_not_pass_for_a_new_one() {
        let folder = Folder::new("old");
        fs::write(folder.picture(), PICTURE).expect("the old picture");
        let mut line = started(says(&[answer("screendump", "")]));
        let said = line.new_picture(&folder.picture(), Duration::from_secs(3));
        let reason = "no whole picture came: ";
        assert!(
            said.as_ref().is_err_and(|e| e.starts_with(reason)),
            "{said:?}"
        );
    }

    /// QEMU answers while its new picture is only begun, and an old one was there before.
    #[test]
    fn a_new_picture_is_good_once_it_is_whole() {
        let new: &[u8] = b"P6\n1 1\n255\nxyz";
        let folder = Folder::new("new");
        let to = folder.picture();
        fs::write(&to, PICTURE).expect("the old picture");
        let mut stand_in = says(&[answer("screendump", "")]);
        stand_in.draws = Some((to.clone(), new[..12].to_vec()));
        let sent = Arc::clone(&stand_in.heard);
        let mut line = started(stand_in);
        let rest = to.clone();
        let writer = thread::spawn(move || {
            while fs::read(&rest).unwrap_or_default() != new[..12] {
                thread::sleep(Duration::from_millis(5));
            }
            thread::sleep(Duration::from_millis(300));
            fs::write(&rest, new).expect("the whole picture");
        });
        assert_eq!(line.new_picture(&to, ENOUGH), Ok(()));
        writer.join().expect("the writer");
        assert_eq!(fs::read(&to).expect("the new picture"), new);
        let path = in_quotation_marks(&to).expect("a path for QEMU");
        assert_eq!(heard(&sent), format!("screendump {path}\n"));
    }

    #[test]
    fn only_a_whole_picture_is_one() {
        assert!(is_whole(PICTURE));
        for length in 0..PICTURE.len() {
            assert!(!is_whole(&PICTURE[..length]), "{length} of its bytes");
        }
        let others: [&[u8]; 6] = [
            b"P6\n2 1\n255\nabcdefg",
            b"P5\n2 1\n255\nabcdef",
            b"P6\n2 1\n254\nabcdef",
            b"P6\n2 x\n255\nabcdef",
            b"P6\n0 1\n255\n",
            b"P6\n18446744073709551615 2\n255\nabcdef",
        ];
        for other in others {
            assert!(!is_whole(other), "{}", other.escape_ascii());
        }
    }

    #[test]
    fn a_path_goes_in_quotation_marks() {
        let quoted = |path: &str| in_quotation_marks(Path::new(path));
        assert_eq!(
            quoted(r"C:\a b\typed.ppm"),
            Ok("\"C:/a b/typed.ppm\"".to_owned())
        );
        assert_eq!(
            quoted(r"\\?\D:\a\typed.ppm"),
            Ok("\"D:/a/typed.ppm\"".to_owned())
        );
        for path in ["a\"b", "a\nb", "a\u{e9}b"] {
            assert!(quoted(path).is_err(), "{path:?}");
        }
    }

    #[test]
    fn a_line_without_an_answer_is_given_up() {
        let mut line = started(says(&[]));
        let late = "QEMU's answer to \"info mice\" did not come within 200 ms";
        let why = format!("the control line is given up: {late}");
        let first = line.pointers(Duration::from_millis(200));
        assert_eq!(first, Err(why.clone()));
        let from = Instant::now();
        let second = line.keys(&[("a", 0)], ENOUGH);
        assert_eq!(second, Err(format!("key 1 of 1, \"a\": {why}")));
        assert!(from.elapsed() < ENOUGH / 2, "the next question waited");
    }

    #[test]
    fn a_line_that_takes_no_question_is_given_up() {
        let mut stand_in = says(&[]);
        stand_in.refuses = true;
        let said = started(stand_in).pointers(ENOUGH);
        let reason = "cannot come, since nothing could be sent: ";
        assert!(said.as_ref().is_err_and(|e| e.contains(reason)), "{said:?}");
    }

    /// QEMU writes "quit" back, and then closes the line without a prompt.
    #[test]
    fn only_quit_may_close_the_line() {
        let mut stand_in = says(&[echo("quit")]);
        stand_in.closes = true;
        assert_eq!(started(stand_in).quit(ENOUGH), Ok(()));

        let stays = started(says(&[answer("quit", "")]));
        assert_eq!(
            stays.quit(ENOUGH),
            Err("the control line is still open behind \"quit\"".to_owned())
        );

        let mut stand_in = says(&[echo("info mice")]);
        stand_in.closes = true;
        let mut line = started(stand_in);
        let why =
            "the control line closed before QEMU's answer to \"info mice\": nothing more comes";
        assert_eq!(line.pointers(ENOUGH), Err(why.to_owned()));
        assert_eq!(line.pointers(ENOUGH), Err(why.to_owned()));
    }

    #[cfg(windows)]
    #[test]
    fn a_pipe_that_is_not_there_is_an_error_in_its_time() {
        let limit = Duration::from_millis(200);
        let from = Instant::now();
        let error = open("intuence-typed-none", limit).err().unwrap_or_default();
        let reason = "the pipe intuence-typed-none could not be opened: ";
        assert!(error.starts_with(reason), "{error}");
        assert!(from.elapsed() >= limit);
    }
}
