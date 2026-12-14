use super::*;

/// TASKS item 261's entry as it stood at `main` `48a04c1c` (TASKS.md lines 1438 to 1444), kept here
/// since the records sweep that followed TASKS item 349's records corrected the entry itself. Its
/// last line says "Not on `main`." of work whose commit `061cc671` was on `main`.
const ITEM_261_AT_48A04C1C: &str = r#"261. **The IOMMU's check asks for a network card that a machine need not have (ADR-0013 R6; found by TASKS item 255's controls C255-26 and C255-27). Numbered by the coordinating session on 2026-12-03; lane A.**
    - **What is wrong:** the check "IOMMU proofs through NVMe" counts the interrupt entries of the NVMe controller and of the virtio network card together, and expects exactly two of the card's (`framekernel/src/storage.rs`, `routes.len() == nvme_routes + 2`). On a machine with an NVMe disk and no virtio network card it fails, and the verdict is "degraded", though nothing is wrong. R6 says that a machine with nothing to test says so and passes.
    - **What to do:** expect the card's two entries when its driver programmed them, and none when there is no such card. A card that is there and whose entries are missing must still fail. The line says which of the two it was.
    - **Tests:** a boot without a network card and one with a card of another kind, both with a whole verdict for this check; and a control that takes one of the card's entries away, which must fail.
    - **Why now:** the first real machine will have no virtio card. The alpha's virtual machine always has one, so no tester meets this.
    - **Moved before the alpha** on 2026-12-11 by the Founder session under owner item 440: QA cannot pass while its test E2 fails. Lane A builds it first, then item 264.
    - **2026-12-11: built** by lane A on `claude/lane-a-t261`, from `main` at `2d89ec5a`: the code at `061cc671`, its controls, QA's E2 and the gates. The entry under "Task contracts" holds them. Not on `main`. **No person has reviewed it.**"#;

/// `TASKS.md` with these blocks as "## Next, in order", and a Closed table naming these items.
fn tasks(blocks: &[&str], closed: &[u32]) -> String {
    let mut text = String::from("# Engineering backlog\n\n## Next, in order\n\n");
    for block in blocks {
        text.push_str(block);
        text.push_str("\n\n");
    }
    text.push_str("## Closed items\n\n| Item | Closed | Where |\n|---|---|---|\n");
    for item in closed {
        text.push_str(&format!("| {item} | completed | PR 1 |\n"));
    }
    text
}

fn commit(id: &str, subject: &str, paths: &[&str]) -> Commit {
    Commit {
        id: id.to_string(),
        subject: subject.to_string(),
        paths: paths.iter().map(|path| path.to_string()).collect(),
    }
}

/// What `judge` finds of these blocks, with these items closed and this history.
fn judged(blocks: &[&str], closed: &[u32], history: &[Commit]) -> (Vec<String>, usize) {
    judge(
        &tasks(blocks, closed),
        &closed.iter().copied().collect(),
        history,
    )
    .unwrap()
}

/// 261's code, on `main`.
fn code_261() -> Vec<Commit> {
    vec![commit(
        "061cc6710000",
        "TASKS item 261: the IOMMU's check expects the card's entries only when its driver programmed them",
        &["framekernel/src/storage.rs"],
    )]
}

/// A claim is the words whatever follows them, unless what follows is on the closed list of
/// descriptions (the Founder session's ruling of 2026-12-14): today only " while", for TASKS item
/// 359's title.
#[test]
fn a_claim_is_not_on_main_or_not_landed_in_any_case_outside_quotes() {
    for line in [
        "The entry under \"Task contracts\" holds them. Not on `main`. **No person has reviewed it.**",
        "not on `main`",
        "Not landed yet.",
        "…; not landed.",
        "…and is not landed.",
        "NOT LANDED",
        "160. **The stages, numbered on 2026-11-28; built; not landed. The stages run in order.**",
        "    - **Not landed** while its review waits",
        // The forms the item list has used, each a claim: what follows does not make it one less.
        "built by lane A; not landed, not pushed, not yet reviewed",
        "built by lane A, not landed and not pushed",
        "Not landed: it lands with TASKS item 52",
        "Not landed on `main`.",
        "(not on `main` yet)",
        "not landed until the second piece, which is",
    ] {
        assert!(claims(line), "{line}");
    }
    for line in [
        // TASKS item 359's own words, which quote the claims, and its title, which describes them.
        "six open items' entries said \"Not on `main`\" or \"Not landed yet\" while their code was on `main`",
        "359. **The provenance gate fails when an open item's entry says its work is not on `main` while that work is (low).**",
        "the sentence \"it is not landed.\" is a quotation",
        "Landed on `main` on 2026-12-12",
        "not on main",
        "cannot landed",
        "knot landed",
    ] {
        assert!(!claims(line), "{line}");
    }
}

/// The Founder session's four controls, each an open item whose code is on `main`: "not landed,
/// not pushed", "not landed and not pushed", "not landed: it lands with …" and "Not landed on
/// `main`." are each refused, by their line.
#[test]
fn each_form_the_entries_use_is_refused_while_the_code_is_on_main() {
    for status in [
        "built by lane A; not landed, not pushed, not yet reviewed.",
        "built by lane A, not landed and not pushed.",
        "Not landed: it lands with TASKS item 52.",
        "Not landed on `main`.",
    ] {
        let block = format!("261. **A check.**\n    - **2026-12-11: built** by lane A. {status}");
        let (problems, standing) = judged(&[&block], &[], &code_261());
        assert_eq!((problems.len(), standing), (1, 1), "{status}: {problems:?}");
        assert!(
            problems[0].contains("(TASKS.md:6)"),
            "{status}: {problems:?}"
        );
    }
}

#[test]
fn a_landing_is_a_bullet_whose_bold_words_say_landed_and_not_not() {
    for line in [
        "    - **Landed** on `main` on 2026-12-12: PR 393",
        "    - **The first piece landed** on `main` on 2026-12-12",
        "    - **The first step landed on 2026-12-14:** PR 470",
        "- **2026-12-14: landed** by the Founder session",
    ] {
        assert!(is_landing(line), "{line}");
    }
    for line in [
        "    - **Still not landed:** the second piece",
        "    - **2026-12-11: built** by lane A. Not on `main`.",
        "    - **Merged** with `land/batch-30` at `1b919dc2`, to land with item 327",
        "    Landed on `main` on 2026-12-12",
        "    - It landed on `main`, the **first piece** only",
        "    - **Landed",
    ] {
        assert!(!is_landing(line), "{line}");
    }
}

/// C1, the entry's control: TASKS item 261's entry at `48a04c1c` is refused while 261's code is on
/// `main`, by its line; with a Landed line after its claim it passes; and so it does when the
/// commits naming 261 change records alone.
#[test]
fn item_261_at_48a04c1c_is_refused_while_its_code_is_on_main() {
    let (problems, standing) = judged(&[ITEM_261_AT_48A04C1C], &[], &code_261());
    assert_eq!(standing, 1);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].starts_with(
            "TASKS item 261's entry says its work is not on `main` (TASKS.md:11), and its work is on `main`: 061cc671 (framekernel/src/storage.rs)"
        ),
        "{problems:?}"
    );
    let landed = format!(
        "{ITEM_261_AT_48A04C1C}\n    - **Landed** on `main` on 2026-12-14: PR 1, merge `11111111`."
    );
    assert_eq!(judged(&[&landed], &[], &code_261()), (Vec::new(), 0));
    for records in [
        "docs/engineering/TASKS.md",
        "PROGRESS.md",
        "assets/badges/requirements-done.svg",
    ] {
        let history = [commit("aaaaaaaa", "Records: TASKS item 261", &[records])];
        assert_eq!(
            judged(&[ITEM_261_AT_48A04C1C], &[], &history),
            (Vec::new(), 1),
            "{records}"
        );
    }
    // A commit that names another item is none of 261's.
    let other = [commit(
        "bbbbbbbb",
        "TASKS item 262: a form",
        &["framekernel/src/storage.rs"],
    )];
    assert_eq!(
        judged(&[ITEM_261_AT_48A04C1C], &[], &other),
        (Vec::new(), 1)
    );
}

/// C2: TASKS item 359's own entry quotes both claims, and its title describes the state in a
/// longer sentence: neither is a claim. A title that states it ("…; not landed.") is one, and with
/// no landing after it, while the item's code is on `main`, it is refused. A claim that ends its
/// sentence in a bullet is one still.
#[test]
fn a_title_is_read_and_a_claim_ends_its_sentence() {
    let quoting = "359. **The provenance gate fails when an open item's entry says its work is not on `main` while that work is.**\n    - **What was seen.** On 2026-12-14, six open items' entries said \"Not on `main`\" or \"Not landed yet\" while their code was on `main`.\n    - **What.** It fails when an item's entry says \"Not on `main`\" or \"Not landed yet\" while a commit names the item.";
    let history = [commit(
        "cccccccc",
        "TASKS item 359: the check",
        &["developer-tools/xtask/src/provenance/landed.rs"],
    )];
    assert_eq!(judged(&[quoting], &[], &history), (Vec::new(), 0));
    let stated = "261. **A check; numbered 2026-12-03; built; not landed.**\n    - **What is wrong:** the check.";
    let (problems, standing) = judged(&[stated], &[], &code_261());
    assert_eq!((problems.len(), standing), (1, 1), "{problems:?}");
    assert!(problems[0].contains("(TASKS.md:5)"), "{problems:?}");
    let landed = format!("{stated}\n    - **The first step landed on 2026-12-14:** PR 1.");
    assert_eq!(judged(&[&landed], &[], &code_261()), (Vec::new(), 0));
    let status = format!("{quoting}\n    - **2026-12-14: built** by lane C. Not on `main`.");
    let (problems, standing) = judged(&[&status], &[], &history);
    assert_eq!((problems.len(), standing), (1, 1), "{problems:?}");
    assert!(problems[0].contains("(TASKS.md:8)"), "{problems:?}");
}

/// C3 and C5: "Not landed yet." and a lower-case "not landed." are claims; with no landing, each is
/// refused while the item's code is on `main`.
#[test]
fn not_landed_in_any_case_is_a_claim() {
    for status in ["Not landed yet.", "The code is at `061cc671`; not landed."] {
        let block = format!("261. **A check.**\n    - **2026-12-11: built** by lane A. {status}");
        let (problems, standing) = judged(&[&block], &[], &code_261());
        assert_eq!((problems.len(), standing), (1, 1), "{status}: {problems:?}");
    }
}

/// C4: a claim after an earlier landing, a second piece built, stands.
#[test]
fn a_claim_after_an_earlier_landing_stands() {
    let block = "261. **A check.**\n    - **The first piece landed** on `main` on 2026-12-12.\n    - **2026-12-13: the second piece built** by lane A. Not on `main`.";
    let (problems, standing) = judged(&[block], &[], &code_261());
    assert_eq!((problems.len(), standing), (1, 1), "{problems:?}");
}

/// The Founder session's second addition: "**Still not landed:**" leaves the claim standing, and
/// "**The first step landed on …**" cancels it.
#[test]
fn a_bullet_that_says_not_landed_cancels_nothing() {
    let still = format!("{ITEM_261_AT_48A04C1C}\n    - **Still not landed:** the second piece.");
    let (problems, standing) = judged(&[&still], &[], &code_261());
    assert_eq!((problems.len(), standing), (1, 1), "{problems:?}");
    let step =
        format!("{ITEM_261_AT_48A04C1C}\n    - **The first step landed on 2026-12-14:** PR 1.");
    assert_eq!(judged(&[&step], &[], &code_261()), (Vec::new(), 0));
}

/// The third addition: a closed item is not judged; its Closed row is its landing.
#[test]
fn a_closed_item_is_not_judged() {
    assert_eq!(
        judged(&[ITEM_261_AT_48A04C1C], &[261], &code_261()),
        (Vec::new(), 0)
    );
}

/// A claim whose item has no work on `main` is counted and not refused.
#[test]
fn a_claim_with_nothing_on_main_is_counted() {
    assert_eq!(judged(&[ITEM_261_AT_48A04C1C], &[], &[]), (Vec::new(), 1));
}

#[test]
fn the_line_counts_in_words_that_agree() {
    assert_eq!(
        line(0),
        "xtask: provenance gate: 0 open items' entries say their work is not on `main`, and none of it is there (TASKS item 359)"
    );
    assert_eq!(
        line(1),
        "xtask: provenance gate: 1 open item's entry says its work is not on `main`, and none of it is there (TASKS item 359)"
    );
}

#[test]
fn an_item_list_that_cannot_be_read_fails() {
    let twice = "## Next, in order\n\n7. **One.**\n7. **Two.**\n";
    assert!(judge(twice, &BTreeSet::new(), &[]).is_err());
    assert!(judge("no list here", &BTreeSet::new(), &[]).is_err());
}
