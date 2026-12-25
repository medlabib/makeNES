#!/usr/bin/env bash
set -euo pipefail

# Install cc65 (ca65/ld65) and xvfb
if ! command -v ca65 >/dev/null 2>&1 || ! command -v ld65 >/dev/null 2>&1; then
  sudo apt-get update -qq
  sudo apt-get install -y cc65 xvfb
fi

# Optionally download Mesen 2.1.1 (Linux x64) into ~/tools/mesen
MESEN_DIR="${HOME}/tools/mesen"
if [[ ! -x "${MESEN_DIR}/Mesen" ]]; then
  mkdir -p "${MESEN_DIR}"
  TMP_ZIP="$(mktemp --suffix=.zip)"
  curl -fsSL -o "${TMP_ZIP}" \
    "https://github.com/SourMesen/Mesen2/releases/download/2.1.1/Mesen_2.1.1_Linux_x64.zip"
  unzip -o -q "${TMP_ZIP}" -d "${MESEN_DIR}"
  rm -f "${TMP_ZIP}"
  chmod +x "${MESEN_DIR}/Mesen"
fi

# Skip Mesen 2 first-run GUI wizard in headless --testrunner mode
MESEN_CFG="${HOME}/.config/Mesen2/settings.json"
if [[ ! -f "${MESEN_CFG}" ]]; then
  mkdir -p "$(dirname "${MESEN_CFG}")"
  printf '{}\n' > "${MESEN_CFG}"
fi

echo "ca65:  $(ca65 --version 2>&1 | head -1)"
echo "mesen: ${MESEN_DIR}/Mesen"
