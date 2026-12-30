#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use navera_installer_core::{
    default_install_dir, desktop_shortcut_exists, detect_setup_mode, free_disk_space_bytes,
    is_autostart_enabled, parse_cli_args, read_embedded_manifest, read_installed_version, run_install, run_uninstall,
    start_menu_shortcut_exists, CliArgs, InstallMode, InstallOptions, SetupMode, UninstallOptions,
};
use serde::Serialize;
use std::path::PathBuf;
use std::process::Command;
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Serialize)]
struct SetupContext {
    app_name: String,
    bundled_version: String,
    installed_version: Option<String>,
    mode: SetupMode,
    install_dir: String,
    required_bytes: u64,
    free_bytes: u64,
    default_start_menu: bool,
    default_desktop: bool,
    default_autostart: bool,
    current_install_mode: InstallMode,
    current_wsearch_disabled: bool,
    arch: String,
}

fn current_exe_path() -> PathBuf {
    std::env::current_exe().unwrap_or_else(|_| PathBuf::from("Navera-Setup.exe"))
}

fn build_context() -> SetupContext {
    let cli = parse_cli_args(std::env::args());
    let installed = read_installed_version();
    let installed_ver = installed.as_ref().map(|(v, _)| v.clone());
    let bundled_ver = env!("CARGO_PKG_VERSION").to_string();
    let mode = detect_setup_mode(&cli, installed_ver.as_deref(), &bundled_ver);

    let install_dir = cli
        .install_dir
        .or_else(|| {
            installed
                .as_ref()
                .map(|(_, d)| PathBuf::from(d))
                .filter(|p| !p.as_os_str().is_empty())
        })
        .unwrap_or_else(default_install_dir);

    let self_exe = current_exe_path();
    let self_len = std::fs::metadata(&self_exe).map(|m| m.len()).unwrap_or(0);
    let required_bytes = read_embedded_manifest(&self_exe)
        .map(|m| m.entries.iter().map(|e| e.raw_len).sum::<u64>() + self_len)
        .unwrap_or(12 * 1024 * 1024);
    let free_bytes = free_disk_space_bytes(&install_dir);
    let shell_st = navera_win32::get_shell_status();
    let integ_st = navera_win32::get_integration_status();
    let current_install_mode = if shell_st.shell_replaced {
        InstallMode::FullShell
    } else if integ_st.default_explorer_enabled {
        InstallMode::ReplaceExplorer
    } else {
        InstallMode::Standalone
    };

    let preserving_existing = matches!(mode, SetupMode::Update | SetupMode::Installed);
    let default_start_menu = if preserving_existing {
        start_menu_shortcut_exists()
    } else {
        true
    };
    let default_desktop = if preserving_existing {
        desktop_shortcut_exists()
    } else {
        !cli.no_desktop
    };
    let default_autostart = if preserving_existing {
        is_autostart_enabled()
    } else {
        false
    };

    SetupContext {
        app_name: "Navera".into(),
        bundled_version: bundled_ver,
        installed_version: installed_ver,
        mode,
        install_dir: install_dir.to_string_lossy().into_owned(),
        required_bytes,
        free_bytes,
        default_start_menu,
        default_desktop,
        default_autostart,
        current_install_mode,
        current_wsearch_disabled: shell_st.wsearch_disabled,
        arch: std::env::consts::ARCH.to_string(),
    }
}

#[tauri::command]
fn get_setup_context() -> SetupContext {
    build_context()
}

#[tauri::command]
async fn pick_install_dir(current: String) -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || {
        rfd::FileDialog::new()
            .set_directory(&current)
            .pick_folder()
            .map(|p| p.to_string_lossy().into_owned())
    })
    .await
    .ok()
    .flatten()
}

#[tauri::command]
fn check_disk_space(path: String) -> u64 {
    free_disk_space_bytes(&PathBuf::from(path))
}

#[tauri::command]
async fn start_install(
    app: AppHandle,
    install_dir: String,
    start_menu_shortcut: bool,
    desktop_shortcut: bool,
    autostart: bool,
    install_mode: InstallMode,
    disable_wsearch: bool,
    launch_after: bool,
) -> Result<(), String> {
    let opts = InstallOptions {
        install_dir,
        create_desktop_shortcut: desktop_shortcut,
        create_start_menu_shortcut: start_menu_shortcut,
        autostart,
        install_mode,
        disable_wsearch,
        launch_after_install: launch_after,
    };
    let setup_exe = current_exe_path();
    tauri::async_runtime::spawn_blocking(move || {
        run_install(&setup_exe, &opts, |evt| {
            let _ = app.emit("setup://progress", evt);
        })
    })
    .await
    .map_err(|e| format!("install thread error: {e}"))?
}

#[tauri::command]
async fn start_uninstall(
    app: AppHandle,
    install_dir: String,
    remove_user_data: bool,
) -> Result<(), String> {
    let opts = UninstallOptions {
        install_dir,
        remove_user_settings: remove_user_data,
    };
    tauri::async_runtime::spawn_blocking(move || {
        run_uninstall(&opts, |evt| {
            let _ = app.emit("setup://progress", evt);
        })
    })
    .await
    .map_err(|e| format!("uninstall thread error: {e}"))?
}

fn maybe_relaunch_from_temp_for_uninstall(cli: &CliArgs) -> bool {
    if !cli.uninstall || cli.relaunched_from_temp {
        return false;
    }
    let exe = current_exe_path();
    let temp_copy =
        std::env::temp_dir().join(format!("navera-uninstall-{}.exe", std::process::id()));
    if std::fs::copy(&exe, &temp_copy).is_ok() {
        let mut cmd = Command::new(&temp_copy);
        cmd.arg("--uninstall").arg("--from-temp");
        if cli.silent {
            cmd.arg("--silent");
        }
        if cli.remove_data {
            cmd.arg("--remove-data");
        }
        if let Some(dir) = &cli.install_dir {
            cmd.arg("--dir").arg(dir);
        }
        if cmd.spawn().is_ok() {
            return true;
        }
    }
    false
}

fn main() {
    // Low-RAM WebView2 configuration for installer
    if std::env::var_os("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS").is_none() {
        std::env::set_var(
            "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
            "--disable-background-networking --disable-default-apps --disable-extensions --disable-sync",
        );
    }

    let cli = parse_cli_args(std::env::args());

    // Self-copy to %TEMP% during --uninstall so the installer can cleanly delete its own folder
    if maybe_relaunch_from_temp_for_uninstall(&cli) {
        std::process::exit(0);
    }

    // Silent / headless CLI mode (/S or --silent)
    if cli.silent {
        let installed = read_installed_version();
        let dir = cli
            .install_dir
            .or_else(|| installed.map(|(_, d)| PathBuf::from(d)).filter(|p| !p.as_os_str().is_empty()))
            .unwrap_or_else(default_install_dir)
            .to_string_lossy()
            .into_owned();

        let res = if cli.uninstall {
            run_uninstall(
                &UninstallOptions {
                    install_dir: dir,
                    remove_user_settings: cli.remove_data,
                },
                |_| {},
            )
        } else {
            let shell_st = navera_win32::get_shell_status();
            let integ_st = navera_win32::get_integration_status();
            let silent_mode = if cli.update {
                if shell_st.shell_replaced {
                    InstallMode::FullShell
                } else if integ_st.default_explorer_enabled {
                    InstallMode::ReplaceExplorer
                } else {
                    InstallMode::Standalone
                }
            } else {
                InstallMode::Standalone
            };
            run_install(
                &current_exe_path(),
                &InstallOptions {
                    install_dir: dir,
                    create_desktop_shortcut: if cli.update { desktop_shortcut_exists() } else { !cli.no_desktop },
                    create_start_menu_shortcut: if cli.update { start_menu_shortcut_exists() } else { true },
                    autostart: if cli.update { is_autostart_enabled() } else { false },
                    install_mode: silent_mode,
                    disable_wsearch: if cli.update { shell_st.wsearch_disabled } else { false },
                    launch_after_install: cli.update,
                },
                |_| {},
            )
        };
        if let Err(err) = res {
            eprintln!("Silent setup error: {err}");
            std::process::exit(1);
        }
        std::process::exit(0);
    }

    let _ = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_setup_context,
            pick_install_dir,
            check_disk_space,
            start_install,
            start_uninstall,
        ])
        .run(tauri::generate_context!());
}
