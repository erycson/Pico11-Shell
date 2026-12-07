<p align="center">
  <img src="docs/assets/pico11-shell-logo.png" alt="Pico11 Shell Logo" width="520" />
</p>

<p align="center">
  <a href="https://erycson.github.io/pico11-shell/">Website</a> |
  <a href="https://erycson.github.io/pico11-shell/docs.html">Documentation</a> |
  <a href="https://erycson.github.io/pico11-shell/docs.html#capabilities">What It Does / Doesn't</a> |
  <a href="https://erycson.github.io/pico11-shell/#benchmarks">Benchmarks</a> |
  <a href="https://github.com/erycson/pico11-shell/releases">Releases</a>
</p>

<p align="center">
  <a href="https://github.com/erycson/pico11-shell/actions/workflows/release.yml">
    <img src="https://github.com/erycson/pico11-shell/actions/workflows/release.yml/badge.svg" alt="Build Status" />
  </a>
  <a href="https://github.com/erycson/Pico11-Shell/releases/tag/v0.2.0">
    <img src="https://img.shields.io/badge/release-v0.2.0-22d3ee" alt="Release v0.2.0" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT License" />
  </a>
  <a href="https://github.com/erycson/ract">
    <img src="https://img.shields.io/badge/powered%20by-Ract%20v0.1.0-orange" alt="Powered by Ract v0.1.0" />
  </a>
</p>

**Ultra-lightweight native Windows 11 Desktop Shell (~167 MB total OS RAM in live QEMU VM) — built with modular React JSX + Tailwind CSS v3 and compiled directly to WinAPI GDI via [Ract v0.1.0](https://github.com/erycson/ract). Zero WebView, zero Electron, zero bloat.**

---

## Screenshots (`v0.2.0`)

| Start Menu &amp; Taskbar | File Explorer &amp; Details Pane |
| :---: | :---: |
| ![Start Menu](docs/assets/start.png) | ![File Explorer](docs/assets/explorer.png) |

| Dynamic Windows Registry Context Menu | Live QEMU RAM Proof (167 / 1023 MB) |
| :---: | :---: |
| ![Context Menu](docs/assets/explorer-ctx.png) | ![Live QEMU RAM Proof](docs/assets/ram-proof.png) |

---

## What PicoShell Does (`v0.2.0`)

- **Real Borderless Fullscreen Desktop Shell (`WS_POPUP` + `HWND_BOTTOM`):** replaces `explorer.exe` cleanly with zero titlebar and stays pinned behind external Win32 applications so it cannot be accidentally minimized or closed.
- **Official Windows 11 Icons &amp; Start Button:** extracts crisp 64×64 / 128×128 native Windows shell icons via `IShellItemImageFactory` and `PrivateExtractIconsW` (with automatic fallback for ultra-trimmed Pico11 ISOs where UWP `SystemApps` are stripped).
- **Windows 11 Start Menu:**
  - **Pinned** apps grid, **Recent** files with `Show all` view and resolved `.lnk` paths, and **All Apps** in **Category** (with floating Category modal), **Grid**, or **List** views.
  - **2-column Instant Search** with filter pills and live preview/details pane.
  - **Power Menu:** Lock (`LockWorkStation`), Restart, and Shutdown.
- **Full-Featured Tabbed File Explorer:**
  - **8 View Modes:** Extra large icons (128×128), Large, Medium, Small, List, Details, Tiles, and Content, plus expandable Navigation Tree, Known Folder icons (`Desktop`, `Downloads`, `Documents`, `Pictures`, `Music`, `Videos`, `Recycle Bin`), and right-hand **Details Pane** with real `NTFS` drive metrics and native Windows **Properties** dialog.
  - **144 FPS Native Win32 Input Engine:** instant single-click, `Ctrl+Click`, `Shift+Click`, native double-click (`GetDoubleClickTime`), double-buffered GDI marquee selection box (`AlphaBlend`), and animated floating **Drag &amp; Drop Ghost Card** to move files into folders, sidebar targets, or the Recycle Bin.
  - **Complete File Operations &amp; Shortcuts:** Cut (`Ctrl+X`), Copy (`Ctrl+C`), Paste (`Ctrl+V`), Undo (`Ctrl+Z`), Rename (`F2`), Refresh (`F5`), Delete to real Windows Recycle Bin (`SHFileOperationW` `FOF_ALLOWUNDO`), Permanent Delete (`Shift+Delete`), Select All (`Ctrl+A`), and real file association launching (`AssocQueryStringW` / `ShellExecuteExW`).
  - **Dynamic Windows Registry Context Menu:** reads real installed shell verbs and app icons directly from `HKCR\Directory\Background\shell`, `HKCR\Directory\shell`, `HKCR\*\shell`, `HKCR\<ProgID>\shell`, and `SystemFileAssociations` (e.g. *Open with Code*, *Open Git Bash here*, *Edit*, *Run as administrator*, *Scan with Microsoft Defender*). Verbs are invoked through `ShellExecuteExW` with `SEE_MASK_INVOKEIDLIST`, the way Explorer runs them, never by building a `cmd.exe` command line out of the file name.
- **Settings App &amp; Automatic RAM Maintenance:** theme swatches, real system/storage/RAM telemetry, network (`ncpa.cpl`), Microsoft Defender quick/full/signature updates, automatic `EN` / `PT-BR` OS language detection, and periodic `SetProcessWorkingSetSize` + `RamTrim.exe` loop (~175 MB total OS RAM in idle).
- **Works Everywhere:** runs on standard Windows 11 installations (`Testar-PicoShell.cmd`) and on ultra-trimmed Pico11 OS images (dynamically loads optional DLLs like `comctl32`, `msimg32`, `netapi32`, `shlwapi` at runtime).

## What PicoShell Does NOT Do (Current `v0.2.0` Limitations)

To keep RAM near ~175 MB and avoid loading heavy Windows Explorer / COM / UWP subsystems, `v0.2.0` intentionally **does not** include:

- **Third-Party System Tray Icons (`Shell_NotifyIcon`):** background tray icons from third-party apps (e.g. Steam, Discord, VPN clients) are not hosted in the taskbar notification area yet.
- **Desktop Shortcut Icons &amp; Live Wallpapers:** the desktop background is a clean themed surface; manage Desktop files through the File Explorer `Desktop` sidebar shortcut.
- **Nested COM `IContextMenu` Shell Extensions:** the right-click menu dynamically loads all standard Registry verbs (`shell\*`), but third-party COM-only cascading submenus (such as WinRAR or 7-Zip nested DLL extensions) are not hosted in-process.
- **Cross-Window OLE Drag &amp; Drop:** drag-and-drop works smoothly inside PicoShell Explorer (between file list, folders, sidebar, and Recycle Bin), but dragging files into external Win32 applications (e.g. dropping onto a browser upload box) is not yet implemented.
- **UWP / Widgets / Copilot / Multi-Monitor Taskbars:** Widgets, Copilot, Action Center toasts, Alt+Tab replacement, and secondary-monitor taskbars are out of scope for `v0.2.0`.

---

## Quick Preview on Standard Windows 11

Test PicoShell safely in a regular window without replacing `explorer.exe`:

```powershell
.\Testar-PicoShell.cmd
# Or directly:
.\PicoShell.exe --preview
.\PicoShell.exe --preview-start
.\PicoShell.exe --preview-settings
```

## Build from Source

Needs Node.js 24 and a Rust toolchain for `x86_64-pc-windows-msvc`.

```powershell
# 1. Bundle modular React JSX (ui/src/**/*.jsx) + Tailwind CSS v3
npm install
npm run build:ui

# 2. Compile native Win32 GDI executable via Ract v0.1.0
$env:RUSTFLAGS = "-C link-arg=/STACK:16777216"
cargo build --release --no-default-features --features backend-win32-gdi
```

## Tests

The suite drives the real Windows APIs: it starts processes, creates junctions,
and registers a Registry verb under `HKCU` to invoke it end to end. It cleans up
after itself and needs no elevation. CI and the release build both run it.

```powershell
cargo test --no-default-features --features backend-win32-gdi
```

## License

MIT © [Erycson](https://github.com/erycson)
