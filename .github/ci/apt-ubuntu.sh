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
# What it relies on, and how it fails closed:
# - Ubuntu's archive is in /etc/apt/sources.list.d/ubuntu.sources on the images CI runs on
#   (ubuntu-24.04 and ubuntu-26.04). It refuses when that file is missing.
# - It refuses when /etc/apt/sources.list holds an active line: any line that is neither blank nor
#   a comment, leading whitespace aside, an indented `deb` line among them. Ubuntu's sources could
#   then stand there too, and the copy alone would read less than the image's archive. It says on
#   every run which it found, and first runs its own controls of that check.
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

# The check's own controls, in FOLDER, on every run: an indented `deb` line is active, and a
# comment, an indented comment, a blank line and a line of spaces and tabs are not.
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
  say "the active-line check refuses an indented deb line and passes comments and blank lines (its own controls)"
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
  say "reading $PARTS/$UBUNTU alone, from a copy in $folder/parts"
  local file
  for file in "$PARTS"/*; do
    [[ ${file##*/} == "$UBUNTU" ]] || say "left out: $file"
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
