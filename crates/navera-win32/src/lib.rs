pub mod integration;
pub mod shell_replace;

pub use integration::{
    get_integration_status, parse_initial_dir_arg, set_context_menu_enabled,
    set_context_menu_for_exe, set_default_explorer_enabled, set_default_explorer_for_exe,
    uninstall_all_integrations, WindowsIntegrationStatus,
};
pub use shell_replace::{
    enable_shell_replacement, get_shell_status, restore_windows_shell, ShellReplacementStatus,
};

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SurfacePrefs {
    pub radius: u32,
    pub frost: u32,
    pub blur: u32,
    pub refraction: u32,
    pub bezel: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NaveraConfig {
    pub theme: String,
    pub replace_explorer: bool,
    pub ntfs_mft_index: bool,
    pub quiet_minimized: bool,
    pub liquid: SurfacePrefs,
    pub carbon: SurfacePrefs,
    pub light: SurfacePrefs,
}

impl Default for NaveraConfig {
    fn default() -> Self {
        Self {
            theme: "liquid".into(),
            replace_explorer: false,
            ntfs_mft_index: true,
            quiet_minimized: true,
            liquid: SurfacePrefs { radius: 28, frost: 0, blur: 0, refraction: 14, bezel: 50 },
            carbon: SurfacePrefs { radius: 18, frost: 86, blur: 20, refraction: 0, bezel: 25 },
            light: SurfacePrefs { radius: 18, frost: 88, blur: 20, refraction: 0, bezel: 22 },
        }
    }
}

pub fn config_path() -> PathBuf {
    #[cfg(windows)]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            return PathBuf::from(appdata).join("Navera").join("config.json");
        }
    }
    std::env::temp_dir().join("navera_config.json")
}

pub fn load_config() -> NaveraConfig {
    let p = config_path();
    fs::read_to_string(p)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_config(cfg: &NaveraConfig) -> Result<(), String> {
    let p = config_path();
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let body = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(p, body).map_err(|e| e.to_string())
}

/// Immediately asks Windows to trim the current process's RAM working set,
/// significantly lowering idle memory footprint for Navera & its WebView2 host.
pub fn trim_working_set() -> bool {
    #[cfg(windows)]
    {
        use windows::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};
        unsafe {
            let proc = GetCurrentProcess();
            SetProcessWorkingSetSize(proc, usize::MAX, usize::MAX).is_ok()
        }
    }
    #[cfg(not(windows))]
    {
        false
    }
}

pub fn open_native(path: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use windows::core::PCWSTR;
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

        let op: Vec<u16> = OsStr::new("open").encode_wide().chain(std::iter::once(0)).collect();
        let file: Vec<u16> = OsStr::new(path).encode_wide().chain(std::iter::once(0)).collect();
        unsafe {
            ShellExecuteW(
                None,
                PCWSTR(op.as_ptr()),
                PCWSTR(file.as_ptr()),
                PCWSTR::null(),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            );
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Ok(())
    }
}

pub fn open_in_terminal(dir_path: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::process::Command;
        if Command::new("wt.exe").args(["-d", dir_path]).spawn().is_ok() {
            return Ok(());
        }
        let cd_cmd = format!(r#"cd /d "{}""#, dir_path);
        Command::new("cmd.exe")
            .args(["/C", "start", "cmd.exe", "/K", &cd_cmd])
            .spawn()
            .map_err(|e| format!("Failed to open terminal: {e}"))?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = dir_path;
        Ok(())
    }
}

pub fn show_properties(path: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use windows::core::PCWSTR;
        use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_INVOKEIDLIST, SHELLEXECUTEINFOW};
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOW;

        let verb: Vec<u16> = OsStr::new("properties").encode_wide().chain(std::iter::once(0)).collect();
        let file: Vec<u16> = OsStr::new(path).encode_wide().chain(std::iter::once(0)).collect();
        let mut info = SHELLEXECUTEINFOW {
            cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_INVOKEIDLIST,
            lpVerb: PCWSTR(verb.as_ptr()),
            lpFile: PCWSTR(file.as_ptr()),
            nShow: SW_SHOW.0,
            ..Default::default()
        };
        unsafe {
            ShellExecuteExW(&mut info).map_err(|e| format!("Properties failed: {e}"))?;
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Ok(())
    }
}

/// Spawns a lightweight Win32 message-loop thread listening for global `Alt+Space`
/// and invokes `on_trigger` whenever the shortcut is pressed anywhere in Windows.
pub fn start_global_alt_space_listener<F>(on_trigger: F)
where
    F: Fn() + Send + 'static,
{
    #[cfg(windows)]
    {
        use windows::Win32::UI::Input::KeyboardAndMouse::{
            RegisterHotKey, MOD_ALT, MOD_NOREPEAT, VK_SPACE,
        };
        use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};

        std::thread::spawn(move || {
            const HOTKEY_ID: i32 = 0x4E56; // 'NV'
            let registered = unsafe {
                RegisterHotKey(None, HOTKEY_ID, MOD_ALT | MOD_NOREPEAT, VK_SPACE.0 as u32)
            };
            if registered.is_err() {
                return;
            }
            let mut msg = MSG::default();
            loop {
                let status = unsafe { GetMessageW(&mut msg, None, 0, 0) };
                if status.0 <= 0 {
                    break;
                }
                if msg.message == WM_HOTKEY && msg.wParam.0 as i32 == HOTKEY_ID {
                    on_trigger();
                }
            }
        });
    }
    #[cfg(not(windows))]
    {
        let _ = on_trigger;
    }
}
