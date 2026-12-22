#!/usr/bin/env bash
# Runs one command of QEMU's build with no way to a network (SF-49; TASKS item 379). QEMU's configure can fetch a second
# source by itself, which no digest of ours covers. `--disable-download` tells it not to, and this makes sure of it.
#
# Usage:
#   bash .github/ci/qemu-no-network.sh run COMMAND [ARGUMENT...]   runs the command in the cut, in this folder
#   bash .github/ci/qemu-no-network.sh check                       the check alone, where it is called
#
# The cut is a network namespace of its own, with nothing in it. The command runs as the same user, without the runner's
# further groups, since one such as Docker's could reach a service that still has the network. It can't gain rights, so
# `sudo` is refused. Its home folder is new and empty, so no older download in a cache can help. Its PATH is Ubuntu's own
# folders alone, so a program that the runner's image keeps in /usr/local is not used.
#
# Each time, inside and before the command, the check asks four things, and stops if one is not so: lo is the only
# network interface, sudo is refused, the user's own group is the only one, and the user may not write to the socket of
# a container service, Docker's or Podman's. It looks at all four before it stops.
#
# Its limit: any other service of the runner's whose socket file this user may open is not cut off, the user's own
# service manager among them where the image runs one.
set -euo pipefail

readonly BUILD_PATH=/usr/bin:/bin:/usr/sbin:/sbin

refuse() {
  echo "::error::qemu-no-network: $*" >&2
  exit 1
}

check() {
  local interfaces socket wrong=0
  interfaces=$(awk -F: 'NR > 2 { gsub(/ /, "", $1); print $1 }' /proc/net/dev | LC_ALL=C sort | tr '\n' ' ')
  if [[ $interfaces != "lo " ]]; then
    echo "qemu-no-network: not cut off: the network interfaces are ${interfaces% }, and not lo alone" >&2
    wrong=1
  fi
  if sudo -n true 2> /dev/null; then
    echo "qemu-no-network: not cut off: sudo works" >&2
    wrong=1
  fi
  # By number, since a name could stand for two groups.
  if [[ $(id -G) != "$(id -g)" ]]; then
    echo "qemu-no-network: not cut off: the groups are $(id -Gn), and not $(id -gn) alone" >&2
    wrong=1
  fi
  # Who may write to a service's socket may ask it for a container, which has the network. The third is the user's own.
  for socket in /run/docker.sock /run/podman/podman.sock "/run/user/$(id -u)/podman/podman.sock"; do
    if [[ -w $socket ]]; then
      echo "qemu-no-network: not cut off: this user may write to $socket" >&2
      wrong=1
    fi
  done
  [[ $wrong == 0 ]] || refuse "the build does not run where a network could be reached"
  echo "qemu-no-network: lo is the only interface, sudo is refused, $(id -gn) is the only group, and no container service's socket is open to this user"
}

case ${1:-} in
  check)
    [[ $# == 1 ]] || refuse "\`check\` takes nothing more"
    check
    ;;
  inside)
    shift
    check
    exec "$@"
    ;;
  run)
    shift
    [[ $# -ge 1 ]] || refuse "\`run\` takes a command"
    [[ -n ${RUNNER_TEMP:-} ]] || refuse "RUNNER_TEMP is not set: this script is CI's"
    home=$(mktemp -d "$RUNNER_TEMP/qemu-empty-home.XXXXXX")
    exec sudo unshare --net -- setpriv --reuid="$(id -u)" --regid="$(id -g)" --clear-groups --no-new-privs \
      env -i HOME="$home" PATH="$BUILD_PATH" LANG=C.UTF-8 \
      bash "$(readlink -f "${BASH_SOURCE[0]}")" inside "$@"
    ;;
  *) refuse "'${1:-}' is neither \`run\` nor \`check\`" ;;
esac
