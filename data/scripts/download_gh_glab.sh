#! /usr/bin/env bash

# cSpell: ignore gh glab tlsv1.3

set -eE -u -o pipefail
shopt -s inherit_errexit

if [[ ${EUID} -eq 0 ]]; then
  echo "ERROR This script should run without superuser privileges" >&2
  exit 1
fi

function download() {
  local download_uri=${1:?download URI required}

  if command -v curl &>/dev/null; then
    curl \
      --proto '=https' \
      --tlsv1.3 \
      --silent \
      --show-error \
      --fail \
      --location \
      --connect-timeout 30 \
      --max-time 300 \
      "${download_uri}"
  elif command -v wget &>/dev/null; then
    wget \
      --https-only \
      --secure-protocol=PFS \
      --output-document=- \
      "${download_uri}"
  else
    echo "ERROR Neither " >&2
  fi
}

# Install GitHub's CLI `gh`
#
# > https://cli.github.com/
function download_gh() {
  local version='2.108.0' basename
  basename="gh_${version}_linux_$(dpkg --print-architecture)"

  echo "INFO  Downloading GitHub CLI 'gh' version ${version}"
  download "https://github.com/cli/cli/releases/download/v${version}/${basename}.tar.gz" \
    | tar zx --strip-components 2 --directory="${UNPACK_DIR}" "${basename}/bin/gh"
}

# Install GitLab's CLI `glab`
#
# > https://gitlab.com/gitlab-org/cli
function download_glab() {
  local version='1.140.0' basename
  basename="glab_${version}_linux_$(dpkg --print-architecture)"

  echo "INFO  Downloading GitLab CLI 'glab' version ${version}"
  download "https://gitlab.com/gitlab-org/cli/-/releases/v${version}/downloads/${basename}.tar.gz" \
    | tar zx --strip-components=1 --directory="${UNPACK_DIR}" bin/glab
}

UNPACK_DIR="${HOME}/.local/bin"
mkdir -p "${UNPACK_DIR}"

download_gh
download_glab
