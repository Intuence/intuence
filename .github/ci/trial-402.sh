#!/usr/bin/env bash
# TRIAL of TASKS items 402 and 404, on a control branch only, never merged. It builds the package of each of two commits
# and starts them in turns, one start of the first, one of the second, and so on, on the machine that `package-test`
# makes for its start with one processor: the package's own, without the test disk and without the IOMMU.
#
# What it prints of each start is what the evaluation reads: "trial: start N of the first commit" or "of the second
# commit", and then the kernel's own lines on its timer and on the preemption window, good or not. It judges nothing.
# A start is ended once the kernel begins the check after the window, once it has refused to go on, or after 300 s.
#
# It ends after MINUTES, never within a pair, or once it has twelve slow starts of each commit that count. A start is
# slow if the last run of its timer check took 1,000 ms or more. It counts if it has the line that the evaluation takes
# its ratio from: CPU 0's, with both workers' times by the scheduler's account. Slow starts that don't count, because
# the kernel refused its timer or a worker had ended, are counted and named apart. No number of that line is looked at.
# usage: trial-402.sh FIRST SECOND MINUTES FOLDER, from the checkout's root. Exit 1: a start said nothing of its timer.
#        trial-402.sh --read RECORD: what it reads in one record, the milliseconds and whether the start counts.
set -euo pipefail

# timer_ms RECORD: how long the last run of the timer check took, in milliseconds, or nothing. Where the check passes on
# an earlier run, the kernel says first what the last one took, and then prints the earlier one's own line, which isn't
# the last run's.
timer_ms() {
  LC_ALL=C awk '
    function number(before, after) {
      if (!match($0, before "[0-9]+" after)) return ""
      return substr($0, RSTART + length(before), RLENGTH - length(before) - length(after))
    }
    /^intuence-kernel: APIC timer: run [0-9]+ of [0-9]+ took [0-9]+ / {
      took = number(" in ", " ms")
      if (/: passed on run [0-9]+, /) { ms = took; earlier = 1 }
      next
    }
    /^intuence-kernel: APIC timer: started again after run [0-9]+ of [0-9]+: no new interrupt in / { ms = took; next }
    /^intuence-kernel: APIC timer: [0-9]+ interrupts at 100 Hz in [0-9]+ ms/ {
      if (!earlier) ms = number(" in ", " ms")
      earlier = 0
      next
    }
    /^intuence-kernel: [0-9]+ ticks in [0-9]+ us, not [0-9]+ in / { ms = int(number(" in ", " us") / 1000) }
    END { if (ms != "") print ms }
  ' "$1"
}

# counts RECORD: whether it has the line that the evaluation takes its ratio from.
counts() {
  LC_ALL=C grep -q -E "^intuence-kernel: scheduler: CPU 0's window: [0-9]+ ticks?, the longest gap [0-9]+ ms; by the scheduler's account the boot flow had [0-9]+ turns? in [0-9]+ ms, worker 0 [0-9]+ in [0-9]+ ms, worker 1 [0-9]+ in [0-9]+ ms\$" "$1"
}

if [ "$1" = --read ]; then
  if counts "$2"; then said='it counts'; else said="it doesn't count"; fi
  echo "last run of the timer check: $(timer_ms "$2") ms; $said"
  exit 0
fi

first=$1
second=$2
minutes=$3
work=$4
limit=300
wanted=12
slow_ms=1000
began=$SECONDS
here=$(git rev-parse HEAD)
silent=0
slow_first=0
slow_second=0
apart_first=0
apart_second=0

code=
for folder in "$(dirname "$(command -v qemu-system-x86_64)")/../share/qemu" /opt/homebrew/share/qemu /usr/local/share/qemu; do
  if [ -z "$code" ] && [ -f "$folder/edk2-x86_64-code.fd" ]; then code=$folder/edk2-x86_64-code.fd; fi
done
if [ -z "$code" ]; then
  echo "::error::no edk2-x86_64-code.fd beside QEMU" >&2
  exit 1
fi
mkdir "$work"

# package NAME COMMIT: that commit's package, unpacked into $work/NAME.
package() {
  local zip
  git checkout -q --detach "$2"
  cargo --locked xtask package > "$work/$1-package.txt" 2>&1 || { tail -n 40 "$work/$1-package.txt"; exit 1; }
  zip=$(sed -n 's/^xtask: package: \(.*[.]zip\) ([0-9]* bytes)$/\1/p' "$work/$1-package.txt")
  if [ ! -s "$zip" ]; then
    echo "::error::xtask did not say where the package of $2 is" >&2
    exit 1
  fi
  mkdir "$work/$1-zip"
  unzip -q "$zip" -d "$work/$1-zip"
  mv "$work/$1-zip"/* "$work/$1"
  echo "trial: the $1 commit is $2, $(git log -1 --format=%s "$2")"
  sed -n 's/^xtask: package: SHA-256 /trial: its package has SHA-256 /p' "$work/$1-package.txt"
}

# plain FILE: the record without the console's line ends and without what is no ASCII letter.
plain() { LC_ALL=C tr -d '\r' < "$1" | LC_ALL=C tr -c '\n\40-\176' '?'; }

# start NUMBER NAME: one start of that commit's package.
start() {
  local at="$work/start-$1" from=$SECONDS pid why='its limit' ms
  mkdir -p "$at/run"
  cp -R "$work/$2/boot" "$work/$2/net" "$at/"
  cp "$work/$2/firmware-variables/528k.fd" "$at/run/firmware-variables.fd"
  chmod -R u+w "$at"
  : > "$at/record.txt"
  (
    cd "$at"
    exec qemu-system-x86_64 -machine q35,i8042=off -cpu max -nodefaults -no-user-config -no-reboot \
      -name "TASKS 402" -m 512M -smp 1 \
      -drive if=pflash,format=raw,readonly=on,file="$code" \
      -drive if=pflash,format=raw,file=run/firmware-variables.fd \
      -netdev user,id=net0,restrict=on,tftp=net \
      -device virtio-net-pci,netdev=net0,mac=52:54:00:aa:bb:cc,disable-legacy=on,iommu_platform=on \
      -drive if=none,id=boot,format=raw,readonly=on,file=fat:boot \
      -device virtio-blk-pci,drive=boot,disable-legacy=on,bootindex=0 \
      -vga std -device virtio-tablet-pci,disable-legacy=on \
      -display none -monitor none -serial file:record.txt
  ) > "$at/said.txt" 2>&1 < /dev/null &
  pid=$!
  while [ $((SECONDS - from)) -lt $limit ]; do
    sleep 1
    if ! kill -0 "$pid" 2> /dev/null; then why='QEMU itself'; break; fi
    if LC_ALL=C grep -a -q 'begins: scheduler weights' "$at/record.txt"; then why='the next check'; break; fi
    if LC_ALL=C grep -a -q 'boot refused: ' "$at/record.txt"; then why='a refusal'; sleep 1; break; fi
  done
  kill -TERM "$pid" 2> /dev/null || true
  wait "$pid" 2> /dev/null || true
  plain "$at/record.txt" > "$at/plain.txt"
  echo "trial: start $1 of the $2 commit"
  LC_ALL=C grep -E '^intuence-kernel: (APIC timer: |[0-9]+ ticks in |scheduler: (window of |CPU 0|windows: )|boot refused: )' "$at/plain.txt" | cut -c1-1000 || true
  echo "trial: start $1 ended by $why after $((SECONDS - from)) s, $((SECONDS - began)) s after the job's script began"
  ms=$(timer_ms "$at/plain.txt")
  if [ -z "$ms" ]; then
    silent=$((silent + 1))
    echo "trial: start $1 said nothing of its timer; QEMU said: $(head -n 3 "$at/said.txt" | tr '\n' ' ' | cut -c1-300)"
  elif [ "$ms" -lt $slow_ms ]; then
    echo "trial: start $1 is not slow: $ms ms"
  elif counts "$at/plain.txt"; then
    echo "trial: start $1 is slow and counts: $ms ms"
    if [ "$2" = first ]; then slow_first=$((slow_first + 1)); else slow_second=$((slow_second + 1)); fi
  else
    echo "trial: start $1 is slow and doesn't count, without the line of both workers' times: $ms ms"
    if [ "$2" = first ]; then apart_first=$((apart_first + 1)); else apart_second=$((apart_second + 1)); fi
  fi
  # The machine's own files go, the record stays.
  rm -r "$at/boot" "$at/net" "$at/run"
}

qemu-system-x86_64 --version | sed -n 1p
package first "$first"
package second "$second"
git checkout -q --detach "$here"
echo "trial: both packages were ready after $((SECONDS - began)) s"
from=$SECONDS
number=0
while [ $((SECONDS - from)) -lt $((minutes * 60)) ]; do
  if [ $slow_first -ge $wanted ] && [ $slow_second -ge $wanted ]; then break; fi
  number=$((number + 1))
  start $number first
  number=$((number + 1))
  start $number second
done
echo "trial: $number starts in $((SECONDS - from)) s; slow, and they count: $slow_first of the first commit, $slow_second of the second"
echo "trial: slow, and they don't count: $apart_first of the first commit, $apart_second of the second; $silent starts said nothing of their timer"
[ $silent -eq 0 ]
