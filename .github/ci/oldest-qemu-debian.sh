#!/usr/bin/env bash
# The steps of .github/workflows/oldest-qemu-debian.yml, whose head says what they show and what they don't (QA's test
# B3; TASKS item 425). A DRAFT.
#
# Debian 13 is installed into a folder of its own on GitHub's Ubuntu 26.04, and the package is started in it, with
# Debian's QEMU, firmware and system programs. What makes a run a pass is oldest-qemu.sh's own judgment. That file and the
# three Python scripts beside it are the ones of Ubuntu's run, byte for byte: what Debian needs otherwise stands here alone.
#
# Usage, from the folder that holds the two checkouts `tools` and `tested`:
#   bash tools/.github/ci/oldest-qemu-debian.sh package             builds the package, which must have PACKAGE_SHA256
#   bash tools/.github/ci/oldest-qemu-debian.sh install             makes Debian's folder, and checks what is in it
#   bash tools/.github/ci/oldest-qemu-debian.sh kvm                 opens /dev/kvm to the job, if there is one that serves
#   bash tools/.github/ci/oldest-qemu-debian.sh read software|kvm   QA's tool in Debian's folder, groups `start`, `window`
#                                                                   and `record`
#   bash tools/.github/ci/oldest-qemu-debian.sh keys software|kvm     the three parts that oldest-qemu.sh names, each in
#   bash tools/.github/ci/oldest-qemu-debian.sh entries software|kvm  Debian's folder. `keys` has a limit here for the time
#   bash tools/.github/ci/oldest-qemu-debian.sh window software|kvm   that each key may cost
#   bash tools/.github/ci/oldest-qemu-debian.sh inside PROGRAM ...  a program in Debian's folder, for cargo's tests
#
# Ubuntu's step has one part more, `start`: `cargo xtask package-test` needs a compiler and git, and this folder has none.
# shellcheck source=oldest-qemu.sh
source "$(dirname -- "${BASH_SOURCE[0]}")/oldest-qemu.sh"

WHOSE="Debian 13's"
# The build of it that Debian's own page of packages had under `trixie` on 2026-12-23, and the oldest that this step takes.
# A newer 10.0 is fine, and the summary names the one that ran. VERSION is read from what was installed.
readonly OLDEST='1:10.0.13+ds-0+deb13u1'
VERSION=

# Debian's archive, as apt reads it: one server, and Debian 13's own list there, which has the QEMU above. Another server,
# such as Debian's archive of old packages, is not this step's to choose, and neither is another list.
readonly ARCHIVE=http://deb.debian.org/debian
readonly RELEASE=trixie
# From Ubuntu's archive: Debian's keys, what reads them, and what installs a Debian by apt into a folder.
readonly FROM_UBUNTU=(debian-archive-keyring gpg mmdebstrap)
# What this script, the package's start file, QA's tool and the three Python scripts call that Debian's smallest system may
# lack.
readonly SYSTEM_PROGRAMS=(passwd procps hostname mawk python3)
# The programs themselves, by who calls them. Ubuntu's step ran on a full system, where nothing missing could show. A name
# with a slash is looked for at that very place: it is called so, and a shell has some of these names built in and would
# answer for them.
readonly NEEDED=(
  # The package's start file, and Alpha 1's, which the tool starts too.
  awk cat chmod cp dd dirname grep head id ls mkdir mv ps rm sed sha256sum sleep sort stty tail tr uname wc
  # QA's tool, and its own tests.
  /bin/kill /bin/mv /bin/sh /bin/sleep /sbin/ifconfig /usr/bin/id hostname lsof perl unzip
  # The three Python scripts, and the screen in memory.
  /usr/bin/qemu-img python3 xdotool Xvfb xauth xvfb-run
  # This script and oldest-qemu.sh.
  /usr/bin/env /usr/bin/setpriv apt-config dpkg-query find readlink stat
)

# The folder, and this job's own name in it.
folders() {
  ROOT=$RUNNER_TEMP/debian-13
  ME=$(id -un)
  readonly ROOT ME
}

# The keys, by the names that Ubuntu 26.04's package gives them: all of Debian's in one file, and Debian 13's by themselves.
readonly KEYS=/usr/share/keyrings/debian-archive-keyring.gpg
readonly KEYS_13=(
  "/usr/share/keyrings/debian-archive-$RELEASE-stable.gpg"
  "/usr/share/keyrings/debian-archive-$RELEASE-automatic.gpg"
)
# The one source that apt may have. It names the one file of keys that apt may believe for it.
readonly SOURCE="deb [signed-by=$KEYS] $ARCHIVE $RELEASE main"

# fingerprints FILE: those of the keys in FILE, one to a line, without their subkeys'.
fingerprints() {
  gpg --show-keys --with-colons "$1" 2> /dev/null | awk -F: '$1 == "pub" { key = 1 } $1 == "fpr" && key { print $10; key = 0 }'
}

# keys: that KEYS is Ubuntu's own file and has Debian 13's keys. apt believes KEYS alone.
keys() {
  local file key all
  for file in "$KEYS" "${KEYS_13[@]}"; do
    [[ -s $file && $(owner "$file") == debian-archive-keyring ]] ||
      stop "Ubuntu's package debian-archive-keyring has no $file. Nothing was asked of Debian's server"
  done
  all=$(fingerprints "$KEYS") || stop "gpg can't read $KEYS"
  for file in "${KEYS_13[@]}"; do
    key=$(fingerprints "$file") || stop "gpg can't read $file"
    [[ $key =~ ^[0-9A-F]{40}$ && $(grep -c -x -F "$key" <<< "$all" || true) == 1 ]] ||
      stop "$KEYS does not have the key of ${file##*/}. Nothing was asked of Debian's server"
    say "Debian 13's key $key, from ${file##*/}"
  done
}

# believed KEYS LISTS: whether apt takes the copy of Debian's lists in LISTS with KEYS alone. It reads files of this
# machine only, in a state of its own.
believed() {
  local state
  state=$(mktemp -d "$WORK/apt-XXXXXX")
  mkdir -p "$state/lists/partial" "$state/cache/archives/partial" "$state/parts"
  echo "deb [arch=amd64 signed-by=$1] file:$2 $RELEASE main" > "$state/sources.list"
  LC_ALL=C apt-get update --error-on=any \
    -o Dir::Etc::SourceList="$state/sources.list" -o Dir::Etc::SourceParts="$state/parts" \
    -o Dir::State::Lists="$state/lists" -o Dir::Cache="$state/cache" \
    -o Acquire::By-Hash=no -o Acquire::Languages=none > "$state/said.txt" 2>&1
}

# signatures LISTS: the controls of Debian's signature. apt takes the lists that came with Debian's keys, and refuses the
# very same lists with Ubuntu's keys, and a copy of them with one letter changed.
#
# The order counts. `believed` can fail for any reason, not for the signature alone. The two refusals show something only
# because the same call has just passed on the same files with Debian's keys, so that one stays first.
signatures() {
  local good=$WORK/lists-as-they-came changed=$WORK/lists-changed name=dists/$RELEASE
  local others=/usr/share/keyrings/ubuntu-archive-keyring.gpg
  mkdir -p "$good/$name/main/binary-amd64"
  cp "$1"/*"_dists_${RELEASE}_InRelease" "$good/$name/InRelease"
  cp "$1"/*"_dists_${RELEASE}_main_binary-amd64_Packages" "$good/$name/main/binary-amd64/Packages"
  cp -R "$good" "$changed"
  sed -i '0,/^Origin: Debian$/s//Origin: debian/' "$changed/$name/InRelease"
  ! cmp -s "$good/$name/InRelease" "$changed/$name/InRelease" || stop "the control changed nothing in Debian's list"
  [[ -s $others ]] || stop "Ubuntu's own keys are not in $others, so the control with other keys would show nothing"
  believed "$KEYS" "$good" || stop "apt does not take Debian's lists with Debian's keys, so the controls would show nothing"
  ! believed "$others" "$good" || stop "the control failed: apt took Debian's lists with Ubuntu's keys"
  ! believed "$KEYS" "$changed" || stop "the control failed: apt took a changed copy of Debian's list"
  say "the controls hold: apt refuses Debian's lists with other keys, and a changed copy of them"
}

# asked: what the door's record says of the requests, for the summary.
asked() {
  local record=$WORK/requests.txt
  told "$(grep -c -E '^(200|206|304) ' "$record" || true) files came from ${ARCHIVE#http://}, asked for one at a time"
  if grep '^CLOSED: ' "$record"; then
    say "Nothing more was asked of the server, and nothing is tried again before the project has decided it."
    say "An answer 404 may mean only that the server lacks a file that apt asks for by habit. It is no refusal then."
    stop "Debian's server did not give a file, or a request was not one of apt's"
  fi
}

# page: what the manual page on this machine says of the two words below that nobody had read when this was written, the
# mode and the hook that comes before the first package. For the log alone: nothing here rests on it.
page() {
  local file=/usr/share/man/man1/mmdebstrap.1.gz
  if [[ ! -r $file ]]; then
    say "mmdebstrap's manual page is not on this machine"
    return 0
  fi
  say "mmdebstrap's manual page on this machine, of its mode sudo or root, and of --setup-hook:"
  gzip -dc "$file" | grep -A 6 -E '^[.]IP .*(sudo|root|setup)' | cut -c1-400 | sed 's/^/  /' || true
}

# one_source: writes the hook that mmdebstrap runs before it asks for a package. By its manual page, mmdebstrap adds the
# lists `-updates` and `-security` by itself for a release like this one, and the page does not say whether it does so
# where a source is given. The second is on another server, or in another folder, so the door would close at it. The hook
# shows what mmdebstrap made, and leaves SOURCE alone in its place. `checked` looks again when Debian is installed.
one_source() {
  echo "$SOURCE" > "$WORK/source.txt"
  cat > "$WORK/one-source.sh" << 'END'
set -eu
echo "one-source: as mmdebstrap made them:"
for file in "$1/etc/apt/sources.list" "$1"/etc/apt/sources.list.d/*; do
  if [ -f "$file" ]; then
    sed 's/^/one-source:   /' "$file"
    rm -f "$file"
  fi
done
cp "$2" "$1/etc/apt/sources.list"
echo "one-source: as they are now:"
sed 's/^/one-source:   /' "$1/etc/apt/sources.list"
END
}

install() {
  [[ ! -e $ROOT ]] || stop "$ROOT is there already"
  ! command -v qemu-system-x86_64 > /dev/null || stop "this machine has a QEMU, and only Debian's may be here"
  cd "$TOOLS"
  bash .github/ci/apt-ubuntu.sh update
  bash .github/ci/apt-ubuntu.sh install -y --no-install-recommends "${FROM_UBUNTU[@]}"
  local door port status=0
  keys
  told "Debian's keys: $(dpkg-query -W -f='${Package} ${Version}' debian-archive-keyring), from Ubuntu's archive"

  # The door to Debian's server, after its own controls. It ends with this step.
  python3 -I .github/ci/one-at-a-time.py self-test
  python3 -I .github/ci/one-at-a-time.py serve "$WORK/requests.txt" "$WORK/port.txt" &
  door=$!
  # shellcheck disable=SC2064 # the process is the one of now
  trap "ended \$? \"\$BASH_COMMAND\"; kill $door 2> /dev/null || true" EXIT
  for _ in $(seq 50); do
    [[ -s $WORK/port.txt ]] || sleep 0.1
  done
  [[ -s $WORK/port.txt ]] || stop "the door to Debian's server did not open"
  port=$(cat "$WORK/port.txt")

  # No option here lets apt take a source or a package without Debian's signature. The page's three packages come with
  # what Debian recommends, as they do for a person. The options are as the manual page of Ubuntu 26.04's mmdebstrap
  # (1.5.7-3) has them, read on 2026-12-23. It names the mode `sudo` as the one that makes a folder with the right owners.
  # --setup-hook alone was not read then, which is why `page` prints what this machine's page says of it.
  page
  one_source
  local packages=("${PAGE[@]}" "${OURS[@]}" "${SYSTEM_PROGRAMS[@]}")
  sudo mmdebstrap --mode=sudo --variant=apt --architectures=amd64 --format=directory \
    --include="$(IFS=,; echo "${packages[*]}")" \
    --aptopt="Acquire::http::Proxy \"http://127.0.0.1:$port\"" \
    --aptopt='Acquire::http::Pipeline-Depth "0"' \
    --aptopt='Acquire::Retries "0"' \
    --aptopt='Acquire::Languages "none"' \
    --aptopt='APT::Install-Recommends "true"' \
    --setup-hook="sh '$WORK/one-source.sh' \"\$1\" '$WORK/source.txt'" \
    --customize-hook="cp -R \"\$1/var/lib/apt/lists\" '$WORK/debian-lists'" \
    "$RELEASE" "$ROOT" "$SOURCE" > "$WORK/mmdebstrap.txt" 2>&1 || status=$?
  grep '^one-source: ' "$WORK/mmdebstrap.txt" || say "the hook for the one source did not run"
  asked
  if [[ $status != 0 ]]; then
    tail -n 40 "$WORK/mmdebstrap.txt"
    stop "Debian 13 could not be installed into its folder: mmdebstrap ended with $status"
  fi
  # From here on nothing can reach Debian's server: the folder's apt knows this door alone.
  kill "$door" || stop "the door to Debian's server ended by itself"
  sudo chmod -R a+rX "$WORK/debian-lists"
  signatures "$WORK/debian-lists"
  checked
}

# checked: that the folder has Debian 13, its QEMU and its firmware, and nothing beside them that would be taken first.
checked() {
  local list
  # This job's own user, with the same number, so that its files are the same person's inside and outside.
  sudo chroot "$ROOT" groupadd --gid "$(id -g)" "$ME"
  sudo chroot "$ROOT" useradd --uid "$(id -u)" --gid "$(id -g)" --create-home "$ME"
  sudo mkdir -p "$ROOT$GITHUB_WORKSPACE" "$ROOT$WORK"

  # shellcheck disable=SC2016 # it is Debian's shell that reads it
  [[ $(inside sh -c '. /etc/os-release && echo "$ID $VERSION_ID"') == 'debian 13' ]] ||
    stop "the folder has another system than Debian 13"
  list=$(inside sh -c 'cat /etc/apt/sources.list /etc/apt/sources.list.d/* 2> /dev/null' | grep -v -E '^ *(#|$)' || true)
  [[ $list == "$SOURCE" ]] || stop "Debian was installed from other sources than the one meant: ${list:-none}"
  list=$(unsigned)
  [[ -z $list ]] || stop "an option lets apt take what is not signed: $list"
  for list in Acquire::AllowInsecureRepositories APT::Get::AllowUnauthenticated; do
    [[ -n $(unsigned -o "$list=true") ]] || stop "the control failed: with $list on, no option was found on"
  done
  version
  our_qemu
  [[ $(inside dpkg-query -S "$PROGRAM" | cut -d: -f1) == qemu-system-x86 ]] ||
    stop "$PROGRAM is not from Debian's package qemu-system-x86"
  told "$(inside "$PROGRAM" --version | sed -n 1p)"
  for list in "${PAGE[@]}"; do
    told "installed: $(installed "$list")"
  done
  came "$WORK/debian-lists"
  programs
  [[ $(inside "$PROGRAM" -display help | grep -c -x -E 'gtk|sdl' || true) != 0 ]] ||
    stop "this QEMU has no window that the start file knows"

  # The start file reads the firmware's lists in four folders. In Debian's folder only Debian's own may be there.
  # shellcheck disable=SC2016 # it is Debian's shell that reads it
  list=$(inside sh -c 'find /etc/qemu/firmware "$HOME/.config/qemu/firmware" -name "*.json" 2> /dev/null' || true)
  [[ -z $list ]] || stop "a firmware's list is not from Debian's packages: $list"
  firmware
}

# unsigned OPTIONS: which of the options that let apt take what is not signed are on, by what Debian's own apt says of its
# settings in the folder. They are the ones that Debian was installed with. OPTIONS are for the control.
unsigned() {
  inside apt-config "$@" dump |
    grep -i -E 'Allow(InsecureRep|WeakRep|DowngradeToInsecureRep|Unauthenticated)' |
    grep -v -E '"(0|no|false)?";$' || true
}

# installed PACKAGE: its name and its full version in Debian's folder.
installed() {
  # shellcheck disable=SC2016 # it is dpkg-query that reads it
  inside dpkg-query -W -f='${Package} ${Version}\n' "$1"
}

# absent NAME...: those of the programs that aren't in Debian's folder, one to a line. It is Debian's own shell that looks,
# as this job's user and with the PATH that every start there has.
absent() {
  # shellcheck disable=SC2016 # it is Debian's shell that reads it
  inside sh -c '
    for name; do
      case $name in
        /*) [ -x "$name" ] || echo "$name" ;;
        *) command -v "$name" > /dev/null || echo "$name" ;;
      esac
    done' absent "$@"
}

# programs: that each of NEEDED is in Debian's folder, before the first test runs there.
programs() {
  local found
  [[ $(absent no-such-program cat /no/such/program) == $'no-such-program\n/no/such/program' ]] ||
    stop "the control failed: two made-up programs were not found missing"
  found=$(absent "${NEEDED[@]}") || stop "Debian's shell could not look for the programs that are needed"
  [[ -z $found ]] || stop "Debian's folder has no ${found//$'\n'/, no }. Nothing was started"
  say "all ${#NEEDED[@]} programs that the tests call are in Debian's folder"
}

# listed INSTALLED PACKAGES: each line of INSTALLED, a package's name and its version, with the size and the SHA-256 that
# Debian's list PACKAGES has for that very version. It fails if one is not in the list.
listed() {
  LC_ALL=C awk '
    function ends() { if ((name " " version) in there) { print name, version ", " size " bytes, " sum; delete there[name " " version] } name = "" }
    NR == FNR { there[$0] = 1; next }
    /^Package: / { name = $2 }
    /^Version: / { version = $2 }
    /^Size: / { size = $2 }
    /^SHA256: / { sum = $2 }
    /^$/ { ends() }
    END { ends(); for (one in there) { print one ": not in the list"; left = 1 } exit left }' "$1" "$2"
}

# came LISTS: tells each package in Debian's folder, as Ubuntu's step tells each file. The sizes and sums are those of
# Debian's own list in LISTS, whose signature `signatures` looked at. apt holds each file against them before it installs it.
came() {
  local installed=$WORK/installed.txt packages=$WORK/packages.txt found
  # shellcheck disable=SC2016 # it is dpkg-query that reads it
  inside dpkg-query -W -f='${Package} ${Version}\n' > "$installed"
  # apt can keep the list of Debian's in more files than one, and there must be the one of `main` alone.
  found=$(find "$1" -maxdepth 1 -name "*_dists_${RELEASE}_*_Packages")
  [[ $(grep -c . <<< "$found") == 1 ]] || stop "apt does not have exactly one of Debian's lists: ${found:-none}"
  listed "$installed" "$found" > "$packages" ||
    stop "installed, and not in Debian's list with that version: $(grep ': not in the list$' "$packages" | tr '\n' ' ')"
  # The control: a version that Debian's list doesn't have.
  ! listed <(echo 'qemu-system-x86 1:10.0.13+made-up') "$found" > /dev/null || stop "the control failed: a made-up version was found in Debian's list"
  say "in Debian's folder, each with its size and SHA-256 by Debian's list:"
  sed 's/^/  /' "$packages"
  told "$(grep -c . "$packages") packages are in Debian's folder, each as Debian's signed list has it"
}

# is_taken FULL: whether this step takes Debian's qemu-system-x86 of the version FULL.
is_taken() {
  [[ $1 == 1:10.0.* ]] && dpkg --compare-versions "$1" ge "$OLDEST"
}

# version: VERSION, as QEMU says it, from what is installed in Debian's folder.
version() {
  local full other
  full=$(installed qemu-system-x86) || stop "Debian's folder has no package qemu-system-x86"
  full=${full#* }
  is_taken "$full" || stop "Debian 13 gives qemu-system-x86 $full. This step expects $OLDEST or a newer 10.0, and nothing was started"
  for other in '1:10.0.11+ds-0+deb13u1' '1:10.0.2+ds-2' '1:10.1.0+ds-1' '1:7.2+dfsg-7'; do
    ! is_taken "$other" || stop "the control failed: \"$other\" was taken for Debian 13's $OLDEST or newer"
  done
  VERSION=${full#1:}
  VERSION=${VERSION%%[+-]*}
}

# inside PROGRAM ARGUMENTS: runs it in Debian's folder as this job's own user. It sees Debian's files alone, and with them
# this machine's /proc, /sys and /dev, the two checkouts and this script's own folder, each at the place it has outside.
# The mounts are this one program's, and end with it. It can't become an administrator there.
inside() {
  # shellcheck disable=SC2016 # it is the inner shell that reads it
  sudo unshare --mount --propagation private bash -euc '
    root=$1 user=$2 group=$3 name=$4 from=$5 workspace=$6 work=$7
    shift 7
    for folder in proc sys dev; do mount --rbind "/$folder" "$root/$folder"; done
    for folder in "$workspace" "$work"; do mount --bind "$folder" "$root$folder"; done
    exec chroot "$root" /usr/bin/setpriv --reuid="$user" --regid="$group" --clear-groups --no-new-privs \
      /usr/bin/env -i --chdir="$from" \
      HOME="/home/$name" USER="$name" LOGNAME="$name" LANG=C.UTF-8 PATH=/usr/local/bin:/usr/bin:/bin "$@"
  ' inside "$ROOT" "$(id -u)" "$(id -g)" "$ME" "$(from)" "$GITHUB_WORKSPACE" "$WORK" "$@"
}

# from: this folder, if Debian's has it too, and otherwise the person's own there.
from() {
  case $PWD/ in
    "$GITHUB_WORKSPACE"/* | "$WORK"/*) echo "$PWD" ;;
    *) echo "/home/$ME" ;;
  esac
}

# In place of oldest-qemu.sh's own four, which are for this machine's QEMU and system.

# The firmware is looked at in Debian's folder. No program there gets an input, since it would otherwise take the next
# lines of the loop that calls it.
within() {
  inside "$@" < /dev/null
}

our_qemu() {
  [[ -n $VERSION ]] || version
  # shellcheck disable=SC2016 # it is Debian's shell that reads it
  [[ $(inside sh -c 'command -v qemu-system-x86_64') == "$PROGRAM" ]] || stop "the first QEMU in Debian's PATH is not $PROGRAM"
  is_ours "$(inside "$PROGRAM" --version | sed -n 1p)" || stop "Debian's $PROGRAM does not say $VERSION"
}

# The tool is built here, since Debian's folder has no compiler, and without any library of this system's: Debian's C
# library is older than the one here. Its own tests then run in Debian's folder. Left out are those of the planted
# faults, which need git and which B3 doesn't use.
tool_tests() {
  local -x RUSTFLAGS='-C target-feature=+crt-static'
  local -x CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER="bash $TOOLS/.github/ci/oldest-qemu-debian.sh inside"
  cargo test --locked --release --package alpha-qa --target x86_64-unknown-linux-gnu --lib --bins --tests -- --skip plant:: &&
    cargo build --locked --release --package alpha-qa --target x86_64-unknown-linux-gnu
}

tool() {
  inside xvfb-run -a -s '-screen 0 1920x1080x24' \
    "$TOOLS/target/x86_64-unknown-linux-gnu/release/alpha-qa" "$@"
}

# What a key may cost: by how many seconds our loader may come later than in the start without a key, by the names of
# early-keys.py's starts. N stands for every start without a key behind another one. On Ubuntu's run of 2027-01-01, through
# KVM, the firmware read 245 bytes more in each start with a held key, and then went on. So a start was later by about 245
# times the distance between two bytes: F1 to F6 by 8.0 s at the most, F8 by 2.1, S1 and S2 by 22.5, and all others by 0.1.
# The limits are those numbers with at least 2 s more. E1 and E2 have none: there the script itself waits before it
# presses a key.
readonly COSTS='F1 10 F2 10 F3 10 F4 10 F5 10 F6 10 F7 2.1 F8 5 S1 25 S2 25 L1 2.1 L2 2.1 L3 2.1 L4 2.1 N 2.1'

# longer SAID: holds what early-keys.py said in the file SAID against COSTS. It tells each start that is over its limit, and
# fails then. It fails too if no start with a limit had a time, since it would have looked at nothing.
longer() {
  LC_ALL=C awk -v costs="$COSTS" '
    BEGIN { n = split(costs, part, " "); for (i = 1; i < n; i += 2) most[part[i]] = part[i + 1] }
    /^== / { start = $2; sub(/,$/, "", start); name = start; sub(/^N-after-.*$/, "N", name); sub(/-[23]$/, "", name) }
    /^ +our loader came [+-][0-9.]+ s against C0$/ && (name in most) {
      held++
      if ($4 + 0 > most[name] + 0) { over++; print "   FINDING: " start " CAME " $4 " s LATER, and its limit is " most[name] " s" }
    }
    END {
      if (!held) print "   FINDING: no start had a time that can be held against a limit"
      else print "the times: " held " starts were held against their limits, and " over + 0 " came later than that"
      exit !held || over
    }' "$1"
}

# The controls of `longer`: a start at its limit is taken, the same one and another above theirs are not, and neither is a
# text without any time.
limits_hold() {
  local made=$WORK/made-up-times.txt
  printf '== S1, now\n   our loader came +25.00 s against C0\n== E1, now\n   our loader came +99.00 s against C0\n' > "$made"
  longer "$made" > /dev/null || stop "the control failed: a start at its limit was refused, or one without a limit"
  printf '== S1, now\n   our loader came +25.01 s against C0\n' > "$made"
  ! longer "$made" > /dev/null || stop "the control failed: a start above its limit was taken"
  printf '== S1, now\n   our loader came +20.00 s against C0\n== N-after-E1, now\n   our loader came +20.00 s against C0\n' > "$made"
  ! longer "$made" > /dev/null || stop "the control failed: a start without a key that came late was taken"
  printf '== S1, now\n   as forecast\n' > "$made"
  ! longer "$made" > /dev/null || stop "the control failed: a text without any time was taken"
}

# parts NAME PROCESSOR: oldest-qemu.sh's own `part`, in Debian's folder. It calls python3 and xvfb-run by these names, so
# here they are the folder's. In `keys` a start above its limit is a finding, as the script's own findings are.
parts() {
  [[ $1 != keys ]] || limits_hold
  python3() {
    local status=0 said=$WORK/${2%.py}-said.txt
    inside python3 "$@" | tee "$said" || status=$?
    if [[ $2 == early-keys.py ]] && ! longer "$said"; then
      [[ $status != 0 ]] || status=1
    fi
    return "$status"
  }
  xvfb-run() {
    inside xvfb-run "$@"
  }
  part "$1" "$2"
}

debian() {
  here
  folders
  case "$#:${1:-}" in
    1:package) package ;;
    1:install) install ;;
    1:kvm) kvm ;;
    2:read)
      processor "$2"
      read_pages "$2"
      ;;
    2:keys | 2:entries | 2:window)
      processor "$2"
      parts "$1" "$2"
      ;;
    *:inside)
      shift
      [[ $# != 0 ]] || stop "inside takes a program"
      # The program says itself why it ended.
      trap - EXIT
      inside "$@"
      ;;
    *) stop "it takes package, install or kvm, read, keys, entries or window with a processor, or inside with a program" ;;
  esac
}

trap 'ended $? "$BASH_COMMAND"' EXIT
debian "$@"
