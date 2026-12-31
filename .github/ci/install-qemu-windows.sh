#!/usr/bin/env bash
# Installs QEMU 11.2.0 on a Windows runner, as START-HERE.txt tells a tester (TASKS items 253, P4, and 379):
# the installer that QEMU's download page (https://www.qemu.org/download/) leads to, by one name and
# both of its published hashes. It is made by Stefan Weil from QEMU's source (GPL 2;
# docs/engineering/SOURCE_PROVENANCE.md).
#
# - The SHA-512 is beside the file on its own site.
# - The SHA-256 is in microsoft/winget-pkgs, for this very address: QEMU 11.2.0's installer manifest at
#   commit c5708fa9dcf4ae1499fbd6151df8df60a4d40c44.
#
# The site's robots.txt has the line `Disallow: /*.exe$`. That file's first line says what it is for: it steers
# search engines' access to the site. This job is none. It fetches one file by its name, which the site offers for
# download, and to which QEMU's own page and winget's list send people and programs. If the site ever refuses, the job
# ends there and nothing goes around it. No session of the project fetches the file (TASKS item 379).
#
# So curl has no `--retry` here, and here alone: the site is one volunteer's, and curl would ask again after a "too many
# requests", which should reach us as a red job. The other scripts keep theirs. It repeats only after a timeout or an
# error that passes, never after a real refusal, and it waits as long as the server asks for.
#
# **The site is asked only if GitHub's cache for this repository doesn't have the file** (TASKS item 480). The job's step
# before this one takes it from there, by its name and its SHA-512, and puts it where this script looks. Both digests
# are checked on both ways, at the same lines. A file from the cache that fails them is a red job: nobody fetches it
# anew in its place. The cache is written on `main` alone, after this script has passed.
#
# It runs on a machine that GitHub throws away after the job, and nothing of it is in the package.
set -euo pipefail

version=11.2.0
name=qemu-w64-setup-20261218.exe
size=199224856
sha512=ce9e978ccf715a9cb987c7097ce7e99eb60567af771672eb215895943e89e3e0fa86dafa21394cd4dcfcb9b3f796515c43daa3dd1bef8983917bcc0466a6d2c8
sha256=43314f79211c787b33cbee2647fd7dadeb95d805643c34613279663177a1e64a

refuse() {
  echo "::error::install-qemu-windows: $*" >&2
  exit 1
}

# Whether LINE, the first that QEMU's `--version` prints, names exactly the version above: nothing after it, or the
# build's own name in brackets, as this publisher's builds print it.
names_the_version() {
  [[ $1 == "QEMU emulator version $version" || $1 == "QEMU emulator version $version ("*")" ]]
}

# The comparison's own control, on made-up lines, before anything is fetched: this version, a candidate for it, a
# build from after it, and the version that follows.
names_the_version "QEMU emulator version 11.2.0 (v11.2.0-12130-ge470268ff4)" ||
  refuse "the comparison refuses a line that names $version"
for other in 11.2.0-rc4 11.2.50 12.0.0; do
  if names_the_version "QEMU emulator version $other (v$other-12130-ge470268ff4)"; then
    refuse "the comparison takes $other for $version"
  fi
done
echo "the comparison takes a made-up line of 11.2.0, and refuses one each of 11.2.0-rc4, 11.2.50 and 12.0.0"

file=$(cygpath -u "$RUNNER_TEMP")/$name
if [[ -e $file ]]; then
  from="GitHub's cache for this repository"
else
  from=https://qemu.weilnetz.de/w64/2026/$name
  curl --fail --silent --show-error --location --proto '=https' --max-time 900 --output "$file" "$from"
fi
echo "$name: $(stat -c %s "$file") bytes, from $from"
[[ $(stat -c %s "$file") == "$size" ]] || refuse "$name from $from does not have the $size bytes expected"
echo "$sha512 *$file" | sha512sum --check --strict - || refuse "$name from $from does not have its SHA-512"
echo "$sha256 *$file" | sha256sum --check --strict - || refuse "$name from $from does not have its SHA-256"

# `/S` installs it where its window would propose, with no window. Git's bash would take it for a path.
MSYS2_ARG_CONV_EXCL='*' "$file" /S
qemu='/c/Program Files/qemu/qemu-system-x86_64.exe'
for _ in $(seq 60); do
  [[ -x $qemu ]] && break
  sleep 2
done
said=$("$qemu" --version)
echo "installed, from $from:"
echo "$said"
line=${said%%$'\n'*}
names_the_version "${line%$'\r'}" || refuse "this QEMU does not say that it is $version"
