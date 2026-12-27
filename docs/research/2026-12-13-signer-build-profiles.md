# Research ledger: which build of the host signer signs, under three fixes for SF-39

| | |
|---|---|
| Date | 2026-12-13 |
| Question | For TASKS item 346 (SF-39), three fixes were put: a dev profile without debug assertions for the host signer, signing through a release build, and the assertions under test only. For each, this entry answers five questions. (i) Which build signs in `cargo xtask`, and in a dev build of `vnbf-pack`'s command line? (ii) Can the §59 lint and TASKS item 339's check read exactly that build's code? (iii) What happens to the tests that rely on the assertions? (iv) What does it cost? (v) Does it need a directive or owner change? It then recommends one fix. Asked by the coordinating session on the Founder session's word under owner item 440 |
| Method | Records and configuration at `main` `b54390b7`: the root `Cargo.toml`; `.cargo/config.toml`; the manifests of `xtask` and `vnbf-pack`; `Cargo.lock`; S59-06; CLAUDE.md §59 and §70; ADR-0011 Amendment 4 T1; and TASKS items 22 and 339. SF-39 and its Rulings row were read in role 16's local commit `b2154fd7`. Cargo's, rustc's and the standard library's documentation for 1.100.0 was read on doc.rust-lang.org the same day (§1). Cargo's behaviour was measured on a two-crate workspace in the session's scratch space, outside the repository (§4). Lane A's count of the signer's dev library is cited as the coordinating session quoted its plan for TASKS item 339 |
| Limits kept | No source of the signer, the packer or `xtask` was opened. Nor were `xtask`'s `main.rs`, any closed file, anything under `coverage/`, or lane A's plan file. The signer's code is named here in words only |
| Rulings | None here. The choice is the Founder session's |
| Reviewed by | **No person has reviewed this ledger.** |
| Other sources | None. No source of Cargo, rustc or any operating system was opened (CLAUDE.md §3) |

## 1. Sources

All were read on 2026-12-13, for the pinned toolchain's version 1.100.0:
- **The Cargo Book, "Profiles".** <https://doc.rust-lang.org/1.100.0/cargo/reference/profiles.html>
- **The rustc book, "Codegen options".** <https://doc.rust-lang.org/1.100.0/rustc/codegen-options/index.html>
- **The documentation of `core::intrinsics::ub_checks`.** <https://doc.rust-lang.org/1.100.0/core/intrinsics/fn.ub_checks.html>
- **The Unstable Book, "ub-checks".** <https://doc.rust-lang.org/1.100.0/unstable-book/compiler-flags/ub-checks.html>
- **The Reference, the `inline` attribute.** <https://doc.rust-lang.org/1.100.0/reference/attributes/codegen.html>

## 2. What the documents say

- **Where profiles come from.** Cargo reads profiles only from the workspace root's manifest. A configuration file or an environment variable overrides them.
- **Which profile each command uses.**
  - `cargo run`, `build`, `check` and `rustc` use `dev`.
  - `cargo test` uses `test`, which inherits from `dev`.
  - `--release` selects `release`, and `bench` inherits from it.
  - A built-in `debug` profile also inherits from `dev`.
  - The chosen profile applies to every target and every dependency in the build.
- **Package overrides** may set every setting except `panic`, `lto` and `rpath`.
- **Generic code is compiled where it is used.** It is compiled in the crate that instantiates it, with that crate's settings. At opt-level 2 or 3, a crate neither shares its generic instances nor reuses another crate's (Cargo's "Overrides and generics"). Core's documentation says the same of generic functions and functions marked `#[inline]`: they are compiled in the crate that uses them.
- **Debug assertions and overflow checks.** rustc turns debug assertions on by default only at opt-level 0, and overflow checks follow debug assertions unless they are set. Cargo's `dev` profile sets both on. Its `release` profile sets both off, and this project's release profile turns overflow checks back on.
- **Codegen units and LTO.**
  - Without a setting, rustc uses 256 codegen units for an incremental build and 16 otherwise.
  - rustc's text says incremental compilation inhibits some optimisations.
  - With more than one unit and optimisation on, rustc runs thin LTO across the crate's own units. With one unit it runs none.
- **UB checks.**
  - The standard library's precondition checks follow `-C debug-assertions` by default (Unstable Book). The flag that changes them is unstable; its default follows the stable one.
  - In generic and `#[inline]` code they are decided in the crate that compiles that code (core's documentation).
  - A failed check ends in a non-unwinding panic. That is a different entry from the plain panic that lane A counted.

## 3. What the records say

- **The alias.** `cargo xtask` is `cargo run` with no profile flag (`.cargo/config.toml`, line 2), so the `dev` profile.
- **Signing in process.** `xtask` signs in its own process, through the packer's library (`xtask`'s manifest, lines 23–28). It starts no first-party program: ADR-0011 Amendment 4 T1, held by `host-tools-gate`, and CLAUDE.md §70.
- **The signer's dev settings.** The only override is `opt-level = 3` (`Cargo.toml`, lines 200–201). The rest are `dev`'s defaults:
  - debug assertions and overflow checks on;
  - incremental compilation;
  - 256 codegen units, with thin LTO across them;
  - full debug info.
- **The release profile.** It sets one codegen unit and overflow checks (lines 182–189). The rest are `release`'s defaults: opt-level 3, no debug assertions, no incremental compilation, no debug info.
- **The signer's dependency.** Its only dependency is `intuence-crypto` (`Cargo.lock`). That crate's dev settings are also `opt-level = 3` alone (lines 194–195), so its debug assertions are on in `dev`.
- **What the two checks read.**
  - The §59 lint reads the Ed25519 signer's release assembly on the host's architecture (S59-06).
  - TASKS item 339 emits release assembly for both architectures, with no link (its entry).
  - Neither reads the `dev` build.
- **What the dev library holds.** Lane A counted, by names and counts only:
  - 17 calls of the plain panic entry, from the signer's 11 debug assertions;
  - the 2 overflow checks the release build holds as well.
- **The tests that run the assertions.** TASKS item 22 records the signer's 18 tests and the packer's 159 passing in `dev` with the assertions on, none firing.
- **Role 16's point 3.** The profile that signs is to be the profile that is checked, for `xtask` and a dev build of the command line alike, with a gate and a control.
- **The keys.** Every key passing through these builds is a test key (SF-39's Rulings row, 2026-12-13).

## 4. What was measured

- **The workspace.** A library holding one debug assertion, and a binary that depends on it. The binary also lists the library as a dev-dependency with a feature.
- **The tools.** Cargo 1.100.0 (`3acc79c0c 2026-11-05`) and rustc 1.100.0 on `aarch64-apple-darwin`, with `-v` printing every rustc command.

The results:
- **M1.** The override with `debug-assertions = false` added beside `opt-level = 3`:
  - The library's dev compile has assertions off and overflow checks on, with debug info and incremental compilation still on.
  - Under `cargo test` of the binary, the library was compiled the same way. The `test` profile inherits the `dev` override, so its assertions are off in tests too.
- **M2.** The same override with `codegen-units = 1`, `incremental = false` and `debug = false` added: the library's dev rustc command equals its release command. Only the hash that Cargo gives each profile's build for symbol names differs.
- **M3.** With a second override, `debug-assertions = true` in `[profile.test.package.<name>]`, `cargo test` of the binary compiled the library with assertions on. It kept the `dev` override's other settings.
- **M4.** The built-in `debug` profile reused the `dev` build's artifacts, so it compiles with the `dev` override.
- **M5.** A feature turned on only by a dev-dependency was on under `cargo test` and off under `cargo build` (resolver 3).

**Not measured:**
- whether two compiles of the signer whose commands differ only in that hash give the same instructions;
- whether also emitting assembly changes any instruction;
- any build time in the project.

## 5. The three fixes

### Fix 1: a dev profile without debug assertions for the signer

- **(i) Which build signs.** `cargo xtask` and a dev build of the command line both use the signer at opt-level 3, with debug assertions off and overflow checks on. The signer keeps `dev`'s incremental compilation, its 256 units with LTO across them, and full debug info (M1). A release build of the command line uses the release profile.
- **(ii) Can the checks read it?** No. The opt-level, assertion and overflow-check settings are release's, but the units, incremental compilation and LTO are not, and these shape the code (§2). TASKS item 22's record shows the signer's branch counts moving with layout alone. There are two ways to read exactly that build:
  - The override also takes one unit, no incremental compilation and no debug info. M2 shows the dev command then equals release's.
  - The checks also emit the `dev` build, which doubles their compile cost.
- **(iii) The tests.** The `test` profile inherits the override (M1). So the 11 assertions stop running in every `cargo test` build, including the signer's 18 tests and the packer's 159. S59-06's words "held by debug assertions in the tests" would become false. A test-profile override turns them back on (M3).
- **(iv) Cost.** Almost none, since the signer is already optimised in `dev`. Nothing changes for contributors.
- **(v) Directive or owner change.** None. It changes the root manifest's profile tables, as TASKS item 22 changed `[profile.release]`, and leaves CLAUDE.md and `rust-toolchain.toml` alone.

### Fix 2: signing through a release build

It has two forms. In form (a), the alias builds `xtask` in `release`. In form (b), `xtask` would start a release build of the command line to sign. T1 forbids (b): `xtask` calls the libraries and starts no first-party program. So (b) would need an amendment to ADR-0011 Amendment 4 and to CLAUDE.md §70's wording, both the owner's. Only (a) is answered below.

- **(i) Which build signs.** `cargo xtask` uses the release profile, for the signer and for everything else `xtask` links. A dev build of the command line is unchanged: it is today's dev build, debug assertions included.
- **(ii) Can the checks read it?**
  - **For `xtask`, yes.** The checks read the profile that signs, provided they emit for the triple `xtask` runs on.
  - **For the command line, no.** One way to cover it is for the command line to refuse to sign when its signer has debug assertions on. That refusal sees only that one setting, not the units or incremental compilation. The other way is to add Fix 1's override, or the fourth fix's, as well.
- **(iii) The tests.** Unchanged. `cargo test` still uses the `test` profile, so the assertions run as today. But `xtask`'s own runs lose every crate's debug assertions, not only the signer's. That covers the packer's, VNBF's and the others', in every build and boot `xtask` drives.
- **(iv) Cost.** The highest of the three, though not measured here.
  - **What compiles in release.** `xtask` and every crate it links: the kernel crate's host build, the interface generator, the packer, the alpha package, the N-version comparison, the AML interpreter and the ACPI tables. They compile at opt-level 3, in one unit, without incremental compilation.
  - **When.** On every contributor's first `cargo xtask`, after every edit to `xtask`, and on every CI job that runs it.
  - **Other effects.** Backtraces from `xtask` lose file and line. The command stays `cargo xtask`, but its build moves to `target/release`.
- **(v) Directive or owner change.** Form (a) needs none, only the alias in `.cargo/config.toml`. Form (b) needs one, as above.

### Fix 3: assertions only under test

- **(i) Which build signs.** `cargo xtask` and a dev build of the command line both use the dev build as today, but without the signer's own bound assertions. Test-only compilation applies only when the signer's own crate is built as its test harness. Everything else stays as today:
  - the profile's debug assertions on;
  - 256 units, incremental compilation and LTO.

  A release build of the command line uses the release profile.
- **(ii) Can the checks read it?** No, for three reasons:
  - The units, incremental compilation and LTO differ, as in Fix 1.
  - The profile still has debug assertions on. So the standard library's precondition checks, compiled into the signer and into `intuence-crypto`, stay in (§2). Lane A's count of the plain panic entry does not cover them.
  - `intuence-crypto` keeps its own assertions.

  Reading exactly that build would still need Fix 1's override, extended as M2 shows.
- **(iii) The tests.** The assertions would run only in the signer's own unit tests. The packer's 159 tests would lose them, because they link the library built without test-only compilation, and so would any of the signer's tests in a separate test folder. This entry did not read whether the signer's 18 tests are unit tests or such separate tests. A feature that only the packer's and `xtask`'s dev-dependencies turn on would keep the assertions in their tests (M5). Its cost is a feature that a `--features` flag could also turn on in a build that signs.
- **(iv) Cost.** No build cost. It needs a change in the signer's source, which is lane A's, and its review. Nothing changes for contributors.
- **(v) Directive or owner change.** None.

## 6. A fourth fix, recommended

**The signer's dev settings become release's, with the assertions back on for tests.** Two changes in the root manifest:
- `[profile.dev.package.vnbf-sign]` takes:
  - `opt-level = 3`, `debug-assertions = false` and `overflow-checks = true`;
  - `codegen-units = 1`, `incremental = false` and `debug = false`.
- `[profile.test.package.vnbf-sign]` takes `debug-assertions = true`.

The five questions:
- **(i) Which build signs.** `cargo xtask` and a dev build of the command line use the signer as the release build compiles it (M2), whatever profile the rest uses. The built-in `debug` profile inherits this (M4). A release build uses the release profile. Tests use the `test` profile, with the assertions on (M3).
- **(ii) Can the checks read it?** Yes, for the signer's own code.
  - The checks keep reading the release build. The `dev` compile's command matches release's except for the symbol hash (M2), so TASKS item 339 need not switch profiles.
  - One premise is left: that equal commands give equal instructions. A gate's control can show it once on the signer itself, by comparing its dev assembly with its release assembly, as TASKS item 22 compared release with `main` by hand.
- **(iii) The tests.** The assertions stay on in every `cargo test` build (M3): the 18 tests and the 159 run them as today. S59-06's words become true.
- **(iv) Cost.** After an edit, the signer alone recompiles in one unit without incremental compilation. Nothing changes for contributors.
- **(v) Directive or owner change.** None. Only the root manifest changes.

**The gate.**
- **What it reads.** The root `Cargo.toml` and `.cargo/config.toml`.
- **When it fails.**
  - In some profile through which `xtask` or the command line can be built, the signer's settings differ from release's in opt-level, units, incremental compilation, debug assertions, overflow checks or debug info. Those profiles are `dev`, `debug`, `release`, `bench` and any profile the manifest defines; the `test` profile is excluded.
  - The alias names another profile.
  - The checkout's configuration defines a profile.
- **The control.** Today's configuration fails it.
- **A second control.** An override that turns assertions on in the `debug` profile also fails it.

**Why this one.**
- It is the only one of the four that covers both builds exactly.
- It keeps the tests' assertions, costs one crate's compile, and needs no source change and no directive change.
- Fix 1 as written turns the assertions off in tests and leaves the units.
- Fix 2 leaves the command line and costs the most.
- Fix 3 leaves the units, and the effects of the debug-assertion setting beyond the signer's own assertions.

## 7. What stays unresolved

- **Generic or inline code.** Any of the signer's secret-handling code that is generic or marked `#[inline]` is compiled in the crate that calls it, with that crate's settings (§2). That holds under every fix. Under the fourth, those crates are the packer and `xtask`, at `dev`'s opt-level 0 with UB checks on. Neither check reads that code. Whether any such code exists is for lane A to say from the source; it was not read here. If it does, the gate also needs the signer's secret-handling entry points to be neither generic nor inline.
- **`intuence-crypto`.** It is the signer's one dependency, and its dev build has debug assertions on. Neither the records read here nor the checks say whether its hashing of secret material is in the checks' scope. If it is, the same two overrides apply to it, and its tests keep their assertions through the test override. That is role 16's question.
- **Settings from outside the repository.** Environment variables (`CARGO_PROFILE_*` and `CARGO_INCREMENTAL`) and configuration files outside the checkout can change the profile that signs, and the one the checks read. The gate reads only the repository's files.
  - `xtask` already refuses `RUSTFLAGS` and the compiler variables (`.cargo/config.toml`, lines 9–13). It could refuse these variables the same way before it signs.
  - As today, it does not look for configuration files outside the checkout.
- **The triples.** Reading exactly the build that signs also means emitting for each host triple that signs: the Mac's `aarch64-apple-darwin`, and each CI runner's. What TASKS item 339 emits for is its plan's matter and was not read here.
- **The signer's 18 tests.** Whether they are unit tests or separate test files matters for Fix 3 only. It was not read.
- **Build times.** No build time was measured in the project. Fix 2's cost would need a build under the turn lock.
