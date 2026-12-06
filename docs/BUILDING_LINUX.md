# Building on Linux Mint

The first supported target is Linux Mint 22.2 Cinnamon on an X11 session.

## Native dependencies

From the repository root:

```bash
bash scripts/install-linux-deps.sh
```

This installs Tauri's GTK/WebKitGTK build requirements and Linux runtime tools:
- `playerctl` for MPRIS media sessions over the user's D-Bus session bus
- `gdbus` (`libglib2.0-bin`) for querying MPRIS capability properties on the session bus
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

## Virtual-machine acceptance test (required before bare-metal use)

The first end-to-end installation target is a disposable Linux Mint 22.2 Cinnamon VM using an X11 session. Do not use the user's daily-driver installation as the first installation target.

### VM preparation

1. Create a new VM and install Linux Mint 22.2 Cinnamon 64-bit from its official ISO.
2. Allocate at least 4 virtual CPU cores, 8 GB RAM, and 40 GB virtual disk where the host can spare those resources. Enable 3D acceleration if the hypervisor supports it reliably.
3. Complete Mint updates, reboot, and confirm the session is Cinnamon on X11 (not Wayland).
4. Install the documented build/runtime dependencies inside the guest only.
5. Take a clean snapshot named `mint-22.2-clean-before-lucent` before installing any Lucent package.

### Test sequence

- Install the generated Debian package in the guest and launch Lucent from the app menu.
- Verify app discovery, launching, pin/unpin persistence, running-window listing, focus, close, minimize/maximize where exposed, and dock placement.
- Verify dock placement around the Cinnamon panel and across logout/login; check that the panel remains usable.
- Verify master volume and mute using PipeWire/PulseAudio, and media controls using an actual MPRIS-capable player.
- Exercise notes, todos, settings persistence, app restart, and a guest reboot.
- Confirm the Cinnamon screensaver, screen blanking, lock screen, and unlock flow behave exactly as they did before installation. Lucent must not disable or replace them.
- Test upgrade over the installed VM build, then uninstall. Confirm the normal Cinnamon panel and desktop remain intact and user data is preserved unless an explicit purge was requested.
- Repeat risky install/upgrade/uninstall tests by reverting to the clean snapshot, rather than repeatedly mutating one test state.

### Acceptance gate

Record the Mint version, Cinnamon version, session type, package version, test results, and any logs/screenshots for each run. A test passes only when the feature works in the live VM; CI compilation or a successful package build alone is not proof of desktop integration. Do not proceed to bare-metal installation until the VM install, runtime, screensaver/lock, upgrade, and uninstall checks all pass. Bare-metal testing, if later approved, must be a separate explicit step.

