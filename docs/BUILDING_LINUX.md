# Building on Linux Mint

The first supported target is Linux Mint 22.2 Cinnamon on an X11 session.

## Native dependencies

From the repository root:

```bash
bash scripts/install-linux-deps.sh
```

This installs Tauri's GTK/WebKitGTK build requirements and Linux runtime tools:
- `playerctl` for MPRIS media sessions over the user's D-Bus session bus
- `wpctl` for PipeWire master output controls
- `pactl` as the PulseAudio / PipeWire-Pulse fallback

## Development build

```bash
npm ci
npm run tauri -- dev
```

## Release package

```bash
npm run tauri -- build --config src-tauri/tauri.linux.conf.json --bundles deb
```

The Linux CI workflow performs the frontend production build, Linux Rust check, Rust unit tests and Debian bundle build. A successful CI build verifies compilation and packaging, not live desktop integration.

## Current Linux feature coverage

The Linux dock uses an XDG/GIO application launcher, an X11/EWMH window backend, PipeWire/PulseAudio master volume, MPRIS media controls, and shared local notes/todos/settings. The default Linux widget layout contains only widgets whose core commands are currently implemented.

The remaining Windows-only widgets are deliberately not offered in the Linux widget picker until their Linux-native providers are implemented. This is not feature parity: network providers, per-app audio, output-device switching, notifications, tray integration, clipboard, brightness, NetworkManager, BlueZ, UDisks2, UPower, virtual desktops, file previews and other OS integrations remain staged work.

## Reversibility and desktop safety

Lucent is a normal user application. It does not replace Cinnamon, X11, the panel, the screensaver, the screen locker, or power management. Panel integration remains opt-in and must use the user-scoped recovery journal. The default install does not change Cinnamon panel settings. The helper script installs explicitly listed native build/runtime dependencies.

The generated .deb still needs a clean-account installation and runtime test on Linux Mint 22.2 before it should be described as production-ready.
