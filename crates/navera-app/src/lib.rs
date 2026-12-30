mod custom_updater;

use custom_updater::{check_github_release, download_and_launch_update, UpdateInfo};
use navera_fs::{
    compress_to_zip, copy_item, create_folder, delete_to_trash, get_special_folders,
    list_directory, list_drives, move_item, read_preview, rename_item, snapshot_item_meta,
    DirListing, DriveInfo, FilePreview, OperationHistory, SpecialFolder, UndoAction,
};
use navera_mft::{IndexStats, MftIndex, SearchResponse};
use navera_win32::{
    enable_shell_replacement, get_integration_status, get_shell_status, load_config,
    open_in_terminal, open_native, parse_initial_dir_arg, restore_windows_shell, save_config,
    set_context_menu_enabled, set_default_explorer_enabled, show_properties,
    start_global_alt_space_listener, trim_working_set, NaveraConfig, ShellReplacementStatus,
    WindowsIntegrationStatus,
};
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder, Window, WindowEvent};

struct AppState {
    index: Arc<Mutex<MftIndex>>,
    history: Mutex<OperationHistory>,
    watcher: Mutex<Option<RecommendedWatcher>>,
    initial_path: Option<String>,
}

/// Lazy-creates the Alt+Space Quick Launcher on demand and destroys it when dismissed
/// so idle RAM never pays for an unused WebView2 instance.
fn toggle_launcher_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("launcher") {
        let _ = win.close();
        let _ = trim_working_set();
        return;
    }
    if let Ok(win) = WebviewWindowBuilder::new(
        app,
        "launcher",
        WebviewUrl::App("index.html#launcher".into()),
    )
    .title("Navera Quick Search")
    .inner_size(680.0, 480.0)
    .decorations(false)
    .transparent(true)
    .shadow(false)
    .always_on_top(true)
    .skip_taskbar(true)
    .resizable(false)
    .center()
    .build()
    {
        let _ = win.show();
        let _ = win.set_focus();
        let _ = app.emit("navera-launcher-shown", ());
    }
}

/// Lazy-creates the optional Navera Bar and destroys it when disabled to keep RAM minimal.
fn open_bar_window(app: &AppHandle) -> bool {
    if app.get_webview_window("bar").is_some() {
        return true;
    }
    if let Ok(win) = WebviewWindowBuilder::new(
        app,
        "bar",
        WebviewUrl::App("index.html#bar".into()),
    )
    .title("Navera Bar")
    .inner_size(720.0, 48.0)
    .position(320.0, 10.0)
    .decorations(false)
    .transparent(true)
    .shadow(false)
    .always_on_top(true)
    .skip_taskbar(true)
    .resizable(false)
    .build()
    {
        let _ = win.show();
        let _ = app.emit("navera-bar-shown", ());
        return true;
    }
    false
}

fn collect_drive_letters() -> Vec<char> {
    list_drives()
        .into_iter()
        .filter_map(|d| d.letter.chars().next())
        .filter(|c| c.is_ascii_alphabetic())
        .collect()
}

#[tauri::command]
fn cmd_get_initial_path(state: State<'_, AppState>) -> Option<String> {
    state.initial_path.clone()
}

#[tauri::command]
async fn cmd_get_windows_integration() -> Result<WindowsIntegrationStatus, String> {
    tauri::async_runtime::spawn_blocking(get_integration_status)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn cmd_set_context_menu(enabled: bool) -> Result<WindowsIntegrationStatus, String> {
    tauri::async_runtime::spawn_blocking(move || set_context_menu_enabled(enabled))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_set_default_explorer(enabled: bool) -> Result<WindowsIntegrationStatus, String> {
    tauri::async_runtime::spawn_blocking(move || set_default_explorer_enabled(enabled))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_get_shell_status() -> Result<ShellReplacementStatus, String> {
    tauri::async_runtime::spawn_blocking(get_shell_status)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn cmd_enable_shell_replacement(
    disable_wsearch: bool,
    stop_explorer_now: bool,
) -> Result<ShellReplacementStatus, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || {
        enable_shell_replacement(&exe, disable_wsearch, stop_explorer_now)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_restore_windows_shell() -> Result<ShellReplacementStatus, String> {
    tauri::async_runtime::spawn_blocking(restore_windows_shell)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn cmd_trim_memory() -> bool {
    trim_working_set()
}

#[tauri::command]
async fn cmd_get_special_folders() -> Result<Vec<SpecialFolder>, String> {
    tauri::async_runtime::spawn_blocking(get_special_folders)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn cmd_list_drives() -> Result<Vec<DriveInfo>, String> {
    tauri::async_runtime::spawn_blocking(list_drives)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn cmd_list_dir(path: String) -> Result<DirListing, String> {
    tauri::async_runtime::spawn_blocking(move || list_directory(&path))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_read_preview(path: String) -> Result<FilePreview, String> {
    tauri::async_runtime::spawn_blocking(move || read_preview(&path, 32 * 1024))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_create_folder(
    state: State<'_, AppState>,
    parent: String,
    name: String,
) -> Result<String, String> {
    let created = tauri::async_runtime::spawn_blocking(move || create_folder(&parent, &name))
        .await
        .map_err(|e| e.to_string())??;
    if let Ok(mut h) = state.history.lock() {
        h.push(UndoAction::CreateFolder {
            created: created.clone(),
        });
    }
    Ok(created)
}

#[tauri::command]
async fn cmd_rename_item(
    state: State<'_, AppState>,
    path: String,
    new_name: String,
) -> Result<String, String> {
    let p_clone = path.clone();
    let to = tauri::async_runtime::spawn_blocking(move || rename_item(&p_clone, &new_name))
        .await
        .map_err(|e| e.to_string())??;
    if let Ok(mut h) = state.history.lock() {
        h.push(UndoAction::Rename {
            from: path,
            to: to.clone(),
        });
    }
    Ok(to)
}

#[tauri::command]
async fn cmd_copy_item(
    state: State<'_, AppState>,
    src: String,
    dst_dir: String,
) -> Result<String, String> {
    let created = tauri::async_runtime::spawn_blocking(move || copy_item(&src, &dst_dir))
        .await
        .map_err(|e| e.to_string())??;
    let (expected_modified, expected_size) = snapshot_item_meta(Path::new(&created));
    if let Ok(mut h) = state.history.lock() {
        h.push(UndoAction::Copy {
            created: created.clone(),
            expected_modified,
            expected_size,
        });
    }
    Ok(created)
}

#[tauri::command]
async fn cmd_move_item(
    state: State<'_, AppState>,
    src: String,
    dst_dir: String,
) -> Result<String, String> {
    let src_clone = src.clone();
    let to = tauri::async_runtime::spawn_blocking(move || move_item(&src_clone, &dst_dir))
        .await
        .map_err(|e| e.to_string())??;
    if let Ok(mut h) = state.history.lock() {
        h.push(UndoAction::Move {
            from: src,
            to: to.clone(),
        });
    }
    Ok(to)
}

#[tauri::command]
fn cmd_undo_last(state: State<'_, AppState>, force: Option<bool>) -> Result<String, String> {
    let mut h = state.history.lock().map_err(|e| e.to_string())?;
    h.undo_last(force.unwrap_or(false))
}

#[tauri::command]
async fn cmd_delete_to_trash(path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || delete_to_trash(&path))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_compress_zip(src: String, dest_zip: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || compress_to_zip(&src, &dest_zip))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn cmd_open_native(path: String) -> Result<(), String> {
    open_native(&path)
}

#[tauri::command]
fn cmd_open_terminal(dir_path: String) -> Result<(), String> {
    open_in_terminal(&dir_path)
}

#[tauri::command]
fn cmd_show_properties(path: String) -> Result<(), String> {
    show_properties(&path)
}

#[tauri::command]
fn cmd_watch_dir(app: AppHandle, state: State<'_, AppState>, path: String) -> Result<(), String> {
    let watch_path = path.clone();
    let emit_handle = app.clone();
    let mut new_watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
        if res.is_ok() {
            let _ = emit_handle.emit("navera-dir-changed", &watch_path);
        }
    })
    .map_err(|e| format!("Watcher init failed: {e}"))?;

    new_watcher
        .watch(Path::new(&path), RecursiveMode::NonRecursive)
        .map_err(|e| format!("Watch failed: {e}"))?;

    let mut slot = state.watcher.lock().map_err(|e| e.to_string())?;
    *slot = Some(new_watcher);
    Ok(())
}

#[tauri::command]
async fn cmd_index_root(state: State<'_, AppState>, root: String) -> Result<usize, String> {
    let index = Arc::clone(&state.index);
    tauri::async_runtime::spawn_blocking(move || {
        let mut idx = index.lock().map_err(|e| e.to_string())?;
        let n = idx.index_directory(Path::new(&root), 25_000);
        idx.shrink_to_fit();
        let _ = trim_working_set();
        Ok(n)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cmd_index_all_drives(state: State<'_, AppState>) -> Result<IndexStats, String> {
    let index = Arc::clone(&state.index);
    tauri::async_runtime::spawn_blocking(move || {
        let letters = collect_drive_letters();
        let mut temp = MftIndex::default();
        if letters.is_empty() {
            temp.index_directory(Path::new("/"), 20_000);
            temp.shrink_to_fit();
        } else {
            temp.index_all_drives(&letters, 60_000);
        }
        let stats = temp.stats();
        let mut idx = index.lock().map_err(|e| e.to_string())?;
        *idx = temp;
        let _ = trim_working_set();
        Ok(stats)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn cmd_index_stats(state: State<'_, AppState>) -> Result<IndexStats, String> {
    let idx = state.index.lock().map_err(|e| e.to_string())?;
    Ok(idx.stats())
}

#[tauri::command]
async fn cmd_search(state: State<'_, AppState>, query: String) -> Result<SearchResponse, String> {
    let index = Arc::clone(&state.index);
    tauri::async_runtime::spawn_blocking(move || {
        let idx = index.lock().map_err(|e| e.to_string())?;
        Ok(idx.query(&query, 32))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn cmd_toggle_launcher(app: AppHandle) {
    toggle_launcher_window(&app);
}

#[tauri::command]
fn cmd_hide_launcher(app: AppHandle) {
    if let Some(win) = app.get_webview_window("launcher") {
        let _ = win.close();
        let _ = trim_working_set();
    }
}

#[tauri::command]
fn cmd_toggle_bar(app: AppHandle) -> bool {
    if let Some(win) = app.get_webview_window("bar") {
        let _ = win.close();
        let _ = trim_working_set();
        return false;
    }
    open_bar_window(&app)
}

#[tauri::command]
fn cmd_hide_bar(app: AppHandle) {
    if let Some(win) = app.get_webview_window("bar") {
        let _ = win.close();
        let _ = trim_working_set();
    }
}

#[tauri::command]
fn cmd_focus_main(app: AppHandle) {
    if let Some(main_win) = app.get_webview_window("main") {
        let _ = main_win.unminimize();
        let _ = main_win.show();
        let _ = main_win.set_focus();
    }
}

#[tauri::command]
fn cmd_open_in_explorer(app: AppHandle, path: String) {
    if let Some(launcher) = app.get_webview_window("launcher") {
        let _ = launcher.close();
    }
    if let Some(main_win) = app.get_webview_window("main") {
        let _ = main_win.unminimize();
        let _ = main_win.show();
        let _ = main_win.set_focus();
    }
    let _ = app.emit("navera-navigate", path);
}

#[tauri::command]
fn cmd_load_config() -> NaveraConfig {
    load_config()
}

#[tauri::command]
fn cmd_save_config(cfg: NaveraConfig) -> Result<(), String> {
    save_config(&cfg)
}

#[tauri::command]
async fn cmd_check_updates() -> Result<UpdateInfo, String> {
    tauri::async_runtime::spawn_blocking(check_github_release)
        .await
        .map_err(|e| format!("Update check error: {e}"))?
}

#[tauri::command]
async fn cmd_download_and_run_update(
    url: String,
    checksums_url: Option<String>,
    signature_url: Option<String>,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        download_and_launch_update(
            &url,
            checksums_url.as_deref(),
            signature_url.as_deref(),
        )
    })
    .await
    .map_err(|e| format!("Update download error: {e}"))?
}

#[tauri::command]
fn cmd_win_minimize(window: Window) -> Result<(), String> {
    let res = window.minimize().map_err(|e| e.to_string());
    let _ = trim_working_set();
    res
}

#[tauri::command]
fn cmd_win_toggle_maximize(window: Window) -> Result<(), String> {
    if window.is_maximized().unwrap_or(false) {
        window.unmaximize().map_err(|e| e.to_string())
    } else {
        window.maximize().map_err(|e| e.to_string())
    }
}

#[tauri::command]
fn cmd_win_close(window: Window) -> Result<(), String> {
    window.close().map_err(|e| e.to_string())
}

pub fn run() {
    let shared_index = Arc::new(Mutex::new(MftIndex::default()));
    let startup_index = Arc::clone(&shared_index);
    let args: Vec<String> = std::env::args().collect();
    let shell_mode = args.iter().any(|a| a == "--shell");
    let initial_path = parse_initial_dir_arg(args);

    tauri::Builder::default()
        .manage(AppState {
            index: shared_index,
            history: Mutex::new(OperationHistory::default()),
            watcher: Mutex::new(None),
            initial_path,
        })
        .on_window_event(|_window, event| {
            if let WindowEvent::Focused(false) = event {
                let _ = trim_working_set();
            }
        })
        .setup(move |app| {
            if shell_mode {
                let _ = open_bar_window(app.handle());
            }

            let hotkey_handle = app.handle().clone();
            start_global_alt_space_listener(move || {
                toggle_launcher_window(&hotkey_handle);
            });

            // Defer compact MFT indexing by 3s so window startup is instant & low-RAM
            let bg_handle = app.handle().clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(3));
                let letters = collect_drive_letters();
                let mut temp = MftIndex::default();
                if letters.is_empty() {
                    temp.index_directory(Path::new("/"), 15_000);
                    temp.shrink_to_fit();
                } else {
                    temp.index_all_drives(&letters, 40_000);
                }
                let stats = temp.stats();
                if let Ok(mut guard) = startup_index.lock() {
                    *guard = temp;
                }
                let _ = trim_working_set();
                let _ = bg_handle.emit("navera-index-ready", stats);
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            cmd_get_initial_path,
            cmd_get_windows_integration,
            cmd_set_context_menu,
            cmd_set_default_explorer,
            cmd_get_shell_status,
            cmd_enable_shell_replacement,
            cmd_restore_windows_shell,
            cmd_trim_memory,
            cmd_get_special_folders,
            cmd_list_drives,
            cmd_list_dir,
            cmd_read_preview,
            cmd_create_folder,
            cmd_rename_item,
            cmd_copy_item,
            cmd_move_item,
            cmd_undo_last,
            cmd_delete_to_trash,
            cmd_compress_zip,
            cmd_open_native,
            cmd_open_terminal,
            cmd_show_properties,
            cmd_watch_dir,
            cmd_index_root,
            cmd_index_all_drives,
            cmd_index_stats,
            cmd_search,
            cmd_toggle_launcher,
            cmd_hide_launcher,
            cmd_toggle_bar,
            cmd_hide_bar,
            cmd_focus_main,
            cmd_open_in_explorer,
            cmd_load_config,
            cmd_save_config,
            cmd_check_updates,
            cmd_download_and_run_update,
            cmd_win_minimize,
            cmd_win_toggle_maximize,
            cmd_win_close
        ])
        .run(tauri::generate_context!())
        .expect("Failed to run Navera");
}
