#!/usr/bin/env bash
# Builds the QEMU the boot proofs are pinned to, from its release tarball, checked against the
# digest below (CLAUDE.md §60). The firmware (OVMF) comes with it. Ubuntu's own QEMU is a
# different version, and the proofs describe this one.
set -euo pipefail

version=11.1.3
sha256=5a8289c7940dc77d3873c81a6c29ba3afe1446fc9d36e77fa1658cdbecb84b22

# Ubuntu's archive alone: a repository the runner image adds cannot stop the build (TASKS item 361).
bash .github/ci/apt-ubuntu.sh update
bash .github/ci/apt-ubuntu.sh install -y build-essential flex bison ninja-build pkg-config \
  python3-venv libglib2.0-dev libpixman-1-dev libslirp-dev

cd "$RUNNER_TEMP"
curl -fsSL --retry 3 -o qemu.tar.xz "https://download.qemu.org/qemu-$version.tar.xz"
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

# TASKS item 389: the package carries QEMU 11.1.3's own template for its x86-64 firmware's variables, EDK2's data
# (developer-tools/alpha-package/edk2/). This build makes the same file from QEMU's release, so it is compared here
# byte for byte, with the two sections of EDK2's licences that the package carries; any difference stops this step.
# A move of the pin to a QEMU whose build makes no such file (11.2.0 makes none) has to decide what replaces this.
carried=$GITHUB_WORKSPACE/developer-tools/alpha-package/edk2
made=$HOME/qemu/share/qemu
sha256sum "$made/edk2-i386-vars.fd" | sed "s#$HOME#~#" | tee -a "$GITHUB_STEP_SUMMARY"
if ! cmp "$made/edk2-i386-vars.fd" "$carried/edk2-i386-vars.fd"; then
  echo "::error::this build's edk2-i386-vars.fd is not the one the package carries (TASKS item 389)" >&2
  exit 1
fi
licences=$made/edk2-licenses.txt
if ! { echo edk2/License.txt; sed -n '2,52p' "$licences"; echo; echo edk2/OvmfPkg/License.txt
  sed -n '599,649p' "$licences"; } | cmp - "$carried/LICENSE"; then
  echo "::error::this build's EDK2 licences are not the ones the package carries (TASKS item 389)" >&2
  exit 1
fi
echo "edk2-i386-vars.fd and EDK2's licence: the same as the package carries (TASKS item 389)" |
  tee -a "$GITHUB_STEP_SUMMARY"
