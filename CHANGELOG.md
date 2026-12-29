# Changelog

## [0.5.0] - 2026-12-30

### What's New (Phase 4 — Automated Windows Release Pipeline & Optional `Navera Bar`)
- **Automated Windows Release Pipeline (`.github/workflows/release.yml`)**: Tag pushes (`v*`) or manual workflow dispatches build release binaries (`navera-app`, `navera-setup`, `navera-pack`), package a single self-extracting Zstd installer (`Navera-Setup-<version>-x64.exe`), generate `SHA256SUMS.txt`, and publish GitHub Releases automatically.
- **Optional Modular `Navera Bar` (`src/BarApp.tsx`)**: Toggleable floating Liquid Glass top dock (`index.html#bar`) providing one-click access to Navera Explorer, `Alt+Space` Quick Search, Desktop/Downloads/Documents shortcuts, and a live clock.
- **Release Bundling**: Enabled `custom-protocol` feature in `navera-app` so release builds embed the Vite frontend bundle directly.

## [0.4.0] - 2026-12-30

### What's New (Phase 3 — Deep Reversible Windows Integration & Drag & Drop)
- **Reversible Shell Context Menu (`Open in Navera`)**: Per-user HKCU registry integration (`navera-win32/src/integration.rs`) adding `"Open in Navera"` to folders, folder backgrounds, and drives with one-click toggle in Settings (no admin rights required).
- **Reversible Default Explorer (`Win+E`) Override**: Safe HKCU-only Folder shell handler that backs up any previous command and restores stock Windows Explorer cleanly when turned off.
- **CLI Path Launch**: Launching `navera.exe "<folder>"` opens directly into the requested folder.
- **In-App Drag & Drop**: Drag files/folders onto subfolders, sidebar Quick Access/Drives, or the Dual-Pane secondary pane to Move (or hold `Ctrl` to Copy), backed by the 50-step Undo stack.

## [0.3.0] - 2026-12-30

### What's New (Phase 2 — Real NTFS MFT / USN Journal & Global `Alt+Space` Launcher)
- **Real NTFS MFT / USN Journal Indexing (`navera-mft`)**: Direct Windows `DeviceIoControl` (`FSCTL_QUERY_USN_JOURNAL` + `FSCTL_ENUM_USN_DATA`) volume enumeration reconstructing full paths in memory, with automatic filtered `WalkDir` fallback when running without elevation.
- **Global `Alt+Space` Floating Search Window**: Native Win32 `RegisterHotKey` listener (`navera-win32`) toggles a dedicated frameless, transparent, always-on-top Liquid Glass launcher (`index.html#launcher`) from anywhere in Windows.
- **Upgraded Search & Calculator**: Multi-token AND search, `ext:` / `*.ext` extension filtering, power (`^`) and modulo (`%`) calculator expressions, full keyboard navigation (`↑`/`↓`/`Enter`/`Ctrl+Enter` to reveal in Explorer), and live `NTFS MFT` / `Walk` index stats with one-click Re-index.
- **Background Startup Indexing**: Automatically warms the NTFS index on a background thread at app launch.

## [0.2.0] - 2026-12-30

### What's New (Phase 1 — Complete Native File Explorer)
- **Quick Access Special Folders**: Sidebar now resolves real Windows user folders (Desktop, Downloads, Documents, Pictures, Music, Videos) alongside NTFS drives.
- **Move, Cut/Copy/Paste & 50-Step Undo**: Added `move_item` (with cross-drive copy+delete fallback and automatic collision-safe naming), clipboard Cut/Copy/Paste (`Ctrl+X`, `Ctrl+C`, `Ctrl+V`), and an in-memory `OperationHistory` Undo stack (`Ctrl+Z`).
- **Live Directory Watcher**: Integrated `notify` OS filesystem watching (`cmd_watch_dir` → `navera-dir-changed` event) so tabs auto-refresh when files change externally.
- **Context Menu & Native Shell Actions**: Added right-click Context Menu with Open, Open in Terminal (`wt.exe` / `cmd.exe`), Inline Rename (`F2`), Cut/Copy/Paste, Compress to ZIP, Native Windows Properties (`ShellExecuteExW`), and Move to Recycle Bin (`Delete`).
- **Inspector Image Previews & Sorting**: Added base64 image thumbnail previews (up to 2 MB) in Inspector, sortable columns (Name, Type, Size, Modified), editable path bar, and working frameless window controls (Minimize, Maximize, Close).

## [0.1.0] - 2026-12-30

### What's New
- Initial Phase 0 Rust Workspace (`navera-fs`, `navera-mft`, `navera-win32`, `navera-app`).
- Custom-branded Rust Installer, Uninstaller, and self-extracting Zstd packager (`navera-installer-core`, `navera-setup`, `navera-pack`).
- Custom GitHub Releases auto-updater with pre-update What's New changelog review (`custom_updater.rs`).
- Liquid Glass, Carbon Rust, and Arctic Light themes with live 5-slider surface customization.
- Tabbed File Explorer with List, Grid, Dual-Pane, live preview inspector, and `Ctrl+K` instant search.
