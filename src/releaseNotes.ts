export interface ReleaseNote {
  version: string;
  date: string;
  highlights: string[];
}

export const CURRENT_VERSION = '0.2.2';

export const RELEASE_NOTES: ReleaseNote[] = [
  {
    version: '0.2.2',
    date: '2026-12-31',
    highlights: [
      'Removed Liquid Glass theme completely: Carbon Rust is now the default theme alongside Arctic Light, with automatic config migration and sleek themed scrollbars.',
      'Eliminated the square outer window border on Windows 11 using native DWM hardware rounded corners (DWMWA_WINDOW_CORNER_PREFERENCE) and borderless flush layout.',
      'Instant startup drive detection: parallelized Windows drive probing with a 600ms timeout for slow/offline network drives.',
      'Live parallel all-drive search: every local, removable, and mapped network drive indexes simultaneously in 2,500-entry streaming batches with live auto-updating search results.',
      'Automated full changelog publishing into every GitHub Tag and Release.',
    ],
  },
  {
    version: '0.2.1',
    date: '2026-12-30',
    highlights: [
      'Restored classic v0.1.1 transparent Liquid Glass look (removed native Acrylic/Mica backdrop tint and dark scrim).',
      'Full search across all local, removable, and mapped network drives plus all user/project folders with incremental drive-by-drive live indexing.',
      'Removed System Tray icon completely so closing the main window exits cleanly with no duplicate tray icons.',
      'Native Windows-like frameless window move and resize via 8 invisible edge/corner resize handles, titlebar dragging, and double-click maximize/restore.',
    ],
  },
  {
    version: '0.2.0',
    date: '2026-12-30',
    highlights: [
      'Data Safety & Protection: manifest-only uninstall (install-manifest.json), no-overwrite rename/create/ZIP, Recycle Bin Undo with confirmation, recursion guard, symlink-safe Copy/Move, removed dangerous Full Shell mode, update settings preservation, and pure-Rust verified updater (SHA-256 + optional minisign).',
      'Core Functionality: fixed image preview data URI, Windows HTML5 Drag & Drop, async window commands, uncapped MFT/walk search with top-k & debounce, System Tray + configurable hotkey fallback, Known Folders API, real drive labels, and atomic navigation.',
      'UI/UX & Accessibility: native Windows Acrylic/Mica vibrancy + readable Liquid Glass scrim, multi-select & keyboard navigation, inline New Folder rename, bidirectional Dual-Pane, collapsible Sidebar, EN/FA RTL toggle, and dynamic installer size.',
      'Architecture & Performance: modular frontend components with VirtualizedFileList for 50k+ file folders, strict CSP, path validation, constant-memory streaming ZIP, Vite 6 (0 npm audit vulnerabilities), and locked Cargo.lock builds.',
    ],
  },
  {
    version: '0.1.1',
    date: '2026-12-30',
    highlights: [
      'Fixed This PC / Folder opening the installer instead of Navera: shell replacement now registers navera-app.exe explicitly and updates automatically repair existing HKCU Folder entries.',
      'True transparent Liquid Glass: enabled native window transparency and removed the opaque gradient background so Liquid Glass floats cleanly over the desktop.',
      'Removed remaining SVG displacement filters from Navera Bar and Quick Launcher for smooth GPU-accelerated glass rendering.',
    ],
  },
  {
    version: '0.1.0',
    date: '2026-12-30',
    highlights: [
      'Liquid Glass, Carbon Rust, and Arctic Light themes with live 5-slider surface customizer (Border Radius, Frost, Blur, Refraction, Bezel Depth) and instant Reset.',
      'Complete Native File Explorer: Multi-tab List, Grid, and Dual-Pane views, Quick Access special folders, Cut/Copy/Paste, In-App Drag & Drop, Inline Rename (F2), 50-step Undo (Ctrl+Z), live OS directory watcher, Context Menu, Open in Terminal, Windows Properties, and live code/image Inspector.',
      'Direct Windows NTFS MFT / USN Journal search engine (with automatic fast-walk fallback), global Alt+Space Liquid Glass floating launcher, ext: filtering, and built-in zero-eval calculator.',
      'Reversible HKCU Windows Integration: installer asks whether to replace Windows File Explorer (Win+E) or install as a standalone app — reversible anytime in Settings or automatically on uninstall.',
      'Optional modular floating Navera Bar top dock and custom Rust self-extracting Installer, Uninstaller, and Pre-Update Changelog Auto-Updater.',
    ],
  },
];
