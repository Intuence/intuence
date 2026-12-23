//! What a boot under AMD's IOMMU must say of the numbers that a QEMU may choose (TASKS item 379; ADR-0007, A10).
//!
//! `boot-test` asks for the IOMMU's lines in their order, as for every other line. Up to QEMU 11.1.3 it also asked for
//! that version's own numbers in them. 11.2.0 reports others, which suit the kernel as well. So these are held here to
//! what the kernel needs of them, and to each other:
//!
//! - the two address widths are those of the IVinfo word printed beside them; the physical one is at most the 52 bits
//!   that a page-table entry holds, and reaches this machine's RAM;
//! - the extended features are the same in the register, in the firmware's table and in what the kernel uses, and allow
//!   the four levels of page tables that it builds;
//! - the address recorded for the blocked DMA is the one that the kernel had just unmapped. QEMU 11.1.3 recorded 0.
//!
//! Each of the three lines must be there once. What 11.2.0 still does not do, a record of a blocked interrupt, stays
//! one of the lines that the boot is asked for ("fault recorded: none").

use crate::Result;

const IVRS: &str = "intuence-kernel: IOMMU: IVRS revision ";
const FEATURES: &str = "intuence-kernel: IOMMU: unit 0: AMD-Vi capability revision ";
const BLOCKED: &str = "intuence-kernel: IOMMU: blocked DMA: IOVA ";

/// The most bits of a physical address that a page-table entry of the IOMMU holds.
const MOST_PHYSICAL_BITS: u32 = 52;
/// The levels of page tables that the kernel builds for each device (ADR-0007, A3).
const LEVELS: u32 = 4;
/// RAM that does not fit below 4 GiB lies above it, so the highest address is at most this much past the RAM's size.
const BELOW: u64 = 4 << 30;

/// The three lines of `serial`, the log of a kernel boot under AMD's IOMMU on a machine with `ram_mib` MiB of RAM.
pub(crate) fn check(serial: &str, ram_mib: u64) -> Result {
    widths(one(serial, IVRS)?, ram_mib)?;
    features(one(serial, FEATURES)?)?;
    blocked(one(serial, BLOCKED)?)
}

fn widths(line: &str, ram_mib: u64) -> Result {
    let info = hex(line, "IVinfo ", " (")?;
    let physical = decimal(line, "(EFR support true, ", "-bit physical and ")?;
    let guest = decimal(line, "-bit physical and ", "-bit virtual ")?;
    // AMD's specification 48882, Rev 3.11: PAsize is IVinfo's bits 14:8, and VAsize its bits 21:15.
    let said = ((info >> 8) & 0x7F, (info >> 15) & 0x7F);
    if said != (physical.into(), guest.into()) {
        return Err(format!(
            "{line:?}: IVinfo says {}-bit physical and {}-bit virtual addresses",
            said.0, said.1
        ));
    }
    if physical > MOST_PHYSICAL_BITS {
        return Err(format!(
            "{line:?}: a page-table entry holds {MOST_PHYSICAL_BITS} bits of an address at most"
        ));
    }
    if 1 << physical < (ram_mib << 20) + BELOW {
        return Err(format!(
            "{line:?}: {physical} bits do not reach all of {ram_mib} MiB of RAM"
        ));
    }
    Ok(())
}

fn features(line: &str) -> Result {
    let used = hex(line, "; EFR ", " (register ")?;
    let register = hex(line, " (register ", ", IVRS image ")?;
    let image = hex(line, ", IVRS image ", "): ")?;
    if (used, used) != (register, image) {
        return Err(format!(
            "{line:?}: the register, the firmware's table and what the kernel uses are not the same"
        ));
    }
    let levels = decimal(line, "INVALIDATE_IOMMU_ALL true, ", "-level host tables")?;
    if levels < LEVELS {
        return Err(format!("{line:?}: the kernel builds {LEVELS} levels"));
    }
    Ok(())
}

fn blocked(line: &str) -> Result {
    let unmapped = hex(line, ": IOVA ", " unmapped ")?;
    let recorded = hex(line, ", access at ", ", domain ")?;
    if recorded != unmapped {
        return Err(format!(
            "{line:?}: the recorded address is not the unmapped one"
        ));
    }
    Ok(())
}

/// The one line of `serial` that starts with `start`.
fn one<'a>(serial: &'a str, start: &str) -> Result<&'a str> {
    let mut lines = serial.lines().filter(|line| line.starts_with(start));
    match (lines.next(), lines.next()) {
        (Some(line), None) => Ok(line),
        (Some(_), Some(_)) => Err(format!("more than one line starts with {start:?}")),
        (None, _) => Err(format!("no line starts with {start:?}")),
    }
}

/// What `line` has between the first `before` and the next `after`.
fn between<'a>(line: &'a str, before: &str, after: &str) -> Result<&'a str> {
    line.split_once(before)
        .and_then(|(_, rest)| rest.split_once(after))
        .map(|(text, _)| text)
        .ok_or_else(|| format!("{line:?} has nothing between {before:?} and {after:?}"))
}

fn hex(line: &str, before: &str, after: &str) -> Result<u64> {
    let text = between(line, before, after)?;
    text.strip_prefix("0x")
        .and_then(|digits| u64::from_str_radix(digits, 16).ok())
        .ok_or_else(|| format!("{line:?}: {text:?} is no number in base 16"))
}

fn decimal(line: &str, before: &str, after: &str) -> Result<u32> {
    let text = between(line, before, after)?;
    text.parse()
        .map_err(|_| format!("{line:?}: {text:?} is no number"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The three lines as a boot with 2 processors printed them on QEMU 11.2.0 (run 50964487233, at 34b57176), with a
    /// line of another kind between them.
    const LOG: &str = "\
intuence-kernel: IOMMU: IVRS revision 1, IVinfo 0x203441 (EFR support true, 52-bit physical and 64-bit virtual addresses, pre-boot DMA protection false); 1 IOMMU(s) in 2 IVHD(s), 0 memory definition(s)
intuence-kernel: IOMMU: unit 0: AMD-Vi capability revision 0, IOTLB true, not-present entries cached true; EFR 0x28d5 (register 0x28d5, IVRS image 0x28d5): x2APIC true, guest APIC true, INVALIDATE_IOMMU_ALL true, 6-level host tables, performance counters false; EFR2 0x0: 512 interrupts per function
intuence-kernel: IOMMU: another line
intuence-kernel: IOMMU: blocked DMA: IOVA 0x40012000 unmapped (the translation cache invalidated page-selectively and the completion awaited), the same read completed with status type 0 code 0x0, and the page kept its canary true; fault recorded: DeviceID 0x0010, access at 0x40012000, domain 0, event 0x2 (a device's page fault: page not present); consistent true
";
    const RAM: u64 = 512;

    #[test]
    fn what_qemu_11_2_0_printed_is_taken() {
        assert_eq!(check(LOG, RAM), Ok(()));
    }

    /// The widths and features of QEMU 11.1.3 suit the kernel too. Its address of 0 is refused below.
    #[test]
    fn another_qemu_may_choose_other_numbers() {
        let widths = "0x203441 (EFR support true, 52-bit physical and 64-bit";
        assert_eq!(LOG.matches(widths).count(), 1);
        let other = LOG
            .replace(
                widths,
                "0x2801 (EFR support true, 40-bit physical and 0-bit",
            )
            .replace("0x28d5", "0x29d7");
        assert_eq!(check(&other, RAM), Ok(()));
    }

    #[test]
    fn each_planted_fault_is_refused_for_its_own_reason() {
        for (from, to, reason) in [
            ("52-bit", "48-bit", "IVinfo says 52-bit"),
            ("64-bit", "48-bit", "and 64-bit virtual"),
            (
                "0x203441 (EFR support true, 52-bit",
                "0x203541 (EFR support true, 53-bit",
                "holds 52 bits",
            ),
            (
                "0x203441 (EFR support true, 52-bit",
                "0x202041 (EFR support true, 32-bit",
                "do not reach",
            ),
            ("EFR support true", "EFR support false", "has nothing"),
            ("EFR 0x28d5", "EFR 0x28d1", "not the same"),
            ("register 0x28d5", "register 0x28d1", "not the same"),
            ("image 0x28d5", "image 0x28d1", "not the same"),
            ("image 0x28d5", "image none", "no number in base 16"),
            ("6-level", "3-level", "builds 4 levels"),
            ("access at 0x40012000", "access at 0x0", "not the unmapped"),
            (
                "access at 0x40012000",
                "access at 0x40013000",
                "not the unmapped",
            ),
        ] {
            assert_eq!(LOG.matches(from).count(), 1, "{from}");
            let refused = check(&LOG.replace(from, to), RAM).unwrap_err();
            assert!(refused.contains(reason), "{from}, {to}: {refused}");
        }
    }

    #[test]
    fn each_line_is_there_once() {
        for start in [IVRS, FEATURES, BLOCKED] {
            let line = one(LOG, start).unwrap();
            let without = LOG.replace(line, "");
            let refused = check(&without, RAM).unwrap_err();
            assert_eq!(refused, format!("no line starts with {start:?}"));
            let twice = format!("{LOG}{line}\n");
            let refused = check(&twice, RAM).unwrap_err();
            assert_eq!(refused, format!("more than one line starts with {start:?}"));
        }
    }
}
