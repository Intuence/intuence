# Design review of 2026-12-22: the decisions, version 2, for the owner

> 2026-12-09: the product's name became Intuence Operating System (owner items 519 to 522), and its formats took new names (owner items 523 and 526 to 529). Entries written before the rename keep the earlier names; [EARLIER_NAMES.md](EARLIER_NAMES.md) gives each one's new form.

**Accepted on 2026-12-22.** The owner accepted all 18 decisions of Part 1, in person, in the Founder session: "Accept all 18". They are owner items 578 to 595, so decision n is item 577 + n. Part 2's F1 to F8 are the Founder session's, items 596 to 603 (owner item 440). The rows are in [`OWNER_DECISIONS.md`](OWNER_DECISIONS.md).

The text below is what the owner accepted, word for word, "Proposed" included, but for decision 14, which is shortened here and says so. The eight reports and the two checks behind it are not published. A table of the 89 findings follows at the end.

Prepared by the Founder session on 2026-12-22 (owner item 575). **Proposed. Nothing here is decided until the owner answers.**

**How it was made.** Eight AI reviewers, covering every architect role of CLAUDE.md §1, read the directive, all 22 ADRs, the decision sheet (items 1 to 573) and the design documents at `main` `769b6ab7`. They made 89 findings. Two AI checkers tested each one: 59 hold, 30 hold in part, none is false. The Founder session merged them into 25 decisions. The Chief Architects, the Chief Security Architect and the Human-Computer Interface Architect then answered: all agree, most with a change, none objects. Their changes are in the text below. **No person has reviewed any of this, and all of these roles are the same AI model.**

**What a yes means.** It fixes the direction and the lines marked "decided". Where a line says "a design record", that text is researched, written, and comes back to the owner before it is accepted, as §84 asks for every ABI and format. Alpha 1 is not held: no change to the kernel's bytes from this list merges before Alpha 1's package and QA report 10.

---

## Part 1. For the owner

### 1. What runs in the kernel, and how a driver runs
*From SYS-1, SYS-2, KRN-5, HWD-1, HWD-2, KRN-8, HWD-6, STO-8.*

**Why.** Item 111 was accepted on 2026-11-10 and never written. The Driver ABI has no task, though six accepted documents wait for it. Meanwhile each new feature goes into the kernel, because that is the shorter way.

**Decided:**
- Code runs outside the kernel unless one of three reasons is written down: nothing else can exist before it does; it enforces isolation itself; or a measured cost, with its figure, that the design record accepts for that module by name. Speed is never a reason for code that reads data from outside the machine.
- A gate lists every kernel module with its reason and what outside data it reads.
- Any driver outside the kernel, the project's own included, may let its device master the bus only if its DMA is translated and its interrupts are remapped. A third party's also needs an isolation group with no foreign function; a group that cannot be read counts as shared. No page given to a driver holds another device's registers. A device is reset and its old mappings removed before another driver gets it.

**A design record,** before Alpha 4's storage interface: device, interrupt and DMA-memory objects; stopping a dead driver's device before its memory returns; interrupt vectors per processor and given back; where NVMe, the network, filesystems and text live and when each moves; the first services; how a file's pages are supplied. It says that the third-party rule will refuse most outside drivers until a free source for PCI Express isolation groups is found.

### 2. An installed disk: two versions, going back, and recovery
*From STO-1, STO-2, STO-5, STO-6, STO-7, SEC-2, SYS-3, HWD-3, UXD-5.*

**Why.** The installer writes the disk's layout at M9, but the design that must fit on it is planned for M12. As accepted today, a new loader would refuse the older kernel, so the promised way back could not start.

**Decided:**
1. The design record is accepted before M9's tests. Building the update service may stay in M12.
2. Only a small first stage carries the signature that firmware checks. It starts a deployment whole: manifest, then the security floor, then the loader's digest. That loader starts only the images its own manifest names.
3. The floor rises only after a deployment is marked good, and never above the lowest one kept, recovery included. A manifest may name a number below which no deployment may stay; then the new one is marked good, recovery is updated, older ones are replaced at once, and the floor rises at the next start. Until then going back below that number is never automatic: the machine starts recovery, which says why, and a person there chooses. Until the floor rises, whoever holds the machine can still start the older release; that is accepted by name.
4. A release reads every stored format that any release it may be installed over wrote. It writes only what every kept deployment can read. A new format is written once the last deployment that cannot read it is removed.
5. No real key signs a first stage, a loader, a kernel or a boot program before 2 and 3 are built. A real key is one that any firmware, or any loader that is not build 0, trusts.
6. The system's own files are verified, not encrypted. People's files, settings and accounts are encrypted. The login screen asks for the password, never the loader.
7. The loader asks a person nothing, and always says what it is doing. If a version does not start, it goes back to the version before by itself, says so in one sentence, and names the key for recovery. If no version starts, recovery opens by itself. If recovery does not start, the loader says so, and what to do next. §20's choices move to recovery, by one sentence in §20.

The boot state is untrusted: it only chooses among deployments at or above the floor. A machine with nowhere to keep a floor says so at each start. The release manifest moves earlier than M12, because every first-party program on disk needs it. The unwritten measured-boot amendment gets a number of its own.

### 3. The project's signing keys
*From SEC-1, SEC-3, HWD-8, and a gap the checker found.*

**Why.** No document says who makes, holds, replaces or recovers any of the system's own keys, or what happens when one is stolen. Nothing plans how the first stage gets the kind of signature that firmware accepts.

**Decided:**
- The project's keys are added beside those already there: the one that signs the first stage, and the one that may change the firmware's lists. No text tells a person to remove a key. What stays possible is named: a loader signed by a kept key can imitate our unlock screen, until measured boot exists.
- The installer offers enrolment only when its loader holds no test key.
- "A stolen system key" becomes an attacker in the threat model.

**A design record,** before M9: each key's whole life, the numbers of the threshold (one person is one person), which device signs, and that no private half is on the Mac, in CI or within a session's reach.

### 4. Memory beyond the first small version
*From KRN-1, KRN-2.*

**Why.** Today a program can place memory at random only about six to ten times in its whole life, even if it gives each piece back. One program can map 58 MiB, and all shared memory on the machine together stops at 256 MiB.

**Decided,** right after Alpha 1: an unmap, and a map that is refused, give back every page table that became empty, after a shootdown that also clears the paging-structure caches for that range on every processor that may hold them. With a self-test of 1,000 maps and unmaps.

**A design record,** before M6: one record for each range, pages charged as they are filled, copy-on-write, page cache, large pages, NUMA, and what happens when memory runs out.

### 5. How programs and services deal with each other
*From SEC-4, SDK-3, SDK-4, SDK-5, SEC-6, SDK-8.* Before S4-4.

**Decided:**
- On each provider channel the launcher sends the hello and one `grant`, and only then gives the end to the directory. The service refuses a second `grant`, and an `accept` before the first. Taking the grant back, or the end of the program it was made for, closes every connection accepted on that channel, wherever it has gone.
- A service never hands over memory that stays mapped after that. A switch shows "off" only once the service has answered.
- For version 0.1 a time-out closes the connection and nothing is repeated; an error tells "not sent" from "outcome unknown".
- Common errors stay in `system.kernel`. Each service library may declare its own list below −1023.
- The status for "taken back" is one, `revoked`, with one meaning.

### 6. What is settled before the first public SDK
*From SDK-1, SDK-2, SDK-7, SYS-5, SDK-10, SDK-11.*

**Decided:**
- Every first-party interface name begins `system.`. `intuence.diagnostics` becomes `system.diagnostics`, and the C type `intuence_handle_t` becomes `system_handle_t`, so no change of the product's name can break a program.
- Programs get the C ABI of a system library, never channel code. The Rust channel crates are marked interim, and `VNBF.md:690` is corrected.
- A generated client hands over a value it does not know in a kernel result, marked unknown, and never fails on it. This replaces the sentence that makes `packet_kind` strict. A received handle of unknown type is handed over with its value, so that it can be closed. Channel messages stay strict. Before TASKS 246 builds `process_start`.
- A list of entry conditions for `user-abi` 1.0 stands under M6-1. Calls only the system uses move to a private library.
- VIDL gains a list of names, before Files is designed.

**A design record,** at the start of M6: the route to Rust `std`, with §4's and §5's terms.

### 7. The file format's open ends
*From STO-3, SEC-7, SEC-11, SDK-6, SDK-9.*

**Decided:**
- Four kinds of signed update message are reserved before the first public release: root, time, current releases, and revocation with policy.
- One registry of type numbers covers every signed object, the setup document of decision 10 included.
- One rule on time: the later of the newest signed time seen and the machine's own clock. Only signed time is stored, never the machine's clock, and a new root may lower it. The loader uses signed time only, and never refuses to start because something expired.
- ADR-0001 says plainly that a new signature suite needs a system update or a second file. Erratum C13 stays.
- The four sentences the errata overrule are corrected now. The specification and its errata become one edition before anyone outside builds on it.

### 8. The filesystem people's files will live on, with encryption
*From STO-4, SEC-8, part of STO-10.*

**Why.** IntuenceFS v0 never ships, rightly, and its successor has no task and no owner. It has the longest road to being trusted.

**Decided:** one research task now, and two design records accepted together: the filesystem, and storage encryption with password hashing. They answer one key for each person or for the machine, and how deletion reaches snapshots. Snapshots of an app's data become a requirement in §40. Random numbers for programs, before the first account service, and transport encryption, before the first real network client, each get an owner and a date.

### 9. The network gets a design record
*From STO-9.*

**Decided:** §18 gains "Network stack". The record comes before any new network code: where it runs, one address type for IPv4 and IPv6, what programs see, who owns a buffer. The ruling that IPv6 comes with IPv4 from the start is written into the decision sheet.

### 10. Setting up many machines at once
*From UXD-4.*

**Decided:**
- The setup document names the disk, or a rule that finds exactly one. If it finds none or two, nothing is erased.
- The guided installer makes the same document from the person's answers, uses it at once, and keeps no password or recovery key in it. A document from elsewhere must be signed.
- A recovery key is stored where the document says, encrypted, before the machine counts as finished.
- The management app works on a set of machines, shows what will change first, and stops at a stated number of failures.

**A design record,** before M9's screens: how an empty machine trusts the document, and applying it to a running machine.

### 11. Attention, screen readers and typing methods
*From UXD-1, UXD-2, UXD-6.* One change to §52 and one amendment to ADR-0022.

**Why.** Control, Alt and Delete together cannot be pressed by someone who types with one finger, nor in a remote session, and administration depends on it. The window rules have no place for a screen reader.

**Decided:**
- Attention belongs to a session. It is read by the kernel, or for a remote session by its service, before any program sees it. Nothing a program draws, sends or synthesizes raises it. A remote session's is a message of its own from the authenticated client, never keys, under a right bound to that one session.
- With the setting on, Control, Alt and Delete raise it in turn if no other key comes between; there is no time limit. It works at the login screen, before anybody signs in. One way needs one hand. One way needs no keyboard: the system's own on-screen keyboard. No prompt waits for attention until these exist.
- A prompt that takes a secret or grants administration opens only after attention. It names the keys, and is read aloud. Any other consent ignores a key or click begun before it was fully drawn, never starts on "Yes", and names the program that asks. The installer and Setup are exempt, and Setup teaches the keys.
- Reading other programs' accessibility trees and acting on their controls are two rights; acting is synthetic input. A typing method composes text for the focused field, never a secret one, where the system's own layouts still work. Neither gets the network by default. The reader hears the trusted prompt and cannot answer it.
- The Research Lead writes one page on lawful sources for speech in English, Hindi and Telugu.

TASKS 313 comes first.

### 12. The desktop, in steps that can be finished
*From UXD-7, UXD-10, UXD-11, UXD-12.*

**Decided:**
- Rows that need a graphics driver move from M8 to M11: S50-15, S50-17, S52-05, S52-07 to S52-11, S52-13, S53-04, S53-05, S53-08, and the GPU half of S53-07.
- The smallest honest desktop is a step of its own: one screen; a text editor and a Settings window with only what works, in windows moved, closed and switched by keyboard alone or by pointer; English, Hindi and Telugu; an accessibility tree. What is written is kept, or the screen says that it is not. The first screen lists what this desktop cannot do. Its test: within ten minutes a new person writes something, saves it and finds it again.
- A program asks for an app or a file to be opened, after a user's action, and never gives a path or arguments. "Command shell" and "desktop shell" are never just "the shell".

**A design record** on input devices: which keyboard, a pointer, where the USB driver runs.

### 13. What the first installable release promises
*From STO-10, STO-11, STO-12.*

**Decided:** one page, accepted by the owner, that begins with the person's question: will my files still be there after the next update? It says what is frozen and what stays open on purpose. If the release can neither back up files nor copy them to another disk, its download page, installer and first desktop screen say: "NEVER use this version for real data." Rolling an app back names what would be lost, by date, says where the copy is, and never throws away newer data without asking.

### 14. Guarding the project itself
*From SEC-5, SEC-9, SEC-10, SEC-12.*

**Why.** Until 2026-12-22 `main` had no protection.

**Steps only the owner can take:**
1. Switch on protection for `main` (item 439): a pull request required, `merge rule` required, no force push, no deletion, no bypass.
2. Two further steps, whose text is held back.

*This part is shortened for the project's safety. The full text that the owner accepted is kept outside the repository.*

**Decided:** "someone acting through the project's own access", and another person with an account on the same computer, join the threat model, as does whoever controls an alpha's download page. The compiler, its libraries and the linker are checked against pinned digests. Release tags and files cannot be moved or replaced. An alpha's SHA-256 also stands in a second place under another login. A pull request that touches `.github/` is read by a session other than the one asking to merge. `SECURITY.md`'s sentence on the test key is corrected before an alpha is published.

### 15. A declared virtual machine, counted apart
*From SYS-6, HWD-4.*

**Why.** The project owns no machine in its hardware scope, so no milestone after the first can ever be called done, and the progress figure says little.

**Decided:** one exact QEMU and KVM machine is declared as a scope of its own. The matrix shows a second figure, "passes in the declared guest", never as "done" and never as hardware. The survey stick's task is cut in two: the read-only survey first, on the friend's bench desktop.

### 16. The order of the alphas
*From SYS-4.*

**Decided:**
- **Alpha 2** gains TASKS 246 to 248: its program is a signed one, loaded from a file. The first service is built beside it and is no condition of it.
- **A new Alpha 5:** a program opens and saves a file. The smallest honest desktop comes after it.
- USB keyboards come before M8's hardware test, and after decision 1's design record.

### 17. CLAUDE.md revision 7.14
*From SYS-7, SYS-10.*

**Decided:**
- It carries what earlier decisions owe it: §59's boot-program key, ADR-0017 in §14 and §24, the QA and Human-Computer Interface roles, final rule 11 for every client, and the changes above to §18, §20, §40 and §52.
- It gets about 4,000 words shorter, and no rule is lost. Ten rules that stand only in a role's text first move to their own sections. Then the 67 roles go to `docs/engineering/ROLES.md` unchanged, the revision history to a file of its own, and §84's day-one checklist goes. §17 stays whole.
- The owner reads the exact text before it lands, as always.

### 18. One old rule retired
*From SYS-11.* Item 70, "code pull requests carry at least 100 commits", is retired. The project has already stopped following it, and small pull requests are easier to check.

---

## Part 2. The Founder session's, unless the owner objects

**F1. Threads and time in the kernel** *(KRN-3, KRN-4, KRN-9, KRN-10).* The run queue holds ready threads only, so sleeping ones no longer count against a limit of 15 for each processor. ADR-0020's S15 and B26 say "one tick". A one-shot timer comes later, after TASKS 404, and rewrites the timer's and preemption's boot checks once, together.

**F2. The next design, text and controls** *(UXD-3).* Every control is a named node from its first line. Start and end, never left and right. Sizes in units with a scale, never pixels. Every text carries its language and direction. One thin layer between a control and the screen or window. Keyboard layouts as a small state machine.

**F3. What happens at a start** *(PRF-1, PRF-2, PRF-4, UXD-8).* Before Alpha 2, one full-screen program after the verdict: alone on the screen, never asking for a secret, ended by a key its own screen names, with the chord for when that fails. The result is in the record before it starts, and the result page comes back when it ends. After Alpha 1, in this order: a processor whose clock is over 1 ms off is not used, and a wait of the kernel's own with interrupts off counts by its processor's own counter; the IBPB check needs no other check to have run, and never passes on zero changes of process; all 87 rows are marked from their code. The Chief Security Architect's 15 named rows and all 13 Withdraw rows never leave a start. The rest leaves only in build 0 until one machine of each maker has passed the whole self-test. Preemption's 500 ms bound becomes a reported row, built with TASKS 404.

**F4. Seeing a slowdown, and tests that keep testing** *(PRF-3, PRF-5, PRF-8, PRF-9, PRF-10, PRF-11).* A file of instruction counts for twelve hot functions; paired timings on real processors; twelve planted faults run weekly, failing if a patch no longer applies; weekly fuzzing at a quiet hour, with only harmless inputs committed and any other sealed (TASKS 290); Kani's jobs by path, where a change the rule cannot place runs every job; a first target of 100 ms from a key to its letter.

**F5. One locking design record** *(KRN-6, KRN-7).* Every lock class, its order, what may not happen under a lock, and each place that breaks a rule on the day it is written. Before TASKS 105.

**F6. Records a newcomer can use** *(SYS-8, SYS-9, PRF-6, PRF-7, KRN-11).* One file for each task, with one line for every task kept in `TASKS.md`; a table of which decisions are in force; ADR-0013 split after TASKS 394 lands; a gate that holds its table to the code; a sweep of the matrix's stale rows; `STATUS.md` frozen. A script shows that a move changed no word.

**F7. Three hardware corrections** *(HWD-5, HWD-7, HWD-9).* What the firmware's screen needs before the first real boot, with the Chief Security Architect; it amends item 247. A kernel reset, tied to the NVMe shutdown (TASKS 172), and level-triggered interrupts, which ACPI requires. Citations of specifications nobody read are corrected.

**F8. The owner's words, recorded properly** *(SYS-11).* The 34 entries written by sessions that did not see the words typed are checked once against the transcripts. From now on an entry names who read them, in which session, and when. The sign-off question waits for the lawyer, and `CONTRIBUTING.md` says so.

**Already settled during the review:** how Alpha 1 names itself *(UXD-9)*, by TASKS 403 and owner item 577.

---

## The order of work, if accepted

1. **Now, beside Alpha 1, on paper only:** 14's three steps; 17's text; F2; the research for 1 and 8.
2. **Right after Alpha 1:** 4's first step; F3's order; TASKS 404; F6.
3. **Before Alpha 2's program:** 6's unknown-value rule; F3's full-screen step.
4. **Before Alpha 4:** 1's design record.
5. **Before M9:** 2, 3, 8, 10, 13.
6. **Before the first public SDK or release:** 5, 6, 7, 11, 13, 14.

---

## The 89 findings

Each finding in one sentence, what the checker found, and the item that answers it. "Holds in part" means that the finding's heading says more than the checker confirmed. The checkers are the same AI model as the reviewers. No person has reviewed the findings.

| Finding | What it says | The checker | Decision item |
|---|---|---|---|
| SYS-1 | Nothing decides what runs in the kernel, and the order rule for services pushes new features into it. | Holds | 578 |
| SYS-2 | Two foundation decisions have no task of their own, and the locking decision has two homes. | Holds | 578 |
| SYS-3 | The installer fixes the disk layout at M9, but deployments, updates, recovery and measured boot are decided at M12. | Holds | 579 |
| SYS-4 | The alphas add visible features while the loader, services, files and drivers beneath them stand still. | Holds in part | 593 |
| SYS-5 | The first service's interface is named after the product, against the rule that interface names carry no product name. | Holds | 583 |
| SYS-6 | No milestone after M0 can ever be done today, and the owner has never been asked about a declared virtual scope. | Holds | 592 |
| SYS-7 | Three revisions of the directive passed without the changes that decisions had left for "the next revision". | Holds | 594 |
| SYS-8 | The requirements matrix and the status page say things the tree and the closed tasks contradict. | Holds in part | 601 |
| SYS-9 | The task record and the decision sheet are too large for a new session or a contributor to use. | Holds | 601 |
| SYS-10 | About 4,500 of the directive's 14,372 words can leave the file every session loads, with no rule lost. | Holds in part | 594 |
| SYS-11 | Several rules are not followed, and some decisions were replaced without a note. | Holds in part | 595, 603 |
| KRN-1 | A process can make about ten maps at random places in its whole life, even if it unmaps each one | Holds | 581 |
| KRN-2 | No decision says how memory works beyond the first small version, and three accepted choices pull the other way | Holds | 581 |
| KRN-3 | The machine can hold 15 threads for each processor, and a sleeping thread counts | Holds | 596 |
| KRN-4 | The kernel counts time in ticks of 10 ms, and accepted decisions need finer time | Holds in part | 596 |
| KRN-5 | What may run in ring 0 is still undecided, and the kernel has kept growing while it waits | Holds in part | 578 |
| KRN-6 | There is no one lock order and no enforced rule for interrupt context, and the next locks are about to arrive | Holds in part | 600 |
| KRN-7 | "Any processor count" is true for storage and not for speed: four machine-wide locks and one shared word stand in the busiest paths | Holds | 600 |
| KRN-8 | The kernel has sixteen device interrupt vectors for the whole machine, each taken for good by one handler that is not told which device called | Holds | 578 |
| KRN-9 | On a hybrid processor, a program that is alone on a slow core stays there, whatever its class | Holds | 596 |
| KRN-10 | Three parts of ADR-0020 should wait, because nothing can use them yet and two rest on what must change first | Holds in part | 596 |
| KRN-11 | Four records say something is not built, or is built, that is no longer so | Holds | 601 |
| SEC-1 | No document says how any of the system's own signing keys lives, is lost or is taken back, and a stolen one is not an attacker in the threat model. | Holds | 580 |
| SEC-2 | A signed kernel is accepted on its own signature, so every kernel ever signed with a real key stays good for ever. | Holds | 579 |
| SEC-3 | The accepted plan enrols a test key in a real computer's firmware at M9, four milestones before the real keys exist. | Holds | 580 |
| SEC-4 | A service is never told which capabilities the launcher granted, so the check that VIDL requires has nothing to look at. | Holds | 582 |
| SEC-5 | `main` has no branch protection, the threat model counts it as cover, and nobody in the model stands for the project's own hands. | Holds in part | 591 |
| SEC-6 | People are promised that a permission can be taken back, and no accepted text says how. | Holds | 582 |
| SEC-7 | Protection against a frozen update server rests on expiry, and expiry rests on a clock that only the server moves. | Holds | 584 |
| SEC-8 | Storage encryption, password hashing and transport are undecided, and the first two block work well before M9. | Holds | 585 |
| SEC-9 | The compiler, which writes every byte that ships, is trusted on its own word. | Holds | 591 |
| SEC-10 | The system threat model has no row for another person who uses the same computer, or for whoever controls the page an alpha is downloaded from. | Holds | 591 |
| SEC-11 | Only one half of the hybrid signature knows what kind of thing it signs. | Holds | 584 |
| SEC-12 | `SECURITY.md` says that a loader with the test key never ships, and the alpha ships one. | Holds | 591 |
| PRF-1 | Every start is the whole self-test, the kernel has no other kind of start, and the decision is dated after the alphas that need it | Holds in part | 598 |
| PRF-2 | Some checks that can stop the machine are judged by a stopwatch, which the policy forbids | Holds in part | 598 |
| PRF-3 | Nothing in the project would notice a slowdown | Holds in part | 599 |
| PRF-4 | One processor's counter can stop time for the whole machine, and more now rests on that clock than its ADR says | Holds in part | 598 |
| PRF-5 | The controls that show a boot check can fail were run once each, on code that has since changed | Holds | 599 |
| PRF-6 | ADR-0013 is 80,694 words, and 1,130 of them are the decision | Holds | 601 |
| PRF-7 | ADR-0013 no longer agrees with itself or with the code | Holds | 601 |
| PRF-8 | Fuzzing is a three-minute smoke test that starts from nothing each time | Holds | 599 |
| PRF-9 | Four of the 27 budgets are things a person feels, none of the four has a figure, and Alpha 2's own promise has no budget | Holds | 599 |
| PRF-10 | Waiting time has tripled in a month, and some of it buys nothing new | Holds in part | 599 |
| PRF-11 | The cost policy helps decisions, but its ledger now times the project's own tools while two costs it called avoidable have no owner | Holds | 599 |
| SDK-1 | The texts disagree about which boundary is stable for a service, so the first published SDK would freeze the wrong one by accident. | Holds in part | 583 |
| SDK-2 | A new enum or bits member is an allowed addition, and it breaks programs that are already built. | Holds | 583 |
| SDK-3 | The capability a launcher grants has no way to reach the service that must check it. | Holds | 582 |
| SDK-4 | No text says what a call is when something goes wrong: time-out, cancel, unknown outcome, partial result, a dead peer, a restarted service, or an event. | Holds | 582 |
| SDK-5 | Every service must take its errors from the kernel's status list, so each new service error is a new version of the kernel's ABI. | Holds | 582 |
| SDK-6 | A package signed with a second, newer suite is refused by every reader of the first release, so the promised migration does not work. | Holds in part | 584 |
| SDK-7 | Nothing lists what must be settled before `user-abi` 1.0, and nothing says how a major 2 could ever arrive. | Holds | 583 |
| SDK-8 | Handles can be given but not taken back, and two special ways of taking one back already exist. | Holds | 582 |
| SDK-9 | The VNBF base text still says things the errata overrule, and the format is spread over four documents. | Holds | 584 |
| SDK-10 | VIDL cannot express a list of names, which the first real services all need. | Holds in part | 583 |
| SDK-11 | The route to Rust `std` names its end and no middle, and the triple in use will mislead every developer outside the project. | Holds | 583 |
| HWD-1 | No decision says how a driver runs, no task is numbered to make it, and the code has decided much of it by itself. | Holds | 578 |
| HWD-2 | A user-mode driver that dies cannot be cleaned up today: its device keeps its memory map, and its successor inherits it. | Holds | 578 |
| HWD-3 | An installed system has no second version to start and no recovery until M12, but the disk layout that must hold them is fixed at M9. | Holds in part | 579 |
| HWD-4 | The plan to get evidence from real machines has stopped, and the one scope the project could finish today has never been written down. | Holds in part | 592 |
| HWD-5 | On the first real machine the screen may go dark when the IOMMU starts, and the rule for it is put off until after that boot. | Holds in part | 602 |
| HWD-6 | The rule for refusing third-party drivers names only a missing IOMMU, which is too narrow. | Holds in part | 578 |
| HWD-7 | ACPI's events cannot be delivered on AMD machines as accepted, and the machine's own reset waits for something it does not need. | Holds in part | 602 |
| HWD-8 | The accepted text on enrolling keys suggests removing the other keys, which can leave a machine without a picture or unable to start. | Holds | 580 |
| HWD-9 | The PCI Express specification is a baseline nobody may read, yet the records cite its sections, and nothing says where reset and error handling will come from. | Holds | 602 |
| STO-1 | M9's installer writes a disk and boot layout that is not designed until M12. | Holds | 579 |
| STO-2 | Nothing stops a new release from changing stored data in a way the previous release cannot read. | Holds | 579 |
| STO-3 | VNBF v1 has no way to carry update metadata, and v1 readers refuse any way added later. | Holds in part | 584 |
| STO-4 | The filesystem that ships has no design and no owner, and two plans give it to two milestones. | Holds | 585 |
| STO-5 | An installed system cannot start its own programs from disk until the release manifest exists, and that is planned for M12. | Holds in part | 579 |
| STO-6 | After an update, the new loader refuses the old kernel, so the promised fallback cannot start. | Holds | 579 |
| STO-7 | Nothing says when the anti-rollback floor rises, and raising it early destroys the fallback. | Holds | 579 |
| STO-8 | Accepted texts do not agree on where files live, and nothing says how the first services are read. | Holds in part | 578 |
| STO-9 | The network has no decision record, §18 does not ask for one, and the code has begun to answer for it. | Holds | 586 |
| STO-10 | Rolling an application back restores its old data and throws away everything made since. | Holds | 585, 590 |
| STO-11 | Nothing says what the first installable release promises to keep. | Holds | 590 |
| STO-12 | The plan restores a backup that nothing makes. | Holds | 590 |
| UXD-1 | The secure attention key cannot be pressed by some disabled people, nor by anyone in a remote session, and elevation depends on it. | Holds | 588 |
| UXD-2 | The rule that a program sees only its own windows and input has no place for a screen reader or an input method. | Holds | 588 |
| UXD-3 | The first controls are about to be decided without an accessibility tree, and against the lent screen instead of a window. | Holds | 597 |
| UXD-4 | Setting up fifty servers with no screens rests on one document that nobody has designed, placed in two milestones, with a rule that stops it working. | Holds in part | 587 |
| UXD-5 | Nobody has decided what draws the screens that come before the desktop, so they would be English only, silent and on a US keyboard. | Holds in part | 579 |
| UXD-6 | A blind person installing alone is a condition of the first release with an installer, but no row, milestone or source exists for a screen reader or speech. | Holds in part | 588 |
| UXD-7 | M8 cannot pass before M11, and no smaller desktop is defined between Alpha 4 and the whole of M8. | Holds in part | 589 |
| UXD-8 | Alphas 2 to 4 put an interactive program, and then an installer, on the lent screen before the threat model that the accepted rules ask for first. | Holds | 598 |
| UXD-9 | Alpha 1 cannot be "build 1" while the loader holds a test key, and two other names will mislead testers. | Holds | 577 |
| UXD-10 | Two accepted texts disagree on whether the desktop may start a program, and nothing says how a click becomes a start. | Holds in part | 589 |
| UXD-11 | The input design assumes one keyboard read by the kernel itself, and no document designs a pointer. | Holds | 589 |
| UXD-12 | The loader leaves the monitor's own data behind, so nothing can choose a readable text size until a GPU driver exists. | Holds | 589 |
