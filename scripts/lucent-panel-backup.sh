#!/usr/bin/env bash
set -euo pipefail
state_home="\${XDG_STATE_HOME:-$HOME/.local/state}"
state_dir="$state_home/lucent-stringsoul"
journal="$state_dir/cinnamon-panel-changes.tsv"
mkdir -p "$state_dir"
chmod 700 "$state_dir"
if [[ ! -e "$journal" ]]; then umask 077; : > "$journal"; fi
chmod 600 "$journal"
echo "Cinnamon panel recovery journal is ready: $journal"
echo "No Cinnamon settings were changed."
