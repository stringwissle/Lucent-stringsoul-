#!/usr/bin/env bash
set -euo pipefail
state_home="\${XDG_STATE_HOME:-$HOME/.local/state}"
journal="$state_home/lucent-stringsoul/cinnamon-panel-changes.tsv"
if [[ ! -f "$journal" ]]; then echo "No Lucent panel recovery journal found; nothing to restore."; exit 0; fi
command -v gsettings >/dev/null || { echo "gsettings is required." >&2; exit 1; }
failed=0
while IFS=$'\t' read -r schema key original; do
  [[ -n "$schema" && -n "$key" && -n "$original" ]] || continue
  if ! gsettings set "$schema" "$key" "$original"; then echo "Could not restore $schema $key" >&2; failed=1; fi
done < "$journal"
if [[ "$failed" -eq 0 ]]; then rm -f "$journal"; echo "Restored all Cinnamon settings changed by Lucent."
else echo "Some settings failed to restore; journal retained at $journal" >&2; exit 1; fi
