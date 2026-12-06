#!/usr/bin/env bash
set -euo pipefail

if ! command -v apt-get >/dev/null 2>&1; then
  echo "This helper currently supports Debian/Ubuntu-based distributions such as Linux Mint." >&2
  exit 1
fi

sudo apt-get update
sudo apt-get install -y \
  build-essential \
  curl \
  wget \
  file \
  pkg-config \
  libssl-dev \
  libgtk-3-dev \
  libwebkit2gtk-4.1-dev \
  libglib2.0-bin \
  libayatana-appindicator3-dev \
  librsvg2-dev \
  patchelf \
  libxdo-dev \
  playerctl \
  pipewire-bin \
  pulseaudio-utils

echo
echo "Native build dependencies installed."
echo "Use: npm run tauri -- build --config src-tauri/tauri.linux.conf.json --bundles deb"
