#!/usr/bin/env bash
# W1 of TASKS items 415 and 416, with a second QEMU beside it, on a control branch that is never merged.
#
# The second QEMU is idle and has no guest. This shell starts it and ends it, by its own child's number. While it runs, the
# look between the steps must find it, so that a look which finds nothing later says something. After W1's start was given
# up and its console closed, it must still run: the command ends no program of another's (LC7).
#
# Usage: control-416-w1.sh WORDS
set -euo pipefail

here=$(dirname "$0")
# The installer for Windows puts QEMU in no PATH.
qemu=$(command -v qemu-system-x86_64 || echo '/c/Program Files/qemu/qemu-system-x86_64.exe')

"$qemu" -nodefaults -machine none -display none -monitor none -S < /dev/null > /dev/null 2>&1 &
second=$!
end_it() {
  local ended=0
  # It may have ended by itself. The look after this step says whether it is gone.
  kill -9 "$second" 2> /dev/null || echo "control-416-w1: the second QEMU could not be ended, or had ended"
  wait "$second" || ended=$?
  echo "control-416-w1: the second QEMU's status: $ended"
}
trap end_it EXIT
sleep 3

echo "control-416-w1: before W1:"
bash "$here/control-416-left.sh" --must-find
bash "$here/control-416.sh" W1 "$1"
echo "control-416-w1: after W1, whose console is closed:"
bash "$here/control-416-left.sh" --must-find
kill -0 "$second" || {
  echo "::error::control-416-w1: the QEMU that was found is not the second one" >&2
  exit 1
}
echo "control-416-w1: the second QEMU still runs"
