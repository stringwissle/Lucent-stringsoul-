# Linux API mapping and backend architecture

This port is a native Linux backend, not a Windows API emulator. The React/TypeScript frontend and its Tauri command names should remain stable where practical; each operating system supplies its own implementation behind that command boundary.

## Platform layers

The first supported Linux target is Linux Mint Cinnamon on X11. Linux desktop APIs are not one monolithic Win32 replacement, so the implementation uses the standard interface for each subsystem.

| Lucent capability | Windows implementation | Linux implementation for this port |
| --- | --- | --- |
| Top-level window list, title, geometry, active window | Win32 window enumeration | X11 + EWMH (_NET_CLIENT_LIST[_STACKING], _NET_WM_NAME, _NET_ACTIVE_WINDOW) |
| Activate / gracefully close a window | SetForegroundWindow, WM_CLOSE | EWMH _NET_ACTIVE_WINDOW / _NET_CLOSE_WINDOW client messages |
| Installed app discovery and launch | Registry, Start Menu, Shell APIs | XDG application directories and .desktop entries; launch via desktop Exec semantics / GAppInfo |
| System and process statistics | Win32 process and system APIs | /proc, /sys, sysinfo |
| Audio devices, master volume, per-app streams | Windows Core Audio | PipeWire `wpctl` master output, PulseAudio `pactl` fallback; per-app mixer/device switching still pending |
| Media session controls | Windows SMTC | MPRIS over the session D-Bus through `playerctl` |
| Live desktop-refraction glass | Windows desktop duplication / shader | CSS compositor glass fallback; live X11 capture/refraction remains pending |
| Notifications | Windows toast notifications | FreeDesktop Notifications over D-Bus |
| Bluetooth | Windows Bluetooth / WinRT | BlueZ over D-Bus |
| Wi-Fi and hotspot | Windows WLAN / WinRT | NetworkManager over D-Bus |
| Brightness | Windows display APIs | Backlight interfaces in /sys/class/backlight; monitor DDC/CI where supported |
| Clipboard | Win32 clipboard | X11 selection/clipboard; Wayland portal support later |
| Removable drives and eject | Windows device APIs | UDisks2 over D-Bus and udev |
| Battery and power | Windows power APIs | UPower over D-Bus and /sys |
| Monitors and screen geometry | Win32 display enumeration | XRandR (X11); compositor/portal APIs for future Wayland |
| Login startup | Registry Run key | Per-user XDG Autostart desktop entry |
| Cinnamon panel integration | Windows AppBar/taskbar APIs | User-scoped Cinnamon settings, behind explicit opt-in and a durable restore journal |

## Backend boundary

1. Keep frontend-facing Tauri command names and JSON payloads stable where their semantics make sense.
2. Put shared models and command contracts outside OS-specific modules.
3. Compile win32, Win32 graphics capture, and the windows / WinRT crates only for Windows.
4. Compile Linux services only for Linux. Do not create fake Linux implementations that silently return success for unsupported Windows-only features.
5. Commands whose feature is unavailable on a desktop/session must return a clear unsupported-capability error; the UI can then hide or disable that control.
6. Use a small platform facade for app discovery, window management, audio, media, devices, power, and system information. Platform modules implement that facade.
7. Start with X11 because the first target is Cinnamon on X11. Keep display-server-specific operations behind an interface so a later Wayland backend can use portals and compositor protocols without changing the frontend.

## Implemented Linux pieces

- XDG config/data/state directory helpers.
- Per-user XDG Autostart writer.
- Read-only host and memory snapshot from /etc/os-release and /proc/meminfo.
- Read-only X11 screen geometry query.
- EWMH top-level window discovery, including title, PID when advertised, geometry and active-window status; activate, minimize, maximize/restore and graceful close requests.
- Linux master-output volume and mute using PipeWire `wpctl`, with PulseAudio `pactl` fallback; output changes are scoped to the default sink.
- MPRIS media state, play/pause, next/previous and seek through `playerctl` on the user's session bus.
- EWMH requests to activate a window or request a graceful close. The window manager remains in control; close requests are not process kills.

## Not yet implemented / not yet wired

- The Linux X11 window functions are not yet registered as Tauri commands or connected to the frontend.
- The current lib.rs and commands.rs still import Windows-only modules directly. The application entry point and command surface must be split before a Linux build can succeed.
- Per-application audio sessions, audio device switching, and microphone capture/mute controls remain to be implemented.
- NetworkManager, BlueZ, UDisks2, UPower, clipboard, brightness, tray replacement, and lock/unlock lifecycle integrations remain to be implemented.
- CI checks are being run for the Linux target; a live Mint session and packaged installation test are still required.

## Reversibility rules

The Linux backend must never remove or replace Cinnamon, its panel packages, system binaries, or system schemas. Any optional panel preference change must be journaled before mutation and restored by a standalone user-level uninstall/repair script. Normal application exit, crash recovery, lock, and uninstall must leave the user's normal Cinnamon panel recoverable. Panel takeover remains opt-in; no panel setting is changed by the current code.
