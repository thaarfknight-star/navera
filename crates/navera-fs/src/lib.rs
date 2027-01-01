use base64::Engine;
use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader, Read};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use walkdir::WalkDir;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriveInfo {
    pub letter: String,
    pub label: String,
    pub path: String,
    pub total_bytes: u64,
    pub free_bytes: u64,
    pub used_percent: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpecialFolder {
    pub id: String,
    pub label: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    pub id: String,
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub ext: String,
    pub file_type: String,
    pub size_bytes: u64,
    pub modified_epoch: u64,
    pub is_hidden: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DirListing {
    pub path: String,
    pub parent: Option<String>,
    pub items: Vec<FileEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilePreview {
    pub path: String,
    pub preview_kind: String, // "text" | "image" | "binary" | "dir"
    pub is_text: bool,
    pub content: String,
    pub mime: Option<String>,
    pub truncated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum UndoAction {
    CreateFolder {
        created: String,
    },
    Rename {
        from: String,
        to: String,
    },
    Move {
        from: String,
        to: String,
    },
    Copy {
        created: String,
        #[serde(default)]
        expected_modified: u64,
        #[serde(default)]
        expected_size: u64,
    },
}

pub fn snapshot_item_meta(path: &Path) -> (u64, u64) {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            let mtime = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let size = if meta.is_file() { meta.len() } else { 0 };
            (mtime, size)
        }
        Err(_) => (0, 0),
    }
}

#[derive(Debug, Default)]
pub struct OperationHistory {
    stack: Vec<UndoAction>,
}

impl OperationHistory {
    pub fn push(&mut self, action: UndoAction) {
        if self.stack.len() >= 50 {
            self.stack.remove(0);
        }
        self.stack.push(action);
    }

    /// Undoes the last recorded filesystem operation.
    /// Moves created/copied items to the OS Recycle Bin (never permanent delete),
    /// and requires `force = true` if the target's contents were modified since creation.
    pub fn undo_last(&mut self, force: bool) -> Result<String, String> {
        let action = self
            .stack
            .pop()
            .ok_or_else(|| "Nothing to undo".to_string())?;
        match action {
            UndoAction::CreateFolder { created } => {
                let p = Path::new(&created);
                if p.symlink_metadata().is_ok() {
                    let is_non_empty = p.is_dir()
                        && fs::read_dir(p)
                            .map(|mut rd| rd.next().is_some())
                            .unwrap_or(true);
                    if is_non_empty && !force {
                        self.stack.push(UndoAction::CreateFolder {
                            created: created.clone(),
                        });
                        return Err(format!(
                            "CONFIRM_UNDO:Folder '{created}' is no longer empty. Move it to Recycle Bin anyway?"
                        ));
                    }
                    trash::delete(p).map_err(|e| format!("Undo create failed (Recycle Bin): {e}"))?;
                }
                Ok(format!("Moved created folder to Recycle Bin: {}", created))
            }
            UndoAction::Rename { from, to } => {
                let from_p = Path::new(&from);
                let to_p = Path::new(&to);
                let case_only = same_parent_case_only(to_p, from_p);
                if !case_only && from_p.symlink_metadata().is_ok() {
                    self.stack.push(UndoAction::Rename { from, to });
                    return Err("Undo rename aborted: original path already exists".into());
                }
                fs::rename(to_p, from_p).map_err(|e| format!("Undo rename failed: {e}"))?;
                Ok(format!("Restored name to {}", from))
            }
            UndoAction::Move { from, to } => {
                let from_p = Path::new(&from);
                let to_p = Path::new(&to);
                if from_p.symlink_metadata().is_ok() {
                    self.stack.push(UndoAction::Move { from, to });
                    return Err("Undo move aborted: original destination already exists".into());
                }
                move_path_raw(to_p, from_p)
                    .map_err(|e| format!("Undo move failed: {e}"))?;
                Ok(format!("Moved back to {}", from))
            }
            UndoAction::Copy {
                created,
                expected_modified,
                expected_size,
            } => {
                let p = Path::new(&created);
                if p.symlink_metadata().is_ok() {
                    let (cur_mod, cur_size) = snapshot_item_meta(p);
                    let changed = (expected_modified != 0 && cur_mod != expected_modified)
                        || (p.is_file() && expected_size != 0 && cur_size != expected_size);
                    if changed && !force {
                        self.stack.push(UndoAction::Copy {
                            created: created.clone(),
                            expected_modified,
                            expected_size,
                        });
                        return Err(format!(
                            "CONFIRM_UNDO:Copied item '{created}' was modified after creation. Move it to Recycle Bin anyway?"
                        ));
                    }
                    trash::delete(p).map_err(|e| format!("Undo copy failed (Recycle Bin): {e}"))?;
                }
                Ok(format!("Moved copied item to Recycle Bin: {}", created))
            }
        }
    }
}

#[cfg(windows)]
fn resolve_known_folder(folder_id: &windows::core::GUID) -> Option<PathBuf> {
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{SHGetKnownFolderPath, KF_FLAG_DEFAULT};

    unsafe {
        let pwstr = SHGetKnownFolderPath(folder_id, KF_FLAG_DEFAULT, None).ok()?;
        let path_str = pwstr.to_string().ok();
        CoTaskMemFree(Some(pwstr.as_ptr() as *const _));
        path_str.filter(|s| !s.is_empty()).map(PathBuf::from)
    }
}

pub fn get_special_folders() -> Vec<SpecialFolder> {
    let home = std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("HOME"))
        .ok()
        .map(PathBuf::from);
    let mut out = Vec::new();

    if let Some(ref h) = home {
        if h.exists() {
            out.push(SpecialFolder {
                id: "home".into(),
                label: "Home".into(),
                path: h.to_string_lossy().to_string(),
            });
        }
    }

    #[cfg(windows)]
    {
        use windows::Win32::UI::Shell::{
            FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_Music,
            FOLDERID_Pictures, FOLDERID_Videos,
        };
        let known = [
            ("desktop", "Desktop", &FOLDERID_Desktop, "Desktop"),
            ("downloads", "Downloads", &FOLDERID_Downloads, "Downloads"),
            ("documents", "Documents", &FOLDERID_Documents, "Documents"),
            ("pictures", "Pictures", &FOLDERID_Pictures, "Pictures"),
            ("music", "Music", &FOLDERID_Music, "Music"),
            ("videos", "Videos", &FOLDERID_Videos, "Videos"),
        ];
        for (id, label, guid, fallback_sub) in known {
            let resolved = resolve_known_folder(guid)
                .or_else(|| home.as_ref().map(|h| h.join(fallback_sub)));
            if let Some(path) = resolved {
                if path.exists() {
                    out.push(SpecialFolder {
                        id: id.into(),
                        label: label.into(),
                        path: path.to_string_lossy().to_string(),
                    });
                }
            }
        }
    }

    #[cfg(not(windows))]
    if let Some(h) = home {
        let candidates = [
            ("desktop", "Desktop", h.join("Desktop")),
            ("downloads", "Downloads", h.join("Downloads")),
            ("documents", "Documents", h.join("Documents")),
            ("pictures", "Pictures", h.join("Pictures")),
            ("music", "Music", h.join("Music")),
            ("videos", "Videos", h.join("Videos")),
        ];
        for (id, label, path) in candidates {
            if path.exists() {
                out.push(SpecialFolder {
                    id: id.into(),
                    label: label.into(),
                    path: path.to_string_lossy().to_string(),
                });
            }
        }
    }

    out
}

pub fn list_drives() -> Vec<DriveInfo> {
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use std::sync::mpsc;
        use std::time::Duration;
        use windows::core::PCWSTR;
        use windows::Win32::Storage::FileSystem::{
            GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW,
        };
        const DRIVE_REMOVABLE: u32 = 2;
        const DRIVE_FIXED: u32 = 3;
        const DRIVE_REMOTE: u32 = 4;
        const DRIVE_RAMDISK: u32 = 6;

        let mask = unsafe { GetLogicalDrives() };
        let mut candidates: Vec<(char, u32)> = Vec::new();
        for i in 0..26u32 {
            if (mask & (1 << i)) != 0 {
                let letter = (b'A' + i as u8) as char;
                let root = format!("{letter}:\\");
                let wide: Vec<u16> = OsStr::new(&root)
                    .encode_wide()
                    .chain(std::iter::once(0))
                    .collect();
                let dtype = unsafe { GetDriveTypeW(PCWSTR(wide.as_ptr())) };
                if matches!(dtype, DRIVE_FIXED | DRIVE_REMOVABLE | DRIVE_REMOTE | DRIVE_RAMDISK) {
                    candidates.push((letter, dtype));
                }
            }
        }

        // Probe every drive in parallel with a short timeout so slow or offline network drives
        // never block startup drive detection.
        let mut receivers = Vec::with_capacity(candidates.len());
        for (letter, dtype) in candidates {
            let (tx, rx) = mpsc::channel();
            std::thread::spawn(move || {
                let root = format!("{letter}:\\");
                let wide: Vec<u16> = OsStr::new(&root)
                    .encode_wide()
                    .chain(std::iter::once(0))
                    .collect();
                let mut free_avail = 0u64;
                let mut total = 0u64;
                let mut total_free = 0u64;
                let ok = unsafe {
                    GetDiskFreeSpaceExW(
                        PCWSTR(wide.as_ptr()),
                        Some(&mut free_avail),
                        Some(&mut total),
                        Some(&mut total_free),
                    )
                    .is_ok()
                };
                if (ok && total > 0) || dtype == DRIVE_REMOTE {
                    let mut vol_name = [0u16; 261];
                    let vol_ok = unsafe {
                        GetVolumeInformationW(
                            PCWSTR(wide.as_ptr()),
                            Some(&mut vol_name),
                            None,
                            None,
                            None,
                            None,
                        )
                        .is_ok()
                    };
                    let real_label = if vol_ok {
                        let end = vol_name.iter().position(|&c| c == 0).unwrap_or(0);
                        String::from_utf16_lossy(&vol_name[..end]).trim().to_string()
                    } else {
                        String::new()
                    };
                    let label = if !real_label.is_empty() {
                        format!("{real_label} ({letter}:)")
                    } else if dtype == DRIVE_REMOTE {
                        format!("Network Drive ({letter}:)")
                    } else if dtype == DRIVE_REMOVABLE {
                        format!("Removable Disk ({letter}:)")
                    } else {
                        format!("Local Disk ({letter}:)")
                    };
                    let used = total.saturating_sub(total_free);
                    let pct = if total > 0 {
                        ((used as f64 / total as f64) * 100.0).round() as u8
                    } else {
                        0
                    };
                    let _ = tx.send(Some(DriveInfo {
                        letter: format!("{letter}:"),
                        label,
                        path: root,
                        total_bytes: total,
                        free_bytes: total_free,
                        used_percent: pct,
                    }));
                } else {
                    let _ = tx.send(None);
                }
            });
            receivers.push((letter, dtype, rx));
        }

        let mut drives = Vec::new();
        for (letter, dtype, rx) in receivers {
            let timeout = if dtype == DRIVE_REMOTE {
                Duration::from_millis(600)
            } else {
                Duration::from_millis(1200)
            };
            match rx.recv_timeout(timeout) {
                Ok(Some(info)) => drives.push(info),
                Ok(None) => {}
                Err(_) if dtype == DRIVE_REMOTE => {
                    // Include slow/sleeping network drive immediately without blocking UI
                    drives.push(DriveInfo {
                        letter: format!("{letter}:"),
                        label: format!("Network Drive ({letter}:)"),
                        path: format!("{letter}:\\"),
                        total_bytes: 0,
                        free_bytes: 0,
                        used_percent: 0,
                    });
                }
                Err(_) => {}
            }
        }
        drives.sort_by(|a, b| a.letter.cmp(&b.letter));
        return drives;
    }

    #[cfg(not(windows))]
    {
        vec![DriveInfo {
            letter: "/".to_string(),
            label: "Root Volume".to_string(),
            path: "/".to_string(),
            total_bytes: 0,
            free_bytes: 0,
            used_percent: 0,
        }]
    }
}

pub fn list_directory(path: &str) -> Result<DirListing, String> {
    let dir_path = validate_path(path)?.to_path_buf();
    let read = fs::read_dir(&dir_path).map_err(|e| format!("Failed to read {path}: {e}"))?;
    let mut items = Vec::new();

    for entry_res in read.flatten() {
        let entry_path = entry_res.path();
        let meta = match entry_res.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };
        let name = entry_res.file_name().to_string_lossy().to_string();
        let is_dir = meta.is_dir();
        let ext = if is_dir {
            String::new()
        } else {
            entry_path
                .extension()
                .map(|e| e.to_string_lossy().to_lowercase())
                .unwrap_or_default()
        };
        let file_type = classify_type(is_dir, &ext);
        let modified_epoch = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        #[cfg(windows)]
        let (is_hidden, is_system) = {
            use std::os::windows::fs::MetadataExt;
            let attrs = meta.file_attributes();
            const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
            const FILE_ATTRIBUTE_SYSTEM: u32 = 0x4;
            (
                name.starts_with('.') || (attrs & FILE_ATTRIBUTE_HIDDEN) != 0,
                (attrs & FILE_ATTRIBUTE_SYSTEM) != 0,
            )
        };
        #[cfg(not(windows))]
        let (is_hidden, is_system) = (name.starts_with('.'), false);

        // Skip OS-protected system entries (e.g. pagefile.sys, hiberfil.sys, $Recycle.Bin)
        if is_system {
            continue;
        }
        let full_path = entry_path.to_string_lossy().to_string();

        items.push(FileEntry {
            id: full_path.clone(),
            name,
            path: full_path,
            is_dir,
            ext,
            file_type,
            size_bytes: if is_dir { 0 } else { meta.len() },
            modified_epoch,
            is_hidden,
        });
    }

    items.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    let parent = dir_path
        .parent()
        .map(|p| p.to_string_lossy().to_string())
        .filter(|p| !p.is_empty());

    Ok(DirListing {
        path: dir_path.to_string_lossy().to_string(),
        parent,
        items,
    })
}

fn classify_type(is_dir: bool, ext: &str) -> String {
    if is_dir {
        return "Folder".to_string();
    }
    match ext {
        "rs" => "Rust Source",
        "ts" | "tsx" => "TypeScript",
        "js" | "jsx" => "JavaScript",
        "toml" => "TOML Config",
        "json" => "JSON",
        "md" => "Markdown",
        "zip" | "7z" | "rar" => "Archive",
        "exe" | "msi" => "Application",
        "png" | "jpg" | "jpeg" | "webp" | "svg" | "ico" | "gif" | "bmp" => "Image",
        "pdf" => "PDF Document",
        "" => "File",
        other => return format!("{} File", other.to_uppercase()),
    }
    .to_string()
}

fn image_mime(ext: &str) -> Option<&'static str> {
    match ext {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "webp" => Some("image/webp"),
        "gif" => Some("image/gif"),
        "bmp" => Some("image/bmp"),
        "ico" => Some("image/x-icon"),
        "svg" => Some("image/svg+xml"),
        _ => None,
    }
}

pub fn read_preview(path: &str, max_bytes: usize) -> Result<FilePreview, String> {
    let p = validate_path(path)?;
    if p.is_dir() {
        let count = fs::read_dir(p).map(|r| r.count()).unwrap_or(0);
        return Ok(FilePreview {
            path: path.to_string(),
            preview_kind: "dir".into(),
            is_text: true,
            content: format!("Directory: {}\nContains {} items", p.display(), count),
            mime: None,
            truncated: false,
        });
    }

    let ext = p
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let meta_len = fs::metadata(p).map(|m| m.len() as usize).unwrap_or(0);

    // Return inline base64 thumbnail for images up to 2 MB
    if let Some(mime) = image_mime(&ext) {
        if meta_len <= 2 * 1024 * 1024 {
            let bytes = fs::read(p).map_err(|e| format!("Cannot read image {path}: {e}"))?;
            let encoded = base64::engine::general_purpose::STANDARD.encode(&bytes);
            return Ok(FilePreview {
                path: path.to_string(),
                preview_kind: "image".into(),
                is_text: false,
                content: format!("data:{mime};base64,{encoded}"),
                mime: Some(mime.into()),
                truncated: false,
            });
        }
    }

    let mut f = File::open(p).map_err(|e| format!("Cannot open {path}: {e}"))?;
    let mut buf = vec![0u8; max_bytes.min(meta_len)];
    let n = f.read(&mut buf).map_err(|e| format!("Read error: {e}"))?;
    buf.truncate(n);

    if buf.contains(&0) {
        return Ok(FilePreview {
            path: path.to_string(),
            preview_kind: "binary".into(),
            is_text: false,
            content: format!("Binary file ({} bytes)", meta_len),
            mime: None,
            truncated: false,
        });
    }

    let content = String::from_utf8_lossy(&buf).to_string();
    Ok(FilePreview {
        path: path.to_string(),
        preview_kind: "text".into(),
        is_text: true,
        content,
        mime: None,
        truncated: meta_len > max_bytes,
    })
}

const RESERVED_WIN_NAMES: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// Rejects empty paths or embedded NUL bytes before invoking filesystem APIs.
pub fn validate_path(path: &str) -> Result<&Path, String> {
    if path.trim().is_empty() {
        return Err("Path cannot be empty".into());
    }
    if path.contains('\0') {
        return Err("Path contains invalid NUL byte".into());
    }
    Ok(Path::new(path))
}

/// Validates a single file or folder name against path traversal and Windows filename rules.
pub fn validate_entry_name(name: &str) -> Result<&str, String> {
    if name.is_empty() || name.trim().is_empty() {
        return Err("Name cannot be empty".into());
    }
    if name == "." || name == ".." {
        return Err("Name cannot be '.' or '..'".into());
    }
    if name.contains('/') || name.contains('\\') || name.contains('\0') {
        return Err("Name cannot contain path separators".into());
    }
    if name.ends_with('.') || name.ends_with(' ') {
        return Err("Name cannot end with a space or dot on Windows".into());
    }
    for ch in name.chars() {
        if (ch as u32) < 0x20 || matches!(ch, '<' | '>' | ':' | '"' | '|' | '?' | '*') {
            return Err(format!("Name contains invalid character '{ch}'"));
        }
    }
    let stem = name.split('.').next().unwrap_or(name).to_ascii_uppercase();
    if RESERVED_WIN_NAMES.contains(&stem.as_str()) {
        return Err(format!("'{name}' is a reserved Windows device name"));
    }
    Ok(name)
}

fn same_parent_case_only(src: &Path, dst: &Path) -> bool {
    if src.parent() != dst.parent() {
        return false;
    }
    match (src.file_name(), dst.file_name()) {
        (Some(a), Some(b)) => {
            let a_s = a.to_string_lossy();
            let b_s = b.to_string_lossy();
            a_s != b_s && a_s.eq_ignore_ascii_case(&b_s)
        }
        _ => false,
    }
}

/// Prevents copying or moving a directory into itself or any of its descendants.
fn ensure_not_self_or_descendant(src: &Path, dst_dir: &Path) -> Result<(), String> {
    let canon_src = fs::canonicalize(src)
        .map_err(|e| format!("Cannot resolve source path {}: {e}", src.display()))?;
    let canon_dst = fs::canonicalize(dst_dir)
        .map_err(|e| format!("Cannot resolve destination path {}: {e}", dst_dir.display()))?;
    if canon_dst == canon_src || canon_dst.starts_with(&canon_src) {
        return Err("Cannot copy or move a folder into itself or one of its subfolders".into());
    }
    Ok(())
}

pub fn create_folder(parent: &str, name: &str) -> Result<String, String> {
    let parent_path = validate_path(parent)?;
    let valid_name = validate_entry_name(name)?;
    let target = parent_path.join(valid_name);
    if target.symlink_metadata().is_ok() {
        return Err(format!("A file or folder named '{valid_name}' already exists"));
    }
    fs::create_dir(&target).map_err(|e| format!("Failed to create folder: {e}"))?;
    Ok(target.to_string_lossy().to_string())
}

pub fn rename_item(path: &str, new_name: &str) -> Result<String, String> {
    let src = validate_path(path)?;
    let valid_name = validate_entry_name(new_name)?;
    let parent = src.parent().ok_or_else(|| "Invalid path".to_string())?;
    let dst = parent.join(valid_name);
    if src == dst {
        return Ok(dst.to_string_lossy().to_string());
    }
    let case_only = same_parent_case_only(src, &dst);
    if !case_only && dst.symlink_metadata().is_ok() {
        return Err(format!("Destination already exists: {valid_name}"));
    }
    fs::rename(src, &dst).map_err(|e| format!("Rename failed: {e}"))?;
    Ok(dst.to_string_lossy().to_string())
}

fn copy_symlink_entry(src: &Path, dst: &Path) -> Result<(), String> {
    let link_target = fs::read_link(src)
        .map_err(|e| format!("Failed to read symlink {}: {e}", src.display()))?;
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&link_target, dst)
            .map_err(|e| format!("Failed to create symlink {}: {e}", dst.display()))?;
    }
    #[cfg(windows)]
    {
        let is_dir_link = fs::metadata(src).map(|m| m.is_dir()).unwrap_or(false);
        if is_dir_link {
            std::os::windows::fs::symlink_dir(&link_target, dst)
                .map_err(|e| format!("Failed to create directory symlink {}: {e}", dst.display()))?;
        } else {
            std::os::windows::fs::symlink_file(&link_target, dst)
                .map_err(|e| format!("Failed to create file symlink {}: {e}", dst.display()))?;
        }
    }
    Ok(())
}

fn copy_file_verified(src: &Path, dst: &Path) -> Result<(), String> {
    let expected_len = fs::metadata(src)
        .map_err(|e| format!("Cannot stat {}: {e}", src.display()))?
        .len();
    let copied = fs::copy(src, dst)
        .map_err(|e| format!("Copy failed for {}: {e}", src.display()))?;
    if copied != expected_len {
        return Err(format!(
            "Incomplete copy for {}: expected {expected_len} bytes, copied {copied}",
            src.display()
        ));
    }
    Ok(())
}

fn copy_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    if let Some(dst_parent) = dst.parent() {
        if dst_parent.exists() && src.is_dir() {
            ensure_not_self_or_descendant(src, dst_parent)?;
        }
    }
    let src_meta = fs::symlink_metadata(src)
        .map_err(|e| format!("Cannot inspect source {}: {e}", src.display()))?;

    if src_meta.file_type().is_symlink() {
        return copy_symlink_entry(src, dst);
    }

    if src_meta.is_dir() {
        for entry_res in WalkDir::new(src).follow_links(false) {
            let entry = entry_res.map_err(|e| format!("Directory walk error: {e}"))?;
            let rel = entry
                .path()
                .strip_prefix(src)
                .map_err(|e| format!("Path strip error: {e}"))?;
            let target = dst.join(rel);
            let ft = entry.file_type();
            if ft.is_symlink() {
                if let Some(p) = target.parent() {
                    fs::create_dir_all(p).map_err(|e| e.to_string())?;
                }
                copy_symlink_entry(entry.path(), &target)?;
            } else if ft.is_dir() {
                fs::create_dir_all(&target).map_err(|e| e.to_string())?;
            } else {
                if let Some(p) = target.parent() {
                    fs::create_dir_all(p).map_err(|e| e.to_string())?;
                }
                copy_file_verified(entry.path(), &target)?;
            }
        }
    } else {
        copy_file_verified(src, dst)?;
    }
    Ok(())
}

fn move_path_raw(src: &Path, dst: &Path) -> Result<(), String> {
    if dst.symlink_metadata().is_ok() {
        return Err(format!("Destination already exists: {}", dst.display()));
    }
    if let Some(dst_parent) = dst.parent() {
        if dst_parent.exists() && src.is_dir() {
            ensure_not_self_or_descendant(src, dst_parent)?;
        }
    }
    if fs::rename(src, dst).is_ok() {
        return Ok(());
    }
    // Cross-device fallback: copy completely and verify before removing source
    copy_recursive(src, dst)?;
    if dst.symlink_metadata().is_err() {
        return Err("Move verification failed: destination missing after copy".into());
    }
    let src_meta = fs::symlink_metadata(src).map_err(|e| e.to_string())?;
    if src_meta.file_type().is_symlink() {
        // Remove the symlink/junction itself without touching its target
        if fs::remove_file(src).is_err() {
            fs::remove_dir(src).map_err(|e| format!("Failed to remove source symlink: {e}"))?;
        }
    } else if src_meta.is_dir() {
        fs::remove_dir_all(src).map_err(|e| format!("Failed to remove source folder after copy: {e}"))?;
    } else {
        fs::remove_file(src).map_err(|e| format!("Failed to remove source file after copy: {e}"))?;
    }
    Ok(())
}

fn unique_dest(dst_dir: &Path, name: &std::ffi::OsStr) -> Result<PathBuf, String> {
    let candidate = dst_dir.join(name);
    if candidate.symlink_metadata().is_err() {
        return Ok(candidate);
    }
    let stem = Path::new(name)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "item".into());
    let ext = Path::new(name)
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    for i in 1..=999 {
        let next = dst_dir.join(format!("{stem} ({i}){ext}"));
        if next.symlink_metadata().is_err() {
            return Ok(next);
        }
    }
    Err(format!(
        "Cannot find a free destination name for '{}' after 999 attempts",
        name.to_string_lossy()
    ))
}

pub fn copy_item(src_path: &str, dst_dir: &str) -> Result<String, String> {
    let src = validate_path(src_path)?;
    let dst_parent = validate_path(dst_dir)?;
    if src.is_dir() {
        ensure_not_self_or_descendant(src, dst_parent)?;
    }
    let name = src
        .file_name()
        .ok_or_else(|| "Invalid source file name".to_string())?;
    let dst = unique_dest(dst_parent, name)?;
    copy_recursive(src, &dst)?;
    Ok(dst.to_string_lossy().to_string())
}

pub fn move_item(src_path: &str, dst_dir: &str) -> Result<String, String> {
    let src = validate_path(src_path)?;
    let dst_parent = validate_path(dst_dir)?;
    if src.is_dir() {
        ensure_not_self_or_descendant(src, dst_parent)?;
    }
    let name = src
        .file_name()
        .ok_or_else(|| "Invalid source file name".to_string())?;
    let dst = unique_dest(dst_parent, name)?;
    move_path_raw(src, &dst)?;
    Ok(dst.to_string_lossy().to_string())
}

pub fn delete_to_trash(path: &str) -> Result<(), String> {
    let validated = validate_path(path)?;
    trash::delete(validated).map_err(|e| format!("Failed to move to Recycle Bin: {e}"))
}

fn stream_file_into_zip<W: io::Write + io::Seek>(
    zip: &mut ZipWriter<W>,
    src_file: &Path,
    entry_name: String,
    opts: SimpleFileOptions,
) -> Result<(), String> {
    zip.start_file(entry_name, opts).map_err(|e| e.to_string())?;
    let f = File::open(src_file)
        .map_err(|e| format!("Cannot open {} for zip: {e}", src_file.display()))?;
    let mut reader = BufReader::with_capacity(64 * 1024, f);
    io::copy(&mut reader, zip)
        .map_err(|e| format!("Failed streaming {} into zip: {e}", src_file.display()))?;
    Ok(())
}

pub fn compress_to_zip(src_path: &str, dest_zip: &str) -> Result<String, String> {
    let src = validate_path(src_path)?;
    let dest_path = validate_path(dest_zip)?;
    if dest_path.symlink_metadata().is_ok() {
        return Err(format!("Archive already exists: {}", dest_path.display()));
    }
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(dest_path)
        .map_err(|e| format!("Cannot create zip: {e}"))?;
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    if src.is_file() {
        let name = src
            .file_name()
            .ok_or_else(|| "Invalid filename".to_string())?
            .to_string_lossy()
            .to_string();
        stream_file_into_zip(&mut zip, src, name, opts)?;
    } else {
        for entry_res in WalkDir::new(src).follow_links(false) {
            let entry = entry_res.map_err(|e| format!("Zip walk error: {e}"))?;
            let p = entry.path();
            let rel = p.strip_prefix(src).map_err(|e| e.to_string())?;
            if rel.as_os_str().is_empty() {
                continue;
            }
            let rel_str = rel.to_string_lossy().replace('\\', "/");
            if entry.file_type().is_dir() {
                zip.add_directory(rel_str, opts).map_err(|e| e.to_string())?;
            } else if entry.file_type().is_file() {
                stream_file_into_zip(&mut zip, p, rel_str, opts)?;
            }
        }
    }
    zip.finish().map_err(|e| e.to_string())?;
    Ok(dest_zip.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh_dir(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("navera_fs_{name}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn rename_blocks_overwrite_and_invalid_names() {
        let tmp = fresh_dir("rename_safe");
        let a = tmp.join("a.txt");
        let b = tmp.join("b.txt");
        fs::write(&a, "alpha").unwrap();
        fs::write(&b, "beta").unwrap();

        assert!(rename_item(a.to_str().unwrap(), "b.txt").is_err());
        assert_eq!(fs::read_to_string(&b).unwrap(), "beta");

        assert!(rename_item(a.to_str().unwrap(), "../escape.txt").is_err());
        assert!(rename_item(a.to_str().unwrap(), "sub/file.txt").is_err());
        assert!(rename_item(a.to_str().unwrap(), "CON.txt").is_err());
        assert!(rename_item(a.to_str().unwrap(), "bad:name.txt").is_err());
        assert!(rename_item(a.to_str().unwrap(), "trailing.").is_err());

        // Case-only rename is allowed
        let renamed = rename_item(a.to_str().unwrap(), "A.txt").unwrap();
        assert!(Path::new(&renamed).exists());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn create_folder_rejects_existing_and_undo_protects_non_empty() {
        let tmp = fresh_dir("create_undo");
        let created = create_folder(tmp.to_str().unwrap(), "my_dir").unwrap();
        // Second create on existing folder must fail
        assert!(create_folder(tmp.to_str().unwrap(), "my_dir").is_err());

        // Put a user file inside and verify undo requires confirmation
        fs::write(Path::new(&created).join("keep.txt"), "important").unwrap();
        let mut hist = OperationHistory::default();
        hist.push(UndoAction::CreateFolder {
            created: created.clone(),
        });
        let err = hist.undo_last(false).unwrap_err();
        assert!(err.starts_with("CONFIRM_UNDO:"));
        assert!(Path::new(&created).join("keep.txt").exists());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn copy_and_move_block_self_recursion() {
        let tmp = fresh_dir("self_recurse");
        let parent = tmp.join("folder");
        let child = parent.join("sub");
        fs::create_dir_all(&child).unwrap();
        fs::write(child.join("doc.txt"), "hi").unwrap();

        assert!(copy_item(parent.to_str().unwrap(), parent.to_str().unwrap()).is_err());
        assert!(copy_item(parent.to_str().unwrap(), child.to_str().unwrap()).is_err());
        assert!(move_item(parent.to_str().unwrap(), child.to_str().unwrap()).is_err());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn zip_does_not_overwrite_existing_and_unique_dest_errors_after_999() {
        let tmp = fresh_dir("zip_unique");
        let sample = tmp.join("hello.rs");
        fs::write(&sample, "fn main() {}").unwrap();
        let zip_out = tmp.join("hello.zip");
        compress_to_zip(sample.to_str().unwrap(), zip_out.to_str().unwrap()).unwrap();
        assert!(zip_out.exists());
        // Second zip to same path must fail rather than overwrite
        assert!(compress_to_zip(sample.to_str().unwrap(), zip_out.to_str().unwrap()).is_err());

        // Exhaust 999 unique names
        let flood = tmp.join("flood");
        fs::create_dir_all(&flood).unwrap();
        fs::write(flood.join("x.txt"), "").unwrap();
        for i in 1..=999 {
            fs::write(flood.join(format!("x ({i}).txt")), "").unwrap();
        }
        assert!(unique_dest(&flood, std::ffi::OsStr::new("x.txt")).is_err());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn image_preview_returns_single_data_url_prefix() {
        let tmp = fresh_dir("img_preview");
        let img = tmp.join("pixel.png");
        fs::write(&img, [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]).unwrap();
        let prev = read_preview(img.to_str().unwrap(), 1024).unwrap();
        assert_eq!(prev.preview_kind, "image");
        assert_eq!(prev.mime.as_deref(), Some("image/png"));
        assert!(prev.content.starts_with("data:image/png;base64,"));
        assert!(!prev.content.starts_with("data:image/png;base64,data:"));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn validate_path_rejects_empty_and_nul() {
        assert!(validate_path("").is_err());
        assert!(validate_path("   ").is_err());
        assert!(validate_path("C:\\foo\0bar").is_err());
        assert!(list_directory("").is_err());
    }

    #[test]
    fn streaming_zip_preserves_nested_files_and_contents() {
        let tmp = fresh_dir("stream_zip");
        let root = tmp.join("bundle");
        let sub = root.join("nested");
        fs::create_dir_all(&sub).unwrap();
        let big_payload = "NaveraStreamingZipTest0123456789".repeat(8192);
        fs::write(root.join("readme.txt"), "hello navera").unwrap();
        fs::write(sub.join("large.bin"), &big_payload).unwrap();

        let archive_path = tmp.join("bundle.zip");
        compress_to_zip(root.to_str().unwrap(), archive_path.to_str().unwrap()).unwrap();

        let f = File::open(&archive_path).unwrap();
        let mut archive = zip::ZipArchive::new(f).unwrap();
        let mut read_back = String::new();
        archive
            .by_name("nested/large.bin")
            .unwrap()
            .read_to_string(&mut read_back)
            .unwrap();
        assert_eq!(read_back.len(), big_payload.len());
        assert_eq!(read_back, big_payload);

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn copy_and_move_preserve_nested_tree_and_fail_cleanly_on_missing_src() {
        let tmp = fresh_dir("move_tree");
        let src_dir = tmp.join("src_tree");
        let dst_parent = tmp.join("dst");
        fs::create_dir_all(src_dir.join("a/b")).unwrap();
        fs::create_dir_all(&dst_parent).unwrap();
        fs::write(src_dir.join("a/b/data.txt"), "payload").unwrap();

        let moved = move_item(src_dir.to_str().unwrap(), dst_parent.to_str().unwrap()).unwrap();
        assert!(!src_dir.exists());
        assert_eq!(
            fs::read_to_string(Path::new(&moved).join("a/b/data.txt")).unwrap(),
            "payload"
        );
        // Moving non-existent source fails cleanly
        assert!(move_item(src_dir.to_str().unwrap(), dst_parent.to_str().unwrap()).is_err());

        let _ = fs::remove_dir_all(&tmp);
    }
}
