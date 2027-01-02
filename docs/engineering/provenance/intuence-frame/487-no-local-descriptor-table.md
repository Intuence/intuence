# TASKS item 487: each processor starts without a local descriptor table

- **Files:** `framekernel/frame/src/cpu.rs`: `load_tables`; `framekernel/frame/src/proof_programs.rs`: one more step of the
  interpreter of the proofs' programs, and `AC`
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2027-01-01, from its plan of the same day
- **Applicable specifications:** the Intel SDM, version 093, Vol. 2A, LLDT; the AMD64 Architecture Programmer's Manual, Vol. 2
  (24593, rev. 3.46), §4.6.3
- **Architecture decision:** none new. A local descriptor table would need a decision record first
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the Chief Security Architect (an AI session) set what the change has to do, and read the change and the records of
  its runs, on 2027-01-01 and 2027-01-02. The coordinating session (an AI session) read the change. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the kernel boot of `cargo xtask boot-test` passed on QEMU's software processor, on one Mac, on 2027-01-02, and its line
  says 4 of 4 processors. Three of the planted faults that `framekernel`'s entry counts are in this crate, and each was caught. By then no
  real processor had run it
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

Each processor starts without a local descriptor table. A program's selector into one is a general protection fault, and the error
code names that selector. "IPC and handles" shows it on every processor that is online.
