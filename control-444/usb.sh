#!/usr/bin/env bash
# TASKS item 444, on a control branch only, never merged: one step of the look at QEMU's current pointing device, for GitHub's
# Ubuntu and Windows. `.github/workflows/control-444-usb.yml` calls it.
#
# usage, from the checkout's top: bash control-444/usb.sh names | package | look [kvm]
#   names    QEMU's version, and whether its list of devices names the four that the look needs. It ends with 0 either way:
#            what a missing name does to a start is for the look to show
#   package  builds the package, unpacks it into $RUNNER_TEMP/usb, and lets its own start file start it once without a window
#   look     usb-look.py with this system's QEMU and the firmware's files that this start has taken. It ends as the look does
set -euo pipefail

qemu=$(command -v qemu-system-x86_64 || echo '/c/Program Files/qemu/qemu-system-x86_64.exe')
work=$RUNNER_TEMP/usb
if [[ $RUNNER_OS == Windows ]]; then
  work=$(cygpath -u "$RUNNER_TEMP")/usb
fi
python=python3
if [[ $RUNNER_OS == Windows ]]; then
  python=python
fi

names() {
  "$qemu" --version | sed -n 1p
  local said name
  said=$("$qemu" -device help)
  for name in i8042 qemu-xhci usb-tablet virtio-tablet-pci; do
    if grep -q -F "name \"$name\"" <<<"$said"; then
      echo "names it: $name"
    else
      echo "::warning::this QEMU's list of devices does not name $name"
    fi
  done
  # The list is one thing, a machine that is made with it another. No firmware and no disk: it is asked to end at once.
  local status=0
  # On Windows a first letter that comes too early is lost, so the word comes after a wait, and twice.
  { sleep 3 && echo && echo quit && sleep 2 && echo quit; } | /usr/bin/timeout 60 "$qemu" -nodefaults -no-user-config -machine q35,i8042=off -display none -monitor stdio \
    -device qemu-xhci,id=usb -device usb-tablet,bus=usb.0 -device i8042 || status=${PIPESTATUS[1]}
  echo "a machine with the three devices, told to end at once: ended with $status"
}

package() {
  cargo --locked xtask package
  local zips=(target/package/*.zip)
  [[ ${#zips[@]} == 1 && -f ${zips[0]} ]] || { echo "::error::not one package: ${zips[*]}"; exit 1; }
  mkdir "$work"
  # GitHub's Windows has no `unzip`, and both have Python.
  "$python" -I -m zipfile -e "${zips[0]}" "$work"
  local folders=("$work"/*/)
  [[ ${#folders[@]} == 1 ]] || { echo "::error::not one folder: ${folders[*]}"; exit 1; }
  mv "${folders[0]}" "$work/package"
  cd "$work/package"
  local status=0
  if [[ $RUNNER_OS == Windows ]]; then
    cmd.exe //d //c '.\start.cmd --headless' </dev/null || status=$?
  else
    sh start.sh --headless </dev/null || status=$?
  fi
  echo "the package's own start ended with $status"
  [[ -s run/firmware-code.fd && -s run/firmware-variables-from.txt ]] || { echo "::error::it has copied no firmware"; exit 1; }
}

look() {
  local from own="QEMU's own template, " variables
  from=$(tr -d '\r' <"$work/package/run/firmware-variables-from.txt")
  if [[ $from == "$own"* ]]; then
    variables=/usr/share/OVMF/${from#"$own"}
  else
    variables=$work/package/$from
  fi
  echo "the firmware's settings: $from"
  "$python" --version
  "$python" -I control-444/usb-look.py "$qemu" "$work/package/run/firmware-code.fd" "$variables" "$work/package" "$work/found" "$@" && return
  local status=$? record
  for record in "$work"/found/*.record.txt; do
    [[ -f $record ]] || continue
    echo "the last lines of ${record##*/}:"
    tail -n 15 "$record"
  done
  return "$status"
}

case ${1:-} in
names) names ;;
package) package ;;
look) shift && look "$@" ;;
*) echo "usage: usb.sh names | package | look [kvm]" >&2 && exit 1 ;;
esac
