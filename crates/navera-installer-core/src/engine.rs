use crate::payload::extract_embedded;
use crate::process::stop_running_navera;
use crate::registry::{
    register_explorer_integration, register_uninstall_entry, remove_explorer_integration,
    remove_uninstall_entry, set_autostart_entry,
};
use crate::shortcuts::{create_shortcuts, remove_shortcuts};
use navera_win32::{enable_shell_replacement, restore_windows_shell};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path, PathBuf};

pub const INSTALL_MANIFEST_FILE: &str = "install-manifest.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallManifest {
    pub version: String,
    pub files: Vec<String>,
}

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

fn normalize_for_compare(p: &Path) -> String {
    p.to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_ascii_lowercase()
}

fn is_drive_root_or_empty(p: &Path) -> bool {
    let raw = p.to_string_lossy().trim().to_string();
    if raw.is_empty() {
        return true;
    }
    let trimmed = raw.trim_end_matches(['\\', '/']);
    if trimmed.is_empty() {
        return true;
    }
    // Windows drive roots like "C:" or "C:\"
    if trimmed.len() == 2 && trimmed.as_bytes()[0].is_ascii_alphabetic() && trimmed.as_bytes()[1] == b':' {
        return true;
    }
    p.parent().is_none()
}

fn is_forbidden_install_target(p: &Path) -> bool {
    if is_drive_root_or_empty(p) {
        return true;
    }
    let norm = normalize_for_compare(p);

    // Reject Windows system and shared top-level directories
    let forbidden_suffixes = [
        r":\windows",
        r":\windows\system32",
        r":\windows\syswow64",
        r":\program files",
        r":\program files (x86)",
        r":\programdata",
        r":\users",
    ];
    if forbidden_suffixes.iter().any(|s| norm.ends_with(s)) {
        return true;
    }

    // Reject user profile root and standard personal folders directly
    if let Ok(profile) = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")) {
        let prof = normalize_for_compare(Path::new(&profile));
        if norm == prof {
            return true;
        }
        for sub in [
            "desktop",
            "documents",
            "downloads",
            "pictures",
            "music",
            "videos",
            "appdata",
            r"appdata\local",
            r"appdata\roaming",
        ] {
            if norm == format!(r"{prof}\{sub}") {
                return true;
            }
        }
    }
    false
}

fn is_safe_manifest_rel_path(rel: &str) -> bool {
    let p = Path::new(rel);
    if p.is_absolute() || rel.is_empty() {
        return false;
    }
    for c in p.components() {
        match c {
            Component::Normal(_) => {}
            _ => return false,
        }
    }
    true
}

/// Validates the target installation directory and guarantees Navera never installs
/// directly into a drive root, system directory, user profile folder, or non-empty
/// unrelated directory (auto-appending a `Navera` subfolder for non-empty folders).
pub fn validate_and_normalize_install_dir(raw: &Path) -> Result<PathBuf, String> {
    if is_forbidden_install_target(raw) {
        return Err(format!(
            "Cannot install directly into system, drive-root, or profile folder '{}'. Choose a dedicated folder such as '{}'.",
            raw.display(),
            default_install_dir().display()
        ));
    }

    let already_navera = raw.join(INSTALL_MANIFEST_FILE).exists()
        || raw.join("navera-app.exe").exists()
        || raw
            .file_name()
            .map(|n| n.to_string_lossy().eq_ignore_ascii_case("navera"))
            .unwrap_or(false);

    if raw.exists() && !already_navera {
        let non_empty = fs::read_dir(raw)
            .map(|mut rd| rd.next().is_some())
            .unwrap_or(false);
        if non_empty {
            return Ok(raw.join("Navera"));
        }
    }
    Ok(raw.to_path_buf())
}

pub fn run_install(
    self_exe: &Path,
    opts: &InstallOptions,
    mut on_progress: impl FnMut(ProgressEvent),
) -> Result<(), String> {
    let dest = validate_and_normalize_install_dir(Path::new(&opts.install_dir))?;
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

    // Record exact installed files so uninstall only removes Navera-owned files
    let mut installed_files: BTreeSet<String> = manifest
        .entries
        .iter()
        .map(|e| e.relative_path.clone())
        .collect();
    installed_files.insert("navera-uninstall.exe".into());
    installed_files.insert(INSTALL_MANIFEST_FILE.into());
    let install_manifest = InstallManifest {
        version: manifest.version.clone(),
        files: installed_files.into_iter().collect(),
    };
    let manifest_json =
        serde_json::to_string_pretty(&install_manifest).map_err(|e| e.to_string())?;
    fs::write(dest.join(INSTALL_MANIFEST_FILE), manifest_json).map_err(|e| e.to_string())?;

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
            if navera_win32::shell_replace::shell_backup_path().exists() {
                let _ = restore_windows_shell();
            }
            register_explorer_integration(&app_exe, true)?;
            set_autostart_entry(&app_exe, opts.autostart, false);
        }
        InstallMode::FullShell => {
            on_progress(ProgressEvent {
                percent: 88,
                step: "Backing up Windows Shell & configuring Navera Shell...".into(),
            });
            register_explorer_integration(&app_exe, true)?;
            enable_shell_replacement(&app_exe, opts.disable_wsearch, false)?;
            // Do not also register HKCU\Run\Navera when Winlogon Shell already launches Navera
            set_autostart_entry(&app_exe, false, false);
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

/// Removes ONLY files owned by Navera (recorded in `install-manifest.json`, or the strict
/// known binary allowlist for legacy installs without a manifest). Never deletes unrelated
/// user files in `dest`.
pub fn remove_installed_files_only(dest: &Path) -> Result<usize, String> {
    if !dest.exists() {
        return Ok(0);
    }

    let manifest_path = dest.join(INSTALL_MANIFEST_FILE);
    let files_to_remove: Vec<String> = if manifest_path.exists() {
        let raw = fs::read_to_string(&manifest_path)
            .map_err(|e| format!("Failed to read install manifest: {e}"))?;
        let parsed: InstallManifest = serde_json::from_str(&raw)
            .map_err(|e| format!("Corrupt install manifest: {e}"))?;
        parsed.files
    } else {
        // Legacy fallback for pre-manifest installs: strict allowlist only, never wildcard
        vec![
            "navera-app.exe".into(),
            "navera-uninstall.exe".into(),
            INSTALL_MANIFEST_FILE.into(),
        ]
    };

    let mut removed = 0usize;
    let mut parent_dirs: BTreeSet<PathBuf> = BTreeSet::new();

    for rel in &files_to_remove {
        if !is_safe_manifest_rel_path(rel) {
            continue;
        }
        let target = dest.join(rel);
        if target.is_file() || target.symlink_metadata().map(|m| m.file_type().is_symlink()).unwrap_or(false) {
            let _ = fs::remove_file(&target);
            removed += 1;
            let mut cur = target.parent();
            while let Some(p) = cur {
                if p == dest {
                    break;
                }
                parent_dirs.insert(p.to_path_buf());
                cur = p.parent();
            }
        }
    }

    // Remove only empty subdirectories created for Navera files (deepest first)
    let mut dirs: Vec<PathBuf> = parent_dirs.into_iter().collect();
    dirs.sort_by_key(|d| std::cmp::Reverse(d.components().count()));
    for d in dirs {
        let _ = fs::remove_dir(&d);
    }

    // Remove install dir ONLY if completely empty (never remove_dir_all)
    let _ = fs::remove_dir(dest);
    Ok(removed)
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
        step: "Removing Navera program files (preserving unrelated files)...".into(),
    });
    remove_installed_files_only(&dest)?;

    on_progress(ProgressEvent {
        percent: 100,
        step: "Navera uninstalled cleanly and Windows Shell restored.".into(),
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_drive_roots_and_system_dirs() {
        assert!(validate_and_normalize_install_dir(Path::new("")).is_err());
        assert!(validate_and_normalize_install_dir(Path::new("C:\\")).is_err());
        assert!(validate_and_normalize_install_dir(Path::new("D:")).is_err());
        assert!(validate_and_normalize_install_dir(Path::new("C:\\Windows")).is_err());
        assert!(validate_and_normalize_install_dir(Path::new("C:\\Program Files")).is_err());
    }

    #[test]
    fn appends_navera_subfolder_for_non_empty_dir() {
        let base = std::env::temp_dir().join(format!("navera_nonempty_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        fs::write(base.join("personal.txt"), "do not delete").unwrap();

        let normalized = validate_and_normalize_install_dir(&base).unwrap();
        assert_eq!(normalized, base.join("Navera"));

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn uninstall_preserves_unrelated_user_files() {
        let base = std::env::temp_dir().join(format!("navera_uninst_safe_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();

        // Simulate Navera files + manifest + an unrelated personal file in the same directory
        fs::write(base.join("navera-app.exe"), b"bin").unwrap();
        fs::write(base.join("navera-uninstall.exe"), b"uninst").unwrap();
        fs::write(base.join("user_photo.jpg"), b"precious").unwrap();
        let manifest = InstallManifest {
            version: "0.1.1".into(),
            files: vec![
                "navera-app.exe".into(),
                "navera-uninstall.exe".into(),
                INSTALL_MANIFEST_FILE.into(),
            ],
        };
        fs::write(
            base.join(INSTALL_MANIFEST_FILE),
            serde_json::to_string_pretty(&manifest).unwrap(),
        )
        .unwrap();

        remove_installed_files_only(&base).unwrap();

        assert!(!base.join("navera-app.exe").exists());
        assert!(!base.join("navera-uninstall.exe").exists());
        assert!(!base.join(INSTALL_MANIFEST_FILE).exists());
        // Unrelated user file MUST remain completely intact
        assert_eq!(fs::read(base.join("user_photo.jpg")).unwrap(), b"precious");

        let _ = fs::remove_dir_all(&base);
    }
}
