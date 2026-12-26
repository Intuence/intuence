# TASKS item 429: the program hands on every key that it reads

- **Files:** `tests/kernel/typed-keys/src/main.rs`: `hand_on`, new, and its use in `lent` and `before`
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-26
- **Applicable specifications:** unchanged
- **Architecture decision:** ADR-0013's Amendment 7, F1: every key that reaches a program is judged
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** `cargo xtask boot-typed-keys`, whose ninth step gives the program more keys than its channel has room for
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

Before, the program threw away the keys of its first read, and those that it read before the keyboard thread's round. The kernel's check
now judges each key that a program got, so the program hands on all of them, in every way of running, as `keyboard_read` wrote them.

**If its launcher's queue is full,** it waits for room and sends again. The wait ends when the launcher closes its end of the channel,
which it does with every program, or after 30 seconds. Before, a full queue ended the program with an error.

**`unsafe`:** the program still holds none of its own.
