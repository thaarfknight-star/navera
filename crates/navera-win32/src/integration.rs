use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowsIntegrationStatus {
    pub context_menu_enabled: bool,
    pub default_explorer_enabled: bool,
    pub exe_path: String,
}

/// Parses an optional initial folder path from CLI arguments (e.g. from "Open in Navera").
pub fn parse_initial_dir_arg<I, S>(args: I) -> Option<String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    for arg in args.into_iter().skip(1) {
        let raw = arg.as_ref().trim().trim_matches('"');
        if raw.is_empty() || raw.starts_with('-') {
            continue;
        }
        let p = Path::new(raw);
        if p.is_dir() {
            return Some(raw.to_string());
        }
        if p.is_file() {
            if let Some(parent) = p.parent() {
                return Some(parent.to_string_lossy().to_string());
            }
        }
    }
    None
}

fn current_exe_string() -> String {
    std::env::current_exe()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| "navera.exe".to_string())
}

#[cfg(windows)]
mod win_impl {
    use super::{current_exe_string, WindowsIntegrationStatus};
    use std::path::Path;
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ};
    use winreg::RegKey;

    const CTX_DIR_KEY: &str = r"Software\Classes\Directory\shell\OpenInNavera";
    const CTX_BG_KEY: &str = r"Software\Classes\Directory\Background\shell\OpenInNavera";
    const CTX_DRIVE_KEY: &str = r"Software\Classes\Drive\shell\OpenInNavera";
    const DEFAULT_FOLDER_CMD_KEY: &str = r"Software\Classes\Folder\shell\open\command";
    const BACKUP_VALUE_NAME: &str = "NaveraPreviousCommand";
    const MARKER_VALUE_NAME: &str = "NaveraManaged";

    pub fn get_status() -> WindowsIntegrationStatus {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let context_menu_enabled = hkcu.open_subkey_with_flags(CTX_DIR_KEY, KEY_READ).is_ok();
        let default_explorer_enabled = hkcu
            .open_subkey_with_flags(DEFAULT_FOLDER_CMD_KEY, KEY_READ)
            .and_then(|k| k.get_value::<u32, _>(MARKER_VALUE_NAME))
            .map(|v| v == 1)
            .unwrap_or(false);

        WindowsIntegrationStatus {
            context_menu_enabled,
            default_explorer_enabled,
            exe_path: current_exe_string(),
        }
    }

    pub fn set_context_menu_for_exe(
        exe_path: &Path,
        enabled: bool,
    ) -> Result<WindowsIntegrationStatus, String> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if enabled {
            let exe = exe_path.to_string_lossy().to_string();
            let targets = [
                (CTX_DIR_KEY, format!(r#""{exe}" "%1""#)),
                (CTX_BG_KEY, format!(r#""{exe}" "%V""#)),
                (CTX_DRIVE_KEY, format!(r#""{exe}" "%1""#)),
            ];
            for (sub, cmd) in targets {
                let (key, _) = hkcu
                    .create_subkey(sub)
                    .map_err(|e| format!("Failed to register context menu ({sub}): {e}"))?;
                key.set_value("", &"Open in Navera")
                    .map_err(|e| e.to_string())?;
                key.set_value("Icon", &exe).map_err(|e| e.to_string())?;

                let (cmd_key, _) = key
                    .create_subkey("command")
                    .map_err(|e| e.to_string())?;
                cmd_key.set_value("", &cmd).map_err(|e| e.to_string())?;
            }
        } else {
            for sub in [CTX_DIR_KEY, CTX_BG_KEY, CTX_DRIVE_KEY] {
                let _ = hkcu.delete_subkey_all(sub);
            }
        }
        Ok(get_status())
    }

    /// Reversible HKCU-only default Folder/Win+E handler.
    /// Never touches HKLM; backs up any existing HKCU override and restores cleanly when disabled.
    pub fn set_default_explorer_for_exe(
        exe_path: &Path,
        enabled: bool,
    ) -> Result<WindowsIntegrationStatus, String> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if enabled {
            let exe = exe_path.to_string_lossy().to_string();
            let (key, _) = hkcu
                .create_subkey(DEFAULT_FOLDER_CMD_KEY)
                .map_err(|e| format!("Failed to register default explorer override: {e}"))?;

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
        } else if let Ok(key) = hkcu.open_subkey_with_flags(
            DEFAULT_FOLDER_CMD_KEY,
            winreg::enums::KEY_READ | winreg::enums::KEY_WRITE,
        ) {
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
        Ok(get_status())
    }
}

pub fn get_integration_status() -> WindowsIntegrationStatus {
    #[cfg(windows)]
    {
        win_impl::get_status()
    }
    #[cfg(not(windows))]
    {
        WindowsIntegrationStatus {
            context_menu_enabled: false,
            default_explorer_enabled: false,
            exe_path: current_exe_string(),
        }
    }
}

pub fn set_context_menu_for_exe(
    exe_path: &Path,
    enabled: bool,
) -> Result<WindowsIntegrationStatus, String> {
    #[cfg(windows)]
    {
        win_impl::set_context_menu_for_exe(exe_path, enabled)
    }
    #[cfg(not(windows))]
    {
        Ok(WindowsIntegrationStatus {
            context_menu_enabled: enabled,
            default_explorer_enabled: false,
            exe_path: exe_path.to_string_lossy().to_string(),
        })
    }
}

pub fn set_default_explorer_for_exe(
    exe_path: &Path,
    enabled: bool,
) -> Result<WindowsIntegrationStatus, String> {
    #[cfg(windows)]
    {
        win_impl::set_default_explorer_for_exe(exe_path, enabled)
    }
    #[cfg(not(windows))]
    {
        Ok(WindowsIntegrationStatus {
            context_menu_enabled: false,
            default_explorer_enabled: enabled,
            exe_path: exe_path.to_string_lossy().to_string(),
        })
    }
}

pub fn set_context_menu_enabled(enabled: bool) -> Result<WindowsIntegrationStatus, String> {
    let exe = std::env::current_exe().unwrap_or_else(|_| std::path::PathBuf::from("navera-app.exe"));
    set_context_menu_for_exe(&exe, enabled)
}

pub fn set_default_explorer_enabled(enabled: bool) -> Result<WindowsIntegrationStatus, String> {
    let exe = std::env::current_exe().unwrap_or_else(|_| std::path::PathBuf::from("navera-app.exe"));
    set_default_explorer_for_exe(&exe, enabled)
}

pub fn uninstall_all_integrations() {
    let _ = set_context_menu_enabled(false);
    let _ = set_default_explorer_enabled(false);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cli_directory_arg() {
        let tmp = std::env::temp_dir();
        let tmp_str = tmp.to_string_lossy().to_string();
        let parsed = parse_initial_dir_arg(["navera.exe", "--flag", &tmp_str]);
        assert_eq!(parsed, Some(tmp_str));
    }
}
