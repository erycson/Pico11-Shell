# Changelog

All notable changes to **Pico11 Shell** are documented in this file.

## [v0.2.0] - 2026-12-07

Correction release. Four paths that built a Windows command line out of a file
or folder name no longer do so, and the project now has an automated test suite
that CI runs.

### Security

- **Context menu verbs no longer go through `cmd.exe` ([#4](https://github.com/erycson/Pico11-Shell/issues/4), [#5](https://github.com/erycson/Pico11-Shell/pull/5)):** every Registry verb was built
  into a command line and handed to `cmd.exe /C start "" <line>` with the target
  path substituted in. cmd.exe expanded `%NAME%` in the path, so a file named
  `%USERPROFILE%.txt` opened the wrong file; and because the substitution ran as
  a chain of `str::replace`, a placeholder inside the file name was substituted a
  second time and the quotes the code adds landed in the middle of the path. A
  name such as `a%V&echo x&.txt` then closed the quotes and ran a second command.
  Every character that needs is legal on NTFS, so a file from a zip, a share or a
  USB stick ran a command on a right click.

  Verbs now go to `ShellExecuteExW` with `SEE_MASK_INVOKEIDLIST`, the way
  Explorer runs them; only `edit`, `print` and `runas` took that path before.
  Background verbs, which `ShellExecuteEx` cannot reach, use the Registry
  template split into arguments first, with the placeholders substituted once per
  argument and every path quoted, run through CreateProcess and never a shell.
  The UI now sends only the context menu kind and the verb key name, so it can no
  longer hand the native side a command line of its own.

### Fixed

- **Terminal and PowerShell start in the folder ([#1](https://github.com/erycson/Pico11-Shell/pull/1)):** `Open Terminal here` built
  `Set-Location -LiteralPath '<path>'` and `cd /d "<path>"`. A `'` in a folder
  name closed the PowerShell literal and the rest ran as script, and a normal
  name such as `Bob's files` failed outright. The folder is now the process
  working directory and never enters a command string.
- **Shift+Delete asks first ([#2](https://github.com/erycson/Pico11-Shell/pull/2)):** a permanent delete removed the items
  straight away with no prompt and no Recycle Bin. It now goes through
  `SHFileOperationW` without `FOF_NOCONFIRMATION`, so Windows shows its own
  confirmation, as Explorer does. Cancelling deletes nothing.
- **Copying no longer follows folder links ([#3](https://github.com/erycson/Pico11-Shell/pull/3)):** a folder holding a symlink
  or junction back to one of its parents made the copy descend until the disk
  filled or the stack overflowed. Folder links are skipped and reported, and the
  paste-into-itself check now ignores case.
- **A failed cross-drive move leaves nothing behind ([#7](https://github.com/erycson/Pico11-Shell/pull/7)):** when the copy hit an
  error, or skipped a folder link and so kept the source, whatever had already
  been written to the destination stayed there. The destination is now cleared.
- **A folder link is not counted as a copied item ([#7](https://github.com/erycson/Pico11-Shell/pull/7)):** pasting a symlink or
  junction copies nothing, but the status line still said `Copiado: 1 item`. It
  now reports the link as skipped, for a multi-item paste and a single one.
- **System dialogs are owned by the shell window ([#7](https://github.com/erycson/Pico11-Shell/pull/7)):** the Recycle Bin and
  permanent-delete confirmations, the Properties window and the UAC prompt for a
  verb all passed `hwnd: 0`. Against a borderless full-screen shell such a dialog
  can open behind the window and look like a hang. They now take the `PicoShell`
  window as owner, falling back to the previous behaviour while that window is
  not up yet.

### Added

- **Automated test suite (26 tests), run by CI and by the release build.** The
  project had none before. Covered: placeholder substitution and command quoting
  for context menu verbs, including a **real Registry verb** registered under
  HKCU and invoked end to end on a folder named `a&b c'd`; the working directory
  of a console started in a folder whose name is shell syntax; the delete flags
  and result mapping; junction detection, the copy link loop, the cross-drive
  move branch, and the paste-into-itself check. Several carry a control case
  that proves the old behaviour was wrong.

### Changed

- **Workflows moved to Node 24 ([#6](https://github.com/erycson/Pico11-Shell/pull/6)):** `actions/checkout` v7,
  `actions/setup-node` v7, `actions/configure-pages` v6,
  `actions/upload-pages-artifact` v5, `actions/deploy-pages` v5 and
  `softprops/action-gh-release` v3, which clears the Node 20 deprecation warning
  on every run. The project's own build also moves from Node 20 to Node 24.

### Known limits

- A verb whose program is `cmd.exe` still has `%NAME%` in the path expanded by
  cmd itself. That is cmd re-reading its own command line, which happens to
  Explorer in the same way, and is no longer a command injection because the
  path cannot leave its quotes.
- A cross-drive move is only exercised by calling its branch directly; the
  machine running the tests has one volume.
- The permanent-delete path has no end-to-end test. Running it opens the modal
  confirmation the fix adds, which would hang the run. The flags and the result
  mapping are covered.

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
