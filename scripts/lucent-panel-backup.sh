#!/usr/bin/env bash
# Snapshot Cinnamon panel-related settings only. This script never changes settings.
set -euo pipefail
state_home="${XDG_STATE_HOME:-$HOME/.local/state}"
state_dir="$state_home/lucent-stringsoul"
snapshot="$state_dir/cinnamon-panel-settings.tsv"
mkdir -p "$state_dir"
tmp="$(mktemp "$state_dir/panel-settings.XXXXXX")"
trap 'rm -f "$tmp"' EXIT
command -v gsettings >/dev/null || { echo "gsettings is required." >&2; exit 1; }
while IFS= read -r schema; do
  while IFS= read -r row; do
    key="${row%% *}"
    [[ "$key" == *panel* || "$key" == *Panel* ]] || continue
    value="$(gsettings get "$schema" "$key")"
    printf '%s\t%s\t%s\n' "$schema" "$key" "$value" >> "$tmp"
  done < <(gsettings list-recursively "$schema" 2>/dev/null || true)
done < <(gsettings list-schemas | grep -i cinnamon || true)
[[ -s "$tmp" ]] || { echo "No panel-related Cinnamon settings found." >&2; exit 1; }
chmod 600 "$tmp"
mv "$tmp" "$snapshot"
trap - EXIT
echo "Saved panel settings to $snapshot; no settings were changed."
