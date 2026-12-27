#! /usr/bin/env bash

set -eE -u -o pipefail
shopt -s inherit_errexit

if [[ ${EUID} -ne 0 ]]; then
  echo "ERROR This script needs to run with superuser privileges" >&2
  exit 1
fi

function purge_old_config_files() {
  local UNNECESSARY_CONFIG_FILES
  readarray -t UNNECESSARY_CONFIG_FILES < <(dpkg -l | awk '/^rc/{print $2}')

  if [[ -v UNNECESSARY_CONFIG_FILES ]] && [[ ${#UNNECESSARY_CONFIG_FILES} -gt 0 ]]; then
    dpkg --purge "${UNNECESSARY_CONFIG_FILES[@]}"
  fi
}

# Print all packages whose name contains `${1}` and that are older than the
# version `${2}`. If no package has this version, we cannot tell which packages
# are older, so we print nothing instead of everything.
function packages_older_than() {
  local PACKAGES
  PACKAGES=$(dpkg --list | awk -v NAME="${1}" 'index($2, NAME) {print $2}' | sort -V)

  if [[ ${PACKAGES} != *"${2}"* ]]; then
    echo "WARN  No '${1}' package for version '${2}' found - not purging any of them" >&2
    return 0
  fi

  sed -n "/${2}/q;p" <<< "${PACKAGES}"
}

function purge_old_kernels() {
  local CURRENT_KERNEL_VERSION OLD_LINUX_IMAGES OLD_LINUX_HEADERS

  CURRENT_KERNEL_VERSION=$(uname -r | sed -E "s/([0-9.-]*)-([^0-9]+)/\1/")
  readarray -t OLD_LINUX_IMAGES  < <(packages_older_than linux-image "$(uname -r)")
  readarray -t OLD_LINUX_HEADERS < <(packages_older_than linux-headers "${CURRENT_KERNEL_VERSION}")

  apt-get --yes purge "${OLD_LINUX_IMAGES[@]}" "${OLD_LINUX_HEADERS[@]}"
  apt-get --yes autoremove --purge
}

purge_old_config_files
purge_old_kernels
purge_old_config_files
