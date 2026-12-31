# What CI's build of QEMU takes in

The boot tests run on a QEMU that CI builds itself, 11.2.0, with `.github/ci/install-qemu.sh`. This page names what that build takes in and what holds each part, as far as the job's own list and two traced builds show it (TASKS item 379; SF-49; CLAUDE.md §60). It was written on 2026-12-22. No person has reviewed it.

**In short:**
- QEMU's release archive is held by its SHA-256, and its signature was checked once, on CI.
- What the job installs comes from Ubuntu's archive, and apt checks Ubuntu's signature on it.
- What the runner's image already had is held by the image alone. The job prints the image's version.
- QEMU is configured, built and installed with no network. Section 3 has the limit of that.

## 1. QEMU's release archive

`https://download.qemu.org/qemu-11.2.0.tar.xz`, 183,816,732 bytes, SHA-256 `baae6eac4a6dbeffaff194e23f0fe7f72514480071bb2d0f0e9b70c3b4aaded5`. QEMU's own download page, `https://www.qemu.org/download/`, gives a `wget` command for exactly this file, read on 2026-12-22.

**Its signature** was checked on CI (run 50995317413), with these facts:

- **Who signed:** the key with the fingerprint `CEACC9E15534EBABB82D3FA03353C9CEF108B584`, RSA of 2048 bits. The signature is of 2026-12-18, over SHA-512.
- **Whose key that is, from two places:**
  - QEMU's download page names this fingerprint, read on 2026-12-22. The key itself came from keys.openpgp.org, to which that page links.
  - Ubuntu's own source package of QEMU holds the same key, in `qemu_8.2.2+ds-0ubuntu1.20.debian.tar.xz`. The job checked that file against Ubuntu's signed list.
- **The result:** `gpgv` said GOODSIG and VALIDSIG for the archive.
- **The control:** for a copy with one byte changed, byte 4096 from 43 to 44, it said BADSIG.

The build doesn't check the signature again. It holds the archive by the SHA-256 above, which is that of the file whose signature was checked.

**From the archive itself,** so that its digest holds them too:

| What | Version | For |
|---|---|---|
| Python's `meson` | 1.12.0 | the build |
| Python's `pycotap` | 1.3.1 | the build's setup asks for it |
| Python's `qemu.qmp` | 0.0.6 | the build's setup asks for it |
| `berkeley-softfloat-3`, `berkeley-testfloat-3`, `keycodemapdb`, `libvduse`, `libvhost-user` | none of their own | parts of QEMU's source |
| the firmware, OVMF among it | as in the archive | the guests |

**Not from the archive:** the device-tree library. QEMU's configure would fetch its source, `dtc`, from another host, at the commit that the archive names (`b6910bec11614980a21e46fbccc35934b671bd81`). With `--enable-fdt=system` it takes Ubuntu's `libfdt`, and `--disable-download` tells it to fetch nothing at all. The script stops if a copy of `dtc` was fetched.

## 2. From Ubuntu, or already on the runner's image

`.github/ci/qemu-inputs.sh` prints each input with its package, its version, and "installed by this job" or "already on the image". A package that the image had in another version counts as installed by the job. The script stops if an input is missing. The table has the same rows, with the packages' names as the script printed them on both images in run 51050567036. The versions aren't on this page, since they move without us.

| Input | Package on Ubuntu 24.04 | Package on Ubuntu 26.04 |
|---|---|---|
| `python3` | python3.12-minimal | python3.14-minimal |
| `ninja` | ninja-build | ninja-build |
| `make` | make | make |
| `pkg-config` | pkgconf-bin | pkgconf-bin |
| `cc` | gcc-13-x86-64-linux-gnu | gcc-15-x86-64-linux-gnu |
| `c++` | g++-13-x86-64-linux-gnu | g++-15-x86-64-linux-gnu |
| `as` | binutils-x86-64-linux-gnu | binutils-x86-64-linux-gnu |
| `ld` | binutils-x86-64-linux-gnu | binutils-x86-64-linux-gnu |
| `ar` | binutils-x86-64-linux-gnu | binutils-x86-64-linux-gnu |
| `sh` | dash | dash |
| `bash` | bash | bash |
| `bzip2` | bzip2 | bzip2 |
| `basename` | coreutils | rust-coreutils |
| `dpkg-architecture` | dpkg-dev | dpkg-dev |
| `file` | file | file |
| `find` | findutils | findutils |
| `gdbus-codegen` | libglib2.0-dev-bin | libgio-2.0-dev-bin |
| `grep` | grep | grep |
| `lsb_release` | lsb-release | lsb-release |
| `sed` | sed | sed |
| `curl` | curl | curl |
| `sha256sum` | coreutils | rust-coreutils |
| `tar` | tar | tar |
| `xz` | xz-utils | xz-utils |
| `sudo` | sudo | sudo-rs |
| `unshare` | util-linux | util-linux |
| `setpriv` | util-linux | util-linux |
| `dbus-daemon`, found by configure and not started | dbus-daemon | dbus-daemon |
| `diff`, found by configure and not started | diffutils | diffutils |
| Python's `setuptools` | python3-setuptools | python3-setuptools |
| Python's `wheel` | python3-wheel | python3-wheel |
| Python's `pip` | python3-pip | python3-pip |
| the library `libatomic.so.1` | not loaded | libatomic1 |
| the library `libblkid.so.1` | libblkid1 | libblkid1 |
| the library `libc.so.6` | libc6 | libc6 |
| the library `libfdt.so.1` | libfdt1 | libfdt1 |
| the library `libffi.so.8` | libffi8 | libffi8 |
| the library `libgio-2.0.so.0` | libglib2.0-0t64 | libglib2.0-0t64 |
| the library `libglib-2.0.so.0` | libglib2.0-0t64 | libglib2.0-0t64 |
| the library `libgmodule-2.0.so.0` | libglib2.0-0t64 | libglib2.0-0t64 |
| the library `libgobject-2.0.so.0` | libglib2.0-0t64 | libglib2.0-0t64 |
| the library `libm.so.6` | libc6 | libc6 |
| the library `libmount.so.1` | libmount1 | libmount1 |
| the library `libncursesw.so.6` | libncursesw6 | libncursesw6 |
| the library `libpcre2-8.so.0` | libpcre2-8-0 | libpcre2-8-0 |
| the library `libpixman-1.so.0` | libpixman-1-0 | libpixman-1-0 |
| the library `libselinux.so.1` | libselinux1 | libselinux1 |
| the library `libslirp.so.0` | libslirp0 | libslirp0 |
| the library `libtinfo.so.6` | libtinfo6 | libtinfo6 |
| the library `libz.so.1` | zlib1g | zlib1g |
| the library `libzstd.so.1` | libzstd1 | libzstd1 |

**What some of them are for:** `curl`, `tar` and `xz` get and unpack the archive, and `sha256sum` checks it. `sudo`, `unshare` and `setpriv` switch the network off. One or two programs stand for all of a package that gives several, such as `basename`.

**`pip`:** both images had it. Where Ubuntu's own `pip` is missing, the script takes Ubuntu's wheel of it under `/usr/share/python-wheels` and prints the package that owns that file. If there is no wheel either, it stops.

**Started by the build, and not printed by the script.** The job's list lacks the compiler's own part, and on Ubuntu 26.04 `gnu-coreutils`, until TASKS item 417. The script says that one program stands for all of a package like coreutils. On Ubuntu 26.04 that doesn't hold, since `rm` and `mv` come from a package of their own there. Two traced builds showed these packages, in runs 51009692950 and 51063397579. Their versions are those of the second, of 2026-12-22:

- **On Ubuntu 24.04:** `cpp-13-x86-64-linux-gnu`, with the C compiler's own part, `cc1`. `cpp-13-x86-64-linux-gnu` 13.3.0-6ubuntu2~24.04.1 was on the image already, and that version is not in Ubuntu's signed lists of 2026-12-22. An older version of Ubuntu's own would look the same, so where it came from is not shown.
- **On Ubuntu 26.04:** `cpp-15-x86-64-linux-gnu`, with the same part, and `gnu-coreutils`, with `rm` and `mv`. Both were on the image already, in versions 15.2.0-16ubuntu1 and 9.7-3ubuntu2.1, and both versions are in Ubuntu's signed lists of 2026-12-22.

On Ubuntu 24.04 `gcc-13-x86-64-linux-gnu` and `g++-13-x86-64-linux-gnu` have the same version as `cpp-13-x86-64-linux-gnu`. The control didn't look these two up. It looked up only the packages that the job's list lacks, and `git`. For all that an image had already, where it got it isn't shown.

**Read by the compiler and the linker, and not printed by the script:**

- **The headers** come from the packages for development that the job installs by name, `libfdt-dev`, `libglib2.0-dev`, `libpixman-1-dev` and `libslirp-dev`, from those that these and `build-essential` bring, and from Linux's own.
- **The compiler's own runtime** is linked into QEMU itself. Its package is `libgcc-13-dev` on Ubuntu 24.04 and `libgcc-15-dev` on 26.04. The job's list lacks it too, until TASKS item 417.

**Programs of the runner's image that configure starts besides:** `docker`, `podman`, `newuidmap`, `sudo`, and Docker's two add-ons `docker-buildx` and `docker-compose`. The script gives configure `--disable-containers`, and configure starts these six all the same (run 51050567036). Why is not known. The cut of section 3 keeps them from a network, and from Docker's service and Podman's.

**How the list was made:** a traced build on both images, configure, `make` and `make install` (run 51009692950). A second traced build, with the script's own options, compared every program that it started from outside the archive with the packages that this page names, and with those six by their paths (run 51063397579). There were 13,103 such starts on Ubuntu 24.04 and 13,112 on 26.04. Each was of a package that this page names, or of one of the six.

**What a trace doesn't show:** it names a program by the path that it was started with. So it doesn't show an interpreter that a script names only in its first line. It doesn't show the files that the compiler and the linker read either.

**"Not in the record":** the script also looks up each file that configure's own output names, and prints one whose package is not on its list as "not in the record". That is a line to act on, and not a stop. Its last line, "0 of them not in the record", speaks of those files alone, and not of every program that configure starts.

## 3. How the network is off

`.github/ci/qemu-no-network.sh` runs configure, make and `make install` with no network interface but the machine's own, without `sudo`, and in no further group of the runner's. Before each of the three it checks four things, and stops if one of them fails:

1. `lo` is the only network interface.
2. `sudo` is refused.
3. No further group is left.
4. The user can't write to the socket of a container service, Docker's or Podman's, which could reach a network for it.

**Its limit:** other services of the runner's run outside the cut and have the network, and some can be reached through their socket files. Run 51063397579 found 25 such files on Ubuntu 24.04 and 40 on 26.04, among them snapd's, the system's D-Bus, systemd-resolved's and that of the user's own service manager, which both images run. None is a container service's. So the cut stops a build that fetches by itself, and not a program that asks such a service on purpose. The traced build started no program made for asking them, but a trace of started programs doesn't show who opens a socket.

## 4. The build on the development Mac

*2026-12-22 (TASKS item 379):* the boot tests are now written against QEMU 11.2.0. Homebrew's 11.1.3 stays installed on the development Mac, as `docs/toolchain/VERIFICATION.md` has it, and the boot tests there use a build of 11.2.0 outside Homebrew, from the archive that section 1 names.

- **Its program's** SHA-256 is `858706a7d968aec36bf329feaaa7023bb62e28b07b13cf97491f6f12f6d6670d`.
- **Its firmware,** `edk2-x86_64-code.fd`, is `3c50ff1f61152d1d859c091714b2eb491fcaba53aefdb6449714de12cc31dfae`, the same file as CI's build installs.
- **A boot under AMD's IOMMU on 11.1.3 fails, on purpose,** since that QEMU records address 0 for a blocked DMA. Whoever boots on this Mac uses the build of 11.2.0.

## 5. What this doesn't say

- **Where the image got a package.** For what was there already, the image's version is all that holds it.
- **That the source is free of faults.** A digest and a signature say which archive it is, and who signed it.
- **That two images give the same QEMU.** Their compilers differ. The 81 firmware files that both installed in run 51009692950 were the same.
- **Anything about another QEMU:** Ubuntu's and Homebrew's in the package's tests, or the installer on Windows.

## 6. To move to another version

1. Change the version and the SHA-256 in `install-qemu.sh`, and section 1 here. The new archive's signature is checked again, on CI.
2. Run the job, compare the table of section 2 with what it prints on both images, and act on each "not in the record" line.
3. Compare the versions of the archive's Python packages with section 1.
4. The boot tests are written against one version: `TESTED` in `developer-tools/alpha-package/src/launcher.rs` and the pages for testers move with it.

**Before the pin moves,** the starts with too little memory are run on the old version and on the new one, and the ending of each is compared: stopped in the loader, stopped early, or stopped later. `package-test` prints that ending for its start with 64 MiB, and fails on any other (TASKS item 476). If the two differ, the difference is explained in the pull request that moves the pin. Another version of QEMU hands over another memory map, and on 11.2.0 a start with 64 MiB ended in another place than on 11.1.3 (TASKS item 424).
