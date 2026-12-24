# TASKS item 437: a gate holds every step of CI's workflow, and the last job's judge looks at the files itself

- **Files:** `src/merge_rule.rs`: `judged_problems`, `files_problems`, `gate`, `run`, `SITE_STEPS`. New: `src/merge_rule/plain.rs`,
  `tree.rs`, `shapes.rs`, `held.rs`, `fixed.rs`, `ran.rs` and `forms.rs` (tests). `src/merge_rule/tests.rs`. `src/supply_chain.rs`:
  `job_problems`, with its test. `src/kani.rs`: comments alone. `.github/ci/merge-rule.sh` and `.github/workflows/ci.yml` (the
  order of `site`'s steps)
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-23 and 2026-12-24
- **Applicable specifications:** GitHub's documentation of workflow files; YAML 1.2.2 (line ends, comments, plain scalars);
  Cargo's book (configuration: aliases, runners); rustup's book (toolchain files). All read on 2026-12-23, and GitHub's also on
  2026-12-24
- **Architecture decision:** TASKS item 437, on the Founder session's word (owner items 440 and 615). The Chief Security
  Architect session set what the judge has to hold, for SF-56
- **Source dependencies:** unchanged. The reader of YAML is this module's own, and reads a small part of the language alone
- **Toolchain requirements:** unchanged
- **Code review:** the Founder session's, also an AI session: the whole change, by reading, at the last draft. It ran none of it.
  The Chief Security Architect session's, also an AI session: every changed line, by reading, at draft 4 and then the difference
  to this commit. It ran none of it. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** lane B's runs on the development Mac, 2026-12-24, in clones of their own. `controls-3`, at `93e2f4d7`: each
  of 26 rules taken out once, and each time the tests named for it beforehand failed in the planned words. Since then only
  comments changed in the item's code. `trial-4`, on this commit's code: 929 edits of 106 forms, each alone, against the gates and
  the judge. Each came out as planned: 507 were refused by the gate and by the judge, 412 by a gate alone, and 10 are free. One
  of the 10 is eight others together, and it also passed xtask's 1421 host tests and its 31 quick gates. 25 of the edits are no
  YAML at all and show less than the others. `cargo xtask check` runs on the pull request's last commit, and the pull request
  says how it ended
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**Why.** A job of CI counts as passed when none of its steps failed. A step that is skipped, that may fail unseen or that runs
another command leaves its job green. The gates that read the workflow file looked for some such lines and compared single
lines. So other forms passed them. This is SF-56.

In a trial on a copy of `5067f416` with TASKS item 436's change, 31 forms were put into the jobs of `ci.yml`, 366 edits in all. Of
these, 102 passed the gates and host tests (one of them changes nothing), 87 were refused, and 177 weren't settled and are taken
as open. None of the forms that a script can recognise was ever on `main`, by the Chief Security Architect session's search of
every version of these files up to `93e2f4d7`. Since then one line of them changed: the repository's name in
`public-index.yml` (TASKS item 453).

**What holds now, in every file under `.github/`:**

- It is an ordinary file with a plain name, and holds printable ASCII, line feeds and `§` alone. So a line for a reader is a
  line for YAML.
- A workflow keeps to plain YAML: a mapping or a list with one key or value on each line, each key once in its mapping, and
  blocks of several lines for `run:` alone. Anything else is refused, whether YAML allows it or not. So there is
  little left that the gate and GitHub could read differently.
- Each action stands at a full commit hash, and at one hash in all files.
- What stands below a checkout's `with:` is one of two texts. Neither has a `ref:` or a `repository:`, so each
  checkout fetches the change and nothing else.

**`ci.yml`, step by step.** `SHAPES` lists the head of 13 jobs and each of their steps in one line: its command, or its action,
and every other key that it has. A step added, taken out, written twice or moved is refused like one that is changed. The four
jobs whose result decides (`changes`, `check`, `site` and `merge-rule`) and the lines before the jobs are held as whole texts.
`kani` is held by `kani-gate`.

**Who asks.** The gate is part of the change that it looks at, and a skipped gate refuses nothing. So the last job's judge,
which is built, for a pull request, from the branch merged into, looks as well. It reads the commit that the jobs checked out,
by git, and refuses a change of:

- the four jobs that decide, the lines before the jobs, and the list of workflow files;
- a right to write that isn't one of today's three, and a job that could be shown by the required check's name;
- `.cargo/config.toml`, `rust-toolchain.toml` and `install-rust.sh`, which say what `cargo xtask` is.

It refuses another file named `.gitattributes`, `rust-toolchain` or `rust-toolchain.toml`, and another in a `.cargo` folder,
wherever it stands. One of them is a second toolchain file, `rust-toolchain`: where both stand, rustup warns and takes that one.

`.cargo/userspace.toml` has to be there and to be an ordinary file, and no more is asked of it here. The build-settings gate
(TASKS item 351) holds what's in it: flag lists for targets and nothing else, and no flag that names overflow checks or debug
assertions.

It names what the change touches of these files, of `.github/`, and of the root's and xtask's `Cargo.toml`, so that a reader
knows where to begin.

**The scripts.** `SCRIPTS` has the SHA-256 of each file under `.github/ci/`. A changed script needs its new line there, and
the refusal prints it.

**A change that the judge refuses** needs two pull requests: the first gives the judge the new text beside the old one, and the
second makes the change. The gate prints how many texts there are, so a list that grew shows.

**`site`.** The public index's own tests run behind the four gates now. They run a program of the change's own, which could
have changed what the gates read.

**cargo-deny's jobs.** Their gate ended the job at an empty line or a comment. A key of the job behind one of them passed. It
reads on now.

**From TASKS item 436.** Two reasons go back into `kani.rs`'s comments: YAML ends a line at characters that Rust's `str::lines` passes
over, and a comment with fewer spaces than the job's own lines doesn't end the job. That item's gate had three mistakes in a
draft, found by reading and never on `main`. Each is an edit of the test `the_job_is_the_text_the_gate_knows` now:

- a line with a no-break space was taken for an empty one;
- the job ended at a comment with two spaces and a letter outside ASCII, so a `defaults:` behind it passed;
- the first `  kani:` in the file was taken, also one in a text of several lines in the workflow's `name:`.

**What GitHub hasn't shown.** The judge of this change's own pull request is built from `main`, so it is the old one. The new one
looks at files for the first time in `main`'s run after the merge. That it refuses a changed workflow was tried on commits in a
clone, and on no pull request.

**What this does not hold:**

- **Whoever merges looks at `check` as well as at `merge rule`, and takes the list of touched files from git and not from a
  job's log.** A pull request's own workflow file, scripts and gates judge it (TASKS item 229), so for a change of one of them neither
  colour is enough: a reader has to see it (`CONTEXT_PROTOCOL.md`, "A request names every changed file under `.github/`").
- The change's own code, xtask's above all, each `Cargo.toml`, and `.gitignore`. The judge names the root's and xtask's
  `Cargo.toml` when they are touched.
- A changed text inside a block that is there today, `fuzz`'s apart, which has tests of its own.
- A new hash for an action in every place at once. The judge refuses it for the two actions of the jobs that decide.
  Nothing compares a hash with its version's tag. Whoever reads the change does.
- The values below the `with:` of `upload-artifact`, and of `processor-sweep.yml`'s two downloads.
- What a step or a script starts outside `.github/`, for example `developer-tools/toolchain/verify.sh`,
  `developer-tools/bench/windows/collect-firmware.ps1` and `tests/verus/check.py`.
- `boot-software-cpu`, `boot-real-cpu` and `processors` never check that the job left the checkout as committed. The other 15
  jobs do. The list holds these three as they are.
- The conditions and commands of the five other workflow files, cargo-deny's job in `advisories.yml` apart, which its own gate
  holds. The last job asks for none of their results.
- What is set on GitHub itself. No file in a repository shows it, so neither the gate nor the judge can read it.
- The name of a step or a job, unless the job could be shown as `merge rule`, and a time limit that can only turn a job red.
- **When GitHub ends a runner or an action's version** that one of the four jobs names, the first of the two pull requests has
  to be on `main` before that day. If the first isn't on `main` by then, no pull request can pass.

**A pull request that somebody pushed to while its run started** is refused by the old run, since its checkout doesn't hold the
last commit. The newer run counts.
