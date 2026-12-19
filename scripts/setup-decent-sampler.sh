#!/usr/bin/env bash
# Install Decent Sampler (Linux VST3, static build) into ~/.vst3.
# Pinned version: 1.48.0 (official CDN tarball, no account needed).
set -euo pipefail

VERSION="1.48.0"
URL="https://cdn.decentsamples.com/production/builds/ds/${VERSION}/Decent_Sampler-${VERSION}-Linux-Static-x86_64.tar.gz"
DEST="${HOME}/.vst3/DecentSampler.vst3"

if [ -d "${DEST}" ]; then
    echo "Decent Sampler already present at ${DEST} (remove it to reinstall)"
    exit 0
fi

TMP="$(mktemp -d)"
trap 'rm -rf "${TMP}"' EXIT

echo "Downloading Decent Sampler ${VERSION} (Linux static)..."
curl -fL --progress-bar -o "${TMP}/ds.tar.gz" "${URL}"
tar -xzf "${TMP}/ds.tar.gz" -C "${TMP}"

mkdir -p "${HOME}/.vst3"
cp -r "${TMP}/Decent_Sampler-${VERSION}-Linux-Static-x86_64/DecentSampler.vst3" "${DEST}"
test -f "${DEST}/Contents/x86_64-linux/DecentSampler.so"
echo "Installed: ${DEST}"
echo "Next: copy examples/reson8-global-config.toml to ~/.config/reson8/config.toml"
echo "and generate per-pack preset states with examples/make-decent-state.py."