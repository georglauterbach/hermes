#! /usr/bin/env bash

# cSpell: ignore gh glab redir tlsv1.3

set -eE -u -o pipefail
shopt -s inherit_errexit

if [[ ${EUID} -eq 0 ]]; then
  echo "ERROR This script should run without superuser privileges" >&2
  exit 1
fi

function download() {
  local download_uri=${1:?download URI required}

  if command -v wget &>/dev/null; then
    wget \
      --https-only \
      --execute use_proxy=on \
      --execute http_proxy=http://127.0.0.1:1 \
      --secure-protocol=TLSv1_3 \
      --no-cookies \
      --quiet \
      --output-document=- \
      "${download_uri}"
  elif command -v curl &>/dev/null; then
    curl \
      --proto '=https' \
      --proto-redir '=https' \
      --tlsv1.3 \
      --silent \
      --show-error \
      --location \
      --connect-timeout 30 \
      --fail \
      --max-time 300 \
      "${download_uri}"
  else
    echo "ERROR Neither 'wget' nor 'curl' is available" >&2
    return 1
  fi
}

# Download the archive `${1}` and extract the file `${2}` into `${UNPACK_DIR}`
#
# `${3}` is the expected SHA-256 checksum of the archive
function install_from_archive() {
  local archive="${TEMPORARY_DIR}/archive.tar.gz"

  download "${1:?download URI required}" >"${archive}"
  sha256sum --check --quiet <<< "${3:?checksum required}  ${archive}"
  tar --extract --gzip --file="${archive}" --directory="${TEMPORARY_DIR}" "${2:?file required}"
  install --mode=755 "${TEMPORARY_DIR}/${2}" "${UNPACK_DIR}/"
}

# Install GitHub's CLI `gh`
#
# > https://cli.github.com/
function download_gh() {
  local version='2.108.0' basename checksum
  basename="gh_${version}_linux_${ARCHITECTURE}"

  case "${ARCHITECTURE}" in
    ( amd64 ) checksum='09e70fd99387e52be0194131aafbac111d3404970ccc0a936f77654bba5f691e' ;;
    ( arm64 ) checksum='46bb1b078dc84ce817b6a14dc1eeb3e1d7c7e6c16f61a84b73ed8a2f4466df02' ;;
    ( * ) echo "ERROR No checksum for architecture '${ARCHITECTURE}'" >&2 ; return 1 ;;
  esac

  echo "INFO  Downloading GitHub CLI 'gh' version ${version}"
  install_from_archive \
    "https://github.com/cli/cli/releases/download/v${version}/${basename}.tar.gz" \
    "${basename}/bin/gh" "${checksum}"

  echo "INFO  Creating Bash completions for 'gh'"
  "${UNPACK_DIR}/gh" completion --shell bash >"${COMPLETIONS_DIR}/gh.bash"
}

# Install GitLab's CLI `glab`
#
# > https://gitlab.com/gitlab-org/cli
function download_glab() {
  local version='1.140.0' basename checksum
  basename="glab_${version}_linux_${ARCHITECTURE}"

  case "${ARCHITECTURE}" in
    ( amd64 ) checksum='122d79b077a23cebe169e9fc529b2fb94dcb7591babf9dfd6ece0ef32ef12b3c' ;;
    ( arm64 ) checksum='1ba946e3599f9a32ffde4726c11aa9a24e7640ae80c6933a03e754e5600767b5' ;;
    ( * ) echo "ERROR No checksum for architecture '${ARCHITECTURE}'" >&2 ; return 1 ;;
  esac

  echo "INFO  Downloading GitLab CLI 'glab' version ${version}"
  install_from_archive \
    "https://gitlab.com/gitlab-org/cli/-/releases/v${version}/downloads/${basename}.tar.gz" \
    bin/glab "${checksum}"

  echo "INFO  Creating Bash completions for 'glab'"
  "${UNPACK_DIR}/glab" completion --shell bash >"${COMPLETIONS_DIR}/glab.bash"
}

ARCHITECTURE=$(dpkg --print-architecture)
UNPACK_DIR="${HOME}/.local/bin"
mkdir -p "${UNPACK_DIR}"

TEMPORARY_DIR=$(mktemp --directory)
trap 'rm --recursive --force -- "${TEMPORARY_DIR:?}"' EXIT

COMPLETIONS_DIR="${XDG_DATA_HOME:-"${HOME}/.local/share"}/bash-completion/completions"
readonly COMPLETIONS_DIR
mkdir -p "${COMPLETIONS_DIR}"

download_gh
download_glab
