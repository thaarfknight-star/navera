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

fn default_hotkey() -> String {
    "Alt+Space".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NaveraConfig {
    pub theme: String,
    pub replace_explorer: bool,
    pub ntfs_mft_index: bool,
    pub quiet_minimized: bool,
    #[serde(default = "default_hotkey")]
    pub hotkey: String,
    pub carbon: SurfacePrefs,
    pub light: SurfacePrefs,
}

impl Default for NaveraConfig {
    fn default() -> Self {
        Self {
            theme: "carbon".into(),
            replace_explorer: false,
            ntfs_mft_index: true,
            quiet_minimized: true,
            hotkey: default_hotkey(),
            carbon: SurfacePrefs { radius: 12, frost: 100, blur: 0, refraction: 0, bezel: 18 },
            light: SurfacePrefs { radius: 12, frost: 100, blur: 0, refraction: 0, bezel: 16 },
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
    let mut cfg: NaveraConfig = fs::read_to_string(p)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    if cfg.theme != "carbon" && cfg.theme != "light" {
        cfg.theme = "carbon".into();
    }
    cfg
}

/// Applies native Windows 11 hardware rounded corners (DWMWCP_ROUND) and hides the 1px DWM border
/// so frameless windows have zero square outer frame artifacts.
pub fn apply_native_rounded_corners(hwnd_raw: isize) {
    #[cfg(windows)]
    {
        #[link(name = "dwmapi")]
        extern "system" {
            fn DwmSetWindowAttribute(
                hwnd: isize,
                dw_attribute: u32,
                pv_attribute: *const u32,
                cb_attribute: u32,
            ) -> i32;
        }
        const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
        const DWMWCP_ROUND: u32 = 2;
        const DWMWA_BORDER_COLOR: u32 = 34;
        const DWMWA_COLOR_NONE: u32 = 0xFFFFFFFE;
        unsafe {
            let corner = DWMWCP_ROUND;
            let _ = DwmSetWindowAttribute(
                hwnd_raw,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                &corner as *const u32,
                std::mem::size_of::<u32>() as u32,
            );
            let border = DWMWA_COLOR_NONE;
            let _ = DwmSetWindowAttribute(
                hwnd_raw,
                DWMWA_BORDER_COLOR,
                &border as *const u32,
                std::mem::size_of::<u32>() as u32,
            );
        }
    }
    #[cfg(not(windows))]
    {
        let _ = hwnd_raw;
    }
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

/// Spawns a lightweight Win32 message-loop thread listening for the configured global
/// launcher hotkey (falling back to `Ctrl+Shift+Space` if `Alt+Space` is already taken),
/// reporting the active hotkey or registration error via `on_status`.
pub fn start_global_hotkey_listener<F, S>(preferred: &str, on_trigger: F, on_status: S)
where
    F: Fn() + Send + 'static,
    S: Fn(Result<String, String>) + Send + 'static,
{
    #[cfg(windows)]
    {
        use windows::Win32::UI::Input::KeyboardAndMouse::{
            RegisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT,
            VK_SPACE,
        };
        use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};

        fn parse_mods(spec: &str) -> (HOT_KEY_MODIFIERS, u32) {
            let lower = spec.to_ascii_lowercase();
            let mut mods = MOD_NOREPEAT;
            if lower.contains("ctrl") || lower.contains("control") {
                mods |= MOD_CONTROL;
            }
            if lower.contains("shift") {
                mods |= MOD_SHIFT;
            }
            if lower.contains("alt") || mods == MOD_NOREPEAT {
                mods |= MOD_ALT;
            }
            (mods, VK_SPACE.0 as u32)
        }

        let pref = preferred.to_string();
        std::thread::spawn(move || {
            const HOTKEY_ID: i32 = 0x4E56; // 'NV'
            let candidates = [
                (pref.as_str(), parse_mods(&pref)),
                ("Ctrl+Shift+Space", (MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT, VK_SPACE.0 as u32)),
                ("Ctrl+Alt+Space", (MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, VK_SPACE.0 as u32)),
            ];

            let mut active: Option<String> = None;
            for (label, (mods, vk)) in candidates {
                if unsafe { RegisterHotKey(None, HOTKEY_ID, mods, vk) }.is_ok() {
                    active = Some(label.to_string());
                    break;
                }
            }

            match active {
                Some(bound) => on_status(Ok(bound)),
                None => {
                    on_status(Err(format!(
                        "Could not register global hotkey '{pref}' or fallbacks (Ctrl+Shift+Space / Ctrl+Alt+Space)."
                    )));
                    return;
                }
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
        on_status(Ok(preferred.to_string()));
    }
}

pub fn start_global_alt_space_listener<F>(on_trigger: F)
where
    F: Fn() + Send + 'static,
{
    start_global_hotkey_listener("Alt+Space", on_trigger, |_| {});
}
