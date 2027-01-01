//! `cargo xtask check`'s gate on names that only listed files may use, each with its reason
//! (task S4-2; the independent review of 2026-11-13, findings K5 and K12). It is held like the
//! `unsafe` list (`unsafety`): a name in a file off its list fails, and so does a listed file that
//! no longer uses it, so that the list stays what the tree does.
//!
//! - **The proof-process constructors** (ADR-0011 Amendment 2, L8). `Process::proof`,
//!   `Process::proof_child_of` and `Process::proof_paid_by` make a process whose system calls are judged by a range its
//!   creator names (ADR-0005 A6), not pinned per call. L8 keeps that for the kernel's own boot
//!   proofs; every program is launched pinned (`launch::load_program`). Without a gate the rule
//!   would rest on which constructor a later task picks.
//! - **The framework's raw write into a process's page** (task S4-2; the review of 2026-11-13,
//!   finding K1). `UserSpace::write_frame` writes through the kernel's direct map into any frame
//!   a space maps, `system.core`'s shared frames among them. The kernel's way in is
//!   `Process::write_page`, which refuses those. Only the wrapper's file, and proofs that hold a
//!   bare space and no process, may name `write_frame`, until a rule in the framework holds it
//!   (TASKS item 51).
//! - **The private call numbers in ring 3** (CLAUDE.md §42; ADR-0011 L3 and N13). A program
//!   reaches the kernel through `system.core`'s imports and names no call number. `intuence_abi`
//!   has a public `syscall` module of the numbers, for the kernel and for proofs. A ring-3 file
//!   may name it only if it is listed here.
//!
//! - **The framework's thread exit in the kernel** (TASKS item 79; its review's T79-2).
//!   `cpu::thread_exit` ends the running thread without counting it as ending. A kernel thread
//!   ends through `sched::finish`, which counts it first and then raises its done-signal, so that
//!   a settle made by a thread that saw the signal waits until this one has left its processor.
//!   A worker that raised its flag and then called `cpu::thread_exit` would reopen the window
//!   the item closed. Only `sched.rs`, which defines `finish`, may name it. The kernel's own
//!   `thread_exit` system call (`syscall.rs`'s method of that name) is not the framework's, and
//!   is not matched: only `cpu::thread_exit` as a path or in a `use … cpu::{…}` group is.
//! - **Names that nothing else has** ([`IDENTIFIERS`]): those that give a process the screen, the
//!   keyboard or the right to launch, or write into the core's record of the screen's loan, those that make
//!   an object of a verified image, map one, or enter a page of one, the one that takes a person's keys out
//!   as bytes, and the one that sets the mark that a person may have typed into a program.
//! - **The keyboard's files** ([`keys`]; TASKS item 420). No stop is written there whose message could
//!   carry a value, and the keyboard's boot check is called in one place, before the verdict.
//!
//! It reads tokens (`lex`), so a name in a comment or a string does not count. It is the
//! source-level form of two rules whose run-time form is the per-call pin; it shows nothing
//! about what a program does once built.

use std::collections::BTreeMap;
use std::path::Path;

use crate::lex::{self, Kind, Token};
use crate::{Result, collect_files, repo_root};

/// The rule for the keyboard's files. Its other half is for the list of kernel stops, which calls it from here.
#[path = "kernel_stops_keys.rs"]
pub(crate) mod keys;

/// Where the proof-process constructors may be named: the kernel's own source.
const KERNEL: &str = "framekernel/src";

/// The files that may name `Process::proof`, `Process::proof_child_of` or `Process::proof_paid_by`,
/// and why.
const PROOF_PROCESS_FILES: &[(&str, &str)] = &[
    (
        "framekernel/src/process.rs",
        "defines them: `proof_child_of` is `proof` with its creator's principal, and `proof_paid_by` is that paid out of its creator's purse",
    ),
    (
        "framekernel/src/aspace.rs",
        "the address-space proofs run a hand-made program in a process of their own",
    ),
    (
        "framekernel/src/user.rs",
        "the ring-3 isolation proof runs hand-made instructions",
    ),
    (
        "framekernel/src/classes_proof.rs",
        "the classes proof's Refuse case asks a process that never runs for a class above its ceiling",
    ),
    (
        "framekernel/src/ipc_proof.rs",
        "the IPC, objects, launch and identity proofs run the assembly script interpreter, and make creators that never run; a scripted process can be one that its creator pays for and fills",
    ),
    (
        "framekernel/src/ipc_proof/memory_objects.rs",
        "the memory-object proofs run the assembly script interpreter",
    ),
    (
        "framekernel/src/ipc_proof/ready.rs",
        "the kernel's end of a channel to a program of the display proof's or the sealed-image proof's is a process that never runs, and so is one that the display's first holder pays for and tries to map the display into",
    ),
    (
        "framekernel/src/ipc_proof/sealed_image.rs",
        "the owner of the sealed-image proof's ordinary memory object, which never runs",
    ),
    (
        "framekernel/src/ipc_proof/directory.rs",
        "the directory proof's launcher, directory, service and client are assembly proof programs",
    ),
    (
        "framekernel/src/ipc_proof/core_pin.rs",
        "the creator of the pinned processes, which never runs, and the proof process that keeps its range (L8)",
    ),
    (
        "framekernel/src/program_proof.rs",
        "the creator of the first program's launches, which never runs",
    ),
    (
        "framekernel/src/examples_proof.rs",
        "the creator of the example programs' launches, which never runs",
    ),
    (
        "framekernel/src/frame_proof.rs",
        "the creator of the first-frame program's launches, which never runs",
    ),
    (
        "framekernel/src/keyboard_proof.rs",
        "the creator of the typed-keys program's launches, and the processes it is refused for, which never run",
    ),
    (
        "framekernel/src/first_file/run.rs",
        "the creator of the Loader Service's launches, which never runs",
    ),
    (
        "framekernel/src/ipc_proof/kernel_bound.rs",
        "the kernel-wide bound's creator and holder, which never run, and a process made only to be paid for and dropped, and three that pay for one another",
    ),
];

/// The kernel files that may name `write_frame`, the framework's raw write into a page, and why.
const RAW_WRITE_FILES: &[(&str, &str)] = &[
    (
        "framekernel/src/process.rs",
        "`Process::write_page`, the kernel's one way into a process's pages, calls it after refusing a frame of `system.core`",
    ),
    (
        "framekernel/src/aspace.rs",
        "the address-space proofs hold a bare `UserSpace` and no process, and write into a page while a thread of it runs; none of their spaces maps `system.core`",
    ),
];

/// The ring-3 files that may name `intuence_abi::syscall`, and why.
const CALL_NUMBER_FILES: &[(&str, &str)] = &[(
    "tests/kernel/pin-program/src/calls.rs",
    "the pin proof's interpreter maps a script's call number to the import of that call; the numbers are this program's on purpose, and the proof's scripts are written in them",
)];

/// The kernel files that may name the framework's `cpu::thread_exit`, and why.
const THREAD_EXIT_FILES: &[(&str, &str)] = &[(
    "framekernel/src/sched.rs",
    "`sched::finish`, every kernel thread's end, counts the thread as ending before its signal and then calls it (TASKS item 79)",
)];

/// An identifier that nothing else in the kernel has, so that it counts wherever it stands.
struct Identifier {
    name: &'static str,
    /// What it does, for the message.
    does: &'static str,
    /// The kernel files that may name it, and why.
    files: &'static [(&'static str, &'static str)],
}

/// The file that serves the first touch of a page of a sealed image.
const SERVES_TOUCHES: &str = "framekernel/src/sealed.rs";

/// The file with what the package's kernel does behind its checks: it starts the program that a person types into, and no
/// other kernel has it (TASKS item 444).
const AFTER_THE_CHECKS: &str = "framekernel/src/first_file/run/typing.rs";

/// The host tests of the core's record of the screen's loan, and those of the screen's hand-over.
const SCREEN_TESTS: &str = "framekernel/src/keyboard/screen/tests.rs";
const HANDOVER_TESTS: &str = "framekernel/src/handover/tests.rs";

/// The identifiers that only listed kernel files may use.
///
/// - **The display's two** (ADR-0021 G1, G2, G4; TASKS item 239). A program that has the display sees
///   and draws the whole of it, so nobody but a boot proof is lent it until the compositor's threat model
///   names a holder. Whoever maps it says whether it is still lent to that process, so one file does,
///   with the loan it has.
/// - **The sealed images' five** (ADR-0005 K5, K6; TASKS item 244). Besides a boot proof, only a program that
///   a launch names the verified file for has an object of one: the Loader Service (TASKS item 247). The
///   image checked
///   against another list of hashes is that proof's alone. `memory_map` asks the Code Integrity Table
///   before it maps one, and the first touch compares a page before it is marked right or entered, so
///   each of those is one file's.
/// - **The keyboard's three** (ADR-0022 I1, I2, I5; TASKS item 289): who is lent every key typed, and
///   who writes a key into its core.
/// - **The seven of the screen's record** (ADR-0022 I4, Amendment 2; TASKS item 427). The keyboard's core
///   keeps whose loan of the screen is on and what ended it first, and a process's flag is set from that
///   alone. So the record goes in and out where the display is lent and taken back, and nowhere else; a
///   program's end is told where its last thread is counted out; and nobody asks who came first but the
///   boot proofs that judge a program by it. The host tests of the core stand on the lists too.
/// - **The two that the keyboard's proof asks for alone** (ADR-0013 Amendment 7; ADR-0022 I2; TASKS item 429):
///   when the last loan of the screen ended, and how many keys an end had left behind. Both say something of
///   when somebody typed, or that they did.
/// - **The mark's one** (ADR-0021 Amendment 2, P6; TASKS item 420): from it on, a stop's report leaves out what
///   can be a person's text. It is set where a program is about to be lent the screen and the keyboard for a
///   person to type into, and nowhere else. Nothing clears it.
/// - **The right to launch** (ADR-0005 K1; TASKS item 246). A process that has it can make and start others.
///   No system call gives it, and what a program makes never has it. So the kernel gives it by this one
///   name, to the boot proof's own launcher and to the Loader Service (TASKS item 247).
/// - **The right to the keyboard** (ADR-0022 I1; TASKS item 246). It is given where the keyboard is lent and
///   nowhere else, so no other launch can give it by limits that somebody copied.
const IDENTIFIERS: &[Identifier] = &[
    Identifier {
        name: "lend_display",
        does: "gives a process the whole screen (ADR-0021 G2, G4)",
        files: &[
            (
                "framekernel/src/display.rs",
                "defines it, and describes who may be lent the display",
            ),
            (
                "framekernel/src/ipc_proof/display.rs",
                "the display proof lends it to its own programs, one after another",
            ),
            (
                "framekernel/src/ipc_proof/display/unreached.rs",
                "the panic boot's part on the display's way back, in no other build, asks that it be refused",
            ),
            (
                "framekernel/src/frame_proof.rs",
                "the first-frame proof lends it to the carried program that draws on it",
            ),
            (
                "framekernel/src/keyboard_proof.rs",
                "the keyboard proof lends it to the carried program it lends the keyboard, and to a process it refuses the keyboard",
            ),
            (
                "framekernel/src/keyboard_proof/typed.rs",
                "the typed build's part of the keyboard proof asks that it be refused to a process the secure attention key escaped from",
            ),
            (
                AFTER_THE_CHECKS,
                "the package's kernel lends it to the one program that a person types into, once its checks have ended (TASKS item 444)",
            ),
        ],
    },
    Identifier {
        name: "map_display",
        does: "puts the screen into a process's space whoever has it (ADR-0021 G1)",
        files: &[(
            "framekernel/src/memory_object.rs",
            "`memory_map` of the display's object, which asks whether its loan is open",
        )],
    },
    Identifier {
        name: "of_sealed_image",
        does: "makes a memory object of a verified image (ADR-0005 K5)",
        files: &[
            ("framekernel/src/memory_object.rs", "defines it"),
            (
                "framekernel/src/launch.rs",
                "gives the verified file to the one program that a launch names it for, the Loader Service (TASKS item 247)",
            ),
            (
                "framekernel/src/ipc_proof/sealed_image.rs",
                "the sealed-image proof gives one to its own programs",
            ),
        ],
    },
    Identifier {
        name: "with_page_hashes",
        does: "makes an image that is checked against a list of hashes its caller names (ADR-0005 K6)",
        files: &[
            // It passes on the image's own root and changes one hash. If the call ever passes another root, it
            // goes to the Chief Security Architect again (TASKS item 248).
            (
                "framekernel/src/first_file/run/refused.rs",
                "one image for the check \"program from its file\", in no tester's kernel: the hash of the page with the program's first instruction is not that page's",
            ),
            (
                "framekernel/src/ipc_proof/sealed_image.rs",
                "the sealed-image proof's images: one of which no page was compared, the same under a root that is not in the table, and one whose pages are not what their hashes say",
            ),
        ],
    },
    Identifier {
        name: "map_sealed",
        does: "maps a verified image, executable if its caller says so (ADR-0005 K5, K6)",
        files: &[(
            "framekernel/src/memory_object.rs",
            "`memory_map` of an image's object, which asks the rules and with them the Code Integrity Table",
        )],
    },
    Identifier {
        name: "enter_sealed",
        does: "enters a page of a verified image (ADR-0005 K6)",
        files: &[(
            SERVES_TOUCHES,
            "the first touch of the page, once it was compared with its hash",
        )],
    },
    Identifier {
        name: "mark_right",
        does: "says that a page of a verified image is what its hash says (ADR-0005 K6)",
        files: &[(
            SERVES_TOUCHES,
            "the first touch of the page, which compared it",
        )],
    },
    Identifier {
        name: "mark_wrong",
        does: "says that a page of a verified image is not what its hash says, for the rest of the boot (ADR-0005 K6)",
        files: &[(
            SERVES_TOUCHES,
            "the first touch of the page, which compared it",
        )],
    },
    Identifier {
        name: "lend_keyboard",
        does: "gives a process every key typed while it holds the display (ADR-0022 I1, I2, KB2)",
        files: &[
            (
                "framekernel/src/kbd.rs",
                "defines it, and refuses a process that was not granted it or does not hold the display",
            ),
            (
                "framekernel/src/keyboard_proof.rs",
                "the keyboard proof lends it to its own program, and asks for its refusals",
            ),
            (
                "framekernel/src/keyboard_proof/typed.rs",
                "the typed build's part lends it to the copies of the program that it launches, and asks that it be refused after the secure attention key",
            ),
            (
                AFTER_THE_CHECKS,
                "the package's kernel lends it to the one program that a person types into, right after the screen (TASKS item 444)",
            ),
        ],
    },
    Identifier {
        name: "hold_thread",
        does: "holds the keyboard thread's rounds off, so that a read can come before the round that follows it (TASKS item 289's U1)",
        files: &[
            (
                "framekernel/src/kbd.rs",
                "defines it, and keeps the held rounds' work",
            ),
            (
                "framekernel/src/keyboard_proof.rs",
                "the keyboard proof's reads that answer loan_ended before the round",
            ),
            (
                "framekernel/src/keyboard_proof/typed.rs",
                "the typed build's read of one key before the round",
            ),
        ],
    },
    Identifier {
        name: "from_controller",
        does: "writes a byte into the keyboard's core as if it were typed (ADR-0022 I5)",
        files: &[
            (
                "framekernel/src/kbd.rs",
                "defines it, under the core's lock",
            ),
            (
                "framekernel/src/i8042.rs",
                "IRQ 1's handler, with the byte the controller gave",
            ),
        ],
    },
    Identifier {
        name: "write_key",
        does: "writes a key into the keyboard's core (ADR-0022 I5, I7)",
        files: &[
            ("framekernel/src/keyboard.rs", "defines it"),
            ("framekernel/src/keyboard/tests.rs", "the core's host tests"),
            (SCREEN_TESTS, "the host tests of the screen's record"),
            (HANDOVER_TESTS, "the host tests of the screen's hand-over"),
            (
                "framekernel/src/keystroke.rs",
                "the step from a byte to a key, which only `kbd::from_controller` takes",
            ),
        ],
    },
    Identifier {
        name: "begin_screen",
        does: "puts the record of a loan of the screen into the keyboard's core as the screen leaves the console (ADR-0022 I4)",
        files: &[
            (
                "framekernel/src/display.rs",
                "the first step of `lend_display`'s hand-over",
            ),
            (
                "framekernel/src/kbd.rs",
                "takes the core's lock for that step",
            ),
            (
                "framekernel/src/keyboard.rs",
                "defines the core's part, and lends both for the core's host tests",
            ),
            ("framekernel/src/keyboard/tests.rs", "the core's host tests"),
            (SCREEN_TESTS, "the host tests of the screen's record"),
            (HANDOVER_TESTS, "the host tests of the screen's hand-over"),
        ],
    },
    Identifier {
        name: "give_screen",
        does: "asks the keyboard's core whether anything has ended a loan of the screen, and counts the screen as given if not (ADR-0022 I4)",
        files: &[
            (
                "framekernel/src/display.rs",
                "the last question of `lend_display`'s hand-over",
            ),
            (
                "framekernel/src/kbd.rs",
                "takes the core's lock for that question",
            ),
            (
                "framekernel/src/keyboard.rs",
                "defines the core's part, and lends both for the core's host tests",
            ),
            ("framekernel/src/keyboard/tests.rs", "the core's host tests"),
            (SCREEN_TESTS, "the host tests of the screen's record"),
            (HANDOVER_TESTS, "the host tests of the screen's hand-over"),
        ],
    },
    Identifier {
        name: "end_screen",
        does: "takes the record of a loan of the screen out of the keyboard's core, and with it ends the keyboard's loan (ADR-0022 I4, KB1)",
        files: &[
            (
                "framekernel/src/display.rs",
                "the one place where a loan that was open is over, and a hand-over that never opened one",
            ),
            (
                "framekernel/src/kbd.rs",
                "takes the core's lock for it, and flags the process in the same hold",
            ),
            (
                "framekernel/src/keyboard.rs",
                "defines the core's part, and lends both for the core's host tests",
            ),
            ("framekernel/src/keyboard/tests.rs", "the core's host tests"),
            (SCREEN_TESTS, "the host tests of the screen's record"),
            (HANDOVER_TESTS, "the host tests of the screen's hand-over"),
        ],
    },
    Identifier {
        name: "set_escaped",
        does: "says for the rest of the boot that a process is lent neither the screen nor the keyboard (ADR-0022 I4)",
        files: &[
            ("framekernel/src/process.rs", "defines it"),
            (
                "framekernel/src/kbd.rs",
                "sets it in the hold of the core's lock in which the record with the mark goes out",
            ),
        ],
    },
    Identifier {
        name: "tell_of_end",
        does: "tells the keyboard's core that a process's last thread was counted out (ADR-0022 I4)",
        files: &[
            (
                "framekernel/src/kbd.rs",
                "defines it, under the core's lock",
            ),
            (
                "framekernel/src/process.rs",
                "the two places where a last thread is counted out and the one where a process that never ran is given up, each in the same section",
            ),
        ],
    },
    Identifier {
        name: "program_ended",
        does: "says in the keyboard's core that a program's end ended its loan of the screen (ADR-0022 I4)",
        files: &[
            ("framekernel/src/keyboard.rs", "the core's part"),
            (
                "framekernel/src/keyboard/screen.rs",
                "defines it, in the record",
            ),
            (
                "framekernel/src/kbd.rs",
                "`tell_of_end`, which alone calls it",
            ),
            (SCREEN_TESTS, "the host tests of the screen's record"),
            (HANDOVER_TESTS, "the host tests of the screen's hand-over"),
        ],
    },
    Identifier {
        name: "what_ended",
        does: "says what ended a process's loan of the screen, and whether that was the secure attention key (ADR-0022 I4)",
        files: &[
            (
                "framekernel/src/kbd.rs",
                "defines it, under the core's lock",
            ),
            (
                "framekernel/src/frame_proof.rs",
                "the alpha's picture, which the secure attention key can end without a fault",
            ),
            (
                "framekernel/src/keyboard_proof.rs",
                "the keyboard proof, whose cases the secure attention key can end without a fault",
            ),
            (
                "framekernel/src/keyboard_proof/typed.rs",
                "the typed build's steps, which compare the answer with what they did",
            ),
            (
                AFTER_THE_CHECKS,
                "the place that starts the program that a person types into waits by it until that program's loan of the screen is over, and the record's line goes by its answer first (TASKS item 444)",
            ),
        ],
    },
    Identifier {
        name: "last_end",
        does: "says when the last loan of the screen ended, and whose it was (ADR-0013 Amendment 7, F1)",
        files: &[
            (
                "framekernel/src/kbd.rs",
                "defines it, under the core's lock",
            ),
            (
                "framekernel/src/keyboard_proof.rs",
                "the keyboard proof, which holds every key that its programs got against that end",
            ),
            (
                "framekernel/src/keyboard_proof/typed.rs",
                "the typed build's steps, which do the same",
            ),
        ],
    },
    Identifier {
        name: "keys_left_waiting",
        does: "says how many keys were queued when a loan of the keyboard was to begin, which is 0 unless the kernel failed (ADR-0022 I2)",
        files: &[
            ("framekernel/src/kbd.rs", "asks the core under its lock"),
            (
                "framekernel/src/keyboard.rs",
                "defines it, and counts them where it refuses the loan",
            ),
            ("framekernel/src/keyboard/tests.rs", "the core's host tests"),
            (
                "framekernel/src/keyboard_proof.rs",
                "the keyboard proof, which fails if it is not 0",
            ),
        ],
    },
    Identifier {
        name: "read_key_bytes",
        does: "takes a person's keys out of the keyboard's queue, as the bytes that a program reads (ADR-0021 Amendment 2, P6)",
        files: &[
            (
                "framekernel/src/kbd.rs",
                "defines it, so that the events become bytes in the keyboard's own file",
            ),
            (
                "framekernel/src/syscall.rs",
                "`keyboard_read`, which copies the bytes to the program that has the keyboard",
            ),
        ],
    },
    Identifier {
        name: "typed_text_from_here",
        does: "says for the rest of the boot that a person may have typed into a program (ADR-0021 Amendment 2, P6)",
        files: &[
            (
                "framekernel/src/typed_text.rs",
                "defines it, in the typed build, in the package's kernel and for its host tests",
            ),
            (
                "framekernel/src/typed_text/tests.rs",
                "the mark's host tests",
            ),
            (
                "framekernel/src/keyboard_proof/typed.rs",
                "the typed build's two planted stops with the mark set, just before the loans",
            ),
            (
                AFTER_THE_CHECKS,
                "the start of the program that a person types into, before its loans begin (TASKS item 444)",
            ),
        ],
    },
    Identifier {
        name: "let_keyboard",
        does: "gives a process the right to be lent the keyboard, which no system call gives (ADR-0022 I1)",
        files: &[
            ("framekernel/src/process.rs", "defines it"),
            (
                "framekernel/src/keyboard_proof.rs",
                "the keyboard proof gives it to the programs that it lends the keyboard, right before the loan",
            ),
            (
                AFTER_THE_CHECKS,
                "the package's kernel gives it to the one program that a person types into, right before the loan (TASKS item 444)",
            ),
        ],
    },
    Identifier {
        name: "let_launch",
        does: "gives a process the right to make and start others, which no system call gives (ADR-0005 K1)",
        files: &[
            ("framekernel/src/process.rs", "defines it"),
            (
                "framekernel/src/ipc_proof/process_launch.rs",
                "the proof of programs started by programs gives it to its own launcher",
            ),
            (
                "framekernel/src/first_file/run.rs",
                "gives it to the Loader Service, for one program that the kernel looks at before it runs: the boot flow alone comes there, for the one listed file (TASKS item 247)",
            ),
        ],
    },
];

/// Whether `tokens` name the framework's `thread_exit`: `cpu::thread_exit` as a path, or
/// `thread_exit` among the items of a `use … cpu::{…}` group at any depth.
fn names_thread_exit(tokens: &[Token<'_>]) -> bool {
    let colon = |t: Option<&Token<'_>>| t.is_some_and(|t| t.kind == Kind::Punct && t.text == ":");
    tokens.iter().enumerate().any(|(i, token)| {
        if !token.is_ident("cpu") || !colon(tokens.get(i + 1)) || !colon(tokens.get(i + 2)) {
            return false;
        }
        match tokens.get(i + 3) {
            Some(next) if next.is_ident("thread_exit") => true,
            Some(next) if next.kind == Kind::Punct && next.text == "{" => {
                let close = lex::closing(tokens, i + 3).unwrap_or(tokens.len());
                tokens
                    .get(i + 4..close)
                    .is_some_and(|group| group.iter().any(|t| t.is_ident("thread_exit")))
            }
            _ => false,
        }
    })
}

/// Whether `tokens` name one of the proof-process constructors: `Process::` or `Self::`
/// followed by `proof`, `proof_child_of` or `proof_paid_by`, or a definition of one of them.
fn names_proof_process(tokens: &[Token<'_>]) -> bool {
    let is = |t: Option<&Token<'_>>, word: &str| {
        t.is_some_and(|t| t.kind == Kind::Ident && t.text == word)
    };
    let colon = |t: Option<&Token<'_>>| t.is_some_and(|t| t.kind == Kind::Punct && t.text == ":");
    tokens.iter().enumerate().any(|(i, token)| {
        let constructor = |t: Option<&Token<'_>>| {
            ["proof", "proof_child_of", "proof_paid_by"]
                .iter()
                .any(|name| is(t, name))
        };
        let path = (token.is_ident("Process") || token.is_ident("Self"))
            && colon(tokens.get(i + 1))
            && colon(tokens.get(i + 2))
            && constructor(tokens.get(i + 3));
        let definition = token.is_ident("fn") && constructor(tokens.get(i + 1));
        path || definition
    })
}

/// Whether `tokens` name `write_frame` as a call or a definition: the identifier followed by
/// `(`, or after `fn`.
fn names_raw_write(tokens: &[Token<'_>]) -> bool {
    tokens.iter().enumerate().any(|(i, token)| {
        token.is_ident("write_frame")
            && (tokens
                .get(i + 1)
                .is_some_and(|t| t.kind == Kind::Punct && t.text == "(")
                || i.checked_sub(1)
                    .and_then(|k| tokens.get(k))
                    .is_some_and(|t| t.is_ident("fn")))
    })
}

/// Whether `tokens` name `intuence_abi::syscall`: as a path, or among the items of a `use
/// intuence_abi::{…}` group at any depth.
fn names_call_numbers(tokens: &[Token<'_>]) -> bool {
    let colon = |t: Option<&Token<'_>>| t.is_some_and(|t| t.kind == Kind::Punct && t.text == ":");
    tokens.iter().enumerate().any(|(i, token)| {
        if !token.is_ident("intuence_abi") || !colon(tokens.get(i + 1)) || !colon(tokens.get(i + 2))
        {
            return false;
        }
        match tokens.get(i + 3) {
            Some(next) if next.is_ident("syscall") => true,
            Some(next) if next.kind == Kind::Punct && next.text == "{" => {
                let close = lex::closing(tokens, i + 3).unwrap_or(tokens.len());
                tokens
                    .get(i + 4..close)
                    .is_some_and(|group| group.iter().any(|t| t.is_ident("syscall")))
            }
            _ => false,
        }
    })
}

/// Whether `tokens` name `name`: the identifier anywhere, for a name that nothing else has.
fn names(tokens: &[Token<'_>], name: &str) -> bool {
    tokens.iter().any(|token| token.is_ident(name))
}

/// What is wrong with `files` (repository path to text) against `listed`: a file that names
/// what `is_named` finds and is not listed, and a listed file that does not name it or is gone.
pub(crate) fn problems(
    what: &str,
    files: &BTreeMap<String, String>,
    listed: &[(&str, &str)],
    is_named: impl Fn(&[Token<'_>]) -> bool,
) -> Vec<String> {
    let mut problems = Vec::new();
    for (path, text) in files {
        let named = is_named(&lex::tokens(text));
        let on_list = listed.iter().any(|(file, _)| file == path);
        if named && !on_list {
            problems.push(format!("{path} names {what} and is not on the list"));
        }
        if on_list && !named {
            problems.push(format!(
                "{path} is on the list for {what} and no longer names it: take it off"
            ));
        }
    }
    for (file, _) in listed {
        if !files.contains_key(*file) {
            problems.push(format!(
                "{file} is on the list for {what} and is not in the tree"
            ));
        }
    }
    problems
}

/// Every Rust file under each of `dirs`, by repository path, with its text.
fn read_rust(root: &Path, dirs: &[&str]) -> Result<BTreeMap<String, String>> {
    let mut paths = Vec::new();
    for dir in dirs {
        collect_files(
            &root.join(dir),
            &|_| false,
            &|name| name.ends_with(".rs"),
            &mut paths,
        )
        .map_err(|e| format!("names gate: {dir}: {e}"))?;
    }
    let mut files = BTreeMap::new();
    for path in paths {
        let shown = path
            .strip_prefix(root)
            .map_err(|e| format!("{}: {e}", path.display()))?
            .to_string_lossy()
            .replace('\\', "/");
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        files.insert(shown, text);
    }
    Ok(files)
}

/// `cargo xtask names-gate`, and a step of `check`.
pub(crate) fn gate() -> Result {
    let root = repo_root();
    let kernel = read_rust(&root, &[KERNEL])?;
    let ring3 = read_rust(&root, crate::unsafety::RING3_CRATES)?;
    let mut found = problems(
        "`Process::proof`, `Process::proof_child_of` or `Process::proof_paid_by`, which make a process judged by a range and not pinned per call (ADR-0011 L8)",
        &kernel,
        PROOF_PROCESS_FILES,
        names_proof_process,
    );
    found.extend(problems(
        "`write_frame`, the framework's raw write into a page, which does not refuse `system.core`'s frames (use `Process::write_page`)",
        &kernel,
        RAW_WRITE_FILES,
        names_raw_write,
    ));
    found.extend(problems(
        "`cpu::thread_exit`, which ends a thread without counting it as ending (use `sched::finish`; TASKS item 79)",
        &kernel,
        THREAD_EXIT_FILES,
        names_thread_exit,
    ));
    for &Identifier { name, does, files } in IDENTIFIERS {
        found.extend(problems(
            &format!("`{name}`, which {does}"),
            &kernel,
            files,
            |tokens| names(tokens, name),
        ));
    }
    found.extend(problems(
        "`intuence_abi::syscall`, the private call numbers (CLAUDE.md §42; ADR-0011 L3)",
        &ring3,
        CALL_NUMBER_FILES,
        names_call_numbers,
    ));
    found.extend(keys::source_problems(&kernel));
    if !found.is_empty() {
        return Err(format!(
            "names gate (developer-tools/xtask/src/listed_names.rs) ({} problems):\n  {}",
            found.len(),
            found.join("\n  ")
        ));
    }
    println!(
        "xtask: names gate: the proof-process constructors are named in {} kernel files, each listed with its reason, and in none of the other {}; the framework's raw `write_frame` in {}, listed, and in no other; its `cpu::thread_exit` in {}, listed, and in no other; {}, each in the files listed for it and in no other; the call numbers in {} ring-3 file, listed, and in none of the other {}; no stop is written in the keyboard's {} files whose message could carry a value, and its boot check is called once, before the verdict",
        PROOF_PROCESS_FILES.len(),
        kernel.len() - PROOF_PROCESS_FILES.len(),
        RAW_WRITE_FILES.len(),
        THREAD_EXIT_FILES.len(),
        IDENTIFIERS
            .iter()
            .map(|one| format!("`{}` in {}", one.name, one.files.len()))
            .collect::<Vec<_>>()
            .join(", "),
        CALL_NUMBER_FILES.len(),
        ring3.len() - CALL_NUMBER_FILES.len(),
        keys::FILES.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests;
