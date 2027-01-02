# TASKS item 487: each processor starts without a local descriptor table

- **Files:** `framekernel/src/local_table.rs` and `framekernel/src/ipc_proof/local_table.rs`, new: what the case goes by, and the
  case itself; `framekernel/src/ipc_proof.rs`: `prove`, which calls it; `framekernel/src/lib.rs`: the module
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2027-01-01, from its plan of the same day
- **Applicable specifications:** the Intel SDM, version 093, Vol. 3A §7.13, and the AMD64 Architecture Programmer's Manual, Vol. 2
  (24593, rev. 3.46), §8.4.1, for the error code
- **Architecture decision:** none new; ADR-0013, the row "IPC and handles"
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the Chief Security Architect (an AI session) set what the change has to do, and read the change and the records of
  its runs, on 2027-01-01 and 2027-01-02. The coordinating session (an AI session) read the change. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** two new host tests. On 2027-01-02, 1,045 of this crate's passed, with 2 marked as not run by default. The
  kernel boot of `cargo xtask boot-test` passed on QEMU's software processor, on one Mac, and its line says 4 of 4 processors. Five
  planted faults were each caught by the check that was named for them. By then no real processor had run it
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

Each processor starts without a local descriptor table. A program's selector into one is a general protection fault, and the error
code names that selector. "IPC and handles" shows it on every processor that is online.
