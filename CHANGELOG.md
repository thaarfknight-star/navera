# Changelog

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
