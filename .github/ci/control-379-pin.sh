#!/usr/bin/env bash
# TASKS item 379's last CONTROL on Linux, on a control branch only, never merged (joint-branch-plan-v1). This is its second
# version. The first stopped in run 51050567036, since configure starts programs that run containers although it is given
# --disable-containers. It is called with one word, so that a stop in one part hides nothing of the other.
#
# `build` runs the pull request's own install-qemu.sh, as it is, on each image that CI builds QEMU on, and shows:
#   - the cut's check, called outside the cut, stops and names all four of its reasons, Docker's socket among them. On an
#     image without that socket the fourth would not have been shown, so that is a stop too;
#   - which sockets under /run the user may write to inside the cut: a line for the record, and never a stop;
#   - the list of inputs with a program that doesn't exist stops, and names it; and without bzip2 it doesn't stop, and
#     prints it as "not in the record";
#   - configure's own help names --disable-containers;
#   - the firmware's folder holds the files of run 51009692950, by size and SHA-256;
#   - Podman's two paths. Where an image has nothing at a path, a socket file that this user may write to is planted there,
#     and the cut must refuse, name exactly the planted ones, and not start its command. With them gone it passes again.
#     Ubuntu 24.04 has the system's socket. That one and its folder are looked at, and never changed.
#
# `trace` builds QEMU once more, traced, with the script's options: configure, make and make install, each in the cut. Every
# program that they start from outside the archive must be of a package that docs/toolchain/QEMU_BUILD.md names for this
# image (control-379-packages.txt has them), or be one of six programs by its path. Any other is a stop. It prints the
# whole list, and on that same list it shows that the comparison can say no.
#
# What the trace doesn't show: of a script it names the script, and not the interpreter in the script's first line. Nor
# does it show the files that the compiler and the linker read.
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
# "IMAGE PACKAGE" each: the packages of the page's table and its further ones, without the two that the page calls "found
# by configure and not started". So if the build ever starts one of those two, that is a stop. The page itself comes with
# the pull request's last commit, so it isn't on this branch.
readonly PACKAGES=$CI/control-379-packages.txt
readonly NOT_STARTED=(dbus-daemon diffutils)
# install-qemu.sh's options for configure, but for its folder. `same_options` holds the two equal.
readonly OPTIONS=(--target-list=x86_64-softmmu --enable-kvm --enable-slirp --enable-fdt=system --disable-download
  --disable-containers --disable-docs --disable-gtk --disable-sdl --disable-vnc --disable-tools)
# What configure starts in its search beside the build's inputs, as runs 51009692950 and 51050567036 showed. They are
# programs of the runner's image, and they run in the cut.
readonly SIX=(/usr/bin/docker /usr/bin/podman /usr/bin/newuidmap /usr/bin/sudo
  /usr/libexec/docker/cli-plugins/docker-buildx /usr/libexec/docker/cli-plugins/docker-compose)

say() {
  echo "the pin: $*"
}

stop() {
  echo "::error::the pin: $*" >&2
  exit 1
}

# What is particular to each of the two images: its name in PACKAGES; the packages of the programs that the build started in
# run 51009692950 and that qemu-inputs.sh doesn't print; and whether the system's own Podman socket is there.
image() {
  case ${ImageOS:-} in
    ubuntu24)
      IMAGE=ubuntu-24.04
      FURTHER=(cpp-13-x86-64-linux-gnu)
      SYSTEM_IS_REAL=yes
      ;;
    ubuntu26)
      IMAGE=ubuntu-26.04
      FURTHER=(cpp-15-x86-64-linux-gnu gnu-coreutils)
      SYSTEM_IS_REAL=no
      ;;
    *) stop "this image is neither ubuntu24 nor ubuntu26: ${ImageOS:-it has no name}" ;;
  esac
  readonly IMAGE FURTHER SYSTEM_IS_REAL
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

# A line for the record, and never a stop: the sockets under /run that this user may write to inside the cut. find ends
# with 1 where a folder is closed to it.
open_sockets() {
  local status=0
  bash "$CUT" run find /run -type s -writable > "$WORK/open-sockets.log" 2> "$WORK/open-sockets.err" || status=$?
  if [[ $status -gt 1 ]] || ! grep -q '^qemu-no-network: lo is the only interface' "$WORK/open-sockets.log"; then
    say "the sockets that the user may write to inside the cut could not be listed: it ended with $status"
    return 0
  fi
  grep '^/' "$WORK/open-sockets.log" | LC_ALL=C sort > "$WORK/open-sockets" || [[ $? == 1 ]]
  say "inside the cut the user may write to $(wc -l < "$WORK/open-sockets") sockets under /run: $(tr '\n' ' ' < "$WORK/open-sockets")"
}

install() {
  local began=$SECONDS status=0 times
  bash "$INSTALL" > "$WORK/install.log" 2>&1 || status=$?
  if [[ $status != 0 ]]; then
    say "install-qemu.sh ended with $status after $((SECONDS - began)) s. Its lines that name an error, ten at most:"
    errors "$WORK/install.log"
    stop "install-qemu.sh failed"
  fi
  times=$(grep -c '^qemu-no-network: lo is the only interface' "$WORK/install.log") || [[ $? == 1 ]]
  say "install-qemu.sh: $((SECONDS - began)) s. In the cut, $times times:"
  grep '^qemu-no-network: ' "$WORK/install.log" | LC_ALL=C sort -u
  say "what it said of its inputs:"
  sed -n '/^The inputs of QEMU/,$p' "$WORK/install.log"
  [[ $times == 3 ]] || stop "install-qemu.sh ran in the cut $times times, and not three: the Chief Security Architect decides"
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

help_names_the_option() {
  cd "$SOURCE"
  bash "$CUT" run ./configure --help > "$WORK/help.log" 2>&1 || stop "configure --help failed"
  cd "$HERE"
  grep -E -- '(^|[^a-z])containers' "$WORK/help.log" > "$WORK/help-containers" || stop "configure's help does not name containers"
  say "configure's help says:"
  sed 's/^ */  /' "$WORK/help-containers"
  grep -q -- '--disable-containers' "$WORK/help-containers" || stop "configure's help does not name --disable-containers"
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

# change COMMAND... PATH: every command of Podman's part that changes something goes through here. Where the system's own
# socket is real, one that names it, its folder or anything else in there is refused before it starts.
change() {
  local path=${*: -1}
  if [[ $SYSTEM_IS_REAL == yes && ($path == "$SYSTEM_FOLDER" || $path == "$SYSTEM_FOLDER"/*) ]]; then
    stop "a command would have changed $path, which is the image's own"
  fi
  sudo "$@"
}

# make_folder FOLDER: makes it if it isn't there, and remembers that it did, the newest first.
make_folder() {
  if ! sudo test -e "$1"; then
    change mkdir -m 755 "$1"
    MADE=("$1" "${MADE[@]}")
  fi
}

# plant SOCKET: a socket file that everybody may write to. It is remembered only once it was made here, so that nothing else
# can be taken away as if it were ours.
plant() {
  change /usr/bin/python3 -I -c 'import socket, sys; socket.socket(socket.AF_UNIX).bind(sys.argv[1])' "$1"
  PLANTED+=("$1")
  change chmod 666 "$1"
}

# Takes away what this part planted and made, and nothing else. It runs once: after the call, or at any stop before.
take_away() {
  local path
  trap - EXIT
  for path in "${PLANTED[@]}"; do
    change rm "$path" || say "$path was planted here and could not be taken away"
  done
  for path in "${MADE[@]}"; do
    change rmdir "$path" || say "$path was made here and could not be taken away"
  done
  if [[ -n $CLOSED ]]; then
    change chmod "$CLOSED" "$SYSTEM_FOLDER" || say "$SYSTEM_FOLDER did not get its mode $CLOSED back"
  fi
  PLANTED=()
  MADE=()
}

# The system's folder and socket, with owner, group and mode. By sudo, since the folder may be closed to this user.
system_podman() {
  sudo test -S "$SYSTEM_PODMAN" || stop "$SYSTEM_PODMAN is no socket any more: the Chief Security Architect decides"
  sudo stat -c '%n: owner %U, group %G, mode %a' "$SYSTEM_FOLDER" "$SYSTEM_PODMAN"
}

podman_sockets() {
  local socket status=0 before="" after="" made at
  if [[ $SYSTEM_IS_REAL == yes ]]; then
    sudo test -S "$SYSTEM_PODMAN" || stop "$SYSTEM_PODMAN is not there, or is no socket, where this image had one: the Chief Security Architect decides"
    at=("$OWN_PODMAN")
  else
    at=("$SYSTEM_PODMAN" "$OWN_PODMAN")
  fi
  for socket in "${at[@]}"; do
    if sudo test -e "$socket"; then
      stop "this image has $socket already: the Chief Security Architect decides"
    fi
  done

  PLANTED=()
  MADE=()
  CLOSED=""
  trap take_away EXIT
  if [[ $SYSTEM_IS_REAL == no ]]; then
    make_folder "$SYSTEM_FOLDER"
    # The folder may be there and closed to this user, who then could not write to a socket in it. It is opened for this one
    # call, and gets its own mode back.
    if [[ ! -x $SYSTEM_FOLDER ]]; then
      CLOSED=$(stat -c %a "$SYSTEM_FOLDER")
      change chmod 755 "$SYSTEM_FOLDER"
    fi
  fi
  make_folder "/run/user/$(id -u)"
  make_folder "${OWN_PODMAN%/*}"
  for socket in "${at[@]}"; do
    plant "$socket"
  done
  made="${#MADE[@]} folders (${MADE[*]}) and ${#PLANTED[@]} sockets (${PLANTED[*]})"

  if [[ $SYSTEM_IS_REAL == yes ]]; then
    before=$(system_podman)
  fi
  bash "$CUT" run touch "$WORK/podman-started" > "$WORK/podman.log" 2>&1 || status=$?
  if [[ $SYSTEM_IS_REAL == yes ]]; then
    after=$(system_podman)
  fi
  take_away

  say "for Podman's part it made $made, and took them away again"
  for socket in "${at[@]}"; do
    if sudo test -e "$socket"; then
      stop "$socket was planted here and is still there"
    fi
  done
  if [[ $SYSTEM_IS_REAL == yes ]]; then
    say "the system's own, just before the call and just after it:"
    printf '%s\n' "$before" "$after" | sed 's/^/  /'
    [[ $before == "$after" ]] || stop "the system's Podman folder or socket is not as it was: the Chief Security Architect decides"
  elif [[ -n $CLOSED ]]; then
    say "$SYSTEM_FOLDER was there with mode $CLOSED, was opened for this one call, and has mode $(stat -c %a "$SYSTEM_FOLDER") again"
  else
    say "$SYSTEM_FOLDER did not have to be opened"
  fi

  say "with a socket planted at ${#at[@]} of Podman's two paths, the cut ended with $status and said:"
  sed 's/^::error::/  /; s/^qemu/  qemu/' "$WORK/podman.log"
  [[ $status == 1 ]] || stop "what was planted did not stop the cut"
  grep '^qemu-no-network: not cut off: ' "$WORK/podman.log" | LC_ALL=C sort > "$WORK/podman-said" || [[ $? == 1 ]]
  if [[ $SYSTEM_IS_REAL == yes ]] && grep -q -F "may write to $SYSTEM_PODMAN" "$WORK/podman-said"; then
    stop "inside the cut this user may write to the system's own Podman socket: the Chief Security Architect decides"
  fi
  printf 'qemu-no-network: not cut off: this user may write to %s\n' "${at[@]}" | LC_ALL=C sort > "$WORK/podman-wanted"
  diff "$WORK/podman-wanted" "$WORK/podman-said" || stop "the cut did not name exactly what was planted"
  [[ ! -e $WORK/podman-started ]] || stop "the cut refused, but its command had started"
  bash "$CUT" run touch "$WORK/podman-started" || stop "the cut still refuses with what was planted gone"
  [[ -e $WORK/podman-started ]] || stop "the cut passed, but its command did not run"
}

# This image's packages from PACKAGES, and the six paths, each in a file of its own.
allowed() {
  local package
  awk -v image="$IMAGE" '$1 == image && NF == 2 { print $2 }' "$PACKAGES" > "$WORK/packages"
  for package in "${FURTHER[@]}"; do
    grep -q -x -F "$package" "$WORK/packages" || stop "the list of packages lacks $package for $IMAGE"
  done
  for package in "${NOT_STARTED[@]}"; do
    if grep -q -x -F "$package" "$WORK/packages"; then
      stop "the list of packages has $package, which the page says is not started"
    fi
  done
  printf '%s\n' "${SIX[@]}" > "$WORK/six"
  say "a program may be of one of the $(wc -l < "$WORK/packages") packages that the page names for $IMAGE, or be one of the six by its path"
}

# traced NAME COMMAND...: one step of the build, in the cut and traced, with its output in a file.
traced() {
  local name=$1 began=$SECONDS status=0
  shift
  bash "$CUT" run strace -f -ff --seccomp-bpf -qq -s 0 -e "trace=execve,execveat" -e signal=none \
    -o "$WORK/calls/$name" "$@" > "$WORK/traced-$name.log" 2>&1 || status=$?
  if [[ $status != 0 ]]; then
    say "the traced $name ended with $status after $((SECONDS - began)) s. Its lines that name an error, ten at most:"
    errors "$WORK/traced-$name.log"
    stop "the traced $name failed"
  fi
  say "the traced $name: $((SECONDS - began)) s, in the cut: $(grep -m 1 '^qemu-no-network: ' "$WORK/traced-$name.log")"
}

traced_build() {
  bash "$CI/apt-ubuntu.sh" install -y strace > "$WORK/strace-install.log" 2>&1 || stop "strace was not installed"
  mkdir "$WORK/traced" "$WORK/calls"
  tar xf "$RUNNER_TEMP/qemu.tar.xz" -C "$WORK/traced"
  cd "$WORK/traced/qemu-$VERSION"
  traced configure ./configure --prefix="$WORK/traced/qemu" "${OPTIONS[@]}"
  traced build make -j"$(nproc)"
  traced install make install
  cd "$HERE"
}

# outside FOLDER: of the full paths on its input, those that are not in FOLDER, with every `..` worked out. A name in FOLDER
# that is a link to a file outside stands for that file.
outside() {
  /usr/bin/python3 -I -c 'import os, sys
folder = os.path.normpath(sys.argv[1]) + "/"
real_folder = os.path.realpath(sys.argv[1]) + "/"
for line in sys.stdin:
    path = os.path.normpath(line.rstrip("\n"))
    real = os.path.realpath(path)
    if not path.startswith(folder):
        print(path)
    elif not real.startswith(real_folder):
        print(real)' "$1"
}

# strace writes one file for each process. `calls-started` has every call that started a program, `started` its path. A
# program can be started without a path too, by an open file. Then the two have different numbers of lines.
read_trace() {
  find "$WORK/calls" -type f -print0 | xargs -0 cat | grep -E '^execve(at)?\(.* = 0$' > "$WORK/calls-started" ||
    stop "the trace holds no program"
  sed -n -E 's/^execve(at)?\((AT_FDCWD, )?"([^"]+)".* = 0$/\3/p' "$WORK/calls-started" > "$WORK/started"
  grep '^/' "$WORK/started" | outside "$WORK/traced" > "$WORK/started-outside" || stop "the trace holds no full path"
  grep -v '^/' "$WORK/started" | LC_ALL=C sort | uniq -c > "$WORK/started-relative" || [[ $? == 1 ]]
}

# The trace's own control: a list without a program that configure is known to start can't be read.
readable() {
  grep -q -x '/usr/bin/pkg-config' "$1"
}

# Every file of every package here, with the package's name: dpkg's own lists. An older path without /usr gets it.
map_files() {
  awk '{
    name = FILENAME; sub(/.*\//, "", name); sub(/(:[a-z0-9]+)?\.list$/, "", name)
    if ($0 ~ /^\/(bin|sbin|lib|lib64)\//) $0 = "/usr" $0
    print $0 "\t" name
  }' /var/lib/dpkg/info/*.list > "$WORK/files"
}

# listed PATHS LIST: each path once, with how often it is there and the package that owns its real file, with a tab between.
listed() {
  local count path
  LC_ALL=C sort "$1" | uniq -c | while read -r count path; do
    printf '%s\t%s\t%s\n' "$count" "$path" "$(readlink -f "$path")"
  done | awk -F '\t' -v map="$WORK/files" '
    BEGIN { while ((getline line < map) > 0) { split(line, part, "\t"); of[part[1]] = part[2] } }
    { print $1 "\t" $2 "\t" (($3 in of) ? of[$3] : "no package") }' > "$2"
}

# refused LIST PACKAGES PATHS: the lines of LIST whose package is not in PACKAGES and whose path is not in PATHS.
refused() {
  awk -F '\t' -v packages="$2" -v paths="$3" '
    BEGIN {
      while ((getline line < packages) > 0) package[line] = 1
      while ((getline line < paths) > 0) path[line] = 1
    }
    !($3 in package) && !($2 in path)' "$1" | LC_ALL=C sort
}

show() {
  awk -F '\t' '{ print "  " $1 " " $2 ", of " $3 }' "$1"
}

# origin PACKAGE: a line for the record, and never a stop. It gives the version here; whether this job installed it, decided
# as qemu-inputs.sh does; and whether that version stands in Ubuntu's signed lists. The image also has packages from other
# sources under names that Ubuntu uses too, so the name alone doesn't show where one came from.
#
# The two settings are the ones that apt-ubuntu.sh gives apt-get, on the files that it left in its folder. So apt answers
# from Ubuntu's sources alone, whose lists that script read in this job.
origin() {
  local package=$1 has from lists
  # shellcheck disable=SC2016 # dpkg-query's own names, not the shell's
  has=$(dpkg-query -W -f '${db:Status-Status} ${Version}\n' "$package" 2> /dev/null | sed -n 's/^installed //p' | sed -n 1p) || has=""
  if [[ -z $has ]]; then
    say "$package: not installed here"
    return 0
  fi
  if grep -q -x -F "$package $has" "$RUNNER_TEMP/packages-before-qemu"; then
    from="already on the image"
  else
    from="installed by this job"
  fi
  if ! apt-cache -o "Dir::Etc::SourceList=$RUNNER_TEMP/apt-ubuntu/sources.list" \
    -o "Dir::Etc::SourceParts=$RUNNER_TEMP/apt-ubuntu/parts" madison "$package" > "$WORK/madison" 2> "$WORK/madison.err"; then
    lists="apt gave no answer, so its origin isn't shown"
  elif awk -F ' *[|] *' '/ Packages$/ { print $2 }' "$WORK/madison" | grep -x -F "$has" > "$WORK/madison-has"; then
    lists="the installed version stands in Ubuntu's signed lists"
  else
    # An older version of Ubuntu's own may be missing from today's lists as well.
    lists="the installed version is not in Ubuntu's signed lists today, so its origin isn't shown"
  fi
  say "$package $has, $from: $lists"
}

# A line for the record, and never a stop: the package of the compiler's own runtime, which is linked into QEMU itself.
compiler_runtime() {
  local file package
  file=$(/usr/bin/cc -print-libgcc-file-name) || file=""
  package=$(awk -F '\t' -v path="$(readlink -f "$file")" '$1 == path { print $2; exit }' "$WORK/files")
  say "the compiler's own runtime, ${file:-which cc did not name}, is of ${package:-no package}"
}

# one_more KEY FIELD VALUE: with a fault planted, the comparison refuses what it refused without, and besides it only lines
# that have VALUE as their path (2) or their package (3), one at least.
one_more() {
  LC_ALL=C comm -13 "$WORK/refused" "$WORK/refused-$1" > "$WORK/more-$1"
  LC_ALL=C comm -23 "$WORK/refused" "$WORK/refused-$1" > "$WORK/fewer-$1"
  if [[ -s $WORK/fewer-$1 || $(cut -f"$2" "$WORK/more-$1" | LC_ALL=C sort -u) != "$3" ]]; then
    say "THE CONTROL FAILED, $1: the comparison should refuse $3 too, and nothing else. It refuses besides:"
    WRONG=1
  else
    say "the control, $1: the comparison refuses $3 too, and nothing else:"
  fi
  show "$WORK/more-$1"
}

# Each control is made on this job's own list, and none of them ends the job.
comparison_says_no() {
  local off package
  # sudo is of a package that the page names, so it would pass without its path too.
  off=$(cut -f2 "$WORK/list" | grep -x -F -f "$WORK/six" | grep -v -x '/usr/bin/sudo' | sed -n 1p) || off=""
  if [[ -n $off ]]; then
    grep -v -x -F "$off" "$WORK/six" > "$WORK/five"
    refused "$WORK/list" "$WORK/packages" "$WORK/five" > "$WORK/refused-one-path-less"
    one_more one-path-less 2 "$off"
  else
    say "not run: the control with one of the six taken off, since the build started none of them but sudo at most"
  fi
  for package in "${FURTHER[@]}"; do
    if cut -f3 "$WORK/list" | grep -x -F "$package" > "$WORK/of-further"; then
      grep -v -x -F "$package" "$WORK/packages" > "$WORK/packages-without"
      refused "$WORK/list" "$WORK/packages-without" "$WORK/six" > "$WORK/refused-without-$package"
      one_more "without-$package" 3 "$package"
    else
      say "not run: the control without $package, since the build started no program of it"
    fi
  done
  { cat "$WORK/started-outside" && echo /usr/bin/git; } > "$WORK/started-and-git"
  listed "$WORK/started-and-git" "$WORK/list-and-git"
  refused "$WORK/list-and-git" "$WORK/packages" "$WORK/six" > "$WORK/refused-one-program-more"
  one_more one-program-more 2 /usr/bin/git
  grep -v -x '/usr/bin/pkg-config' "$WORK/started-outside" > "$WORK/started-short"
  if readable "$WORK/started-short"; then
    say "THE CONTROL FAILED: a list without /usr/bin/pkg-config is taken as readable"
    WRONG=1
  else
    say "the control, no-pkg-config: a list without /usr/bin/pkg-config can't be read"
  fi
}

part_build() {
  mkdir "$WORK"
  same_options
  check_says_no
  open_sockets
  install
  inputs_say_no
  help_names_the_option
  firmware
  podman_sockets
  say "$("$PROGRAM" --version | sed -n 1p): the pull request's own script builds it on this image, and its two scripts can say no"
}

part_trace() {
  local path package count nameless
  WRONG=0
  [[ -s $WORK/install.log && -s $RUNNER_TEMP/qemu.tar.xz && -s $RUNNER_TEMP/packages-before-qemu ]] ||
    stop "the first part did not come far enough for a traced build"
  allowed
  traced_build
  read_trace
  readable "$WORK/started-outside" || stop "the trace names no /usr/bin/pkg-config, so it can't be read"
  map_files
  listed "$WORK/started-outside" "$WORK/list"
  say "the traced build started $(wc -l < "$WORK/started") programs, $(wc -l < "$WORK/started-outside") of them from outside the archive and the trace's own folder. Those, with Ubuntu's package:"
  LC_ALL=C sort -t "$(printf '\t')" -k1,1nr -k2,2 "$WORK/list" > "$WORK/list-by-count"
  show "$WORK/list-by-count"
  say "started by a path without a folder at its front, which the trace can't place: $(wc -l < "$WORK/started-relative"), forty shown at most:"
  sed -n '1,40p' "$WORK/started-relative"
  for path in "${SIX[@]}"; do
    count=$(awk -F '\t' -v path="$path" '$2 == path { print $1 }' "$WORK/list")
    say "of the six, $path: ${count:+started, times: }${count:-not started}"
  done
  say "the packages of the page that qemu-inputs.sh doesn't print, and git, which this image may have from elsewhere:"
  for package in "${FURTHER[@]}" git; do
    origin "$package"
  done
  compiler_runtime
  refused "$WORK/list" "$WORK/packages" "$WORK/six" > "$WORK/refused"
  comparison_says_no

  nameless=$(($(wc -l < "$WORK/calls-started") - $(wc -l < "$WORK/started")))
  if [[ $nameless != 0 ]]; then
    say "$nameless programs were started without a path, so the list is not whole"
    WRONG=1
  fi
  if [[ -s $WORK/refused ]]; then
    say "programs that the page does not name:"
    show "$WORK/refused"
    cut -f3 "$WORK/refused" | grep -v -x 'no package' | LC_ALL=C sort -u > "$WORK/refused-packages" || [[ $? == 1 ]]
    while IFS= read -r package; do
      origin "$package"
    done < "$WORK/refused-packages"
    stop "the build starts a program that the page does not name"
  fi
  [[ $WRONG == 0 ]] || stop "the list is not whole, or a control failed"
  say "each of them is of a package that the page names for $IMAGE, or one of the six"
}

main() {
  [[ -n ${RUNNER_TEMP:-} && -n ${GITHUB_STEP_SUMMARY:-} ]] || stop "this script is CI's"
  image
  SYSTEM_PODMAN=/run/podman/podman.sock
  SYSTEM_FOLDER=${SYSTEM_PODMAN%/*}
  OWN_PODMAN=/run/user/$(id -u)/podman/podman.sock
  readonly SYSTEM_PODMAN SYSTEM_FOLDER OWN_PODMAN
  HERE=$PWD
  WORK=$RUNNER_TEMP/control-379-pin
  SOURCE=$RUNNER_TEMP/qemu-$VERSION
  PROGRAM=$HOME/qemu/bin/qemu-system-x86_64
  SHARE=$HOME/qemu/share/qemu
  readonly HERE WORK SOURCE PROGRAM SHARE
  case ${1:-} in
    build) part_build ;;
    trace) part_trace ;;
    *) stop "this script takes one word, build or trace" ;;
  esac
}

main "$@"
