//! The first program's image on the boot medium, `\EFI\INTUENCE\FIRST.PROGRAM`, and the boots of one that
//! the loader must not take (ADR-0002 Amendment 8, F1 to F4; TASKS item 245).
//!
//! The kernel's Loader Service starts the program, and the check "program from its file" looks at what it
//! did ([`started_markers`]; TASKS item 247). Until the first program exists (TASKS item 248), the image is
//! that of `tests/kernel/file-program`, the one that the build's Loader Service knows
//! ([`ring3::file_image`]). It is signed in memory with the test key
//! `boot/uefi/trust` holds the public half of, as the kernel is. Every
//! boot medium a boot test starts from has it ([`crate::stage`]). A boot that needs another file,
//! or none, puts it there after the medium is laid out ([`absent`] and the functions beside it).
//! The package a tester downloads (`package`) has none: it must be the same bytes from every host,
//! this signature is made with random ones, and its kernel carries no Loader Service yet, so nothing would
//! start the program (TASKS item 275).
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
use vnbf_format::signature::Role;
use vnbf_format::{Image, ParseOptions};
use vnbf_pack::exe;
use vnbf_pack::sign::{sign_program, sign_to_be_refused};
use vnbf_pack::{HostKey, SignError, SignOptions, Signer as _};

use crate::settings::Settings;
use crate::{OsRandom, Result, Scenario, TEST_SIGNING_TIME, read_file, repo_root, ring3};

/// The file's name in `\EFI\INTUENCE`.
pub(crate) const FILE: &str = "FIRST.PROGRAM";
/// The text the test key is derived from (`boot/uefi/trust/README.md`): public, so it must never
/// sign anything real (CLAUDE.md §59).
const TEST_KEY: &str = "TEST-ONLY system-boot-program key 1: the test trust store holds it";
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
/// What the check says in a kernel that carries no Loader Service, the alpha's (TASKS item 275).
const NO_SERVICE: &str = "this kernel carries no Loader Service yet, so nothing was started, and there is nothing to prove";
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

/// The check's line with `words`.
fn line(words: &str) -> String {
    format!("intuence-kernel: {NAME}: {words}")
}

/// What the check says in a boot from a medium that has the program, in this order. The figures are left out:
/// [`check_listed`] looks at those that the build knows.
pub(crate) fn started_markers() -> Vec<String> {
    vec![
        line("the Loader Service ended after "),
        " us and left a program ready; each of the two had its limits and its handles and no others before anything ran in it".into(),
        line(MAPPED),
        line("beside them the program has the pages of system.core and of its start record alone; page tables: "),
        line("the program ran from its file and ended with 0x46494c45, and is to end with 0x46494c45"),
        line("a second run took "),
        " us: the program has the same mappings true, its entry, its stack and its start record are at other places true, and it was given up before anything ran in it true".into(),
        line("all that both runs made is gone: "),
    ]
}

/// How the check's line on the program's mappings begins.
const MAPPED: &str = "mappings and pages: read ";

/// `scenario`, a boot test's, for a kernel that carries no Loader Service: the check says that, and that it
/// had nothing to prove, in the place where another kernel's has its lines.
pub(crate) fn without_a_service(scenario: &mut Scenario) {
    crate::swap_markers(scenario, &started_markers(), vec![line(NO_SERVICE)]);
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

/// The images, made once in a run: the packing is deterministic, and a signature is not.
fn images() -> Result<&'static Images> {
    static IMAGES: OnceLock<Result<Images>> = OnceLock::new();
    IMAGES.get_or_init(make).as_ref().map_err(String::clone)
}

/// The test key, if the loader's copy of its public half is this one.
fn test_key() -> Result<HostKey> {
    let key = HostKey::from_test_seed(TEST_KEY, Box::new(OsRandom));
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

fn make() -> Result<Images> {
    let packed = ring3::file_image()?;
    let signed = sign(&packed)?;
    Ok(Images { packed, signed })
}

/// `packed`, a program's image, signed as the medium's program is.
pub(crate) fn sign(packed: &[u8]) -> Result<Vec<u8>> {
    sign_program(packed, &test_key()?, ID, &sign_options()?).map_err(|e| not_signed(&e))
}

/// Why the program wasn't signed. Where the system gave no random bytes, its own words name only a file that
/// isn't there, so this says what they were for.
fn not_signed(error: &SignError) -> String {
    let said = format!("vnbf-pack sign-program: {error}");
    match error {
        SignError::Random(_) => format!(
            "{said}: signing the program needs random numbers from /dev/urandom, and this computer gave none (Windows has no such file)"
        ),
        _ => said,
    }
}

/// Writes the signed image into `directory`, the medium's `\EFI\INTUENCE`.
pub(crate) fn put(directory: &Path) -> Result {
    replace(directory, &images()?.signed)
}

/// The signed image.
pub(crate) fn signed() -> Result<Vec<u8>> {
    Ok(images()?.signed.clone())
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
        &images()?.packed,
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
/// one without a file, and the one with another good program. The other five end before that check. The
/// kernel can't tell them from the first, since the loader gives it nothing in all six.
pub(crate) fn scenarios(unsigned: &[u8], signed: &[u8]) -> Result<Vec<(Scenario, Vec<u8>)>> {
    let damaged = format!(
        "section {} does not match its digest",
        code_section(&images()?.signed)?
    );
    let boots: [(&'static str, crate::QemuArgs, &str); 5] = [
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

/// What the loader and the kernel must have said of the image this run put on the medium: the
/// loader's line is in `loader`, the kernel's in `kernel`. And what the kernel says that the program has
/// mapped must be what the build's plan has for the same file.
pub(crate) fn check_listed(loader: &str, kernel: &str) -> Result {
    check_mapped(kernel, planned()?)?;
    let image = &images()?.signed;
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

/// What the program has mapped by the build's plan, in the words of the kernel's check. Worked out once in a
/// run.
fn planned() -> Result<&'static str> {
    static PLANNED: OnceLock<Result<String>> = OnceLock::new();
    // The images first: they are made with what the plan is made from.
    images()?;
    PLANNED
        .get_or_init(ring3::file_mapped)
        .as_deref()
        .map_err(String::clone)
}

/// The kernel's line on what the program has mapped is `planned`, whole and once. A kernel without a Loader
/// Service has no such line and says why, once.
fn check_mapped(kernel: &str, planned: &str) -> Result {
    let said = |words: &str| {
        let line = line(words);
        kernel.lines().filter(|l| l.trim_end() == line).count()
    };
    let begins = line(MAPPED);
    let all: Vec<&str> = kernel.lines().filter(|l| l.starts_with(&begins)).collect();
    match (said(NO_SERVICE), said(planned), all.len()) {
        (0, 1, 1) | (1, 0, 0) => Ok(()),
        (without, ..) => Err(format!(
            "by the build's plan the program has these {planned}; the kernel said {all:?}, and {without} times that it carries no Loader Service (TASKS item 247)"
        )),
    }
}

/// `scenario`, a boot test's on the machine `settings` describe, for a medium that holds no program
/// file: the package's, which leaves it out (this module's head says why). The loader must say that
/// the file is absent and the kernel that its table is empty, in the places where a boot test's
/// medium has them say what they listed, and the sealed images' proof that it has nothing to prove,
/// where it proves its facts of the program's image; and the boot fails where the loader or the
/// kernel says it listed one.
pub(crate) fn left_out(scenario: &mut Scenario, settings: &Settings) {
    crate::swap_markers(
        scenario,
        &[VERIFIED.into(), COST.into()],
        vec![format!("{NO_PROGRAM}absent")],
    );
    crate::swap_markers(
        scenario,
        &[LISTED.into(), ONE_LISTED.into()],
        vec![NONE_LISTED.into()],
    );
    crate::swap_markers(
        scenario,
        &crate::sealed_image_markers(crate::machine(settings).cpus(), settings.accel),
        vec![NO_IMAGE.into()],
    );
    scenario.failures.extend(WITH_A_PROGRAM);
}

/// What the loader and the kernel must have said of a medium that holds no program file, each once:
/// the loader's line is in `loader`, the kernel's in `kernel` ([`left_out`]).
pub(crate) fn check_none_listed(loader: &str, kernel: &str) -> Result {
    let absent = format!("{NO_PROGRAM}absent");
    for (what, text, line) in [
        ("the loader's line", loader, absent.as_str()),
        ("the kernel's line", kernel, NONE_LISTED),
    ] {
        let found = text.lines().filter(|l| l.starts_with(line)).count();
        if found != 1 {
            return Err(format!(
                "{what} said {found} times, where it must once: {line:?}"
            ));
        }
    }
    Ok(())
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

    /// Without random bytes the build says what it needed them for, and not only that a file isn't there. Any other
    /// refusal has its own words alone.
    #[test]
    fn a_build_without_random_numbers_says_what_they_were_for() {
        let system = "The system cannot find the path specified. (os error 3)";
        let said = not_signed(&SignError::Random(system.into()));
        for words in [system, "random numbers from /dev/urandom", "Windows"] {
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

    /// The kernel's line on the mappings is held to the plan as a whole line, last figure and all. Only a
    /// kernel that says that it carries no service may have none.
    #[test]
    fn the_programs_mappings_are_held_to_the_plan() {
        let planned = "mappings and pages: read 3 and 10, read and write 2 and 34, read and execute 1 and 3; none to write and to execute";
        let line = |words: &str| format!("{}\r\n", line(words));
        let good = line(planned);
        assert_eq!(check_mapped(&format!("a\n{good}b\n"), planned), Ok(()));
        let without = line(NO_SERVICE);
        assert_eq!(check_mapped(&without, planned), Ok(()));
        for wrong in [
            String::new(),
            good.repeat(2),
            without.repeat(2),
            format!("{good}{without}"),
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

    /// A kernel without a service says one line in place of the check's others, and its boot asks for it.
    #[test]
    fn a_kernel_without_a_service_says_so_in_the_same_place() {
        let started = started_markers();
        let mut scenario = without_a_program("a label", absent, "absent");
        scenario.markers = [
            &["before".to_string()][..],
            &started,
            &["after".to_string()],
        ]
        .concat();
        without_a_service(&mut scenario);
        assert_eq!(
            scenario.markers,
            ["before", &line(NO_SERVICE), "after"].map(String::from)
        );
        // It is no failing line, and none of those that a boot with a service has to say.
        assert!(!NO_SERVICE.contains("failed"));
        assert!(started.iter().all(|m| !line(NO_SERVICE).starts_with(m)));
    }

    /// A medium without a program: the loader's line that it is absent and the kernel's empty table
    /// must each be there once, and nothing else of the same start counts.
    #[test]
    fn a_medium_without_a_program_is_said_to_be_one_once() {
        let loader = format!("{NO_PROGRAM}absent\r\n");
        let kernel = format!("{NONE_LISTED}12 us\n");
        let log = format!("before\n{loader}between\n{kernel}after\n");
        assert_eq!(check_none_listed(&log, &log), Ok(()));
        assert!(check_none_listed("before\n", &log).is_err());
        assert!(check_none_listed(&log, "after\n").is_err());
        let twice = format!("{log}{kernel}");
        assert!(check_none_listed(&twice, &twice).is_err());
        let other = format!("{NO_PROGRAM}too large\n{kernel}");
        assert!(check_none_listed(&other, &other).is_err());
    }
}
