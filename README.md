<p align="center">
  <img src="assets/navera-banner.png" alt="Navera Banner" width="100%" />
</p>

<h1 align="center">Navera</h1>
<p align="center">
  <strong>Native Rust + Tauri v2 File Explorer for Windows 10 / 11</strong><br />
  Liquid Glass UI · Virtualized File List · NTFS / Fast-Walk Search · Safe Reversible Win32 Integration · Custom Rust Installer &amp; Updater
</p>

---

## Highlights

- **Liquid Glass, Carbon Rust & Arctic Light Themes**: Native Windows Acrylic/Mica vibrancy (`window-vibrancy`) paired with a readable dark-frosted Liquid Glass scrim, a live 5-slider Surface Customizer (**Border Radius**, **Frost**, **Blur**, **Refraction**, **Bezel Depth**), persistent **Reset**, and live theme synchronization across the Main window, Floating Bar, and Quick Search Launcher.
- **Native File Explorer Built for Data Safety & Speed**:
  - Multi-tab browsing with virtualized **List** view (designed for smooth scrolling on 50,000+ item folders), **Grid** view, and bidirectional **Dual-Pane** (`← Copy` / `← Move` / `Copy →` / `Move →`) view.
  - Real Windows **Quick Access** via Known Folders API (`SHGetKnownFolderPath` — Desktop, Downloads, Documents, Pictures, Music, Videos, including OneDrive-redirected folders) + real drive volume labels (`GetVolumeInformationW`).
  - Multi-select (`Ctrl+Click`, `Shift+Click`, `Ctrl+A`), keyboard navigation (`ArrowUp`/`ArrowDown`, `Enter`, `Backspace`, type-ahead jump), inline Rename (`F2`) with Windows reserved-name and no-overwrite protection, New Folder with immediate inline rename, Recycle Bin (`Delete`), 50-step **Undo stack** (`Ctrl+Z`) using Recycle Bin with confirmation when contents changed, streaming ZIP compression (constant ~64 KB RAM buffer, no silent overwrite), **Open in Terminal** (`wt.exe` / `cmd.exe`), and native **Windows Properties** (`ShellExecuteExW`).
  - Live OS directory watcher (`notify`) and Inspector with code/text + base64 image previews.
  - Bilingual **English / Persian (`EN / فا`)** UI toggle with `RTL` layout and `dir="auto"` filename rendering.
- **Search & Global Quick Launcher**:
  - Reads Windows NTFS USN Journals via `DeviceIoControl` (`FSCTL_QUERY_USN_JOURNAL` + `FSCTL_ENUM_USN_DATA`) when running elevated, and automatically falls back to a full directory walk when non-elevated — displaying the real index source (`NTFS MFT` or `FOLDER SCAN`) and item count honestly.
  - System Tray icon + configurable global Win32 hotkey (`Alt+Space` with automatic fallback if already claimed) opens a frameless Quick Launcher with multi-token search, `ext:rs` / `*.pdf` filtering, and a built-in zero-eval calculator (`+ - * / ^ %`).
- **Safe Reversible HKCU Windows Integration**:
  - One-click toggles in Settings for **"Open in Navera"** Shell Context Menu (folders, backgrounds, drives) and reversible **Default File Explorer (`Win+E`)** via per-user HKCU override with automatic backup & restore — zero admin rights or HKLM changes required.
- **Optional Modular `Navera Bar`**:
  - Toggleable floating top dock with Quick Search, Quick Access shortcuts, and live clock.
- **Custom-Built Rust Installer, Uninstaller & Verified Auto-Updater**:
  - Self-extracting Zstd installer (`navera-setup` + `navera-pack`) with dynamic space calculation from the embedded payload manifest, install-directory safety validation, and **manifest-only uninstall** (never deletes user files outside `install-manifest.json`).
  - Preserves user shortcuts, autostart, and Explorer integration mode across updates.
  - Pure-Rust HTTP updater (`ureq`) with randomized temp directories, mandatory `SHA256SUMS.txt` verification (plus optional minisign verification), and **What's New** preview before installing.

## Workspace Architecture

| Crate / Directory | Role |
|---|---|
| `crates/navera-fs` | Native filesystem operations, path & filename validation, Known Folders, real drive labels, streaming ZIP compression, image/text previews, and 50-step `OperationHistory` Undo stack |
| `crates/navera-mft` | Windows NTFS MFT/USN Journal enumerator (`ntfs_usn.rs`), full-walk fallback, top-k multi-token/`ext:` search, and arithmetic evaluator |
| `crates/navera-win32` | Win32 Shell execution, Properties dialog, Terminal launcher, configurable global hotkey (`RegisterHotKey`), and reversible HKCU integration |
| `crates/navera-installer-core` | Zstd self-extracting payload packer (`navera-pack`), manifest-only uninstall, SHA-256 & minisign verification, Start Menu/Desktop shortcuts, and Uninstall registry |
| `crates/navera-setup` | Branded Tauri v2 GUI Installer & Uninstaller |
| `crates/navera-app` | Main Tauri v2 desktop shell (`main`, `launcher`, and `bar` windows), System Tray, native Windows vibrancy, and `custom_updater.rs` |
| `src/` | React 18 + TypeScript + Tailwind frontend (`App.tsx`, `LauncherApp.tsx`, `BarApp.tsx`, `src/components/`, `src/utils/`) |

## Keyboard Shortcuts

| Shortcut | Action |
|---|---|
| `Alt+Space` *(configurable)* | Toggle global floating Search Launcher (anywhere in Windows) |
| `Ctrl+K` | Open in-window Search & Calculator |
| `ArrowUp` / `ArrowDown` / `Enter` / `Backspace` | Navigate file list, open item, or go up one folder |
| `Ctrl+A` / `Ctrl+Click` / `Shift+Click` | Multi-select items |
| `F2` | Inline Rename selected item |
| `Ctrl+C` / `Ctrl+X` / `Ctrl+V` | Copy / Cut / Paste (preserves text copy when text is highlighted) |
| `Ctrl+Z` | Undo last file operation |
| `Delete` | Move selected item(s) to Recycle Bin |
| `F5` | Refresh current directory |

## Building & Releasing

```bash
# Install frontend dependencies & build dist
npm install
npm run build

# Run Rust unit tests
cargo test -p navera-fs -p navera-mft -p navera-win32 -p navera-installer-core

# Check full workspace (Windows)
cargo check --workspace

# Sync version across all manifests
python3 scripts/sync_version.py 0.1.1
python3 scripts/check_versions.py
```

Pushing a version tag (e.g. `git tag v0.1.1 && git push origin v0.1.1`) triggers `.github/workflows/release.yml` on `windows-latest` to compile `navera-app`, `navera-setup`, and `navera-pack`, pack `Navera-Setup-<version>-x64.exe` + `SHA256SUMS.txt`, and publish a GitHub Release.

## License

Dual-licensed under **MIT** OR **Apache-2.0**.
