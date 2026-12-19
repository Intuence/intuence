#!/usr/bin/env bash
# TASKS item 389's CONTROL, on a control branch only, never merged: one arm of three. It unpacks the package that
# `cargo xtask package` made into a folder of its own and starts it once, as a tester would, with the start file's
# own options --headless and --software (QEMU's software processor, as in the start on the development Mac that did
# not end), with the QEMU in the folder it is given, for at most 600 s.
#
#   control-389-arm.sh ARM QEMU_FOLDER [force]
#
# With `force`, the unpacked copy's start.sh has its template's test set aside, exactly as package-test does
# (`without_template`): its line `if [ ! -r "$variables" ]; then` becomes `if :; then`. Nothing else is changed,
# and no file of the package in the repository is.
#
# Then it says how the start ended (by itself, with start.sh's exit, or at the limit) and what it left: which store
# the start file copied, the serial record's line count, its first 5 lines and its last 20, run/qemu-said.txt's
# line count and words, and the start file's own last 10 lines. Every line it prints has its terminal codes taken out
# and passes a mask for a home folder's name. It fails only if it could not start the arm: how the start ended is
# what it reports, not a failure of its own.
set -euo pipefail

arm=$1
folder=$2
force=${3:-}
limit=600

mask() {
  LC_ALL=C sed -E 's/\x1b\[[0-9;=?]*[A-Za-z]//g; s#/Users/[^/[:space:]]+#/Users/<name>#g; s#/home/[^/[:space:]]+#/home/<name>#g' |
    LC_ALL=C tr -d '\000-\010\013\014\016-\037\177'
}
say() { printf '%s\n' "$@" | mask | tee -a "$GITHUB_STEP_SUMMARY"; }

zips=(target/package/*.zip)
[ ${#zips[@]} = 1 ] && [ -f "${zips[0]}" ] || { echo "::error::not exactly one package in target/package" >&2; exit 1; }
if pgrep -x qemu-system-x86_64 >/dev/null; then
  echo "::error::a QEMU is already running before arm $arm" >&2
  exit 1
fi

here=$RUNNER_TEMP/arm-$arm
mkdir "$here"
unzip -q "${zips[0]}" -d "$here"
packages=("$here"/*/)
[ ${#packages[@]} = 1 ] || { echo "::error::the ZIP did not hold one folder" >&2; exit 1; }
package=${packages[0]%/}

if [ "$force" = force ]; then
  line='if [ ! -r "$variables" ]; then'
  [ "$(grep -c -x -F -- "$line" "$package/start.sh")" = 1 ] ||
    { echo "::error::arm $arm: the line to set aside is not in start.sh exactly once" >&2; exit 1; }
  awk -v a="$line" '$0 == a { print "if :; then"; next } { print }' "$package/start.sh" >"$package/start.sh.new"
  mv "$package/start.sh.new" "$package/start.sh"
  [ "$(grep -c -x -F 'if :; then' "$package/start.sh")" = 1 ] ||
    { echo "::error::arm $arm: the template's test was not set aside" >&2; exit 1; }
fi

qemu=$folder/bin/qemu-system-x86_64
share=$folder/share/qemu
say "" "== Arm $arm ($(date -u +%FT%TZ)): $("$qemu" --version | sed -n 1p)" \
  "  its code file edk2-x86_64-code.fd: $(wc -c < "$share/edk2-x86_64-code.fd") bytes" \
  "  its template edk2-i386-vars.fd: $([ -e "$share/edk2-i386-vars.fd" ] && echo "$(wc -c < "$share/edk2-i386-vars.fd") bytes" || echo absent)" \
  "  start.sh's template test: $([ "$force" = force ] && echo 'set aside, as package-test does' || echo 'as packaged')"

started=$(date +%s)
set +e
(cd "$package" && PATH="$folder/bin:$PATH" timeout -k 15 "$limit" sh start.sh --headless --software \
  </dev/null >"$here/start-file.txt" 2>&1)
rc=$?
set -e
took=$(($(date +%s) - started))
pkill -x qemu-system-x86_64 && sleep 2 || true

case $rc in
  124 | 137) how="it did not end by itself: stopped at the ${limit} s limit (timeout's exit $rc), after $took s" ;;
  *) how="it ended by itself after $took s, start.sh's exit $rc" ;;
esac
say "  $how" \
  "  run/firmware-variables-from.txt: $(cat "$package/run/firmware-variables-from.txt" 2>/dev/null || echo absent)"

record=$package/intuence-log.txt
if [ -e "$record" ]; then
  say "  the serial record: $(wc -c < "$record") bytes, $(wc -l < "$record") lines; its first 5:"
  head -n 5 "$record" | mask | sed 's/^/    | /' | tee -a "$GITHUB_STEP_SUMMARY"
  say "  its last 20:"
  tail -n 20 "$record" | mask | sed 's/^/    | /' | tee -a "$GITHUB_STEP_SUMMARY"
else
  say "  the serial record: absent"
fi

said=$package/run/qemu-said.txt
if [ -e "$said" ]; then
  say "  run/qemu-said.txt: $(wc -c < "$said") bytes, $(wc -l < "$said") lines:"
  mask <"$said" | sed 's/^/    | /' | tee -a "$GITHUB_STEP_SUMMARY"
else
  say "  run/qemu-said.txt: absent"
fi

say "  the start file's own last 10 lines:"
tail -n 10 "$here/start-file.txt" | mask | sed 's/^/    | /' | tee -a "$GITHUB_STEP_SUMMARY"
