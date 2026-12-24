#!/usr/bin/env bash
# One start of the second control round of TASKS items 415 and 454, on a control branch that is never merged.
#
# Usage: control-415.sh NAME green
#        control-415.sh NAME red WORDS [--not WORDS] [--said WORDS]
#        control-415.sh NAME look
#
# green passes only if `cargo xtask package-ctrl-c` passed for NAME and said that nothing was red. red passes only if it
# failed, and one of its red lines has WORDS. With --not, none of them may have those words, and with --said, some line of
# the whole output must have those. look passes whatever came of it.
#
# In each of the three, nothing of the start may be left once its console is closed. Afterwards, whatever came of it, the
# whole machine is looked at for a QEMU. After one that is left there, no later step of the round runs.
set -euo pipefail

name=$1
how=$2
shift 2
words=
if [ "$how" = red ]; then
  words=$1
  shift
fi
never=
also=
while [ "$#" -gt 0 ]; do
  case $1 in
    --not) never=$2 ;;
    --said) also=$2 ;;
    *) echo "control-415: $1 is no option" >&2; exit 2 ;;
  esac
  shift 2
done
said=$RUNNER_TEMP/control-415-$name.txt
red=$RUNNER_TEMP/control-415-$name-red.txt

look_for_a_qemu() {
  local came=$?
  bash .github/ci/control-416-left.sh "everything after $name" || exit 1
  exit "$came"
}
trap look_for_a_qemu EXIT

refuse() {
  echo "::error::control-415: $name: $*" >&2
  exit 1
}

result=0
CONTROL_415=$name cargo --locked xtask package-ctrl-c 2>&1 | tee "$said" || result=$?

# The command's own red lines, and not the error at its end, which repeats them. grep gives 1 where there is none.
found=0
grep -F ': RED: ' "$said" > "$red" || found=$?
[ "$found" -le 1 ] || refuse "its red lines could not be read"
echo "control-415: $name: the command ended with $result, and its red lines are:"
cat "$red"

if grep -q -F -- 'after its console was closed, this was left of it' "$red"; then
  refuse "something of its start was left, or that is not known"
fi
case $how in
  green)
    [ "$result" -eq 0 ] || refuse "it had to go well"
    [ ! -s "$red" ] || refuse "it passed, with a red line"
    grep -q -F -- ': nothing was red' "$said" || refuse "it passed, and did not say that a start was made"
    ;;
  red)
    [ "$result" -ne 0 ] || refuse "the command passed, so nothing noticed what was taken out"
    grep -q -F -- "$words" "$red" || refuse "it is not red by the words that were predicted"
    if [ -n "$never" ] && grep -q -F -- "$never" "$red"; then
      refuse "it is red by words that must not be there: $never"
    fi
    if [ -n "$also" ]; then
      grep -q -F -- "$also" "$said" || refuse "it did not say: $also"
    fi
    ;;
  look)
    grep -q -F -- ': begins: ' "$said" || refuse "no start was made"
    echo "control-415: $name: a look, which decides nothing"
    exit 0
    ;;
  *) refuse "$how is no way to judge a start" ;;
esac
echo "control-415: $name: as predicted"
