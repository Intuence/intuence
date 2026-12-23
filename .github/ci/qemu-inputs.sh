#!/usr/bin/env bash
# What QEMU's build takes from outside its release archive: each program, library and Python package by name, with
# Ubuntu's package, its version, and whether this job installed it or the runner's image already had it (SF-49; TASKS
# item 379). docs/toolchain/QEMU_BUILD.md names the same inputs, without the versions, which move without us.
#
# Usage, from outside the build's cut:
#   bash .github/ci/qemu-inputs.sh before FILE
#       writes every package of this machine to FILE. It is called before the job installs any.
#   bash .github/ci/qemu-inputs.sh report FILE CONFIGURE_LOG SOURCE_FOLDER QEMU_PROGRAM
#       prints the inputs. SOURCE_FOLDER is the unpacked archive, in which the build was made.
#
# It stops if an input of the list below is missing or is of no package. A list can't notice an input that isn't on it,
# so the programs that configure's own output names are looked up beside it. One whose package no program of the list
# comes from is printed as "not in the record". That is a line to act on, and not a stop.
#
# It says nothing about where the image got a package: the image's own version stands for all that was there already.
set -euo pipefail

# The build's own PATH (qemu-no-network.sh), so that the programs found here are the ones it used.
PATH=/usr/bin:/bin:/usr/sbin:/sbin
export PATH

# The programs that the build started, as a traced build of 11.2.0 showed them on both images (CI run 51009692950). Of
# a package that gives several, such as coreutils, one or two stand for all. Then those that get and unpack the archive,
# and switch the network off.
readonly PROGRAMS=(
  python3 ninja make pkg-config cc c++ as ld ar sh bash bzip2 basename dpkg-architecture file find gdbus-codegen grep
  lsb_release sed
  curl sha256sum tar xz sudo unshare setpriv
)
# Of the system's own Python. QEMU's build asks for both, and for pip, which has a row of its own below.
readonly PYTHON_PACKAGES=(setuptools wheel)
# The programs that configure finds, and that the traced build never started. The record names them as that.
readonly FOUND_ONLY=(dbus-daemon diff)

refuse() {
  echo "::error::qemu-inputs: $*" >&2
  exit 1
}

# Every package installed on this machine with its version, sorted. One that was removed but left its settings is not.
packages() {
  # shellcheck disable=SC2016 # dpkg-query's own names, not the shell's
  dpkg-query -W -f '${db:Status-Status} ${Package} ${Version}\n' | sed -n 's/^installed //p' | LC_ALL=C sort -u
}

# The package that owns FILE, a real path. dpkg may know the file by its path under /usr, or by the older one without.
owner() {
  local found
  found=$(dpkg -S "$1" 2> /dev/null) || found=$(dpkg -S "${1#/usr}" 2> /dev/null) || return 1
  awk '!/^diversion / && !n++ { sub(/[,:].*/, ""); print }' <<< "$found"
}

# The version of PACKAGE on this machine.
version() {
  awk -v package="$1" '$1 == package { print $2; exit }' "$WORK/now"
}

# The file of the system Python's package NAME. Fails if there is none.
module() {
  python3 -I -c 'import importlib.util, sys; print(importlib.util.find_spec(sys.argv[1]).origin)' "$1" 2> /dev/null
}

# One row for WHAT, which is the file PATH: its package goes to the list of the record's packages too.
row() {
  local what=$1 real package has from
  real=$(readlink -f "$2")
  package=$(owner "$real") || package=""
  [[ -n $package ]] || refuse "$what is $real, which no package owns"
  has=$(version "$package")
  [[ -n $has ]] || refuse "$what is of the package $package, which has no version here"
  if grep -q -x -F "$package $has" "$BEFORE"; then
    from="already on the image"
  else
    from="installed by this job"
  fi
  echo "| $what | $package | $has | $from |"
  echo "$package" >> "$WORK/record"
}

# The files outside SOURCE_FOLDER that configure's output says it found, one to a line.
found_by_configure() {
  sed -E 's/^[A-Za-z0-9_.-]+\| //' "$1" |
    sed -n -E \
      -e 's/^Program .* found: YES.* \((.*)\)[^)]*$/\1/p' \
      -e 's/^Found .* at (\/[^ ]+)$/\1/p' \
      -e 's/^Found [^:]+: (YES \()?(\/[^ )]+).*$/\2/p' \
      -e "s/^python determined to be '(.*)'\$/\\1/p" |
    tr ' ' '\n' | awk -v source="$2/" '/^\// && index($0, source) != 1' | LC_ALL=C sort -u
}

report() {
  local log=$2 source=$3 program=$4 name path package missing=0
  [[ -s $BEFORE && -s $log && -d $source && -x $program ]] || refuse "one of the four files of \`report\` is missing"
  WORK=$(mktemp -d "$RUNNER_TEMP/qemu-inputs.XXXXXX")
  packages > "$WORK/now"
  : > "$WORK/record"

  echo "The inputs of QEMU's build from outside its archive, on the runner's image ${ImageOS:-(not named)} ${ImageVersion:-(no version given)}:"
  echo
  echo "| Input | Ubuntu's package | Version | |"
  echo "|---|---|---|---|"
  for name in "${PROGRAMS[@]}"; do
    path=$(command -v "$name") || refuse "the program $name is missing"
    row "\`$name\`" "$path"
  done
  # One of these that isn't there is no fault: the build doesn't start it.
  for name in "${FOUND_ONLY[@]}"; do
    if path=$(command -v "$name"); then
      row "\`$name\`, found by configure and not started" "$path"
    fi
  done
  for name in "${PYTHON_PACKAGES[@]}"; do
    path=$(module "$name") || refuse "the Python package $name is missing"
    row "Python's \`$name\`" "$path"
  done
  # Without a pip of the system's own, Python takes Ubuntu's wheel of it when the build makes its environment.
  path=$(module pip) || path=$(find /usr/share/python-wheels -name 'pip-*.whl' -print -quit)
  [[ -n $path ]] || refuse "the Python package pip is missing"
  row "Python's \`pip\`" "$path"
  ldd "$program" > "$WORK/libraries"
  if grep -q 'not found' "$WORK/libraries"; then
    refuse "a library that QEMU loads is missing"
  fi
  grep -q -E '^[[:space:]]*libfdt\.so' "$WORK/libraries" ||
    refuse "QEMU loads no libfdt, so it may hold a copy of its own"
  while read -r name path; do
    row "the library \`$name\`" "$path"
  done < <(awk '$2 == "=>" { print $1, $3 }' "$WORK/libraries" | LC_ALL=C sort)

  echo
  found_by_configure "$log" "$source" > "$WORK/found"
  [[ -s $WORK/found ]] || refuse "configure's output names no program, so there is nothing to compare the list with"
  while read -r path; do
    path=$(readlink -f "$path")
    package=$(owner "$path") || package=""
    if [[ -z $package ]]; then
      echo "not in the record: $path, which no package owns"
      missing=$((missing + 1))
    elif ! grep -q -x -F "$package" "$WORK/record"; then
      echo "not in the record: $path, of the package $package $(version "$package")"
      missing=$((missing + 1))
    fi
  done < "$WORK/found"
  echo "configure's output names $(wc -l < "$WORK/found") files outside the archive, $missing of them not in the record"
}

[[ -n ${RUNNER_TEMP:-} ]] || refuse "RUNNER_TEMP is not set: this script is CI's"
case ${1:-} in
  before)
    [[ $# == 2 && ! -e $2 ]] || refuse "\`before\` takes one file, which does not exist yet"
    packages > "$2"
    ;;
  report)
    [[ $# == 5 ]] || refuse "\`report\` takes four files"
    readonly BEFORE=$2
    shift
    report "$@"
    ;;
  *) refuse "'${1:-}' is neither \`before\` nor \`report\`" ;;
esac
