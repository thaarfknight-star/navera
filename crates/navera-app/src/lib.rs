mod custom_updater;

use custom_updater::{check_github_release, UpdateInfo};
use navera_fs::{
    compress_to_zip, copy_item, create_folder, delete_to_trash, get_special_folders,
    list_directory, list_drives, move_item, read_preview, rename_item, DirListing, DriveInfo,
    FilePreview, OperationHistory, SpecialFolder, UndoAction,
};
use navera_mft::{MftIndex, SearchResponse};
use navera_win32::{
    load_config, open_in_terminal, open_native, save_config, show_properties, NaveraConfig,
};
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use std::path::Path;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, State, Window};

struct AppState {
    index: Mutex<MftIndex>,
    history: Mutex<OperationHistory>,
    watcher: Mutex<Option<RecommendedWatcher>>,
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
fn cmd_search(state: State<'_, AppState>, query: String) -> Result<SearchResponse, String> {
    let idx = state.index.lock().map_err(|e| e.to_string())?;
    Ok(idx.query(&query, 24))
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
    tauri::Builder::default()
        .manage(AppState {
            index: Mutex::new(MftIndex::default()),
            history: Mutex::new(OperationHistory::default()),
            watcher: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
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
            cmd_search,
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
