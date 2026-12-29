export interface ReleaseNote {
  version: string;
  date: string;
  highlights: string[];
}

export const CURRENT_VERSION = '0.5.0';

export const RELEASE_NOTES: ReleaseNote[] = [
  {
    version: '0.5.0',
    date: '2026-12-30',
    highlights: [
      'Phase 4 Automated Windows Release Pipeline: tag-triggered GitHub Actions workflow (.github/workflows/release.yml) builds release binaries, packs a single self-extracting Navera-Setup-<version>-x64.exe via navera-pack, generates SHA256SUMS.txt, and publishes GitHub Releases automatically.',
      'Optional Modular Navera Bar: sleek floating Liquid Glass top dock (#bar) with quick search trigger, Desktop/Downloads/Documents shortcuts, and live clock — toggleable from Settings.',
      'Release-ready custom-protocol bundling across navera-app and navera-setup.',
    ],
  },
  {
    version: '0.4.0',
    date: '2026-12-30',
    highlights: [
      'Phase 3 Reversible Windows Shell Context Menu: one-click HKCU toggle registers "Open in Navera" on folders, folder backgrounds, and drives (zero admin rights required).',
      'Reversible Default Explorer (Win+E) Override: HKCU-only Folder handler with automatic backup & one-click restore to stock Windows Explorer.',
      'CLI Folder Launch: launching Navera with a folder path opens directly into that location.',
      'In-App Drag & Drop: drag files and folders onto target folders, Quick Access, Drives, or the Dual-Pane view (Move by default, hold Ctrl to Copy, full Ctrl+Z Undo support).',
    ],
  },
  {
    version: '0.3.0',
    date: '2026-12-30',
    highlights: [
      'Phase 2 Real NTFS MFT / USN Journal Engine: direct Windows raw volume enumeration (FSCTL_QUERY_USN_JOURNAL + FSCTL_ENUM_USN_DATA) with automatic fast-walk fallback when non-elevated.',
      'Global Alt+Space Floating Search Launcher: native Win32 RegisterHotKey listener opens a frameless Liquid Glass floating launcher from anywhere in Windows.',
      'Upgraded Search & Calculator: multi-token matching, extension filters (ext:rs, *.pdf), power (^) & modulo (%) calculator, and keyboard navigation (Up/Down/Enter/Ctrl+Enter).',
      'Background Startup Indexing & Live Stats: warm NTFS index on startup with NTFS MFT vs Walk badge and one-click Re-index.',
    ],
  },
  {
    version: '0.2.0',
    date: '2026-12-30',
    highlights: [
      'Phase 1 Complete Native File Explorer: Quick Access special folders (Desktop, Downloads, Documents, Pictures, Music, Videos) in sidebar.',
      'Full file operations with Cut/Copy/Paste, Move (with cross-drive fallback), inline Rename (F2), and 50-step Undo stack (Ctrl+Z).',
      'Live OS directory watcher (notify) auto-refreshing open tabs on external file changes.',
      'Right-click Context Menu with Open, Open in Terminal (Windows Terminal / cmd), Rename, Cut/Copy/Paste, Compress ZIP, Windows Properties, and Recycle Bin.',
      'Sortable columns (Name, Type, Size, Modified), editable address bar, live image thumbnail preview in Inspector, and working frameless window controls.',
    ],
  },
  {
    version: '0.1.0',
    date: '2026-12-30',
    highlights: [
      'Initial Phase 0 architecture: modular Rust workspace (navera-fs, navera-mft, navera-win32, navera-app).',
      'Liquid Glass, Carbon Rust, and Arctic Light themes with live 5-slider surface customizer.',
      'Tabbed File Explorer with List, Grid, and Dual-Pane views plus live code/metadata inspector.',
      'Instant Ctrl+K NTFS search overlay with built-in zero-eval calculator.',
      'Custom Rust self-extracting Installer, Uninstaller, and Pre-Update Changelog Auto-Updater.',
    ],
  },
];
