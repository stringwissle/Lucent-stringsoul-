# Reversible Cinnamon panel integration contract

Lucent StringSoul is an optional, reversible user-session panel experience. It is not a replacement for Cinnamon, X11, or Linux Mint system components.

## Non-negotiable safety rules

1. Never uninstall, overwrite, or patch Cinnamon packages, panel binaries, schemas, or system files.
2. Never change panel configuration before saving a user-scoped snapshot.
3. Keep integration under the user's home directory and XDG config/data/state locations.
4. Provide a restore path that works even if the Lucent UI cannot start.
5. Uninstall restores only settings Lucent changed, removes Lucent autostart/extension files, and preserves user data unless the user explicitly requests purge.
6. Do not activate panel takeover automatically on first launch; require explicit opt-in.
7. If activation fails or Lucent crashes, the normal Cinnamon panel must remain available or be restored by the supervisor.

## Current implementation

- `scripts/lucent-panel-backup.sh` snapshots panel-named Cinnamon settings; it does not modify settings.
- `scripts/lucent-panel-restore.sh` restores the saved panel settings.
- `scripts/uninstall-linux.sh` restores the snapshot and removes user-scoped Lucent integration. It preserves application data by default; `--purge` is explicit.
- No Cinnamon panel setting is currently disabled or changed by this branch. Actual takeover remains unimplemented.

The snapshot is intentionally scoped to panel-related keys instead of dumping the entire Cinnamon settings tree, avoiding accidental rollback of unrelated preferences.
