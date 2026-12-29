use base64::Engine;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{Read, Write};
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
    CreateFolder { created: String },
    Rename { from: String, to: String },
    Move { from: String, to: String },
    Copy { created: String },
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

    pub fn undo_last(&mut self) -> Result<String, String> {
        let action = self
            .stack
            .pop()
            .ok_or_else(|| "Nothing to undo".to_string())?;
        match action {
            UndoAction::CreateFolder { created } => {
                let p = Path::new(&created);
                if p.exists() {
                    fs::remove_dir_all(p).map_err(|e| format!("Undo create failed: {e}"))?;
                }
                Ok(format!("Removed created folder {}", created))
            }
            UndoAction::Rename { from, to } => {
                fs::rename(&to, &from).map_err(|e| format!("Undo rename failed: {e}"))?;
                Ok(format!("Restored name to {}", from))
            }
            UndoAction::Move { from, to } => {
                move_path_raw(Path::new(&to), Path::new(&from))
                    .map_err(|e| format!("Undo move failed: {e}"))?;
                Ok(format!("Moved back to {}", from))
            }
            UndoAction::Copy { created } => {
                let p = Path::new(&created);
                if p.exists() {
                    if p.is_dir() {
                        fs::remove_dir_all(p).map_err(|e| format!("Undo copy failed: {e}"))?;
                    } else {
                        fs::remove_file(p).map_err(|e| format!("Undo copy failed: {e}"))?;
                    }
                }
                Ok(format!("Removed copied item {}", created))
            }
        }
    }
}

pub fn get_special_folders() -> Vec<SpecialFolder> {
    let home = std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("HOME"))
        .ok()
        .map(PathBuf::from);
    let mut out = Vec::new();
    if let Some(h) = home {
        let candidates = [
            ("home", "Home", h.clone()),
            ("desktop", "Desktop", h.join("Desktop")),
            ("downloads", "Downloads", h.join("Downloads")),
            ("documents", "Documents", h.join("Documents")),
            ("pictures", "Pictures", h.join("Pictures")),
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
        use windows::core::PCWSTR;
        use windows::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetLogicalDrives};

        let mut drives = Vec::new();
        let mask = unsafe { GetLogicalDrives() };
        for i in 0..26u32 {
            if (mask & (1 << i)) != 0 {
                let letter = (b'A' + i as u8) as char;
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
                if ok && total > 0 {
                    let used = total.saturating_sub(total_free);
                    let pct = ((used as f64 / total as f64) * 100.0).round() as u8;
                    drives.push(DriveInfo {
                        letter: format!("{letter}:"),
                        label: format!("Local Disk ({letter}:)"),
                        path: root,
                        total_bytes: total,
                        free_bytes: total_free,
                        used_percent: pct,
                    });
                }
            }
        }
        drives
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
    let dir_path = PathBuf::from(path);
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
        let is_hidden = name.starts_with('.');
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
    let p = Path::new(path);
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

pub fn create_folder(parent: &str, name: &str) -> Result<String, String> {
    let target = Path::new(parent).join(name);
    fs::create_dir_all(&target).map_err(|e| format!("Failed to create folder: {e}"))?;
    Ok(target.to_string_lossy().to_string())
}

pub fn rename_item(path: &str, new_name: &str) -> Result<String, String> {
    let src = Path::new(path);
    let parent = src.parent().ok_or_else(|| "Invalid path".to_string())?;
    let dst = parent.join(new_name);
    fs::rename(src, &dst).map_err(|e| format!("Rename failed: {e}"))?;
    Ok(dst.to_string_lossy().to_string())
}

fn copy_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    if src.is_dir() {
        for entry in WalkDir::new(src).into_iter().flatten() {
            let rel = entry.path().strip_prefix(src).map_err(|e| e.to_string())?;
            let target = dst.join(rel);
            if entry.file_type().is_dir() {
                fs::create_dir_all(&target).map_err(|e| e.to_string())?;
            } else {
                if let Some(p) = target.parent() {
                    fs::create_dir_all(p).map_err(|e| e.to_string())?;
                }
                fs::copy(entry.path(), &target).map_err(|e| e.to_string())?;
            }
        }
    } else {
        fs::copy(src, dst).map_err(|e| format!("Copy failed: {e}"))?;
    }
    Ok(())
}

fn move_path_raw(src: &Path, dst: &Path) -> Result<(), String> {
    if fs::rename(src, dst).is_ok() {
        return Ok(());
    }
    copy_recursive(src, dst)?;
    if src.is_dir() {
        fs::remove_dir_all(src).map_err(|e| e.to_string())?;
    } else {
        fs::remove_file(src).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn unique_dest(dst_dir: &Path, name: &std::ffi::OsStr) -> PathBuf {
    let candidate = dst_dir.join(name);
    if !candidate.exists() {
        return candidate;
    }
    let stem = Path::new(name)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "item".into());
    let ext = Path::new(name)
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    for i in 1..1000 {
        let next = dst_dir.join(format!("{stem} ({i}){ext}"));
        if !next.exists() {
            return next;
        }
    }
    candidate
}

pub fn copy_item(src_path: &str, dst_dir: &str) -> Result<String, String> {
    let src = Path::new(src_path);
    let name = src
        .file_name()
        .ok_or_else(|| "Invalid source file name".to_string())?;
    let dst = unique_dest(Path::new(dst_dir), name);
    copy_recursive(src, &dst)?;
    Ok(dst.to_string_lossy().to_string())
}

pub fn move_item(src_path: &str, dst_dir: &str) -> Result<String, String> {
    let src = Path::new(src_path);
    let name = src
        .file_name()
        .ok_or_else(|| "Invalid source file name".to_string())?;
    let dst = unique_dest(Path::new(dst_dir), name);
    move_path_raw(src, &dst)?;
    Ok(dst.to_string_lossy().to_string())
}

pub fn delete_to_trash(path: &str) -> Result<(), String> {
    trash::delete(path).map_err(|e| format!("Failed to move to Recycle Bin: {e}"))
}

pub fn compress_to_zip(src_path: &str, dest_zip: &str) -> Result<String, String> {
    let src = Path::new(src_path);
    let file = File::create(dest_zip).map_err(|e| format!("Cannot create zip: {e}"))?;
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    if src.is_file() {
        let name = src
            .file_name()
            .ok_or_else(|| "Invalid filename".to_string())?
            .to_string_lossy()
            .to_string();
        zip.start_file(name, opts).map_err(|e| e.to_string())?;
        let data = fs::read(src).map_err(|e| e.to_string())?;
        zip.write_all(&data).map_err(|e| e.to_string())?;
    } else {
        for entry in WalkDir::new(src).into_iter().flatten() {
            let p = entry.path();
            let rel = p.strip_prefix(src).map_err(|e| e.to_string())?;
            if rel.as_os_str().is_empty() {
                continue;
            }
            let rel_str = rel.to_string_lossy().replace('\\', "/");
            if p.is_dir() {
                zip.add_directory(rel_str, opts).map_err(|e| e.to_string())?;
            } else {
                zip.start_file(rel_str, opts).map_err(|e| e.to_string())?;
                let data = fs::read(p).map_err(|e| e.to_string())?;
                zip.write_all(&data).map_err(|e| e.to_string())?;
            }
        }
    }
    zip.finish().map_err(|e| e.to_string())?;
    Ok(dest_zip.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_zip_and_undo_roundtrip() {
        let tmp = std::env::temp_dir().join("navera_fs_phase1_test");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let mut hist = OperationHistory::default();

        // Create folder + undo
        let created = create_folder(tmp.to_str().unwrap(), "alpha").unwrap();
        hist.push(UndoAction::CreateFolder { created: created.clone() });
        assert!(Path::new(&created).exists());
        hist.undo_last().unwrap();
        assert!(!Path::new(&created).exists());

        // Rename + undo
        let sample = tmp.join("hello.rs");
        fs::write(&sample, "fn main() {}").unwrap();
        let renamed = rename_item(sample.to_str().unwrap(), "world.rs").unwrap();
        hist.push(UndoAction::Rename {
            from: sample.to_string_lossy().to_string(),
            to: renamed.clone(),
        });
        assert!(Path::new(&renamed).exists());
        hist.undo_last().unwrap();
        assert!(sample.exists());

        // Preview + ZIP
        let prev = read_preview(sample.to_str().unwrap(), 1024).unwrap();
        assert_eq!(prev.preview_kind, "text");
        assert_eq!(prev.content, "fn main() {}");

        let zip_out = tmp.join("hello.zip");
        compress_to_zip(sample.to_str().unwrap(), zip_out.to_str().unwrap()).unwrap();
        assert!(zip_out.exists());

        let _ = fs::remove_dir_all(&tmp);
    }
}
