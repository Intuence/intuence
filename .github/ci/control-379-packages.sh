#!/usr/bin/env bash
# TASKS item 379's CONTROL, on a control branch only, never merged (its plan t379-own-qemu-plan-addition-v2, section 1).
# QEMU 11.2.0's build needs the Python packages setuptools and wheel, and its archive holds neither. For the project's
# own QEMU on a Mac they come from Ubuntu, as its own package files. The owner is asked for each file by its name,
# address, size and SHA-256, and this job reads those figures:
#   1. from Ubuntu's signed lists, through apt, which checks the signature;
#   2. then it gets each file once from exactly the address that the owner would be asked about, and compares it. The
#      same comparison must refuse a copy with one byte changed;
#   3. it prints what is in each file. It installs none of them, so no script of a package runs;
#   4. in a Python environment of its own, which has only pip and the unpacked files, it reads both versions, from the
#      code and from the packages' own metadata. Then it builds a made-up package of one module with them, in both ways
#      that pip knows, with no network, and loads it. Last, QEMU's own configure runs on that environment, as the build
#      on a Mac will: it checks for both and installs its own Python package with them.
# Step 4 runs twice, on fresh environments: with setuptools and wheel alone, and with pkg_resources too, which Ubuntu
# may keep in a package of its own. The first shows whether the third file is needed; the second must pass.
# Before both comes their control: the same configure on such an environment with pip alone must fail, and name
# setuptools as what it lacks. The runner's own system may have both packages. If the environment that configure makes for
# itself could read those, "two files are enough" would pass wrongly, and so would this control, which is then a stop.
# Of configure's output it prints the lines about Python packages; on an error, ten lines at most.
set -euo pipefail

readonly VERSION=11.2.0
readonly ARCHIVE=qemu-$VERSION.tar.xz
# The archive whose signature passed in run 50995317413.
readonly SHA256=baae6eac4a6dbeffaff194e23f0fe7f72514480071bb2d0f0e9b70c3b4aaded5
# As the pin's change would have them, but for setuptools and wheel.
readonly BUILD_PACKAGES=(build-essential flex bison ninja-build pkg-config python3-venv libfdt-dev libglib2.0-dev
  libpixman-1-dev libslirp-dev)
readonly OPTIONS=(--target-list=x86_64-softmmu --enable-kvm --enable-slirp --enable-fdt=system --disable-download
  --disable-docs --disable-gtk --disable-sdl --disable-vnc --disable-tools)
readonly BASE=http://archive.ubuntu.com/ubuntu/
readonly TWO=(python3-setuptools python3-wheel)
readonly THIRD=python3-pkg-resources
readonly CUT=$PWD/.github/ci/qemu-no-network.sh

say() {
  echo "packages: $*"
}

stop() {
  echo "::error::packages: $*" >&2
  exit 1
}

# apt-cache, reading what apt-ubuntu.sh update read: Ubuntu's own archive alone.
cache() {
  apt-cache -o "Dir::Etc::SourceList=$RUNNER_TEMP/apt-ubuntu/sources.list" \
    -o "Dir::Etc::SourceParts=$RUNNER_TEMP/apt-ubuntu/parts" "$@"
}

# field NAME FILE: the one value of a field in a package's entry.
field() {
  local value
  value=$(sed -n "s/^$1: //p" "$2")
  [[ -n $value && $value != *$'\n'* ]] || stop "the list's entry has not exactly one $1"
  echo "$value"
}

# same FILE SIZE SHA256: whether a file is the one that the signed list names.
same() {
  [[ $(stat -c %s "$1") == "$2" && $(sha256sum "$1" | cut -d' ' -f1) == "$3" ]]
}

# figures PACKAGE: what the signed lists say of the package that apt would install, as the file PACKAGE.entry.
figures() {
  local entry=$WORK/$1.entry
  cache show --no-all-versions "$1" > "$entry" || stop "Ubuntu's lists have no package $1"
  [[ $(field Filename "$entry") =~ ^pool/[A-Za-z0-9./+_~-]+\.deb$ ]] || stop "$1's place in the archive is not of the form known"
  [[ $(field Size "$entry") =~ ^[0-9]+$ && $(field SHA256 "$entry") =~ ^[0-9a-f]{64}$ ]] || stop "$1's figures are not of the form known"
  say "$1, from Ubuntu's signed lists:"
  sed -n -E 's/^(Package|Version|Architecture|Pre-Depends|Depends|Filename|Size|SHA256): /  \1: /p' "$entry"
  cache policy "$1" | sed 's/^/  /'
}

# get PACKAGE: one request for the file, with no redirect followed and none tried again. Anything but a 200 ends the job.
get() {
  local entry=$WORK/$1.entry file=$WORK/$1.deb address code size sum
  address=$BASE$(field Filename "$entry")
  size=$(field Size "$entry")
  sum=$(field SHA256 "$entry")
  code=$(curl -sS --proto '=http' --max-time 300 -A 'automated build check' -o "$file" -w '%{http_code}' "$address") ||
    stop "the request for $address failed"
  [[ $code == 200 ]] || stop "$address answered $code"
  same "$file" "$size" "$sum" || stop "$address gave another file than the signed list names"
  python3 -I -c 'import sys
data = bytearray(open(sys.argv[1], "rb").read())
data[len(data) // 2] ^= 1
open(sys.argv[2], "wb").write(data)' "$file" "$WORK/changed"
  if same "$WORK/changed" "$size" "$sum"; then
    stop "the comparison takes a changed copy of $1 for the file"
  fi
  say "$address gives the file that the signed list names, $size bytes, $sum; a copy with one bit changed is refused"
  echo "| \`${address##*/}\` | $address | $size | \`$sum\` |" >> "$WORK/table"
}

# contents PACKAGE: how the file is packed, and what it holds. Unpacked here, never installed.
contents() {
  local file=$WORK/$1.deb into=$WORK/$1 native scripts
  say "$1's parts: $(ar t "$file" | tr '\n' ' ')"
  # A search that finds none ends with 1, an answer too.
  scripts=$(dpkg-deb --ctrl-tarfile "$file" | tar t | grep -E '/(preinst|postinst|prerm|postrm|config)$') || [[ $? == 1 ]]
  say "$1's own scripts, which nothing here runs: ${scripts:-none}"
  mkdir "$into"
  dpkg-deb -x "$file" "$into"
  say "$1's files, by their endings:"
  find "$into" -type f | sed -E 's/.*\///; s/^[^.]*$/(no ending)/; s/.*(\.[^.]+)$/\1/' | sort | uniq -c | sort -r -n | sed 's/^ */  /'
  say "$1's folders of Python packages: $(find "$into/usr/lib/python3/dist-packages" -mindepth 1 -maxdepth 1 -printf '%f ')"
  native=$(find "$into" -type f -print0 | xargs -0 python3 -I -c 'import sys
marks = (b"\x7fELF", b"MZ", b"\xcf\xfa\xed\xfe", b"\xca\xfe\xba\xbe")
print(" ".join(name for name in sys.argv[1:] if open(name, "rb").read(4).startswith(marks)))')
  say "$1's compiled programs or libraries: ${native:-none}"
  [[ -z $(find "$into" -type l -print -quit) ]] || say "$1 holds links: $(find "$into" -type l -printf '%P -> %l; ')"
}

# versions PYTHON: setuptools' and wheel's versions, from the code and from the metadata.
versions() {
  "$1" -I -c 'import importlib.metadata as metadata, importlib
for name in ("setuptools", "wheel"):
    module = importlib.import_module(name)
    print(f"  {name}: the code says {module.__version__}, the metadata says {metadata.version(name)}, from {module.__file__}")
    if module.__version__ != metadata.version(name):
        raise SystemExit(f"the two versions of {name} differ")'
}

# configured FOLDER PYTHON: whether QEMU's own configure finishes on this Python, in the cut.
configured() {
  local status=0
  tar xf "$WORK/$ARCHIVE" -C "$1"
  cd "$1/qemu-$VERSION"
  bash "$CUT" run ./configure --prefix="$1/qemu" --python="$2" "${OPTIONS[@]}" > "$1/configure.log" 2>&1 || status=$?
  grep '^mkvenv: ' "$1/configure.log" | sed "s#$1#.#g; s/^/  /" || [[ $? == 1 ]]
  if [[ $status != 0 ]]; then
    echo "  QEMU's configure ended with $status. Its lines that name an error, ten at most:"
    grep -E '(^|[ :])(ERROR|error|fatal):' "$1/configure.log" | cut -c1-300 | sed -n '1,10p' || [[ $? == 1 ]]
    return 1
  fi
  echo "  QEMU $VERSION's configure finished on this Python"
}

# environment FOLDER PACKAGE...: a fresh Python environment, FOLDER/python, with pip and the unpacked packages alone.
environment() {
  local folder=$1 python=$1/python/bin/python3 package
  shift
  mkdir "$folder"
  python3 -I -m venv "$folder/python"
  if "$python" -I -c 'import setuptools' 2> /dev/null || "$python" -I -c 'import wheel' 2> /dev/null; then
    stop "the environment has setuptools or wheel already, so this would show nothing"
  fi
  "$python" -I -c 'import sys
places = [place for place in sys.path if "dist-packages" in place]
if places:
    raise SystemExit(f"the environment reads the system packages in {places}")' || stop "the environment is not closed"
  for package in "$@"; do
    cp -R "$WORK/$package/usr/lib/python3/dist-packages/." "$folder/python/lib/python3.12/site-packages/"
  done
}

# bare NAME: QEMU's configure on such an environment with pip alone, by the same two functions as in `try`.
bare() {
  environment "$WORK/$1"
  configured "$WORK/$1" "$WORK/$1/python/bin/python3"
}

# try NAME PACKAGE...: ends with 0 if, on such an environment, both versions are read, the made-up package is built and
# loaded in both ways, and QEMU's configure finishes.
try() {
  local folder=$WORK/$1 python=$WORK/$1/python/bin/python3
  shift
  environment "$folder" "$@"
  mkdir "$folder/made-up" "$folder/made-up/made_up_379"
  printf 'ANSWER = 379\n' > "$folder/made-up/made_up_379/__init__.py"
  printf '%s\n' '[build-system]' 'requires = ["setuptools", "wheel"]' 'build-backend = "setuptools.build_meta"' \
    '[project]' 'name = "made-up-379"' 'version = "3.7.9"' '[tool.setuptools]' 'packages = ["made_up_379"]' \
    > "$folder/made-up/pyproject.toml"
  versions "$python" || return 1
  local pip=("$python" -I -m pip install --no-index --no-build-isolation --no-deps --disable-pip-version-check)
  bash "$CUT" run "${pip[@]}" --target "$folder/target" "$folder/made-up" || return 1
  "$python" -I -c 'import sys
sys.path.insert(0, sys.argv[1])
import made_up_379, importlib.metadata as metadata
print(f"  built and loaded from {made_up_379.__file__}: {made_up_379.ANSWER}, version {metadata.version(sys.argv[2])}")' \
    "$folder/target" made-up-379 || return 1
  # As QEMU's build does it with its own Python package: in place.
  bash "$CUT" run "${pip[@]}" --editable "$folder/made-up" || return 1
  "$python" -I -c 'import made_up_379
print(f"  installed in place and loaded from {made_up_379.__file__}: {made_up_379.ANSWER}")' || return 1
  configured "$folder" "$python" || return 1
}

# attempt WHICH NAME PACKAGE...: WHICH is `bare` or `try`. It runs with its output in a file and then in the log, and
# leaves its status in STATUS.
attempt() {
  local which=$1
  shift
  STATUS=0
  # Not in an `if` or before `||`: there bash would go on after a command of its own that fails.
  set +e
  (set -e; "$which" "$@") > "$WORK/$1.log" 2>&1
  STATUS=$?
  set -e
  say "with pip${2:+ and ${*:2}} alone, it ended with $STATUS:"
  cut -c1-300 "$WORK/$1.log" | sed -n '1,60p' | sed -E 's/^::(error|warning)::/  /; s/^/  | /'
}

# The control of both attempts. With pip alone, QEMU's configure must fail, and for setuptools: a line of its output other
# than the one that says it is checking for it must name it. A pass is a stop, and so is a failure for another reason.
needs_them() {
  local log=$WORK/none/configure.log own named
  # Whether there is anything on this system that configure could have read by mistake.
  own=$(python3 -I -c 'import importlib.metadata as metadata
for name in ("setuptools", "wheel"):
    try:
        print(name, metadata.version(name))
    except metadata.PackageNotFoundError:
        print(name, "none")')
  say "the runner's own system has: ${own//$'\n'/, }"
  attempt bare none
  [[ $STATUS != 0 ]] || stop "QEMU's configure finished with pip alone, so it reads setuptools from somewhere else, and nothing could be said of the files"
  [[ -s $log ]] || stop "with pip alone it failed before QEMU's configure said anything"
  named=$(grep -F setuptools "$log" | grep -v '^mkvenv: checking for ' | cut -c1-300 | sed -n '1,10p') || [[ $? == 1 ]]
  [[ -n $named ]] || stop "with pip alone QEMU's configure failed, but not for setuptools"
  say "with pip alone QEMU's configure fails, as it must. Its lines that name setuptools, ten at most:"
  sed 's/^/  | /' <<< "$named"
}

main() {
  [[ -n ${RUNNER_TEMP:-} && -n ${GITHUB_STEP_SUMMARY:-} ]] || stop "this script is CI's"
  WORK=$RUNNER_TEMP/control-379-packages
  readonly WORK
  mkdir "$WORK"
  bash .github/ci/apt-ubuntu.sh update
  bash .github/ci/apt-ubuntu.sh install -y "${BUILD_PACKAGES[@]}"
  say "the lists that apt read, and the key that signs them:"
  grep -E '^(Types|URIs|Suites|Components|Signed-By|Trusted|Allow-Insecure|Enabled):' "$RUNNER_TEMP/apt-ubuntu/parts/ubuntu.sources" | sed 's/^/  /'
  if grep -q -i -E '^(Trusted|Allow-Insecure|Allow-Weak|Allow-Downgrade-To-Insecure):' "$RUNNER_TEMP/apt-ubuntu/parts/ubuntu.sources"; then
    stop "Ubuntu's sources file loosens apt's check of the signature"
  fi
  [[ $(python3 -I -c 'import sys; print("%d.%d" % sys.version_info[:2])') == 3.12 ]] || stop "the runner's Python is not 3.12"

  local package
  for package in "${TWO[@]}" "$THIRD"; do
    figures "$package"
  done
  # Each file once, one after the other. The first answer that is no 200 ends the job.
  for package in "${TWO[@]}" "$THIRD"; do
    get "$package"
    contents "$package"
  done

  curl -fsSL --proto '=https' --proto-redir '=https' --max-time 900 -o "$WORK/$ARCHIVE" "https://download.qemu.org/$ARCHIVE"
  echo "$SHA256  $WORK/$ARCHIVE" | sha256sum -c -

  needs_them
  local alone
  attempt try two "${TWO[@]}"
  alone=$STATUS
  attempt try three "${TWO[@]}" "$THIRD"
  [[ $STATUS == 0 ]] || stop "the three files together are not enough"
  {
    echo "The Python packages for QEMU's build on a Mac, from Ubuntu 24.04's signed lists, each file fetched once from its address and compared:"
    echo
    echo "| File | Address | Bytes | SHA-256 |"
    echo "|---|---|---|---|"
    cat "$WORK/table"
    echo
    echo "With pip alone QEMU's configure fails for setuptools, so it doesn't read the runner's own packages."
    if [[ $alone == 0 ]]; then
      echo "setuptools and wheel are enough by themselves for the made-up package and for QEMU's configure: $THIRD is not needed."
    else
      echo "With $THIRD the made-up package is built and QEMU's configure finishes; without it, one of the steps failed (the job's log says which)."
    fi
  } | tee -a "$GITHUB_STEP_SUMMARY"
}

main "$@"
