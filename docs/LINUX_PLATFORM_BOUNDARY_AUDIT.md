# Linux platform-boundary audit

This is a source-level implementation checklist, not a claim that the Linux application currently builds.

## Current boundary failure

The Linux module is conditionally declared in `lib.rs`, but the rest of the crate is not platform-separated. The application entry point still imports and starts Windows-only services unconditionally. `commands.rs` also imports Win32 types and Windows backend modules at file scope. Adding Linux functions alone cannot resolve these blockers.

## Startup and lifecycle inventory

### Windows-only responsibilities in `src-tauri/src/lib.rs`

- Imports and use of `win32::sentinel`, `win32::taskbar`, `win32::window_manager`, `win32::guardian`, and `win32::win_key`.
- Guardian and Win-key helper entry points and command-line flags.
- Taskbar restoration, emergency restore, reserved work-area repair, and exit watchdog.
- Windows tray and overlay lifecycle assumptions.
- Sentinel handling for Explorer/taskbar recreation, global hotkeys, foreground HWND changes, and device notifications.
- Windows Genie hooks, eco settings, memory watcher, SMTC media, audio, app indexing, screen-time, and telemetry startup.
- Windows-specific run-loop cleanup that restores the native taskbar.

These behaviours must remain in the Windows implementation. Linux must not call them or emulate them with no-op success functions.

### Shared responsibilities to retain

- Tauri application construction and frontend asset loading.
- Shared database and settings state, after auditing platform-specific paths.
- Provider polling, diagnostics, app icon/theme handling where portable.
- Shared provider, calendar, notes, todo, recipe, secrets, and bug-report functionality where dependencies permit.
- Existing frontend event and command contracts wherever semantics are meaningful on Linux.

### Linux-specific lifecycle responsibilities

- A Linux single-instance strategy independent of Win32 helpers.
- XDG data migration and per-user autostart only; never implicit system-wide installation.
- Native X11 window/session integration for the initial Mint X11 target.
- Lock/unlock supervision after the basic lifecycle is stable.
- No Cinnamon panel modification during ordinary startup. Any future panel integration must be explicit opt-in and journaled/reversible.

## Tauri command surface audit

Classify the existing `invoke_handler` commands before moving code:

1. **Shared:** settings/database operations, providers, notes, todos, calendar, recipes, secrets, diagnostics, and other OS-independent operations.
2. **Platform implementations with a shared IPC contract:** application discovery/launch, window list/focus/close, audio, media, brightness, clipboard, notifications, power, Wi-Fi, Bluetooth, USB, screen information, and process monitoring. Keep names and serialized payloads stable when Linux semantics can honestly match.
3. **Windows-only:** taskbar/Win-key integration, HWND previews, Windows keyboard layouts, Windows app uninstall/admin launch, Windows tray icon actions, Windows-specific drag/drop, and Windows-only animation or shell hooks. Conditionally register these or provide a clear unsupported-capability result only where the frontend requires a stable cross-platform call.

Never silently report success for an unsupported operation or fabricate data to preserve an IPC name.

## Safe refactoring sequence

1. Split application entry point into shared builder/state code and target-specific lifecycle modules, preserving current Windows behaviour.
2. Move Windows-only imports, helper entry points, tray/taskbar setup, sentinel startup, and exit cleanup behind `cfg(target_os = "windows")`.
3. Add Linux lifecycle behind `cfg(target_os = "linux")`; initially it must start without modifying Cinnamon panel settings.
4. Move command implementations behind a platform facade. Separate shared commands from platform modules and preserve frontend-facing names/payloads for supported equivalents.
5. Gate `windows`, `windows-core`, and `windows-collections` dependencies and Windows graphics/backend modules to Windows after auditing transitive imports.
6. Add Linux implementations in small testable slices and wire each command only after its data model and error semantics are defined.
7. Run formatting, Rust unit tests, and a Linux Tauri build; fix compiler errors from actual output. Test on Linux Mint X11 before beginning Cinnamon integration.

## Current verified position

- `linux/` contains initial XDG/session helpers, host information, X11 window operations, and procfs process discovery.
- X11 and procfs functions are not yet wired to the frontend command surface.
- `lib.rs` and `commands.rs` remain Windows-dependent.
- No successful Linux build or Mint runtime test is claimed.
- Cinnamon panel recovery scripts are groundwork only; no panel takeover is active and no user Cinnamon settings have been changed.

## Non-negotiable safety properties

- Keep the original Windows backend functional.
- Keep Cinnamon untouched unless the user explicitly opts into reversible integration.
- Never overwrite system Cinnamon files, schemas, or packages.
- Record every setting before changing it and provide standalone restoration.
- Uninstall must restore only values Lucent changed and preserve unrelated user preferences.
