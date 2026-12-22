#!/usr/bin/env bash
# TASKS item 379's CONTROL, on a control branch only, never merged (plan v2.1 §5, accepted by the Founder session
# under owner item 440). Builds the QEMU its one argument names into $HOME/qemu, which goes first in PATH, as
# install-qemu.sh does, so every step after it starts that QEMU as it starts the pinned one. Then it says which EDK2
# files that QEMU installs, with each file's length and SHA-256, and what its x86-64 firmware list names.
#   11.1.3: install-qemu.sh itself, unchanged, with its byte comparison of the package's store and the two
#           sections of EDK2's licences: plan v2.1's Q7 (a), the last comparison before the pin moves. Its
#           archive's SHA-256 is checked against the pin, as now.
#   11.2.0: from QEMU's release archive. Its SHA-256 is computed here, said, and checked against the one Homebrew's
#           formula gave for it on 2026-12-20, a second source (plan v2.1 §8.1, read 3). Its build makes no template
#           for the x86-64 firmware's variables (TASKS item 389), so there is no store to compare.
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "::error::one argument: the QEMU version, 11.1.3 or 11.2.0" >&2
  exit 1
fi
version=$1

case "$version" in
  11.1.3)
    bash .github/ci/install-qemu.sh
    ;;
  11.2.0)
    sha256=baae6eac4a6dbeffaff194e23f0fe7f72514480071bb2d0f0e9b70c3b4aaded5
    bash .github/ci/apt-ubuntu.sh update
    bash .github/ci/apt-ubuntu.sh install -y build-essential flex bison ninja-build pkg-config \
      python3-venv libglib2.0-dev libpixman-1-dev libslirp-dev
    cd "$RUNNER_TEMP"
    curl -fsSL --retry 3 -o qemu.tar.xz "https://download.qemu.org/qemu-$version.tar.xz"
    computed=$(sha256sum qemu.tar.xz | cut -d' ' -f1)
    echo "qemu-$version.tar.xz: SHA-256 computed here $computed; Homebrew's formula gives $sha256" |
      tee -a "$GITHUB_STEP_SUMMARY"
    echo "$sha256  qemu.tar.xz" | sha256sum -c -
    tar xf qemu.tar.xz
    cd "qemu-$version"
    ./configure --prefix="$HOME/qemu" --target-list=x86_64-softmmu --enable-kvm --enable-slirp \
      --disable-docs --disable-gtk --disable-sdl --disable-vnc --disable-tools
    make -j"$(nproc)"
    make install
    echo "$HOME/qemu/bin" >> "$GITHUB_PATH"
    banner=$("$HOME/qemu/bin/qemu-system-x86_64" --version)
    echo "${banner%%$'\n'*}" | tee -a "$GITHUB_STEP_SUMMARY"
    ;;
  *)
    echo "::error::$version is not a version this control builds: 11.1.3 or 11.2.0" >&2
    exit 1
    ;;
esac

share=$HOME/qemu/share/qemu
{
  echo "QEMU $version's EDK2 files, by name, length in bytes and SHA-256 (TASKS item 379's control):"
  for file in "$share"/edk2-*; do
    printf '  %s %s %s\n' "${file##*/}" "$(wc -c < "$file" | tr -d ' ')" "$(sha256sum "$file" | cut -d' ' -f1)"
  done
  echo "Its x86-64 firmware list names:"
  grep -o '"filename": "[^"]*"' "$share/firmware/60-edk2-x86_64.json" | sed "s#$HOME#~#; s/^/  /"
} | tee -a "$GITHUB_STEP_SUMMARY"
