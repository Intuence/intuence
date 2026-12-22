#!/usr/bin/env bash
# TASKS item 379's CONTROL, on a control branch only, never merged (its plan t379-own-qemu-plan-v2, section 4, job 2).
# What does the build of QEMU 11.2.0 fetch, and does it finish with nothing fetched (SF-49)?
#
# install-qemu.sh's build fetches a second source during configure: dtc, the device-tree library, from gitlab.com. The
# Chief Security Architect's three steps, in his order:
#   1. The build as it is today, with the network off and Ubuntu's libfdt-dev not installed yet. It must stop at its
#      fetch of dtc, which shows that the cut works.
#   2. The build as it is meant to be: Ubuntu's libfdt-dev, configure told not to download, and configure, make and
#      make install with the network off. It must finish.
#   3. A search of the archive for the id of the commit that is fetched today. It prints file names only.
#
# "The network off" is a network namespace of its own (unshare --net), where there is no way out. That is shown each
# time first: a listener on the runner's own address answers outside, and cannot be reached inside. Inside there is no
# sudo, none of the runner's further groups, and an empty home folder, so that neither a program with more rights nor an
# older download in a cache can help the build.
#
# It is given the digest of the archive whose signature passed (SIGNED_SHA256, the signature job's output), and takes
# no other archive. The build's own output is not printed, since a compiler's message can quote QEMU's source: on an
# error, ten lines at most, with the file's name, the line's number and the message.
set -euo pipefail

readonly VERSION=11.2.0
readonly ARCHIVE=qemu-$VERSION.tar.xz
readonly SHA256=baae6eac4a6dbeffaff194e23f0fe7f72514480071bb2d0f0e9b70c3b4aaded5
# The commit of dtc that run 50964487233 fetched, for 11.1.3 and for 11.2.0.
readonly DTC=b6910bec11614980a21e46fbccc35934b671bd81
readonly PORT=48379
# install-qemu.sh's own packages and options.
readonly PACKAGES=(build-essential flex bison ninja-build pkg-config python3-venv libglib2.0-dev libpixman-1-dev
  libslirp-dev)
readonly OPTIONS=(--target-list=x86_64-softmmu --enable-kvm --enable-slirp --disable-docs --disable-gtk --disable-sdl
  --disable-vnc --disable-tools)

say() {
  echo "no network: $*"
}

stop() {
  echo "::error::no network: $*" >&2
  exit 1
}

# The nine EDK2 files that QEMU 11.2.0 installed in run 50964487233, by name, length in bytes and SHA-256.
firmware() {
  cat << 'END'
edk2-aarch64-code.fd 67108864 67b319d14dc0d20333950b22df5732c8f1a5d39de22208783341be2f9052d3c0
edk2-aarch64-vars.fd 67108864 b3b855c5a80310168051164986855692d1bdb06e67619856177965cd87c6774f
edk2-licenses.txt 42903 1ddeaed2e7d2e9ecb960bdfc1b8ee45387aff70d056d985d145949af3951657c
edk2-loongarch64-code.fd 16777216 1bf389e7fdb83c07eb38987579549165c1997536272189c822244cfdbbcb9670
edk2-loongarch64-vars.fd 16777216 adbfcb31d6470ef090220baeb53559e26323b6cfb5e7614f879e89608a3ed748
edk2-riscv64-code.fd 33554432 3b5077dbe2812ccbb828599a668f0c5ed46ceb171377d540eb85b5978ef4e62d
edk2-riscv64-vars.fd 33554432 ea8094e953b1215444bd001ee1cf22818f1f7f8abcb158e62180cbaa6c1f70af
edk2-x86_64-code.fd 3653632 3c50ff1f61152d1d859c091714b2eb491fcaba53aefdb6449714de12cc31dfae
edk2-x86_64-secure-code.fd 3653632 1e2520561f1b75208f62241c2ba3f7fb79dde151d21e02bdcfec6c1ac66c845f
END
}

# reach ADDRESS: one connection to the listener, given up after 5 s.
reach() {
  timeout 5 bash -c 'exec 3<> "/dev/tcp/$1/$2"' reach "$1" "$PORT"
}

# errors LOG: the lines of a step's output that name an error, ten at most. A search that finds none ends with 1, and
# that is an answer too.
errors() {
  grep -E '(^|[ :])(ERROR|FAILED|error|fatal error|fatal):' "$1" | cut -c1-300 | sed -n '1,10p' || [[ $? == 1 ]]
}

# step NAME COMMAND...: runs a step with its whole output in a file, and stops if it fails.
step() {
  local name=$1 began=$SECONDS status=0
  shift
  "$@" > "$WORK/$name.log" 2>&1 || status=$?
  if [[ $status != 0 ]]; then
    say "$name ended with $status after $((SECONDS - began)) s. Its lines that name an error, ten at most:"
    errors "$WORK/$name.log"
    stop "$name failed"
  fi
  say "$name: $((SECONDS - began)) s"
}

# The Python packages that configure looked for and installed, in its own words.
python_packages() {
  sed -n -E 's/^mkvenv: (checking for|installing) /no network: configure on its Python packages: \1 /p' "$1"
}

# The namespace's own control. Its arguments: the outer namespace's name, and the listener's address.
cut_off() {
  local outer=$1 address=$2 own interfaces words
  own=$(readlink /proc/self/ns/net)
  [[ $own != "$outer" ]] || stop "this is still the runner's own network"
  interfaces=$(awk -F: 'NR > 2 { gsub(/ /, "", $1); print $1 }' /proc/net/dev | tr '\n' ' ')
  [[ $interfaces == "lo " ]] || stop "the network interfaces in here are: $interfaces"
  if words=$(reach "$address" 2>&1); then
    stop "the listener on the runner's address was reached from in here, so the network is not off"
  fi
  # Bash's own words for the refusal, without the address.
  say "inside, a connection to the listener ends so: ${words//"$address"/the runner}"
  if sudo -n true 2> /dev/null; then
    stop "sudo works in here, so the build could leave"
  fi
  say "inside, the only interface is lo, sudo does not work, and the groups are: $(id -Gn)"
}

# Step 1, inside: today's configure, as install-qemu.sh gives it. It must stop at its fetch of dtc.
today() {
  local status=0 named
  mkdir "$WORK/today"
  cd "$WORK/today"
  tar xf "$WORK/$ARCHIVE"
  cd "qemu-$VERSION"
  ./configure --prefix="$WORK/today/qemu" "${OPTIONS[@]}" > "$WORK/today.log" 2>&1 || status=$?
  python_packages "$WORK/today.log"
  [[ $status != 0 ]] ||
    stop "today's configure finished with the network off and without libfdt-dev, so this shows no fetch to cut"
  say "today's configure ended with $status. Its lines that name an error, ten at most:"
  errors "$WORK/today.log"
  named=$(grep -c -E 'gitlab\.com.*dtc' "$WORK/today.log") || [[ $? == 1 ]]
  [[ $named != 0 ]] || stop "today's configure stopped, but not at its fetch of dtc from gitlab.com"
  say "today's build stops at its fetch of dtc from gitlab.com, so the cut works"
}

# Step 2, inside: the build as it is meant to be.
meant() {
  mkdir "$WORK/meant"
  cd "$WORK/meant"
  tar xf "$WORK/$ARCHIVE"
  say "the wheels that the archive holds: $(find "qemu-$VERSION/python/wheels" -name '*.whl' -printf '%f ' | tr -d '\n')"
  cd "qemu-$VERSION"
  step configure ./configure --prefix="$WORK/qemu" "${OPTIONS[@]}" --enable-fdt=system --disable-download
  python_packages "$WORK/configure.log"
  sed -n -E 's/^[[:space:]]*(fdt support|slirp support|KVM support|TCG support)[[:space:]]*:[[:space:]]*(.*)$/no network: configure says: \1: \2/p' \
    "$WORK/configure.log"
  step build make -j"$(nproc)"
  step install make install
}

# owner FILE: Ubuntu's package that a file is of. dpkg may know it by its path under /usr, or by the older one without.
owner() {
  dpkg -S "$1" 2> /dev/null | cut -d: -f1 || dpkg -S "${1#/usr}" 2> /dev/null | cut -d: -f1
}

# What was built, looked at from outside the namespace.
report() {
  local source=$WORK/meant/qemu-$VERSION program=$WORK/qemu/bin/qemu-system-x86_64 share=$WORK/qemu/share/qemu
  local banner
  banner=$("$program" --version)
  banner=${banner%%$'\n'*}
  [[ $banner == *"version $VERSION"* ]] || stop "the program says: $banner"
  say "$banner; the program's SHA-256 $(sha256sum "$program" | cut -d' ' -f1)"

  say "the libraries it loads:"
  ldd "$program" | sed -E 's/ \(0x[0-9a-f]+\)$//; s/^[[:space:]]*/  /' | tee "$WORK/libraries"
  if grep -q 'not found' "$WORK/libraries"; then
    stop "a library is missing"
  fi
  local fdt of
  fdt=$(awk '$1 ~ /^libfdt/ { print $3 }' "$WORK/libraries")
  [[ -n $fdt ]] || stop "the program loads no libfdt, so it may hold a copy of its own"
  fdt=$(readlink -f "$fdt")
  of=$(owner "$fdt") || stop "no package of Ubuntu's owns $fdt"
  [[ $of == libfdt* ]] || stop "$fdt is of the package $of"
  say "libfdt is $fdt, of Ubuntu's package $of"
  [[ ! -e $source/subprojects/dtc/.git ]] || stop "a dtc was fetched after all"
  [[ -z $(find "$source/build" -name 'libfdt.a' -print -quit) ]] || stop "a libfdt was built here"
  say "no dtc was fetched, and no libfdt was built"

  say "the Python packages that the build used, and where each is:"
  "$source/build/pyvenv/bin/python3" -m pip show meson pycotap qemu.qmp setuptools wheel pip 2> /dev/null |
    sed -n -E 's/^(Name|Version|Location): /  \1: /p'

  local name length sum wrong=0 found
  while read -r name length sum; do
    if [[ -f $share/$name && $(stat -c %s "$share/$name") == "$length" && $(sha256sum "$share/$name" | cut -d' ' -f1) == "$sum" ]]; then
      say "$name: $length bytes, $sum, as in run 50964487233"
    else
      echo "::error::no network: $name is missing, or not as in run 50964487233"
      wrong=1
    fi
  done < <(firmware)
  found=$(find "$share" -maxdepth 1 -name 'edk2-*' | wc -l)
  [[ $wrong == 0 && $found == 9 ]] || stop "the firmware differs from run 50964487233's ($found edk2 files here, 9 there)"
  say "space: $(du -sm "$source" | cut -f1) MiB for the source and the build, $(du -sm "$WORK/qemu" | cut -f1) MiB installed"
}

# installed FILE: every package of this machine with its version.
installed() {
  # shellcheck disable=SC2016 # dpkg-query's own names, not the shell's
  dpkg-query -W -f '${Package} ${Version}\n' | sort > "$1"
}

# For the record of the build's inputs (condition QB3): Ubuntu's packages that this job installed, and those that the
# build took from the runner's image: the programs that configure found, and the libraries that QEMU loads.
inputs() {
  local path of
  installed "$WORK/after"
  echo "Ubuntu's packages that this job installed or moved, and their versions:"
  comm -13 "$WORK/before" "$WORK/after" | sed 's/^/  /'
  echo "The packages behind the programs that configure found and the libraries that QEMU loads, and their versions:"
  {
    sed -n -E 's/^Program .* found: YES.* \((\/usr\/[^ )]+).*$/\1/p' "$WORK/configure.log"
    awk '$2 == "=>" { print $3 }' "$WORK/libraries"
  } | sort -u | while read -r path; do
    path=$(readlink -f "$path")
    of=$(owner "$path") || of="(of no package: $path)"
    echo "$of"
  done | sort -u > "$WORK/owners"
  # The whole name, so that one package's name inside another's does not count.
  awk 'NR == FNR { version[$1] = $2; next } { print "  " $0, ($1 in version ? version[$1] : "") }' "$WORK/after" "$WORK/owners"
  echo "And the compiler: $(cc --version | sed -n 1p); make: $(make --version | sed -n 1p)"
}

# Step 3: does the id of the commit stand in the archive? File names only, from a copy that no build has touched.
search() {
  local status=0
  mkdir "$WORK/search"
  tar xf "$WORK/$ARCHIVE" -C "$WORK/search"
  (cd "$WORK/search" && grep -r -l -F -e "$DTC" "qemu-$VERSION") > "$WORK/names" || status=$?
  case $status in
    0)
      say "the id $DTC stands in the archive, in:"
      sed 's/^/  /' "$WORK/names"
      ;;
    1) stop "the id $DTC does not stand in the archive, so this goes back to the Chief Security Architect" ;;
    *) stop "the search ended with $status" ;;
  esac
}

# enter MODE: this script again, with the network off.
enter() {
  sudo unshare --net -- setpriv --reuid="$(id -u)" --regid="$(id -g)" --clear-groups --no-new-privs \
    env -i HOME="$WORK/home" PATH=/usr/bin:/bin:/usr/sbin:/sbin LANG=C.UTF-8 WORK="$WORK" \
    bash "$PWD/.github/ci/control-379-no-network.sh" inside "$1" "$(readlink /proc/self/ns/net)" "$ADDRESS"
  # The listener still answers, so what was refused inside was refused by the namespace.
  reach "$ADDRESS" || stop "the listener ended meanwhile, so the refusal inside shows nothing"
}

main() {
  [[ -n ${RUNNER_TEMP:-} && -n ${GITHUB_STEP_SUMMARY:-} ]] || stop "this script is CI's"
  [[ ${SIGNED_SHA256:-} == "$SHA256" ]] || stop "the signature job passed the digest '${SIGNED_SHA256:-}', not $SHA256"
  WORK=$RUNNER_TEMP/control-379-no-network
  readonly WORK
  mkdir "$WORK" "$WORK/home" "$WORK/empty"

  installed "$WORK/before"
  bash .github/ci/apt-ubuntu.sh update
  bash .github/ci/apt-ubuntu.sh install -y "${PACKAGES[@]}"
  curl -fsSL --proto '=https' --proto-redir '=https' --max-time 900 -o "$WORK/$ARCHIVE" "https://download.qemu.org/$ARCHIVE"
  echo "$SHA256  $WORK/$ARCHIVE" | sha256sum -c -

  # The cut's control, outside: a listener on the runner's own address, which does answer here.
  local listener tries
  ADDRESS=$(hostname -I | awk '{ print $1 }')
  readonly ADDRESS
  [[ -n $ADDRESS ]] || stop "the runner has no address of its own"
  python3 -I -m http.server "$PORT" --bind "$ADDRESS" --directory "$WORK/empty" > "$WORK/listener.log" 2>&1 &
  listener=$!
  # shellcheck disable=SC2064 # the listener's number as it is now
  trap "kill $listener 2> /dev/null || true" EXIT
  for ((tries = 0; tries < 50; tries++)); do
    if reach "$ADDRESS" 2> /dev/null; then
      break
    fi
    sleep 0.2
  done
  reach "$ADDRESS" 2> /dev/null || stop "the listener does not answer outside, so a refusal inside would show nothing"
  say "outside, the listener on the runner's own address answers"

  say "step 1: the build as it is today"
  enter today
  # Between the two builds, and by apt alone: the first must run without it.
  bash .github/ci/apt-ubuntu.sh install -y libfdt-dev
  say "step 2: the build as it is meant to be"
  enter meant
  report
  inputs | tee -a "$GITHUB_STEP_SUMMARY"
  say "step 3: the search for the commit's id"
  search
  say "QEMU $VERSION builds with nothing fetched, on Ubuntu's libfdt, with run 50964487233's firmware" |
    tee -a "$GITHUB_STEP_SUMMARY"
}

if [[ ${1:-} == inside ]]; then
  readonly WORK
  cut_off "$3" "$4"
  case $2 in
    today) today ;;
    meant) meant ;;
    *) stop "'$2' is neither today nor meant" ;;
  esac
else
  main "$@"
fi
