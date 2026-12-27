#! /usr/bin/env bash

set -eE -u -o pipefail
shopt -s inherit_errexit

if [[ ${EUID} -ne 0 ]]; then
  echo "ERROR This script needs to run with superuser privileges" >&2
  exit 1
fi

if command -v snap &>/dev/null; then
  echo "Purging 'snapd'"

  killall snap &>/dev/null || :

  PREVIOUS=
  until INSTALLED=$(snap list 2>&1 || :); [[ ${INSTALLED} == 'No snaps'*'installed'* ]]; do
    if [[ ${INSTALLED} == "${PREVIOUS}" ]]; then
      echo "ERROR Could not remove all snaps: ${INSTALLED}" >&2
      exit 1
    fi
    PREVIOUS=${INSTALLED}

    while read -r SNAP _; do
      snap remove --purge "${SNAP}" &>/dev/null || :
    done < <(tail -n +2 <<< "${INSTALLED}")
  done

  systemctl stop snapd.service snapd.socket
  apt-get -qq purge snapd gnome-software-plugin-snap
  apt-mark -qq hold snapd
  rm -rf /var/cache/snapd/ "${HOME}/snapd" "${HOME}/snap"

  echo "Finished purging 'snapd'"
fi
