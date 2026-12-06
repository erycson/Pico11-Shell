# Changelog

All notable changes to **Pico11 Shell** are documented in this file.

## [v0.1.0] - 2026-12-06

First official release of **Pico11 Shell (`PicoShell.exe`)** — modular React JSX + Tailwind CSS v3 compiled directly to Win32 GDI via [Ract v0.1.0](https://github.com/erycson/ract/releases/tag/v0.1.0).

### Added
- **Modular React JSX + Tailwind Architecture:** split UI into clean components (`ui/src/main.jsx`, `StartMenu.jsx`, `Explorer.jsx`, `Settings.jsx`, `Taskbar.jsx`, `Common.jsx`, `api.js`, `i18n.js`, `icons.js`) bundled with `esbuild` + `tailwindcss` (`npm run build:ui`).
- **Official Windows 11 Icons &amp; Logo:** native 64×64 / 128×128 shell icon extraction via `IShellItemImageFactory::GetImage` and `PrivateExtractIconsW` with multi-block DEFLATE PNG encoding, plus the official Windows 11 Start button vector.
- **Complete Windows 11 Start Menu:**
  - Pinned grid, Recent files with `Mostrar tudo >` (`Show all`) and resolved `.lnk` parent paths, and All Apps supporting **Category** (with floating Category modal), **Grid**, and **List** modes.
  - 2-column instant search with filter pills and live details preview.
- **Full Tabbed File Explorer:**
  - 8 view modes (`Extra large`, `Large`, `Medium`, `Small`, `List`, `Details`, `Tiles`, `Content`), expandable Navigation Tree, Known Folder icons (`Desktop`, `Downloads`, `Documents`, `Pictures`, `Music`, `Videos`, `Recycle Bin`), flush drive capacity bars (turning Windows Explorer red `#da2626` at ≥90% used), and right-hand **Details Pane** with native Windows **Properties**.
  - **144 FPS Native Win32 Input Engine (`src/input.rs`):** instant click, `Ctrl+Click`, `Shift+Click`, native double-click, keyboard shortcuts (`Ctrl+A/C/X/V/Z`, `F2`, `F5`, `Delete` to Windows Recycle Bin via `SHFileOperationW`, `Shift+Delete`, `Enter`, `Backspace`, `Alt+Left`, `Esc`), double-buffered GDI marquee selection box (`AlphaBlend`), and animated Drag &amp; Drop Ghost Card with folder/sidebar/Recycle Bin drop targeting.
  - **Dynamic Windows Registry Context Menu (`src/shell_menu.rs`):** enumerates real installed verbs and icons from `HKCR\Directory\Background\shell`, `HKCR\Directory\shell`, `HKCR\*\shell`, `HKCR\<ProgID>\shell`, and `SystemFileAssociations`, plus file handler resolution via `AssocQueryStringW`.
- **Trimmed Pico11 OS Compatibility:** dynamically loads optional system DLLs (`comctl32.dll`, `msimg32.dll`, `netapi32.dll`, `shlwapi.dll`) at runtime and skips blocking UWP COM queries when `SystemApps` are stripped.
- **Borderless Fullscreen Shell &amp; Automatic RAM Trimming:** `WS_POPUP` + `WS_EX_TOOLWINDOW` + `HWND_BOTTOM` desktop surface with `SetProcessWorkingSetSize` + `RamTrim.exe` loop (~175 MB total OS RAM in idle).
- **Automatic Bilingual UI (`EN` / `PT-BR`)** and updated bilingual documentation site (`docs/index.html` &amp; `docs/docs.html`) including full feature/limitation transparency.

### Performance &amp; Fixes
- Fixed Explorer click-coordinate drift on resized/maximized HiDPI displays by computing live client rect and DPI scale on every mouse event (`live_explorer_origin`).
- Eliminated 2.3 MB / 3-second polling overhead in favor of one-shot metadata load + 80-byte `sys_stats` tick and deduplicated `iconMap` payloads in `fs_list`.
- Fixed Windows Explorer drive capacity bar alignment (`content-box` flush fill, 0px on empty volumes).
