#!/usr/bin/env bash
# Restore Cinnamon panel-related settings from Lucent's saved snapshot.
set -euo pipefail
state_home="${XDG_STATE_HOME:-$HOME/.local/state}"
snapshot="$state_home/lucent-stringsoul/cinnamon-panel-settings.tsv"
if [[ ! -f "$snapshot" ]]; then echo "No Lucent panel snapshot found; nothing to restore."; exit 0; fi
command -v gsettings >/dev/null || { echo "gsettings is required." >&2; exit 1; }
failed=0
while IFS=$'\t' read -r schema key value; do
  [[ -n "$schema" && -n "$key" && -n "$value" ]] || continue
  if ! gsettings set "$schema" "$key" "$value"; then echo "Could not restore $schema $key" >&2; failed=1; fi
done < "$snapshot"
if [[ "$failed" -eq 0 ]]; then
  echo "Restored saved Cinnamon panel settings."
  rm -f "$snapshot"
else
  echo "Some settings failed to restore; snapshot retained at $snapshot" >&2
  exit 1
fi
