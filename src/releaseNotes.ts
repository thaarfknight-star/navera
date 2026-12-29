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
      'Initial Phase 0 architecture: modular Rust workspace (navera-fs, navera-mft, navera-win32, navera-app).',
      'Liquid Glass, Carbon Rust, and Arctic Light themes with live 5-slider surface customizer.',
      'Tabbed File Explorer with List, Grid, and Dual-Pane views plus live code/metadata inspector.',
      'Instant Ctrl+K NTFS search overlay with built-in zero-eval calculator.',
      'Custom Rust self-extracting Installer, Uninstaller, and Pre-Update Changelog Auto-Updater.',
    ],
  },
];
