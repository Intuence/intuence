#!/usr/bin/env bash
# The steps of .github/workflows/oldest-qemu.yml, whose head says what they show and what they don't (QA's test B3;
# TASKS item 425). A DRAFT.
#
# Usage, on GitHub's Ubuntu 26.04 alone, from the folder that holds the two checkouts `tools` and `tested`:
#   bash tools/.github/ci/oldest-qemu.sh package              builds the package, which must have PACKAGE_SHA256
#   bash tools/.github/ci/oldest-qemu.sh install              installs what the tester's page names, and checks it
#   bash tools/.github/ci/oldest-qemu.sh kvm                  opens /dev/kvm to the job, if there is one that serves
#   bash tools/.github/ci/oldest-qemu.sh start software|kvm   `cargo xtask package-test` with that QEMU
#   bash tools/.github/ci/oldest-qemu.sh read software|kvm    QA's tool with that QEMU, groups `start`, `window`, `record`
# And three parts that QA's tool has no row for yet. Each is a script beside this one, and judges by itself:
#   bash tools/.github/ci/oldest-qemu.sh keys software|kvm     keys that come before our system runs (early-keys.py)
#   bash tools/.github/ci/oldest-qemu.sh entries software|kvm  the firmware's menu, and whether one of its entries
#                                                              reaches anything outside QEMU (menu-entries.py)
#   bash tools/.github/ci/oldest-qemu.sh window software|kvm   the keys of QEMU's own window (window-keys.py)
set -euo pipefail

# The version that Ubuntu 26.04 had on GitHub's machine on 2027-01-01. If another one comes, the job stops before the
# first start and says which, and somebody decides what this test then is. Debian's step, oldest-qemu-debian.sh, reads
# this file for all that the two share, and gives these two its own values.
VERSION=10.2.1
WHOSE="Ubuntu's"
readonly SYSTEM='ubuntu 26.04'

# What START-HERE.txt tells a person on Ubuntu to install, and its words for it. `ovmf` holds no firmware itself there:
# it brings `ovmf-generic` and two others. So nothing below asks for the firmware by a package's name.
readonly PAGE=(qemu-system-x86 qemu-system-gui ovmf)
readonly PAGE_WORDS='Ubuntu: the packages qemu-system-x86, qemu-system-gui and ovmf'
# What the test needs besides: a screen in memory for QEMU's window (B1), the list of a program's sockets (H1), this
# computer's own addresses (E9), what unpacks the ZIP file, what presses a key in a window (window-keys.py), and QEMU's
# image tool, which makes a small disk for the firmware's shell (menu-entries.py).
readonly OURS=(xvfb xauth lsof net-tools unzip xdotool qemu-utils)

readonly PROGRAM=/usr/bin/qemu-system-x86_64
# Where the distribution's QEMU has its lists of firmware.
LISTS=/usr/share/qemu/firmware

say() {
  echo "oldest QEMU: $*"
}

STOPPED=
stop() {
  STOPPED=yes
  echo "::error::oldest QEMU: $*" >&2
  exit 1
}

# ended STATUS COMMAND: the last words of a step that a failed command ended, and not `stop`. So none ends in silence:
# the first run did, at a `grep` that found nothing. COMMAND stands here as it is written in the script.
ended() {
  [[ $1 == 0 || -n $STOPPED ]] || echo "::error::oldest QEMU: this step ended with $1, at the command: $2" >&2
}

# told WORDS: a line that the run's summary has too.
told() {
  say "$*" | tee -a "$GITHUB_STEP_SUMMARY"
}

# On GitHub's own machine with this system, and nowhere else.
here() {
  [[ ${GITHUB_ACTIONS:-} == true && ${RUNNER_ENVIRONMENT:-} == github-hosted && -n ${RUNNER_TEMP:-} ]] ||
    stop "this runs on GitHub's own machines alone"
  local system
  # shellcheck source=/dev/null
  system=$(. /etc/os-release && echo "$ID $VERSION_ID")
  [[ $system == "$SYSTEM" && $(uname -m) == x86_64 ]] || stop "this is for $SYSTEM on x86_64, and here is $system on $(uname -m)"
  [[ $PACKAGE_SHA256 =~ ^[0-9a-f]{64}$ && $COMMIT =~ ^[0-9a-f]{40}$ ]] || stop "the commit or the SHA-256 is not given in full"
  TOOLS=$GITHUB_WORKSPACE/tools
  TESTED=$GITHUB_WORKSPACE/tested
  WORK=$RUNNER_TEMP/oldest-qemu
  readonly TOOLS TESTED WORK
  [[ -d $WORK ]] || mkdir "$WORK"
}

# processor NAME: one of the two that a start can have.
processor() {
  case $1 in
    software | kvm) ;;
    *) stop "'$1' is neither software nor kvm" ;;
  esac
}

# The package.

# The package's file, which must be the only one, with the SHA-256 that the person gave.
package_file() {
  local files sum
  files=$(find "$TESTED/target/package" -maxdepth 1 -name '*.zip')
  [[ $(grep -c . <<< "$files") == 1 ]] || stop "target/package does not hold exactly one package"
  sum=$(sha256sum "$files" | cut -d' ' -f1)
  [[ $sum == "$PACKAGE_SHA256" ]] || stop "the package built here has the SHA-256 $sum, not the tested one's $PACKAGE_SHA256"
  echo "$files"
}

package() {
  cd "$TESTED"
  [[ $(git rev-parse HEAD) == "$COMMIT" ]] || stop "the checkout is not at $COMMIT"
  cargo --locked xtask package
  local file
  file=$(package_file)
  told "${file##*/} has the tested package's SHA-256, $PACKAGE_SHA256"
}

# QEMU.

# is_ours BANNER: whether a QEMU's first line says this version, and no other.
is_ours() {
  [[ $1 == "QEMU emulator version $VERSION" || $1 == "QEMU emulator version $VERSION "* ]]
}

# The QEMU that the start file will find must be the distribution's.
our_qemu() {
  [[ $(command -v qemu-system-x86_64) == "$PROGRAM" ]] || stop "the first QEMU in PATH is not $PROGRAM"
  is_ours "$("$PROGRAM" --version | sed -n 1p)" || stop "$PROGRAM does not say $VERSION"
}

# owner FILE: the package that the distribution installed FILE from.
owner() {
  dpkg-query -S "$1" 2> "$WORK/dpkg-query.txt" | cut -d: -f1 || stop "no package of the distribution has $1"
}

# The firmware. It must be the distribution's own.

# within PROGRAM ARGUMENTS: runs it where the tested QEMU is installed, which is this machine. Debian's step has its own.
within() {
  "$@" < /dev/null
}

# owned FILE: the package that FILE is from there. It fails if there is none.
owned() {
  local said
  said=$(within dpkg-query -S "$1" 2> /dev/null) || return 1
  echo "${said%%:*}"
}

# named: the files that one of QEMU's lists names, one to a line. The list, a .json file, is the standard input.
named() {
  python3 -I -c '
import json, sys
names = []
json.load(sys.stdin, object_hook=lambda part: names.extend(v for k, v in part.items() if k == "filename"))
print(*names, sep="\n")' 2> /dev/null
}

# firmware: tells each of QEMU's lists and each file that one names, with its size, its SHA-256 and the package that it is
# from. It stops if there is no list, if none of the files is there, and at a list or a file that is from no package. A
# name without a file is told and no more: the start file chooses for itself, and the next step shows what came of it.
firmware() {
  local lists list names name real size sum from there=0
  lists=$(within find "$LISTS" -name '*.json') || stop "$WHOSE QEMU has no folder $LISTS, so the start file would find no firmware"
  [[ -n $lists ]] || stop "$WHOSE QEMU has no list of firmware in $LISTS, so the start file would find none"
  say "the firmware that QEMU's own lists name, of which the start file picks two files:"
  while IFS= read -r list; do
    from=$(owned "$list") || stop "$list is from none of $WHOSE packages"
    names=$(within cat "$list" | named) || stop "$list can't be read as one of QEMU's lists"
    [[ -n $names ]] || stop "$list names no file"
    say "  $list, from $from:"
    while IFS= read -r name; do
      if ! within test -f "$name"; then
        say "    $name: not there"
        continue
      fi
      # By the file itself, since a package's own installation can make a link to it.
      real=$(within readlink -f "$name") || stop "$name leads nowhere"
      from=$(owned "$real") || stop "$name is a file from none of $WHOSE packages"
      size=$(within stat -c %s "$real") || stop "$name can't be read"
      sum=$(within sha256sum "$real" | cut -d' ' -f1) || stop "$name can't be read"
      say "    $name: $size bytes, $sum, from $from"
      there=$((there + 1))
    done <<< "$names"
  done <<< "$(LC_ALL=C sort <<< "$lists")"
  [[ $there != 0 ]] || stop "none of the files that QEMU's lists name is there"
}

# fetched PACKAGE...: fetches them and what they need from Ubuntu's archive, tells each file's name, version, size and
# SHA-256, and installs them from there. Each file is fetched into a folder that was empty of packages before.
fetched() {
  local files=/var/cache/apt/archives file count=0
  sudo find "$files" -maxdepth 1 -name '*.deb' -exec mv -t "$(mktemp -d)" {} +
  bash .github/ci/apt-ubuntu.sh install -y --download-only "$@"
  say "fetched from Ubuntu's archive, for: $*"
  for file in "$files"/*.deb; do
    [[ -f $file ]] || continue
    say "  $(dpkg-deb -f "$file" Package) $(dpkg-deb -f "$file" Version), $(stat -c %s "$file") bytes, $(sha256sum "$file" | cut -d' ' -f1)"
    count=$((count + 1))
  done
  [[ $count != 0 ]] || stop "nothing was fetched for $*, so the log can't say what is installed"
  # From the files that were just told of: this step may fetch nothing more.
  bash .github/ci/apt-ubuntu.sh install -y --no-download "$@"
  told "fetched and installed from Ubuntu's archive: $count files, for $*"
}

install() {
  ! command -v qemu-system-x86_64 > /dev/null || stop "this machine has a QEMU already, and only Ubuntu's may run"
  cd "$TOOLS"
  bash .github/ci/apt-ubuntu.sh update
  # The page's packages by themselves first, so that nothing which only the test needs comes to their help unseen.
  fetched "${PAGE[@]}"
  fetched "${OURS[@]}"

  # The page of this very package must name those three, and no others.
  local file
  file=$(package_file)
  [[ $(unzip -p "$file" '*/START-HERE.txt' | grep -c -F -x "      $PAGE_WORDS") == 1 ]] ||
    stop "the package's START-HERE.txt does not say \"$PAGE_WORDS\", so this job would install something else than a person"

  local banner other real folder list
  banner=$("$PROGRAM" --version | sed -n 1p) || stop "Ubuntu's packages gave no $PROGRAM that says its version"
  is_ours "$banner" || stop "Ubuntu's QEMU says: $banner. This job expects $VERSION, and nothing was started"
  # The control: the same question refuses other versions, two of them very like it.
  for other in 'QEMU emulator version 10.2.10' 'QEMU emulator version 10.2.0 (Debian 1:10.2.1)' 'QEMU emulator version 11.2.0'; do
    ! is_ours "$other" || stop "the control failed: \"$other\" was taken for $VERSION"
  done
  our_qemu
  real=$(readlink -f "$PROGRAM")
  [[ $(owner "$real") == qemu-system-x86 ]] || stop "$real is not from Ubuntu's package qemu-system-x86"
  told "$banner"
  dpkg-query -W -f='${Package} ${Version}\n' "${PAGE[@]}" | while IFS= read -r list; do told "installed: $list"; done ||
    stop "not every package that the page names is installed"
  # Counted, since a `grep -q` can leave before QEMU has written it all, and pipefail would then call that a failure.
  [[ $("$PROGRAM" -display help | grep -c -x -E 'gtk|sdl' || true) != 0 ]] ||
    stop "this QEMU has no window that the start file knows"

  # The start file looks for lists of firmware in these two folders too, and one file there would go before Ubuntu's.
  for folder in /etc/qemu/firmware "${XDG_CONFIG_HOME:-$HOME/.config}/qemu/firmware"; do
    [[ -z $(find "$folder" -name '*.json' 2> /dev/null) ]] || stop "$folder names a firmware that is not from Ubuntu's packages"
  done
  firmware
}

# The processor.

# shut: no program of this job can open /dev/kvm, so the start file takes QEMU's software processor by itself, as it
# does for a person whose computer lends it nothing. No option is given that a person would not give.
shut() {
  [[ -e /dev/kvm ]] || return 0
  sudo chmod 0600 /dev/kvm
  [[ ! -r /dev/kvm && ! -w /dev/kvm ]] || stop "/dev/kvm is still open to this job, so its starts would not have the software processor"
}

# Whether /dev/kvm is as the starts need it: open for `kvm`, and otherwise not.
ready() {
  if [[ $1 == kvm ]]; then
    [[ -r /dev/kvm && -w /dev/kvm ]] || stop "/dev/kvm is not open to this job"
  else
    shut
  fi
}

kvm() {
  local file wanted has flag missing=
  if [[ ! -e /dev/kvm ]]; then
    told "through KVM: NOT RUN. This machine has no /dev/kvm"
    return 0
  fi
  # What the start file asks of the processor, from the package itself. Without all of it, it takes the software one.
  file=$(package_file)
  wanted=$(unzip -p "$file" '*/start.sh' | sed -n 's/^ *for flag in \(lm .*\); do$/\1/p') || stop "the package has no start.sh that can be read"
  [[ $(grep -c . <<< "$wanted") == 1 ]] || stop "the package's start.sh does not name what it needs of a processor in one line"
  has=" $(sed -n 's/^flags[^:]*: //p' /proc/cpuinfo | sed -n 1p) "
  for flag in $wanted; do
    [[ $has == *" $flag "* ]] || missing+=" $flag"
  done
  if [[ -n $missing ]]; then
    told "through KVM: NOT RUN. This machine's processor lacks what the start file asks for:$missing"
    return 0
  fi
  bash "$TOOLS/.github/ci/enable-kvm.sh"
  echo "lent=yes" >> "$GITHUB_OUTPUT"
}

# The starts.

start() {
  ready "$1"
  our_qemu
  cd "$TESTED"
  local said=$WORK/package-test-$1.txt status=0 began ended words sum
  if [[ $1 == kvm ]]; then
    # It starts the package through KVM, and refuses if the start file took the software processor.
    export INTUENCE_QEMU_ACCEL=kvm
    words="with QEMU $VERSION and this computer's processor, through KVM;"
  else
    words="with QEMU $VERSION and its software processor;"
  fi
  cargo --locked xtask package-test > "$said" 2>&1 || status=$?
  began=$(grep -c '^xtask: package-test: starting the package' "$said" || true)
  ended=$(grep -c '^xtask: package-test: it finished in ' "$said" || true)
  if [[ $status != 0 ]]; then
    say "package-test began $began start(s), and $ended came to their end. What it said is left out on purpose, since this"
    say "log is public. The cause is looked for by the project, not in this log."
    stop "package-test ended with $status ($1)"
  fi
  cat "$said"
  sum=$(sed -n 's/^xtask: package: SHA-256 \([0-9a-f]\{64\}\)$/\1/p' "$said")
  [[ $sum == "$PACKAGE_SHA256" ]] || stop "package-test started another package: ${sum:-it gave no SHA-256}"
  [[ $(grep '^xtask: package-test: it finished in ' "$said" | grep -c -F "$words" || true) != 0 ]] ||
    stop "no start of package-test finished \"$words\""
  told "package-test passed ($1): $began start(s), $ended of them to the end"
}

# rows RESULTS: each row as its outcome, a tab, and its test's name.
rows() {
  LC_ALL=C awk '/^-- / { next }
    match($0, / (passed|FAILED|not run|for a person): /) { print substr($0, RSTART + 1, RLENGTH - 3) "\t" substr($0, 1, RSTART - 1) }' "$1"
}

# The one row that Linux can't measure.
readonly UNMEASURED='D7, at its first size'
# What must have passed, each once: B3's "As B1", in QEMU's own window and without one; the last start's record that can't
# be renamed (S19, TASKS item 454), for which a folder stands in the way here; and what the starts of these three groups
# came to by their status (TASKS item 428). A start that came to anything else is a fault, and so is one whose result asks
# for a report, though its status is then right.
readonly WANTED=(
  'B1, in a window'
  'B1, without a window'
  'S19'
  'S, status 0, a result that asks for nothing'
  'S, status 1, a window that was gone before a result'
  'S, status 1, nothing was started'
  'S, status 130, a start that was told to stop before a result'
)

# faults RESULTS STATUS FOLDER PROCESSOR: what keeps a run from being a pass of B3, one to a line, by the tests' names
# alone. The tool ended with STATUS and wrote RESULTS, and FOLDER holds the terminals of the groups `start` and `window`,
# whose starts must have had PROCESSOR. Each of its checks has a control below that nothing else here would catch.
faults() {
  local results=$1 all want n name other
  all=$(rows "$results")
  [[ $(grep -c -F ", SHA-256 $PACKAGE_SHA256" "$results" || true) == 1 ]] || echo "the results name another file"
  is_ours "$(sed -n 's/^QEMU: //p' "$results")" || echo "the results name another QEMU"
  for want in "${WANTED[@]}"; do
    n=$(grep -c -x -F $'passed\t'"$want" <<< "$all" || true)
    [[ $n == 1 ]] || echo "$want: passed $n times, not once"
  done
  # Any other row of the statuses' rule: a start here came to what none may.
  while IFS= read -r name; do
    for want in "${WANTED[@]}"; do
      [[ $name != "$want" ]] || continue 2
    done
    echo "$name: no start here may come to this"
  done < <(awk -F '\t' '$2 ~ /^S, / { print $2 }' <<< "$all")
  # "Not run" is never a pass, and the one exception must be there, so that nobody takes it for measured.
  awk -F '\t' -v but="$UNMEASURED" '$1 == "FAILED" || ($1 == "not run" && $2 != but) { print $2 ": " $1 }' <<< "$all"
  n=$(grep -c -x -F $'not run\t'"$UNMEASURED" <<< "$all" || true)
  [[ $n == 1 ]] || echo "$UNMEASURED: \"not run\" $n times, where Linux always gives it once"
  # That row alone makes the tool end with 1. Any other ending has no reason in the rows.
  [[ $2 == 1 ]] || echo "the tool ended with $2, where D7's row alone makes it 1"
  # Four starts of the group `start`, and five of the group `window`.
  n=$(find "$3/start" "$3/window" -maxdepth 1 -name 'terminal-*.txt' | grep -c . || true)
  [[ $n == 9 ]] || echo "the two groups kept $n terminals, not 9"
  other=$(other_processor "$3" "$4")
  [[ -z $other ]] || echo "starts that did not say they had the processor asked for: ${other//$'\n'/, }"
}

# other_processor FOLDER NAME: each kept terminal of the starts in FOLDER that does not say, once, that it had NAME.
other_processor() {
  local terminal words said
  if [[ $2 == kvm ]]; then
    words="Processor: this computer's own, through KVM."
  else
    words="Processor: QEMU's software processor,"
  fi
  for terminal in "$1"/start/terminal-*.txt "$1"/window/terminal-*.txt; do
    said=$(grep '^Processor: ' "$terminal" || true)
    [[ $(grep -c . <<< "$said") == 1 && $said == "$words"* ]] || echo "${terminal##*/}"
  done
}

# The keyboard's check, in the starts in which nobody pressed a key before it was over. `package-test` asks for its
# numbers with the newest QEMU alone, so here somebody reads them. This log is all that is left of the records.

# What the kernel ends that check with where nothing came, and what it says in a machine without a keyboard's controller.
readonly QUIET='0 bytes from the controller, tried again 0 times'
readonly NO_CONTROLLER='intuence-kernel: keyboard: not supported: no i8042 controller answered'

# counted RECORD: what the record has at the end of that check, in words that a public log may have.
counted() {
  local ends
  ends=$(LC_ALL=C tr -d '\r' < "$1" | LC_ALL=C sed -n 's/^intuence-kernel: keyboard: .*; \([^;]* from the controller.*\)$/\1/p')
  if [[ $(grep -c . <<< "$ends" || true) -gt 1 ]]; then
    echo 'more than one such line'
  elif [[ $ends =~ ^[0-9]+\ bytes\ from\ the\ controller,\ tried\ again\ [0-9]+\ times$ ]]; then
    echo "$ends"
  elif [[ -n $ends ]]; then
    echo 'such a line with other words, which are left out here'
  elif LC_ALL=C grep -a -q -F "$NO_CONTROLLER" "$1"; then
    echo 'no controller in this machine'
  elif LC_ALL=C grep -a -q '^intuence-kernel: boot verdict: ' "$1"; then
    echo 'no such line, though the checks came to a result'
  else
    echo 'no such line: it ended before a result'
  fi
}

# keyboard WHOSE: reads the paths of records, one to a line, and says what each has there. It fails if one has anything
# else than the quiet end or an end before a result, or if there is no record at all. Alpha 2's package starts a machine
# with a keyboard's controller (TASKS item 444), so a machine without one is a find too.
keyboard() {
  local record said made=$WORK/made-up-record.txt quiet=0 without=0 early=0 finds=0
  # The control: two lines that differ from the quiet end by one number each are read as they stand.
  for said in '1 bytes from the controller, tried again 0 times' '0 bytes from the controller, tried again 1 times'; do
    echo "intuence-kernel: keyboard: made up: 1 free frame (was 1); $said" > "$made"
    [[ $(counted "$made") == "$said" ]] || stop "the control failed: \"$said\" was read as \"$(counted "$made")\""
  done
  say "the end of the keyboard's check, in each start of $1 in which nobody pressed a key before it was over:"
  while IFS= read -r record; do
    said=$(counted "$record")
    case $said in
      "$QUIET") quiet=$((quiet + 1)) ;;
      'no controller in this machine') without=$((without + 1)) ;;
      'no such line: it ended before a result') early=$((early + 1)) ;;
      *) finds=$((finds + 1)) ;;
    esac
    say "  ${record#"$WORK"/}: $said"
  done
  told "the keyboard's check, $1: $quiet with \"$QUIET\", and $early that ended before a result. Finds: $without without a controller, and $finds with anything else"
  [[ $finds == 0 && $without == 0 && $((quiet + early)) != 0 ]]
}

# What a run ends with if that reading is not as it must be. Somebody decides before it is made again.
readonly ANOTHER='the keyboard'\''s check did not end as it must in each of those starts, or there was none to read: the lines are above. That goes to the project before any repeat'

# The tool, built, with its own tests first: it starts and ends programs with the system's own commands. Debian's step has
# its own two of these, which do the same in Debian's folder. The two commands are one chain, since bash doesn't end a
# function at a failed command where the caller looks at its status.
tool_tests() {
  cargo test --locked --release --package alpha-qa &&
    cargo build --locked --release --package alpha-qa
}

# tool ARGUMENTS: runs it, with a screen of its own for QEMU's window, which is only memory.
tool() {
  xvfb-run -a -s '-screen 0 1920x1080x24' target/release/alpha-qa "$@"
}

read_pages() {
  ready "$1"
  our_qemu
  local file out=$WORK/qa-$1 status=0 results found another=0
  file=$(package_file)
  cd "$TOOLS"
  say "QA's tool is built from $(git rev-parse HEAD)"
  tool_tests > "$WORK/tool-tests.txt" 2>&1 || status=$?
  grep '^test result: ' "$WORK/tool-tests.txt" || true
  if [[ $status != 0 ]]; then
    tail -n 40 "$WORK/tool-tests.txt"
    stop "the tool's own tests don't pass on this system, so its rows would show nothing"
  fi
  tool run --package "$file" --out "$out" --qemu "$PROGRAM" \
    --screens "$TESTED/docs/design/ALPHA_SCREENS.md" start window record > "$WORK/qa-$1.log" 2>&1 || status=$?
  results=$out/results.txt
  [[ -s $results ]] || stop "QA's tool ended with $status and wrote no results"
  say "QA's tool ended with $status. Each test and its outcome:"
  rows "$results" | sed 's/^/  /'
  # Before the judgment, so that the numbers stand here whatever comes of it. No start of these groups gets a key.
  find "$out" -mindepth 2 -maxdepth 2 -name 'record-*.txt' | LC_ALL=C sort | keyboard "QA's tool ($1)" || another=1

  found=$(faults "$results" "$status" "$out" "$1")
  if [[ -n $found ]]; then
    say "what keeps this from being a pass:"
    sed 's/^/  /' <<< "$found"
    say "What the kernel and the tool said is left out on purpose, since this log is public. The cause is looked for by the"
    say "project, not in this log."
    stop "B3 did not pass on QEMU $VERSION ($1)"
  fi

  controls "$results" "$status" "$out" "$1"
  cat "$results"
  told "B3 passed on $WHOSE QEMU $VERSION ($1): the results' SHA-256 $(sha256sum "$results" | cut -d' ' -f1)"
  [[ $another == 0 ]] || stop "$ANOTHER"
}

# refused WANT WHAT RESULTS STATUS FOLDER PROCESSOR: a control. The same judgment gives exactly the faults WANT for a run
# with one thing changed, WHAT. So a check that is taken away, or that catches another one's case, is seen here.
refused() {
  local want=$1 what=$2 got
  shift 2
  got=$(faults "$@")
  [[ $got == "$want" ]] || stop "the control failed: $what gave \"${got:-no fault}\", where it must give \"$want\""
  HELD=$((HELD + 1))
}

# changed WANT CHANGE RESULTS STATUS FOLDER PROCESSOR: the same with the results changed by sed's CHANGE.
changed() {
  local want=$1 change=$2 results=$3 copy=$WORK/changed-results.txt
  shift 3
  sed "$change" "$results" > "$copy"
  ! cmp -s "$results" "$copy" || stop "the control changed nothing: $change"
  refused "$want" "$change" "$copy" "$@"
}

# controls RESULTS STATUS FOLDER PROCESSOR: a run that passed, with one thing changed at a time.
controls() {
  local swapped=software good='S, status 0, a result that asks for nothing' fewer=$WORK/fewer-terminals
  HELD=0
  # A row that must have passed: gone, there twice, FAILED, and not run.
  changed 'B1, in a window: passed 0 times, not once' '/^B1, in a window passed: /d' "$@"
  changed 'B1, in a window: passed 2 times, not once' '/^B1, in a window passed: /p' "$@"
  changed $'B1, in a window: passed 0 times, not once\nB1, in a window: FAILED' \
    's/^\(B1, in a window\) passed: /\1 FAILED: /' "$@"
  changed $'B1, in a window: passed 0 times, not once\nB1, in a window: not run' \
    's/^\(B1, in a window\) passed: /\1 not run: /' "$@"
  # The record that can't be renamed: left out, and not run. Its row is the one that this system has alone by a folder.
  changed 'S19: passed 0 times, not once' '/^S19 passed: /d' "$@"
  changed $'S19: passed 0 times, not once\nS19: not run' 's/^S19 passed: /S19 not run: /' "$@"
  # Any other row, which no count looks for: FAILED, and not run.
  changed "D4, page 1's marks, in a window: FAILED" 's/^\(D4, page 1.s marks, in a window\) passed: /\1 FAILED: /' "$@"
  changed "D4, page 1's marks, in a window: not run" 's/^\(D4, page 1.s marks, in a window\) passed: /\1 not run: /' "$@"
  # A start that asked for a report: beside the others, and in their place.
  changed 'S, status 1, any other result: no start here may come to this' \
    "s/^$good passed: .*\$/&\\nS, status 1, any other result passed: one start, made up/" "$@"
  changed "$good: passed 0 times, not once"$'\nS, status 1, any other result: no start here may come to this' \
    "s/^$good passed: /S, status 1, any other result passed: /" "$@"
  # The row that Linux can't measure, taken for measured.
  changed "$UNMEASURED: \"not run\" 0 times, where Linux always gives it once" \
    "s/^\\($UNMEASURED\\) not run: /\\1 passed: /" "$@"
  # Another file, and another QEMU.
  changed 'the results name another file' 's/^\(File: .*, SHA-256 \)[0-9a-f]\{4\}/\1none/' "$@"
  changed 'the results name another QEMU' 's/^QEMU: QEMU emulator version .*$/QEMU: QEMU emulator version 11.2.0/' "$@"
  # Another ending of the tool, a terminal that is gone, and the other processor.
  refused "the tool ended with 0, where D7's row alone makes it 1" 'another ending' "$1" 0 "$3" "$4"
  mkdir "$fewer-$4" "$fewer-$4/start" "$fewer-$4/window"
  cp "$3"/start/terminal-*.txt "$fewer-$4/start/"
  cp "$3"/window/terminal-*.txt "$fewer-$4/window/"
  rm "$fewer-$4/window/terminal-g4.txt"
  refused 'the two groups kept 8 terminals, not 9' 'a terminal that is gone' "$1" "$2" "$fewer-$4" "$4"
  [[ $4 == kvm ]] || swapped=kvm
  refused "starts that did not say they had the processor asked for: terminal-headless.txt, terminal-start-1.txt, terminal-start-2.txt, terminal-start-3.txt, terminal-f2--control-c.txt, terminal-f2--its-window-closed.txt, terminal-g3.txt, terminal-g4.txt, terminal-window-1.txt" \
    'the other processor' "$1" "$2" "$3" "$swapped"
  [[ $HELD == 16 ]] || stop "$HELD controls held, not 16"
  say "the controls hold: 16 of 16 changed runs are refused, each for its own reason alone"
}

# The three parts that are scripts of their own. Each says itself what it does and what a finding is. Status 1 is a
# finding, or a row that isn't as forecast: `keys` and `window` only tell it, since nobody has tried them on this system
# and somebody decides what it means. In `entries` it is a fault, since there something may have left the machine.
# Status 2, which says that the script could not begin or go on, is a fault in all three.

# What a key may cost: by how many seconds our loader may come later than in the start without a key, by the names of
# early-keys.py's starts. N stands for every start without a key behind another one. On Ubuntu's run of 2027-01-01, through
# KVM, the firmware read 245 bytes more in each start with a held key, and then went on. So a start was later by about 245
# times the distance between two bytes: F1 to F6 by 8.0 s at the most, F8 by 2.1, S1 and S2 by 22.5, and all others by 0.1.
# The limits are those numbers with at least 2 s more. E1 and E2 have none: there the script itself waits before it
# presses a key. O1 to O3, L5 to L8 and K1 had not been measured. They have the limit of their kind: one press, or a key
# in our loader's time.
readonly COSTS='F1 10 F2 10 F3 10 F4 10 F5 10 F6 10 F7 2.1 F8 5 S1 25 S2 25 O1 2.1 O2 2.1 O3 2.1 L1 2.1 L2 2.1 L3 2.1 L4 2.1 L5 2.1 L6 2.1 L7 2.1 L8 2.1 K1 2.1 N 2.1'

# longer SAID: holds what early-keys.py said in the file SAID against COSTS. It tells each start that is over its limit, and
# fails then. It fails too if no start with a limit had a time, since it would have looked at nothing.
longer() {
  LC_ALL=C awk -v costs="$COSTS" '
    BEGIN {
      held = 0
      over = 0
      n = split(costs, part, " ")
      for (i = 1; i < n; i += 2) most[part[i]] = part[i + 1] + 0
    }
    /^== / { start = $2; sub(/,$/, "", start); name = start; sub(/^N-after-.*$/, "N", name); sub(/-[23]$/, "", name) }
    /^ +our loader came [+-][0-9.]+ s against C0$/ {
      if (name in most) {
        held++
        late = $4
        sub(/^[+]/, "", late)
        if (late + 0 > most[name]) {
          over++
          printf "   FINDING: %s CAME %s s LATER, and its limit is %s s\n", start, $4, most[name]
        }
      }
    }
    END {
      if (held == 0) {
        print "   FINDING: no start had a time that can be held against a limit"
        exit 1
      }
      printf "the times: %d starts were held against their limits, and %d came later than that\n", held, over
      if (over > 0) exit 1
      exit 0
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

# part NAME PROCESSOR: one of the three, with all that it says in the log. In `keys` a start above its limit is a finding, as
# the script's own findings are.
part() {
  local name=$1 file out=$WORK/$1-$2 said=$WORK/$1-$2-said.txt status=0 another=0
  ready "$2"
  our_qemu
  file=$(package_file)
  cd "$TOOLS/.github/ci"
  [[ $name != keys ]] || limits_hold
  case $name in
    keys)
      python3 -I early-keys.py --open "$out" "$PROGRAM" "$file" "$PACKAGE_SHA256" | tee "$said" || status=$?
      if ! longer "$said"; then
        [[ $status != 0 ]] || status=1
      fi
      ;;
    entries) python3 -I menu-entries.py early-keys.py "$out" "$PROGRAM" "$file" "$PACKAGE_SHA256" || status=$? ;;
    window) xvfb-run -a -s '-screen 0 1920x1080x24' python3 -I window-keys.py early-keys.py "$out" "$PROGRAM" "$file" "$PACKAGE_SHA256" || status=$? ;;
  esac
  # The starts in which nobody pressed a key before the check was over: C0 and every N of `keys`, C0 of `entries`, and W0
  # and W6 to W9 of `window`. Those four type once the checks have ended.
  if [[ -d $out ]]; then
    find "$out" -mindepth 2 -maxdepth 2 -name kept-intuence-log.txt | grep -E '/(C0|W0|W[6-9]|N-after-[^/]*)/[^/]*$' |
      LC_ALL=C sort | keyboard "$name ($2)" || another=1
  fi
  case $name:$status in
    *:0) told "$name ($2): nothing to tell" ;;
    entries:4) told "$name ($2): NOT RUN. This firmware answers Esc with another page than the menu that the script knows" ;;
    keys:1 | window:1) told "$name ($2): FINDINGS, or rows that aren't as forecast. The step's log has them" ;;
    *) stop "$name ($2) ended with $status" ;;
  esac
  [[ $another == 0 ]] || stop "$ANOTHER"
}

main() {
  here
  case "$#:${1:-}" in
    1:package) package ;;
    1:install) install ;;
    1:kvm) kvm ;;
    2:start)
      processor "$2"
      start "$2"
      ;;
    2:read)
      processor "$2"
      read_pages "$2"
      ;;
    2:keys | 2:entries | 2:window)
      processor "$2"
      part "$1" "$2"
      ;;
    *) stop "it takes package, install or kvm, or start, read, keys, entries or window with a processor" ;;
  esac
}

if [[ ${BASH_SOURCE[0]} == "$0" ]]; then
  trap 'ended $? "$BASH_COMMAND"' EXIT
  main "$@"
fi
