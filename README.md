<p align="center">
  <img src="assets/navera-banner.png" alt="Navera Banner" width="100%" />
</p>

<h1 align="center">Navera</h1>
<p align="center">
  <strong>Native Rust + Tauri v2 File Explorer &amp; Modular Shell for Windows 10 / 11</strong><br />
  Liquid Glass UI · Direct NTFS MFT Search · Reversible Win32 Integration · Custom Rust Installer &amp; Updater
</p>

---

## Highlights

- **Liquid Glass, Carbon Rust & Arctic Light Themes**: Zero-background refractive glass (`backdrop-filter: url(#lg-filter)` + layered specular bevel shadows) with a live 5-slider Surface Customizer (**Border Radius**, **Frost**, **Blur**, **Refraction**, **Bezel Depth**) and instant **Reset** across all 3 themes.
- **Complete Native File Explorer**:
  - Multi-tab browsing, **List**, **Grid**, and **Dual-Pane** (`Copy →` / `Move →`) views.
  - Real Windows **Quick Access** special folders (Desktop, Downloads, Documents, Pictures, Music, Videos) + NTFS drive usage bars.
  - Cut/Copy/Paste (`Ctrl+X`/`Ctrl+C`/`Ctrl+V`), In-App **Drag & Drop** (Move or `Ctrl`+Drop to Copy), Inline Rename (`F2`), 50-step **Undo stack** (`Ctrl+Z`), Compress to ZIP, Recycle Bin (`Delete`), **Open in Terminal** (`wt.exe` / `cmd.exe`), and native **Windows Properties** (`ShellExecuteExW`).
  - Live OS directory watcher (`notify`) and Inspector with code/text + base64 image thumbnail previews.
- **Direct NTFS MFT / USN Journal Search & Global `Alt+Space` Launcher**:
  - Reads Windows NTFS USN Journals directly via `DeviceIoControl` (`FSCTL_QUERY_USN_JOURNAL` + `FSCTL_ENUM_USN_DATA`) with automatic fast-walk fallback when non-elevated.
  - Global Win32 `RegisterHotKey` (`Alt+Space`) opens a dedicated frameless Liquid Glass floating launcher from anywhere in Windows, complete with multi-token search, `ext:rs` / `*.pdf` filtering, and a built-in zero-eval calculator (`+ - * / ^ %`).
- **Reversible HKCU Windows Integration**:
  - One-click toggles in Settings for **"Open in Navera"** Shell Context Menu (folders, backgrounds, drives) and reversible **Default File Explorer (`Win+E`)** with automatic backup & restore — zero admin rights or HKLM changes required.
- **Optional Modular `Navera Bar`**:
  - Toggleable floating Liquid Glass top dock with Quick Search, Desktop/Downloads/Documents shortcuts, and live clock.
- **Custom-Built Rust Installer, Uninstaller & Auto-Updater**:
  - Self-extracting Zstd installer (`navera-setup` + `navera-pack`), clean Add/Remove Programs uninstaller, SHA-256 checksums, and a custom GitHub Releases updater that shows **What's New** before installing.

## Workspace Architecture

| Crate / Directory | Role |
|---|---|
| `crates/navera-fs` | Native filesystem operations, special folders, ZIP compression, image/text previews, and 50-step `OperationHistory` Undo stack |
| `crates/navera-mft` | Windows NTFS MFT/USN Journal enumerator (`ntfs_usn.rs`), fast-walk fallback, multi-token/`ext:` search, and arithmetic evaluator |
| `crates/navera-win32` | Win32 Shell execution, Properties dialog, Terminal launcher, global `Alt+Space` `RegisterHotKey`, and reversible HKCU integration |
| `crates/navera-installer-core` | Zstd self-extracting payload packer (`navera-pack`), SHA-256 verification, Start Menu/Desktop shortcuts, and Uninstall registry |
| `crates/navera-setup` | Branded Tauri v2 GUI Installer & Uninstaller |
| `crates/navera-app` | Main Tauri v2 desktop shell (`main`, `launcher`, and `bar` windows) + `custom_updater.rs` |
| `src/` | React 18 + TypeScript + Tailwind frontend (`App.tsx`, `LauncherApp.tsx`, `BarApp.tsx`) |

## Keyboard Shortcuts

| Shortcut | Action |
|---|---|
| `Alt+Space` | Toggle global floating Search Launcher (anywhere in Windows) |
| `Ctrl+K` | Open in-window NTFS Search & Calculator |
| `F2` | Inline Rename selected item |
| `Ctrl+C` / `Ctrl+X` / `Ctrl+V` | Copy / Cut / Paste |
| `Ctrl+Z` | Undo last file operation |
| `Delete` | Move selected item to Recycle Bin |
| `F5` | Refresh current directory |

## Building & Releasing

```bash
# Install frontend dependencies & build dist
npm install
npm run build

# Run Rust unit tests
cargo test -p navera-fs -p navera-mft -p navera-win32 -p navera-installer-core

# Sync version across all manifests
python3 scripts/sync_version.py 0.1.0
python3 scripts/check_versions.py
```

Pushing a version tag (e.g. `git tag v0.1.0 && git push origin v0.1.0`) automatically triggers `.github/workflows/release.yml` on `windows-latest` to compile `navera-app`, `navera-setup`, and `navera-pack`, pack `Navera-Setup-<version>-x64.exe` + `SHA256SUMS.txt`, and publish a GitHub Release.

## License

Dual-licensed under **MIT** OR **Apache-2.0**.
