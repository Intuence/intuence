#!/usr/bin/env bash
# One control of TASKS items 415 and 416, on a control branch that is never merged.
#
# Usage: control-416.sh NAME WORDS [WORDS ...]
#
# It passes only if `cargo xtask package-ctrl-c` failed for the control NAME, and one of its red lines has one of WORDS.
# A command that passed caught nothing. One that failed without these words failed for another reason. Both are refused.
set -euo pipefail

name=$1
shift
said=$RUNNER_TEMP/control-416-$name.txt
red=$RUNNER_TEMP/control-416-$name-red.txt

refuse() {
  echo "::error::control-416: $name: $*" >&2
  exit 1
}

status=0
CONTROL_416=$name cargo --locked xtask package-ctrl-c 2>&1 | tee "$said" || status=$?
[ "$status" -ne 0 ] || refuse "the command passed, so nothing noticed what was taken out"

# The command's own red lines, and not the error at its end, which repeats them.
found=0
grep -F ': RED: ' "$said" > "$red" || found=$?
[ "$found" -eq 0 ] || refuse "the command failed with $status, and not one of its lines is red"

echo "control-416: $name: the command failed with $status, and its red lines are:"
cat "$red"
# The words of the command's own line (LC7 and LC8). The look between the steps finds a QEMU alone, and no half of a start.
if grep -q -F -- 'this was left of it, and it was not ended' "$red"; then
  refuse "something of its start was left, or that is not known"
fi
for words in "$@"; do
  if grep -q -F -- "$words" "$red"; then
    echo "control-416: $name: as predicted, by: $words"
    exit 0
  fi
done
refuse "it is red, but by none of the words that were predicted"
