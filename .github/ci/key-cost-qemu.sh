#!/bin/sh
# Stands under the name qemu-system-x86_64 first in PATH, in front of the real one ($REAL_QEMU), for key-cost.py alone.
# It gives the real QEMU the same words but for two:
#   -display ANY   becomes  -display none, so that no window opens
#   -monitor none  gets     -qmp unix:$QMP_SOCKET,server=on,wait=off  beside it, to press keys and to look
# "-display help" gets the real answer. Where that names no window, "gtk" is added: the QEMU that the boot tests are
# pinned to is built without one, and the start file ends there otherwise. The window is taken away in any case.
# It becomes QEMU by exec, so the start file's number for it stays right.
if [ $# -eq 2 ] && [ "$1 $2" = "-display help" ]; then
    shown=$("$REAL_QEMU" -display help)
    printf '%s\n' "$shown"
    printf '%s\n' "$shown" | grep -q -x -e cocoa -e gtk -e sdl || echo gtk
    exit 0
fi
if [ $# -le 2 ]; then exec "$REAL_QEMU" "$@"; fi
left=$#
while [ "$left" -gt 0 ]; do
    word=$1
    shift
    left=$((left - 1))
    case $word in
    -display)
        shift
        left=$((left - 1))
        set -- "$@" -display none
        ;;
    -monitor)
        shift
        left=$((left - 1))
        set -- "$@" -monitor none -qmp "unix:$QMP_SOCKET,server=on,wait=off"
        ;;
    *) set -- "$@" "$word" ;;
    esac
done
exec "$REAL_QEMU" "$@"
