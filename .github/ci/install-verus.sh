#!/usr/bin/env bash
# Installs Verus for `.github/ci/verus.sh` (CLAUDE.md §73; owner items 366 and 561, TASKS item
# 149). Verus runs in CI only, never on the development Mac (owner item 366).
#
# - The weekly release read on 2026-12-17, never the rolling pre-release: its x86-64 Linux bundle
#   from GitHub, checked against the SHA-256 GitHub publishes for that asset before anything in it
#   runs (CLAUDE.md §60).
# - The Rust toolchain that release was built for, 1.100.1 (the release tag's rust-toolchain.toml),
#   through rustup. It checks proofs and builds nothing: every build stays on the workspace's
#   pinned toolchain (rust-toolchain.toml).
# - Z3 4.16.0, the solver the release asks for (its BUILD.md): the bundle's own if it holds one,
#   otherwise Z3's own release for Ubuntu 24.04's glibc, by its digest too (read 2026-12-17).
#
# Installs under $VERUS_HOME (default $RUNNER_TEMP/verus), outside the checkout, so that the
# checkout's rust-toolchain.toml does not choose Verus's toolchain. Writes VERUS (the launcher) and,
# when Z3 comes from its own release, VERUS_Z3_PATH to $GITHUB_ENV when that is set.
set -euo pipefail

VERUS_RELEASE=0.2026.12.13.c2ee748
VERUS_DIGEST=89abcab3d7c28414c3f6b8a438e67a5d1f45d4432e67a6f565130be60d76e865
VERUS_RUST=1.100.1
Z3_VERSION=4.16.0
Z3_ASSET=z3-4.16.0-x64-glibc-2.39
Z3_DIGEST=7288c49a5bd6dbafd7b0b0d1f65956b91672da24b08f09242919af159be3418e

if [[ "$(uname -s)-$(uname -m)" != Linux-x86_64 ]]; then
  echo "::error::Verus is installed on CI's x86-64 Linux runners only (owner item 366)" >&2
  exit 1
fi

home=${VERUS_HOME:-${RUNNER_TEMP:?}/verus}
rm -rf "$home"
mkdir -p "$home"
cd "$home"

# Downloads $1 to $2 and checks it against the SHA-256 $3 before anything else reads it.
fetch() {
  curl -sSLf --proto '=https' --tlsv1.2 -o "$2" "$1"
  echo "$3  $2" | sha256sum -c -
}

fetch "https://github.com/verus-lang/verus/releases/download/release/$VERUS_RELEASE/verus-$VERUS_RELEASE-x86-linux.zip" \
  verus.zip "$VERUS_DIGEST"
unzip -q verus.zip -d bundle
rm verus.zip

mapfile -t launchers < <(find bundle -maxdepth 2 -type f -name verus -perm -u+x)
if [[ ${#launchers[@]} -ne 1 ]]; then
  echo "::error::the Verus bundle holds ${#launchers[@]} executable files named verus, not 1" >&2
  find bundle -maxdepth 2 | sort >&2
  exit 1
fi
verus=$home/${launchers[0]}
dir=$(dirname "$verus")

rustup toolchain install "$VERUS_RUST-x86_64-unknown-linux-gnu" --profile minimal --no-self-update

z3=$dir/z3
if [[ ! -x $z3 ]]; then
  echo "The bundle holds no z3: Z3 $Z3_VERSION from its own release."
  fetch "https://github.com/Z3Prover/z3/releases/download/z3-$Z3_VERSION/$Z3_ASSET.zip" z3.zip "$Z3_DIGEST"
  unzip -q z3.zip -d z3-release
  rm z3.zip
  z3=$home/z3-release/$Z3_ASSET/bin/z3
  export VERUS_Z3_PATH=$z3
  if [[ -n ${GITHUB_ENV:-} ]]; then
    echo "VERUS_Z3_PATH=$z3" >> "$GITHUB_ENV"
  fi
fi
z3_says=$("$z3" --version 2>&1) || { echo "$z3_says" >&2; exit 1; }
echo "$z3_says"
if [[ $z3_says != "Z3 version $Z3_VERSION"* ]]; then
  echo "::error::the solver is not Z3 $Z3_VERSION" >&2
  exit 1
fi

# Verus names the toolchain it needs and fails without it; its version line names the release.
verus_says=$("$verus" --version 2>&1) || { echo "$verus_says" >&2; exit 1; }
echo "$verus_says"
for wanted in "$VERUS_RELEASE" "$VERUS_RUST"; do
  if [[ $verus_says != *"$wanted"* ]]; then
    echo "::error::verus --version does not name $wanted" >&2
    exit 1
  fi
done
echo "::group::verus --help"
"$verus" --help || true
echo "::endgroup::"

if [[ -n ${GITHUB_ENV:-} ]]; then
  echo "VERUS=$verus" >> "$GITHUB_ENV"
fi
echo "Verus $VERUS_RELEASE at $verus"
