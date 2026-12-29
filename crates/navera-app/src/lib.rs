mod custom_updater;

use custom_updater::{check_github_release, UpdateInfo};
use navera_fs::{
    compress_to_zip, copy_item, create_folder, delete_to_trash, list_directory, list_drives,
    read_preview, rename_item, DirListing, DriveInfo, FilePreview,
};
use navera_mft::{MftIndex, SearchResponse};
use navera_win32::{load_config, open_native, save_config, NaveraConfig};
use std::path::Path;
use std::sync::Mutex;
use tauri::State;

struct AppState {
    index: Mutex<MftIndex>,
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
fn cmd_create_folder(parent: String, name: String) -> Result<String, String> {
    create_folder(&parent, &name)
}

#[tauri::command]
fn cmd_rename_item(path: String, new_name: String) -> Result<String, String> {
    rename_item(&path, &new_name)
}

#[tauri::command]
fn cmd_copy_item(src: String, dst_dir: String) -> Result<String, String> {
    copy_item(&src, &dst_dir)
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

pub fn run() {
    tauri::Builder::default()
        .manage(AppState {
            index: Mutex::new(MftIndex::default()),
        })
        .invoke_handler(tauri::generate_handler![
            cmd_list_drives,
            cmd_list_dir,
            cmd_read_preview,
            cmd_create_folder,
            cmd_rename_item,
            cmd_copy_item,
            cmd_delete_to_trash,
            cmd_compress_zip,
            cmd_open_native,
            cmd_index_root,
            cmd_search,
            cmd_load_config,
            cmd_save_config,
            cmd_check_updates
        ])
        .run(tauri::generate_context!())
        .expect("Failed to run Navera");
}
