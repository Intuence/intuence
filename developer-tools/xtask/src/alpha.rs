//! TASKS items 240 and 255: `cargo xtask boot-alpha`, the developer alpha's kernel, in five boots.
//!
//! The build is the kernel with one more flag, `--cfg intuence_alpha` ([`CFG`]), given by
//! `toolchain::alpha_config` alone, into `target/alpha` ([`target`]). It does all that the normal one does,
//! up to the verdict. It then launches the program that draws the first frame once more, and its picture
//! stays for 8 seconds, for a person to see. Its screen shows two pages in plain words
//! (`docs/design/ALPHA_SCREENS.md`), and the log that every other build draws there is drawn into memory, until
//! something ends the boot before the last page. The build is held apart from the normal image as the
//! stack-overflow boot's is ([`crate::stack_overflow`], whose build and Clippy it shares): its text, "alpha: the
//! picture" ([`MARKER`]), by F2 (`reproducible::gate`), which [`build`] shows can see it, and its flag's name,
//! with the one function that gives it, by F1 (`bench::gate`).
//!
//! **The first boot** is on the machine that the package's start script makes (TASKS item 253), and not on the
//! boot tests' own. It must say all that the kernel's boot says, in its order, with the picture's lines between
//! the verdict and the last one. QEMU is asked for what is on the screen four times, and the letters are read
//! back from its pixels:
//! - early, and after the programs that were lent the display have ended, the first page must be there, whole,
//!   with a dot or an X for each check that had ended by then, as the boot's verdict says they ended
//!   ([`check_first`]). The line at which the screen is looked at says how many that is at least, since the
//!   checks end in the order of their table. Beside the rows in which a check fails on this machine without a
//!   fault, and beside no other, stands the note that says so ([`known`]);
//! - while the picture stays, every pixel is compared with the frame this command draws itself, with the same
//!   crate as the kernel and the program ([`check_picture`]). At the size the frame's CRC is published for,
//!   which is QEMU's own, the CRC is asked of QEMU's picture too: a frame that had changed in that crate would
//!   be the same on both sides, and is not the same there;
//! - once the boot is over, the last page must be there, with what the verdict says ([`shows_last`]).
//!
//! The pages' text is `framekernel::alpha_page`'s on both sides, and its own tests hold it to the document.
//!
//! **The second boot** is the same on a machine whose hypervisor does not say who it is ([`unnamed`]). Its check of
//! the speculation controls fails as before, and no failure may be called expected: the last page must ask for a
//! report.
//!
//! **The third boot** is the same kernel on a processor without AVX2, which it must refuse: the screen must
//! then show the log, as any other build's does.
//!
//! **Two more boots** are of a kernel with the panic boot's flag too ([`crate::panic_boot::boot_alpha`]): the first
//! page is there, the kernel panics, and the report must be on the screen and not the page.
//!
//! **Two boots on processors below the baseline** ([`refused`]): the loader refuses each before it reads the kernel,
//! and stays (ADR-0002 Amendment 9; TASKS item 373): its two closing lines come right under its reason, and for 15 s
//! nothing comes after them, the firmware's shell least of all.
//!
//! `boot-matrix` runs it. `cargo xtask boot-loader-hold` ([`hold`]) reads such a refusal on past the firmware's
//! 5-minute watchdog, in one job of `package.yml`.

use alpha_package::emulator::Argument;
use alpha_package::machine::{Processor, arguments};
use framekernel::alpha_page::{
    self, Became, Controls, Disk, Filter, Found, Host, Known, Others, Page, Picture,
};
use framekernel::bootproof::{
    Answer, EXPECTED_EMPTY_IN_THE_ALPHA, NOTHING_TO_TEST, Proof, Tally, Why,
};
use framekernel::raster::{
    FIRST_FRAME_CRC, FIRST_FRAME_HEIGHT, FIRST_FRAME_WIDTH, Surface, first_frame,
};
use framekernel::report::CHECKS_ENDED_LINE;

use crate::empty_checks::{self, Accepted, Machine};
use crate::ring3::Medium;
use crate::settings::Settings;
use crate::{
    Accel, BOOT_VERDICT, Completed, HALT_LINE, Look, Looks, NOT_CHECKED, NOT_MEASURED, Result,
    STOP_LOADER_BASELINE, Scenario, boot_scenario, check_kernel_log, disk, first_program,
    read_file, run_scenario, screen, stack_overflow, toolchain, typed_start, verdict_failed_beyond,
};

/// The text of every line about the picture, which this build alone has: no other image may hold it (F2).
pub(crate) const MARKER: &[u8] = b"alpha: the picture";

/// The flag's name, which only [`FILES`] may hold (F1).
pub(crate) const CFG: &str = "intuence_alpha";

/// The files that may name the flag, each for a reason (F1, as for the bench flag).
pub(crate) const FILES: &[(&str, &str)] = &[
    ("Cargo.toml", "the flag's check-cfg declaration"),
    (
        "framekernel/src/lib.rs",
        "the module with the alpha's screen",
    ),
    ("framekernel/src/alpha.rs", "the alpha's screen"),
    (
        "framekernel/src/kernel.rs",
        "the last page, and the ends before it",
    ),
    ("framekernel/src/frame_proof.rs", "the picture's launch"),
    (
        "framekernel/src/keyboard_proof.rs",
        "the first page, while the keyboard's check waits until the keys are up",
    ),
    ("framekernel/src/bootproof.rs", "a check's dot"),
    (
        "framekernel/src/console.rs",
        "what the console draws on, and two ends",
    ),
    (
        "framekernel/src/irq.rs",
        "what the filter of the I/O APIC's interrupts did",
    ),
    ("framekernel/src/last_report.rs", "a report that fails"),
    (
        "framekernel/src/display.rs",
        "whether the display was lent since",
    ),
    (
        "framekernel/src/sched.rs",
        "the boot processor's scheduler, started once more",
    ),
    (
        "framekernel/src/first_file.rs",
        "that the program from its file waits until the checks have ended",
    ),
    (
        "framekernel/src/first_file/run.rs",
        "that it runs the program from its file once",
    ),
    (
        "framekernel/src/typed_text.rs",
        "the mark that a person may have typed into a program",
    ),
    (
        "framekernel/src/ipc_proof.rs",
        "that no image is lent to runs that it has not",
    ),
    (
        "framekernel/src/ipc_proof/sealed_image.rs",
        "that no image is lent to runs that it has not",
    ),
    (
        "developer-tools/xtask/src/toolchain.rs",
        "the one place the flag is given",
    ),
    ("developer-tools/xtask/src/alpha.rs", "this command"),
];

/// The function that gives the flag, which only [`CONFIG_FILES`] may name (F1): a build that called
/// it would carry the flag without naming it.
pub(crate) const CONFIG_FN: &str = "alpha_config";

/// The files that may name [`CONFIG_FN`].
pub(crate) const CONFIG_FILES: &[(&str, &str)] = &[
    ("developer-tools/xtask/src/toolchain.rs", "its definition"),
    ("developer-tools/xtask/src/alpha.rs", "its one caller"),
];

/// How the kernel's line begins that says the picture is on the screen, and stays: the screen is looked at
/// as soon as it is there.
const STAYS: &str = "intuence-kernel: alpha: the picture is on the screen for 8 s: ";

/// The first look at the screen, at a line the check of the clocks prints: those before it have ended.
pub(crate) const EARLY: Look = (
    "intuence-kernel: clock: one RTC second lasted ",
    shows_first::<{ Proof::Clocks as usize }>,
);

/// When the screen is looked at while the boot goes on, and what accepts the picture. The second line is the
/// first frame's.
const DURING: [Look; 3] = [
    EARLY,
    (
        "intuence-kernel: first frame: every launched process and all they held are gone: heap ",
        shows_first::<{ Proof::FirstFrame as usize }>,
    ),
    (STAYS, check_picture),
];

/// Where this build goes, apart from every other build.
pub(crate) fn target() -> std::path::PathBuf {
    crate::target_dir().join("alpha")
}

/// Where the kernel goes that the package around the typing program's twin has ([`Medium::Twin`]; TASKS item 444).
pub(crate) fn twin_target() -> std::path::PathBuf {
    crate::target_dir().join("alpha-twin")
}

/// `cargo xtask boot-alpha`: Clippy on the build, the build, its first boot on the package's machine, and the
/// others on the one the settings give.
pub(crate) fn boot(base: &Settings) -> Result {
    stack_overflow::clippy_with(&target(), toolchain::alpha_config()?)?;
    let kernel = build()?;
    let package = base.of_the_package();
    run_scenario(
        &with_its_program(scenario(&package), typed_start::By::PACKAGE),
        &kernel,
        &package,
        None,
    )
    .map_err(|e| format!("boot-alpha: {e}"))?;
    run_scenario(&taken_back(&package), &kernel, &package, None)
        .map_err(|e| format!("boot-alpha: {e}"))?;
    let nameless = unnamed(&package);
    let another = Scenario {
        label: "the alpha's kernel under a hypervisor that does not say who it is",
        ..with_its_program(scenario(&nameless), typed_start::By::PACKAGE)
    };
    run_scenario(&another, &kernel, &nameless, None).map_err(|e| format!("boot-alpha: {e}"))?;
    let large = Settings {
        large_screen: true,
        ..package.clone()
    };
    run_scenario(&on_a_large_screen(&large), &kernel, &large, None)
        .map_err(|e| format!("boot-alpha: {e}"))?;
    let silent = without_a_keyboard(&package);
    run_scenario(&kept_from_starting(&silent), &kernel, &silent, None)
        .map_err(|e| format!("boot-alpha: {e}"))?;
    // TASKS item 22: the loader refuses a processor below the baseline, one without a SIMD feature
    // and one without an integer feature the kernel is built with.
    for (missing, named) in REFUSED_PROCESSORS {
        let old = Settings {
            cpu: format!("{},{missing}", base.cpu),
            ..base.clone()
        };
        run_scenario(&refused(base, named), &kernel, &old, None)
            .map_err(|e| format!("boot-alpha: {e}"))?;
    }
    crate::panic_boot::boot_alpha(base).map_err(|e| format!("boot-alpha: {e}"))?;
    println!(
        "xtask: boot-alpha passed: the first page was on the screen with the checks that had ended; after the verdict a program's picture stayed for 8 s, with every pixel of the frame; then the last page said what the verdict says, also behind a program that was left with the secure attention key, and asked for a report under a hypervisor that does not say who it is; on a screen of 1920 by 1080 the record said that result and why each check failed; without a keyboard's controller the program that a person types into was not started, which the record said, and the result asked for a report; a processor without AVX2 and one without BMI2 were refused by the loader before it read the kernel, and it stayed, with its two closing lines under the reason and nothing after them for 15 s; and a panic and a report that failed in its turn left the log on the screen"
    );
    Ok(())
}

/// [`build_unsigned_for`] the package.
pub(crate) fn build_unsigned() -> Result<std::path::PathBuf> {
    build_unsigned_for(Medium::Package)
}

/// Builds and packs the kernel with the flag, and returns where the unsigned image is. Fails
/// unless it holds [`MARKER`] (F2's control), its Loader Service knows the program that `medium` has, and
/// it has no code for the runs that only our own boots make (TASKS item 275). The package signs it itself
/// (`package`). Two media have such a kernel, the package's and the twin's. The two kernels differ in what their Loader
/// Service knows, and in nothing else.
pub(crate) fn build_unsigned_for(medium: Medium) -> Result<std::path::PathBuf> {
    let target = medium
        .target()
        .ok_or("a medium of our own boots doesn't have the alpha's kernel")?;
    let unsigned =
        stack_overflow::build_unsigned_with(&target, &toolchain::alpha_config()?, MARKER)?;
    let image = read_file(&unsigned)?;
    let what = match medium {
        Medium::Twin => "the alpha's kernel for the typing program's twin",
        Medium::Ours | Medium::Package => "the alpha's kernel",
    };
    first_program::check_known(medium, what, &image)?;
    first_program::check_runs(what, &image, false)?;
    Ok(unsigned)
}

/// [`build_unsigned`] and signs the image, which it returns.
fn build() -> Result<Vec<u8>> {
    let (trusted, _) = crate::test_keys()?;
    crate::sign_kernel(&build_unsigned()?, &trusted, "KERNEL.alpha.VNBF")
}

/// The kernel's boot up to its last line about the checks, with what this build adds behind the verdict. It starts the
/// program from its file once, where our other boots go on to more runs (TASKS item 275), and its last line about the
/// checks is one of its own, since it goes on behind that ([`with_its_program`]; TASKS item 444).
pub(crate) fn scenario(settings: &Settings) -> Scenario {
    let mut scenario = boot_scenario(settings);
    first_program::of_one_run(&mut scenario);
    let halt = scenario.markers.iter().rposition(|m| m == HALT_LINE);
    let at = halt.unwrap_or(scenario.markers.len());
    let behind = halt.map_or(at, |at| at + 1);
    scenario.markers.splice(
        at..behind,
        [
            format!(
                "{STAYS}{} pixels of {FIRST_FRAME_WIDTH} by {FIRST_FRAME_HEIGHT} read back, 0 of them not the frame's, and 0 words beside them not zero",
                FIRST_FRAME_WIDTH * FIRST_FRAME_HEIGHT
            ),
            format!(" ended; {}", crate::SCREEN_AGAIN),
            "intuence-kernel: alpha: the picture: worked".into(),
            alpha_page::RECORDED.into(),
            CHECKS_ENDED_LINE.into(),
        ],
    );
    Scenario {
        label: "the alpha's kernel",
        picture: Some(Looks {
            during: &DURING,
            end: shows_last,
            typed: &[],
            typed_start: None,
        }),
        check: Some(check),
        built: Some(target()),
        ..scenario
    }
}

/// `scenario`, one of [`scenario`]'s, to the end of the program that the kernel starts behind its checks, since the last
/// page comes only then. Somebody types into it and leaves it as `by` says, by the steps of [`typed_start`] (TASKS item
/// 444). Nothing may follow the last of its lines, which [`typed_start::check`] sees only if it is waited for.
pub(crate) fn with_its_program(mut scenario: Scenario, by: typed_start::By) -> Scenario {
    let ends = by.leaving.ends().iter().copied();
    scenario.markers.extend(ends.map(String::from));
    scenario.quiet = Some(NOTHING_FOLLOWS);
    if let Some(looks) = &mut scenario.picture {
        looks.typed_start = Some(by);
    }
    scenario
}

/// The screen of QA's test D9, above the largest that shows the pages (TASKS item 264).
const LARGE: (u32, u32) = (1920, 1080);

/// How long that start is read on behind its last line. A program that is started there says so within milliseconds.
const NOTHING_FOLLOWS: std::time::Duration = std::time::Duration::from_secs(5);

/// The package's machine on a screen of [`LARGE`], where the kernel's lines are the screen (TASKS item 264; QA's test
/// D9). The picture is drawn at that size, and the record says the result that this machine has and why each check
/// failed: as there are no pages, it is read from the record. The program is not started on such a screen, which the
/// record says before its last line, and nothing follows that one (TASKS item 444).
fn on_a_large_screen(settings: &Settings) -> Scenario {
    let (width, height) = LARGE;
    Scenario {
        label: "the alpha's kernel on a screen of 1920 by 1080",
        markers: vec![
            format!("intuence-boot: framebuffer: {width}x{height} at 0x"),
            format!("intuence-kernel: console: framebuffer {width}x{height} at 0x"),
            crate::BOOT_VERDICT.into(),
            format!(
                "{STAYS}{} pixels of {width} by {height} read back, 0 of them not the frame's, and 0 words beside them not zero",
                width * height
            ),
            "intuence-kernel: alpha: the picture: worked".into(),
            alpha_page::RECORDED.into(),
            format!(
                "{}{}",
                alpha_page::TYPING_PROGRAM,
                Became::NotOnThisScreen(width, height)
            ),
            CHECKS_ENDED_LINE.into(),
        ],
        // Nothing may follow that line, which [`the_record_says_why`] sees only if it is waited for.
        quiet: Some(NOTHING_FOLLOWS),
        check: Some(the_record_says_why),
        built: Some(target()),
        ..boot_scenario(settings)
    }
}

/// Fails unless `done`'s record has, line for line, what the kernel writes after the verdict on the machine of
/// `settings`, and that is a good result: on QEMU's software processor, the one failure it expects, with its row.
fn the_record_says_why(done: &Completed, settings: &Settings) -> Result {
    check_kernel_log(Medium::Package, done, settings)?;
    let empty = empty_checks::check(&done.serial, &has(settings))?;
    let record = record(&done.serial, settings.accel, WORKED, &empty)?;
    if let Some(line) = record
        .lines()
        .find(|line| !done.serial.lines().any(|had| had == *line))
    {
        return Err(format!("the record lacks {line:?}"));
    }
    // The lines above were made here by the kernel's own writer, so a fault of that writer's is in both (TASKS item 430).
    empty.has_the_reasons_of(&done.serial)?;
    let result = recorded(&done.serial)?;
    if !alpha_page::is_good(result) {
        return Err(format!(
            "on a screen of 1920 by 1080 the result is {result:?}"
        ));
    }
    typed_start::check_never_started(&done.serial)?;
    println!(
        "xtask: on a screen of 1920 by 1080 the record says: {}",
        record.trim_end().replace('\n', " / ")
    );
    Ok(())
}

/// The package's kernel on a machine [`without_a_keyboard`] (TASKS item 444). The keyboard's check has nothing to test
/// there, and the program that a person types into rests on it. So the kernel keeps it from starting, says that before its
/// last line, and has a thread give it up behind that one. In no other start of ours does that line come out of a kernel.
/// The pages are there as in every start.
pub(crate) fn kept_from_starting(settings: &Settings) -> Scenario {
    let mut scenario = scenario(settings);
    let said = format!(
        "{}{}",
        alpha_page::TYPING_PROGRAM,
        Became::RestsOnOneNotPassed
    );
    let last = scenario.markers.len().saturating_sub(1);
    scenario.markers.insert(last, said);
    Scenario {
        label: "the alpha's kernel without a keyboard's controller, which keeps the program from starting",
        // Nothing may follow the last line, which [`kept_and_told`] sees only if it is waited for.
        quiet: Some(NOTHING_FOLLOWS),
        check: Some(kept_and_told),
        ..scenario
    }
}

/// The whole boot of [`kept_from_starting`], up to the package's kernel's last line, behind which it has nothing to say.
fn kept_and_told(done: &Completed, settings: &Settings) -> Result {
    pages_of_a_kept_start(done, settings)?;
    typed_start::check_never_started(&done.serial)
}

/// What the screen and the record of a start of [`kept_from_starting`] have to say of it before the last line: all that
/// the package's own start is held to, which leaves no place on the last page for a row about the program, and a result that
/// asks for a report, since the package's machine has a keyboard.
pub(crate) fn pages_of_a_kept_start(done: &Completed, settings: &Settings) -> Result {
    let shown = check_pages(done, settings)?;
    same_result(&done.serial, &shown)?;
    let result = recorded(&done.serial)?;
    if alpha_page::is_good(result) || !result.ends_with(alpha_page::REPORT) {
        return Err(format!(
            "without a keyboard's controller the result is {result:?}, which doesn't ask for a report"
        ));
    }
    println!("xtask: without a keyboard's controller the record says: {result}");
    Ok(())
}

/// Fails unless the one look of `done`'s boot found the first page: it was the alpha's kernel.
pub(crate) fn first_page_was_there(done: &Completed) -> Result {
    let [early] = done.pictures.as_slice() else {
        return Err("the screen was not looked at once while the boot went on".into());
    };
    let (_, accepts) = EARLY;
    accepts(early).map_err(|e| format!("the first page, early: {e}"))
}

/// The processors below the baseline the alpha's boots are refused on (TASKS item 22): what QEMU's processor model
/// is given, and the name the loader's line gives it. AVX2 is a SIMD feature the kernel's baseline names; BMI2 is one
/// of the integer features the kernel is built with (CLAUDE.md §14), so the loader's refusal on it also shows that the
/// loader runs without it.
pub(crate) const REFUSED_PROCESSORS: [(&str, &str); 2] = [("-avx2", "AVX2"), ("-bmi2", "BMI2")];

/// What the loader prints when it refuses a processor, up to what it lacks (`intuence_boot_uefi::baseline`).
pub(crate) const LOADER_REFUSES: &str = "intuence-boot: this processor is below the x86-64-v3 baseline Intuence Operating System requires; missing:";

/// The two lines the loader writes under a refusal before it halts (ADR-0002 Amendment 9; TASKS item 373), as
/// `intuence_boot_uefi::ending::CLOSING` has them, with no prefix. [`tests::the_closing_lines_are_the_loader_s`] holds
/// them to the loader's source. xtask's one copy of the words: `package_test`'s cases read them here.
pub(crate) const LOADER_CLOSING: [&str; 2] = [
    "This start has stopped, for the reason above. Nothing more will happen here.",
    "Close this window, or leave full screen. The start file then says what to do.",
];

/// How the loader's first line goes on after the product's name and version: once a start.
pub(crate) const LOADER_BANNER: &str = " UEFI loader (build ";

/// What the firmware writes when it goes on after its boot option returned: its boot manager's line, and its own
/// shell's (QA's report 8, fault 1). After the loader's refusal none may come (TASKS item 373).
pub(crate) const FIRMWARE_AFTER: [&str; 3] = [
    "BdsDxe: failed to start",
    "UEFI Interactive Shell",
    "Shell>",
];

/// How long a refused boot is read on after its last line: in QA's report 8 the firmware's shell began 2 s after the
/// loader returned, and this is many times that (TASKS item 373).
const REFUSED_QUIET: std::time::Duration = std::time::Duration::from_secs(15);

/// How long `boot-loader-hold` reads on after its last line: the firmware's 5-minute watchdog (UEFI 2.11 §3.1.2), and
/// 30 s more (TASKS item 373).
const HOLD_QUIET: std::time::Duration = std::time::Duration::from_secs(330);

/// The boot on a processor below the baseline, without `named`: the loader refuses it before it reads the kernel,
/// so no line of the kernel's comes. The screen holds the firmware's console, which is not checked. The end of the
/// loader's line is a stop line that every other boot fails on (TASKS item 338), and this one alone takes it out.
/// The loader then stays (ADR-0002 Amendment 9; TASKS item 373): its two closing lines come right under its reason,
/// and for [`REFUSED_QUIET`] nothing more comes, of the firmware's ([`FIRMWARE_AFTER`]) or of anyone's.
fn refused(settings: &Settings, named: &'static str) -> Scenario {
    let mut scenario = boot_scenario(settings);
    scenario
        .failures
        .retain(|failure| *failure != STOP_LOADER_BASELINE);
    scenario.failures.extend([
        "intuence-boot: read ",
        "intuence-boot: exiting boot services",
        "intuence-kernel: ",
    ]);
    scenario.failures.extend(FIRMWARE_AFTER);
    Scenario {
        label: "the alpha's kernel on a processor the loader refuses",
        markers: vec![
            LOADER_REFUSES.into(),
            format!(" {named}"),
            STOP_LOADER_BASELINE.into(),
            LOADER_CLOSING[0].into(),
            LOADER_CLOSING[1].into(),
        ],
        check: Some(|done, _| refused_and_stayed(done)),
        quiet: Some(REFUSED_QUIET),
        built: Some(target()),
        ..scenario
    }
}

/// `cargo xtask boot-loader-hold` (TASKS item 373; ADR-0002 Amendment 9): the loader's refusal of a processor without
/// AVX2, read on for [`HOLD_QUIET`], past the firmware's 5-minute watchdog. The machine must stay as the refusal left it:
/// no reset, which under `-no-reboot` ends QEMU, so no second start of the loader, and nothing after its two closing
/// lines. A loader that no longer disarms the watchdog fails here (the control C2). `package.yml` runs it in one job,
/// where the loader changes; `boot-matrix` does not, for its time.
pub(crate) fn hold(base: &Settings) -> Result {
    let kernel = build()?;
    let (missing, named) = REFUSED_PROCESSORS[0];
    let old = Settings {
        cpu: format!("{},{missing}", base.cpu),
        ..base.clone()
    };
    let held = Scenario {
        label: "the loader's refusal, held past the firmware's 5-minute watchdog",
        quiet: Some(HOLD_QUIET),
        check: Some(|done, _| held_past_the_watchdog(done)),
        ..refused(base, named)
    };
    let began = std::time::Instant::now();
    run_scenario(&held, &kernel, &old, None).map_err(|e| format!("boot-loader-hold: {e}"))?;
    println!(
        "xtask: boot-loader-hold passed: the loader refused a processor without {named}, wrote its two closing lines under the reason, and the machine stayed as it was for {} s after them, past the firmware's 5-minute watchdog, with no reset and no second start, in {:.0} s",
        HOLD_QUIET.as_secs(),
        began.elapsed().as_secs_f64()
    );
    Ok(())
}

/// The refused boot: QEMU did not reset the machine, which under `-no-reboot` ends it, and
/// [`refused_before_the_kernel`] on its log.
fn refused_and_stayed(done: &Completed) -> Result {
    if done.exited {
        return Err("QEMU exited by itself: under -no-reboot that is the machine resetting".into());
    }
    refused_before_the_kernel(&done.serial)
}

/// [`refused_and_stayed`], and the loader started once: a second start is a reset that QEMU did not end.
fn held_past_the_watchdog(done: &Completed) -> Result {
    refused_and_stayed(done)?;
    let starts = done.serial.matches(LOADER_BANNER).count();
    if starts != 1 {
        return Err(format!(
            "the loader started {starts} times: the machine was reset"
        ));
    }
    Ok(())
}

/// Fails unless the loader said it refused the processor and nothing after it came from the kernel: no line of the
/// kernel's, and the loader never read its image or left the firmware. And it stayed (ADR-0002 Amendment 9; TASKS
/// item 373): its two closing lines are the next ones after the line that refused, so "the reason above" is that
/// line, and nothing but blank lines follows them, the firmware's own lines ([`FIRMWARE_AFTER`]) least of all.
fn refused_before_the_kernel(log: &str) -> Result {
    let lines: Vec<&str> = log.lines().map(str::trim_end).collect();
    let Some(at) = lines.iter().position(|line| line.contains(LOADER_REFUSES)) else {
        return Err("the loader did not say it refused the processor".into());
    };
    for never in [
        "intuence-boot: read ",
        "intuence-boot: exiting boot services",
        "intuence-kernel: ",
    ] {
        if log.contains(never) {
            return Err(format!(
                "the loader refused the processor, and the log still holds `{never}`"
            ));
        }
    }
    if let Some(after) = FIRMWARE_AFTER.iter().find(|after| log.contains(**after)) {
        return Err(format!(
            "the firmware went on after the loader's refusal: the log holds `{after}`"
        ));
    }
    let rest: Vec<&str> = lines
        .iter()
        .skip(at + 1)
        .copied()
        .filter(|line| !line.is_empty())
        .collect();
    if rest != LOADER_CLOSING {
        return Err(format!(
            "after the loader's refusal the log has {rest:?}, and not its two closing lines alone"
        ));
    }
    Ok(())
}

/// The whole boot: the kernel's own checks, and what was on the screen each time it was looked at.
fn check(done: &Completed, settings: &Settings) -> Result {
    check_with(done, settings, typed_start::By::PACKAGE)
}

/// [`check`], for a kernel whose record may have lines of its own behind the checks' last line ([`typed_start::By::own`]).
pub(crate) fn check_with(done: &Completed, settings: &Settings, by: typed_start::By) -> Result {
    let shown = check_pages(done, settings)?;
    typed_start::check(&done.serial, by)?;
    same_result(&done.serial, &shown)
}

/// How the start goes whose program a person leaves with the secure attention key ([`taken_back`]).
const TAKEN_BACK: typed_start::By = typed_start::By {
    leaving: typed_start::Leaving::Attention,
    ..typed_start::By::PACKAGE
};

/// The package's own start, whose program is left with the secure attention key (TASKS item 444). The kernel takes the
/// screen and the keyboard back, says so in one line, and says nothing of the program after that. The last page comes as
/// in every start, and the result is the same: leaving a program so is no fault of its.
fn taken_back(settings: &Settings) -> Scenario {
    Scenario {
        label: "the alpha's kernel, whose program is left with the secure attention key",
        check: Some(|done, settings| check_with(done, settings, TAKEN_BACK)),
        ..with_its_program(scenario(settings), TAKEN_BACK)
    }
}

/// The kernel's own checks in `done`, and its screen at each look: the first page twice, the program's picture, and the
/// last page, whose rows it returns.
fn check_pages(done: &Completed, settings: &Settings) -> Result<Vec<String>> {
    check_kernel_log(Medium::Package, done, settings)?;
    let [early, late, picture] = done.pictures.as_slice() else {
        return Err(format!(
            "the screen was looked at {} times while the boot went on, and not {}",
            done.pictures.len(),
            DURING.len()
        ));
    };
    // The reasons are the machine's list's from here on, and no longer the record's as in the look at the last page while
    // the boot ran: so a page with a wrong one is refused, whatever the record says (TASKS item 430).
    let empty = empty_checks::check(&done.serial, &has(settings))?;
    let tally = tally(&done.serial, Some(&empty))?;
    let [(_, early_accepts), (_, late_accepts), _] = DURING;
    early_accepts(early).map_err(|e| format!("the first page, early: {e}"))?;
    late_accepts(late).map_err(|e| format!("the first page, later: {e}"))?;
    let known = if is_unnamed(settings) {
        Known::NOTHING
    } else {
        known(settings.accel, tally)
    };
    let first = |page, when| {
        check_first(page, tally, known).map_err(|e| format!("the first page, {when}: {e}"))
    };
    let (early, late) = (first(early, "early")?, first(late, "later")?);
    println!("xtask: the first page had {early} checks early, and {late} later");
    check_picture(picture)?;
    let last = done.screen.as_ref().ok_or("no screen dump was taken")?;
    check_last(last, tally, known)?;
    // A record that alone has a wrong reason comes this far. The look at the last page refused that page while the boot
    // ran, but such a look only waits: what it says is dropped (TASKS item 430).
    empty.has_the_reasons_of(&done.serial)?;
    let shown = screen::page_rows(last)?;
    if is_unnamed(settings) {
        asks_for_a_report(&shown)?;
    }
    Ok(shown)
}

/// The record's line with the result has what stands in the last page's row: `shown`, read from the screen. Of the
/// parts that did not work the record has no line, since [`check_last`] has found each of them on that page to have
/// worked.
fn same_result(serial: &str, shown: &[String]) -> Result {
    let recorded = recorded(serial)?;
    let parts = |line: &&str| line.starts_with(alpha_page::RECORDED_PARTS);
    if let Some(line) = serial.lines().find(parts) {
        return Err(format!(
            "the last page names no part that did not work, and the record says {line:?}"
        ));
    }
    let (_, result) = shown_result(shown)?;
    if result != recorded {
        return Err(format!(
            "the record's result is {recorded:?}, and the last page's {result:?}"
        ));
    }
    Ok(())
}

/// The result on the last page `shown`, in one line, and the rows that it takes: one too long for its row goes on in the
/// next, behind the same margin. Fails unless the page has exactly one.
fn shown_result(shown: &[String]) -> Result<(std::ops::Range<usize>, String)> {
    let begins = |row: &String| row.starts_with("  RESULT: ");
    let (Some(at), 1) = (
        shown.iter().position(begins),
        shown.iter().filter(|row| begins(row)).count(),
    ) else {
        return Err("the last page has no result, or more than one".into());
    };
    let more = shown[at + 1..]
        .iter()
        .take_while(|row| row.starts_with("          "))
        .count();
    let rows = at..at + 1 + more;
    let words: Vec<&str> = shown[rows.clone()].iter().map(|row| row.trim()).collect();
    let result = words.join(" ");
    let result = result
        .strip_prefix("RESULT: ")
        .unwrap_or(&result)
        .to_string();
    Ok((rows, result))
}

/// The last page's result, as the record has it: in one line, before the last line of all.
pub(crate) fn recorded(serial: &str) -> Result<&str> {
    let mut lines = serial
        .lines()
        .filter_map(|line| line.strip_prefix(alpha_page::RECORDED));
    match (lines.next(), lines.next()) {
        (Some(result), None) => Ok(result),
        (None, _) => Err("the record has no line with the last page's result".into()),
        _ => Err("the record has more than one line with the last page's result".into()),
    }
}

/// The result of the package's own start with `accel`, whose record is `serial` and whose disk, network card and
/// picture came to what is `found`, where each failure there was is one of that machine's own. The checks that had
/// nothing to test are `empty`, which only the check of the machine's own list gives (TASKS item 430).
pub(crate) fn result(serial: &str, accel: Accel, found: Found, empty: &Accepted) -> Result<String> {
    recorded(&record(serial, accel, found, empty)?).map(String::from)
}

/// The lines that the kernel writes after the verdict in `serial`, on the machine that [`result`] says: the result, each
/// failure's row (TASKS item 264), a row for each check with nothing to test (TASKS item 430), the parts that did not
/// work, the checks not measured, and a row for each check not checked (TASKS item 429).
pub(crate) fn record(serial: &str, accel: Accel, found: Found, empty: &Accepted) -> Result<String> {
    let tally = tally(serial, Some(empty))?;
    let mut lines = String::new();
    alpha_page::write_recorded(&mut lines, tally, found, known(accel, tally))
        .map_err(|e| format!("the result: {e}"))?;
    Ok(lines)
}

/// The package's own machine ([`Settings::of_the_package`]), as its start files start it, with what `settings` add to
/// its processor or take away from it, and without what [`without_a_keyboard`] leaves out.
pub(crate) fn machine(settings: &Settings) -> Result<Vec<Argument>> {
    let mut machine = arguments(
        intuence_version::PUBLIC_NAME,
        match settings.accel {
            Accel::Tcg => Processor::Software,
            Accel::Kvm => Processor::Kvm,
        },
    );
    if settings.large_screen {
        // QA's test D9 (TASKS item 264): QEMU's VGA at a size of its own in place of the standard one.
        let (width, height) = LARGE;
        let at = machine
            .windows(2)
            .position(|pair| pair == [Argument::from("-vga"), Argument::from("std")]);
        let at =
            at.ok_or("the package's machine has no \"-vga std\" to give a screen of 1920 by 1080")?;
        machine.splice(
            at..at + 2,
            [
                "-vga".into(),
                "none".into(),
                "-device".into(),
                Argument::from(format!("VGA,xres={width},yres={height}")),
            ],
        );
    }
    if settings.machine_lacks("i8042") {
        let device = ["-device", "i8042"].map(Argument::from);
        let at = machine.windows(2).position(|pair| pair == device);
        let at = at.ok_or("the package's machine has no \"-device i8042\" to leave out")?;
        machine.drain(at..at + 2);
    }
    let option = machine.iter().position(|a| *a == Argument::from("-cpu"));
    match option.and_then(|at| machine.get_mut(at + 1)) {
        Some(Argument::Text(cpu)) if settings.cpu.split(',').next() == Some(cpu) => {
            cpu.clone_from(&settings.cpu);
        }
        cpu => {
            return Err(format!(
                "the package's machine has the processor {cpu:?}, and the settings {:?}",
                settings.cpu
            ));
        }
    }
    Ok(machine)
}

/// `machine`, the package's, without its keyboard's controller, which is a device of its own there. The setting is the one
/// that takes the controller out of our other machines, so what a boot says without one is asked for here too.
pub(crate) fn without_a_keyboard(machine: &Settings) -> Settings {
    Settings {
        machine: "i8042=off".into(),
        ..machine.clone()
    }
}

/// `machine` whose hypervisor keeps its name to itself, as KVM and QEMU's software processor both can. Everything
/// else is the same.
fn unnamed(machine: &Settings) -> Settings {
    let keeps = match machine.accel {
        Accel::Tcg => "tcg-cpuid",
        Accel::Kvm => "kvm",
    };
    Settings {
        cpu: format!("{},{keeps}=off", machine.cpu),
        ..machine.clone()
    }
}

/// Whether `settings` are an [`unnamed`] machine's.
fn is_unnamed(settings: &Settings) -> bool {
    settings.cpu_lacks("tcg-cpuid") || settings.cpu_lacks("kvm")
}

/// Fails unless the last page, `rows`, asks for a report and calls no failure expected. The other tests ask the
/// kernel's own rule what the page must say. This one does not. The checks with nothing to test are expected on every
/// machine of this kernel's, whoever it says that it is, and the result may say so of them alone (TASKS item 430).
fn asks_for_a_report(rows: &[String]) -> Result {
    let (at, result) = shown_result(rows)?;
    let of_failures = result.replacen(
        &format!("{NOTHING_TO_TEST} (expected here)"),
        NOTHING_TO_TEST,
        1,
    );
    let others = rows.iter().enumerate().filter(|(n, _)| !at.contains(n));
    if let Some(row) = others
        .map(|(_, row)| row.as_str())
        .chain([of_failures.as_str()])
        .find(|row| row.contains("expected"))
    {
        return Err(format!("the last page calls a failure expected: {row:?}"));
    }
    if !result.ends_with(alpha_page::REPORT) {
        return Err(format!(
            "the last page does not ask for a report: {result:?}"
        ));
    }
    Ok(())
}

/// What the kernel must know of the machine that `accel` gives it, whose checks came to `tally`: where
/// [`check_kernel_log`] has accepted the log, each failure there was is one of that machine's own.
pub(crate) fn known(accel: Accel, tally: Tally) -> Known {
    match accel {
        Accel::Tcg => Known {
            host: Host::Software,
            controls: Controls::None,
            filter: Filter::Otherwise,
        },
        Accel::Kvm => Known {
            host: Host::Kvm,
            controls: if tally.passed(Proof::SpeculationControls) {
                Controls::All
            } else {
                Controls::Some
            },
            filter: Filter::AsUnderKvm,
        },
    }
}

/// What a whole boot's checks came to, by its verdict: those it names as failed, those it names as not measured
/// (TASKS item 278), as not checked (TASKS item 288) or as having had nothing to test (TASKS item 430), and the rest
/// passed. The verdict has no reasons. They are those of `empty`, the machine's own list, and for a check that it does
/// not name, or without a list, the record's own. The machine's check refuses each start with such a name, so whoever
/// asks without a list has it asked in the same start.
fn tally(serial: &str, empty: Option<&Accepted>) -> Result<Tally> {
    let failed = verdict_failed_beyond(serial, &[])?;
    let unmeasured = verdict_unmeasured(serial);
    let unchecked = verdict_unchecked(serial);
    let nothing = empty_checks::named(serial);
    if let Some(name) = failed
        .iter()
        .chain(&unmeasured)
        .chain(&unchecked)
        .chain(&nothing)
        .find(|name| Proof::ALL.iter().all(|proof| proof.name() != **name))
    {
        return Err(format!("the verdict names {name:?}, which is no check"));
    }
    let mut tally = Tally::new();
    for &proof in Proof::ALL {
        if unmeasured.contains(&proof.name()) {
            tally.record_unmeasured(proof);
        } else if unchecked.contains(&proof.name()) {
            tally.record_unchecked(proof);
        } else if nothing.contains(&proof.name()) {
            let why = match empty.and_then(|empty| empty.why(proof)) {
                Some(why) => why,
                None => empty_checks::recorded_why(serial, proof)?,
            };
            tally.record(proof, Answer::NothingToTest(why));
        } else {
            tally.record(proof, !failed.contains(&proof.name()));
        }
    }
    Ok(tally)
}

/// What the machine of [`scenario`] and [`on_a_large_screen`] has, under the settings `settings`: the package's machine
/// with a program on its medium (TASKS item 430), and a keyboard unless [`without_a_keyboard`] took it.
pub(crate) fn has(settings: &Settings) -> Machine {
    Machine {
        i8042: !settings.machine_lacks("i8042"),
        guard: empty_checks::guard(settings.accel, &settings.cpu, true),
        ..Machine::ALPHA
    }
}

/// The checks that the verdict in `serial` names as not measured (TASKS item 278): its list after
/// "not measured: ", which ends at the next list.
fn verdict_unmeasured(serial: &str) -> Vec<&str> {
    verdict_list(serial, NOT_MEASURED)
}

/// The checks that the verdict in `serial` names as not checked (TASKS item 288): its list after
/// "not checked: ", which ends at the next list.
fn verdict_unchecked(serial: &str) -> Vec<&str> {
    verdict_list(serial, NOT_CHECKED)
}

/// The verdict's list after "; `words`: ", up to the next "; ".
pub(crate) fn verdict_list<'a>(serial: &'a str, words: &str) -> Vec<&'a str> {
    let list = format!("; {words}: ");
    serial
        .lines()
        .find(|line| line.starts_with(BOOT_VERDICT))
        .and_then(|verdict| verdict.split_once(list.as_str()))
        .map(|(_, rest)| rest.split("; ").next().unwrap_or(rest))
        .map(|names| names.split(", ").collect())
        .unwrap_or_default()
}

/// The rows of the page that `write` writes, as [`screen::page_rows`] gives them.
pub(crate) fn rows(write: impl FnOnce(&mut Page) -> std::fmt::Result) -> Result<Vec<String>> {
    let mut page = Page::new();
    write(&mut page).map_err(|e| format!("the page: {e}"))?;
    let rows = page.cells().iter().take(page.rows());
    Ok(rows
        .map(|row| String::from_utf8_lossy(row).trim_end().to_string())
        .collect())
}

/// Fails unless `shown` is `expected`, and names the first row that is not.
fn same_rows(shown: &[String], expected: &[String]) -> Result {
    let row = (0..shown.len().max(expected.len())).find(|&k| shown.get(k) != expected.get(k));
    row.map_or(Ok(()), |k| {
        Err(format!(
            "the page's row {k} is not what it must be:\n  on the screen: {:?}\n  expected:      {:?}",
            shown.get(k),
            expected.get(k)
        ))
    })
}

/// The marks of the first page that is on the screen, one for each check that has ended: a dot, an X, the mark of one
/// that was not measured (TASKS item 278), or that of one that is expected to have nothing to test (TASKS item 430).
/// Fails unless the whole page is what the kernel writes for exactly those checks, the first of their table, on a
/// machine that is `known`, so a page that is half drawn, or lacks a mark between two others, is none.
///
/// One mark has three meanings: a check was not measured, was not checked, or had nothing to test where it should have
/// had something. With the last two the page has its notes in no row. `open` records which one it was.
fn marks(shown: &[String], known: Known, open: impl Fn(&mut Tally, Proof)) -> Result<Vec<char>> {
    /// Where a row's marks begin.
    const MARKS: usize = 23;
    let empty = rows(|page| alpha_page::write_first(page, Tally::new(), known))?;
    let first = empty.iter().position(|row| row == "  1 Memory");
    let first = first.ok_or("the first page has no row for its first check")?;
    let of_rows = shown.iter().skip(first).map(|row| row.get(MARKS..));
    let marks: Vec<char> = of_rows
        .flat_map(|row| row.unwrap_or_default().split(' ').next())
        .flat_map(str::chars)
        .collect();
    let mut tally = Tally::new();
    for (&proof, &mark) in Proof::ALL.iter().zip(&marks) {
        // One that is expected to have nothing to test has a mark of its own, for the one reason that the alpha's list
        // has (TASKS item 430). A check without a reason there can't have that mark.
        if alpha_page::UNMEASURED_MARK.starts_with(mark) {
            open(&mut tally, proof);
        } else if alpha_page::EMPTY_MARK.starts_with(mark) {
            let why = expected_why(proof).ok_or_else(|| {
                format!(
                    "the page says that {} is expected to have nothing to test, and it is on no list",
                    proof.name()
                )
            })?;
            tally.record(proof, Answer::NothingToTest(why));
        } else {
            tally.record(proof, mark == '.');
        }
    }
    same_rows(
        shown,
        &rows(|page| alpha_page::write_first(page, tally, known))?,
    )?;
    Ok(marks)
}

/// The reason for which the alpha's kernel expects `proof` to have nothing to test, if it does (TASKS item 430).
fn expected_why(proof: Proof) -> Option<Why> {
    let row = EXPECTED_EMPTY_IN_THE_ALPHA
        .iter()
        .find(|row| row.proof == proof);
    row.map(|row| row.why)
}

/// Whether the first page is on the screen with the marks of `ENDED` checks at least, as one of the machines has it
/// that there are. Which machine it is and what the marks say is for [`check_first`], once the verdict is known.
fn shows_first<const ENDED: usize>(image: &screen::Image) -> Result {
    let shown = screen::page_rows(image)?;
    let mut offers = Tally::new();
    offers.record(Proof::SpeculationControls, true);
    let machines = [
        known(Accel::Tcg, Tally::new()),
        known(Accel::Kvm, Tally::new()),
        known(Accel::Kvm, offers),
    ];
    // A page that has its notes in no row, for whatever reason, is the same as that of a machine of which nothing is known.
    let read = |known| marks(&shown, known, Tally::record_unmeasured);
    let [software, kvm, kvm_with_all] = machines.map(read);
    let others = kvm.or(kvm_with_all).or(read(Known::NOTHING));
    let marks = software.or_else(|e| others.map_err(|_| e))?;
    if marks.len() < ENDED {
        return Err(format!("{} checks, and {ENDED} had ended", marks.len()));
    }
    Ok(())
}

/// The first page of a boot whose checks came to `tally` in the end, on a machine that is `known`: how many of them
/// it had, each with the mark of what it came to, and the page with its notes or without them by those same answers.
fn check_first(image: &screen::Image, tally: Tally, known: Known) -> Result<usize> {
    let open = |read: &mut Tally, proof: Proof| {
        let unexpected = tally
            .empty(proof)
            .filter(|&why| expected_why(proof) != Some(why));
        match unexpected {
            Some(why) => read.record(proof, Answer::NothingToTest(why)),
            None if tally.unchecked(proof) => read.record_unchecked(proof),
            None => read.record_unmeasured(proof),
        }
    };
    let marks = marks(&screen::page_rows(image)?, known, open)?;
    for (&proof, &mark) in Proof::ALL.iter().zip(&marks) {
        let said = match mark {
            '.' => "passed",
            _ if alpha_page::EMPTY_MARK.starts_with(mark) => "had nothing to test, as expected",
            _ if alpha_page::UNMEASURED_MARK.starts_with(mark) => "was not measured or not checked",
            _ => "failed",
        };
        let nothing = tally.empty(proof);
        let verdict = if tally.passed(proof) {
            "passed"
        } else if nothing.is_some() && nothing == expected_why(proof) {
            "had nothing to test, as expected"
        } else if nothing.is_some() || tally.unmeasured(proof) || tally.unchecked(proof) {
            "was not measured or not checked"
        } else {
            "failed"
        };
        if said != verdict {
            return Err(format!(
                "the page says that the check of {} {said}, and the verdict that it {verdict}",
                proof.name()
            ));
        }
    }
    Ok(marks.len())
}

/// The last page, for the boot's verdict, as one of the machines has it that there are: which one it is, is for
/// [`check_last`]. This look has no settings, so it cannot know the machine's list, and takes the reason of each check
/// with nothing to test from the record. [`check`] draws the page again with the list's reasons (TASKS item 430).
/// `package-test` asks it of the screen that a typed start comes back to (TASKS item 444).
pub(crate) fn shows_last(image: &screen::Image, serial: &str) -> Result {
    let tally = tally(serial, None)?;
    check_last(image, tally, known(Accel::Tcg, tally)).or_else(|e| {
        check_last(image, tally, known(Accel::Kvm, tally))
            .or(check_last(image, tally, Known::NOTHING))
            .map_err(|_| e)
    })
}

/// What a whole boot comes to on a machine that has what `boot-test`'s has: a prepared disk, QEMU's own network, and
/// a screen.
pub(crate) const WORKED: Found = Found {
    disk: Disk::Written,
    network_card: true,
    picture: Picture::Worked,
    others: Others::ALL,
    memory: None,
};

/// The last page of a boot whose checks came to `tally` on a machine that is `known` and has what [`WORKED`] says.
fn check_last(image: &screen::Image, tally: Tally, known: Known) -> Result {
    let expected = rows(|page| alpha_page::write_last(page, tally, WORKED, known))?;
    same_rows(&screen::page_rows(image)?, &expected).map_err(|e| format!("the last page: {e}"))
}

/// `image` against the frame, drawn here for its size, and its CRC against the published one.
fn check_picture(image: &screen::Image) -> Result {
    let size = |n: u32| i32::try_from(n).map_err(|e| format!("the picture's size: {e}"));
    let (width, height) = (size(image.width)?, size(image.height)?);
    if (width, height) != (FIRST_FRAME_WIDTH, FIRST_FRAME_HEIGHT) {
        return Err(format!(
            "the picture is {width} by {height}, and the frame's CRC is published for {FIRST_FRAME_WIDTH} by {FIRST_FRAME_HEIGHT}"
        ));
    }
    let mut frame = vec![0u32; image.width as usize * image.height as usize];
    let mut surface = Surface::new(&mut frame, width, height, width).ok_or("no such surface")?;
    first_frame(&mut surface);
    // Every pixel of the frame is opaque, so QEMU's three bytes of one are all there is to it.
    let shown: Vec<u32> = (0..image.height)
        .flat_map(|y| (0..image.width).map(move |x| (x, y)))
        .map(|(x, y)| 0xFF00_0000 | image.pixel(x, y))
        .collect();
    let wrong = || frame.iter().zip(&shown).enumerate();
    if let Some((at, (drawn, shown))) = wrong().find(|(_, (drawn, shown))| drawn != shown) {
        return Err(format!(
            "{} of QEMU's {} pixels are not the frame's; the first, at {}, {}, is {shown:#010x} and not {drawn:#010x}",
            wrong().filter(|(_, (drawn, shown))| drawn != shown).count(),
            frame.len(),
            at % image.width as usize,
            at / image.width as usize,
        ));
    }
    let bytes: Vec<u8> = shown.iter().flat_map(|pixel| pixel.to_le_bytes()).collect();
    let crc = disk::crc32(&bytes);
    if crc != FIRST_FRAME_CRC {
        return Err(format!(
            "the CRC of QEMU's picture is {crc:#010x}, and the frame's published one is {FIRST_FRAME_CRC:#010x}"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// TASKS item 278: the verdict's list of checks not measured, read apart from the failed ones.
    #[test]
    fn the_verdict_names_the_checks_not_measured_apart() {
        let serial = |verdict: &str| format!("before\n{BOOT_VERDICT}{verdict}\nafter\n");
        let total = Proof::ALL.len();
        let both = serial(&format!(
            "degraded: {} of {total} proofs passed; not measured: wait timing; failed: speculation controls",
            total - 2
        ));
        assert_eq!(verdict_unmeasured(&both), ["wait timing"]);
        assert_eq!(
            verdict_failed_beyond(&both, &[]).unwrap(),
            ["speculation controls"]
        );
        let read = tally(&both, None).unwrap();
        assert!(read.unmeasured(Proof::WaitTiming) && !read.passed(Proof::WaitTiming));
        assert!(!read.passed(Proof::SpeculationControls));
        assert!(!read.unmeasured(Proof::SpeculationControls));
        let passed = Proof::ALL
            .iter()
            .filter(|&&proof| read.passed(proof))
            .count();
        assert_eq!(passed, total - 2);
        let alone = serial(&format!(
            "degraded: {} of {total} proofs passed; not measured: wait timing",
            total - 1
        ));
        assert_eq!(verdict_unmeasured(&alone), ["wait timing"]);
        assert!(verdict_failed_beyond(&alone, &[]).unwrap().is_empty());
        let none = serial("degraded: 85 of 86 proofs passed; failed: speculation controls");
        assert!(verdict_unmeasured(&none).is_empty());
        let wrong = serial("degraded: 85 of 86 proofs passed; not measured: no such check");
        assert!(tally(&wrong, None).is_err());
    }

    /// TASKS item 288: the verdict's list of checks not checked, read apart from those not measured and those failed.
    #[test]
    fn the_verdict_names_the_checks_not_checked_apart() {
        let serial = |verdict: &str| format!("before\n{BOOT_VERDICT}{verdict}\nafter\n");
        let total = Proof::ALL.len();
        let all = serial(&format!(
            "degraded: {} of {total} proofs passed; not measured: wait timing; not checked: network card; failed: speculation controls",
            total - 3
        ));
        assert_eq!(verdict_unmeasured(&all), ["wait timing"]);
        assert_eq!(verdict_unchecked(&all), ["network card"]);
        assert_eq!(
            verdict_failed_beyond(&all, &[]).unwrap(),
            ["speculation controls"]
        );
        let read = tally(&all, None).unwrap();
        assert!(read.unchecked(Proof::NetworkCard) && !read.passed(Proof::NetworkCard));
        assert!(!read.unmeasured(Proof::NetworkCard));
        assert!(read.unmeasured(Proof::WaitTiming) && !read.unchecked(Proof::WaitTiming));
        assert!(!read.passed(Proof::SpeculationControls));
        let passed = Proof::ALL
            .iter()
            .filter(|&&proof| read.passed(proof))
            .count();
        assert_eq!(passed, total - 3);
        let alone = serial(&format!(
            "degraded: {} of {total} proofs passed; not checked: network card",
            total - 1
        ));
        assert_eq!(verdict_unchecked(&alone), ["network card"]);
        assert!(verdict_unmeasured(&alone).is_empty());
        assert!(verdict_failed_beyond(&alone, &[]).unwrap().is_empty());
        assert!(!tally(&alone, None).unwrap().passed(Proof::NetworkCard));
        let none = serial("degraded: 85 of 86 proofs passed; not measured: wait timing");
        assert!(verdict_unchecked(&none).is_empty());
        let wrong = serial("degraded: 85 of 86 proofs passed; not checked: no such check");
        assert!(tally(&wrong, None).is_err());
    }

    /// A screen dump of `width` by `height` pixels, each of `colour`.
    fn dump(width: u32, height: u32, mut colour: impl FnMut(u32, u32) -> u32) -> screen::Image {
        let mut ppm = format!("P6\n{width} {height}\n255\n").into_bytes();
        for (y, x) in (0..height).flat_map(|y| (0..width).map(move |x| (y, x))) {
            ppm.extend_from_slice(&colour(x, y).to_be_bytes()[1..]);
        }
        screen::parse_ppm(&ppm).unwrap()
    }

    /// The frame at its published size.
    fn frame() -> Vec<u32> {
        let mut frame = vec![0; (FIRST_FRAME_WIDTH * FIRST_FRAME_HEIGHT) as usize];
        let (width, height) = (FIRST_FRAME_WIDTH, FIRST_FRAME_HEIGHT);
        first_frame(&mut Surface::new(&mut frame, width, height, width).unwrap());
        frame
    }

    const SIZE: (u32, u32) = (FIRST_FRAME_WIDTH as u32, FIRST_FRAME_HEIGHT as u32);

    #[test]
    fn the_frame_passes_and_one_wrong_pixel_does_not() {
        let frame = frame();
        let at = |x: u32, y: u32| frame[(y * SIZE.0 + x) as usize];
        assert_eq!(check_picture(&dump(SIZE.0, SIZE.1, at)), Ok(()));
        let last = dump(SIZE.0, SIZE.1, |x, y| {
            at(x, y) ^ u32::from((x, y) == (SIZE.0 - 1, SIZE.1 - 1))
        });
        let problem = check_picture(&last).unwrap_err();
        assert!(problem.starts_with("1 of QEMU's "), "{problem}");
        assert!(problem.contains("at 1279, 799, is "), "{problem}");
    }

    #[test]
    fn a_screen_without_its_last_line_or_with_its_colours_reversed_fails() {
        let frame = frame();
        let at = |x: u32, y: u32| frame[(y * SIZE.0 + x) as usize];
        let short = dump(
            SIZE.0,
            SIZE.1,
            |x, y| {
                if y == SIZE.1 - 1 { 0 } else { at(x, y) }
            },
        );
        assert!(check_picture(&short).is_err());
        let reversed = dump(SIZE.0, SIZE.1, |x, y| at(x, y).swap_bytes() >> 8);
        assert!(check_picture(&reversed).is_err());
        // Another size than the published one is no frame to judge.
        assert!(check_picture(&dump(64, 48, |_, _| 0)).is_err());
    }

    #[test]
    fn the_boot_is_the_kernels_with_the_picture_and_a_last_line_of_its_own() {
        let settings = Settings::default();
        let (alpha, mut kernel) = (scenario(&settings), boot_scenario(&settings));
        // Its check on the program's file has the first four lines of ours, until a program lies ready, and one that says
        // that it waits, in the place of all of ours.
        let started = first_program::started_markers();
        assert!(kernel.markers.windows(started.len()).any(|m| m == started));
        let (first, more) = started.split_at(4);
        assert!(alpha.markers.windows(first.len()).any(|m| m == first));
        assert!(more.iter().all(|line| !alpha.markers.contains(line)));
        let all = kernel.markers.len();
        first_program::of_one_run(&mut kernel);
        assert_eq!(alpha.failures, kernel.failures);
        let n = kernel.markers.len();
        assert_eq!(n, all - more.len() + 1);
        assert_eq!(alpha.markers.len(), n + 4);
        assert_eq!(alpha.markers[..n - 1], kernel.markers[..n - 1]);
        // Our other kernels end with their checks, and this one goes on. Neither says the other's last line.
        assert_eq!(kernel.markers.last().unwrap(), HALT_LINE);
        assert_eq!(alpha.markers.last().unwrap(), CHECKS_ENDED_LINE);
        assert!(!alpha.markers.iter().any(|m| m == HALT_LINE));
        assert!(!kernel.markers.iter().any(|m| m == CHECKS_ENDED_LINE));
        assert!(alpha.markers[n - 1].starts_with(STAYS));
        assert_eq!(alpha.markers[n + 2], alpha_page::RECORDED);
        // The start that waits for the last page has the program's lines behind that, and somebody types into it. Nothing
        // else changes.
        let whole = with_its_program(scenario(&settings), typed_start::By::PACKAGE);
        assert_eq!(whole.markers[..n + 4], alpha.markers);
        assert_eq!(whole.markers[n + 4..], typed_start::ENDS);
        assert_eq!(whole.failures, alpha.failures);
        let typed = |one: &Scenario| one.picture.is_some_and(|looks| looks.typed_start.is_some());
        assert_eq!((typed(&whole), typed(&alpha)), (true, false));
        // The one that is left with the secure attention key has that way's two lines there, and is read on behind them.
        let left = taken_back(&settings);
        assert_eq!(left.markers[..n + 4], alpha.markers);
        assert_eq!(left.markers[n + 4..], typed_start::TAKEN_BACK);
        assert_eq!(left.failures, alpha.failures);
        let way = left.picture.and_then(|looks| looks.typed_start);
        assert_eq!(
            way.map(|by| by.leaving),
            Some(typed_start::Leaving::Attention)
        );
        assert_eq!([left.quiet, whole.quiet], [Some(NOTHING_FOLLOWS); 2]);
        assert_eq!(alpha.quiet, None);
        let looks = alpha
            .picture
            .expect("the alpha's screen is not the console's");
        assert_eq!(looks.during.last().map(|(line, _)| *line), Some(STAYS));
        // Each of the lines is one the boot must say, and they come in this order.
        let mut markers = alpha.markers.iter();
        for (line, _) in looks.during {
            assert!(markers.any(|m| m.starts_with(line)), "{line}");
        }
    }

    /// TASKS item 444: the start without a keyboard's controller has the package's machine but for that one device, waits
    /// for the line that the program isn't started right before the checks' last one, and types nothing.
    #[test]
    fn a_start_without_a_keyboard_lacks_that_device_and_waits_for_one_line_more() {
        let package = Settings::default().of_the_package();
        let silent = without_a_keyboard(&package);
        let device = ["-device", "i8042"].map(Argument::from);
        let (whole, less) = (machine(&package).unwrap(), machine(&silent).unwrap());
        let at = whole.windows(2).position(|pair| pair == device).unwrap();
        assert_eq!([&whole[..at], &whole[at + 2..]].concat(), less);
        assert!(!less.windows(2).any(|pair| pair == device));
        assert_eq!((has(&package).i8042, has(&silent).i8042), (true, false));

        let kept = kept_from_starting(&silent);
        let ordinary = scenario(&silent);
        let line = "intuence-kernel: alpha: typing program: not started, because a check that it rests on did not pass";
        let (last, before) = ordinary.markers.split_last().unwrap();
        assert_eq!(kept.markers[..before.len()], *before);
        assert_eq!(kept.markers[before.len()..], [line, last.as_str()]);
        // No line of the kernel's that any boot fails on is in it.
        assert!(!kept.failures.iter().any(|failure| line.contains(failure)));
        assert_eq!(kept.failures, ordinary.failures);
        assert!(
            kept.picture
                .is_some_and(|looks| looks.typed_start.is_none())
        );
        assert_eq!((kept.quiet, ordinary.quiet), (Some(NOTHING_FOLLOWS), None));
        // Its own lines are those of a machine without the controller, as our other boots have them.
        let none = "intuence-kernel: keyboard: not supported: no i8042 controller answered";
        assert!(kept.markers.iter().any(|marker| marker == none));
        assert!(
            !scenario(&package)
                .markers
                .iter()
                .any(|marker| marker == none)
        );
    }

    /// The screen with what `write` writes, drawn by the kernel's own code at QEMU's size.
    fn page(write: impl FnOnce(&mut Page) -> std::fmt::Result) -> Vec<u32> {
        let (width, height) = SIZE;
        let display = intuence_boot_info::Framebuffer {
            base: 0x1000,
            size: u64::from(width) * 4 * u64::from(height),
            virtual_base: 0,
            width,
            height,
            stride: width * 4,
            red_mask: 0x00FF_0000,
            green_mask: 0x0000_FF00,
            blue_mask: 0x0000_00FF,
        };
        struct Pixels(Vec<u32>);
        impl framekernel::fbconsole::PixelSink for Pixels {
            fn write32(&mut self, offset: usize, value: u32) {
                self.0[offset / 4] = value;
            }
        }
        let mut pixels = Pixels(vec![0; (width * height) as usize]);
        let screen = framekernel::fbconsole::Screen::new(&display).unwrap();
        let screen = screen.for_page(80, 25).unwrap();
        assert!(screen.blank(&mut pixels, 256, &mut || true));
        let mut page = Page::new();
        write(&mut page).unwrap();
        for (row, cells) in (0..).zip(page.cells()) {
            for (column, &byte) in (0..).zip(cells) {
                assert!(screen.put(&mut pixels, (column, row), byte, 256, &mut || true));
            }
        }
        pixels.0
    }

    fn image(pixels: &[u32]) -> screen::Image {
        dump(SIZE.0, SIZE.1, |x, y| pixels[(y * SIZE.0 + x) as usize])
    }

    /// A boot that has come to its check number `ended`, the speculation controls having failed.
    fn until(ended: usize) -> Tally {
        let mut tally = Tally::new();
        for &proof in &Proof::ALL[..ended] {
            tally.record(proof, proof != Proof::SpeculationControls);
        }
        tally
    }

    #[test]
    fn the_first_page_is_read_back_with_the_checks_it_had() {
        let whole = until(Proof::ALL.len());
        let software = known(Accel::Tcg, whole);
        for ended in [0, 1, 20, 60, Proof::ALL.len()] {
            let image = image(&page(|p| {
                alpha_page::write_first(p, until(ended), software)
            }));
            assert_eq!(check_first(&image, whole, software), Ok(ended));
            assert_eq!(shows_first::<20>(&image).is_ok(), ended >= 20, "{ended}");
        }
    }

    /// TASKS item 444: a check that had nothing to test where it should have had something, as the keyboard's on a machine
    /// without its controller, takes the notes from every row, and so does one that was not checked. One that was only
    /// not measured doesn't. The mark is the same for the three, so the page is held to what the verdict says of it: with
    /// notes where there may be none it is refused, and without them where they belong too.
    #[test]
    fn a_first_page_keeps_or_loses_its_notes_by_the_verdict() {
        let software = known(Accel::Tcg, until(Proof::ALL.len()));
        let with = |change: fn(&mut Tally)| {
            let mut tally = until(Proof::ALL.len());
            change(&mut tally);
            tally
        };
        let measured = with(|tally| tally.record_unmeasured(Proof::Keyboard));
        let checked = with(|tally| tally.record_unchecked(Proof::Keyboard));
        let empty = with(|tally| {
            for proof in [Proof::I8042, Proof::Keyboard] {
                tally.record(proof, Answer::NothingToTest(Why::Missing));
            }
        });
        let drawn = |tally| image(&page(|p| alpha_page::write_first(p, tally, software)));
        let noted = |tally| {
            let shown = rows(|p| alpha_page::write_first(p, tally, software)).unwrap();
            shown
                .iter()
                .any(|row| row.contains("is expected in this row"))
        };
        assert_eq!([measured, checked, empty].map(noted), [true, false, false]);
        let all = Proof::ALL.len();
        for tally in [measured, checked, empty] {
            assert_eq!(check_first(&drawn(tally), tally, software), Ok(all));
            assert_eq!(shows_first::<20>(&drawn(tally)), Ok(()));
        }
        // The same marks and the other answer: the page's notes are wrong then.
        for (shown, verdict) in [(measured, checked), (checked, measured)] {
            let problem = check_first(&drawn(shown), verdict, software).unwrap_err();
            assert!(problem.contains("is not what it must be"), "{problem}");
        }
    }

    /// A note that is missing, or beside another row, is another machine's page: each machine there is has its own.
    #[test]
    fn the_first_page_has_the_notes_of_its_machine() {
        let whole = until(Proof::ALL.len());
        let mut all = Tally::new();
        for &proof in Proof::ALL {
            all.record(proof, true);
        }
        let machines = [
            known(Accel::Tcg, whole),
            known(Accel::Kvm, whole),
            known(Accel::Kvm, all),
            Known::NOTHING,
        ];
        for (at, shown) in machines.into_iter().enumerate() {
            let image = image(&page(|p| alpha_page::write_first(p, until(40), shown)));
            for (other, known) in machines.into_iter().enumerate() {
                let judged = check_first(&image, whole, known);
                assert_eq!(judged.is_ok(), at == other, "{at}, {other}: {judged:?}");
            }
            // While the boot goes on, any machine's will do.
            assert_eq!(shows_first::<40>(&image), Ok(()));
        }
    }

    fn machine_of(settings: &Settings) -> Vec<Argument> {
        super::machine(settings).unwrap()
    }

    #[test]
    fn under_a_nameless_hypervisor_the_last_page_asks_for_a_report() {
        let kvm = Settings {
            accel: Accel::Kvm,
            ..Settings::default()
        };
        for (machine, cpu) in [
            (Settings::default(), "max,tcg-cpuid=off"),
            (kvm, "host,kvm=off"),
        ] {
            let package = machine.of_the_package();
            assert!(!is_unnamed(&package));
            assert_eq!(unnamed(&package).cpu, cpu);
            assert!(is_unnamed(&unnamed(&package)));
            // QEMU is given that processor, and with it the rest of the package's own machine.
            let (plain, nameless) = (machine_of(&package), machine_of(&unnamed(&package)));
            let differ: Vec<_> = plain
                .iter()
                .zip(&nameless)
                .filter(|(a, b)| a != b)
                .collect();
            assert_eq!(differ, [(&package.cpu.as_str().into(), &cpu.into())]);
            assert_eq!(plain.len(), nameless.len());
            let another = Settings {
                cpu: "qemu64,tcg-cpuid=off".into(),
                ..package
            };
            assert!(super::machine(&another).is_err());
        }
        let whole = until(Proof::ALL.len());
        let on = |known| rows(|p| alpha_page::write_last(p, whole, WORKED, known)).unwrap();
        let (unknown, software) = (on(Known::NOTHING), on(known(Accel::Tcg, whole)));
        assert_eq!(asks_for_a_report(&unknown), Ok(()));
        let problem = asks_for_a_report(&software).unwrap_err();
        assert!(problem.contains("expected here"), "{problem}");
        // Neither word is enough: a page that asks for nothing, and one that also calls the failure expected.
        assert!(asks_for_a_report(&unknown[4..]).is_err());
        let both = [unknown, vec!["  (expected here)".into()]].concat();
        assert!(asks_for_a_report(&both).is_err());
    }

    #[test]
    fn the_record_must_have_the_last_pages_result() {
        let serial = |failed: &str, results: &[&str]| {
            let verdict = format!(
                "intuence-kernel: boot verdict: degraded: some of {} proofs passed; failed: {failed}\n",
                Proof::ALL.len()
            );
            results.iter().fold(verdict, |log, result| {
                log + alpha_page::RECORDED + result + "\n"
            })
        };
        let (total, both) = (Proof::ALL.len(), "remapped I/O APIC, speculation controls");
        let one = format!(
            "{} of {total} checks passed. 1 FAILED, as expected here.",
            total - 1
        );
        let two = format!(
            "{} of {total} checks passed. 2 FAILED, as expected here.",
            total - 2
        );
        let report = format!(
            "{} of {total} checks passed. 1 FAILED. Please report it.",
            total - 1
        );
        let none = empty_checks::none_empty();
        let result = |failed: &str, accel| result(&serial(failed, &[]), accel, WORKED, &none);
        assert_eq!(result("speculation controls", Accel::Tcg), Ok(one.clone()));
        assert_eq!(result(both, Accel::Kvm), Ok(two.clone()));
        // With the software processor the filter's check does not fail.
        assert_ne!(result(both, Accel::Tcg), Ok(two));
        let page = [String::new(), format!("  RESULT: {one}"), "  Disk".into()];
        let log = |results: &[&str]| serial("speculation controls", results);
        assert_eq!(same_result(&log(&[&one]), &page), Ok(()));
        assert!(same_result(&log(&[&report]), &page).is_err());
        assert!(same_result(&log(&[]), &page).is_err());
        assert!(same_result(&log(&[&one, &one]), &page).is_err());
        let with_parts = log(&[&one]) + alpha_page::RECORDED_PARTS + "disk\n";
        assert!(same_result(&with_parts, &page).is_err());
        assert!(same_result(&log(&[&one]), &page[..1]).is_err());
    }

    /// TASKS item 429: the result of a record is read from its verdict here as the kernel has it. Where the keyboard alone
    /// was not checked, beside what is expected of the machine, it asks for a new start. With anything else beside it, and
    /// for the network card, it asks for a report. No such result is a good one.
    #[test]
    fn a_keyboard_not_checked_alone_asks_for_a_new_start() {
        use alpha_page::{AGAIN, RECORDED_AGAIN, RECORDED_UNCHECKED, REPORT};
        let total = Proof::ALL.len();
        let expected = "failed: speculation controls";
        for (count, lists, ends, unchecked, again) in [
            (
                2,
                format!("not checked: keyboard; {expected}"),
                AGAIN,
                1,
                true,
            ),
            (
                2,
                format!("not checked: network card; {expected}"),
                REPORT,
                1,
                false,
            ),
            (
                3,
                format!("not checked: network card, keyboard; {expected}"),
                REPORT,
                2,
                false,
            ),
            (
                3,
                format!("not measured: wait timing; not checked: keyboard; {expected}"),
                REPORT,
                1,
                false,
            ),
            (
                3,
                format!("not checked: keyboard; {expected}, wait timing"),
                REPORT,
                1,
                false,
            ),
        ] {
            let verdict = format!(
                "{BOOT_VERDICT}degraded: {} of {total} proofs passed; {lists}\n",
                total - count
            );
            let none = empty_checks::none_empty();
            let lines = record(&verdict, Accel::Tcg, WORKED, &none).expect(&lists);
            let result = recorded(&lines).expect(&lists);
            assert!(result.ends_with(ends), "{lists}: {result}");
            assert!(!alpha_page::is_good(result), "{lists}: {result}");
            let rows = lines.matches(RECORDED_UNCHECKED).count();
            assert_eq!(rows, unchecked, "{lists}: {lines}");
            assert_eq!(lines.contains(RECORDED_AGAIN), again, "{lists}: {lines}");
        }
        // Where another of the machine's parts did not work, that is to be reported.
        let verdict = format!(
            "{BOOT_VERDICT}degraded: {} of {total} proofs passed; not checked: keyboard; {expected}\n",
            total - 2
        );
        let found = Found {
            picture: Picture::Failed,
            ..WORKED
        };
        let none = empty_checks::none_empty();
        let result = result(&verdict, Accel::Tcg, found, &none).expect("a result");
        assert!(result.ends_with(REPORT), "{result}");
    }

    /// The whole boot of `boot-alpha` on QEMU's software processor as the kernel's own writers have it (TASKS item 430):
    /// its tally, its log and the image of its last page. `why` is IBPB's reason, whose true one is that it is missing.
    fn whole_boot(why: Why, known: Known) -> (Tally, String, screen::Image) {
        let mut tally = Tally::new();
        for &proof in Proof::ALL {
            let answer = match proof {
                Proof::SpeculationControls => Answer::Failed,
                Proof::Ibpb => Answer::NothingToTest(why),
                _ => Answer::Passed,
            };
            tally.record(proof, answer);
        }
        let mut log = format!("{}\n", empty_checks::LACKS);
        tally.write_verdict(&mut log).unwrap();
        alpha_page::write_recorded(&mut log, tally, WORKED, known).unwrap();
        let last = image(&page(|p| alpha_page::write_last(p, tally, WORKED, known)));
        (tally, log, last)
    }

    /// TASKS item 430: a boot whose checks had nothing to test is read back with each reason, by the machine's list and
    /// by the record. A wrong reason in the record passes the look at the last page while the boot runs, which has no
    /// list, and is found once the list is there.
    #[test]
    fn a_boot_with_nothing_to_test_is_read_back_with_its_reasons() {
        let software = known(Accel::Tcg, until(Proof::ALL.len()));
        let machine = has(&Settings::default().of_the_package());
        assert_eq!(machine, Machine::ALPHA);
        let (whole, log, last) = whole_boot(Why::Missing, software);
        let empty = empty_checks::check(&log, &machine).unwrap();
        for list in [Some(&empty), None] {
            assert_eq!(tally(&log, list), Ok(whole));
        }
        assert_eq!(shows_last(&last, &log), Ok(()));
        assert_eq!(check_last(&last, whole, software), Ok(()));
        let shown = screen::page_rows(&last).unwrap();
        // Its result takes two rows, and the record has it in one.
        assert_eq!(shown_result(&shown).unwrap().0.len(), 2);
        assert_eq!(same_result(&log, &shown), Ok(()));
        let more = [shown.clone(), shown.clone()].concat();
        assert!(same_result(&log, &more).is_err());
        assert_eq!(
            record(&log, Accel::Tcg, WORKED, &empty),
            Ok(log[log.find(alpha_page::RECORDED).unwrap()..].to_string())
        );
        // The first page has a dash for each, and says it of no other check.
        let first = |tally| image(&page(|p| alpha_page::write_first(p, tally, software)));
        let total = Proof::ALL.len();
        assert_eq!(check_first(&first(whole), whole, software), Ok(total));
        let problem = check_first(&first(whole), until(total), software).unwrap_err();
        assert!(
            problem.contains("had nothing to test, as expected, and the verdict that it passed"),
            "{problem}"
        );
        assert!(check_first(&first(until(total)), whole, software).is_err());

        // The control: IBPB's reason is another, in the record and on the page. The verdict is the same but for
        // its "degraded", so the machine's list accepts the names, and only the list's reason finds it.
        let (other, log, last) = whole_boot(Why::DidNotWork, software);
        assert_ne!(other, whole);
        assert_eq!(shows_last(&last, &log), Ok(()));
        let empty = empty_checks::check(&log, &machine).unwrap();
        assert_eq!(tally(&log, None), Ok(other));
        let by_the_list = tally(&log, Some(&empty)).unwrap();
        assert_eq!(by_the_list, whole);
        assert!(check_last(&last, by_the_list, software).is_err());
        let record = record(&log, Accel::Tcg, WORKED, &empty).unwrap();
        assert!(record.lines().any(|line| !log.contains(line)), "{record}");
    }

    /// TASKS item 430: a record that is wrong in one reason alone. The page and the result are right, so all that
    /// [`check`] asks of them passes, and only the record's reasons, held against the list's, are refused. The look at
    /// the last page refuses it too, but the boot goes on without that.
    #[test]
    fn a_record_that_alone_has_a_wrong_reason_is_refused() {
        let software = known(Accel::Tcg, until(Proof::ALL.len()));
        let machine = has(&Settings::default().of_the_package());
        let (whole, log, last) = whole_boot(Why::Missing, software);
        let right = "IBPB at each change of process (no such guard here)";
        assert_eq!(log.matches(right).count(), 1, "{log}");
        let wrong = log.replace(
            right,
            "IBPB at each change of process (something it needs did not work)",
        );
        let empty = empty_checks::check(&wrong, &machine).unwrap();
        assert_eq!(tally(&wrong, Some(&empty)), Ok(whole));
        assert_eq!(check_last(&last, whole, software), Ok(()));
        let shown = screen::page_rows(&last).unwrap();
        assert_eq!(same_result(&wrong, &shown), Ok(()));
        assert!(shows_last(&last, &wrong).is_err());
        assert_eq!(
            empty.has_the_reasons_of(&wrong),
            Err("the record's reason for IBPB at each change of process is not the one of this machine's list (TASKS item 430): did not work, and not missing".into())
        );
        assert_eq!(empty.has_the_reasons_of(&log), Ok(()));
    }

    /// Under a hypervisor that does not say who it is, the checks with nothing to test stay expected, and the failure is
    /// not (TASKS item 430). The page is accepted with the first mark, and refused with the second.
    #[test]
    fn a_nameless_machine_s_page_marks_only_what_had_nothing_to_test() {
        let (_, _, page) = whole_boot(Why::Missing, Known::NOTHING);
        let shown = screen::page_rows(&page).unwrap();
        let (_, result) = shown_result(&shown).unwrap();
        assert!(
            result.ends_with(" 1 FAILED, 1 had nothing to test (expected here). Please report it."),
            "{result}"
        );
        assert_eq!(asks_for_a_report(&shown), Ok(()));
        let change = |from: &str, to: &str| -> Vec<String> {
            let changed: Vec<String> = shown.iter().map(|row| row.replace(from, to)).collect();
            assert_ne!(changed, shown, "{from}");
            changed
        };
        for wrong in [
            change("1 FAILED,", "1 FAILED (expected here),"),
            change(
                "  FAILED: speculation controls",
                "  FAILED: speculation controls (expected here)",
            ),
            change("report it.", "read it."),
        ] {
            assert!(asks_for_a_report(&wrong).is_err(), "{wrong:?}");
        }
    }

    #[test]
    fn a_first_page_that_is_not_the_boots_fails() {
        let whole = until(Proof::ALL.len());
        let software = known(Accel::Tcg, whole);
        let judged = |pixels: &[u32]| check_first(&image(pixels), whole, software);
        let good = page(|p| alpha_page::write_first(p, until(40), software));
        assert_eq!(judged(&good), Ok(40));
        // One pixel of a letter, one beside the page's letters, and the console's bar.
        for at in [40 * 1280 + 60, 799 * 1280 + 1279] {
            let mut pixels = good.clone();
            pixels[at] ^= 1;
            assert!(judged(&pixels).is_err(), "{at}");
        }
        // A check that passed and is shown as failed, and the other way round.
        let of = |failed: &[Proof]| {
            let mut tally = Tally::new();
            for &proof in &Proof::ALL[..40] {
                tally.record(proof, !failed.contains(&proof));
            }
            page(|p| alpha_page::write_first(p, tally, software))
        };
        for failed in [&[Proof::Heap, Proof::SpeculationControls][..], &[]] {
            let problem = judged(&of(failed)).unwrap_err();
            assert!(problem.contains(", and the verdict that it "), "{problem}");
        }
        // A mark left out: of a check whose row goes on, the row is short; of one that failed, the marks after
        // it say the wrong thing.
        for missing in [Proof::FrameAllocator, Proof::SpeculationControls] {
            let mut tally = Tally::new();
            for &proof in Proof::ALL[..40].iter().filter(|&&p| p != missing) {
                tally.record(proof, proof != Proof::SpeculationControls);
            }
            let short = page(|p| alpha_page::write_first(p, tally, software));
            assert!(judged(&short).is_err(), "{missing:?}");
        }
        // A page that is drawn as far as a row's name, or the first of its marks: the row "Programs", of which
        // two checks and more had ended.
        let ground = good[good.len() - 1];
        let shown = rows(|p| alpha_page::write_first(p, until(40), software)).unwrap();
        let row = shown
            .iter()
            .position(|row| row.starts_with("  4 "))
            .unwrap();
        assert!(shown[row].ends_with(".."), "{}", shown[row]);
        for cells in [4, 22, 24] {
            let mut pixels = good.clone();
            for (at, pixel) in pixels.iter_mut().enumerate().skip(row * 32 * 1280) {
                if at % 1280 >= cells * 16 {
                    *pixel = ground;
                }
            }
            assert!(shows_first::<40>(&image(&pixels)).is_err(), "{cells}");
        }
        // The last page, a page without its first limit, and the console's own text.
        let last = page(|p| alpha_page::write_last(p, whole, WORKED, software));
        assert!(judged(&last).is_err());
        assert!(judged(&vec![0x000B_111A; good.len()]).is_err());
    }

    #[test]
    fn the_last_page_must_say_what_the_verdict_says() {
        let verdict = |failed: &str| {
            format!(
                "intuence-kernel: boot verdict: degraded: some of {} proofs passed; failed: {failed}\n",
                Proof::ALL.len()
            )
        };
        let shown_on =
            |tally, found, known| image(&page(|p| alpha_page::write_last(p, tally, found, known)));
        let software = known(Accel::Tcg, until(Proof::ALL.len()));
        let shown = |tally, found| shown_on(tally, found, software);
        let whole = until(Proof::ALL.len());
        let image = shown(whole, WORKED);
        assert_eq!(shows_last(&image, &verdict("speculation controls")), Ok(()));
        // Another verdict, one that names no check, and none at all.
        assert!(shows_last(&image, &verdict("speculation controls, NVMe (no storage)")).is_err());
        assert!(shows_last(&image, &verdict("gremlins")).is_err());
        assert!(shows_last(&image, "").is_err());
        // Another page for the same verdict: the row is named. Without its disk nothing is expected.
        let no_disk = Found {
            disk: Disk::None,
            ..WORKED
        };
        let problem = shows_last(&shown(whole, no_disk), &verdict("speculation controls"));
        let problem = problem.unwrap_err();
        let total = Proof::ALL.len();
        for (page, result) in [
            ("on the screen: ", "1 FAILED. Please report it."),
            ("expected:      ", "1 FAILED, as expected here."),
        ] {
            let passed = total - 1;
            let row = format!("{page}Some(\"  RESULT: {passed} of {total} checks passed. {result}");
            assert!(problem.contains(&row), "{problem}");
        }
        // Another machine's page, and one that does not know the machine: each names the failure in its own words.
        let kvm = known(Accel::Kvm, whole);
        let (on_kvm, unknown) = (
            shown_on(whole, WORKED, kvm),
            shown_on(whole, WORKED, Known::NOTHING),
        );
        assert_eq!(check_last(&image, whole, software), Ok(()));
        assert_eq!(check_last(&on_kvm, whole, kvm), Ok(()));
        for (page, machine) in [
            (&image, kvm),
            (&on_kvm, software),
            (&unknown, software),
            (&unknown, kvm),
        ] {
            assert!(check_last(page, whole, machine).is_err());
        }
        let verdict = verdict("speculation controls");
        for page in [&image, &on_kvm, &unknown] {
            assert_eq!(shows_last(page, &verdict), Ok(()));
        }
    }

    #[test]
    fn the_refused_boot_ends_at_the_loaders_refusal() {
        for (_, named) in REFUSED_PROCESSORS {
            let refused = refused(&Settings::default(), named);
            assert!(refused.picture.is_none());
            assert_eq!(
                refused.markers,
                [
                    LOADER_REFUSES.to_string(),
                    format!(" {named}"),
                    STOP_LOADER_BASELINE.to_string(),
                    LOADER_CLOSING[0].to_string(),
                    LOADER_CLOSING[1].to_string(),
                ]
            );
            assert_eq!(refused.quiet, Some(REFUSED_QUIET));
            // Every other boot fails on the loader's refusal; this one ends on it.
            assert!(!refused.failures.contains(&STOP_LOADER_BASELINE));
            assert!(
                boot_scenario(&Settings::default())
                    .failures
                    .contains(&STOP_LOADER_BASELINE)
            );
            for failure in [
                "intuence-boot: panic:",
                "intuence-boot: read ",
                "intuence-boot: exiting boot services",
                "intuence-kernel: ",
            ]
            .into_iter()
            .chain(FIRMWARE_AFTER)
            {
                assert!(refused.failures.contains(&failure), "{failure}");
            }
        }
        let reason = format!("{LOADER_REFUSES} AVX2; the kernel is not started\n");
        let closing = format!("{}\n{}\n", LOADER_CLOSING[0], LOADER_CLOSING[1]);
        let refusal = format!("{reason}{closing}");
        assert_eq!(refused_before_the_kernel(&refusal), Ok(()));
        assert_eq!(refused_before_the_kernel(&format!("{refusal}\n\n")), Ok(()));
        assert!(refused_before_the_kernel("BdsDxe: failed to start\n").is_err());
        for after in [
            "intuence-boot: read \\EFI\\INTUENCE\\KERNEL.VNBF (1 bytes)\n",
            "intuence-kernel: anything\n",
            // The firmware going on, as it did before TASKS item 373 (QA's report 8).
            "BdsDxe: failed to start Boot0001\n",
            "UEFI Interactive Shell v2.2\n",
            "Shell> \n",
            // Anything at all after the closing lines.
            // The loader's line when it goes back to the firmware (`ending::HAND_BACK`): no stay.
            "This start has stopped, for the reason above. The firmware's own lines follow.\n",
        ] {
            assert!(
                refused_before_the_kernel(&format!("{refusal}{after}")).is_err(),
                "{after}"
            );
        }
        // The control of check 1 (TASKS item 373): a refusal whose reason line was not written, with the closing lines
        // under the loader's earlier lines, fails; so do the closing lines out of order, or one of them alone.
        let no_reason = format!("intuence-boot: firmware EDK II, revision 0x00010000\n{closing}");
        assert!(refused_before_the_kernel(&no_reason).is_err());
        let between = format!("{reason}intuence-boot: something else\n{closing}");
        assert!(refused_before_the_kernel(&between).is_err());
        let swapped = format!("{reason}{}\n{}\n", LOADER_CLOSING[1], LOADER_CLOSING[0]);
        assert!(refused_before_the_kernel(&swapped).is_err());
        assert!(refused_before_the_kernel(&format!("{reason}{}\n", LOADER_CLOSING[0])).is_err());
    }

    /// The closing lines that the refused boots look for are the loader's own, as its source writes them (TASKS item 373),
    /// so a change of words in the loader fails here and not in a boot.
    #[test]
    fn the_closing_lines_are_the_loader_s() {
        let path = "boot/uefi/src/ending.rs";
        let source = std::fs::read_to_string(crate::repo_root().join(path)).expect(path);
        for line in LOADER_CLOSING {
            assert!(
                source.contains(&format!("    \"{line}\",\n")),
                "{path} does not have {line:?}"
            );
        }
        assert!(
            !LOADER_CLOSING
                .iter()
                .any(|line| line.contains(LOADER_BANNER))
        );
    }

    /// The hold's check: the refused boot's, once a reset is seen by a second start of the loader.
    #[test]
    fn a_hold_fails_on_a_second_start_of_the_loader() {
        let banner = format!("Intuence Operating System 0.1.0-dev{LOADER_BANNER}0)\n");
        let once = format!(
            "{banner}{LOADER_REFUSES} AVX2; the kernel is not started\n{}\n{}\n",
            LOADER_CLOSING[0], LOADER_CLOSING[1]
        );
        assert_eq!(once.matches(LOADER_BANNER).count(), 1);
        assert!(HOLD_QUIET > std::time::Duration::from_secs(5 * 60));
        assert!(REFUSED_QUIET < HOLD_QUIET);
        let twice = format!("{once}{once}");
        assert_eq!(twice.matches(LOADER_BANNER).count(), 2);
        // A second start puts its lines after the closing ones, which the refused boot's check refuses on its own.
        assert!(refused_before_the_kernel(&twice).is_err());
    }
}
