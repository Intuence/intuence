# Requirements matrix: PART XX, Required implementation workflow

One row for each statement of CLAUDE.md in §83 to §85. The columns and their rules are in [README.md](README.md), and `cargo xtask requirements-gate` holds this file to them and to the directive.

| ID | Requirement | Kind | Scope | Owner | State | Implementation | Acceptance | Evidence | Env | Review | Limitations | Decided by |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| S83-01 | Follow: 1. Inspect existing implementation. | rule | eng/host | 28 | not-started | - | - | - | - | none | - | - |
| S83-02 | Follow: 2. Verify current applicable standards. | rule | eng/host | 28 | not-started | - | - | - | - | none | - | - |
| S83-03 | Follow: 3. Read relevant ADRs. | rule | eng/host | 28 | not-started | - | - | - | - | none | - | - |
| S83-04 | Follow: 4. Identify source ownership. | rule | eng/host | 28 | not-started | - | - | - | - | none | - | - |
| S83-05 | Follow: 5. Specify behavior and invariants. | rule | eng/host | 28 | not-started | - | - | - | - | none | - | - |
| S83-06 | Follow: 6. Define tests. | rule | eng/host | 28 | not-started | - | - | - | - | none | - | - |
| S83-07 | Follow: 7. Implement original Rust source. | rule | eng/host | 28 | not-started | - | - | - | - | none | - | - |
| S83-08 | Follow: 8. Compile with the approved toolchain. | rule | eng/host | 28 | not-started | - | - | - | - | none | - | - |
| S83-09 | Follow: 9. Run relevant tests. | rule | eng/host | 28 | not-started | - | - | - | - | none | - | - |
| S83-10 | Follow: 10. Investigate failures. | rule | eng/host | 28 | not-started | - | - | - | - | none | - | - |
| S83-11 | Follow: 11. Review unsafe code. | rule | eng/host | 28 | not-started | - | - | - | - | none | - | - |
| S83-12 | Follow: 12. Review security. | rule | eng/host | 28 | not-started | - | - | - | - | none | - | - |
| S83-13 | Follow: 13. Benchmark when applicable. | rule | eng/host | 28 | not-started | - | - | - | - | none | - | - |
| S83-14 | Follow: 14. Review maintainability. | rule | eng/host | 28 | not-started | - | - | - | - | none | - | - |
| S83-15 | Follow: 15. Verify compatibility. | rule | eng/host | 28 | not-started | - | - | - | - | none | - | - |
| S83-16 | Follow: 16. Integrate. | rule | eng/host | 28 | not-started | - | - | - | - | none | - | - |
| S83-17 | Follow: 17. Record source provenance. | rule | eng/host | 28 | not-started | - | - | - | - | none | - | - |
| S83-18 | Follow: 18. Save durable task state. | rule | eng/host | 28 | not-started | - | - | - | - | none | - | - |
| S83-19 | No implementation is complete merely because source code was generated. | rule | eng/host | 28 | not-started | - | - | - | - | none | - | - |
| S84-01 | Immediately: 1. Inspect actual repository state. | build | eng/host | 28 | removed | - | - | - | - | none | Revision 7.14 took out §84's list of first steps. Row S1-06 asks for this in every session. | 606 |
| S84-02 | Immediately: 2. Check Rust 1.100.1 availability. | build | eng/host | 28 | removed | - | - | - | - | none | Revision 7.14 took out §84's list of first steps. Rows S8-02 and S9-01 hold it, with their evidence. | 572, 606 |
| S84-03 | Immediately: 3. Verify Cargo and cross-compilation targets. | build | eng/host | 28 | removed | - | - | - | - | none | Revision 7.14 took out §84's list of first steps. Rows S9-02, S9-03, S9-07 and S9-08 hold it, with their evidence. | 606 |
| S84-04 | Immediately: 4. Verify QEMU/OVMF. | build | eng/host | 28 | removed | - | - | - | - | none | Revision 7.14 took out §84's list of first steps. The boot tests of row S72-08 run on both. | 606 |
| S84-05 | Immediately: 5. Verify linker operation on Apple Silicon. | build | eng/host | 28 | removed | - | - | - | - | none | Revision 7.14 took out §84's list of first steps. Row S10-03 holds it, with its evidence. | 606 |
| S84-06 | Immediately: 6. Initialize the minimum required workspace. | build | eng/host | 28 | removed | - | - | - | - | none | Revision 7.14 took out §84's list of first steps. Row S82-01 holds it. | 606 |
| S84-07 | Immediately: 7. Create canonical Intuence Operating System versioning. | build | eng/host | 25 | removed | - | - | - | - | none | Revision 7.14 took out §84's list of first steps. Row S62-01 holds it, and is done. | 606 |
| S84-08 | Immediately: 8. Create research and provenance records. | build | eng/host | 28 | removed | - | - | - | - | none | Revision 7.14 took out §84's list of first steps. Rows S6-01 and S79-07 hold it. | 606 |
| S84-09 | Immediately: 9. Implement the first UEFI bootloader. | build | both/hw | 7 | removed | - | - | - | - | none | Revision 7.14 took out §84's list of first steps. Row S19-01 holds it, with its evidence. | 606 |
| S84-10 | Immediately: 10. Implement initial Framekernel entry. | build | both/hw | 3 | removed | - | - | - | - | none | Revision 7.14 took out §84's list of first steps. Row S82-02 holds it. | 606 |
| S84-11 | Immediately: 11. Build a QEMU boot image. | build | eng/host | 28 | removed | - | - | - | - | none | Revision 7.14 took out §84's list of first steps. Row S72-08 holds it, and is done. | 606 |
| S84-12 | Immediately: 12. Execute and capture boot tests. | build | eng/emu | 28 | removed | - | - | - | - | none | Revision 7.14 took out §84's list of first steps. Row S72-08 holds it, and is done. | 606 |
| S84-13 | Immediately: 13. Implement host-testable native-format parsers in independent tasks. | build | both/hw | 18 | removed | - | - | - | - | none | Revision 7.14 took out §84's list of first steps. Rows S43-14 and P9-02 hold it, with their evidence. | 606 |
| S84-14 | Immediately: 14. Start SMP/topology architecture development. | build | both/hw | 4 | removed | - | - | - | - | none | Revision 7.14 took out §84's list of first steps. Rows S24-06 and S24-10 hold it, with their evidence. | 606 |
| S84-15 | Immediately: 15. Record actual results and failures. | rule | eng/host | 28 | removed | - | - | - | - | none | Revision 7.14 took out §84's list of first steps. Rows S79-10 and S85-16 hold it. | 606 |
| S84-16 | Immediately: 16. Continue to the next safe, unblocked engineering task. | rule | eng/host | 28 | removed | - | - | - | - | none | Revision 7.14 took out §84's list of first steps. Row S1-06 holds it. | 606 |
| S84-17 | Do not stop after writing plans. | rule | eng/host | 28 | not-started | - | - | - | - | none | - | - |
| S84-18 | Exception: ABI and format decisions (ADRs) require owner approval before they are Accepted. Agents may build host-testable parsers against a Proposed specification, but must not ship them. | rule | eng/host | 28 | not-started | - | - | - | - | none | - | - |
| S85-01 | Report: Actual source code implemented. | rule | eng/host | 28 | removed | - | - | - | - | none | Revision 7.14 put one short form in place of the list of fields: row S85-17. | 606 |
| S85-02 | Report: Files changed. | rule | eng/host | 28 | removed | - | - | - | - | none | Revision 7.14 put one short form in place of the list of fields: row S85-17. | 606 |
| S85-03 | Report: Build commands. | rule | eng/host | 28 | removed | - | - | - | - | none | Revision 7.14 put one short form in place of the list of fields: row S85-17. | 606 |
| S85-04 | Report: Compiler version. | rule | eng/host | 28 | removed | - | - | - | - | none | Revision 7.14 put one short form in place of the list of fields: row S85-17. | 606 |
| S85-05 | Report: Test commands. | rule | eng/host | 28 | removed | - | - | - | - | none | Revision 7.14 put one short form in place of the list of fields: row S85-17. | 606 |
| S85-06 | Report: Test results. | rule | eng/host | 28 | removed | - | - | - | - | none | Revision 7.14 put one short form in place of the list of fields: row S85-17. | 606 |
| S85-07 | Report: Security review. | rule | eng/host | 28 | removed | - | - | - | - | none | Revision 7.14 put one short form in place of the list of fields: row S85-17. | 606 |
| S85-08 | Report: Performance results. | rule | eng/host | 28 | removed | - | - | - | - | none | Revision 7.14 put one short form in place of the list of fields: row S85-17. | 606 |
| S85-09 | Report: Research decisions. | rule | eng/host | 28 | removed | - | - | - | - | none | Revision 7.14 put one short form in place of the list of fields: row S85-17. | 606 |
| S85-10 | Report: Source provenance. | rule | eng/host | 28 | removed | - | - | - | - | none | Revision 7.14 put one short form in place of the list of fields: row S85-17. | 606 |
| S85-11 | Report: Architecture changes. | rule | eng/host | 28 | removed | - | - | - | - | none | Revision 7.14 put one short form in place of the list of fields: row S85-17. | 606 |
| S85-12 | Report: Unified-version consistency. | rule | eng/host | 28 | removed | - | - | - | - | none | Revision 7.14 put one short form in place of the list of fields: row S85-17. | 606 |
| S85-13 | Report: Git commit information. | rule | eng/host | 28 | removed | - | - | - | - | none | Revision 7.14 put one short form in place of the list of fields: row S85-17. | 606 |
| S85-14 | Report: Known limitations. | rule | eng/host | 28 | removed | - | - | - | - | none | Revision 7.14 put one short form in place of the list of fields: row S85-17. | 606 |
| S85-15 | Report: Next tasks. | rule | eng/host | 28 | removed | - | - | - | - | none | Revision 7.14 put one short form in place of the list of fields: row S85-17. | 606 |
| S85-17 | Report in one form, of at most twelve lines: Done, In flight, Blocked on, Next, Not verified (owner item 442). | rule | eng/host | 28 | not-started | - | - | - | - | none | - | 442, 606 |
| S85-16 | Never fabricate test results or implementation status. | rule | eng/host | 28 | not-started | - | - | - | - | none | - | - |
