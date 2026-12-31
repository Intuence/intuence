# Test trust store: TEST KEYS ONLY

The four files are the public halves (32 and 2,592 bytes, raw) of two **test** keys:

- `TEST-ONLY-system-kernel.ed25519` and `.mldsa87`: a `system-kernel` key, for the kernel's image;
- `TEST-ONLY-system-boot-program.ed25519` and `.mldsa87`: a `system-boot-program` key, for the
  first program's image (ADR-0002 Amendment 8, F2).

**Neither is a release key, and neither must ever sign anything real.** Their private halves are
derived from public text, so anyone can recompute them. They exist so that the boot tests can prove
the signature paths end to end (ADR-0002 B2 step 3 and Amendment 8, errata V4).

A loader built with the Cargo feature `test-trust-store`, or with `developer-mode`, which
includes it, compiles these keys in and says so on every boot:

```text
intuence-boot: TEST trust store: this loader trusts a development key and must never ship
```

A loader built without those features has an empty trust store and refuses every kernel and every
program: the safe failure, until the system's own root and kernel keys exist. A build that holds these keys
cannot be built with a non-zero build number (`intuence-version.toml`), which release
engineering sets, so a released loader cannot hold them.

No private key is stored in this repository, and none is written to disk by the boot tests.
`cargo xtask boot-test` derives the private keys in memory, with `vnbf-pack`'s library, from the
texts `TEST_KEY_TRUSTED` in `developer-tools/xtask/src/main.rs` and `TEST_KEY` in
`developer-tools/xtask/src/first_program.rs`, signs with them in memory, and
checks that their public halves match these files (ADR-0011 Amendment 4, T1; TASKS item 60, which
ended the key file it wrote under `target/xtask/test-keys/`).

**Fixed bytes, for these two test keys only.** An ML-DSA signature takes 32 bytes from whoever asks
for it. For every other key, the project's signing commands take them from the system's random
numbers. For these two, the build can use fixed bytes in their place, so that the same content gets
the same signature each time (TASKS item 275). That takes nothing from the keys, because anyone can
work out their private halves. The signing step compares both public halves of the key with the ones
of these two before it signs, and refuses the fixed bytes for every other key. No option, setting or
environment variable chooses them, and a missing source of random numbers never leads to them.
Another test key joins the two only by a reviewed change of its own.

To regenerate these files after changing a text, remove them and any old key file (`keygen`
never overwrites anything), and run these from the repository root:

```bash
cargo run --package vnbf-pack -- keygen --insecure-test-seed "TEST-ONLY system-kernel key 1: the test trust store holds it" --key /tmp/test-system-kernel.key --public-ed25519 boot/uefi/trust/TEST-ONLY-system-kernel.ed25519 --public-mldsa boot/uefi/trust/TEST-ONLY-system-kernel.mldsa87
```

```bash
cargo run --package vnbf-pack -- keygen --insecure-test-seed "TEST-ONLY system-boot-program key 1: the test trust store holds it" --key /tmp/test-system-boot-program.key --public-ed25519 boot/uefi/trust/TEST-ONLY-system-boot-program.ed25519 --public-mldsa boot/uefi/trust/TEST-ONLY-system-boot-program.mldsa87
```
