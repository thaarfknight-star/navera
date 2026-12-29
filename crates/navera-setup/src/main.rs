#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use navera_installer_core::{
    default_install_dir, run_install, run_uninstall, InstallOptions, UninstallOptions,
};
use serde::Serialize;
use tauri::{AppHandle, Emitter};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SetupContext {
    mode: String,
    version: String,
    default_dir: String,
}

#[tauri::command]
fn get_setup_context() -> SetupContext {
    let args: Vec<String> = std::env::args().collect();
    let is_uninstall = args.iter().any(|a| a == "--uninstall");
    let default_dir = default_install_dir().to_string_lossy().to_string();
    let mode = if is_uninstall {
        "uninstall".into()
    } else if std::path::Path::new(&default_dir).join("navera-app.exe").exists() {
        "update".into()
    } else {
        "install".into()
    };
    SetupContext {
        mode,
        version: env!("CARGO_PKG_VERSION").into(),
        default_dir,
    }
}

#[tauri::command]
fn pick_install_dir() -> Option<String> {
    rfd::FileDialog::new()
        .pick_folder()
        .map(|p| p.to_string_lossy().to_string())
}

#[tauri::command]
fn start_install(app: AppHandle, opts: InstallOptions) -> Result<(), String> {
    let self_exe = std::env::current_exe().map_err(|e| e.to_string())?;
    run_install(&self_exe, &opts, |evt| {
        let _ = app.emit("setup-progress", evt);
    })
}

#[tauri::command]
fn start_uninstall(app: AppHandle, opts: UninstallOptions) -> Result<(), String> {
    run_uninstall(&opts, |evt| {
        let _ = app.emit("setup-progress", evt);
    })
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_setup_context,
            pick_install_dir,
            start_install,
            start_uninstall
        ])
        .run(tauri::generate_context!())
        .expect("Failed to launch Navera Setup");
}
