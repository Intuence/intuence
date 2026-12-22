#!/usr/bin/env bash
# CONTROL of TASKS item 394, on a control branch only, never merged. Sorts each start of the package that passed into
# one of three, from what `cargo xtask package-test` printed of its record (the Founder session's words of 2026-12-22,
# under owner item 440, and the coordinating session's):
#   the rule was used    a line that only item 394 prints: the timer passed on an earlier run, or was measured again
#                        because a good run stood for a wrong one, or the weights were not measured;
#   it was not needed    none of those, and a line that shows the sign of a slow host: a timer run disturbed or late
#                        (item 266's rule, on main already), or a scheduling window that stalled and was run again;
#   the sign never seen  neither, and the start's timer, weights and window lines are all there.
# A start that passed without one of the three kinds of line is an error, named, and never "never seen". So is a file
# that is missing or empty or has no start that passed, and a number sorted that is not the number that passed.
# A start that must finish and that package-test refused is said to be refused, and is not sorted: package-test's own
# step fails for it. A start that must end early has a line of its own in package-test ("starting the package: ...")
# and is only counted.
# usage: control-394.sh FILE
set -euo pipefail

if [ ! -s "$1" ]; then
  echo "ERROR: $1 is missing or empty"
  exit 1
fi
LC_ALL=C awk '
  function sort_it() {
    if (!started) return
    if (!finished) {
      if (plain) { refused++; printf "start %d: refused by package-test, not sorted (%s)\n", n, title } else early++
      return
    }
    if (!timer || !weights || !window) {
      printf "ERROR: start %d passed, and its record has no %s%s%sline (%s)\n", n, timer ? "" : "timer ", weights ? "" : "weights ", window ? "" : "window ", title
      return
    }
    sorted++
    if (used != "") { rule++; printf "start %d: the rule was used (%s)\n%s\n", n, title, used }
    else if (sign != "") { unneeded++; printf "start %d: the rule was not needed, and the host showed that it was slow (%s)\n%s\n", n, title, sign }
    else { never++; printf "start %d: the host never showed that it was slow (%s)\n", n, title }
  }
  /^xtask: package-test: starting the package/ {
    sort_it()
    started = 1; n++
    title = substr($0, length("xtask: package-test: ") + 1)
    plain = (title !~ /^starting the package: /)
    finished = timer = weights = window = 0
    used = sign = ""
    next
  }
  /^xtask: package-test: it finished in / { finished = 1; passed++ }
  /intuence-kernel: APIC timer: / { timer = 1 }
  /intuence-kernel: scheduler: weights/ { weights = 1 }
  /intuence-kernel: scheduler: window of / { window = 1 }
  /passed on run [1-4], / || /took [0-9]+ of 50 interrupts in .*late under a hypervisor, measured again/ || /scheduler weights not measured/ {
    if (used == "") used = $0
  }
  /APIC timer: run [1-4] of 4 disturbed [(]/ || /late under a hypervisor/ || /stalled, run again/ {
    if (sign == "") sign = $0
  }
  END {
    sort_it()
    printf "%d start(s) passed and %d were sorted: the rule was used in %d, not needed in %d, the sign never seen in %d. Refused: %d. Meant to end early: %d.\n", passed, sorted, rule, unneeded, never, refused, early
    if (!passed) print "ERROR: no start passed"
    if (passed != sorted) print "ERROR: not every start that passed was sorted"
    exit (!passed || passed != sorted) ? 1 : 0
  }
' "$1"
