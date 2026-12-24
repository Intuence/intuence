#!/usr/bin/env bash
# Whether a QEMU runs on this machine, by Windows' own list, and not by the command that is being tested (TASKS items 415
# and 416, on a control branch that is never merged). It ends nothing.
#
# Usage: control-416-left.sh WHAT-IS-NOT-RUN-THEN    passes where none runs. Otherwise LEFT=yes keeps the later steps from
#                                                    running, and the error names each QEMU's number and those steps.
#        control-416-left.sh --must-find             passes where one runs, and prints its number. This is the look's own
#                                                    control, and it sets nothing.
set -euo pipefail

qemus=
unreadable=
# Git's bash would take the options for paths.
list=$(MSYS2_ARG_CONV_EXCL='*' tasklist.exe /fo csv /nh) || unreadable="tasklist ended with $?"
# This shell runs, so a list without it can't be read, and says nothing of a QEMU either.
if [ -z "$unreadable" ] && ! grep -q -i '^"bash\.exe",' <<<"$list"; then
  unreadable="the list of programs has not even this shell"
fi
if [ -z "$unreadable" ]; then
  # The first two columns of each: the program's name and its number.
  qemus=$(sed -n 's/^\("qemu-system-x86_64\.exe","[0-9]*"\),.*/\1/Ip' <<<"$list" | tr '\n' ' ')
fi

if [ "${1:-}" = --must-find ]; then
  if [ -z "$qemus" ]; then
    echo "control-416-left: no QEMU was found, and one runs. ${unreadable:-The list was read}"
    exit 1
  fi
  echo "control-416-left: found, as it must be: $qemus"
  exit 0
fi

if [ -z "$unreadable" ] && [ -z "$qemus" ]; then
  echo "control-416-left: no QEMU runs on this machine"
  exit 0
fi
echo "LEFT=yes" >> "$GITHUB_ENV"
if [ -n "$unreadable" ]; then
  echo "::error::control-416-left: whether a QEMU is left is not known: $unreadable. Not run: $*" >&2
else
  echo "::error::control-416-left: this was left, and is not ended here: $qemus. Not run: $*" >&2
fi
exit 1
