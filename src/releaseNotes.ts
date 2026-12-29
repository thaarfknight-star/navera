export interface ReleaseNote {
  version: string;
  date: string;
  highlights: string[];
}

export const CURRENT_VERSION = '0.1.0';

export const RELEASE_NOTES: ReleaseNote[] = [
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
