# The history of the directive

This text stood in the header of `CLAUDE.md` until revision 7.13 and moved here with revision 7.14, word for word, newest first. Only the paragraph breaks are new. The current revision says what it changed in the header of [`CLAUDE.md`](../../CLAUDE.md). When the next one comes, that text moves to the top of the list here, and the old directive is kept whole as a file of its own.

## The revisions

7.13, 2026-12-18. The mandatory compiler is Rust 1.100.1 stable, in place of 1.100.0, by the owner's word (owner item 562) and the owner's acceptance of this revision (owner item 572), and through §15 (TASKS item 372).

Revision 7.12 (2026-12-14) made §6 keep the provenance table, one row per crate, and put each later task's own part of its fields in an entry file in that crate's folder, which a gate reads with the table, by the owner's decision (owner item 552; TASKS item 360).

Revision 7.11 (2026-12-10) made the product Intuence Operating System, by the owner's decisions (items 519 to 522), and every name in this directive follows it, by the owner's acceptance (decision item 534; TASKS item 263). Its full name is always "Intuence Operating System", never shortened (item 522). "Intuence" never names the product by itself. It appears only as the first word of a named edition or component (Intuence Desktop, Server, SDK, UI, Compositor and Setup, and IntuenceFS). Where the product is meant, this directive gives its full name, or says "the system" or "the project" (item 522, as the Founder session read it). The native formats carry no product name, so no later rename changes them (owner items 523 and 526; the Founder session's items 527 and 528, under item 440). The container is now the Verified Native Binary Format (VNBF).

Revision 7.10 (2026-11-30) named the product ORIGINS OS, in place of Origin OS (items 423 and 424; TASKS item 215).

Revision 7.9 (2026-11-14) gave §49 six SDK areas, and made §70 say the host tools are libraries first and become the Developer tools SDK (decision items 295 to 297; ADR-0011 Amendment 4).

Revision 7.8 (2026-11-13) made the mandatory compiler Rust 1.100.0 stable, in place of 1.99.1, by the owner's instruction and through §15 (decision sheet items 278 and 279).

Revision 7.7 (2026-11-13) made §17 name the revision of the System V x86-64 psABI and what Intuence Operating System takes from it (item 271).

Revision 7.6 (2026-11-11) made §77 point to the roles of §1, in place of 26 engineering agents of its own (item 189).

Revision 7.5 (2026-11-11) replaced the first sentence of §1 with the owner's text for the roles: the lead roles, 100% coverage of approved requirements as the completion target, measured against a versioned requirements matrix, 67 specialist roles with their responsibilities, and 25 engineering requirements that apply to every role. It is the owner's third text of that day, improved by Claude where the owner said "You decide"; the decision sheet lists every change (items 165 and 168).

Revision 7.4 (2026-11-10) added the decisions of the design review (`docs/engineering/DESIGN_REVIEW_2026-11-10.md`, decision sheet items 106–123): how the SDK-only rule is enforced and what the server's GUI rule means (§48), security rules for the GUI (§52), a system threat model (§58), one kernel random-number generator (§59), three more rules for reference code (§3), build rules for the kernel (§13, §14), provisional performance budgets (§53), and how the records themselves land (§6, §79, §82). It also carried two answers on the kernel's random-number generator, accepted the same day with ADR-0016 (items 149 and 151): the standards it is pinned to (§17) and what its health tests are (§59).

Revision 7.3 (2026-11-10) added the Server edition (`docs/adr/ADR-0014-server-edition.md`), every device standard through the SDK (`docs/adr/ADR-0015-device-standards-sdk.md`), the project's own Secure Boot keys as the default (ADR-0002 Amendment 1), rules for the public repository, a stricter hardware scope with the core generation named at boot (ADR-0009 Amendment 1), and Linux and other open-source code as a reference only, kept apart from the code, recorded and read at today's version (§3, §6) (decision sheet items 71–97).

Revision 7.2 (2026-11-09) amended §48 and §70 to match ADR-0011, the native SDK (item 39).

Revision 7.1 (2026-11-07) added the VNBF decisions (`docs/adr/ADR-0001-vnbf.md`) and toolchain and standards corrections (`docs/research/2026-11-07-vnbf.md` §5).

## Where the old texts are kept

v7.12 is kept at `docs/engineering/CLAUDE-v7.12.md`, v7.11 at `docs/engineering/CLAUDE-v7.11.md`, v7.10 at `docs/engineering/CLAUDE-v7.10.md`, v7.9 at `docs/engineering/CLAUDE-v7.9.md`, v7.8 at `docs/engineering/CLAUDE-v7.8.md`, v7.7 at `docs/engineering/CLAUDE-v7.7.md`, v7.6 at `docs/engineering/CLAUDE-v7.6.md`, v7.5 at `docs/engineering/CLAUDE-v7.5.md`, v7.4 at `docs/engineering/CLAUDE-v7.4.md`, v7.3 at `docs/engineering/CLAUDE-v7.3.md`, v7.2 at `docs/engineering/CLAUDE-v7.2.md`, v7.1 at `docs/engineering/CLAUDE-v7.1.md` and v7.0 at `docs/engineering/CLAUDE-v7.0.md`.

v7.13, the last one with this history in its header, is kept at `docs/engineering/CLAUDE-v7.13.md`.
