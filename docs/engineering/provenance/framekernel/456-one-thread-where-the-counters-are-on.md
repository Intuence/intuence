# TASKS item 456: the slowest host test takes one thread where the compiler's counters are on

- **Files:** `src/alpha_page/tests.rs`, the test `a_last_page_that_fits_stays_as_it_is_and_one_that_does_not_gives_way`
- **Authoring agent or contributor:** the coordinating session (Claude Opus 5.6), 2027-01-01
- **Applicable specifications:** none
- **Architecture decision:** TASKS item 456, on the Founder session's word (owner items 440 and 615)
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** No person has reviewed this change
- **Licensing status:** unchanged
- **Test evidence:** on the development Mac, 2027-01-01. Without the counters: 72 threads and 44 s, as before. With them: one thread, and all the
  kernel's 1,041 host tests passed in 448.5 s, where they had taken 2,374 s. Both ways went through 3,400,056 pages. Two planted faults were
  each caught with one thread and with 72: a machine that is left out, and one machine whose last page gives way although it fits. What it saves
  on GitHub's computers isn't measured yet
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**Why.** The test composes 3,400,056 last pages, each twice, and had a thread for each of 72 machines. `cargo xtask coverage` runs it with the
compiler's counters on. The counters are shared by all threads, so the threads get in each other's way there. On the development Mac, without
optimization, this one test took 382 s with one thread. All the kernel's host tests together had taken 2,374 s with the 72. GitHub's step that
measures the coverage had come to 84 min 38 s by 2027-01-01.

**What changes.** Where `LLVM_PROFILE_FILE` is set, one thread takes all machines. `cargo xtask coverage` sets it for every run. Everywhere else
each machine has its own thread as before, since that is the fastest way without the counters.

**What stays.** The same pages, and the same questions for each. The test ends with the number of pages that it went through and how many
gave way at which step, and both are compared with fixed numbers. So a machine that is left out fails it.

**What this does not do.** It doesn't change the command that measures, nor the file that CI runs, nor any limit.
