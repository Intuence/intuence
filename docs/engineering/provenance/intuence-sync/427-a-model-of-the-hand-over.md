# TASKS item 427: a Loom model of the screen's hand-over

- **Files:** `framekernel/frame/sync/src/models.rs`: the model `handover_the_key_ends_the_loan_whenever_it_comes`, with
  `KeyboardCore`, `Lent` and `Lender`; `framekernel/frame/sync/src/lib.rs`: two files of the Framekernel library compiled in for the
  models alone
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-25
- **Applicable specifications:** none
- **Architecture decision:** ADR-0022's Amendment 2, and its dated note of this item
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the whole draft before the run, 2026-12-25. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** `cargo xtask loom`, which runs the model and its four controls. Each control changes one place, and the model
  must fail with the words that are listed for it
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The model has three threads: a lender that opens a loan of the screen and asks its last question, the three keys, and the keyboard's
thread that then takes the screen back. It runs `framekernel/src/handover.rs` and `framekernel/src/keyboard/screen.rs` themselves,
compiled in as the run queue is. The loan's word and the process's flag have the weakest order there is, so what orders them is the
lock of the core.

It holds that the loan ends whenever the keys come, that the process is flagged, and that a lender that finds its loan over says that
the keys ended it. Writing it showed that a first draft could answer that somebody else had: that draft asked for the flag alone, and
the keyboard's thread could have closed the loan and not yet set it. The lender now asks for the record and the flag in one hold of the
lock. That draft was on no branch.

**Not shown: what the model leaves out.** The head of `models.rs` names it: every other end of the loan, a step that fails, the steps
before the loan opens, and the screen's way back to the console. The host tests go through those.

**Not shown: orders with more than three preemptions.** The model's ordinary search, which `cargo xtask loom` makes, allows at most three
preemptions, and an execution stops branching once a thread has spun more than four times. It ended after 17,721 executions. The larger
search (`INTUENCE_LOOM_DEEP`) has no limit on the preemptions and the same one on the spinning. It was tried once, on 2026-12-25 on the
development Mac, and stopped after 1,800 s, of which 34 s went into the build. It had found no fault by then and hadn't come to its end.
So it shows nothing about the orders that it hadn't reached, and nobody knows how many those are.

**A limit of the controls:** three of the four change the model's own copy of `kbd::is_escaped` and of `display::bring_back`, which are
in `models.rs`. That the kernel's two do the same rests on reading them. The coordinating session and the Chief Security Architect's, two
AI sessions, read them on 2026-12-25.

Nothing of the crate as it ships has changed.
