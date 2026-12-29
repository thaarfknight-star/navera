<p align="center">
  <img src="assets/navera-banner.png" alt="Navera Banner" width="760" />
</p>

<h1 align="center">Navera</h1>

<p align="center">
  <strong>Blazing-fast native Rust File Explorer &amp; modular Windows Shell with Liquid Glass UI, instant NTFS search, and a custom Rust Installer / Updater / Uninstaller.</strong>
</p>

## Highlights

- **Modular Rust Workspace (Built From Scratch):** `navera-fs` (file operations, Recycle Bin, ZIP compression), `navera-mft` (instant search & built-in calculator), `navera-win32` (Windows shell integration & config), and `navera-app` (Tauri v2 desktop frontend).
- **Liquid Glass, Carbon Rust & Arctic Light Themes:** Zero-background transparent Liquid Glass with live optical refraction (`#lg-filter`) and 5 real-time surface sliders (**Border Radius**, **Frost**, **Blur**, **Refraction**, **Bezel Depth**) across every theme.
- **Tabbed & Dual-Pane Navigation:** Multi-tab browsing, List / Grid / Dual-Pane split view, and live code/file inspector.
- **Custom Branded Rust Installer, Updater & Uninstaller:** Self-extracting Zstd packager (`navera-pack` + `navera-setup`), SHA-256 integrity verification, clean Windows Apps & Features registration, full reversible uninstaller, and a pre-update **What's New** changelog modal.

## Workspace Layout

```text
navera/
├── crates/
│   ├── navera-fs/              # Native filesystem, drives, previews, Recycle Bin, ZIP
│   ├── navera-mft/             # Instant search index & safe arithmetic calculator
│   ├── navera-win32/           # Windows shell integration & persistent config
│   ├── navera-installer-core/  # Custom Zstd payload packer, SHA-256/Minisign, registry & shortcuts
│   ├── navera-setup/           # Custom-branded Navera Setup & Uninstall GUI
│   └── navera-app/             # Tauri v2 desktop app + pre-update changelog updater
├── src/                        # React + TypeScript + Tailwind Liquid Glass UI
├── assets/                     # Official Navera icon & banner
└── scripts/                    # Version check & sync helpers
```

## Development

```bash
npm install
npm run dev
```

For full desktop builds (Windows 10/11 x64):

```bash
npm run build
cargo build --release --workspace
```

## License

Dual-licensed under **MIT** or **Apache-2.0**.
