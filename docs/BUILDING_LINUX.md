# Building on Linux Mint

This port targets Linux Mint 22.2 Cinnamon 6.4.8 on X11.

## Native build dependencies

From the repository root:

```bash
bash scripts/install-linux-deps.sh
```

The helper installs the GTK/WebKitGTK and native build packages used by Tauri 2 on Debian/Ubuntu-based systems.

## Current status

The Linux Tauri bundle overlay is `src-tauri/tauri.linux.conf.json` and selects Debian and AppImage package formats. The native Rust backend migration is incomplete: the current upstream command and window-management layers still call Win32 APIs. Do not run a Linux release build expecting a working application yet.

## Planned build command

Once the Linux backend and command surface have been ported, the intended release build is:

```bash
npm install
npm run tauri -- build --config src-tauri/tauri.linux.conf.json
```

The generated .deb should be tested on a clean Linux Mint 22.2 user account before installation is recommended.
