# TASKS item 458: GitHub's jobs boot the typed boot, and a test tells which boots they leave out

- **Files:** `src/boot_scenarios.rs`, new: the names of `boot-test`'s scenarios, the filter that chooses among them, and the
  check that `boot-test` makes before its first boot. `src/merge_rule/boots.rs`, new and tests alone: which of them the
  jobs of `ci.yml` boot. `src/merge_rule/shapes.rs`: the new step of `boot-software-cpu`. `src/main.rs`: the new module,
  `boot_test`, and `select_scenarios`. `src/typed_keys.rs`: `chosen`, and its head, which said that CI ran this boot.
  `src/settings.rs`: `is_the_filter`, for tests alone, which says whether a key of `ci.yml` is the filter's variable
- **Authoring agent or contributor:** the coordinating session (Claude Opus 5.6), 2026-12-25
- **Applicable specifications:** none
- **Architecture decision:** TASKS item 458, on the Founder session's word (owner items 440 and 615)
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** No person has reviewed this change
- **Licensing status:** unchanged
- **Test evidence:** on the development Mac, 2026-12-25, in a scratch copy at this commit: Clippy; all of xtask's tests; two
  planted faults, each refused in the planned words; a whole `boot-test` under Intel's IOMMU and one under AMD's; the
  filter `program`; and `boot-bridge`, whose machines come to `boot-test` the way that `boot-matrix`'s do. The pull request
  says what ran on this commit
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**Why the names stand twice.** `boot-test` makes its scenarios from a kernel that it has just built and signed, so a host
test can't ask it for them. The list is a copy, and a copy can go stale. So `boot-test` compares the two each time, for
`boot-matrix`'s machines too, and refuses to boot when they differ. A new scenario then needs its name in the list, and the
host test asks who boots it.

**One rule for the filter.** Whether a filter chooses a scenario was written twice, in `select_scenarios` and in
`typed_keys::chosen`. The host test would have been the third place. Now each of them asks `boot_scenarios::chosen`.

**The list is the same on every machine.** Of the scenarios, the kernel boot and the typed boot are made for the machine, and
their names don't depend on it: a test asks for the first, and the second's is a constant. KVM can't run on the development
Mac. On GitHub's logs of pull request 649's run every `boot-test`, under both IOMMUs, with KVM and without, made these
eleven scenarios, or nineteen when it ran by itself.

**The filter's name stays private.** Only `settings.rs` names the variables, so that none can be handed to a child. The
first form of this change made that one name public, and `only_this_module_names_the_variables` refused it in the first
whole `cargo xtask check`. Now the module answers a question instead, as it does for the product name's guard.

**The host test errs on the side of red.** It knows the three commands by their whole text. A command written another way,
one inside a script of several lines, or one below a filter that stands outside its step counts as booting nothing.
