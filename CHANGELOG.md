# Changelog

## [0.1.1] - 2026-12-30

### Fixed
- **This PC / Folder Handler Bug**: Fixed `enable_shell_replacement` calling `set_default_explorer_enabled(true)` with `current_exe()` during installation (which registered the installer executable instead of `navera-app.exe`). Shell replacement now explicitly passes `app_exe`, and updating from `0.1.0` to `0.1.1` automatically preserves Full Shell mode and repairs the registry entry.
- **True Transparent Liquid Glass**: Enabled `transparent: true` on the main, launcher, and bar windows and removed the opaque `--bg-desktop` gradient so Liquid Glass renders with zero solid background.
- **Consistent Glass Performance**: Replaced remaining `backdrop-filter: url(#lg-filter)` calls in `BarApp` and `LauncherApp` with GPU-accelerated `blur / saturate / brightness`.

## [0.1.0] - 2026-12-30

### Initial Release
- **Liquid Glass, Carbon Rust & Arctic Light UI**: Zero-background refractive glass with SVG displacement filter, layered specular bevels, and a live 5-slider Surface Customizer (**Border Radius**, **Frost**, **Blur**, **Refraction**, **Bezel Depth**) with Reset across all 3 themes.
- **Complete Native File Explorer (`navera-fs`, `navera-win32`, `navera-app`)**:
  - Multi-tab **List**, **Grid**, and **Dual-Pane** (`Copy →` / `Move →`) browsing with sortable columns and editable address bar.
  - Real Windows **Quick Access** special folders (Desktop, Downloads, Documents, Pictures, Music, Videos) + NTFS drive usage bars.
  - Cut/Copy/Paste (`Ctrl+X`/`Ctrl+C`/`Ctrl+V`), In-App **Drag & Drop** (Move or `Ctrl`+Drop to Copy), Inline Rename (`F2`), 50-step **Undo stack** (`Ctrl+Z`), Compress to ZIP, Recycle Bin (`Delete`), **Open in Terminal** (`wt.exe` / `cmd.exe`), and native **Windows Properties** (`ShellExecuteExW`).
  - Live OS directory watcher (`notify`) and Inspector with text/code + base64 image thumbnail previews.
- **Direct NTFS MFT / USN Journal Search & Global `Alt+Space` Launcher (`navera-mft`)**:
  - Direct Windows `DeviceIoControl` (`FSCTL_QUERY_USN_JOURNAL` + `FSCTL_ENUM_USN_DATA`) volume enumeration with automatic fast-walk fallback when non-elevated.
  - Global Win32 `RegisterHotKey` (`Alt+Space`) floating Liquid Glass launcher with multi-token search, `ext:` / `*.ext` filtering, and built-in zero-eval calculator (`+ - * / ^ %`).
- **Interactive Setup Choice & Reversible Windows Integration (`navera-setup`, `navera-installer-core`)**:
  - During installation, users choose between **Standalone App** or **Replace File Explorer (`Win+E`)** via safe per-user HKCU override with automatic backup and one-click restore in Settings or on uninstall.
  - Self-extracting Zstd installer (`Navera-Setup-0.1.0-x64.exe`), SHA-256 verification (`SHA256SUMS.txt`), clean Add/Remove Programs uninstaller, and Pre-Update What's New Auto-Updater.
- **Optional Modular `Navera Bar`**: Toggleable floating Liquid Glass top dock with Quick Search, Quick Access shortcuts, and live clock.
