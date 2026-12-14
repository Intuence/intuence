#!/usr/bin/env bash
# CI's APT, reading Ubuntu's own package sources alone (TASKS item 361).
#
# GitHub's runner images add package repositories of their own beside Ubuntu's archive,
# packages.microsoft.com among them. When one of those answered "403 Forbidden", `apt-get update`
# failed and the job with it, though CI installs nothing from them. This script points apt at a
# copy of Ubuntu's sources file alone, so that only Ubuntu's archive is read. Any failure of that
# archive fails the step, a transient one included (`--error-on=any`).
#
# Usage, from the repository's root:
#   bash .github/ci/apt-ubuntu.sh update
#   bash .github/ci/apt-ubuntu.sh install [apt-get install's options] PACKAGE...
#
# It must never pass having read less of Ubuntu's archive than the image does. So it fails closed:
# - Ubuntu's archive is in /etc/apt/sources.list.d/ubuntu.sources on the images CI runs on
#   (ubuntu-24.04 and ubuntu-26.04). It refuses when that file is missing.
# - It refuses unless that file's enabled `deb` stanzas name the running release's three pockets:
#   its codename (VERSION_CODENAME in /etc/os-release), `<codename>-updates` and
#   `<codename>-security`. It prints the suites it found.
# - It refuses when a file it leaves out names Ubuntu's archive on an active line: `ubuntu.com`,
#   the runner's mirror list `apt-mirrors.txt`, or a `mirror+file:` source. Part of the archive
#   could then stand there, and the copy alone would read less.
# - It refuses when /etc/apt/sources.list holds an active line: any line that is neither blank nor
#   a comment, leading whitespace aside, an indented `deb` line among them. It says on every run
#   which it found.
# - Before any of these, it runs its own controls of each check, on files it writes.
#
# What it writes: nothing under /etc. The copy, and an empty sources list beside it, are in
# $RUNNER_TEMP, and apt is pointed at them (`Dir::Etc::SourceParts`, `Dir::Etc::SourceList`). The
# other sources' package lists stay as the image had them (`APT::Get::List-Cleanup=false`). It
# prints /etc/apt/sources.list.d/ before and after, and fails if apt's sources under /etc changed.
# The image's own APT settings, its retries among them, are read as they are.
#
# The options are apt-get(8)'s as the manual pages of Ubuntu 24.04 (apt 2.8.4ubuntu0.1) and 26.04
# (apt 3.2.2ubuntu0.1) give them, read 2026-12-14.
set -euo pipefail

readonly LIST=/etc/apt/sources.list
readonly PARTS=/etc/apt/sources.list.d
readonly UBUNTU=ubuntu.sources
readonly OS_RELEASE=/etc/os-release

say() {
  echo "apt-ubuntu: $*"
}

refuse() {
  echo "apt-ubuntu: refused: $*" >&2
  exit 1
}

# The active lines of a sources list, numbered: every line that is neither blank nor a comment,
# leading whitespace aside. Exits 0 with them, 1 with none, and 2 if the file cannot be read.
active_lines() {
  grep -n -v -E '^[[:space:]]*(#|$)' -- "$1"
}

# Whether FILE holds an active line: refuses if it does, or if it cannot be read. Says which.
check_list() {
  local file=$1 found status
  if [[ ! -e $file ]]; then
    say "$file does not exist, so it holds no active line"
    return
  fi
  if found=$(active_lines "$file"); then
    refuse "$file holds an active line, so Ubuntu's sources may stand there too, and reading $UBUNTU alone could read less than the image's archive:
$found"
  else
    status=$?
  fi
  [[ $status == 1 ]] || refuse "$file cannot be read"
  say "$file holds no active line: every line is blank or a comment"
}

# The suites of a deb822 sources file that apt reads packages from, one to a line: those of each
# stanza whose `Types` name `deb` and whose `Enabled` is absent or `yes`. A stanza that is not so
# gives none, so a pocket in it counts as not read. Exits non-zero if the file cannot be read.
enabled_suites() {
  awk '
    BEGIN { RS = "" }
    {
      types = ""; suites = ""; enabled = "yes"; field = ""
      n = split($0, lines, "\n")
      for (i = 1; i <= n; i++) {
        line = lines[i]
        if (line ~ /^[[:space:]]*#/) continue
        if (line ~ /^[[:space:]]/) {
          if (field == "types") types = types " " line
          else if (field == "suites") suites = suites " " line
          continue
        }
        colon = index(line, ":")
        if (colon == 0) { field = ""; continue }
        field = tolower(substr(line, 1, colon - 1))
        value = substr(line, colon + 1)
        if (field == "types") types = value
        else if (field == "suites") suites = value
        else if (field == "enabled") { gsub(/[[:space:]]/, "", value); enabled = tolower(value) }
      }
      if (enabled != "yes") next
      deb = 0
      m = split(types, words, /[[:space:]]+/)
      for (j = 1; j <= m; j++) if (words[j] == "deb") deb = 1
      if (!deb) next
      m = split(suites, words, /[[:space:]]+/)
      for (j = 1; j <= m; j++) if (words[j] != "") print words[j]
    }' "$1"
}

# Of CODENAME's three pockets, each that SUITES (one to a line) does not name, one to a line.
missing_pockets() {
  local suites=" ${1//$'\n'/ } " codename=$2 pocket
  for pocket in "$codename" "$codename-updates" "$codename-security"; do
    [[ $suites == *" $pocket "* ]] || echo "$pocket"
  done
}

# Whether FILE, a deb822 sources file, names CODENAME's three pockets in its enabled `deb` stanzas:
# refuses if it does not, or if it cannot be read. Prints the suites it found.
check_pockets() {
  local file=$1 codename=$2 suites missing
  suites=$(enabled_suites "$file") || refuse "$file cannot be read"
  missing=$(missing_pockets "$suites" "$codename")
  [[ -z $missing ]] ||
    refuse "$file does not name $codename's pocket(s) ${missing//$'\n'/, } in an enabled deb stanza, so reading it alone could read less than the image's archive; it names: ${suites//$'\n'/ }"
  say "$file names the suites ${suites//$'\n'/ }, $codename's three pockets among them"
}

# The active lines of FILE that name Ubuntu's archive, numbered: `ubuntu.com`, the runner's mirror
# list `apt-mirrors.txt`, or a `mirror+file:` source. Exits non-zero if the file cannot be read.
archive_lines() {
  awk '!/^[[:space:]]*#/ && /ubuntu[.]com|apt-mirrors[.]txt|mirror[+]file:/ { print FNR ": " $0 }' "$1"
}

# Whether FILE, which this script leaves out, names Ubuntu's archive: refuses if it does, or if
# it cannot be read.
check_left_out() {
  local file=$1 found
  found=$(archive_lines "$file") || refuse "$file cannot be read"
  [[ -z $found ]] ||
    refuse "$file, which this script leaves out, names Ubuntu's archive, so reading $UBUNTU alone could read less than the image does:
$found"
}

# The running release's codename, from VERSION_CODENAME in /etc/os-release.
release_codename() {
  local name
  name=$(sed -n 's/^VERSION_CODENAME=//p' "$OS_RELEASE" | tr -d "\"'") ||
    refuse "$OS_RELEASE cannot be read"
  [[ -n $name ]] || refuse "$OS_RELEASE names no VERSION_CODENAME"
  echo "$name"
}

# The checks' own controls, in FOLDER, on every run. The active-line check: an indented `deb` line
# is active, and a comment, an indented comment, a blank line and a line of spaces and a tab are
# not. The pockets' check: today's shape (the release, -updates and -backports in one stanza,
# -security in another) passes; without -security, with -security's stanza `Enabled: no`, or with
# it `deb-src` alone, -security is missing. The left-out check: a list naming security.ubuntu.com
# is found, and one naming packages.microsoft.com, with a comment naming archive.ubuntu.com, is not.
self_check() {
  local folder=$1 found status
  printf '# a comment\n\n \t \n  # an indented comment\n  deb http://unfetchable.invalid/ubuntu noble main\n' \
    > "$folder/active.list"
  printf '# a comment\n\n \t \n  # an indented comment\n' > "$folder/inactive.list"
  found=$(active_lines "$folder/active.list") ||
    refuse "the active-line check took an indented deb line for none"
  [[ $found == "5:  deb http://unfetchable.invalid/ubuntu noble main" ]] ||
    refuse "the active-line check found the wrong lines: $found"
  if found=$(active_lines "$folder/inactive.list"); then
    refuse "the active-line check took a comment or a blank line for an active one: $found"
  else
    status=$?
  fi
  [[ $status == 1 ]] || refuse "the active-line check could not read its own control"

  # One stanza of a deb822 sources file: its types, its suites, and any further line.
  stanza() {
    printf 'Types: %s\nURIs: mirror+file:/etc/apt/apt-mirrors.txt\nSuites: %s\n' "$1" "$2"
    printf 'Components: main restricted universe multiverse\n'
    printf 'Signed-By: /usr/share/keyrings/ubuntu-archive-keyring.gpg\n%s' "${3:-}"
  }
  { stanza deb 'noble noble-updates noble-backports'; echo; stanza deb noble-security; } \
    > "$folder/today.sources"
  stanza deb 'noble noble-updates noble-backports' > "$folder/no-security.sources"
  { stanza deb 'noble noble-updates noble-backports'; echo; stanza deb noble-security $'Enabled: no\n'; } \
    > "$folder/disabled-security.sources"
  { stanza deb 'noble noble-updates noble-backports'; echo; stanza deb-src noble-security; } \
    > "$folder/source-security.sources"
  found=$(enabled_suites "$folder/today.sources") || refuse "the pockets' check could not read its own control"
  [[ -z $(missing_pockets "$found" noble) ]] ||
    refuse "the pockets' check found a pocket missing from today's shape: ${found//$'\n'/ }"
  local name
  for name in no-security disabled-security source-security; do
    found=$(enabled_suites "$folder/$name.sources") ||
      refuse "the pockets' check could not read its own control $name"
    [[ $(missing_pockets "$found" noble) == noble-security ]] ||
      refuse "the pockets' check did not miss -security in its control $name: ${found//$'\n'/ }"
  done

  printf 'deb http://security.ubuntu.com/ubuntu noble-security main\n' > "$folder/archive.list"
  printf '# deb http://archive.ubuntu.com/ubuntu noble main\ndeb [arch=amd64] https://packages.microsoft.com/ubuntu/24.04/prod noble main\n' \
    > "$folder/other.list"
  found=$(archive_lines "$folder/archive.list") || refuse "the left-out check could not read its own control"
  [[ $found == "1: deb http://security.ubuntu.com/ubuntu noble-security main" ]] ||
    refuse "the left-out check missed a list naming security.ubuntu.com: $found"
  found=$(archive_lines "$folder/other.list") || refuse "the left-out check could not read its own control"
  [[ -z $found ]] || refuse "the left-out check took another repository for Ubuntu's archive: $found"
  say "the checks pass their own controls: an indented deb line is active and comments are not; a missing, disabled or deb-src-only -security pocket is refused and today's shape is not; a left-out list naming security.ubuntu.com is refused and one naming packages.microsoft.com is not"
}

# One digest of apt's sources under /etc: sources.list, if there is one, and every file of
# sources.list.d, by name and content.
sources_digest() {
  local files=()
  [[ -e $LIST ]] && files+=("$LIST")
  files+=("$PARTS"/*)
  sha256sum -- "${files[@]}" | sha256sum | cut -c1-16
}

# What sources.list.d holds, by name, on one line.
listing() {
  local names
  names=$(ls -A -- "$PARTS")
  echo "${names//$'\n'/ }"
}

main() {
  [[ $# -ge 1 ]] || refuse "give \`update\`, or \`install\` and the packages"
  local what=$1
  shift
  case $what in
    update) [[ $# -eq 0 ]] || refuse "\`update\` takes nothing more" ;;
    install) [[ $# -ge 1 ]] || refuse "\`install\` takes the packages" ;;
    *) refuse "\`$what\` is neither \`update\` nor \`install\`" ;;
  esac
  [[ -n ${RUNNER_TEMP:-} ]] || refuse "RUNNER_TEMP is not set: this script is CI's"
  local folder=$RUNNER_TEMP/apt-ubuntu
  rm -rf -- "$folder"
  mkdir -p -- "$folder/parts" "$folder/controls"

  say "$(apt-get --version | head -n 1)"
  self_check "$folder/controls"
  check_list "$LIST"
  [[ -f $PARTS/$UBUNTU ]] ||
    refuse "$PARTS/$UBUNTU is missing: Ubuntu's archive is not where this script reads it"
  cp -- "$PARTS/$UBUNTU" "$folder/parts/$UBUNTU"
  : > "$folder/sources.list"
  local codename
  codename=$(release_codename)
  say "the running release is $codename ($OS_RELEASE)"
  check_pockets "$folder/parts/$UBUNTU" "$codename"
  say "reading $PARTS/$UBUNTU alone, from a copy in $folder/parts"
  local file
  for file in "$PARTS"/*; do
    [[ ${file##*/} == "$UBUNTU" ]] && continue
    check_left_out "$file"
    say "left out: $file (it names no part of Ubuntu's archive)"
  done

  local before after
  before=$(sources_digest)
  say "$PARTS before: $(listing) (digest $before)"
  local options=(
    -o "Dir::Etc::SourceList=$folder/sources.list"
    -o "Dir::Etc::SourceParts=$folder/parts"
  )
  case $what in
    update) sudo apt-get update --error-on=any "${options[@]}" -o APT::Get::List-Cleanup=false ;;
    install) sudo apt-get install "${options[@]}" "$@" ;;
  esac
  after=$(sources_digest)
  say "$PARTS after: $(listing) (digest $after)"
  [[ $before == "$after" ]] || refuse "apt's sources under /etc/apt changed while it ran"
}

if [[ ${BASH_SOURCE[0]} == "$0" ]]; then
  main "$@"
fi
