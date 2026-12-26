# Security policy

Intuence Operating System is in early development. No release is out yet, so none is supported. Alpha 1 is a development snapshot for testing. A report is read against the `main` branch.

## Reporting a vulnerability

**Report it privately, through GitHub's private vulnerability reporting:**

1. Open the repository's **Security** tab.
2. Choose **Report a vulnerability**.

The direct address is <https://github.com/Intuence/intuence/security/advisories/new>. Only you and the repository's maintainers can read the report.

If you cannot use GitHub, write to <security@intuence.systems>. Email is less private than GitHub's form, so send only what the report needs.

**Do not put the details of a vulnerability in a public issue, pull request or discussion.**

## What to put in a report

- The component, and the commit you looked at. In an alpha's package, that is the long number after "commit" in the second line of `MANIFEST.txt`.
- What an attacker can do, and what they need first: for example, an unprivileged program, a device on the bus, or a file the system parses.
- How to reproduce it: the build commands, the `cargo xtask` command or QEMU options you used, and what was printed.
- Where you saw it: QEMU, a virtual machine, or a physical machine, with its processor and firmware.
- Whether you want to be named when it is fixed.

## What to expect

- The repository's owner reads each report. The project has one maintainer today, and no response time is promised.
- A report is handled in private until a fix is on `main`. Then it is published as a GitHub security advisory.
- There is no bounty programme.

## What the project defends against

[`docs/engineering/THREAT_MODEL_SYSTEM.md`](docs/engineering/THREAT_MODEL_SYSTEM.md) names the attackers each edition defends against, which component answers for each, and what is accepted and not defended. A report is most useful when it shows a protection the threat model claims being broken.

Two things are deliberate, and are not vulnerabilities:
- **Test-only trust.** A development snapshot, build 0, accepts a key that anyone can sign with, and says so each time it starts. The alphas are such snapshots. No release may hold that key. A developer-mode loader accepts an unsigned kernel. It says so too, and is in no alpha and no release.
- **Bench builds.** The loader's bench modes exist for test machines. They are never signed and never ship.

A way to make a release build behave like either of those is a vulnerability.
