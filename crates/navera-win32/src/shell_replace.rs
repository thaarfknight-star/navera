use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Persisted snapshot of original Windows shell & service settings taken BEFORE any modification
/// so uninstall or one-click restore always returns Windows to its exact prior state.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ShellBackup {
    pub had_hkcu_shell: bool,
    pub previous_hkcu_shell: Option<String>,
    pub wsearch_previous_start: Option<String>,
    pub wsearch_was_running: bool,
    pub shell_replaced_by_navera: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShellReplacementStatus {
    pub shell_replaced: bool,
    pub wsearch_disabled: bool,
    pub autostart_enabled: bool,
    pub explorer_running: bool,
    pub backup_exists: bool,
    pub status_note: String,
}

pub fn shell_backup_path() -> PathBuf {
    #[cfg(windows)]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            return PathBuf::from(appdata).join("Navera").join("shell_backup.json");
        }
    }
    std::env::temp_dir().join("navera_shell_backup.json")
}

pub fn load_shell_backup() -> Option<ShellBackup> {
    let raw = fs::read_to_string(shell_backup_path()).ok()?;
    serde_json::from_str(&raw).ok()
}

pub fn save_shell_backup(backup: &ShellBackup) -> Result<(), String> {
    let p = shell_backup_path();
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let body = serde_json::to_string_pretty(backup).map_err(|e| e.to_string())?;
    fs::write(p, body).map_err(|e| e.to_string())
}

#[cfg(windows)]
mod win_shell {
    use super::{
        load_shell_backup, save_shell_backup, shell_backup_path, ShellBackup,
        ShellReplacementStatus,
    };
    use crate::integration::{set_context_menu_for_exe, set_default_explorer_enabled, set_default_explorer_for_exe};
    use std::os::windows::process::CommandExt;
    use std::path::Path;
    use std::process::Command;
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
    use winreg::RegKey;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const WINLOGON_HKCU: &str = r"Software\Microsoft\Windows NT\CurrentVersion\Winlogon";
    const RUN_HKCU: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const RUN_VALUE_NAME: &str = "NaveraShell";

    fn run_sc(args: &[&str]) -> (bool, String) {
        match Command::new("sc.exe")
            .args(args)
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            Ok(out) => {
                let text = format!(
                    "{}{}",
                    String::from_utf8_lossy(&out.stdout),
                    String::from_utf8_lossy(&out.stderr)
                );
                (out.status.success(), text)
            }
            Err(e) => (false, e.to_string()),
        }
    }

    fn query_wsearch_state() -> (Option<String>, bool) {
        let (ok_qc, qc_out) = run_sc(&["qc", "WSearch"]);
        let start_mode = if ok_qc {
            let lower = qc_out.to_lowercase();
            if lower.contains("disabled") {
                Some("disabled".to_string())
            } else if lower.contains("delayed-auto") {
                Some("delayed-auto".to_string())
            } else if lower.contains("auto_start") {
                Some("auto".to_string())
            } else if lower.contains("demand_start") {
                Some("demand".to_string())
            } else {
                None
            }
        } else {
            None
        };

        let (ok_q, q_out) = run_sc(&["query", "WSearch"]);
        let running = ok_q && q_out.to_uppercase().contains("RUNNING");
        (start_mode, running)
    }

    pub fn is_explorer_running() -> bool {
        use windows::Win32::Foundation::CloseHandle;
        use windows::Win32::System::Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
            TH32CS_SNAPPROCESS,
        };

        unsafe {
            let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
                return true;
            };
            let mut entry = PROCESSENTRY32W {
                dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            let mut found = false;
            if Process32FirstW(snap, &mut entry).is_ok() {
                loop {
                    let end = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(0);
                    let name = String::from_utf16_lossy(&entry.szExeFile[..end]).to_lowercase();
                    if name == "explorer.exe" {
                        found = true;
                        break;
                    }
                    if Process32NextW(snap, &mut entry).is_err() {
                        break;
                    }
                }
            }
            let _ = CloseHandle(snap);
            found
        }
    }

    pub fn get_status() -> ShellReplacementStatus {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let shell_val: Option<String> = hkcu
            .open_subkey_with_flags(WINLOGON_HKCU, KEY_READ)
            .ok()
            .and_then(|k| k.get_value("Shell").ok());

        let shell_replaced = shell_val
            .as_deref()
            .map(|v| v.to_lowercase().contains("navera"))
            .unwrap_or(false);

        let autostart_enabled = hkcu
            .open_subkey_with_flags(RUN_HKCU, KEY_READ)
            .ok()
            .and_then(|k| k.get_value::<String, _>(RUN_VALUE_NAME).ok())
            .is_some();

        let (wsearch_start, _running) = query_wsearch_state();
        let wsearch_disabled = wsearch_start.as_deref() == Some("disabled");
        let explorer_running = is_explorer_running();
        let backup_exists = shell_backup_path().exists();

        let status_note = if shell_replaced {
            "Navera is configured as your per-user Windows Shell (reversible anytime).".into()
        } else {
            "Standard Windows Explorer shell is active.".into()
        };

        ShellReplacementStatus {
            shell_replaced,
            wsearch_disabled,
            autostart_enabled,
            explorer_running,
            backup_exists,
            status_note,
        }
    }

    /// Enables WinRust-style reversible Windows Shell replacement + optional Windows Search
    /// (`WSearch`) service optimization. Always saves a full backup first.
    pub fn enable(
        app_exe: &Path,
        disable_wsearch: bool,
        stop_explorer_now: bool,
    ) -> Result<ShellReplacementStatus, String> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let exe = app_exe.to_string_lossy().to_string();

        // 1. Capture original backup only if not already backed up by Navera
        if load_shell_backup().is_none() {
            let prev_shell: Option<String> = hkcu
                .open_subkey_with_flags(WINLOGON_HKCU, KEY_READ)
                .ok()
                .and_then(|k| k.get_value("Shell").ok());
            let (wsearch_prev, wsearch_running) = query_wsearch_state();
            let backup = ShellBackup {
                had_hkcu_shell: prev_shell.is_some(),
                previous_hkcu_shell: prev_shell,
                wsearch_previous_start: wsearch_prev,
                wsearch_was_running: wsearch_running,
                shell_replaced_by_navera: true,
            };
            let _ = save_shell_backup(&backup);
        }

        // 2. Register per-user HKCU Winlogon Shell (safe per-user scope, never locks out system)
        let (winlogon, _) = hkcu
            .create_subkey(WINLOGON_HKCU)
            .map_err(|e| format!("Failed to open HKCU Winlogon key: {e}"))?;
        let shell_cmd = format!(r#""{exe}" --shell"#);
        winlogon
            .set_value("Shell", &shell_cmd)
            .map_err(|e| format!("Failed to set HKCU Shell: {e}"))?;

        // 3. Register per-user sign-in autostart
        if let Ok((run_key, _)) = hkcu.create_subkey(RUN_HKCU) {
            let _ = run_key.set_value(RUN_VALUE_NAME, &shell_cmd);
        }

        // 4. Enable Win+E / Folder override + "Open in Navera" context menu using app_exe (never installer exe!)
        let _ = set_context_menu_for_exe(app_exe, true);
        let _ = set_default_explorer_for_exe(app_exe, true);

        // 5. Optional Windows Search (WSearch) service optimization (gracefully skips if non-admin)
        let mut wsearch_note = String::new();
        if disable_wsearch {
            let (ok_cfg, _) = run_sc(&["config", "WSearch", "start=", "disabled"]);
            let _ = run_sc(&["stop", "WSearch"]);
            if !ok_cfg {
                wsearch_note = " (Run as Administrator to disable WSearch service.)".into();
            }
        }

        // 6. Optional immediate explorer.exe stop so Navera takes over memory right away
        if stop_explorer_now {
            let _ = Command::new("taskkill.exe")
                .args(["/F", "/IM", "explorer.exe"])
                .creation_flags(CREATE_NO_WINDOW)
                .status();
        }

        let mut st = get_status();
        if !wsearch_note.is_empty() {
            st.status_note.push_str(&wsearch_note);
        }
        Ok(st)
    }

    /// Cleanly restores original Windows Shell, WSearch service, Folder handler, and restarts
    /// `explorer.exe` if it is not currently running.
    pub fn restore() -> Result<ShellReplacementStatus, String> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let backup = load_shell_backup();

        // 1. Restore HKCU Winlogon\Shell
        if let Ok(winlogon) = hkcu.open_subkey_with_flags(WINLOGON_HKCU, KEY_READ | KEY_WRITE) {
            if let Some(ref b) = backup {
                if b.had_hkcu_shell {
                    if let Some(ref prev) = b.previous_hkcu_shell {
                        let _ = winlogon.set_value("Shell", prev);
                    }
                } else {
                    let _ = winlogon.delete_value("Shell");
                }
            } else if let Ok(curr) = winlogon.get_value::<String, _>("Shell") {
                if curr.to_lowercase().contains("navera") {
                    let _ = winlogon.delete_value("Shell");
                }
            }
        }

        // 2. Remove autostart Run entry
        if let Ok(run_key) = hkcu.open_subkey_with_flags(RUN_HKCU, KEY_READ | KEY_WRITE) {
            let _ = run_key.delete_value(RUN_VALUE_NAME);
        }

        // 3. Restore Folder/Win+E handler
        let _ = set_default_explorer_enabled(false);

        // 4. Restore WSearch service to its exact backed-up start type & running state
        if let Some(ref b) = backup {
            if let Some(ref prev_start) = b.wsearch_previous_start {
                let _ = run_sc(&["config", "WSearch", "start=", prev_start]);
            }
            if b.wsearch_was_running {
                let _ = run_sc(&["start", "WSearch"]);
            }
        }

        // 5. Ensure explorer.exe is running so user always has a desktop & taskbar
        if !is_explorer_running() {
            let _ = Command::new("explorer.exe").spawn();
        }

        let _ = std::fs::remove_file(shell_backup_path());
        Ok(get_status())
    }
}

pub fn get_shell_status() -> ShellReplacementStatus {
    #[cfg(windows)]
    {
        win_shell::get_status()
    }
    #[cfg(not(windows))]
    {
        ShellReplacementStatus {
            shell_replaced: false,
            wsearch_disabled: false,
            autostart_enabled: false,
            explorer_running: true,
            backup_exists: false,
            status_note: "Windows Shell replacement is available on Windows 10/11.".into(),
        }
    }
}

pub fn enable_shell_replacement(
    app_exe: &Path,
    disable_wsearch: bool,
    stop_explorer_now: bool,
) -> Result<ShellReplacementStatus, String> {
    #[cfg(windows)]
    {
        win_shell::enable(app_exe, disable_wsearch, stop_explorer_now)
    }
    #[cfg(not(windows))]
    {
        let _ = (app_exe, disable_wsearch, stop_explorer_now);
        Ok(get_shell_status())
    }
}

pub fn restore_windows_shell() -> Result<ShellReplacementStatus, String> {
    #[cfg(windows)]
    {
        win_shell::restore()
    }
    #[cfg(not(windows))]
    {
        Ok(get_shell_status())
    }
}
