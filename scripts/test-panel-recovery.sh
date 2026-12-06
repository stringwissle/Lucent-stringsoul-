#!/usr/bin/env bash
# Isolated regression test for the optional Cinnamon panel recovery journal.
set -euo pipefail
root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf -- "$tmp"' EXIT
mkdir -p "$tmp/bin" "$tmp/state"
export HOME="$tmp/home"
export XDG_STATE_HOME="$tmp/state"
export GSETTINGS_MOCK_STORE="$tmp/gsettings-value"
mkdir -p "$HOME"
printf "'original-value'\n" > "$GSETTINGS_MOCK_STORE"

cat > "$tmp/bin/gsettings" <<'MOCK'
#!/usr/bin/env bash
set -euo pipefail
case "$1" in
  get) cat "$GSETTINGS_MOCK_STORE" ;;
  set) printf '%s\n' "$4" > "$GSETTINGS_MOCK_STORE" ;;
  *) echo "unexpected gsettings command: $1" >&2; exit 2 ;;
esac
MOCK
chmod +x "$tmp/bin/gsettings"
export PATH="$tmp/bin:$PATH"

bash "$root/lucent-panel-backup.sh"
journal="$XDG_STATE_HOME/lucent-stringsoul/cinnamon-panel-changes.tsv"
test -f "$journal"
bash "$root/lucent-panel-set.sh" org.cinnamon test-key "'changed-value'"
bash "$root/lucent-panel-set.sh" org.cinnamon test-key "'changed-again'"
grep -Fq $'org.cinnamon\ttest-key\t\x27original-value\x27' "$journal"
test "$(cat "$GSETTINGS_MOCK_STORE")" = "'changed-again'"
bash "$root/lucent-panel-restore.sh"
test "$(cat "$GSETTINGS_MOCK_STORE")" = "'original-value'"
test ! -e "$journal"
echo "Panel recovery journal regression test passed."
