//! `text-tables`: writes the text engine's tables from Unicode's data files (ADR-0024 T4;
//! CLAUDE.md §51).
//!
//! A library first; the command is a thin client of it (CLAUDE.md §70). The library reads no file
//! and writes none: its caller hands it each source's bytes and gets the text of each table back.
//! So a test can hand it changed bytes, and the output depends on its inputs alone (§75).
//!
//! **Only the listed files.** [`SOURCES`] names each file, its size and its SHA-256, and any other
//! bytes are refused. **Nothing is guessed:** a line in a form this tool does not know, a value it
//! does not know, or a file without the default it should state is an error that names the place.
#![forbid(unsafe_code)]

mod heading;
mod hidden;
mod letters;
mod lines;
mod sources;
mod table;
pub mod ucd;

pub use sources::{SOURCES, Source, TEST_FILES, UNICODE_VERSION};
pub use table::Table;

/// One written file: its path below the engine's `src/tables`, and its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Written {
    pub path: &'static str,
    pub text: String,
}

/// Writes every table. `read` gives the bytes of one source; each is checked against [`SOURCES`]
/// before anything is taken from it.
pub fn write(
    mut read: impl FnMut(&Source) -> Result<Vec<u8>, String>,
) -> Result<Vec<Written>, String> {
    let mut given = |path: &str| -> Result<Vec<u8>, String> {
        let source = sources::named(path)?;
        let bytes = read(source)?;
        source.check(&bytes)?;
        Ok(bytes)
    };
    Ok(vec![
        hidden::write(&mut given)?,
        letters::write(&mut given)?,
        lines::write(&mut given)?,
    ])
}
