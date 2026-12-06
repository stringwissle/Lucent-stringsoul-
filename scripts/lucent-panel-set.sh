#!/usr/bin/env bash
set -euo pipefail
if [[ "$#" -ne 3 ]]; then echo "Usage: $0 SCHEMA KEY GVARIANT_VALUE" >&2; exit 2; fi
schema="$1"; key="$2"; new_value="$3"
state_home="\${XDG_STATE_HOME:-$HOME/.local/state}"
state_dir="$state_home/lucent-stringsoul"
journal="$state_dir/cinnamon-panel-changes.tsv"
mkdir -p "$state_dir"; chmod 700 "$state_dir"
command -v gsettings >/dev/null || { echo "gsettings is required." >&2; exit 1; }
gsettings get "$schema" "$key" >/dev/null
if [[ ! -f "$journal" ]]; then echo "Run lucent-panel-backup.sh before changing panel settings." >&2; exit 1; fi
if ! awk -F '\t' -v s="$schema" -v k="$key" '$1==s && $2==k {found=1} END {exit !found}' "$journal"; then
  original="$(gsettings get "$schema" "$key")"
  printf '%s\t%s\t%s\n' "$schema" "$key" "$original" >> "$journal"
fi
gsettings set "$schema" "$key" "$new_value"
