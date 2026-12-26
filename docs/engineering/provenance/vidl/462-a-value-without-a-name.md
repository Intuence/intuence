# TASKS item 462: a client hands over a value that its definition does not name

- **Files:** `src/direction.rs`, new: which structs the kernel writes; `src/codegen/rust.rs`, `src/codegen/vidl_rt.rs.in`,
  `src/codegen/vidl_rt_reported.rs.in`, new, `src/codegen/c.rs` and `src/codegen/doc.rs`: the types of such a value, which only a
  program's side gets, and the words beside it in the C header and the documents;
  `src/sema.rs` and `src/diag.rs`: the refusal `MixedDirection`; `src/lib.rs`; the tests in `src/tests/definitions.rs`,
  `tests/generated.rs`, `tests/fixtures/calls.iface`, `tests/fixtures/echo.iface`, `tests/programs/fixture_api.rs`,
  `tests/programs/syscall_api.rs` and `tests/programs/two_sides.rs`, new
- **Authoring agent or contributor:** the coordinating session (Claude Opus 5.6), 2026-12-26
- **Applicable specifications:** `docs/spec/VIDL.md` §4.2, §9, §10 and §11, changed with it
- **Architecture decision:** owner item 583; the Founder session's rulings of 2026-12-26 under owner items 440 and 615; ADR-0005
  Amendment 7's F1, with a dated note
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the rule was read and accepted by the Founder session, and what it means for a program's handles and rights was read
  by the Chief Security Architect's session. Both are AI sessions. No person has reviewed this change
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests; seventeen planted faults, each caught by the test that was written for it
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**Before,** a program's generated client refused a result of a system call as soon as an enum or a bits in it had a value without a
name. So a newer kernel could not have given a new kind of object, right, signal or pixel format to an older program: the call would
have failed, and with it whatever stood beside the new value.

**Now** the client hands the value over. An enum comes as `Reported`, which is `Known` or `Unknown` with the number. A bits comes as
`ReportedBits`, whose `known()` and `unknown()` keep the two parts apart. Neither has a default or a conversion that drops the unknown
part. Zero without a name is unknown like any other number.

**What stays strict:** each message on a channel, each argument of a system call, and in a result a `bool` that is neither 0 nor 1,
padding that isn't zero, a wrong length and a count that is too large. The tests show each of these but the last: for the count that
is by reading.

**Which structs the kernel writes** the generator works out from the definition, with no mark in it. A struct with an enum or bits
field that both the kernel and programs write is refused.

**The kernel's own crate keeps its closed types, and has none for a value without a name.** The bytes are the same on both sides. One
test works out by the generator's rule which structs may differ, and compares them with a written list. Another holds that the two
sides differ in that and in the types of a value without a name, and in no other line. A third looks for the names of those types in
every file of the kernel's side. A fourth writes each named value and each named set of rights with the kernel's types and reads it
with a program's.

**The first form** gave the kernel's crate these types as well, though the kernel never used them. It changed the order of seven pieces
of the kernel's file and nothing else that was found; but a change that isn't for the kernel should leave the kernel the same byte for
byte, and then nobody has to show that a difference is harmless.

**A limit:** the kernel's own list of the objects that it has can't be reached from a host test. The test goes over the definition's
kinds of objects, and `intuence-syscalls` tests that the kernel's are the same.
