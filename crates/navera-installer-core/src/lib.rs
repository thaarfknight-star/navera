pub mod crypto;
pub mod engine;
pub mod payload;
pub mod process;
pub mod registry;
pub mod shortcuts;

use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::path::PathBuf;

pub use engine::{
    default_install_dir, remove_installed_files_only, run_install, run_uninstall,
    validate_and_normalize_install_dir, InstallManifest, InstallMode, InstallOptions,
    ProgressEvent, UninstallOptions, INSTALL_MANIFEST_FILE,
};
pub use payload::{extract_embedded, pack_files, read_embedded_manifest, PayloadEntry, PayloadManifest, PAYLOAD_MAGIC};
pub use process::{free_disk_space_bytes, stop_running_navera};
pub use registry::{is_autostart_enabled, read_installed_version};
pub use shortcuts::{desktop_shortcut_exists, start_menu_shortcut_exists};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SetupMode {
    Install,
    Installed,
    Update,
    Uninstall,
}

#[derive(Debug, Clone, Default)]
pub struct CliArgs {
    pub silent: bool,
    pub update: bool,
    pub uninstall: bool,
    pub install_dir: Option<PathBuf>,
    pub no_desktop: bool,
    pub no_autostart: bool,
    pub remove_data: bool,
    pub relaunched_from_temp: bool,
}

pub fn parse_cli_args<I: IntoIterator<Item = String>>(args: I) -> CliArgs {
    let mut parsed = CliArgs::default();
    let mut iter = args.into_iter().skip(1);
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "/S" | "/s" | "--silent" => parsed.silent = true,
            "--update" => parsed.update = true,
            "--uninstall" => parsed.uninstall = true,
            "--no-desktop" => parsed.no_desktop = true,
            "--no-autostart" => parsed.no_autostart = true,
            "--remove-data" => parsed.remove_data = true,
            "--from-temp" => parsed.relaunched_from_temp = true,
            "--dir" => {
                if let Some(dir) = iter.next() {
                    parsed.install_dir = Some(PathBuf::from(dir));
                }
            }
            _ => {}
        }
    }
    parsed
}

pub fn compare_semver(a: &str, b: &str) -> Ordering {
    let parse = |s: &str| -> (u64, u64, u64) {
        let clean = s
            .trim()
            .trim_start_matches('v')
            .split('-')
            .next()
            .unwrap_or("");
        let mut parts = clean.split('.').map(|p| p.parse::<u64>().unwrap_or(0));
        (
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
        )
    };
    parse(a).cmp(&parse(b))
}

pub fn detect_setup_mode(
    cli: &CliArgs,
    installed_ver: Option<&str>,
    bundled_ver: &str,
) -> SetupMode {
    if cli.uninstall {
        return SetupMode::Uninstall;
    }
    if cli.update {
        return SetupMode::Update;
    }
    match installed_ver {
        None => SetupMode::Install,
        Some(iv) => match compare_semver(iv, bundled_ver) {
            Ordering::Less => SetupMode::Update,
            Ordering::Equal | Ordering::Greater => SetupMode::Installed,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_and_mode_detection_work() {
        let cli = parse_cli_args([
            "Navera-Setup.exe".into(),
            "/S".into(),
            "--dir".into(),
            r"C:\Apps\Navera".into(),
        ]);
        assert!(cli.silent);
        assert_eq!(cli.install_dir, Some(PathBuf::from(r"C:\Apps\Navera")));
        assert_eq!(detect_setup_mode(&cli, None, "0.1.0"), SetupMode::Install);
        assert_eq!(
            detect_setup_mode(&cli, Some("0.1.0"), "0.1.0"),
            SetupMode::Installed
        );
        assert_eq!(
            detect_setup_mode(&cli, Some("0.1.0"), "0.2.0"),
            SetupMode::Update
        );
    }
}
