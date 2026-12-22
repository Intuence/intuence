#!/usr/bin/env bash
# TASKS item 379's CONTROL, on a control branch only, never merged (its plan t379-own-qemu-plan-addition-v2). It builds
# QEMU 11.2.0 as the pin's change would, with the two scripts that the change would bring, on each image that CI builds
# QEMU on:
#   qemu-no-network.sh: the build runs where no network can be reached (QB1);
#   qemu-inputs.sh: the build's inputs from outside the archive, by name (QB3).
#
# Before anything depends on them, each must show that it can say no:
#   - the cut's check, called outside the cut, stops and names all three of its reasons;
#   - the list with a program that doesn't exist stops, and names it;
#   - the list without bzip2 doesn't stop, and prints it as "not in the record".
# Then it prints what the record needs: the bundled parts of the archive that the build used, with their versions; and,
# from a second build that is traced, every program that the build started, and every package whose headers it read.
#
# The build's own output is not printed, since a compiler's message can quote QEMU's source: on an error, ten lines at
# most, with the file's name, the line's number and the message. It boots nothing.
set -euo pipefail

readonly VERSION=11.2.0
readonly ARCHIVE=qemu-$VERSION.tar.xz
# The archive whose signature passed in run 50995317413.
readonly SHA256=baae6eac4a6dbeffaff194e23f0fe7f72514480071bb2d0f0e9b70c3b4aaded5
readonly PACKAGES=(build-essential flex bison ninja-build pkg-config python3-venv python3-setuptools python3-wheel
  libfdt-dev libglib2.0-dev libpixman-1-dev libslirp-dev)
readonly OPTIONS=(--target-list=x86_64-softmmu --enable-kvm --enable-slirp --enable-fdt=system --disable-download
  --disable-docs --disable-gtk --disable-sdl --disable-vnc --disable-tools)
readonly CUT=$PWD/.github/ci/qemu-no-network.sh
readonly INPUTS=$PWD/.github/ci/qemu-inputs.sh

say() {
  echo "as pinned: $*"
}

stop() {
  echo "::error::as pinned: $*" >&2
  exit 1
}

# The lines of a step's output that name an error, ten at most. A search that finds none ends with 1, an answer too.
errors() {
  grep -E '(^|[ :])(ERROR|FAILED|error|fatal error|fatal):' "$1" | cut -c1-300 | sed -n '1,10p' || [[ $? == 1 ]]
}

# step NAME COMMAND...: runs a step in the cut, with its whole output in a file, and stops if it fails.
step() {
  local name=$1 began=$SECONDS status=0
  shift
  bash "$CUT" run "$@" > "$WORK/$name.log" 2>&1 || status=$?
  if [[ $status != 0 ]]; then
    say "$name ended with $status after $((SECONDS - began)) s. Its lines that name an error, ten at most:"
    errors "$WORK/$name.log"
    stop "$name failed"
  fi
  say "$name: $((SECONDS - began)) s, in the cut: $(grep -m 1 '^qemu-no-network: ' "$WORK/$name.log")"
}

# The cut's own control: outside it, the check must stop, for all three reasons.
check_says_no() {
  local status=0 reason
  bash "$CUT" check > "$WORK/outside.log" 2>&1 || status=$?
  say "the cut's check, called outside the cut, ended with $status and said:"
  sed 's/^::error::/  /; s/^qemu/  qemu/' "$WORK/outside.log"
  [[ $status == 1 ]] || stop "the check outside the cut did not stop"
  for reason in 'the network interfaces are' 'sudo works' 'the groups are'; do
    grep -q "not cut off: $reason" "$WORK/outside.log" || stop "the check outside the cut did not say: $reason"
  done
  bash "$CUT" run true || stop "the check inside the cut stops too"
}

# planted FILE FROM TO: a copy of qemu-inputs.sh, as FILE, with FROM changed to TO in the one line that holds it.
planted() {
  sed "s/$2/$3/" "$INPUTS" > "$1"
  [[ $(diff "$INPUTS" "$1" | grep -c '^>') == 1 ]] || stop "the fault was not planted in one line of qemu-inputs.sh"
}

report() {
  bash "$1" report "$WORK/before" "$WORK/configure.log" "$WORK/qemu-$VERSION" "$WORK/qemu/bin/qemu-system-x86_64"
}

# The list's own controls, on two copies with a fault each.
inputs_say_no() {
  local status=0
  planted "$WORK/unknown.sh" 'python3 ninja make' 'python3 no-such-program ninja make'
  report "$WORK/unknown.sh" > "$WORK/unknown.log" 2>&1 || status=$?
  say "a list with a program that does not exist ended with $status: $(tail -n 1 "$WORK/unknown.log")"
  [[ $status == 1 ]] || stop "a missing program did not stop the list"
  grep -q 'the program no-such-program is missing' "$WORK/unknown.log" || stop "the list stopped, but not for the missing program"
  planted "$WORK/short.sh" 'sh bzip2 git' 'sh git'
  report "$WORK/short.sh" > "$WORK/short.log" 2>&1 || stop "the list without bzip2 stopped"
  say "a list without bzip2 says: $(grep 'bzip2' "$WORK/short.log")"
  grep -q '^not in the record: .*bzip2' "$WORK/short.log" || stop "the list without bzip2 did not say so"
}

# The parts of the archive that the build used, for the record. The digest holds them, so they don't move. No file of the
# archive is opened for this: the versions are pip's and Meson's own words, and the firmware is what was installed.
bundled() {
  local source=$WORK/qemu-$VERSION share=$WORK/qemu/share/qemu file name keyboard=0 descriptions=0 listed=0
  say "the archive's own Python packages that the build used:"
  "$source/build/pyvenv/bin/python3" -m pip show meson pycotap qemu.qmp 2> /dev/null |
    sed -n -E 's/^(Name|Version): /  \1: /p'
  say "the archive's own libraries that the build used, and the version that Meson gives (undefined: it has none of its own):"
  sed -n -E 's/^([A-Za-z0-9_.-]+)\| Project version: (.*)$/  \1: \2/p' "$WORK/configure.log" | sort -u
  # Every file, and not some names' patterns, which could miss one. Two kinds are only counted: the keyboard tables, and
  # the .json files, which describe firmware and hold none.
  say "every file installed under share/qemu, with its size and SHA-256:"
  find "$share" ! -type d -printf '%P\n' | LC_ALL=C sort > "$WORK/shared"
  while IFS= read -r name; do
    file=$share/$name
    case $name in
      keymaps/*) keyboard=$((keyboard + 1)) ;;
      *.json) descriptions=$((descriptions + 1)) ;;
      *)
        [[ -f $file ]] || stop "share/qemu/$name is not a file"
        listed=$((listed + 1))
        [[ ! -L $file ]] || name="$name (a link to $(readlink "$file"))"
        echo "  $name $(stat -L -c %s "$file") $(sha256sum "$file" | cut -d' ' -f1)"
        ;;
    esac
  done < "$WORK/shared"
  [[ $listed != 0 ]] || stop "share/qemu holds no file to list"
  say "$(wc -l < "$WORK/shared") files there: $listed listed, and left out $keyboard keyboard tables and $descriptions .json descriptions"
  echo "  SeaBIOS names itself: $(LC_ALL=C grep -a -o -h -E 'rel-[0-9][0-9.]*-[0-9]+-g[0-9a-f]+' "$share/bios-256k.bin" | sort -u | tr '\n' ' ')"
}

# Every file of every package here, with the package's name: dpkg's own lists. An older path without /usr gets it.
map_files() {
  awk '{
    name = FILENAME; sub(/.*\//, "", name); sub(/(:[a-z0-9]+)?\.list$/, "", name)
    if ($0 ~ /^\/(bin|sbin|lib|lib64)\//) $0 = "/usr" $0
    print $0 "\t" name
  }' /var/lib/dpkg/info/*.list > "$WORK/files"
}

# of_packages: reads paths, one to a line, and prints each package that owns one of them, with the number of paths.
of_packages() {
  local count path
  sort | uniq -c | while read -r count path; do
    echo "$count $(readlink -f "$path")"
  done | awk -v map="$WORK/files" '
    BEGIN { while ((getline line < map) > 0) { split(line, part, "\t"); of[part[1]] = part[2] } }
    { name = ($2 in of) ? of[$2] : "(of no package: " $2 ")"; total[name] += $1 }
    END { for (name in total) print "  " name ": " total[name] }' | LC_ALL=C sort
}

# A second build of the same source, traced: every program that it started. strace writes one file for each process. One
# thing it doesn't show: for a script it names the script, and not the interpreter that the script's first line names.
traced() {
  local trace=(strace -f -ff --seccomp-bpf -qq -s 0 -e "trace=execve,execveat" -e signal=none)
  bash .github/ci/apt-ubuntu.sh install -y strace > "$WORK/strace-install.log" 2>&1 || stop "strace was not installed"
  mkdir "$WORK/traced" "$WORK/calls"
  tar xf "$WORK/$ARCHIVE" -C "$WORK/traced"
  cd "$WORK/traced/qemu-$VERSION"
  step traced-configure "${trace[@]}" -o "$WORK/calls/configure" \
    ./configure --prefix="$WORK/traced/qemu" "${OPTIONS[@]}"
  step traced-build "${trace[@]}" -o "$WORK/calls/build" make -j"$(nproc)"
  step traced-install "${trace[@]}" -o "$WORK/calls/install" make install
  cd "$HERE"
  find "$WORK/calls" -type f -print0 | xargs -0 cat |
    sed -n -E 's/^execve(at)?\((AT_FDCWD, )?"([^"]+)".* = 0$/\3/p' > "$WORK/started"
  [[ -s $WORK/started ]] || stop "the trace holds no program"
  grep '^/' "$WORK/started" | awk -v folder="$WORK/traced/" 'index($0, folder) != 1' > "$WORK/started-outside" ||
    stop "the trace holds no program from outside the archive"
  say "the build started $(wc -l < "$WORK/started") programs, $(wc -l < "$WORK/started-outside") of them from outside the archive and its build. Those, by Ubuntu's package:"
  of_packages < "$WORK/started-outside"
  say "and by name:"
  sort "$WORK/started-outside" | uniq -c | sort -r -n | sed 's/^ */  /'
}

# The files outside the archive that the compiler read in the first build, by the list that ninja keeps of them.
headers() {
  /usr/bin/ninja -C "$WORK/qemu-$VERSION/build" -t deps 2> /dev/null | awk '/^    \// { print $1 }' |
    awk -v folder="$WORK/" 'index($0, folder) != 1' > "$WORK/headers"
  [[ -s $WORK/headers ]] || stop "ninja names no header from outside the archive"
  sort -u "$WORK/headers" > "$WORK/headers-once"
  say "the compiler read $(wc -l < "$WORK/headers-once") headers from outside the archive. By Ubuntu's package:"
  of_packages < "$WORK/headers-once"
}

main() {
  [[ -n ${RUNNER_TEMP:-} && -n ${GITHUB_STEP_SUMMARY:-} ]] || stop "this script is CI's"
  HERE=$PWD
  WORK=$RUNNER_TEMP/control-379-as-pinned
  readonly HERE WORK
  mkdir "$WORK"

  bash "$INPUTS" before "$WORK/before"
  bash .github/ci/apt-ubuntu.sh update
  bash .github/ci/apt-ubuntu.sh install -y "${PACKAGES[@]}"
  curl -fsSL --proto '=https' --proto-redir '=https' --max-time 900 -o "$WORK/$ARCHIVE" "https://download.qemu.org/$ARCHIVE"
  echo "$SHA256  $WORK/$ARCHIVE" | sha256sum -c -
  check_says_no

  tar xf "$WORK/$ARCHIVE" -C "$WORK"
  cd "$WORK/qemu-$VERSION"
  step configure ./configure --prefix="$WORK/qemu" "${OPTIONS[@]}"
  step build make -j"$(nproc)"
  step install make install
  cd "$HERE"
  [[ ! -e $WORK/qemu-$VERSION/subprojects/dtc/.git ]] || stop "a dtc was fetched after all"
  local banner
  banner=$("$WORK/qemu/bin/qemu-system-x86_64" --version)
  say "${banner%%$'\n'*}; no dtc was fetched"

  report "$INPUTS" | tee -a "$GITHUB_STEP_SUMMARY"
  inputs_say_no
  bundled
  map_files
  headers
  traced
  say "QEMU $VERSION builds as the pin's change would build it, on this image, and both scripts can say no" |
    tee -a "$GITHUB_STEP_SUMMARY"
}

main "$@"
