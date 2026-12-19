#!/usr/bin/env bash
# TASKS item 389's CONTROL, on a control branch only, never merged: builds QEMU 11.2.0, whose release installs no
# template for the x86-64 firmware's variables, from QEMU's own release archive, checked against the SHA-256 that
# Homebrew's formula gives for it. Otherwise as install-qemu.sh, but into a folder of its own, $HOME/qemu-11.2.0,
# beside the pinned 11.1.3 in $HOME/qemu, and into no PATH: the control's arms choose a QEMU by its folder. Then it
# says what QEMU 11.2.0 installs for the firmware, and each file's length.
set -euo pipefail

version=11.2.0
sha256=baae6eac4a6dbeffaff194e23f0fe7f72514480071bb2d0f0e9b70c3b4aaded5
prefix=$HOME/qemu-$version

bash .github/ci/apt-ubuntu.sh update
bash .github/ci/apt-ubuntu.sh install -y build-essential flex bison ninja-build pkg-config \
  python3-venv libglib2.0-dev libpixman-1-dev libslirp-dev

mkdir "$RUNNER_TEMP/qemu-$version-build"
cd "$RUNNER_TEMP/qemu-$version-build"
curl -fsSL --retry 3 -o qemu.tar.xz "https://download.qemu.org/qemu-$version.tar.xz"
echo "$sha256  qemu.tar.xz" | sha256sum -c -
tar xf qemu.tar.xz
cd "qemu-$version"
./configure --prefix="$prefix" --target-list=x86_64-softmmu --enable-kvm --enable-slirp \
  --disable-docs --disable-gtk --disable-sdl --disable-vnc --disable-tools
make -j"$(nproc)"
make install

banner=$("$prefix/bin/qemu-system-x86_64" --version)
echo "${banner%%$'\n'*}, in its own folder (TASKS item 389's control)" | tee -a "$GITHUB_STEP_SUMMARY"
share=$prefix/share/qemu
{
  echo "QEMU $version's EDK2 files, by name and length in bytes (TASKS item 389):"
  for file in "$share"/edk2-*; do
    printf '  %s %s\n' "${file##*/}" "$(wc -c < "$file")"
  done
  echo "Its x86-64 firmware list names:"
  grep -o '"filename": "[^"]*"' "$share/firmware/60-edk2-x86_64.json" | sed "s#$HOME#~#; s/^/  /"
} | tee -a "$GITHUB_STEP_SUMMARY"
