//! What the start does to the computer it runs on: QEMU's sockets (H1), the files that it is given
//! and has open (H2), the person's own values in what the package writes (E9, A3), and the
//! person's folders before and after (F3).
//!
//! The person's values are read from the system, held in memory, and never written anywhere: a
//! result names only the kind of value found, never the value. Nothing here changes a setting.

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

use crate::system;

/// QEMU's internet sockets, each as its kind and state alone ("TCP LISTEN", "UDP"): no address,
/// no user. An error says why they were not listed.
pub fn sockets(pid: u32) -> std::result::Result<Vec<String>, String> {
    let said = system::run(
        Command::new("lsof").args(["-nP", "-a", "-p", &pid.to_string(), "-i"]),
        Duration::from_secs(20),
    )
    .map_err(|e| e.0)?;
    // lsof ends with status 1 when it finds nothing to list.
    if !said.ok() && !said.out.trim().is_empty() {
        return Err("lsof could not list QEMU's sockets".to_owned());
    }
    Ok(said
        .out
        .lines()
        .skip(1)
        .map(|line| {
            let words: Vec<&str> = line.split_whitespace().collect();
            let kind = words
                .iter()
                .find(|w| matches!(**w, "TCP" | "UDP"))
                .copied()
                .unwrap_or("other");
            if line.contains("(LISTEN)") {
                format!("{kind} LISTEN")
            } else {
                kind.to_owned()
            }
        })
        .collect())
}

/// The files that QEMU's `arguments` name outside `folder`, the package's own, which the start file
/// runs QEMU from (H2): each as the option that it stands behind and its name alone, since the
/// folders before it can hold the person's name.
///
/// This doesn't know which of QEMU's options take a file. So each argument is parted at every ",",
/// "=", ":" and "\"", and each part counts: one that begins with "/" or "~", or that has ".." among
/// its folders, names a file from elsewhere, and so does one that leads out of the folder by a link.
///
/// An argument with "host=" would give the machine a device or an address of this computer's. It is
/// found too, and named by its option and that word alone, since the rest can be such an address.
#[must_use]
pub fn elsewhere(arguments: &[String], folder: &Path) -> Vec<String> {
    const PARTED_AT: [char; 4] = [',', '=', ':', '"'];
    let mut found = Vec::new();
    let mut option = "";
    for argument in arguments {
        if argument.starts_with('-') {
            option = argument.split(PARTED_AT).next().unwrap_or("");
        }
        if argument.contains("host=") {
            found.push(format!("{option} host="));
        }
        for part in argument.split(PARTED_AT) {
            let path = Path::new(part);
            if part.starts_with(['/', '~'])
                || path.components().any(|step| step == Component::ParentDir)
                || leads_out(folder, path)
            {
                let name = path
                    .file_name()
                    .map_or("a folder".into(), |name| name.to_string_lossy());
                found.push(format!("{option} {name}"));
            }
        }
    }
    found
}

/// How many of QEMU's `arguments` are its option `-boot`, which it also takes with two dashes (J14 to
/// J16). With `-boot menu=on` and a waiting time the firmware waits for a key, and one that a person
/// presses then opens the firmware's own menu and settings, in place of our start. Its value is not given
/// back, since it can name a picture in the person's folder.
#[must_use]
pub fn boot_options(arguments: &[String]) -> usize {
    arguments
        .iter()
        .filter(|argument| matches!(argument.as_str(), "-boot" | "--boot"))
        .count()
}

/// Whether `path`, taken from `folder`, is there and lies outside it.
fn leads_out(folder: &Path, path: &Path) -> bool {
    let (Ok(top), Ok(real)) = (folder.canonicalize(), folder.join(path).canonicalize()) else {
        return false;
    };
    !real.starts_with(top)
}

/// The files and folders that QEMU has open, from `lsof`, or why they were not listed (H2's look).
pub fn open_files(pid: u32) -> std::result::Result<Vec<PathBuf>, String> {
    let said = system::run(
        Command::new("lsof").args(["-nP", "-a", "-p", &pid.to_string(), "-F", "tn"]),
        Duration::from_secs(20),
    )
    .map_err(|e| e.0)?;
    let files = files(&said.out);
    if files.is_empty() {
        return Err("lsof could not list QEMU's open files".to_owned());
    }
    Ok(files)
}

/// The files and folders in what `lsof -F tn` prints, each once: a row "t" with the kind, and
/// then a row "n" with the name.
fn files(listed: &str) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = Vec::new();
    let mut kind = "";
    for row in listed.lines() {
        if let Some(new) = row.strip_prefix('t') {
            kind = new;
        } else if let Some(name) = row.strip_prefix('n')
            && matches!(kind, "REG" | "DIR")
        {
            let file = PathBuf::from(name);
            if !files.contains(&file) {
                files.push(file);
            }
        }
    }
    files
}

/// Where `files` lie, in words: how many in `folder`, the package's own, in `program`, QEMU's own
/// folder, and in the folders of the system and of installed programs, and the names of the
/// others, each with the kind of place in words of the tool's own. They can lie in the person's folders,
/// `home`, so no path is given.
#[must_use]
pub fn where_they_lie(
    files: &[PathBuf],
    folder: &Path,
    program: &Path,
    home: Option<&Path>,
) -> String {
    const SYSTEM: [&str; 6] = ["/System", "/Library", "/usr", "/lib", "/lib64", "/opt"];
    let real = |path: &Path| path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let (folder, program) = (real(folder), real(program));
    let (mut package, mut own, mut system, mut others) = (0, 0, 0, Vec::new());
    for file in files {
        if file.starts_with(&folder) {
            package += 1;
        } else if file.starts_with(&program) {
            own += 1;
        } else if SYSTEM.iter().any(|place| file.starts_with(place)) {
            system += 1;
        } else {
            others.push(format!(
                "{} ({})",
                file.file_name()
                    .map_or("a folder".into(), |name| name.to_string_lossy()),
                kind_of_place(file, home)
            ));
        }
    }
    let others = if others.is_empty() {
        "none".to_owned()
    } else {
        others.join(", ")
    };
    format!(
        "{} files and folders open: {package} in the package's folder, {own} in QEMU's own, {system} of the system and of installed programs; elsewhere: {others}",
        files.len()
    )
}

/// What kind of place `file` lies in, in words that name no folder. On macOS the system gives each user two
/// folders of its own, below `/private/var/folders` and two more names: `C` for caches and `T` for what is
/// temporary (`confstr`'s manual page, `_CS_DARWIN_USER_CACHE_DIR` and `_CS_DARWIN_USER_TEMP_DIR`).
fn kind_of_place(file: &Path, home: Option<&Path>) -> &'static str {
    let below = |top: &str| {
        file.strip_prefix(Path::new("/private").join(top))
            .or_else(|_| file.strip_prefix(Path::new("/").join(top)))
            .ok()
    };
    if let Some(users) = below("var/folders") {
        return match users.iter().nth(2).and_then(|name| name.to_str()) {
            Some("C") => "the system's cache for this user",
            Some("T") => "the system's temporary folder for this user",
            _ => "another folder of the system's for this user",
        };
    }
    if let Some(in_home) = home.and_then(|home| file.strip_prefix(home).ok()) {
        return if in_home.starts_with("Library/Caches") {
            "the user's own caches"
        } else if in_home.starts_with("Library") {
            "the user's own Library"
        } else {
            "the user's own files"
        };
    }
    if below("var").is_some() {
        "the system's own data"
    } else if below("tmp").is_some() {
        "the temporary folder that all users share"
    } else {
        "a place that the tool doesn't know"
    }
}

/// Where the project's own public address is read from, from the repository's root: the
/// package's source of `START-HERE.txt`. A value that stands only inside that address, as a
/// user name can stand in the name of a GitHub organisation, is the project's, not the
/// person's.
pub const PUBLIC_ADDRESS_SOURCE: &str = "developer-tools/alpha-package/src/START-HERE.txt";

/// Each GitHub address in `text`, cut to its owner and repository, once.
#[must_use]
pub fn public_addresses(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (at, _) in text.match_indices("https://github.com/") {
        let rest = &text[at..];
        let end = rest
            .find(|c: char| c.is_whitespace() || matches!(c, ')' | '>' | '"' | '\'' | '`'))
            .unwrap_or(rest.len());
        let parts: Vec<&str> = rest[..end].split('/').take(5).collect();
        if parts.len() == 5 && parts[3..].iter().all(|p| !p.is_empty()) {
            let address = parts.join("/");
            if !found.contains(&address) {
                found.push(address);
            }
        }
    }
    found
}

/// The person's own values, which nothing of the package may hold, and the project's public
/// addresses, inside which a value is not looked for.
#[derive(Default)]
pub struct Personal {
    values: Vec<(&'static str, String)>,
    public: Vec<String>,
}

impl std::fmt::Debug for Personal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // The values themselves are never shown.
        write!(
            f,
            "Personal({} values of kinds {:?})",
            self.values.len(),
            self.kinds()
        )
    }
}

impl Personal {
    /// Reads them from the system: the user's name and home folder, the computer's names, its
    /// network addresses, and on macOS its serial number.
    #[must_use]
    pub fn read() -> Self {
        let mut personal = Self::default();
        let said = |program: &str, args: &[&str]| {
            system::run(Command::new(program).args(args), Duration::from_secs(20))
                .ok()
                .filter(system::Said::ok)
                .map(|s| s.out)
        };
        if let Some(user) = said("id", &["-un"]) {
            personal.add("user name", user.trim());
        }
        if let Some(home) = std::env::var_os("HOME") {
            personal.add("home folder", &home.to_string_lossy());
        }
        if let Some(host) = said("hostname", &[]) {
            personal.add("computer name", host.trim());
            personal.add("computer name", host.trim().split('.').next().unwrap_or(""));
        }
        if cfg!(target_os = "macos") {
            for key in ["ComputerName", "LocalHostName"] {
                if let Some(name) = said("scutil", &["--get", key]) {
                    personal.add("computer name", name.trim());
                }
            }
            if let Some(ioreg) = said("ioreg", &["-c", "IOPlatformExpertDevice", "-d", "2"]) {
                for line in ioreg
                    .lines()
                    .filter(|l| l.contains("\"IOPlatformSerialNumber\""))
                {
                    if let Some(serial) = line.rsplit('"').nth(1) {
                        personal.add("serial number", serial);
                    }
                }
            }
        }
        let interfaces = said("ifconfig", &["-a"]).or_else(|| said("/sbin/ifconfig", &["-a"]));
        for line in interfaces.unwrap_or_default().lines() {
            let words: Vec<&str> = line.split_whitespace().collect();
            match words.as_slice() {
                ["ether", mac, ..] => personal.add("network address", mac),
                ["inet", ip, ..] | ["inet6", ip, ..] => {
                    let ip = ip.split('%').next().unwrap_or(ip);
                    if !matches!(ip, "127.0.0.1" | "::1" | "fe80::1") {
                        personal.add("network address", ip);
                    }
                }
                _ => {}
            }
        }
        personal
    }

    /// The same values, not looked for inside the project's `public` addresses.
    #[must_use]
    pub fn outside(mut self, public: Vec<String>) -> Self {
        self.public = public;
        self
    }

    /// Adds a value, if it is long enough to mean something in a search.
    fn add(&mut self, kind: &'static str, value: &str) {
        let value = value.trim();
        if value.len() >= 3 && !self.values.iter().any(|(_, v)| v == value) {
            self.values.push((kind, value.to_owned()));
        }
    }

    /// The kinds of value it holds.
    #[must_use]
    pub fn kinds(&self) -> Vec<&'static str> {
        let mut kinds: Vec<&'static str> = self.values.iter().map(|(k, _)| *k).collect();
        kinds.dedup();
        kinds
    }

    /// The kinds of value that stand in `text`, each once; never the values.
    #[must_use]
    pub fn found_in(&self, text: &str) -> Vec<&'static str> {
        let mut lower = text.to_ascii_lowercase();
        for address in &self.public {
            lower = lower.replace(&address.to_ascii_lowercase(), " ");
        }
        let mut kinds = Vec::new();
        for (kind, value) in &self.values {
            if lower.contains(&value.to_ascii_lowercase()) && !kinds.contains(kind) {
                kinds.push(*kind);
            }
        }
        kinds
    }
}

/// The places the person's own files are looked at for F3: the home folder's top and the folders
/// of it where programs keep what they write, and the temporary folders.
#[must_use]
pub fn places() -> Vec<PathBuf> {
    let mut places = Vec::new();
    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        for sub in [
            "",
            ".config",
            ".cache",
            ".local/share",
            "Library/Preferences",
            "Library/Saved Application State",
            "Library/Application Support",
            "Library/Caches",
        ] {
            places.push(home.join(sub));
        }
    }
    places.push(std::env::temp_dir());
    places.push(PathBuf::from("/tmp"));
    places
}

/// Each entry at the top of `places`, with when it last changed.
#[must_use]
pub fn snapshot(places: &[PathBuf]) -> BTreeMap<PathBuf, Option<SystemTime>> {
    let mut entries = BTreeMap::new();
    for place in places {
        let Ok(read) = std::fs::read_dir(place) else {
            continue;
        };
        for entry in read.flatten() {
            let changed = entry.metadata().ok().and_then(|m| m.modified().ok());
            entries.insert(entry.path(), changed);
        }
    }
    entries
}

/// What changed between two snapshots, outside `own` (this tool's folders): the entries whose
/// names say QEMU or the product, by name with the home folder as `~`, and a count of the others,
/// which other programs may have written.
#[must_use]
pub fn changed(
    before: &BTreeMap<PathBuf, Option<SystemTime>>,
    after: &BTreeMap<PathBuf, Option<SystemTime>>,
    own: &[PathBuf],
) -> (Vec<String>, usize) {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let mut ours = Vec::new();
    let mut others = 0;
    for (path, when) in after {
        if before.get(path) == Some(when) || own.iter().any(|o| path.starts_with(o)) {
            continue;
        }
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        if name.starts_with("alpha-qa-") {
            // This tool's own temporary folders, which it deletes.
            continue;
        }
        if ["qemu", "intuence"].iter().any(|w| name.contains(w)) {
            let shown = match &home {
                Some(home) if path.starts_with(home) => Path::new("~")
                    .join(path.strip_prefix(home).unwrap_or(path))
                    .display()
                    .to_string(),
                _ => path.display().to_string(),
            };
            ours.push(shown);
        } else {
            others += 1;
        }
    }
    (ours, others)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_kinds_and_never_values() {
        let mut personal = Personal::default();
        personal.add("user name", "someone");
        personal.add("network address", "AA:BB:CC:DD:EE:01");
        personal.add("user name", "x");
        assert_eq!(personal.kinds(), ["user name", "network address"]);
        let found = personal.found_in("intuence-kernel: mac aa:bb:cc:dd:ee:01 for SOMEONE");
        assert_eq!(found, ["user name", "network address"]);
        assert!(personal.found_in("nothing of theirs").is_empty());
        assert!(!format!("{personal:?}").contains("someone"));
    }

    #[test]
    fn a_value_inside_the_projects_address_is_the_projects() {
        let page = "Report it at https://github.com/someone-os/project/issues, please.";
        let public = public_addresses(page);
        assert_eq!(public, ["https://github.com/someone-os/project"]);
        let mut personal = Personal::default();
        personal.add("user name", "someone");
        let personal = personal.outside(public);
        assert!(personal.found_in(page).is_empty());
        assert_eq!(personal.found_in("Built by someone."), ["user name"]);
        assert_eq!(
            personal.found_in("https://github.com/someone/other"),
            ["user name"]
        );
        assert!(public_addresses("https://github.com/ and https://github.com/x").is_empty());
    }

    /// What gives QEMU its firmware's code in `start.sh`, since TASKS item 390 and in Alpha 1.
    const FIRMWARE: &str = "if=pflash,format=raw,readonly=on,file=run/firmware-code.fd";
    const ALPHA_1_FIRMWARE: &str =
        "if=pflash,format=raw,readonly=on,file=/opt/homebrew/share/qemu/edk2-x86_64-code.fd";

    /// Every argument that `start.sh` gives QEMU since TASKS item 444, word for word, for a start
    /// without a window on QEMU's software processor.
    const GIVEN: [&str; 55] = [
        "-machine",
        "q35,i8042=off",
        "-cpu",
        "max",
        "-nodefaults",
        "-no-user-config",
        "-no-reboot",
        "-name",
        "Intuence Operating System",
        "-m",
        "512M",
        "-smp",
        "2",
        "-object",
        "memory-backend-ram,id=onuma0,size=256M",
        "-object",
        "memory-backend-ram,id=onuma1,size=256M",
        "-numa",
        "node,nodeid=0,memdev=onuma0",
        "-numa",
        "node,nodeid=1,memdev=onuma1",
        "-numa",
        "dist,src=0,dst=1,val=21",
        "-drive",
        FIRMWARE,
        "-drive",
        "if=pflash,format=raw,file=run/firmware-variables.fd",
        "-device",
        "intel-iommu,intremap=on,eim=on",
        "-drive",
        "if=none,id=nvme0,format=raw,file=run/test-disk.img",
        "-device",
        "nvme,serial=TESTDISK0001,drive=nvme0",
        "-netdev",
        "user,id=net0,restrict=on,tftp=net",
        "-device",
        "virtio-net-pci,netdev=net0,mac=52:54:00:aa:bb:cc,disable-legacy=on,iommu_platform=on",
        "-drive",
        "if=none,id=boot,format=raw,readonly=on,file=fat:boot",
        "-device",
        "virtio-blk-pci,drive=boot,disable-legacy=on,bootindex=0",
        "-vga",
        "std",
        "-device",
        "qemu-xhci,id=usb",
        "-device",
        "usb-tablet,bus=usb.0",
        "-device",
        "i8042",
        "-display",
        "none",
        "-monitor",
        "none",
        "-serial",
        "file:intuence-log.txt",
    ];

    fn owned(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| (*word).to_owned()).collect()
    }

    #[test]
    fn an_option_that_makes_the_firmware_wait_is_counted() {
        // The start file's own words have "boot" in them, as a drive's name, a folder and an index.
        assert_eq!(boot_options(&owned(&GIVEN)), 0);
        for option in ["-boot", "--boot"] {
            let mut given = owned(&GIVEN);
            given.extend(owned(&[option, "menu=on,splash-time=20000"]));
            assert_eq!(boot_options(&given), 1, "{option}");
        }
    }

    #[test]
    fn every_file_that_qemu_is_given_lies_in_the_packages_folder() {
        let folder = Path::new("/no/such/folder");
        assert!(elsewhere(&owned(&GIVEN), folder).is_empty());
        // Alpha 1's start file gives the firmware from QEMU's own folder.
        let alpha_1 = GIVEN.map(|word| {
            if word == FIRMWARE {
                ALPHA_1_FIRMWARE
            } else {
                word
            }
        });
        let found = elsewhere(&owned(&alpha_1), folder);
        assert_eq!(found, ["-drive edk2-x86_64-code.fd"]);
        for (option, value, name) in [
            ("-drive", "if=none,file=../else/where.img", "where.img"),
            ("-drive", "if=none,file=run/../../where.img", "where.img"),
            ("-drive", "if=none,file=fat:rw:/else/where", "where"),
            ("-serial", "file:~/where.txt", "where.txt"),
            ("-monitor", "unix:/else/where.sock,server", "where.sock"),
            (
                "-device",
                "virtio-net-pci,romfile=/else/where.rom",
                "where.rom",
            ),
            // Options that this tool has never seen the start file use.
            ("-bios", "/else/where.fd", "where.fd"),
            ("-L", "..", "a folder"),
            (
                "-blockdev",
                "{\"driver\":\"file\",\"filename\":\"/else/where.img\"}",
                "where.img",
            ),
        ] {
            let mut given = owned(&GIVEN);
            given.extend(owned(&[option, value]));
            let found = elsewhere(&given, folder);
            assert_eq!(found, [format!("{option} {name}")], "{value}");
        }
    }

    #[test]
    fn what_a_result_says_of_an_argument_has_no_folder_and_no_address() {
        let folder = Path::new("/no/such/folder");
        for (given, said) in [
            // A device of this computer's, and a place in a network.
            (
                &["-device", "vfio-pci,host=some:address"][..],
                "-device host=",
            ),
            (
                &["-chardev", "socket,host=some.where,port=1"],
                "-chardev host=",
            ),
            // An option with its value in one argument.
            (&["-drive=file=/else/where.img"], "-drive where.img"),
        ] {
            assert_eq!(elsewhere(&owned(given), folder), [said]);
        }
    }

    #[test]
    fn a_link_out_of_the_packages_folder_is_found() {
        let top = system::temporary("links").unwrap();
        let folder = top.join("package");
        std::fs::create_dir_all(folder.join("run")).unwrap();
        std::fs::write(top.join("code.fd"), b"x").unwrap();
        std::fs::write(folder.join("run/copy.fd"), b"x").unwrap();
        std::os::unix::fs::symlink(top.join("code.fd"), folder.join("run/link.fd")).unwrap();
        let of = |file: &str| elsewhere(&owned(&["-drive", &format!("file=run/{file}")]), &folder);
        assert!(of("copy.fd").is_empty());
        assert_eq!(of("link.fd"), ["-drive link.fd"]);
        std::fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn open_files_are_counted_by_place_and_others_are_named_without_their_folders() {
        let listed = "p4711\nfcwd\ntDIR\nn/p/package\nftxt\ntREG\nn/q/bin/qemu\nf3\ntREG\nn/p/package/run/disk.img\n\
                      f4\ntREG\nn/p/package/run/disk.img\nf5\ntunix\nn/t/monitor\nf6\ntREG\nn/System/font.ttc\n\
                      f7\ntREG\nn/Users/someone/cache.db\n";
        let files = files(listed);
        assert_eq!(files.len(), 5);
        let words = where_they_lie(
            &files,
            Path::new("/p/package"),
            Path::new("/q"),
            Some(Path::new("/Users/someone")),
        );
        assert_eq!(
            words,
            "5 files and folders open: 2 in the package's folder, 1 in QEMU's own, 1 of the system and of installed programs; elsewhere: cache.db (the user's own files)"
        );
    }

    #[test]
    fn each_kind_of_place_has_its_words_and_no_folder_is_in_them() {
        let home = Path::new("/Users/someone");
        for (file, words) in [
            (
                "/private/var/folders/ab/xyz123/C/x.csstore",
                "the system's cache for this user",
            ),
            (
                "/var/folders/ab/xyz123/T/x",
                "the system's temporary folder for this user",
            ),
            (
                "/private/var/folders/ab/xyz123/0/x",
                "another folder of the system's for this user",
            ),
            (
                "/private/var/folders/ab",
                "another folder of the system's for this user",
            ),
            ("/private/var/db/timezone/x.dat", "the system's own data"),
            (
                "/private/tmp/x",
                "the temporary folder that all users share",
            ),
            ("/tmp/x", "the temporary folder that all users share"),
            ("/Users/someone/Library/Caches/x", "the user's own caches"),
            ("/Users/someone/Library/Fonts/x", "the user's own Library"),
            ("/Users/someone/Documents/x", "the user's own files"),
            ("/Users/another/x", "a place that the tool doesn't know"),
            ("/variable/x", "a place that the tool doesn't know"),
        ] {
            assert_eq!(kind_of_place(Path::new(file), Some(home)), words, "{file}");
            assert!(!words.contains('/') && !words.contains("someone"));
        }
        // Without a home folder in the environment, nothing is taken for the user's own.
        assert_eq!(
            kind_of_place(Path::new("/Users/someone/x"), None),
            "a place that the tool doesn't know"
        );
    }

    #[test]
    fn a_new_file_of_ours_is_named_and_others_are_counted() {
        let folder = system::temporary("places").unwrap();
        let places = vec![folder.clone()];
        let before = snapshot(&places);
        std::fs::write(folder.join("qemu-leftover.txt"), b"x").unwrap();
        std::fs::write(folder.join("someone-elses.txt"), b"x").unwrap();
        let after = snapshot(&places);
        let (ours, others) = changed(&before, &after, &[]);
        assert_eq!(ours.len(), 1);
        assert!(ours[0].ends_with("qemu-leftover.txt"));
        assert_eq!(others, 1);
        assert_eq!(
            changed(&before, &after, std::slice::from_ref(&folder)),
            (Vec::new(), 0)
        );
        std::fs::remove_dir_all(folder).unwrap();
    }
}
