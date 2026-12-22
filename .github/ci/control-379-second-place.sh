#!/usr/bin/env bash
# TASKS item 379's CONTROL, on a control branch only, never merged (its plan t379-own-qemu-plan-v2, section 4, job 3).
# Does a second, independent place name the key that signs QEMU's releases?
#
# The place is Ubuntu's own source package of QEMU, whose packagers may keep the key that they check QEMU's releases
# with. apt reads Ubuntu's signed list of source packages, into folders of this script's own. Only the package's
# "debian" part is fetched, and checked against that list. One file is taken out of it, and nothing else in it is opened
# or printed, since that part can hold patches to QEMU.
#
# Its answer is a line of its log, and no failure of any other job: "two places" or "one place".
set -euo pipefail

readonly FINGERPRINT=CEACC9E15534EBABB82D3FA03353C9CEF108B584
readonly KEY=debian/upstream/signing-key.asc
readonly KEYRING=/usr/share/keyrings/ubuntu-archive-keyring.gpg

say() {
  echo "second place: $*"
}

stop() {
  echo "::error::second place: $*" >&2
  exit 1
}

# The answer, in the log and in the run's summary.
answer() {
  say "$*" | tee -a "$GITHUB_STEP_SUMMARY"
}

main() {
  [[ -n ${RUNNER_TEMP:-} && -n ${GITHUB_STEP_SUMMARY:-} ]] || stop "this script is CI's"
  [[ -f $KEYRING ]] || stop "$KEYRING is missing"
  local work=$RUNNER_TEMP/control-379-second-place codename
  codename=$(sed -n 's/^VERSION_CODENAME=//p' /etc/os-release)
  [[ -n $codename ]] || stop "/etc/os-release names no release"
  mkdir "$work"
  cd "$work"
  mkdir -p parts state/lists/partial cache/archives/partial
  mkdir -m 700 home
  : > sources.list
  printf 'Types: deb-src\nURIs: http://archive.ubuntu.com/ubuntu\nSuites: %s %s-updates\nComponents: main universe\nSigned-By: %s\n' \
    "$codename" "$codename" "$KEYRING" > parts/ubuntu-source.sources
  local options=(
    -o "Dir::Etc::SourceList=$PWD/sources.list"
    -o "Dir::Etc::SourceParts=$PWD/parts"
    -o "Dir::State=$PWD/state"
    -o "Dir::State::Lists=$PWD/state/lists"
    -o "Dir::Cache=$PWD/cache"
  )
  apt-get "${options[@]}" update --error-on=any
  apt-get "${options[@]}" source --print-uris --only-source qemu > files

  # A line for each file: its address in quotation marks, its name, its length and its hash.
  local line address name length sum
  line=$(awk '$2 ~ /^qemu_.*\.debian\.tar\.[a-z0-9]+$/' files)
  [[ $(printf '%s' "$line" | grep -c '') == 1 ]] || stop "Ubuntu's list does not name exactly one debian part"
  read -r address name length sum <<< "$line"
  address=${address#\'}
  address=${address%\'}
  say "Ubuntu's list names $name, $length bytes, ${sum%%:*} ${sum#*:}"
  curl -fsSL --max-time 300 -o "$name" "$address"
  [[ $(stat -c %s "$name") == "$length" ]] || stop "$name has another length than Ubuntu's list says"
  case $sum in
    SHA512:*) echo "${sum#SHA512:}  $name" | sha512sum -c - ;;
    SHA256:*) echo "${sum#SHA256:}  $name" | sha256sum -c - ;;
    *) stop "Ubuntu's list gives no SHA-256 or SHA-512 for $name" ;;
  esac

  tar -tf "$name" > names
  if ! grep -q -x -F "$KEY" names; then
    answer "one place: $name holds no $KEY"
    return
  fi
  tar -xOf "$name" "$KEY" > key.asc
  gpg --homedir "$PWD/home" --batch --with-colons --show-keys key.asc > key.listed 2> key.words ||
    stop "gpg cannot read $KEY"
  # Fingerprints alone: a name or a mail address in the key is not printed.
  awk -F: '$1 == "pub" { seen = 1; next } seen && $1 == "fpr" { print $10; seen = 0 }' key.listed > fingerprints
  sed 's/^/second place: a key in it: /' fingerprints
  if grep -q -x -F "$FINGERPRINT" fingerprints; then
    answer "two places: $name of Ubuntu's archive holds the key $FINGERPRINT too"
  else
    answer "one place: $name holds $KEY, but not the key $FINGERPRINT"
  fi
}

main "$@"
