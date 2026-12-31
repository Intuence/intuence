//! The tests of the locks. Each way out has a test of its own, in which only one of the three layers can have taken the
//! lock off: otherwise they would hide each other's faults.

use std::os::unix::process::ExitStatusExt as _;
use std::time::Instant;

use super::*;

/// A results' folder with a package's folder in it, that has both files. It takes every lock in it off at its end, also
/// where a test failed.
struct Place {
    results: PathBuf,
    folder: PathBuf,
}

impl Place {
    fn new() -> Self {
        let results = system::temporary("locks").unwrap();
        let folder = results.join("s19").join("package");
        std::fs::create_dir_all(&folder).unwrap();
        for which in Which::ALL {
            std::fs::write(folder.join(which.name()), "a line\n").unwrap();
        }
        Self { results, folder }
    }

    fn row(&self) -> RowFolder {
        let unpacked = Unpacked {
            top: self.folder.parent().unwrap().to_owned(),
            folder: self.folder.clone(),
        };
        RowFolder::of(&unpacked, &self.results).unwrap()
    }

    fn notes(&self) -> usize {
        std::fs::read_dir(self.results.join(FOLDER)).map_or(0, |all| all.count())
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        // `chflags` doesn't take `-h` together with `-R`, and a link can be locked itself.
        let _ = Command::new("/usr/bin/find")
            .arg(&self.results)
            .args(["-exec", "/usr/bin/chflags", "-h", "nouchg", "{}", "+"])
            .status();
        let _ = std::fs::remove_dir_all(&self.results);
        // A test that fails already says why. One that passes leaves nothing behind, and no locked file above all.
        if !std::thread::panicking() {
            assert!(!self.results.exists(), "{:?} is left", self.results);
        }
    }
}

/// Whether the file at `path` is locked, by a look of the test's own.
fn is_locked(path: &Path) -> bool {
    let said = Command::new("/usr/bin/stat")
        .args(["-f", "%Sf"])
        .arg(path)
        .output()
        .unwrap();
    String::from_utf8_lossy(&said.stdout).contains("uchg")
}

/// How long a test waits for a program that it ended, and for a helper that then takes a lock off. Both start programs
/// right behind a newly built one, and a Mac can be slow there (TASKS item 473).
const PATIENCE: Duration = Duration::from_secs(20);

/// Whether the file at `path` is free within [`PATIENCE`].
fn free_soon(path: &Path) -> bool {
    let since = Instant::now();
    while is_locked(path) && since.elapsed() < PATIENCE {
        std::thread::sleep(Duration::from_millis(50));
    }
    !is_locked(path)
}

#[test]
fn a_lock_stops_the_rename_and_comes_off() {
    let place = Place::new();
    for which in Which::ALL {
        let file = place.folder.join(which.name());
        let lock = Lock::on(&place.row(), which, &place.results).unwrap();
        assert!(is_locked(&file) && lock.is_on().unwrap());
        assert_eq!(place.notes(), 1);
        assert!(crate::renamed::rename_fails(&place.folder).unwrap());
        // Nobody can lock it twice.
        assert!(Lock::on(&place.row(), which, &place.results).is_err());
        assert!(is_locked(&file), "the second one took the first away");
        lock.take_off().unwrap();
        assert!(!is_locked(&file));
        assert_eq!(place.notes(), 0);
    }
    assert!(!crate::renamed::rename_fails(&place.folder).unwrap());
}

/// U1 and U2: a row that returns early, with a failure or with an error of the tool's own. There is no helper here, so the
/// lock itself has to have come off.
#[test]
fn a_lock_takes_itself_off_where_the_row_returns_early() {
    let place = Place::new();
    let file = place.folder.join(Which::Record.name());
    let row = |fails: bool| -> Result<&'static str> {
        let _lock = Lock::with(&place.row(), Which::Record, &place.results, false)?;
        assert!(is_locked(&file));
        if fails {
            return error("made up");
        }
        Ok("FAILED")
    };
    assert_eq!(row(false).unwrap(), "FAILED");
    assert!(!is_locked(&file), "after a failure of the row");
    row(true).unwrap_err();
    assert!(!is_locked(&file), "after an error");
    // And where the row panics.
    let panicked = std::panic::catch_unwind(|| {
        let _lock = Lock::with(&place.row(), Which::Record, &place.results, false).unwrap();
        assert!(is_locked(&file));
        panic!("made up");
    });
    assert!(panicked.is_err() && !is_locked(&file), "after a panic");
    assert_eq!(place.notes(), 0);
}

/// Not a test by itself: the program that the next ones end from outside. It locks one of the two files in the folder that
/// they name, and waits.
#[test]
#[ignore = "the tests of a killed tool start it"]
fn locks_and_waits() {
    let results = PathBuf::from(std::env::var_os("ALPHA_QA_LOCKS_IN").unwrap());
    let name = std::env::var("ALPHA_QA_LOCKS").unwrap();
    let which = Which::ALL.into_iter().find(|which| which.name() == name);
    let place = Place {
        folder: results.join("s19").join("package"),
        results,
    };
    let _lock = Lock::on(&place.row(), which.unwrap(), &place.results).unwrap();
    std::thread::sleep(Duration::from_secs(60));
}

/// Starts [`locks_and_waits`] as a program of its own, and waits until the file is locked. Gives the program, and the
/// helper's number from the note.
fn locking_program(place: &Place, which: Which) -> (system::Started, u32) {
    let started = system::Started::spawn(
        Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "locked::tests::locks_and_waits", "--ignored"])
            .env("ALPHA_QA_LOCKS_IN", &place.results)
            .env("ALPHA_QA_LOCKS", which.name())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null()),
    )
    .unwrap();
    let file = place.folder.join(which.name());
    let since = Instant::now();
    while !is_locked(&file) {
        assert!(
            since.elapsed() < Duration::from_secs(20),
            "it locked nothing"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    let notes = place.results.join(FOLDER);
    let note = std::fs::read_dir(notes).unwrap().next().unwrap().unwrap();
    let text = std::fs::read_to_string(note.path()).unwrap();
    let helper = text.lines().find_map(|line| line.strip_prefix("helper="));
    (started, helper.unwrap().parse().unwrap())
}

/// U3 and U4: Control and C, which goes to the tool's whole group, and a kill of the tool. Only the helper can take the
/// lock off then, from either file.
#[test]
fn the_helper_takes_the_lock_off_after_control_c_and_after_a_kill() {
    for (signal, number, which) in [("INT", 2, Which::Record), ("KILL", 9, Which::Before)] {
        let place = Place::new();
        let file = place.folder.join(which.name());
        let (mut program, helper) = locking_program(&place, which);
        // The helper goes on after each signal that a person or a closed terminal can send. It ignored them before the
        // lock was on.
        for ignored in ["HUP", "INT", "QUIT", "TERM"] {
            system::signal_group(helper, ignored).unwrap();
        }
        assert!(is_locked(&file), "{signal}: a signal to the helper did it");
        program.signal(signal).unwrap();
        // It ended by that signal, and not by an error of its own, after which its lock would have come off by itself.
        let ended = program.wait(PATIENCE).unwrap();
        assert_eq!(ended.and_then(|status| status.signal()), Some(number));
        assert!(free_soon(&file), "{signal}: {which:?} is still locked");
        // The note is still there, and the next run finds nothing left to do, and says so.
        assert_eq!(place.notes(), 1);
        assert_eq!(end_left(&place.results).unwrap().len(), 1);
        assert_eq!(place.notes(), 0);
    }
}

/// The helper by itself, beside a locked record. It takes the lock off only in the folder that has the numbers it was
/// given, and not where it is told that the lock is off already.
#[test]
fn the_helper_unlocks_only_the_noted_folder_and_only_if_nobody_did() {
    let place = Place::new();
    let row = place.row();
    let file = place.folder.join(Which::Record.name());
    for (inode, told, status, locked) in [
        (row.inode + 1, "", 1, true),
        (row.inode, "off\n", 0, true),
        (row.inode, "", 0, false),
    ] {
        row.chflags("uchg", Which::Record).unwrap();
        let mut helper = helper(&row.path, row.device, inode).unwrap();
        helper.input(told.as_bytes()).unwrap();
        helper.close_input();
        let ended = helper.wait(PATIENCE).unwrap();
        assert_eq!(ended.and_then(|it| it.code()), Some(status), "{told:?}");
        assert_eq!(is_locked(&file), locked, "status {status}, told {told:?}");
    }
}

/// U5: the helper is killed too, so the lock stays on until the next run reads the note.
#[test]
fn the_next_run_takes_off_what_a_killed_one_and_its_helper_left() {
    let place = Place::new();
    let file = place.folder.join(Which::Record.name());
    let (mut program, helper) = locking_program(&place, Which::Record);
    system::signal_group(helper, "KILL").unwrap();
    program.signal("KILL").unwrap();
    let ended = program.wait(PATIENCE).unwrap();
    assert_eq!(ended.and_then(|status| status.signal()), Some(9));
    std::thread::sleep(Duration::from_secs(1));
    assert!(is_locked(&file), "somebody else took it off");
    let said = end_left(&place.results).unwrap();
    assert!(said[0].ends_with("the lock is off"), "{said:?}");
    assert!(!is_locked(&file));
    assert!(end_left(&place.results).unwrap().is_empty());
}

/// U6: the folder is another one by now, with a locked file of the same name. Neither the next run nor a lock that ends
/// may touch it.
#[test]
fn a_folder_that_took_the_place_of_the_noted_one_is_left_alone() {
    let place = Place::new();
    let file = place.folder.join(Which::Record.name());
    let lock = Lock::with(&place.row(), Which::Record, &place.results, false).unwrap();
    let away = place.results.join("s19").join("away");
    std::fs::rename(&place.folder, &away).unwrap();
    std::fs::create_dir(&place.folder).unwrap();
    std::fs::write(&file, "somebody else's\n").unwrap();
    let locked = Command::new("/usr/bin/chflags")
        .arg("uchg")
        .arg(&file)
        .status();
    assert!(locked.unwrap().success());
    // The lock's own end fails, and says how a person does it.
    let why = lock.take_off().unwrap_err();
    assert!(why.0.contains("COULD NOT BE TAKEN OFF"), "{why}");
    let said = end_left(&place.results).unwrap();
    assert!(said[0].contains("is another one by now"), "{said:?}");
    assert!(is_locked(&file) && is_locked(&away.join(Which::Record.name())));
    assert_eq!(place.notes(), 1);
}

/// A note in these results that names a folder in other ones: nothing there is unlocked.
#[test]
fn a_note_unlocks_nothing_outside_its_own_results() {
    let (place, other) = (Place::new(), Place::new());
    let file = other.folder.join(Which::Record.name());
    let _lock = Lock::with(&other.row(), Which::Record, &other.results, false).unwrap();
    let note = std::fs::read_dir(other.results.join(FOLDER))
        .unwrap()
        .next()
        .unwrap()
        .unwrap();
    std::fs::create_dir(place.results.join(FOLDER)).unwrap();
    let text = std::fs::read(note.path()).unwrap();
    std::fs::write(place.results.join(FOLDER).join(note.file_name()), text).unwrap();
    let said = end_left(&place.results).unwrap();
    assert!(is_locked(&file), "it unlocked a file elsewhere: {said:?}");
    assert!(
        said[0].contains("its folder isn't in these results"),
        "{said:?}"
    );
    assert_eq!(place.notes(), 1);
}

/// F1 to F3: a link, a file with a second name, and a folder that is another one by now. Nothing outside is locked.
#[test]
fn nothing_outside_the_row_s_folder_can_be_locked() {
    let place = Place::new();
    let outside = place.results.join("outside.txt");
    std::fs::write(&outside, "outside\n").unwrap();
    let file = place.folder.join(Which::Record.name());
    let refused = |words: &str| {
        let Err(why) = Lock::on(&place.row(), Which::Record, &place.results) else {
            panic!("{words}: it was locked all the same");
        };
        assert!(why.0.contains(words), "{words}: {why}");
        assert!(!is_locked(&outside), "{words}: the file outside is locked");
        assert_eq!(place.notes(), 0, "{words}");
    };
    std::fs::remove_file(&file).unwrap();
    std::os::unix::fs::symlink(&outside, &file).unwrap();
    refused("is no plain file");
    std::fs::remove_file(&file).unwrap();
    std::fs::hard_link(&outside, &file).unwrap();
    refused("has 2 names");
    std::fs::remove_file(&file).unwrap();
    std::fs::create_dir(&file).unwrap();
    refused("is no plain file");
    // The folder is replaced by a link to another one, once the row has it.
    std::fs::remove_dir(&file).unwrap();
    let row = place.row();
    let other = place.results.join("other");
    std::fs::create_dir(&other).unwrap();
    std::fs::write(other.join(Which::Record.name()), "other\n").unwrap();
    std::fs::rename(&place.folder, place.results.join("s19").join("away")).unwrap();
    std::os::unix::fs::symlink(&other, &place.folder).unwrap();
    let why = Lock::on(&row, Which::Record, &place.results).unwrap_err();
    assert!(why.0.contains("is another one by now"), "{why}");
    assert!(!is_locked(&other.join(Which::Record.name())));
    // And a folder outside the results is none for a lock at all.
    let elsewhere = Unpacked {
        top: place.results.clone(),
        folder: std::env::temp_dir(),
    };
    assert!(RowFolder::of(&elsewhere, &place.results).is_err());
}

/// F4: the system's own call never follows a link, also where the look before it had missed one.
#[test]
fn the_call_itself_never_follows_a_link() {
    let place = Place::new();
    let outside = place.results.join("outside.txt");
    std::fs::write(&outside, "outside\n").unwrap();
    let file = place.folder.join(Which::Record.name());
    std::fs::remove_file(&file).unwrap();
    std::os::unix::fs::symlink(&outside, &file).unwrap();
    place.row().chflags("uchg", Which::Record).unwrap();
    assert!(!is_locked(&outside));
}

/// No other file of this tool can lock one, and the two files of row S19 make no copy that could take a lock with it.
#[test]
fn only_this_file_locks_and_no_copy_takes_a_lock_along() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut locks = Vec::new();
    for entry in std::fs::read_dir(&source).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "rs") {
            let text = std::fs::read_to_string(&path).unwrap();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if text.contains("uchg") || text.contains("chflags") {
                locks.push(name.clone());
            }
            if ["locked.rs", "renamed.rs"].contains(&name.as_str()) {
                assert!(!text.contains("fs::copy"), "{name} copies a file");
            }
        }
    }
    assert_eq!(locks, ["locked.rs"]);
}
