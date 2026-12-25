#!/usr/bin/env bash
set -euo pipefail

# Install cc65 (ca65/ld65) and xvfb
if ! command -v ca65 >/dev/null 2>&1 || ! command -v ld65 >/dev/null 2>&1; then
  sudo apt-get update -qq
  sudo apt-get install -y cc65 xvfb
fi

# Optionally download Mesen 2.1.1 (Linux x64) into ~/tools/mesen with SHA-256 verification
MESEN_DIR="${HOME}/tools/mesen"
MESEN_SHA256="7a9947575cc198209f743fef83fb2b702b786ea705506bdf3f2aea01ab7c1ce9"
if [[ ! -x "${MESEN_DIR}/Mesen" ]]; then
  mkdir -p "${MESEN_DIR}"
  TMP_ZIP="$(mktemp --suffix=.zip)"
  trap 'rm -f "${TMP_ZIP:-}"' EXIT
  curl -fsSL -o "${TMP_ZIP}" \
    "https://github.com/SourMesen/Mesen2/releases/download/2.1.1/Mesen_2.1.1_Linux_x64.zip"
  echo "${MESEN_SHA256}  ${TMP_ZIP}" | sha256sum -c -
  unzip -o -q "${TMP_ZIP}" -d "${MESEN_DIR}"
  chmod +x "${MESEN_DIR}/Mesen"
fi

# Note: nes-forge passes an isolated temporary XDG_CONFIG_HOME to Mesen 2 automatically.
echo "ca65:  $(ca65 --version 2>&1 | head -1)"
echo "mesen: ${MESEN_DIR}/Mesen"
