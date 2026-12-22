#!/usr/bin/env bash
# TASKS item 379's last CONTROL on Linux, on a control branch only, never merged (joint-branch-plan-v1). It runs the
# pull request's own install-qemu.sh, as it is, on each image that CI builds QEMU on, and shows:
#   - the cut's check, called outside the cut, stops and names all four of its reasons, Docker's socket among them. On an
#     image without that socket the fourth would not have been shown, so that is a stop too;
#   - the list of inputs with a program that doesn't exist stops, and names it; and without bzip2 it doesn't stop, and
#     prints it as "not in the record";
#   - configure's own help names --disable-containers, and a traced configure with the script's options starts no program
#     that runs containers, and no sudo;
#   - the firmware's folder holds the files of run 51009692950, by size and SHA-256;
#   - Podman's two paths, which no image has shown yet: with a socket file that this user may write to at each, the cut
#     refuses, names both, and doesn't start its command. With both gone it passes again. An image that has one of the
#     two already is a stop, for the Chief Security Architect. This part is the last one, so that stop hides nothing.
#
# The build's own output is not printed, since a compiler's message can quote QEMU's source: on an error, ten lines at
# most, with the file's name, the line's number and the message. It boots nothing.
set -euo pipefail

readonly VERSION=11.2.0
readonly CI=$PWD/.github/ci
readonly CUT=$CI/qemu-no-network.sh
readonly INPUTS=$CI/qemu-inputs.sh
readonly INSTALL=$CI/install-qemu.sh
# The 81 lines of run 51009692950, "NAME SIZE SHA-256" each.
readonly FIRMWARE=$CI/control-379-firmware.txt
# install-qemu.sh's options for configure, but for its folder. `same_options` holds the two equal.
readonly OPTIONS=(--target-list=x86_64-softmmu --enable-kvm --enable-slirp --enable-fdt=system --disable-download
  --disable-containers --disable-docs --disable-gtk --disable-sdl --disable-vnc --disable-tools)
# What configure started in its search in run 51009692950, and must not start now.
readonly UNWANTED='/(docker|podman|newuidmap|sudo|docker-buildx|docker-compose)$'

say() {
  echo "the pin: $*"
}

stop() {
  echo "::error::the pin: $*" >&2
  exit 1
}

# The lines of a file that name an error, ten at most. A search that finds none ends with 1, an answer too.
errors() {
  grep -E '(^|[ :])(ERROR|FAILED|error|fatal error|fatal):' "$1" | cut -c1-300 | sed -n '1,10p' || [[ $? == 1 ]]
}

# The options in OPTIONS are the ones that install-qemu.sh gives configure, no more and no fewer.
same_options() {
  grep -v '^#' "$INSTALL" | grep -o -E -- '--(target-list|enable|disable)[a-z0-9=_-]*' | LC_ALL=C sort > "$WORK/options-there"
  printf '%s\n' "${OPTIONS[@]}" | LC_ALL=C sort > "$WORK/options-here"
  diff "$WORK/options-there" "$WORK/options-here" || stop "this control's options are not install-qemu.sh's"
  say "the options are install-qemu.sh's own, ${#OPTIONS[@]} of them"
}

check_says_no() {
  local status=0 reason socket
  # By sudo, since a folder that is closed to this user would hide its socket.
  for socket in /run/docker.sock "$SYSTEM_PODMAN" "$OWN_PODMAN"; do
    if sudo test -e "$socket"; then
      say "this image has $socket"
    else
      say "this image has no $socket"
    fi
  done
  # With this one no step in the cut could start. The other of Podman's two is for the last part.
  if sudo test -e "$OWN_PODMAN"; then
    stop "the user's own Podman socket is there: the Chief Security Architect decides"
  fi
  bash "$CUT" check > "$WORK/outside.log" 2>&1 || status=$?
  say "the cut's check, called outside the cut, ended with $status and said:"
  sed 's/^::error::/  /; s/^qemu/  qemu/' "$WORK/outside.log"
  [[ $status == 1 ]] || stop "the check outside the cut did not stop"
  for reason in 'the network interfaces are' 'sudo works' 'the groups are' 'this user may write to /run/docker.sock'; do
    grep -q "not cut off: $reason" "$WORK/outside.log" || stop "the check outside the cut did not say: $reason"
  done
  bash "$CUT" run true || stop "the check inside the cut stops too"
}

install() {
  local began=$SECONDS status=0
  bash "$INSTALL" > "$WORK/install.log" 2>&1 || status=$?
  if [[ $status != 0 ]]; then
    say "install-qemu.sh ended with $status after $((SECONDS - began)) s. Its lines that name an error, ten at most:"
    errors "$WORK/install.log"
    stop "install-qemu.sh failed"
  fi
  say "install-qemu.sh: $((SECONDS - began)) s. In the cut, $(grep -c '^qemu-no-network: lo is the only interface' "$WORK/install.log") times:"
  grep '^qemu-no-network: ' "$WORK/install.log" | LC_ALL=C sort -u
  say "what it said of its inputs:"
  sed -n '/^The inputs of QEMU/,$p' "$WORK/install.log"
  grep -q ', 0 of them not in the record$' "$WORK/install.log" || stop "an input is not in the record"
}

# planted FILE FROM TO: a copy of qemu-inputs.sh, as FILE, with FROM changed to TO in the one line that holds it.
planted() {
  sed "s/$2/$3/" "$INPUTS" > "$1"
  [[ $(diff "$INPUTS" "$1" | grep -c '^>') == 1 ]] || stop "the fault was not planted in one line of qemu-inputs.sh"
}

report() {
  bash "$1" report "$RUNNER_TEMP/packages-before-qemu" "$RUNNER_TEMP/qemu-configure.log" "$SOURCE" "$PROGRAM"
}

inputs_say_no() {
  local status=0
  planted "$WORK/unknown.sh" 'python3 ninja make' 'python3 no-such-program ninja make'
  report "$WORK/unknown.sh" > "$WORK/unknown.log" 2>&1 || status=$?
  say "a list with a program that does not exist ended with $status: $(tail -n 1 "$WORK/unknown.log")"
  [[ $status == 1 ]] || stop "a missing program did not stop the list"
  grep -q 'the program no-such-program is missing' "$WORK/unknown.log" || stop "the list stopped, but not for the missing program"
  planted "$WORK/short.sh" 'sh bash bzip2 basename' 'sh bash basename'
  report "$WORK/short.sh" > "$WORK/short.log" 2>&1 || stop "the list without bzip2 stopped"
  grep -q '^not in the record: .*bzip2' "$WORK/short.log" || stop "the list without bzip2 did not say so"
  say "a list without bzip2 says: $(grep '^not in the record: ' "$WORK/short.log")"
}

no_containers() {
  local trace=(strace -f -ff --seccomp-bpf -qq -s 0 -e "trace=execve,execveat" -e signal=none)
  cd "$SOURCE"
  bash "$CUT" run ./configure --help > "$WORK/help.log" 2>&1 || stop "configure --help failed"
  grep -E -- '(^|[^a-z])containers' "$WORK/help.log" > "$WORK/help-containers" || stop "configure's help does not name containers"
  say "configure's help says:"
  sed 's/^ */  /' "$WORK/help-containers"
  grep -q -- '--disable-containers' "$WORK/help-containers" || stop "configure's help does not name --disable-containers"

  cd "$HERE"
  bash "$CI/apt-ubuntu.sh" install -y strace > "$WORK/strace-install.log" 2>&1 || stop "strace was not installed"
  mkdir "$WORK/traced" "$WORK/calls"
  tar xf "$RUNNER_TEMP/qemu.tar.xz" -C "$WORK/traced"
  cd "$WORK/traced/qemu-$VERSION"
  bash "$CUT" run "${trace[@]}" -o "$WORK/calls/configure" ./configure --prefix="$WORK/traced/qemu" "${OPTIONS[@]}" \
    > "$WORK/traced.log" 2>&1 || {
    errors "$WORK/traced.log"
    stop "the traced configure failed"
  }
  cd "$HERE"
  find "$WORK/calls" -type f -print0 | xargs -0 cat |
    sed -n -E 's/^execve(at)?\((AT_FDCWD, )?"([^"]+)".* = 0$/\3/p' > "$WORK/started"
  # The trace's own control: it must hold programs that configure is known to start.
  grep -q -x '/usr/bin/pkg-config' "$WORK/started" || stop "the trace names no pkg-config, so it can't be read"
  if grep -E "$UNWANTED" "$WORK/started" > "$WORK/unwanted"; then
    sort "$WORK/unwanted" | uniq -c
    stop "configure still starts a program that runs containers, or sudo"
  fi
  say "the traced configure started $(wc -l < "$WORK/started") programs, and none that runs containers, and no sudo"
}

firmware() {
  local name file
  while IFS= read -r name; do
    file=$SHARE/$name
    case $name in
      keymaps/* | *.json) ;;
      *) echo "$name $(stat -L -c %s "$file") $(sha256sum "$file" | cut -d' ' -f1)" ;;
    esac
  done < <(find "$SHARE" ! -type d -printf '%P\n' | LC_ALL=C sort) > "$WORK/firmware"
  [[ $(wc -l < "$FIRMWARE") == 81 ]] || stop "the list to compare with does not have 81 lines"
  diff "$FIRMWARE" "$WORK/firmware" || stop "the firmware's folder is not the one of run 51009692950"
  say "the firmware's folder holds the same 81 files as run 51009692950, by size and SHA-256"
}

# make_folder FOLDER: makes it if it isn't there, and remembers that it did, the newest first.
make_folder() {
  if ! sudo test -e "$1"; then
    sudo mkdir -m 755 "$1"
    MADE=("$1" "${MADE[@]}")
  fi
}

# It makes only what isn't there, and takes away only what it made, before it looks at the answer. Podman's own folder
# may be there and closed to this user, who then could not write to a socket in it: it is opened for this one call, and
# gets its own mode back.
podman_sockets() {
  local socket folder closed="" status=0
  for socket in "$SYSTEM_PODMAN" "$OWN_PODMAN"; do
    if sudo test -e "$socket"; then
      stop "this image has $socket already: the Chief Security Architect decides"
    fi
  done
  MADE=()
  make_folder "${SYSTEM_PODMAN%/*}"
  make_folder "/run/user/$(id -u)"
  make_folder "${OWN_PODMAN%/*}"
  if [[ ! -x ${SYSTEM_PODMAN%/*} ]]; then
    closed=$(stat -c %a "${SYSTEM_PODMAN%/*}")
    sudo chmod 755 "${SYSTEM_PODMAN%/*}"
  fi
  for socket in "$SYSTEM_PODMAN" "$OWN_PODMAN"; do
    sudo /usr/bin/python3 -I -c 'import socket, sys; socket.socket(socket.AF_UNIX).bind(sys.argv[1])' "$socket"
    sudo chmod 666 "$socket"
  done

  bash "$CUT" run touch "$WORK/podman-started" > "$WORK/podman.log" 2>&1 || status=$?

  sudo rm "$SYSTEM_PODMAN" "$OWN_PODMAN"
  for folder in "${MADE[@]}"; do
    sudo rmdir "$folder"
  done
  [[ -z $closed ]] || sudo chmod "$closed" "${SYSTEM_PODMAN%/*}"

  say "for Podman's two sockets it made ${#MADE[@]} folders (${MADE[*]}), and took them away again"
  [[ -z $closed ]] || say "${SYSTEM_PODMAN%/*} was there with mode $closed, was opened for this one call, and has mode $(stat -c %a "${SYSTEM_PODMAN%/*}") again"
  say "with a socket at both of Podman's paths, the cut ended with $status and said:"
  sed 's/^::error::/  /; s/^qemu/  qemu/' "$WORK/podman.log"
  [[ $status == 1 ]] || stop "Podman's two sockets did not stop the cut"
  for socket in "$SYSTEM_PODMAN" "$OWN_PODMAN"; do
    grep -q -x -F "qemu-no-network: not cut off: this user may write to $socket" "$WORK/podman.log" ||
      stop "the cut did not name $socket"
  done
  [[ ! -e $WORK/podman-started ]] || stop "the cut refused, but its command had started"
  bash "$CUT" run touch "$WORK/podman-started" || stop "the cut still refuses with both sockets gone"
  [[ -e $WORK/podman-started ]] || stop "the cut passed, but its command did not run"
}

main() {
  [[ -n ${RUNNER_TEMP:-} && -n ${GITHUB_STEP_SUMMARY:-} ]] || stop "this script is CI's"
  SYSTEM_PODMAN=/run/podman/podman.sock
  OWN_PODMAN=/run/user/$(id -u)/podman/podman.sock
  readonly SYSTEM_PODMAN OWN_PODMAN
  HERE=$PWD
  WORK=$RUNNER_TEMP/control-379-pin
  SOURCE=$RUNNER_TEMP/qemu-$VERSION
  PROGRAM=$HOME/qemu/bin/qemu-system-x86_64
  SHARE=$HOME/qemu/share/qemu
  readonly HERE WORK SOURCE PROGRAM SHARE
  mkdir "$WORK"
  same_options
  check_says_no
  install
  inputs_say_no
  no_containers
  firmware
  podman_sockets
  say "$("$PROGRAM" --version | sed -n 1p): the pull request's own script builds it on this image, and its two scripts can say no"
}

main "$@"
