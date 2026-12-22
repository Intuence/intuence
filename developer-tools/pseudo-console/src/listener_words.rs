//! What the Ctrl+C listener is told, what it says and how it ends (TASKS item 400's probe, round 3). The listener and
//! the test that starts it both build this one file, so that what one writes is what the other looks for.

/// The listener's first argument. It does nothing about Ctrl+C but count it.
pub(crate) const AS_STARTED: &str = "as-started";
/// As above, once it has turned Ctrl+C on for itself.
pub(crate) const TURNED_ON: &str = "turned-on";
/// As the first, once it has made itself ignore Ctrl+C.
pub(crate) const IGNORED: &str = "ignored";

/// The front of each line it writes, on the screen and in its file.
pub(crate) const FRONT: &str = "listener-400: ";

/// The whole line that says its handler is set and its input mode is read. Ctrl+C is typed only once it is there.
pub(crate) const READY: &str = "ready";
/// The start of the line that says a Ctrl+C reached it.
pub(crate) const CAME: &str = "Ctrl+C came";
/// The start of the line that says none did in its time.
pub(crate) const NONE: &str = "none";
/// The start of the line that says it could not set itself up, with the call and Windows's error number after it.
pub(crate) const FAULT: &str = "it could not set itself up";

/// For how many seconds it listens, at the least, from the moment its ready line is written.
pub(crate) const LISTENS_SECONDS: u64 = 10;

/// Its exit codes, none of them 0 or 1, so that an ordinary end can't look like a result.
pub(crate) const EXIT_CAME: u8 = 10;
pub(crate) const EXIT_NONE: u8 = 11;
pub(crate) const EXIT_FAULT: u8 = 12;
