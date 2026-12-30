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
    start_global_hotkey_listener, NaveraConfig, ShellReplacementStatus,
    WindowsIntegrationStatus,
};
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder, Window, WindowEvent};

struct AppState {
    index: Arc<Mutex<MftIndex>>,
    history: Mutex<OperationHistory>,
    watcher: Mutex<Option<RecommendedWatcher>>,
    initial_path: Option<String>,
    quitting: Arc<AtomicBool>,
    hotkey_status: Arc<Mutex<String>>,
}

/// Ensures the main Explorer window exists, is unminimized, visible, and focused.
/// Recreates `main` if it was previously closed so Bar, Launcher, and Tray always work.
fn ensure_main_window(app: &AppHandle) {
    if let Some(main_win) = app.get_webview_window("main") {
        let _ = main_win.unminimize();
        let _ = main_win.show();
        let _ = main_win.set_focus();
        return;
    }
    if let Ok(win) = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("Navera")
        .inner_size(1240.0, 780.0)
        .min_inner_size(820.0, 540.0)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .drag_and_drop(false)
        .center()
        .build()
    {
        apply_native_vibrancy(&win, &load_config().theme);
        let _ = win.show();
        let _ = win.set_focus();
    }
}

/// Lazy-creates the Alt+Space Quick Launcher on demand and destroys it when dismissed
/// so idle RAM never pays for an unused WebView2 instance.

/// Applies native Windows 11 Acrylic/Mica (with Windows 10 blur fallback) for Liquid Glass,
/// and clears native backdrop effects for solid Carbon Rust / Arctic Light themes.
fn apply_native_vibrancy(window: &tauri::WebviewWindow, theme: &str) {
    #[cfg(windows)]
    {
        if theme == "liquid" {
            let _ = window_vibrancy::clear_mica(window);
            if window_vibrancy::apply_acrylic(window, Some((14, 18, 28, 175))).is_err()
                && window_vibrancy::apply_mica(window, Some(true)).is_err()
            {
                let _ = window_vibrancy::apply_blur(window, Some((14, 18, 28, 195)));
            }
        } else {
            let _ = window_vibrancy::clear_acrylic(window);
            let _ = window_vibrancy::clear_mica(window);
            let _ = window_vibrancy::clear_blur(window);
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (window, theme);
    }
}

fn toggle_launcher_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("launcher") {
        let _ = win.close();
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
        apply_native_vibrancy(&win, &load_config().theme);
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
        apply_native_vibrancy(&win, &load_config().theme);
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
fn cmd_is_bar_open(app: AppHandle) -> bool {
    app.get_webview_window("bar").is_some()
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
    let idx_ref = Arc::clone(&state.index);
    let mut new_watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
        if res.is_ok() {
            if let Ok(mut idx) = idx_ref.lock() {
                idx.refresh_directory_entries(Path::new(&watch_path));
            }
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
            temp.index_directory(Path::new("/"), 0);
            temp.shrink_to_fit();
        } else {
            temp.index_all_drives(&letters, 0);
        }
        let stats = temp.stats();
        let mut idx = index.lock().map_err(|e| e.to_string())?;
        *idx = temp;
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
async fn cmd_toggle_launcher(app: AppHandle) {
    toggle_launcher_window(&app);
}

#[tauri::command]
async fn cmd_hide_launcher(app: AppHandle) {
    if let Some(win) = app.get_webview_window("launcher") {
        let _ = win.close();
    }
}

#[tauri::command]
async fn cmd_toggle_bar(app: AppHandle) -> bool {
    if let Some(win) = app.get_webview_window("bar") {
        let _ = win.close();
        return false;
    }
    open_bar_window(&app)
}

#[tauri::command]
async fn cmd_hide_bar(app: AppHandle) {
    if let Some(win) = app.get_webview_window("bar") {
        let _ = win.close();
    }
}

#[tauri::command]
async fn cmd_focus_main(app: AppHandle) {
    ensure_main_window(&app);
}

#[tauri::command]
async fn cmd_open_in_explorer(app: AppHandle, path: String) {
    if let Some(launcher) = app.get_webview_window("launcher") {
        let _ = launcher.close();
    }
    ensure_main_window(&app);
    let _ = app.emit("navera-navigate", path);
}

#[tauri::command]
fn cmd_get_hotkey_status(state: State<'_, AppState>) -> String {
    state
        .hotkey_status
        .lock()
        .map(|s| s.clone())
        .unwrap_or_else(|_| "Alt+Space".into())
}

#[tauri::command]
fn cmd_load_config() -> NaveraConfig {
    load_config()
}

#[tauri::command]
fn cmd_save_config(app: AppHandle, cfg: NaveraConfig) -> Result<(), String> {
    save_config(&cfg)?;
    for label in ["main", "bar", "launcher"] {
        if let Some(w) = app.get_webview_window(label) {
            apply_native_vibrancy(&w, &cfg.theme);
        }
    }
    let _ = app.emit("navera-theme-changed", &cfg);
    Ok(())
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
    let args: Vec<String> = std::env::args().collect();
    let shell_mode = args.iter().any(|a| a == "--shell");
    let initial_path = parse_initial_dir_arg(args);
    let quitting = Arc::new(AtomicBool::new(false));
    let quitting_for_events = Arc::clone(&quitting);
    let quitting_for_tray = Arc::clone(&quitting);
    let hotkey_status = Arc::new(Mutex::new("Pending...".to_string()));
    let hotkey_status_cb = Arc::clone(&hotkey_status);
    let cfg_hotkey = load_config().hotkey;

    tauri::Builder::default()
        .manage(AppState {
            index: shared_index,
            history: Mutex::new(OperationHistory::default()),
            watcher: Mutex::new(None),
            initial_path,
            quitting,
            hotkey_status,
        })
        .on_window_event(move |window, event| match event {
            WindowEvent::CloseRequested { api, .. } if window.label() == "main" => {
                if !quitting_for_events.load(Ordering::SeqCst) {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
            WindowEvent::Focused(false) if window.label() == "launcher" => {
                let _ = window.close();
            }
            _ => {}
        })
        .setup(move |app| {
            // Native System Tray so global hotkey & Bar remain alive when main window is closed
            let item_open = MenuItem::with_id(app, "open", "Open Navera", true, None::<&str>)?;
            let item_search = MenuItem::with_id(app, "search", "Quick Search", true, None::<&str>)?;
            let item_bar = MenuItem::with_id(app, "bar", "Toggle Navera Bar", true, None::<&str>)?;
            let item_quit = MenuItem::with_id(app, "quit", "Quit Navera", true, None::<&str>)?;
            let tray_menu = Menu::with_items(app, &[&item_open, &item_search, &item_bar, &item_quit])?;

            let mut tray_builder = TrayIconBuilder::with_id("navera-tray")
                .tooltip("Navera File Explorer")
                .menu(&tray_menu)
                .show_menu_on_left_click(false)
                .on_menu_event(move |app, event| match event.id.as_ref() {
                    "open" => ensure_main_window(app),
                    "search" => toggle_launcher_window(app),
                    "bar" => {
                        if let Some(w) = app.get_webview_window("bar") {
                            let _ = w.close();
                        } else {
                            let _ = open_bar_window(app);
                        }
                    }
                    "quit" => {
                        quitting_for_tray.store(true, Ordering::SeqCst);
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        ensure_main_window(tray.app_handle());
                    }
                });
            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }
            let _ = tray_builder.build(app);

            if let Some(main_win) = app.get_webview_window("main") {
                apply_native_vibrancy(&main_win, &load_config().theme);
            }
            if shell_mode {
                let _ = open_bar_window(app.handle());
            }

            let hotkey_handle = app.handle().clone();
            let status_emit = app.handle().clone();
            start_global_hotkey_listener(
                &cfg_hotkey,
                move || {
                    toggle_launcher_window(&hotkey_handle);
                },
                move |res| {
                    let msg = match res {
                        Ok(bound) => bound,
                        Err(err) => format!("Hotkey unavailable: {err}"),
                    };
                    if let Ok(mut guard) = hotkey_status_cb.lock() {
                        *guard = msg.clone();
                    }
                    let _ = status_emit.emit("navera-hotkey-status", msg);
                },
            );

            // Defer compact MFT indexing by 3s so window startup is instant & low-RAM
            let bg_handle = app.handle().clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(3));
                let letters = collect_drive_letters();
                let mut temp = MftIndex::default();
                if letters.is_empty() {
                    temp.index_directory(Path::new("/"), 0);
                    temp.shrink_to_fit();
                } else {
                    temp.index_all_drives(&letters, 0);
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
            cmd_get_shell_status,
            cmd_enable_shell_replacement,
            cmd_restore_windows_shell,
            cmd_is_bar_open,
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
            cmd_get_hotkey_status,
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
