//! `text-tables`: writes the text engine's tables, or checks that they are what it would write.
//!
//! ```text
//! text-tables write --data DIR --out DIR
//! text-tables check --data DIR --out DIR
//! ```
//!
//! `--data` holds Unicode's files under their own paths, and `--out` is the engine's folder of
//! tables. A thin client of the library: it reads its arguments and the files, and writes or
//! compares what the library returns.
#![forbid(unsafe_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage:
  text-tables write --data DIR --out DIR
  text-tables check --data DIR --out DIR";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("text-tables: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let command = args.next().ok_or(USAGE)?;
    let checks = match command.as_str() {
        "write" => false,
        "check" => true,
        _ => return Err(format!("unknown command {command}\n{USAGE}")),
    };
    let (mut data, mut out) = (None, None);
    while let Some(name) = args.next() {
        let place = match name.as_str() {
            "--data" => &mut data,
            "--out" => &mut out,
            _ => return Err(format!("unknown option {name}\n{USAGE}")),
        };
        let value = args
            .next()
            .ok_or(format!("{name} needs a value\n{USAGE}"))?;
        *place = Some(PathBuf::from(value));
    }
    let (data, out) = data.zip(out).ok_or(USAGE)?;

    let written = text_tables::write(|source| read(&data.join(source.path)))?;
    for file in &written {
        let path = out.join(file.path);
        if !checks {
            fs::write(&path, &file.text).map_err(|e| format!("{}: {e}", path.display()))?;
            println!("text-tables: wrote {}", path.display());
        } else if read(&path)? == file.text.as_bytes() {
            println!("text-tables: {} is up to date", path.display());
        } else {
            return Err(format!(
                "{}: not what the tool writes from Unicode's files",
                path.display()
            ));
        }
    }
    Ok(())
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}
