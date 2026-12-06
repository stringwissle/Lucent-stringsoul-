#!/usr/bin/env bash
# Remove Lucent user integration and restore Cinnamon. Data is preserved unless --purge is given.
set -euo pipefail
script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
"$script_dir/lucent-panel-restore.sh"
config_home="${XDG_CONFIG_HOME:-$HOME/.config}"
rm -f "$config_home/autostart/lucent-stringsoul.desktop"
extension_dir="$HOME/.local/share/cinnamon/extensions/lucent-stringsoul@stringsoul"
if [[ -d "$extension_dir" ]]; then rm -rf -- "$extension_dir"; fi
if [[ "${1:-}" == "--purge" ]]; then
  rm -rf -- "${XDG_CONFIG_HOME:-$HOME/.config}/lucent-stringsoul"
  rm -rf -- "${XDG_DATA_HOME:-$HOME/.local/share}/lucent-stringsoul"
  rm -rf -- "${XDG_STATE_HOME:-$HOME/.local/state}/lucent-stringsoul"
  echo "Lucent settings, data, and state purged."
else
  echo "Lucent integration removed; application data preserved."
  echo "Use $0 --purge to remove Lucent settings and data too."
fi
echo "Cinnamon system files and packages were not removed."
