# Linux platform-boundary audit

This document records the source-level blockers that must be resolved before the Linux target can compile. It is an implementation checklist, not a claim that the Linux application currently builds.

## Current boundary failure

The Linux module is conditionally declared in `lib.rs`, but the rest of the crate is not platform-separated. The current application entry point still imports and starts Windows-only services unconditionally. In addition, `commands.rs` imports Win32 types and Windows backend modules at file scope.

A Linux build cannot be made reliable by adding more functions to `linux/` while these unconditional references remain.

## Startup and lifecycle inventory

### Windows-only responsibilities in `src-tauri/src/lib.rs`

- Imports of `win32::sentinel`, `win32::taskbar`, `win32::window_manager`, `win32::guardian`, and `win32::win_key`.
- Guardian and Win-key helper entry points and their exported command-line flags.
- Taskbar restoration, emergency restore, reserved work-area repair, and the exit watchdog.
- Windows tray and overlay lifecycle assumptions.
- Sentinel event handling for Explorer/taskbar recreation, global hotkeys, foreground HWND changes, and device notifications.
- Windows-only Genie hooks, eco settings, memory watcher, SMTC media integration, audio integration, app indexing, screen-time tracking, and telemetry startup.
- Windows-specific run-loop cleanup that restores the native taskbar.

These behaviours must remain in the Windows implementation. Linux must not call them or emulate them with no-op success functions.

### Shared responsibilities to retain

- Tauri application construction and frontend asset loading.
- Shared database and settings state, after auditing their platform-specific paths.
- Provider polling, diagnostics, app icon/theme handling where portable.
- Shared media-frame URI handling where its backing storage is portable.
- Shared provider, calendar, notes, todo, recipe, secrets, and bug-report functionality where dependencies permit.
- The existing frontend event and command contract, where the semantics are meaningful on Linux.

### Linux-specific lifecycle responsibilities

- A Linux single-instance strategy that does not depend on Win32 mutexes or process helpers.
- XDG data migration and per-user autostart only; never implicit system-wide installation.
- Native X11 window/session integration for the initial Mint X11 target.
- Linux-specific lock/unlock supervision and UI close/relaunch behaviour, to be implemented after the basic app lifecycle is stable.
- No Cinnamon panel modification during ordinary startup. Any future panel integration must remain explicit opt-in and journaled/reversible.

## Tauri command surface audit

The existing `invoke_handler` registers a large Windows-oriented command list. Commands should be classified into three groups before moving code:

1. **Shared commands** — settings/database operations, providers, notes, todos, calendar, recipes, secrets, diagnostics, and other OS-independent operations.
2. **Platform implementations with a shared IPC contract** — application discovery/launch, window list/focus/close, audio, media, brightness, clipboard, notifications, power, Wi-Fi, Bluetooth, USB, screen information, and process monitoring. Keep names and serialized payloads stable when the Linux semantics can honestly match.
3. **Windows-only commands** — taskbar/Win-key integration, HWND previews, Windows keyboard layouts, Windows app uninstall/admin launch, Windows tray icon actions, Windows-specific drag/drop, and Windows-only animation or shell hooks. These must be conditionally registered or return a clear unsupported-capability result only where the frontend requires a stable cross-platform call.

Do not register a Linux command that silently reports success without performing its advertised action. Do not preserve a Windows-specific command merely by returning fabricated data.

## Safe refactoring sequence

1. Split the application entry point into shared builder/state code and target-specific lifecycle modules, keeping the current Windows path behaviour intact.
2. Move Windows-only imports, helper entry points, tray/taskbar setup, sentinel startup, and exit cleanup behind `cfg(target_os = "windows")`.
3. Add a Linux lifecycle implementation behind `cfg(target_os = "linux")`; initially it should start without modifying Cinnamon panel settings.
4. Move command implementations behind a platform facade. Keep truly shared commands separate from platform modules, and preserve the frontend-facing names/payloads for supported equivalents.
5. Gate the `windows`, `windows-core`, and `windows-collections` dependencies and the `win32`/Windows graphics modules to Windows only. Audit transitive imports before applying the gates.
6. Add Linux implementations in small, testable slices and wire each command only after its data model and error semantics are defined.
7. Run formatting, Rust unit tests, and a Linux Tauri build; fix compiler errors from actual output. Then test on Linux Mint X11 before beginning Cinnamon integration.

## Current verified position

- `linux/` contains initial XDG/session helpers, host information, X11 window operations, and procfs process discovery.
- The X11 and procfs functions are not yet wired to the frontend command surface.
- `lib.rs` and `commands.rs` remain Windows-dependent.
- No successful Linux build or Mint runtime test is claimed by this audit.
- The Cinnamon panel recovery scripts are groundwork only; no panel takeover is active and no user Cinnamon settings have been changed.

## Non-negotiable safety properties

- Keep the original Windows backend functional.
- Keep the user's Cinnamon panel untouched unless the user explicitly opts into a reversible integration.
- Never overwrite system Cinnamon files, schemas, or packages.
- Record every setting before changing it and provide standalone restoration.
- Uninstall must restore only values Lucent changed and preserve unrelated user preferences.
