# Linux port status — Lucent StringSoul

Target: Linux Mint 22.2 Cinnamon 6.4.8, X11, x86_64.

## Porting rules
- Keep the React/TypeScript UI and typed IPC contract wherever possible.
- Replace Windows-only Rust services behind a platform boundary; do not emulate Win32 calls.
- Use XDG paths and per-user autostart entries. Never write to system directories for ordinary setup.
- Integrate with Cinnamon/X11 using supported desktop interfaces and a separately recoverable Cinnamon extension where panel replacement is required.
- Do not disable or modify the user's Cinnamon panel during development or initial installation.
- On session lock, close visible Lucent windows. A small user-session supervisor is intended to observe unlock and relaunch the UI.
- Keep original Windows behaviour target-gated.

## Initial audit
The frontend is React 19 / TypeScript and is a useful cross-platform base. The Rust backend is not cross-platform yet: lib.rs, commands.rs, graphics, and the win32 module import Windows APIs directly. The command surface includes app/window enumeration, taskbar modes, audio, media, tray, clipboard, brightness, networking, Bluetooth, virtual desktops, notifications, power actions, and local widgets.

## Implementation stages
1. Linux foundation — XDG config/data/state paths, user autostart, single-instance/session lifecycle, Linux packaging metadata, and a build/test workflow.
2. Window and panel integration — X11/EWMH window discovery and activation, monitor geometry, dock positioning/struts, Cinnamon panel extension, and emergency restore.
3. Desktop services — PipeWire/PulseAudio volume, MPRIS media, notifications, clipboard, brightness, NetworkManager, BlueZ, power/logind, and app discovery.
4. UI compatibility — preserve existing IPC names and data shapes; expose unavailable capabilities honestly rather than faking success.
5. Lock/unlock and recovery — visible UI exits on lock; a session supervisor relaunches after unlock. Panel integration remains recoverable after a crash.
6. Packaging and validation — .deb and AppImage, install/uninstall scripts, clean-install testing, lock/unlock, multi-monitor, crash recovery, and Cinnamon validation.

## Current status
The Linux XDG helper module is the first implementation slice. The application entry point and command handlers still use Windows-only modules, so this branch is not yet Linux-buildable or installable. No system settings or Cinnamon panel have been changed.
