//! The first program's image on the boot medium, `\EFI\INTUENCE\FIRST.PROGRAM`, and the boots of one that
//! the loader must not take (ADR-0002 Amendment 8, F1 to F4; TASKS item 245).
//!
//! The kernel's Loader Service starts the program, and the check "program from its file" looks at what it
//! did ([`started_markers`]; TASKS item 247). The image is the one that the build's Loader Service knows
//! ([`ring3::file_image`]): that of `tests/kernel/file-program` on the media of our own boots, and that of
//! `desktop/typing-program` on the package's (TASKS item 444). It is signed in memory with the test key
//! `boot/uefi/trust` holds the public half of, as the kernel is, and with fixed bytes, for the test keys
//! only: the same program gets the same signature each time, also on a host that gives no random numbers.
//! Every boot medium a boot test starts from has it ([`crate::stage`]). A boot that needs another file,
//! or none, puts it there after the medium is laid out ([`absent`] and the functions beside it).
//! A medium takes it from the folder that its kernel was built into ([`Medium`]; TASKS item 444), and the kernel is held
//! to it ([`check_known`]). So the package a tester downloads (`package`) and the boots of its kernel have the program of
//! that kernel's own build. That kernel starts the program once, and has no code for the other runs that our own boots
//! make ([`check_runs`]; TASKS item 275).
//! Whatever is written to a medium is what the program's ELF gives at that moment ([`put`]).
//!
//! What the loader and the kernel say of the image is held against the image itself
//! ([`check_listed`]): its length, its root, which pages may be executable, and what the program has
//! mapped once it is ready.
//!
//! **Where the kernel's table has no program, the check has to fail, and with the right words**
//! ([`has_to_fail`]): [`NOT_THERE`] or [`NOT_KEPT`].

use std::fs;
use std::path::Path;
use std::sync::OnceLock;

use framekernel::bootproof::Proof;
use vnbf_format::signature::{Role, SignatureBlock};
use vnbf_format::{Image, ParseOptions};
use vnbf_pack::exe;
use vnbf_pack::sign::{sign_program, sign_to_be_refused};
use vnbf_pack::{HostKey, SignError, SignOptions, Signer as _};

use crate::ring3::{self, Medium};
use crate::{OsRandom, Result, Scenario, TEST_SIGNING_TIME, read_file, repo_root};

/// The file's name in `\EFI\INTUENCE`.
pub(crate) const FILE: &str = "FIRST.PROGRAM";
/// The text the test key is derived from (`boot/uefi/trust/README.md`): public, so it must never
/// sign anything real (CLAUDE.md §59).
const TEST_KEY: &str = "TEST-ONLY system-boot-program key 1: the test trust store holds it";
/// The text of a second one, whose public half no trust store holds.
const UNKNOWN_KEY: &str = "TEST-ONLY system-boot-program key 2: no trust store holds it";
/// The program's ID in its signed statement.
const ID: &str = "intuence.test.first";
/// The most bytes the loader reads (F1).
const MAX_FILE: usize = 16 << 20;

/// The start of the loader's line on a program it verified.
pub(crate) const VERIFIED: &str = r"intuence-boot: program verified: \EFI\INTUENCE\FIRST.PROGRAM, ";
/// The start of the loader's line on what that cost it (cost ledger row CL68).
pub(crate) const COST: &str = "intuence-boot: program: ";
/// The start of the loader's line on one it did not.
pub(crate) const NO_PROGRAM: &str = r"intuence-boot: no program: \EFI\INTUENCE\FIRST.PROGRAM: ";
/// The start of the kernel's line on the first image of its table.
pub(crate) const LISTED: &str = "intuence-kernel: code integrity: image 0: root ";
/// The kernel's last line on its table, with the one image and with none.
pub(crate) const ONE_LISTED: &str = "intuence-kernel: code integrity: 1 in the table, in ";
pub(crate) const NONE_LISTED: &str = "intuence-kernel: code integrity: 0 in the table, in ";
/// Why the loader refuses a program with one half of its signature wrong, each half by its own words. It puts
/// "bad signature: " in front of them (`ProgramError`, `boot/uefi/src/program.rs`).
const WRONG_ED25519: &str = "bad signature: the Ed25519 signature does not verify over the statement (EquationFailed): the signature or the statement was altered";
const WRONG_MLDSA87: &str = "bad signature: the ML-DSA signature does not verify over the statement (ChallengeMismatch): the signature or the statement was altered";
/// The kernel's line where the sealed images' proof has no program to map
/// (`ipc_proof::prove_sealed_image`).
pub(crate) const NO_IMAGE: &str = "intuence-kernel: sealed image: the boot loader handed over no program, or the kernel refused it, so there is no image to map, and nothing to prove";
/// The starts of the lines that only a boot with a program says: a boot without one fails at each.
pub(crate) const WITH_A_PROGRAM: [&str; 2] = [VERIFIED, "intuence-kernel: code integrity: image "];

/// The name of the kernel's check that has the program started from its file
/// (`framekernel/src/first_file.rs`).
pub(crate) const NAME: &str = Proof::FirstFile.name();
/// What ends the line of that check if it has failed. One of `boot_failures`.
pub(crate) const FAILED: &str = ": program from its file failed";
/// Why the check fails where the loader gave the kernel no program, whatever the loader's reason was.
pub(crate) const NOT_THERE: &str =
    "the boot loader handed over no program, so there is no file to start one from";
/// Why it fails where a processor may still run the firmware's code: the kernel then doesn't keep the
/// loader's memory, and the program lies in it.
pub(crate) const NOT_KEPT: &str =
    "the boot loader handed over a program, and the kernel refused it: its memory was not kept";
/// Why it fails with a good program that this kernel's Loader Service doesn't know.
const ANOTHER: &str =
    "the Loader Service: the file is another program than the one that this kernel was built for";
/// Why it fails with a good program that the service knows, and that declares a processor feature.
const FEATURE: &str =
    "the Loader Service: it refused the file: it needs processor features beyond the baseline";

/// The check's line with `words`.
fn line(words: &str) -> String {
    format!("intuence-kernel: {NAME}: {words}")
}

/// What the check says of its first run, whose program is started, in this order. The figures are left out:
/// [`check_listed`] looks at those that the build knows.
fn first_run_markers() -> Vec<String> {
    let mut markers = ready_markers();
    markers.push(line(
        "the program ran from its file and ended with 0x46494c45, and is to end with 0x46494c45",
    ));
    markers
}

/// What the check says until a program lies ready.
fn ready_markers() -> Vec<String> {
    vec![
        line("the Loader Service ended after "),
        " us and left a program ready; each of the two had its limits and its handles and no others before anything ran in it".into(),
        line(MAPPED),
        line("beside them the program has the pages of system.core and of its start record alone; page tables: "),
    ]
}

/// What the check says in the package's kernel, which makes one program ready and does not start it there: it waits until
/// the checks have ended (TASKS items 275 and 444). What it holds until then is `typed_start`'s to read.
fn one_run_markers() -> Vec<String> {
    let mut markers = ready_markers();
    markers.push(line(
        "the program waits until the checks have ended, and holds ",
    ));
    markers
}

/// What the check says in a boot of ours from a medium that has the program, in this order.
pub(crate) fn started_markers() -> Vec<String> {
    let mut markers = first_run_markers();
    markers.extend([
        line("a second run took "),
        " us: the program has the same mappings true, its entry, its stack and its start record are at other places true, and it was given up before anything ran in it true".into(),
        line("all that both runs made is gone: "),
        line("the same file with other hashes for its pages: no program; the Loader Service: the kernel had to stop it: page 0 of the file is not what its hash says; pages found right 0, "),
        line("the same file with another hash for page "),
        " alone, where the program starts: a program that was started, and the kernel had to stop it: page ".into(),
        " of the file is not what its hash says; pages found right ".into(),
        ", found wrong 1".into(),
        line("the same file under a root that is not listed: no program; the Loader Service: it could not map pages of the file into the program: the kernel's answer was ACCESS_DENIED; pages found right "),
        ", found wrong 0".into(),
        line("all that the three runs made is gone: "),
    ]);
    markers
}

/// How the check's line on the program's mappings begins.
const MAPPED: &str = "mappings and pages: read ";

/// What the kernel says of the runs that only our own boots make: the second one, and those of the three files with
/// something wrong. Each is one piece of a line, with no figure in it, so a kernel's image has it whole.
const OF_OUR_OWN_RUNS: [&str; 4] = [
    "a second run took ",
    "the same file with other hashes for its pages",
    "the same file with another hash for page ",
    "the same file under a root that is not listed",
];

/// `scenario`, a boot test's, for the package's kernel, which makes one run (TASKS item 275): it has to say that, in
/// the place where another kernel has the lines of all its runs, and the boot fails at a word of any other run.
pub(crate) fn of_one_run(scenario: &mut Scenario) {
    crate::swap_markers(scenario, &started_markers(), one_run_markers());
    scenario.failures.extend(OF_OUR_OWN_RUNS);
}

/// Looks in `kernel`, the finished image named `what`, for the words of each run that only our own boots make. The
/// image has to have all of them if it is `ours`, and none if it is not: then it is the package's, which has no code
/// for those runs (TASKS item 275). One search does both, so the look at our own kernel shows that the other one
/// would find them.
pub(crate) fn check_runs(what: &str, kernel: &[u8], ours: bool) -> Result {
    let wrong: Vec<&str> = OF_OUR_OWN_RUNS
        .into_iter()
        .filter(|words| crate::bench::holds(kernel, words.as_bytes()) != ours)
        .collect();
    if wrong.is_empty() {
        return Ok(());
    }
    Err(if ours {
        format!(
            "{what} lacks {wrong:?}, so the search for them in the package's kernel would find nothing whatever that has (TASKS item 275)"
        )
    } else {
        format!(
            "{what} has {wrong:?}: it has code for a run of the Loader Service that only our own boots make (TASKS item 275)"
        )
    })
}

/// Holds `kernel`, the finished image named `what`, to the file that `medium` has: its Loader Service knows this very
/// program.
pub(crate) fn check_known(medium: Medium, what: &str, kernel: &[u8]) -> Result {
    // They are made with what the kernel is held to.
    images(medium)?;
    ring3::check_kernel(medium.target().as_deref(), what, kernel)
}

/// Makes `scenario`, which goes on to the kernel's last line, ask that the check fails, once and with `why`
/// in its line. The words of every other failure are kept, so a second check that fails still ends the boot.
///
/// A boot has to say its markers in their order, so the line has to stand where the kernel prints it: right
/// after the check on the keyboard, with much still to come before the verdict. What a check that ran says
/// ([`started_markers`]) is taken out, if `scenario` asks for it, and the line takes its place. Otherwise
/// `next` names the first line after the check that `scenario` asks for, by a part of that marker. If no
/// marker has it, the scenario asks for a line that no boot says, which names what is missing.
pub(crate) fn has_to_fail(scenario: &mut Scenario, why: &str, next: &str) {
    scenario.failures.retain(|failure| *failure != FAILED);
    let ran = started_markers();
    let markers = &mut scenario.markers;
    let where_it_ran = markers.iter().position(|marker| ran.contains(marker));
    markers.retain(|marker| !ran.contains(marker));
    let place = where_it_ran.or_else(|| markers.iter().position(|marker| marker.contains(next)));
    match place {
        Some(at) => markers.insert(at, line(why) + FAILED),
        None => markers.push(format!(
            "xtask: no marker has {next:?}, which was to come after the check \"{NAME}\""
        )),
    }
}

/// The program as it was packed, and signed as a program is.
struct Images {
    packed: Vec<u8>,
    signed: Vec<u8>,
}

/// What is made once in a run for each medium, each apart from the other.
struct ForEach<T> {
    ours: OnceLock<T>,
    package: OnceLock<T>,
    twin: OnceLock<T>,
}

impl<T> ForEach<T> {
    const fn new() -> Self {
        Self {
            ours: OnceLock::new(),
            package: OnceLock::new(),
            twin: OnceLock::new(),
        }
    }

    /// The one of `medium`, which `make` makes if this is the first time that anybody asks for it.
    fn get(&self, medium: Medium, make: impl FnOnce(Medium) -> T) -> &T {
        let kept = match medium {
            Medium::Ours => &self.ours,
            Medium::Package => &self.package,
            Medium::Twin => &self.twin,
        };
        kept.get_or_init(|| make(medium))
    }
}

/// The images of `medium`'s program, made once in a run. A second call would give the same bytes.
fn images(medium: Medium) -> Result<&'static Images> {
    static IMAGES: ForEach<Result<Images>> = ForEach::new();
    IMAGES.get(medium, make).as_ref().map_err(String::clone)
}

/// The test key, if the loader's copy of its public half is this one. It signs with fixed bytes, for the test
/// keys only.
fn test_key() -> Result<HostKey> {
    let key = HostKey::from_test_seed_with_fixed_bytes(TEST_KEY);
    let committed = repo_root().join("boot").join("uefi").join("trust");
    let public = key.public_keys();
    for (name, derived) in [
        ("TEST-ONLY-system-boot-program.ed25519", &public.ed25519[..]),
        ("TEST-ONLY-system-boot-program.mldsa87", &public.mldsa87[..]),
    ] {
        if read_file(&committed.join(name))? != derived {
            return Err(format!(
                "boot/uefi/trust/{name} is not the public half of the test key derived from \
                 {TEST_KEY:?}; regenerate it as boot/uefi/trust/README.md describes"
            ));
        }
    }
    Ok(key)
}

fn sign_options() -> Result<SignOptions> {
    Ok(SignOptions {
        claimed_signing_time: TEST_SIGNING_TIME
            .parse()
            .map_err(|e| format!("the test signing time: {e}"))?,
    })
}

fn make(medium: Medium) -> Result<Images> {
    let packed = ring3::file_image(medium)?;
    let signed = sign(&packed)?;
    Ok(Images { packed, signed })
}

/// `packed`, a program's image, signed as the medium's program is.
pub(crate) fn sign(packed: &[u8]) -> Result<Vec<u8>> {
    sign_program(packed, &test_key()?, ID, &sign_options()?)
        .map_err(|e| format!("vnbf-pack sign-program: {e}"))
}

/// Writes the signed image into `directory`, the `\EFI\INTUENCE` of `medium`.
///
/// It has to be what the program's ELF gives at this moment. The checks of a program's code read that ELF, and a kernel
/// is held to it as well ([`check_known`]). So the file that a person gets is the program that was looked at (TASKS item
/// 444).
pub(crate) fn put(medium: Medium, directory: &Path) -> Result {
    let file = &images(medium)?.signed;
    check_same(file, &sign(&ring3::file_image_again(medium)?)?)?;
    replace(directory, file)
}

/// Fails unless `file`, a medium's program, is `again`, which its ELF gives now.
fn check_same(file: &[u8], again: &[u8]) -> Result {
    if file == again {
        return Ok(());
    }
    let same = file.iter().zip(again).take_while(|(a, b)| a == b).count();
    Err(format!(
        "the boot medium's program isn't what its ELF gives now: they are the same for {same} bytes, and have {} and {} (TASKS item 444)",
        file.len(),
        again.len()
    ))
}

/// The signed image of `medium`'s program, as this run built it.
pub(crate) fn signed_for(medium: Medium) -> Result<&'static [u8]> {
    Ok(&images(medium)?.signed)
}

/// The signed image of our own medium's program.
pub(crate) fn signed() -> Result<Vec<u8>> {
    Ok(signed_for(Medium::Ours)?.to_vec())
}

fn replace(directory: &Path, bytes: &[u8]) -> Result {
    let path = directory.join(FILE);
    fs::write(&path, bytes).map_err(|e| format!("write {}: {e}", path.display()))
}

/// Where a boot's medium keeps the file, from the directory [`crate::stage`] works in.
fn directory(work: &Path) -> std::path::PathBuf {
    work.join("esp").join("EFI").join("INTUENCE")
}

// What a scenario does to the medium after it is laid out (`Scenario::qemu_args`): each gives QEMU no
// argument of its own.

/// No file.
fn absent(work: &Path) -> Result<Vec<String>> {
    let path = directory(work).join(FILE);
    fs::remove_file(&path).map_err(|e| format!("remove {}: {e}", path.display()))?;
    Ok(Vec::new())
}

/// A file of one byte more than the loader reads.
fn too_large(work: &Path) -> Result<Vec<String>> {
    replace(&directory(work), &vec![0; MAX_FILE + 1])?;
    Ok(Vec::new())
}

/// The good image without its first byte's lowest bit: no VNBF image.
fn not_an_image(work: &Path) -> Result<Vec<String>> {
    let mut bytes = signed()?;
    bytes[0] ^= 1;
    replace(&directory(work), &bytes)?;
    Ok(Vec::new())
}

/// The medium's own kernel image, signed as a kernel is.
fn a_kernel(work: &Path) -> Result<Vec<String>> {
    let directory = directory(work);
    replace(&directory, &read_file(&directory.join("KERNEL.VNBF"))?)?;
    Ok(Vec::new())
}

/// The program, signed in the kernel's role by the key that the loader trusts for a kernel.
fn in_the_kernels_role(work: &Path) -> Result<Vec<String>> {
    let (kernel_key, _) = crate::test_keys()?;
    let image = sign_to_be_refused(
        &images(Medium::Ours)?.packed,
        &kernel_key,
        Role::Kernel,
        &sign_options()?,
    )
    .map_err(|e| format!("a program in the kernel's role: {e}"))?;
    replace(&directory(work), &image)?;
    Ok(Vec::new())
}

/// The good image with one bit of its code changed.
fn changed(work: &Path) -> Result<Vec<String>> {
    let mut bytes = signed()?;
    let (start, _) = executable(&bytes)?;
    let at = usize::try_from(start).map_err(|e| e.to_string())?;
    bytes[at] ^= 1;
    replace(&directory(work), &bytes)?;
    Ok(Vec::new())
}

/// `file` with the lowest bit of byte `at` of `part` changed, where `part` is a piece of it that it has once.
fn with_a_bit_changed(file: &[u8], part: &[u8], at: usize) -> Result<Vec<u8>> {
    let mut places = file
        .windows(part.len().max(1))
        .enumerate()
        .filter(|(_, there)| *there == part)
        .map(|(place, _)| place);
    let (Some(place), None) = (places.next(), places.next()) else {
        return Err("the first program's file doesn't have that part once".into());
    };
    if at >= part.len() {
        return Err(format!("the part has no byte {at}"));
    }
    let mut changed = file.to_vec();
    changed[place + at] ^= 1;
    Ok(changed)
}

/// The good file with one bit of its signature changed, at the byte that `which` gives of the entry's part.
/// Nothing else differs, so the other half of the signature is still the good file's.
fn with_a_wrong_half(
    which: impl for<'a> Fn(&vnbf_format::signature::Entry<'a>) -> (&'a [u8], usize),
) -> Result<Vec<u8>> {
    let signed = signed()?;
    let block = Image::parse(&signed, ParseOptions::default())
        .map_err(|e| format!("the first program's image: {e:?}"))?
        .signature_block()
        .ok_or("the first program's image has no signature")?;
    let parsed = SignatureBlock::parse(block)
        .map_err(|e| format!("the first program's signature: {e:?}"))?;
    let entry = parsed
        .entries()
        .next()
        .ok_or("the first program's signature has no entry")?;
    let (part, at) = which(entry);
    with_a_bit_changed(&signed, part, at)
}

/// Only the Ed25519 half of the signature is wrong. The bit is the lowest of S, the second half of those 64
/// bytes, so S stays in its range, and only the equation fails (RFC 8032 §5.1.7).
fn wrong_ed25519(work: &Path) -> Result<Vec<String>> {
    let file = with_a_wrong_half(|entry| (entry.sig_ed25519, 32))?;
    replace(&directory(work), &file)?;
    Ok(Vec::new())
}

/// Only the ML-DSA half is wrong. The bit is in c̃, which comes first, so every encoding stays valid, and
/// only the last comparison fails (FIPS 204 Algorithm 8). The loader checks this half after the other, so
/// its words say that the Ed25519 half was right.
fn wrong_mldsa87(work: &Path) -> Result<Vec<String>> {
    let file = with_a_wrong_half(|entry| (entry.sig_mldsa, 0))?;
    replace(&directory(work), &file)?;
    Ok(Vec::new())
}

/// The good program, with both halves right, by a key that the loader doesn't have. Whoever signs with it
/// checks the result with its own public half first, as for every signature.
///
/// This key needs the system's random numbers: the fixed bytes are for the two test keys of
/// `boot/uefi/trust`, and the signing step refuses them for any other (TASKS item 275).
fn by_an_unknown_key(work: &Path) -> Result<Vec<String>> {
    let key = HostKey::from_test_seed(UNKNOWN_KEY, Box::new(OsRandom));
    let packed = &images(Medium::Ours)?.packed;
    let file = sign_program(packed, &key, ID, &sign_options()?).map_err(|e| not_signed(&e))?;
    replace(&directory(work), &file)?;
    Ok(Vec::new())
}

/// Why that program wasn't signed. Where the system gave no random bytes, its own words name only a file that
/// isn't there, so this says what they were for.
fn not_signed(error: &SignError) -> String {
    let said = format!("vnbf-pack sign-program: {error}");
    match error {
        SignError::Random(_) => format!(
            "{said}: signing the program by an unknown key needs random numbers from /dev/urandom, and this computer gave none (Windows has no such file)"
        ),
        _ => said,
    }
}

/// The signed program that declares a processor feature, once [`with_a_feature`] has made it.
static NEEDS_A_FEATURE: OnceLock<Vec<u8>> = OnceLock::new();

/// That program.
fn needs_a_feature(work: &Path) -> Result<Vec<String>> {
    let file = NEEDS_A_FEATURE
        .get()
        .ok_or("the program with a processor feature wasn't made")?;
    replace(&directory(work), file)?;
    Ok(Vec::new())
}

/// Another good program, signed as the medium's is.
fn another(work: &Path) -> Result<Vec<String>> {
    replace(&directory(work), &sign(&ring3::another_image()?)?)?;
    Ok(Vec::new())
}

/// The kernel image `unsigned`, signed in the program's role by the key that the loader trusts for a
/// program.
fn kernel_in_the_programs_role(unsigned: &[u8]) -> Result<Vec<u8>> {
    sign_to_be_refused(unsigned, &test_key()?, Role::BootProgram, &sign_options()?)
        .map_err(|e| format!("a kernel in the program's role: {e}"))
}

/// The file's range that may be mapped executable, as an offset and a length.
fn executable(image: &[u8]) -> Result<(u64, u64)> {
    exe::verify(image)
        .map(|verified| verified.executable)
        .map_err(|e| format!("the first program's image: {e}"))
}

/// Which section of the file holds the range that may be mapped executable.
fn code_section(image: &[u8]) -> Result<u16> {
    let (start, _) = executable(image)?;
    Image::parse(image, ParseOptions::default())
        .map_err(|e| format!("the first program's image: {e:?}"))?
        .sections()
        .find(|s| s.entry.file_offset == start)
        .map(|s| s.index)
        .ok_or_else(|| "the first program's image has no code".to_string())
}

/// The loader's refusals of a program, each with the kernel the boot goes on to: the table is empty
/// and the boot steps behind it ran. Then the two of a kernel that is no kernel. `unsigned` is the
/// kernel image without a signature, and `signed` with a good one.
///
/// Two boots go on to the kernel's last line, and the check on the program's file has to fail in them: the
/// one without a file, and the one with another good program. The other eight end before that check. The
/// kernel can't tell them from the first, since the loader gives it nothing in all nine.
pub(crate) fn scenarios(unsigned: &[u8], signed: &[u8]) -> Result<Vec<(Scenario, Vec<u8>)>> {
    let damaged = format!(
        "section {} does not match its digest",
        code_section(&images(Medium::Ours)?.signed)?
    );
    let boots: [(&'static str, crate::QemuArgs, &str); 8] = [
        (
            "program file too large",
            too_large,
            "too large: 16777217 bytes, where 16777216 are the most; it was not read",
        ),
        (
            "program file that is no image",
            not_an_image,
            "not parsable: BadMagic",
        ),
        (
            "kernel in the program's place",
            a_kernel,
            "not a program's image (EXE)",
        ),
        (
            "program in the kernel's role",
            in_the_kernels_role,
            "wrong role: the signature's role (Kernel) is not system-boot-program",
        ),
        ("changed program", changed, &damaged),
        (
            "program with a wrong Ed25519 signature",
            wrong_ed25519,
            WRONG_ED25519,
        ),
        (
            "program with a wrong ML-DSA signature",
            wrong_mldsa87,
            WRONG_MLDSA87,
        ),
        (
            "program by an unknown key",
            by_an_unknown_key,
            "bad signature: signed by a key this loader does not trust",
        ),
    ];
    let refused = boots
        .into_iter()
        .map(|(label, file, why)| without_a_program(label, file, why));
    let mut all: Vec<_> = [without_a_file(), with_another_program()]
        .into_iter()
        .chain(refused)
        .map(|scenario| (scenario, signed.to_vec()))
        .collect();
    all.push((
        crate::refusal_scenario(
            "program in the kernel's place",
            crate::Loader::Verifying,
            "not a KRN (Framekernel) image",
            &[],
        ),
        self::signed()?,
    ));
    all.push((
        crate::refusal_scenario(
            "kernel in the program's role",
            crate::Loader::Verifying,
            "the signature's role (BootProgram) is not system-kernel",
            &[],
        ),
        kernel_in_the_programs_role(unsigned)?,
    ));
    Ok(all)
}

/// The boot whose program declares a processor feature, with a kernel whose Loader Service knows that very
/// program. The loader and the kernel's table take it, and the service has to refuse it for the feature
/// (TASKS item 248; `docs/spec/VNBF-manifest-keys.md`). `linked` is the ordinary kernel as the linker left
/// it. The scenario comes with the signed kernel that it starts.
pub(crate) fn with_a_feature(linked: &Path) -> Result<(Scenario, Vec<u8>)> {
    let (program, kernel) = ring3::with_a_feature(&read_file(linked)?)?;
    // A second call makes the same program.
    let _ = NEEDS_A_FEATURE.set(sign(&program)?);
    let folder = crate::target_dir().join("xtask");
    let told = folder.join("kernel-for-a-feature");
    fs::write(&told, kernel).map_err(|e| format!("write {}: {e}", told.display()))?;
    let unsigned = crate::pack_kernel_to(&told, &folder.join("KERNEL.feature.unsigned"))?;
    let (trusted, _) = crate::test_keys()?;
    let signed = crate::sign_kernel(&unsigned, &trusted, "KERNEL.feature.VNBF")?;
    Ok((of_a_feature(), signed))
}

/// That boot's scenario.
fn of_a_feature() -> Scenario {
    let mut scenario = with_another_program();
    scenario.label = "program that needs a processor feature";
    scenario.qemu_args = Some(needs_a_feature);
    for marker in &mut scenario.markers {
        if marker.contains(ANOTHER) {
            *marker = marker.replace(ANOTHER, FEATURE);
        }
    }
    scenario
}

/// The boot whose program file is what `file` makes of it, and which the loader refuses, saying
/// `why`.
fn without_a_program(label: &'static str, file: crate::QemuArgs, why: &str) -> Scenario {
    Scenario {
        quiet: None,
        picture: None,
        built: None,
        label,
        loader: crate::Loader::Verifying,
        markers: vec![
            "intuence-boot: kernel verified: ".into(),
            format!("{NO_PROGRAM}{why}"),
            crate::HANDOVER_LINE.into(),
            NONE_LISTED.into(),
            crate::BOOT_STEPS_LINE.into(),
        ],
        failures: crate::boot_failures()
            .into_iter()
            .chain(WITH_A_PROGRAM)
            .collect(),
        check: None,
        stderr: vec![],
        capture: crate::Capture::Com1,
        qemu_args: Some(file),
    }
}

/// The boot whose medium has no program file. It goes on to the kernel's last line.
fn without_a_file() -> Scenario {
    let mut scenario = without_a_program("no program file", absent, "absent");
    scenario.markers.push(NO_IMAGE.into());
    to_the_end(&mut scenario, NOT_THERE);
    scenario
}

/// The boot whose medium has another good program. The loader and the kernel's table take it, and the Loader
/// Service has to refuse it.
fn with_another_program() -> Scenario {
    let mut scenario = without_a_program("another good program", another, "");
    scenario.markers = vec![
        "intuence-boot: kernel verified: ".into(),
        VERIFIED.into(),
        crate::HANDOVER_LINE.into(),
        LISTED.into(),
        ONE_LISTED.into(),
        crate::BOOT_STEPS_LINE.into(),
    ];
    scenario.failures = crate::boot_failures();
    to_the_end(&mut scenario, ANOTHER);
    scenario
}

/// Lets `scenario` go on to the kernel's last line. The check on the program's file has to fail there with
/// `why`, and the verdict has to name it.
fn to_the_end(scenario: &mut Scenario, why: &str) {
    scenario.markers.extend([
        crate::BOOT_VERDICT.to_string(),
        "; failed: ".to_string(),
        NAME.to_string(),
        crate::HALT_LINE.to_string(),
    ]);
    has_to_fail(scenario, why, crate::BOOT_VERDICT);
}

/// What the loader and the kernel must have said of the image this run put on `medium`: the
/// loader's line is in `loader`, the kernel's in `kernel`. And what the kernel says that the program has
/// mapped must be what the build's plan has for the same file.
pub(crate) fn check_listed(medium: Medium, loader: &str, kernel: &str) -> Result {
    check_mapped(kernel, planned(medium)?)?;
    let image = &images(medium)?.signed;
    for (what, text, line) in expected(image, &test_key()?.public_keys().key_id())?
        .iter()
        .zip([loader, kernel])
        .map(|((what, line), text)| (what, text, line))
    {
        let found = text.lines().filter(|l| l.trim_end() == line).count();
        if found != 1 {
            return Err(format!(
                "{what} said {found} times, where it must once: {line:?}"
            ));
        }
    }
    Ok(())
}

/// What `medium`'s program has mapped by the build's plan, in the words of the kernel's check. Worked out once in a
/// run.
fn planned(medium: Medium) -> Result<&'static str> {
    static PLANNED: ForEach<Result<String>> = ForEach::new();
    // The images first: they are made with what the plan is made from.
    images(medium)?;
    PLANNED
        .get(medium, ring3::file_mapped)
        .as_deref()
        .map_err(String::clone)
}

/// The kernel's line on what the program has mapped is `planned`, whole and once. No kernel passes without it: each
/// carries the Loader Service since TASKS item 275.
fn check_mapped(kernel: &str, planned: &str) -> Result {
    let begins = line(MAPPED);
    let all: Vec<&str> = kernel.lines().filter(|l| l.starts_with(&begins)).collect();
    match all.as_slice() {
        [said] if said.trim_end() == line(planned) => Ok(()),
        _ => Err(format!(
            "by the build's plan the program has these {planned}; the kernel said {all:?} (TASKS item 247)"
        )),
    }
}

/// The loader's line and the kernel's on `image`, signed by the test key `signer`, worked out from
/// the image.
fn expected(image: &[u8], signer: &[u8; 32]) -> Result<[(&'static str, String); 2]> {
    let short =
        |bytes: &[u8]| -> String { bytes[..8].iter().map(|b| format!("{b:02x}")).collect() };
    let root = vnbf_merkle::root(image).map_err(|e| format!("the program's root: {e:?}"))?;
    let (start, length) = executable(image)?;
    Ok([
        (
            "the loader",
            format!(
                "{VERIFIED}{} bytes, signed by the system-boot-program key {}... (a development key), root {}...",
                image.len(),
                short(signer),
                short(&root)
            ),
        ),
        (
            "the kernel",
            format!(
                "{LISTED}{}: a program of {} bytes, {} pages, {} of them executable from page {}",
                short(&root),
                image.len(),
                image.len().div_ceil(4096),
                length / 4096,
                start / 4096
            ),
        ),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The test key is the one the loader holds, and no other text makes it.
    #[test]
    fn the_key_is_the_loaders() {
        assert!(test_key().unwrap().is_test_key());
    }

    /// The package's medium is the one of two folders: that of the package's kernel, and that of the same kernel whose
    /// record stays open. It is no other folder's: not Cargo's own, nor the one of the package's kernel in the panic boot,
    /// nor one below or beside the right ones. The twin's is that of one folder. And each medium takes its program from a
    /// folder that gives that same medium.
    #[test]
    fn a_medium_goes_by_the_folder_of_its_kernel() {
        let package = crate::alpha::target();
        for folder in [&package, &crate::target_dir().join("open-record")] {
            assert_eq!(Medium::of(Some(folder)), Medium::Package, "{folder:?}");
        }
        let twin = crate::target_dir().join("alpha-twin");
        assert_eq!(Medium::of(Some(&twin)), Medium::Twin);
        for other in [
            crate::target_dir(),
            crate::target_dir().join("alpha-panic"),
            package.join("alpha"),
            package.join("open-record"),
            package.join("alpha-twin"),
            twin.join("alpha"),
            "alpha".into(),
            "open-record".into(),
            "alpha-twin".into(),
        ] {
            assert_eq!(Medium::of(Some(&other)), Medium::Ours, "{other:?}");
        }
        assert_eq!(Medium::of(None), Medium::Ours);
        for medium in [Medium::Ours, Medium::Package, Medium::Twin] {
            assert_eq!(Medium::of(medium.target().as_deref()), medium);
        }
    }

    /// What one medium has is never handed out for another, whichever was asked for first, and each is made once.
    #[test]
    fn each_medium_has_what_was_made_for_it() {
        let (ours, package, twin) = (Medium::Ours, Medium::Package, Medium::Twin);
        for (first, second) in [
            (ours, package),
            (package, ours),
            (ours, twin),
            (twin, ours),
            (package, twin),
            (twin, package),
        ] {
            let kept = ForEach::new();
            assert_eq!(*kept.get(first, |medium| (medium, 1)), (first, 1));
            assert_eq!(*kept.get(second, |medium| (medium, 2)), (second, 2));
            for (medium, number) in [(first, 1), (second, 2)] {
                assert_eq!(*kept.get(medium, |medium| (medium, 3)), (medium, number));
            }
        }
    }

    /// A medium's file is the one that its ELF gives, whole: one bit, a byte less or a byte more is another one.
    #[test]
    fn a_file_that_its_elf_does_not_give_is_refused() {
        let again = b"the program's file";
        assert_eq!(check_same(again, again), Ok(()));
        let (mut first, mut last) = (again.to_vec(), again.to_vec());
        first[0] ^= 1;
        last[17] ^= 1;
        let longer = [&again[..], b"\0"].concat();
        for (file, same) in [
            (&first[..], 0),
            (&last[..], 17),
            (&again[..17], 17),
            (&longer[..], 18),
        ] {
            let said = check_same(file, again).unwrap_err();
            let words = format!(
                "they are the same for {same} bytes, and have {} and 18 ",
                file.len()
            );
            assert!(said.contains(&words), "{said}");
        }
    }

    /// The key signs the same statement twice with the same bytes, so no build of the program needs random
    /// numbers, and each gets the same file.
    #[test]
    fn the_key_signs_with_the_same_bytes_each_time() {
        let sign = || test_key().unwrap().sign(b"a statement", b"a context");
        assert!(sign().is_ok());
        assert_eq!(sign(), sign());
    }

    /// Without random bytes the build says what it needed them for, and not only that a file isn't there. Since the
    /// medium's program is signed with fixed bytes, that is the program by an unknown key. Any other refusal has its
    /// own words alone.
    #[test]
    fn a_build_without_random_numbers_says_what_they_were_for() {
        let system = "The system cannot find the path specified. (os error 3)";
        let said = not_signed(&SignError::Random(system.into()));
        for words in [
            system,
            "the program by an unknown key",
            "random numbers from /dev/urandom",
            "Windows",
        ] {
            assert!(said.contains(words), "{said}");
        }
        let another = not_signed(&SignError::Id);
        assert_eq!(
            another,
            format!("vnbf-pack sign-program: {}", SignError::Id)
        );
    }

    /// Where the first marker of `scenario` that begins with `text` stands.
    fn at(scenario: &Scenario, text: &str) -> usize {
        let markers = &scenario.markers;
        let found = markers.iter().position(|m| m.starts_with(text));
        found.unwrap_or_else(|| panic!("no marker begins with {text:?}: {markers:#?}"))
    }

    /// Each refused boot goes on to the kernel and its empty table, and a boot that listed a program
    /// fails each of them.
    #[test]
    fn a_refused_program_is_judged_by_both_sides() {
        for scenario in [
            without_a_program("a label", absent, "absent"),
            without_a_file(),
        ] {
            let at = |text| at(&scenario, text);
            let handover = at(crate::HANDOVER_LINE);
            assert!(at(NO_PROGRAM) < handover && handover < at(NONE_LISTED));
            assert!(at(NONE_LISTED) < at(crate::BOOT_STEPS_LINE));
            for line in [VERIFIED, LISTED] {
                assert!(
                    scenario.failures.iter().any(|f| line.starts_with(f)),
                    "{line:?}"
                );
            }
        }
    }

    /// The check's name, its failing words and its reasons are the kernel's own.
    #[test]
    fn the_checks_words_are_the_kernels() {
        use framekernel::cit::{NoImage, Refusal};
        use framekernel::first_file::{Service, judge};

        assert_eq!(FAILED, format!(": {NAME} failed"));
        assert_eq!(NOT_THERE, NoImage::NotThere.to_string());
        assert_eq!(NOT_KEPT, NoImage::Refused(Refusal::NotKept).to_string());
        // The service ends with this number if its file is another program (`intuence_loader_outcome`).
        let why = judge(Service::Ended(0x0300_0000), false).unwrap_err();
        assert_eq!(ANOTHER, format!("the Loader Service: {why}"));
        // And with this one if the program declares a processor feature: refusal 4.
        let why = judge(Service::Ended(0x0604_0000), false).unwrap_err();
        assert_eq!(FEATURE, format!("the Loader Service: {why}"));
    }

    /// The lines on the three files with something wrong are the kernel's own words for the one right end of
    /// each, in the kernel's order.
    #[test]
    fn the_wrong_files_lines_are_the_kernels() {
        use framekernel::first_file::Wrong;

        let markers = started_markers();
        let ran = markers
            .iter()
            .position(|m| m.contains("both runs made is gone"));
        let asked = markers[ran.unwrap() + 1..].concat();
        let said = |wrong: Wrong| {
            line(&format!(
                "{wrong}: {}; pages found right ",
                wrong.has_to_come_to()
            ))
        };
        // A marker ends where a figure stands that the build doesn't know.
        let meant = [
            said(Wrong::Hashes) + "0, ",
            said(Wrong::EntryHash(5)).replace("page 5", "page ") + ", found wrong 1",
            said(Wrong::Root) + ", found wrong 0",
            line("all that the three runs made is gone: "),
        ];
        assert_eq!(asked, meant.concat());
    }

    /// One bit of the file changes, in the part that was asked for. A part that the file has twice, one that
    /// it doesn't have, and a byte behind the part's end are refused.
    #[test]
    fn one_bit_of_one_part_is_changed() {
        let file = b"head-ABCD-tail";
        assert_eq!(
            with_a_bit_changed(file, b"ABCD", 2),
            Ok(b"head-ABBD-tail".to_vec())
        );
        for (part, at) in [(&b"-"[..], 0), (b"EFGH", 0), (b"ABCD", 4), (b"", 0)] {
            assert!(with_a_bit_changed(file, part, at).is_err(), "{part:?}");
        }
    }

    /// The words that the boots ask for name the error that a changed bit gives, each half its own. The other
    /// key is a test key too, and not the loader's.
    #[test]
    fn a_wrong_half_and_an_unknown_key_are_told_apart() {
        assert!(WRONG_ED25519.contains("Ed25519") && !WRONG_ED25519.contains("ML-DSA"));
        assert!(WRONG_MLDSA87.contains("ML-DSA") && !WRONG_MLDSA87.contains("Ed25519"));
        let unknown = HostKey::from_test_seed(UNKNOWN_KEY, Box::new(OsRandom));
        assert!(unknown.is_test_key());
        let (theirs, ours) = (unknown.public_keys(), test_key().unwrap());
        assert_ne!(theirs.key_id(), ours.public_keys().key_id());
    }

    /// The two boots that go on past the check ask for its own line with its reason, then for a verdict that
    /// names it. Its failing words are no failure there. Those of every other check still are, and in a boot
    /// that ends before the check its own are too.
    #[test]
    fn the_check_has_to_fail_where_the_medium_has_not_its_program() {
        let all = crate::boot_failures();
        assert!(all.contains(&FAILED));
        for (scenario, why) in [
            (without_a_file(), NOT_THERE),
            (with_another_program(), ANOTHER),
            (of_a_feature(), FEATURE),
        ] {
            let failed = format!("intuence-kernel: program from its file: {why}{FAILED}");
            let n = scenario.markers.len();
            assert_eq!(
                scenario.markers[n - 5..],
                [
                    failed.as_str(),
                    crate::BOOT_VERDICT,
                    "; failed: ",
                    "program from its file",
                    crate::HALT_LINE
                ]
            );
            assert!(at(&scenario, crate::BOOT_STEPS_LINE) < n - 5);
            for failure in &all {
                assert_eq!(
                    scenario.failures.contains(failure),
                    *failure != FAILED,
                    "{failure:?}"
                );
            }
        }
        let another = with_another_program();
        assert!(at(&another, VERIFIED) < at(&another, crate::HANDOVER_LINE));
        assert!(at(&another, crate::HANDOVER_LINE) < at(&another, LISTED));
        assert!(at(&another, LISTED) < at(&another, ONE_LISTED));
        let ends_before = without_a_program("a label", absent, "absent");
        assert!(ends_before.failures.contains(&FAILED));
    }

    /// The failing line stands where the kernel prints it: in the place of what a check that ran says, or in
    /// front of the marker that its caller names. The rest stays in its order.
    #[test]
    fn the_failing_line_stands_where_the_kernel_prints_it() {
        const FAILING: &str =
            "intuence-kernel: program from its file: why: program from its file failed";
        let changed = |markers: Vec<String>, next: &str| {
            let mut scenario = without_a_program("a label", absent, "absent");
            scenario.markers = markers;
            has_to_fail(&mut scenario, "why", next);
            scenario.markers
        };
        let list = |markers: &[&str]| markers.iter().map(ToString::to_string).collect::<Vec<_>>();
        let (verdict, halt) = (crate::BOOT_VERDICT, crate::HALT_LINE);

        let boot = ["before", "a line after it", "another", verdict, halt];
        for (next, place) in [("line after", 1), (verdict, 3), (halt, 4)] {
            let mut meant = list(&boot);
            meant.insert(place, FAILING.into());
            assert_eq!(changed(list(&boot), next), meant, "{next:?}");
        }

        // A boot that asks for all that a good one says.
        let mut good = list(&["before"]);
        good.extend(started_markers());
        good.extend(list(&["after", verdict, halt]));
        assert_eq!(
            changed(good, verdict),
            ["before", FAILING, "after", verdict, halt]
        );

        // The control: a line that the list doesn't have is no place, and no boot passes with that.
        assert_eq!(
            changed(list(&["before", halt]), "after"),
            [
                "before",
                halt,
                "xtask: no marker has \"after\", which was to come after the check \"program from its file\""
            ]
        );
    }

    /// The kernel's line on the mappings is held to the plan as a whole line, last figure and all. No kernel may
    /// have none, one that says that it carries no service least of all.
    #[test]
    fn the_programs_mappings_are_held_to_the_plan() {
        let planned = "mappings and pages: read 3 and 10, read and write 2 and 34, read and execute 1 and 3; none to write and to execute";
        let line = |words: &str| format!("{}\r\n", line(words));
        let good = line(planned);
        assert_eq!(check_mapped(&format!("a\n{good}b\n"), planned), Ok(()));
        let without = line(
            "this kernel carries no Loader Service yet, so nothing was started, and there is nothing to prove",
        );
        for wrong in [
            String::new(),
            good.repeat(2),
            without.clone(),
            // One mapping more, and one page more.
            line(&planned.replace("read 3 and 10", "read 4 and 11")),
            line(&planned.replace("1 and 3;", "1 and 4;")),
            line(&planned.replace("; none", ", and more; none")),
            line(&format!("{planned} but one")),
            format!(
                "{without}{}",
                line(&planned.replace("2 and 34", "2 and 35"))
            ),
            // The right line, and another one beside it.
            format!("{good}{}", line(&planned.replace("2 and 34", "2 and 35"))),
            // The right words, without the check's name in front.
            format!("{planned}\n"),
        ] {
            assert!(check_mapped(&wrong, planned).is_err(), "{wrong:?}");
        }
    }

    /// The package's kernel makes the first of our runs ready and no other (TASKS item 275), and starts it once the checks
    /// have ended (TASKS item 444). Its boot asks for the lines of that run until the program lies ready, in the place where
    /// another kernel has them all, and for one that says that it waits. It fails at a word of each run that it has not,
    /// and no line that it has to say has one.
    #[test]
    fn the_packages_kernel_says_one_run_in_the_same_place() {
        let started = started_markers();
        let mut scenario = without_a_program("a label", absent, "absent");
        let before = scenario.failures.clone();
        scenario.markers = [
            &["before".to_string()][..],
            &started,
            &["after".to_string()],
        ]
        .concat();
        of_one_run(&mut scenario);
        // The fifth line of ours says that the program ran and ended, which here is said behind the checks' last line.
        let first = &started[..4];
        assert!(started[4].contains("the program ran from its file"));
        let waits = "intuence-kernel: program from its file: the program waits until the checks have ended, and holds ";
        let meant = [
            &["before".to_string()][..],
            first,
            &[waits.to_string(), "after".to_string()],
        ];
        assert_eq!(scenario.markers, meant.concat());
        assert_eq!(scenario.failures[..before.len()], before);
        assert_eq!(scenario.failures[before.len()..], OF_OUR_OWN_RUNS);
        for words in OF_OUR_OWN_RUNS {
            let having = |markers: &[String]| markers.iter().filter(|m| m.contains(words)).count();
            assert_eq!(having(&scenario.markers), 0, "{words:?}");
            // The control: each run of our own boots has to say its words, once.
            assert_eq!(having(&started), 1, "{words:?}");
        }
    }

    /// The package's kernel may have the words of none of our own runs, and our kernel has to have those of each. So
    /// one run built into the package's kernel is refused by name, and so is a search that could not find one.
    #[test]
    fn a_run_of_ours_in_the_packages_kernel_is_found_by_its_words() {
        let image = |words: &[&str]| format!("code {} more", words.concat()).into_bytes();
        assert_eq!(check_runs("a kernel", &image(&[]), false), Ok(()));
        assert_eq!(
            check_runs("a kernel", &image(&OF_OUR_OWN_RUNS), true),
            Ok(())
        );
        for (at, words) in OF_OUR_OWN_RUNS.iter().enumerate() {
            let built_in = check_runs("a kernel", &image(&[*words]), false).unwrap_err();
            assert!(
                built_in.contains(&format!("a kernel has [{words:?}]")),
                "{built_in}"
            );
            let mut others = OF_OUR_OWN_RUNS.to_vec();
            others.remove(at);
            let unseen = check_runs("a kernel", &image(&others), true).unwrap_err();
            assert!(
                unseen.contains(&format!("a kernel lacks [{words:?}]")),
                "{unseen}"
            );
        }
    }
}
