//! D7: QEMU's window at its first size, on macOS, where the system gives it without any right being asked
//! for (C3). Beside it, whether macOS shows that window now, and whether QEMU is in front.
//!
//! One `osascript` script in JavaScript first asks whether the screen is on, unlocked and on the
//! console. If not, nothing more is asked, and D7 is "not run". Otherwise it goes through the windows of the
//! session, keeps only those whose owner is QEMU's process, found by the number the stand-in
//! recorded, and gives back only their width and height in points, the main display's size, and two answers
//! of yes or no. No window's name is read, and nothing of another program's window leaves the script. Nothing
//! is woken, unlocked, clicked or photographed.
//!
//! By Apple's own header (`CGWindow.h`), the list has all windows of the session with one option and only
//! those on the screen with another, and each window says whether it is on the screen. It no longer says on
//! which desktop. So a window that isn't on the screen can be on another desktop, and the tool can't say so.
//! On 2026-12-31 QEMU opened three windows, and none was on the screen for macOS (TASKS item 425).
//!
//! So the first size is judged from a hidden window too, and the row says "shown" or "hidden". A trial of the
//! same day bears that out: a window of a small program's had the same size while it was shown and after it was
//! taken away. Where the window opens, and whether a person sees it, is a person's to say, in a row beside it.
//!
//! The program in front is the one that gets the keys (`NSWorkspace.h`). A new window of a program that isn't
//! in front can open behind the others.

use std::process::Command;
use std::time::Duration;

use crate::report::Outcome;
use crate::system;

/// What macOS says of QEMU's window at one moment, or why it was not asked.
pub type Look = std::result::Result<Seen, String>;

/// QEMU's window, as macOS has it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seen {
    /// Its size, if QEMU has one at all, and whether it is on the screen.
    pub window: Option<(Measured, bool)>,
    /// Whether QEMU is the program in front, which gets the keys.
    pub in_front: bool,
}

/// QEMU's window and the main display, in points.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Measured {
    /// The window's width.
    pub width: u32,
    /// The window's height, its title bar included.
    pub height: u32,
    /// The main display's width.
    pub display_width: u32,
    /// The main display's height.
    pub display_height: u32,
}

/// How long after the first look the second is made. QEMU's window has had time to open by then.
pub const AGAIN: Duration = Duration::from_secs(5);

/// The script. Its argument is QEMU's process number; it prints "locked", "asleep" or "away", or else
/// "front" or "behind", and after it "none", or four numbers and "shown" or "hidden". Of several windows it
/// takes one on the screen, or else the largest. One without an area is none.
const SCRIPT: &str = r"
ObjC.import('CoreGraphics');
ObjC.import('AppKit');
function run(argv) {
    var pid = parseInt(argv[0], 10);
    var session = ObjC.deepUnwrap(ObjC.castRefToObject($.CGSessionCopyCurrentDictionary()));
    if (!session) { return 'away'; }
    if (session['CGSSessionScreenIsLocked']) { return 'locked'; }
    if (!session['kCGSSessionOnConsoleKey']) { return 'away'; }
    var main = $.CGMainDisplayID();
    if ($.CGDisplayIsAsleep(main)) { return 'asleep'; }
    var first = $.NSWorkspace.sharedWorkspace.frontmostApplication;
    var front = !first.isNil() && first.processIdentifier === pid ? 'front' : 'behind';
    var list = ObjC.castRefToObject($.CGWindowListCopyWindowInfo($.kCGWindowListOptionAll, 0));
    var best = null;
    for (var i = 0; i < list.count; i++) {
        var w = list.objectAtIndex(i);
        var owner = w.objectForKey('kCGWindowOwnerPID');
        if (!owner || owner.intValue !== pid) { continue; }
        var layer = w.objectForKey('kCGWindowLayer');
        if (layer && layer.intValue !== 0) { continue; }
        var on = w.objectForKey('kCGWindowIsOnscreen');
        var shown = on && on.boolValue ? 1 : 0;
        var b = ObjC.deepUnwrap(w.objectForKey('kCGWindowBounds'));
        var area = b.Width * b.Height;
        if (!(area >= 1)) { continue; }
        if (!best || shown > best.shown || (shown === best.shown && area > best.area)) {
            best = { shown: shown, area: area, width: b.Width, height: b.Height };
        }
    }
    if (!best) { return front + ' none'; }
    return front + ' ' + Math.round(best.width) + ' ' + Math.round(best.height) + ' ' +
        $.CGDisplayPixelsWide(main) + ' ' + $.CGDisplayPixelsHigh(main) + ' ' +
        (best.shown ? 'shown' : 'hidden');
}
";

/// Looks once at the window of QEMU's process `pid`.
pub fn look(pid: u32) -> Look {
    if !cfg!(target_os = "macos") {
        return Err("the window's size is read on macOS only".to_owned());
    }
    let said = system::run(
        Command::new("/usr/bin/osascript")
            .args(["-l", "JavaScript", "-e", SCRIPT])
            .arg(pid.to_string()),
        Duration::from_secs(20),
    )
    .map_err(|e| e.0)?;
    if !said.ok() {
        return Err("osascript could not read the windows".to_owned());
    }
    parse(said.out.trim())
}

/// The script's answer.
fn parse(answer: &str) -> Look {
    let unread = || Err("the script's answer did not read".to_owned());
    match answer {
        "locked" => return Err("the screen is locked, so it was not read".to_owned()),
        "asleep" => return Err("the display is asleep, so it was not read".to_owned()),
        "away" => return Err("the session is not on the console, so it was not read".to_owned()),
        _ => {}
    }
    let (in_front, rest) = match answer.split_once(' ') {
        Some(("front", rest)) => (true, rest),
        Some(("behind", rest)) => (false, rest),
        _ => return unread(),
    };
    if rest == "none" {
        return Ok(Seen {
            window: None,
            in_front,
        });
    }
    let (numbers, on_screen) = match rest.rsplit_once(' ') {
        Some((numbers, "shown")) => (numbers, true),
        Some((numbers, "hidden")) => (numbers, false),
        _ => return unread(),
    };
    let numbers: Option<Vec<u32>> = numbers.split(' ').map(|w| w.parse().ok()).collect();
    match numbers.as_deref() {
        // A size that isn't there yet is no size.
        Some(&[0, _, _, _] | &[_, 0, _, _]) => Ok(Seen {
            window: None,
            in_front,
        }),
        Some(&[width, height, display_width, display_height]) => Ok(Seen {
            window: Some((
                Measured {
                    width,
                    height,
                    display_width,
                    display_height,
                },
                on_screen,
            )),
            in_front,
        }),
        _ => unread(),
    }
}

/// D7's first size, from the looks of one start, each with its time from the start's beginning.
///
/// It is judged by the first look that has the window, by the same bounds whether macOS shows it or not, and the
/// words say which of the two it was. The size is set when the window opens.
#[must_use]
pub fn first_size(looks: &[(Duration, Look)]) -> (Outcome, String) {
    let first = looks
        .iter()
        .find_map(|(at, look)| Some((at, look.as_ref().ok()?.window?)));
    if let Some((at, (m, on_screen))) = first {
        let content = f64::from(m.height.saturating_sub(32).max(1));
        let ratio = f64::from(m.width) / content;
        let whole = (ratio - 1.6).abs() < 0.08 && m.width >= 640;
        return (
            if whole {
                Outcome::Passed
            } else {
                Outcome::Failed
            },
            format!(
                "{} by {} points on a main display of {} by {}, {:.1} s after the start began: the page {} in the window. {}",
                m.width,
                m.height,
                m.display_width,
                m.display_height,
                at.as_secs_f64(),
                if whole { "fits whole" } else { "may not fit" },
                if on_screen {
                    "Shown: macOS had it on the screen"
                } else {
                    "Hidden: macOS didn't have it on the screen, so it can be on another desktop, and nobody may have seen it"
                }
            ),
        );
    }
    let words = if looks.iter().any(|(_, look)| look.is_ok()) {
        format!(
            "QEMU had no window with a size, on the screen or elsewhere, asked after {}",
            times(looks.iter().map(|(at, _)| *at))
        )
    } else if let Some((_, Err(why))) = looks.first() {
        why.clone()
    } else {
        "page 1 was never read, so no window was looked for".to_owned()
    };
    (Outcome::NotRun, words)
}

/// Whether QEMU was in front at each look, in words, or `None` if no look says so. A look, and not judged: a
/// start that this tool makes isn't one from a person's terminal.
#[must_use]
pub fn fronts(looks: &[(Duration, Look)]) -> Option<String> {
    let said: Vec<String> = looks
        .iter()
        .filter_map(|(at, look)| {
            let front = look.as_ref().ok()?.in_front;
            let word = if front { "yes" } else { "no" };
            Some(format!("{word} after {:.1} s", at.as_secs_f64()))
        })
        .collect();
    (!said.is_empty()).then(|| said.join(", "))
}

/// Times in words, such as "2.3 s and 7.4 s".
fn times(of: impl Iterator<Item = Duration>) -> String {
    of.map(|at| format!("{:.1} s", at.as_secs_f64()))
        .collect::<Vec<_>>()
        .join(" and ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: Measured = Measured {
        width: 640,
        height: 432,
        display_width: 1920,
        display_height: 1080,
    };

    fn seen(window: Option<(Measured, bool)>, in_front: bool) -> Look {
        Ok(Seen { window, in_front })
    }

    #[test]
    fn reads_each_answer_and_nothing_else() {
        for (answer, window, in_front) in [
            ("front 640 432 1920 1080 shown", Some((WINDOW, true)), true),
            (
                "behind 640 432 1920 1080 shown",
                Some((WINDOW, true)),
                false,
            ),
            (
                "behind 640 432 1920 1080 hidden",
                Some((WINDOW, false)),
                false,
            ),
            ("behind none", None, false),
            ("front none", None, true),
            // A window that has no size yet, as the first trial of 2026-12-31 got it.
            ("behind 0 0 1920 1080 hidden", None, false),
            ("behind 640 0 1920 1080 shown", None, false),
            ("front 0 432 1920 1080 hidden", None, true),
        ] {
            assert_eq!(parse(answer), seen(window, in_front), "{answer}");
        }
        assert!(parse("locked").unwrap_err().contains("locked"));
        assert!(parse("asleep").unwrap_err().contains("asleep"));
        assert!(parse("away").unwrap_err().contains("console"));
        for answer in [
            "",
            "none",
            "front",
            "640 432 1920 1080",
            "front 640 432 1920 1080",
            "front 640 432 1920 shown",
            "front 640 432 x 1920 1080 shown",
            "Terminal 640 432 1920 1080 shown",
        ] {
            assert_eq!(
                parse(answer).unwrap_err(),
                "the script's answer did not read",
                "{answer}"
            );
        }
    }

    #[test]
    fn the_script_reads_no_window_name() {
        for word in [
            "kCGWindowName",
            "kCGWindowOwnerName",
            "CGWindowListCreateImage",
            "localizedName",
            "bundle",
        ] {
            assert!(!SCRIPT.contains(word), "{word}");
        }
    }

    #[test]
    fn the_first_size_has_one_measure_and_the_row_says_shown_or_hidden() {
        let at = Duration::from_millis;
        let judged = |looks: &[(Duration, Look)]| first_size(looks);
        let shown = seen(Some((WINDOW, true)), false);
        let hidden = seen(Some((WINDOW, false)), false);
        let none = seen(None, false);
        let sized = |width: u32, height: u32| Measured {
            width,
            height,
            ..WINDOW
        };

        for (window, says, never) in [
            (&shown, "Shown: ", "Hidden"),
            (&hidden, "Hidden: ", "Shown"),
        ] {
            let (outcome, words) = judged(&[(at(2300), window.clone()), (at(7400), none.clone())]);
            assert_eq!(outcome, Outcome::Passed, "{words}");
            assert!(
                words.contains("640 by 432") && words.contains("2.3 s"),
                "{words}"
            );
            assert!(words.contains(says) && !words.contains(never), "{words}");
        }
        // The first size counts, and what macOS says of the window at that moment.
        let (_, words) = judged(&[(at(2300), hidden.clone()), (at(7400), shown.clone())]);
        assert!(
            words.contains("2.3 s") && words.contains("Hidden: "),
            "{words}"
        );
        let (outcome, words) = judged(&[(at(2300), none.clone()), (at(7400), shown.clone())]);
        assert_eq!(outcome, Outcome::Passed);
        assert!(
            words.contains("7.4 s") && words.contains("Shown: "),
            "{words}"
        );
        // Too small, or of another shape: it fails by the same bounds, shown or hidden.
        for on_screen in [true, false] {
            for (width, height) in [(639, 431), (640, 400), (640, 480), (1280, 720)] {
                let look = seen(Some((sized(width, height), on_screen)), true);
                assert_eq!(
                    judged(&[(at(2300), look)]).0,
                    Outcome::Failed,
                    "{width} {height}"
                );
            }
            let twice = seen(Some((sized(1280, 832), on_screen)), true);
            assert_eq!(judged(&[(at(2300), twice)]).0, Outcome::Passed);
        }
        // Without a window nothing is judged, and a refused look has its own reason.
        let refused = parse("locked");
        for (looks, says) in [
            (
                vec![(at(2300), none.clone()), (at(7400), none)],
                "no window with a size, on the screen or elsewhere, asked after 2.3 s and 7.4 s",
            ),
            (vec![(at(2300), refused)], "the screen is locked"),
            (Vec::new(), "page 1 was never read"),
        ] {
            let (outcome, words) = judged(&looks);
            assert_eq!(outcome, Outcome::NotRun);
            assert!(words.contains(says), "{words}");
        }
    }

    #[test]
    fn being_in_front_is_told_for_each_look_that_could_be_made() {
        let at = Duration::from_millis;
        let looks = [
            (at(2300), seen(None, false)),
            (at(7400), seen(Some((WINDOW, true)), true)),
            (at(9000), parse("asleep")),
        ];
        assert_eq!(fronts(&looks).unwrap(), "no after 2.3 s, yes after 7.4 s");
        assert_eq!(fronts(&looks[2..]), None);
    }
}
