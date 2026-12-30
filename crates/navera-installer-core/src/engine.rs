use crate::payload::extract_embedded;
use crate::process::stop_running_navera;
use crate::registry::{
    register_explorer_integration, register_uninstall_entry, remove_explorer_integration,
    remove_uninstall_entry, set_autostart_entry,
};
use crate::shortcuts::{create_shortcuts, remove_shortcuts};
use navera_win32::{enable_shell_replacement, restore_windows_shell};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum InstallMode {
    #[default]
    Standalone,
    ReplaceExplorer,
    FullShell,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallOptions {
    pub install_dir: String,
    pub create_desktop_shortcut: bool,
    pub create_start_menu_shortcut: bool,
    #[serde(default)]
    pub autostart: bool,
    #[serde(default)]
    pub install_mode: InstallMode,
    #[serde(default)]
    pub disable_wsearch: bool,
    pub launch_after_install: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UninstallOptions {
    pub install_dir: String,
    pub remove_user_settings: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressEvent {
    pub percent: u8,
    pub step: String,
}

pub fn default_install_dir() -> PathBuf {
    #[cfg(windows)]
    {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            return PathBuf::from(local).join("Programs").join("Navera");
        }
    }
    std::env::temp_dir().join("Navera")
}

pub fn run_install(
    self_exe: &Path,
    opts: &InstallOptions,
    mut on_progress: impl FnMut(ProgressEvent),
) -> Result<(), String> {
    let dest = PathBuf::from(&opts.install_dir);
    on_progress(ProgressEvent {
        percent: 10,
        step: "Stopping running Navera instances...".into(),
    });
    let _ = stop_running_navera();

    on_progress(ProgressEvent {
        percent: 22,
        step: "Extracting & verifying signed payload...".into(),
    });
    let manifest = extract_embedded(self_exe, &dest, |name, idx, total| {
        let pct = 22 + ((idx * 48) / total.max(1)) as u8;
        on_progress(ProgressEvent {
            percent: pct.min(70),
            step: format!("Installing {name} ({idx}/{total})..."),
        });
    })?;

    on_progress(ProgressEvent {
        percent: 76,
        step: "Installing Navera Uninstaller...".into(),
    });
    let uninstaller_dest = dest.join("navera-uninstall.exe");
    if self_exe != uninstaller_dest {
        fs::copy(self_exe, &uninstaller_dest).map_err(|e| e.to_string())?;
    }

    on_progress(ProgressEvent {
        percent: 82,
        step: "Registering Windows Apps & Features entry...".into(),
    });
    let total_kb: u32 =
        (manifest.entries.iter().map(|e| e.raw_len).sum::<u64>() / 1024).max(1024) as u32;
    register_uninstall_entry(&dest, &manifest.version, total_kb)?;

    let app_exe = dest.join("navera-app.exe");
    match opts.install_mode {
        InstallMode::Standalone => {
            on_progress(ProgressEvent {
                percent: 88,
                step: "Configuring standalone app & shell context menu...".into(),
            });
            if navera_win32::shell_replace::shell_backup_path().exists() {
                let _ = restore_windows_shell();
            }
            register_explorer_integration(&app_exe, false)?;
            set_autostart_entry(&app_exe, opts.autostart, false);
        }
        InstallMode::ReplaceExplorer => {
            on_progress(ProgressEvent {
                percent: 88,
                step: "Setting Navera as default File Explorer (Win+E, reversible)...".into(),
            });
            let _ = restore_windows_shell();
            register_explorer_integration(&app_exe, true)?;
            set_autostart_entry(&app_exe, opts.autostart, false);
        }
        InstallMode::FullShell => {
            on_progress(ProgressEvent {
                percent: 88,
                step: "Backing up Windows Shell & configuring Navera Shell + services...".into(),
            });
            register_explorer_integration(&app_exe, true)?;
            let _ = enable_shell_replacement(&app_exe, opts.disable_wsearch, false);
            set_autostart_entry(&app_exe, true, true);
        }
    }

    on_progress(ProgressEvent {
        percent: 94,
        step: "Creating shortcuts...".into(),
    });
    create_shortcuts(
        &dest,
        opts.create_desktop_shortcut,
        opts.create_start_menu_shortcut,
    )?;

    if opts.launch_after_install && app_exe.exists() {
        let mut cmd = std::process::Command::new(&app_exe);
        if opts.install_mode == InstallMode::FullShell {
            cmd.arg("--shell");
        }
        let _ = cmd.spawn();
    }

    on_progress(ProgressEvent {
        percent: 100,
        step: "Navera installed successfully!".into(),
    });
    Ok(())
}

pub fn run_uninstall(
    opts: &UninstallOptions,
    mut on_progress: impl FnMut(ProgressEvent),
) -> Result<(), String> {
    let dest = PathBuf::from(&opts.install_dir);
    on_progress(ProgressEvent {
        percent: 15,
        step: "Stopping running Navera processes...".into(),
    });
    let _ = stop_running_navera();

    on_progress(ProgressEvent {
        percent: 38,
        step: "Restoring Windows Shell, Explorer & services from backup...".into(),
    });
    let _ = restore_windows_shell();
    remove_explorer_integration();
    let _ = remove_shortcuts();
    let _ = remove_uninstall_entry();

    if opts.remove_user_settings {
        on_progress(ProgressEvent {
            percent: 65,
            step: "Removing saved themes & user configuration...".into(),
        });
        #[cfg(windows)]
        if let Ok(appdata) = std::env::var("APPDATA") {
            let _ = fs::remove_dir_all(PathBuf::from(appdata).join("Navera"));
        }
    }

    on_progress(ProgressEvent {
        percent: 85,
        step: "Cleaning installation directory...".into(),
    });
    if dest.exists() {
        for entry in fs::read_dir(&dest).into_iter().flatten().flatten() {
            let p = entry.path();
            if p.is_dir() {
                let _ = fs::remove_dir_all(&p);
            } else {
                let _ = fs::remove_file(&p);
            }
        }
        let _ = fs::remove_dir(&dest);
    }

    on_progress(ProgressEvent {
        percent: 100,
        step: "Navera uninstalled cleanly and Windows Shell restored.".into(),
    });
    Ok(())
}
