# Changelog

## [0.2.2] - 2026-12-31

### Removed
- **Liquid Glass Theme Removed**: Completely removed the `liquid` theme across backend config, Settings, main Explorer, Navera Bar, and Quick Launcher. **Carbon Rust** is now the default theme alongside **Arctic Light**, and legacy configs with `theme: "liquid"` automatically migrate to `carbon`.

### Fixed & Improved
- **Zero Square Window Border (Native Windows 11 Rounded Corners)**: Switched frameless windows to `transparent: false` + `shadow: true`, removed outer CSS padding (`p-0`), and applied native Win32 `DwmSetWindowAttribute` (`DWMWA_WINDOW_CORNER_PREFERENCE = DWMWCP_ROUND` and `DWMWA_BORDER_COLOR = DWMWA_COLOR_NONE`) so corners clip smoothly in hardware with no square halo.
- **Instant Drive Detection on Startup**: Parallelized `list_drives()` across all logical drive letters with a 600ms timeout for network drives (`DRIVE_REMOTE`) so local drives appear within milliseconds and slow/offline network shares never block startup.
- **Live Parallel All-Drive Search**: Replaced sequential drive scanning with parallel per-drive streaming workers (`MftIndex::scan_volume_streaming`, 2,500-entry live batches) across all local, removable, and mapped network drives. Search results now populate immediately and refresh live while indexing continues (up to 80 matches per query).
- **Sleek Themed Scrollbars**: Replaced the default white system scrollbar with slim custom scrollbars matching Carbon Rust and Arctic Light.
- **Full Release Notes on GitHub Tags & Releases**: Added `scripts/extract_release_notes.py` and updated the release workflow so every GitHub Release & Tag carries the complete changelog.

## [0.2.1] - 2026-12-30

### Changed & Fixed
- **Classic Transparent Liquid Glass (`v0.1.1` Look)**: Removed `window-vibrancy` Acrylic/Mica backdrop tint and dark scrim; restored exact `v0.1.1` transparent Liquid Glass defaults (`radius: 28, frost: 0, blur: 0, refraction: 14, bezel: 50`) across the main window, Navera Bar, and Quick Launcher.
- **All-Drive & Network-Drive Search**: Expanded `list_drives()` to include fixed, removable, mapped network (`DRIVE_REMOTE`), and RAM drives; reduced search excludes to only `$Recycle.Bin` and `System Volume Information`; switched background indexing to incremental drive-by-drive merging so local drives become searchable immediately while network drives finish indexing right after.
- **No System Tray**: Removed `tray-icon` and `TrayIconBuilder` completely; closing the main window now exits cleanly (`app.exit(0)`) with no duplicate or residual tray icons.
- **Native Window Move & Resize**: Enabled `resizable: true` with 8 invisible edge/corner resize handles (`start_resize_dragging`), titlebar drag (`start_dragging`), and titlebar double-click maximize/restore.

## [0.2.0] - 2026-12-30

### Security & Data Safety (Phase 1)
- **Manifest-Only Uninstall & Safe Install Paths**: `navera-installer-core` now records every installed file in `install-manifest.json` and removes only manifest-tracked files on uninstall; blocks drive roots, system directories, and user profile roots, and nests into a `Navera` subfolder when a non-empty folder is chosen.
- **No Silent Overwrites or Destructive Undos**: `rename_item` rejects existing targets (allowing case-only renames), invalid Windows characters, reserved device names (`CON`, `NUL`, etc.), and path traversal (`..`, `/`, `\`). `create_folder` uses `create_dir` instead of `create_dir_all`, and Undo moves created/copied items to Recycle Bin with confirmation if contents changed.
- **Copy/Move/ZIP Safety**: Canonicalized self/descendant recursion guard for Copy/Move; strict error propagation and symlink-safe cross-drive Move; atomic `create_new(true)` ZIP creation; `unique_dest` errors cleanly after 999 collisions.
- **Removed Dangerous Full Shell Mode**: Removed Winlogon Shell replacement from Installer and Settings while preserving safe per-user HKCU `Replace File Explorer (Win+E)` and a legacy Restore button for existing users.
- **Update Preservation & Verified Pure-Rust Updater**: Updating preserves existing shortcuts, autostart, and `ReplaceExplorer` state. Replaced `curl` in `custom_updater.rs` with pure-Rust `ureq`, randomized temp folders, real network error reporting, mandatory `SHA256SUMS.txt` verification, and `verify_minisign` support.

### Core Functionality (Phase 2)
- **Image Previews & Windows Drag-and-Drop**: Fixed double `data:<mime>;base64,` prefix in image previews and set `dragDropEnabled: false` in Tauri v2 so HTML5 Drag & Drop works on Windows.
- **Async Window Commands**: Converted `cmd_toggle_launcher`, `cmd_toggle_bar`, `cmd_focus_main`, and `cmd_open_in_explorer` to `async fn` to avoid WebView2 deadlocks.
- **Search & MFT Improvements**: Removed arbitrary 40k/60k/depth-5 caps, fixed orphaned MFT parent resolution, precomputed lowercase search fields, switched to top-k selection, added incremental watcher updates, and added frontend debounce + request ID guards.
- **System Tray, Hotkey Fallback & Known Folders**: Added native System Tray icon, hide-to-tray on close, `ensure_main_window`, launcher blur auto-close, configurable hotkey with fallback, Windows Known Folders API (`SHGetKnownFolderPath`), real drive volume labels (`GetVolumeInformationW`), Windows hidden/system attribute filtering, and atomic `navigateTo`.

### UI/UX & Accessibility (Phase 3)
- **Readable Liquid Glass & Native Vibrancy**: Integrated `window-vibrancy` (Acrylic/Mica/Blur fallback on Windows) with a dark-frosted scrim ensuring `>= 4.5:1` contrast over both pure white and pure black desktops.
- **File Explorer Ergonomics**: Removed auto-selection of the first item, guarded global shortcuts when modals are open, preserved native `Ctrl+C` text copy, added multi-select (`Ctrl`/`Shift`/`Ctrl+A`), keyboard navigation (`Arrows`/`Enter`/`Backspace`/type-ahead), inline New Folder rename, and bidirectional Dual-Pane (`← Copy` / `← Move`, Up, editable path).
- **Settings, Responsive Layout & RTL**: Reset persists via `saveConfig`, slider saves are debounced (250ms), `barVisible` syncs via `cmd_is_bar_open`, theme updates broadcast live to Bar & Launcher, removed `trim_working_set`, added collapsible Sidebar and responsive 820×540 columns, added `EN / فا` RTL toggle, `dir="auto"`, ARIA roles, `.nav-hover` for Arctic Light, and dynamic installer size from embedded manifest.

### Architecture, Security & Performance (Phase 4)
- **Modular Frontend & List Virtualization**: Decomposed `App.tsx` into `VirtualizedFileList`, `DualPaneView`, `InspectorPanel`, `SettingsDrawer`, `SearchOverlay`, `ContextMenu`, `UpdateModal`, and `utils/i18n.ts`; list view virtualizes rows for smooth scrolling on 50,000+ file folders.
- **CSP, Path Validation & Streaming ZIP**: Added strict Content Security Policy to `tauri.conf.json`, path validation (`validate_path`) in `navera-fs`, and constant-memory streaming ZIP (`BufReader` + `io::copy`).
- **Dependencies & Regression Tests**: Upgraded Vite to `^6.4.3` (0 `npm audit` vulnerabilities) and expanded Rust regression test coverage across `navera-fs` and `navera-installer-core`.

## [0.1.1] - 2026-12-30

### Fixed
- **This PC / Folder Handler Bug**: Fixed installer registering the setup executable instead of `navera-app.exe`.
- **Transparent Liquid Glass**: Enabled `transparent: true` on the main, launcher, and bar windows.

## [0.1.0] - 2026-12-30

### Initial Release
- Initial Rust + Tauri v2 Windows File Explorer with Liquid Glass, Carbon Rust, and Arctic Light themes, NTFS/walk search, `Navera Bar`, and custom Rust installer/uninstaller/updater.
