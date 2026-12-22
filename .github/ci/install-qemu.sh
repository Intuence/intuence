#!/usr/bin/env bash
# Builds the QEMU the boot proofs are pinned to, from its release archive, checked against the digest below
# (CLAUDE.md §60). The firmware (OVMF) comes with it. Ubuntu's own QEMU is a different version, and the proofs describe
# this one.
#
# Only two steps use the network: Ubuntu's packages, which apt checks against Ubuntu's signed lists, and the archive.
# configure, make and make install run with no way to one (qemu-no-network.sh; SF-49, TASKS item 379), and
# `--disable-download` tells QEMU's configure to fetch nothing. The device-tree library, which it would fetch, is
# Ubuntu's libfdt. qemu-inputs.sh then prints what the build took from outside the archive; docs/toolchain/QEMU_BUILD.md
# is the record of it.
set -euo pipefail

version=11.2.0
sha256=baae6eac4a6dbeffaff194e23f0fe7f72514480071bb2d0f0e9b70c3b4aaded5

scripts=$PWD/.github/ci
before=$RUNNER_TEMP/packages-before-qemu
configured=$RUNNER_TEMP/qemu-configure.log

bash "$scripts/qemu-inputs.sh" before "$before"
# Ubuntu's archive alone: a repository the runner image adds cannot stop the build (TASKS item 361).
bash "$scripts/apt-ubuntu.sh" update
bash "$scripts/apt-ubuntu.sh" install -y build-essential ninja-build pkg-config python3-venv python3-setuptools \
  python3-wheel libfdt-dev libglib2.0-dev libpixman-1-dev libslirp-dev

cd "$RUNNER_TEMP"
# The site's robots file asks programs not to fetch `*.xz`, and does not say what it is for. CI fetches this one file by
# its name all the same, since QEMU's own download page gives a `wget` command for exactly it (read on 2026-12-22). If
# the server ever refuses, the job stops there, and nobody goes around it.
curl -fsSL --proto '=https' --proto-redir '=https' --retry 3 -o qemu.tar.xz "https://download.qemu.org/qemu-$version.tar.xz"
echo "$sha256  qemu.tar.xz" | sha256sum -c -
tar xf qemu.tar.xz
cd "qemu-$version"
bash "$scripts/qemu-no-network.sh" run ./configure --prefix="$HOME/qemu" --target-list=x86_64-softmmu --enable-kvm \
  --enable-slirp --enable-fdt=system --disable-download --disable-containers --disable-docs --disable-gtk \
  --disable-sdl --disable-vnc --disable-tools 2>&1 | tee "$configured"
bash "$scripts/qemu-no-network.sh" run make -j"$(nproc)"
bash "$scripts/qemu-no-network.sh" run make install
if [[ -e subprojects/dtc/.git ]]; then
  echo "::error::install-qemu: configure fetched a device-tree library, which no digest here covers" >&2
  exit 1
fi

program=$HOME/qemu/bin/qemu-system-x86_64
echo "$HOME/qemu/bin" >> "$GITHUB_PATH"
banner=$("$program" --version)
sum=$(sha256sum "$program")
echo "${banner%%$'\n'*}, SHA-256 ${sum%% *}" | tee -a "$GITHUB_STEP_SUMMARY"
bash "$scripts/qemu-inputs.sh" report "$before" "$configured" "$PWD" "$program" | tee -a "$GITHUB_STEP_SUMMARY"
