mod custom_updater;

use custom_updater::{check_github_release, UpdateInfo};
use navera_fs::{
    compress_to_zip, copy_item, create_folder, delete_to_trash, get_special_folders,
    list_directory, list_drives, move_item, read_preview, rename_item, DirListing, DriveInfo,
    FilePreview, OperationHistory, SpecialFolder, UndoAction,
};
use navera_mft::{IndexStats, MftIndex, SearchResponse};
use navera_win32::{
    get_integration_status, load_config, open_in_terminal, open_native, parse_initial_dir_arg,
    save_config, set_context_menu_enabled, set_default_explorer_enabled, show_properties,
    start_global_alt_space_listener, NaveraConfig, WindowsIntegrationStatus,
};
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use std::path::Path;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager, State, Window};

struct AppState {
    index: Arc<Mutex<MftIndex>>,
    history: Mutex<OperationHistory>,
    watcher: Mutex<Option<RecommendedWatcher>>,
    initial_path: Option<String>,
}

fn toggle_launcher_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("launcher") {
        let visible = win.is_visible().unwrap_or(false);
        if visible {
            let _ = win.hide();
        } else {
            let _ = win.center();
            let _ = win.show();
            let _ = win.set_focus();
            let _ = app.emit("navera-launcher-shown", ());
        }
    }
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
fn cmd_get_windows_integration() -> WindowsIntegrationStatus {
    get_integration_status()
}

#[tauri::command]
fn cmd_set_context_menu(enabled: bool) -> Result<WindowsIntegrationStatus, String> {
    set_context_menu_enabled(enabled)
}

#[tauri::command]
fn cmd_set_default_explorer(enabled: bool) -> Result<WindowsIntegrationStatus, String> {
    set_default_explorer_enabled(enabled)
}

#[tauri::command]
fn cmd_get_special_folders() -> Vec<SpecialFolder> {
    get_special_folders()
}

#[tauri::command]
fn cmd_list_drives() -> Vec<DriveInfo> {
    list_drives()
}

#[tauri::command]
fn cmd_list_dir(path: String) -> Result<DirListing, String> {
    list_directory(&path)
}

#[tauri::command]
fn cmd_read_preview(path: String) -> Result<FilePreview, String> {
    read_preview(&path, 32 * 1024)
}

#[tauri::command]
fn cmd_create_folder(
    state: State<'_, AppState>,
    parent: String,
    name: String,
) -> Result<String, String> {
    let created = create_folder(&parent, &name)?;
    if let Ok(mut h) = state.history.lock() {
        h.push(UndoAction::CreateFolder {
            created: created.clone(),
        });
    }
    Ok(created)
}

#[tauri::command]
fn cmd_rename_item(
    state: State<'_, AppState>,
    path: String,
    new_name: String,
) -> Result<String, String> {
    let to = rename_item(&path, &new_name)?;
    if let Ok(mut h) = state.history.lock() {
        h.push(UndoAction::Rename {
            from: path,
            to: to.clone(),
        });
    }
    Ok(to)
}

#[tauri::command]
fn cmd_copy_item(
    state: State<'_, AppState>,
    src: String,
    dst_dir: String,
) -> Result<String, String> {
    let created = copy_item(&src, &dst_dir)?;
    if let Ok(mut h) = state.history.lock() {
        h.push(UndoAction::Copy {
            created: created.clone(),
        });
    }
    Ok(created)
}

#[tauri::command]
fn cmd_move_item(
    state: State<'_, AppState>,
    src: String,
    dst_dir: String,
) -> Result<String, String> {
    let to = move_item(&src, &dst_dir)?;
    if let Ok(mut h) = state.history.lock() {
        h.push(UndoAction::Move {
            from: src,
            to: to.clone(),
        });
    }
    Ok(to)
}

#[tauri::command]
fn cmd_undo_last(state: State<'_, AppState>) -> Result<String, String> {
    let mut h = state.history.lock().map_err(|e| e.to_string())?;
    h.undo_last()
}

#[tauri::command]
fn cmd_delete_to_trash(path: String) -> Result<(), String> {
    delete_to_trash(&path)
}

#[tauri::command]
fn cmd_compress_zip(src: String, dest_zip: String) -> Result<String, String> {
    compress_to_zip(&src, &dest_zip)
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
fn cmd_index_root(state: State<'_, AppState>, root: String) -> Result<usize, String> {
    let mut idx = state.index.lock().map_err(|e| e.to_string())?;
    Ok(idx.index_directory(Path::new(&root), 25_000))
}

#[tauri::command]
fn cmd_index_all_drives(state: State<'_, AppState>) -> Result<IndexStats, String> {
    let letters = collect_drive_letters();
    let mut idx = state.index.lock().map_err(|e| e.to_string())?;
    if letters.is_empty() {
        idx.clear();
        idx.index_directory(Path::new("/"), 20_000);
        return Ok(idx.stats());
    }
    Ok(idx.index_all_drives(&letters, 150_000))
}

#[tauri::command]
fn cmd_index_stats(state: State<'_, AppState>) -> Result<IndexStats, String> {
    let idx = state.index.lock().map_err(|e| e.to_string())?;
    Ok(idx.stats())
}

#[tauri::command]
fn cmd_search(state: State<'_, AppState>, query: String) -> Result<SearchResponse, String> {
    let idx = state.index.lock().map_err(|e| e.to_string())?;
    Ok(idx.query(&query, 32))
}

#[tauri::command]
fn cmd_toggle_launcher(app: AppHandle) {
    toggle_launcher_window(&app);
}

#[tauri::command]
fn cmd_hide_launcher(app: AppHandle) {
    if let Some(win) = app.get_webview_window("launcher") {
        let _ = win.hide();
    }
}

#[tauri::command]
fn cmd_toggle_bar(app: AppHandle) -> bool {
    if let Some(win) = app.get_webview_window("bar") {
        let visible = win.is_visible().unwrap_or(false);
        if visible {
            let _ = win.hide();
            return false;
        }
        let _ = win.show();
        let _ = app.emit("navera-bar-shown", ());
        return true;
    }
    false
}

#[tauri::command]
fn cmd_hide_bar(app: AppHandle) {
    if let Some(win) = app.get_webview_window("bar") {
        let _ = win.hide();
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
        let _ = launcher.hide();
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
fn cmd_check_updates() -> Result<UpdateInfo, String> {
    check_github_release()
}

#[tauri::command]
fn cmd_win_minimize(window: Window) -> Result<(), String> {
    window.minimize().map_err(|e| e.to_string())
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
    let initial_path = parse_initial_dir_arg(std::env::args());

    tauri::Builder::default()
        .manage(AppState {
            index: shared_index,
            history: Mutex::new(OperationHistory::default()),
            watcher: Mutex::new(None),
            initial_path,
        })
        .setup(move |app| {
            let hotkey_handle = app.handle().clone();
            start_global_alt_space_listener(move || {
                toggle_launcher_window(&hotkey_handle);
            });

            let bg_handle = app.handle().clone();
            std::thread::spawn(move || {
                let letters = collect_drive_letters();
                let mut temp = MftIndex::default();
                if letters.is_empty() {
                    temp.index_directory(Path::new("/"), 15_000);
                } else {
                    temp.index_all_drives(&letters, 150_000);
                }
                let stats = temp.stats();
                if let Ok(mut guard) = startup_index.lock() {
                    *guard = temp;
                }
                let _ = bg_handle.emit("navera-index-ready", stats);
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            cmd_get_initial_path,
            cmd_get_windows_integration,
            cmd_set_context_menu,
            cmd_set_default_explorer,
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
            cmd_win_minimize,
            cmd_win_toggle_maximize,
            cmd_win_close
        ])
        .run(tauri::generate_context!())
        .expect("Failed to run Navera");
}
