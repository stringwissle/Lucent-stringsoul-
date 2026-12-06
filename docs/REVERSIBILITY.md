# Reversible Cinnamon panel integration contract

Lucent StringSoul is an optional, reversible user-session panel experience. It is not a replacement for Cinnamon, X11, or Linux Mint system components.

## Non-negotiable safety rules

1. Never uninstall, overwrite, or patch Cinnamon packages, panel binaries, schemas, or system files.
2. Never change a Cinnamon panel key without recording its original value first.
3. Keep integration under the user's home directory and XDG config/data/state locations.
4. Provide a restore path that works even if the Lucent UI cannot start.
5. Uninstall restores only keys Lucent explicitly changed, removes Lucent autostart/extension files, and preserves user data unless the user explicitly requests purge.
6. Do not activate panel takeover automatically on first launch; require explicit opt-in.
7. If activation fails or Lucent crashes, the normal Cinnamon panel must remain available or be restored by the supervisor.

## Recovery implementation

- \`scripts/lucent-panel-backup.sh\` prepares a private recovery journal without changing settings.
- \`scripts/lucent-panel-set.sh\` records a key's original value once, then changes that key. Panel integration must use this helper for every gsettings mutation.
- \`scripts/lucent-panel-restore.sh\` restores only the keys in that journal.
- \`scripts/uninstall-linux.sh\` restores the journal and removes user-scoped Lucent integration. It preserves app data by default; \`--purge\` is explicit.

The journal is deliberately not a full dump of Cinnamon settings. This prevents uninstall from reverting unrelated preferences changed by the user while Lucent is installed. Actual panel takeover is not implemented yet, and this branch has not changed any Cinnamon settings.
- `scripts/test-panel-recovery.sh` runs an isolated mock-GSettings regression test; Linux CI executes it without touching the runner's desktop settings.

The repository uninstaller removes user-scoped Lucent integration and optionally purges Lucent user data; it does not remove the system package installed by a Debian package manager. Remove the Lucent package through the guest's package manager as a separate explicit uninstall step, then run `scripts/uninstall-linux.sh` to restore user integration. The exact Debian package name must be taken from the built artifact/package metadata rather than guessed.
