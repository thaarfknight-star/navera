use std::path::Path;

pub const UNINSTALL_REG_SUBKEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Navera";

#[cfg(windows)]
const CTX_DIR_KEY: &str = r"Software\Classes\Directory\shell\OpenInNavera";
#[cfg(windows)]
const CTX_BG_KEY: &str = r"Software\Classes\Directory\Background\shell\OpenInNavera";
#[cfg(windows)]
const CTX_DRIVE_KEY: &str = r"Software\Classes\Drive\shell\OpenInNavera";
#[cfg(windows)]
const DEFAULT_FOLDER_CMD_KEY: &str = r"Software\Classes\Folder\shell\open\command";
#[cfg(windows)]
const RUN_HKCU: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
#[cfg(windows)]
const BACKUP_VALUE_NAME: &str = "NaveraPreviousCommand";
#[cfg(windows)]
const MARKER_VALUE_NAME: &str = "NaveraManaged";

/// Reads currently installed Navera `(version, install_dir)` from HKCU Uninstall registry.
pub fn read_installed_version() -> Option<(String, String)> {
    #[cfg(windows)]
    {
        use winreg::enums::{HKEY_CURRENT_USER, KEY_READ};
        use winreg::RegKey;

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let key = hkcu.open_subkey_with_flags(UNINSTALL_REG_SUBKEY, KEY_READ).ok()?;
        let ver: String = key.get_value("DisplayVersion").ok()?;
        let dir: String = key.get_value("InstallLocation").unwrap_or_default();
        Some((ver, dir))
    }
    #[cfg(not(windows))]
    {
        None
    }
}


pub fn is_autostart_enabled() -> bool {
    #[cfg(windows)]
    {
        use winreg::enums::{HKEY_CURRENT_USER, KEY_READ};
        use winreg::RegKey;

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok(key) = hkcu.open_subkey_with_flags(RUN_HKCU, KEY_READ) {
            return key.get_value::<String, _>("Navera").is_ok()
                || key.get_value::<String, _>("NaveraShell").is_ok();
        }
        false
    }
    #[cfg(not(windows))]
    {
        false
    }
}

pub fn set_autostart_entry(app_exe: &Path, enabled: bool, shell_mode: bool) {
    #[cfg(windows)]
    {
        use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
        use winreg::RegKey;

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if enabled {
            if let Ok((key, _)) = hkcu.create_subkey(RUN_HKCU) {
                let exe = app_exe.to_string_lossy().to_string();
                let cmd = if shell_mode {
                    format!(r#""{exe}" --shell"#)
                } else {
                    format!(r#""{exe}""#)
                };
                let _ = key.set_value("Navera", &cmd);
            }
        } else if let Ok(key) = hkcu.open_subkey_with_flags(RUN_HKCU, KEY_READ | KEY_WRITE) {
            let _ = key.delete_value("Navera");
            let _ = key.delete_value("NaveraShell");
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (app_exe, enabled, shell_mode);
    }
}

pub fn register_uninstall_entry(
    install_dir: &Path,
    version: &str,
    estimated_kb: u32,
) -> Result<(), String> {
    #[cfg(windows)]
    {
        use winreg::enums::HKEY_CURRENT_USER;
        use winreg::RegKey;

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let (key, _) = hkcu
            .create_subkey(UNINSTALL_REG_SUBKEY)
            .map_err(|e| format!("Registry write failed: {e}"))?;

        let uninstaller = install_dir.join("navera-uninstall.exe");
        let app_exe = install_dir.join("navera-app.exe");
        let _ = key.set_value("DisplayName", &"Navera");
        let _ = key.set_value("DisplayVersion", &version);
        let _ = key.set_value("Publisher", &"Taha Arefi");
        let _ = key.set_value("URLInfoAbout", &"https://github.com/thaarfknight-star/navera");
        let _ = key.set_value("InstallLocation", &install_dir.to_string_lossy().to_string());
        let _ = key.set_value("DisplayIcon", &app_exe.to_string_lossy().to_string());
        let _ = key.set_value(
            "UninstallString",
            &format!("\"{}\" --uninstall", uninstaller.display()),
        );
        let _ = key.set_value("EstimatedSize", &estimated_kb);
        let _ = key.set_value("NoModify", &1u32);
        let _ = key.set_value("NoRepair", &0u32);
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (install_dir, version, estimated_kb);
        Ok(())
    }
}

pub fn register_explorer_integration(
    app_exe: &Path,
    replace_file_explorer: bool,
) -> Result<(), String> {
    #[cfg(windows)]
    {
        use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
        use winreg::RegKey;

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let exe = app_exe.to_string_lossy().to_string();

        // Always add reversible "Open in Navera" context menu on folders, backgrounds & drives
        let targets = [
            (CTX_DIR_KEY, format!(r#""{exe}" "%1""#)),
            (CTX_BG_KEY, format!(r#""{exe}" "%V""#)),
            (CTX_DRIVE_KEY, format!(r#""{exe}" "%1""#)),
        ];
        for (sub, cmd) in targets {
            let (key, _) = hkcu
                .create_subkey(sub)
                .map_err(|e| format!("Failed to register context menu ({sub}): {e}"))?;
            let _ = key.set_value("", &"Open in Navera");
            let _ = key.set_value("Icon", &exe);
            let (cmd_key, _) = key
                .create_subkey("command")
                .map_err(|e| format!("Failed to register command ({sub}): {e}"))?;
            let _ = cmd_key.set_value("", &cmd);
        }

        if replace_file_explorer {
            let (key, _) = hkcu
                .create_subkey(DEFAULT_FOLDER_CMD_KEY)
                .map_err(|e| format!("Failed to set default explorer override: {e}"))?;
            if key.get_value::<u32, _>(MARKER_VALUE_NAME).unwrap_or(0) != 1 {
                if let Ok(prev) = key.get_value::<String, _>("") {
                    let _ = key.set_value(BACKUP_VALUE_NAME, &prev);
                }
            }
            let cmd = format!(r#""{exe}" "%1""#);
            key.set_value("", &cmd).map_err(|e| e.to_string())?;
            key.set_value("DelegateExecute", &"")
                .map_err(|e| e.to_string())?;
            key.set_value(MARKER_VALUE_NAME, &1u32)
                .map_err(|e| e.to_string())?;
        } else if let Ok(key) =
            hkcu.open_subkey_with_flags(DEFAULT_FOLDER_CMD_KEY, KEY_READ | KEY_WRITE)
        {
            if key.get_value::<u32, _>(MARKER_VALUE_NAME).unwrap_or(0) == 1 {
                if let Ok(prev) = key.get_value::<String, _>(BACKUP_VALUE_NAME) {
                    let _ = key.set_value("", &prev);
                    let _ = key.delete_value(BACKUP_VALUE_NAME);
                    let _ = key.delete_value(MARKER_VALUE_NAME);
                    let _ = key.delete_value("DelegateExecute");
                } else {
                    drop(key);
                    let _ = hkcu.delete_subkey_all(DEFAULT_FOLDER_CMD_KEY);
                }
            }
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (app_exe, replace_file_explorer);
        Ok(())
    }
}

pub fn remove_explorer_integration() {
    #[cfg(windows)]
    {
        use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
        use winreg::RegKey;

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        for sub in [CTX_DIR_KEY, CTX_BG_KEY, CTX_DRIVE_KEY] {
            let _ = hkcu.delete_subkey_all(sub);
        }
        if let Ok(key) = hkcu.open_subkey_with_flags(DEFAULT_FOLDER_CMD_KEY, KEY_READ | KEY_WRITE) {
            if key.get_value::<u32, _>(MARKER_VALUE_NAME).unwrap_or(0) == 1 {
                if let Ok(prev) = key.get_value::<String, _>(BACKUP_VALUE_NAME) {
                    let _ = key.set_value("", &prev);
                    let _ = key.delete_value(BACKUP_VALUE_NAME);
                    let _ = key.delete_value(MARKER_VALUE_NAME);
                    let _ = key.delete_value("DelegateExecute");
                } else {
                    drop(key);
                    let _ = hkcu.delete_subkey_all(DEFAULT_FOLDER_CMD_KEY);
                }
            }
        }
        if let Ok(key) = hkcu.open_subkey_with_flags(RUN_HKCU, KEY_READ | KEY_WRITE) {
            let _ = key.delete_value("Navera");
            let _ = key.delete_value("NaveraShell");
        }
    }
}

pub fn remove_uninstall_entry() -> Result<(), String> {
    #[cfg(windows)]
    {
        use winreg::enums::HKEY_CURRENT_USER;
        use winreg::RegKey;

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let _ = hkcu.delete_subkey_all(UNINSTALL_REG_SUBKEY);
        Ok(())
    }
    #[cfg(not(windows))]
    {
        Ok(())
    }
}
