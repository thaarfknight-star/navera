mod ntfs_usn;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use std::time::Instant;
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexedEntry {
    pub name: String,
    pub name_lower: String,
    pub path: String,
    pub parent: String,
    pub is_dir: bool,
    pub size_bytes: u64,
}

/// Compact internal entry with precomputed lowercase name for allocation-free search queries.
struct CompactEntry {
    name: Box<str>,
    name_lower: Box<str>,
    parent_id: u32,
    is_dir: bool,
    size_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexStats {
    pub total_indexed: usize,
    pub source: String, // "ntfs-mft" | "walk-fallback" | "mixed" | "empty"
    pub is_complete: bool,
    pub status_note: String,
    pub volumes: Vec<String>,
    pub last_elapsed_ms: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResponse {
    pub query: String,
    pub elapsed_ms: f64,
    pub total_indexed: usize,
    pub calc_result: Option<String>,
    pub matches: Vec<IndexedEntry>,
}

pub struct MftIndex {
    dirs: Vec<Box<str>>,
    dirs_lower: Vec<Box<str>>,
    dir_lookup: HashMap<Box<str>, u32>,
    entries: Vec<CompactEntry>,
    excludes: Vec<&'static str>,
    source: String,
    is_complete: bool,
    status_note: String,
    volumes: Vec<String>,
    last_elapsed_ms: f64,
}

impl Default for MftIndex {
    fn default() -> Self {
        Self {
            dirs: Vec::new(),
            dirs_lower: Vec::new(),
            dir_lookup: HashMap::new(),
            entries: Vec::new(),
            excludes: vec![
                "$Recycle.Bin",
                "System Volume Information",
            ],
            source: "empty".into(),
            is_complete: false,
            status_note: "Index not built yet.".into(),
            volumes: Vec::new(),
            last_elapsed_ms: 0.0,
        }
    }
}

impl MftIndex {
    fn intern_dir(&mut self, parent: &str) -> u32 {
        if let Some(&id) = self.dir_lookup.get(parent) {
            return id;
        }
        let id = self.dirs.len() as u32;
        let boxed: Box<str> = parent.into();
        let boxed_lower: Box<str> = parent.to_lowercase().into();
        self.dirs.push(boxed.clone());
        self.dirs_lower.push(boxed_lower);
        self.dir_lookup.insert(boxed, id);
        id
    }

    fn push_entry(&mut self, name: String, parent: &str, is_dir: bool, size_bytes: u64) {
        let parent_id = self.intern_dir(parent);
        let name_lower: Box<str> = name.to_lowercase().into();
        self.entries.push(CompactEntry {
            name: name.into_boxed_str(),
            name_lower,
            parent_id,
            is_dir,
            size_bytes,
        });
    }

    /// Incrementally refreshes a single directory's direct children in the index (used by live OS watcher).
    pub fn refresh_directory_entries(&mut self, dir: &Path) {
        let dir_str = dir.to_string_lossy().to_string();
        let dir_lower = dir_str.to_lowercase();
        if let Some(pid) = self.dirs_lower.iter().position(|d| d.as_ref() == dir_lower) {
            let pid_u32 = pid as u32;
            self.entries.retain(|e| e.parent_id != pid_u32);
        }
        if let Ok(rd) = std::fs::read_dir(dir) {
            for entry in rd.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.is_empty() || self.excludes.iter().any(|ex| ex.eq_ignore_ascii_case(&name)) {
                    continue;
                }
                let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
                let size_bytes = if is_dir {
                    0
                } else {
                    entry.metadata().map(|m| m.len()).unwrap_or(0)
                };
                self.push_entry(name, &dir_str, is_dir, size_bytes);
            }
        }
    }

    fn materialize(&self, e: &CompactEntry) -> IndexedEntry {
        let parent = self
            .dirs
            .get(e.parent_id as usize)
            .map(|s| s.as_ref())
            .unwrap_or("");
        let path = if parent.is_empty() {
            e.name.to_string()
        } else if parent.ends_with('\\') || parent.ends_with('/') {
            format!("{parent}{}", e.name)
        } else {
            format!("{parent}\\{}", e.name)
        };
        IndexedEntry {
            name_lower: e.name_lower.to_string(),
            name: e.name.to_string(),
            path,
            parent: parent.to_string(),
            is_dir: e.is_dir,
            size_bytes: e.size_bytes,
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn stats(&self) -> IndexStats {
        IndexStats {
            total_indexed: self.entries.len(),
            source: self.source.clone(),
            is_complete: self.is_complete,
            status_note: self.status_note.clone(),
            volumes: self.volumes.clone(),
            last_elapsed_ms: self.last_elapsed_ms,
        }
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.entries.shrink_to_fit();
        self.dirs.clear();
        self.dirs.shrink_to_fit();
        self.dirs_lower.clear();
        self.dirs_lower.shrink_to_fit();
        self.dir_lookup.clear();
        self.dir_lookup.shrink_to_fit();
        self.volumes.clear();
        self.source = "empty".into();
        self.is_complete = false;
        self.status_note = "Index not built yet.".into();
        self.last_elapsed_ms = 0.0;
    }

    pub fn shrink_to_fit(&mut self) {
        self.entries.shrink_to_fit();
        self.dirs.shrink_to_fit();
        self.dirs_lower.shrink_to_fit();
        self.dir_lookup.clear();
        self.dir_lookup.shrink_to_fit();
    }

    /// Appends a live streaming batch of entries from a worker thread into this index.
    pub fn push_stream_batch(
        &mut self,
        batch: &[(String, String, bool, u64)],
        volume: &str,
        used_mft: bool,
    ) {
        for (name, parent, is_dir, size_bytes) in batch {
            self.push_entry(name.clone(), parent, *is_dir, *size_bytes);
        }
        if !volume.is_empty() && !self.volumes.iter().any(|v| v == volume) {
            self.volumes.push(volume.to_string());
        }
        self.source = match (self.source.as_str(), used_mft) {
            ("empty", true) => "ntfs-mft".into(),
            ("empty", false) => "walk-fallback".into(),
            ("ntfs-mft", false) | ("walk-fallback", true) => "mixed".into(),
            (existing, _) => existing.into(),
        };
        self.status_note = match self.source.as_str() {
            "ntfs-mft" => "Direct NTFS MFT index.".into(),
            "mixed" => "NTFS MFT + full local & network folder scan.".into(),
            "walk-fallback" => "Full folder scan across all local & network drives.".into(),
            _ => "Indexing drives...".into(),
        };
    }

    pub fn mark_scan_complete(&mut self, elapsed_ms: f64) {
        self.is_complete = true;
        self.last_elapsed_ms = elapsed_ms;
        self.shrink_to_fit();
    }

    /// Streams all files and folders from a Windows drive (NTFS MFT when elevated,
    /// full WalkDir fallback for non-elevated & network drives) in live batches.
    pub fn scan_volume_streaming<F>(drive_letter: char, batch_size: usize, mut on_batch: F)
    where
        F: FnMut(Vec<(String, String, bool, u64)>, &str, bool),
    {
        let upper = drive_letter.to_ascii_uppercase();
        let vol = format!("{upper}:");
        let chunk = batch_size.max(500);

        if let Ok(mft_entries) = ntfs_usn::enumerate_ntfs_volume(upper, 0) {
            let mut batch = Vec::with_capacity(chunk);
            for item in mft_entries {
                batch.push((item.name, item.parent, item.is_dir, item.size_bytes));
                if batch.len() >= chunk {
                    on_batch(std::mem::replace(&mut batch, Vec::with_capacity(chunk)), &vol, true);
                }
            }
            if !batch.is_empty() {
                on_batch(batch, &vol, true);
            }
            return;
        }

        let root_str = format!("{upper}:\\");
        let excludes = ["$Recycle.Bin", "System Volume Information"];
        let walker = WalkDir::new(Path::new(&root_str))
            .follow_links(false)
            .into_iter()
            .filter_entry(move |e| {
                let name = e.file_name().to_string_lossy();
                !excludes.iter().any(|ex| ex.eq_ignore_ascii_case(&name))
            });

        let mut batch = Vec::with_capacity(chunk);
        for entry in walker.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.is_empty() {
                continue;
            }
            let parent = entry
                .path()
                .parent()
                .map(|x| x.to_string_lossy().to_string())
                .unwrap_or_default();
            let is_dir = entry.file_type().is_dir();
            let size_bytes = if is_dir {
                0
            } else {
                entry.metadata().map(|m| m.len()).unwrap_or(0)
            };
            batch.push((name, parent, is_dir, size_bytes));
            if batch.len() >= chunk {
                on_batch(std::mem::replace(&mut batch, Vec::with_capacity(chunk)), &vol, false);
            }
        }
        if !batch.is_empty() {
            on_batch(batch, &vol, false);
        }
    }

    /// Appends all entries from a single-volume index into this index and updates metadata.
    pub fn merge_from(&mut self, other: &MftIndex, used_mft: bool, elapsed_ms: f64) {
        for e in &other.entries {
            let parent = other
                .dirs
                .get(e.parent_id as usize)
                .map(|s| s.as_ref())
                .unwrap_or("");
            self.push_entry(e.name.to_string(), parent, e.is_dir, e.size_bytes);
        }
        for v in &other.volumes {
            if !self.volumes.contains(v) {
                self.volumes.push(v.clone());
            }
        }
        self.source = match (self.source.as_str(), used_mft) {
            ("empty", true) => "ntfs-mft".into(),
            ("empty", false) => "walk-fallback".into(),
            ("ntfs-mft", false) | ("walk-fallback", true) => "mixed".into(),
            (existing, _) => existing.into(),
        };
        self.is_complete = true;
        self.status_note = match self.source.as_str() {
            "ntfs-mft" => "Direct NTFS MFT index (complete).".into(),
            "mixed" => "Mixed NTFS MFT + full local & network folder scan.".into(),
            "walk-fallback" => "Full folder scan across all local & network drives.".into(),
            _ => "Indexing drives...".into(),
        };
        self.last_elapsed_ms += elapsed_ms;
    }

    /// Indexes a Windows drive letter via raw NTFS MFT/USN Journal when elevated,
    /// automatically falling back to fast filtered directory traversal otherwise.
    pub fn index_volume(&mut self, drive_letter: char, max_entries: usize) -> (usize, bool) {
        let upper = drive_letter.to_ascii_uppercase();
        if let Ok(mft_entries) = ntfs_usn::enumerate_ntfs_volume(upper, max_entries) {
            let count = mft_entries.len();
            for item in mft_entries {
                self.push_entry(item.name, &item.parent, item.is_dir, item.size_bytes);
            }
            let vol = format!("{upper}:");
            if !self.volumes.contains(&vol) {
                self.volumes.push(vol);
            }
            return (count, true);
        }

        let root_str = format!("{upper}:\\");
        let count = self.index_directory(Path::new(&root_str), max_entries);
        let vol = format!("{upper}:");
        if !self.volumes.contains(&vol) {
            self.volumes.push(vol);
        }
        (count, false)
    }

    /// Rebuilds the entire index across the provided Windows drive letters and frees temporary lookup RAM.
    pub fn index_all_drives(&mut self, drive_letters: &[char], max_per_drive: usize) -> IndexStats {
        let start = Instant::now();
        self.clear();
        let mut mft_hits = 0usize;
        let mut walk_hits = 0usize;

        for &letter in drive_letters {
            let (_count, used_mft) = self.index_volume(letter, max_per_drive);
            if used_mft {
                mft_hits += 1;
            } else {
                walk_hits += 1;
            }
        }

        self.shrink_to_fit();

        self.source = match (mft_hits, walk_hits) {
            (0, 0) => "empty".into(),
            (_, 0) => "ntfs-mft".into(),
            (0, _) => "walk-fallback".into(),
            _ => "mixed".into(),
        };
        self.is_complete = max_per_drive == 0;
        self.status_note = match self.source.as_str() {
            "ntfs-mft" => "Direct NTFS MFT index (complete).".into(),
            "mixed" => "Mixed NTFS MFT + standard folder scan.".into(),
            "walk-fallback" => "Full folder scan across all local & network drives.".into(),
            _ => "No drives indexed.".into(),
        };
        self.last_elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
        self.stats()
    }

    pub fn index_directory(&mut self, root: &Path, max_entries: usize) -> usize {
        let start = Instant::now();
        let mut added = 0usize;
        let excludes = self.excludes.clone();
        let walker = WalkDir::new(root)
            .follow_links(false)
            .into_iter()
            .filter_entry(move |e| {
                let name = e.file_name().to_string_lossy();
                !excludes.iter().any(|ex| ex.eq_ignore_ascii_case(&name))
            });

        let mut hit_cap = false;
        for entry in walker.flatten() {
            if max_entries > 0 && added >= max_entries {
                hit_cap = true;
                break;
            }
            let p = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if name.is_empty() {
                continue;
            }
            let parent = p
                .parent()
                .map(|x| x.to_string_lossy().to_string())
                .unwrap_or_default();
            let is_dir = entry.file_type().is_dir();
            let size_bytes = if is_dir {
                0
            } else {
                entry.metadata().map(|m| m.len()).unwrap_or(0)
            };
            self.push_entry(name, &parent, is_dir, size_bytes);
            added += 1;
        }
        if self.source == "empty" && added > 0 {
            self.source = "walk-fallback".into();
            self.is_complete = !hit_cap;
            self.status_note = if hit_cap {
                format!("Partial folder scan (capped at {max_entries} entries).")
            } else {
                "Standard folder scan (non-elevated).".into()
            };
        }
        self.last_elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
        added
    }

    pub fn query(&self, raw_query: &str, limit: usize) -> SearchResponse {
        let start = Instant::now();
        let trimmed = raw_query.trim();
        let calc_result = eval_expression(trimmed).map(|v| {
            if (v - v.round()).abs() < 1e-9 && v.abs() < 1e15 {
                format!("{}", v.round() as i64)
            } else {
                format!("{:.6}", v)
                    .trim_end_matches('0')
                    .trim_end_matches('.')
                    .to_string()
            }
        });

        let mut ext_filter: Option<String> = None;
        let mut tokens: Vec<String> = Vec::new();
        for tok in trimmed.split_whitespace() {
            let lower = tok.to_lowercase();
            if let Some(ext) = lower.strip_prefix("ext:") {
                if !ext.is_empty() {
                    ext_filter = Some(format!(".{}", ext.trim_start_matches('.')));
                }
            } else if let Some(ext) = lower.strip_prefix("*.") {
                if !ext.is_empty() {
                    ext_filter = Some(format!(".{ext}"));
                }
            } else {
                tokens.push(lower);
            }
        }

        let joined = tokens.join(" ");
        let mut scored: Vec<(u8, usize)> = self
            .entries
            .iter()
            .enumerate()
            .filter_map(|(idx, e)| {
                let name_lower = e.name_lower.as_ref();
                if let Some(ref ext) = ext_filter {
                    if e.is_dir || !name_lower.ends_with(ext.as_str()) {
                        return None;
                    }
                }
                if tokens.is_empty() {
                    return Some((2, idx));
                }
                if name_lower == joined {
                    return Some((0, idx));
                }
                if name_lower.starts_with(&joined) {
                    return Some((1, idx));
                }
                if tokens.iter().all(|t| name_lower.contains(t.as_str())) {
                    return Some((2, idx));
                }
                let parent_lower = self
                    .dirs_lower
                    .get(e.parent_id as usize)
                    .map(|s| s.as_ref())
                    .unwrap_or("");
                if tokens
                    .iter()
                    .all(|t| name_lower.contains(t.as_str()) || parent_lower.contains(t.as_str()))
                {
                    return Some((3, idx));
                }
                None
            })
            .collect();

        let cmp = |a: &(u8, usize), b: &(u8, usize)| {
            let ea = &self.entries[a.1];
            let eb = &self.entries[b.1];
            a.0.cmp(&b.0)
                .then_with(|| eb.is_dir.cmp(&ea.is_dir))
                .then_with(|| ea.name.len().cmp(&eb.name.len()))
        };
        if limit > 0 && scored.len() > limit {
            scored.select_nth_unstable_by(limit, cmp);
            scored.truncate(limit);
        }
        scored.sort_by(cmp);
        let matches = scored
            .into_iter()
            .take(limit)
            .map(|(_, idx)| self.materialize(&self.entries[idx]))
            .collect();

        SearchResponse {
            query: trimmed.to_string(),
            elapsed_ms: start.elapsed().as_secs_f64() * 1000.0,
            total_indexed: self.entries.len(),
            calc_result,
            matches,
        }
    }
}

/// Safe recursive-descent arithmetic evaluator for Alt+Space instant calculator.
pub fn eval_expression(input: &str) -> Option<f64> {
    let trimmed = input.trim();
    if trimmed.is_empty()
        || !trimmed
            .chars()
            .any(|c| matches!(c, '+' | '-' | '*' | '/' | '^' | '%'))
    {
        return None;
    }
    if !trimmed.chars().all(|c| {
        c.is_ascii_digit() || matches!(c, '+' | '-' | '*' | '/' | '^' | '%' | '(' | ')' | '.' | ' ')
    }) {
        return None;
    }
    let bytes: Vec<u8> = trimmed
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    let mut pos = 0usize;
    let val = parse_expr(&bytes, &mut pos)?;
    if pos == bytes.len() && val.is_finite() {
        Some(val)
    } else {
        None
    }
}

fn parse_expr(b: &[u8], pos: &mut usize) -> Option<f64> {
    let mut lhs = parse_term(b, pos)?;
    while *pos < b.len() {
        match b[*pos] {
            b'+' => {
                *pos += 1;
                lhs += parse_term(b, pos)?;
            }
            b'-' => {
                *pos += 1;
                lhs -= parse_term(b, pos)?;
            }
            _ => break,
        }
    }
    Some(lhs)
}

fn parse_term(b: &[u8], pos: &mut usize) -> Option<f64> {
    let mut lhs = parse_power(b, pos)?;
    while *pos < b.len() {
        match b[*pos] {
            b'*' => {
                *pos += 1;
                lhs *= parse_power(b, pos)?;
            }
            b'/' => {
                *pos += 1;
                let rhs = parse_power(b, pos)?;
                if rhs.abs() < f64::EPSILON {
                    return None;
                }
                lhs /= rhs;
            }
            b'%' => {
                *pos += 1;
                let rhs = parse_power(b, pos)?;
                if rhs.abs() < f64::EPSILON {
                    return None;
                }
                lhs %= rhs;
            }
            _ => break,
        }
    }
    Some(lhs)
}

fn parse_power(b: &[u8], pos: &mut usize) -> Option<f64> {
    let base = parse_factor(b, pos)?;
    if *pos < b.len() && b[*pos] == b'^' {
        *pos += 1;
        let exp = parse_power(b, pos)?;
        return Some(base.powf(exp));
    }
    Some(base)
}

fn parse_factor(b: &[u8], pos: &mut usize) -> Option<f64> {
    if *pos >= b.len() {
        return None;
    }
    if b[*pos] == b'-' {
        *pos += 1;
        return Some(-parse_factor(b, pos)?);
    }
    if b[*pos] == b'(' {
        *pos += 1;
        let v = parse_expr(b, pos)?;
        if *pos < b.len() && b[*pos] == b')' {
            *pos += 1;
            return Some(v);
        }
        return None;
    }
    let start = *pos;
    while *pos < b.len() && (b[*pos].is_ascii_digit() || b[*pos] == b'.') {
        *pos += 1;
    }
    std::str::from_utf8(&b[start..*pos])
        .ok()?
        .parse::<f64>()
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn calc_evaluates_correctly() {
        assert_eq!(eval_expression("256 * 4"), Some(1024.0));
        assert_eq!(eval_expression("(10 + 20) / 5"), Some(6.0));
        assert_eq!(eval_expression("2 ^ 10"), Some(1024.0));
        assert_eq!(eval_expression("hello.rs"), None);
    }

    #[test]
    fn multi_token_and_ext_filter_search() {
        let tmp = std::env::temp_dir().join("navera_mft_phase2_test");
        let _ = fs::remove_dir_all(&tmp);
        let sub = tmp.join("crates").join("navera");
        fs::create_dir_all(&sub).unwrap();
        fs::write(sub.join("Cargo.toml"), "[package]").unwrap();
        fs::write(sub.join("main.rs"), "fn main() {}").unwrap();

        let mut idx = MftIndex::default();
        let added = idx.index_directory(&tmp, 100);
        assert!(added >= 3);

        let r1 = idx.query("ext:rs main", 10);
        assert_eq!(r1.matches.len(), 1);
        assert_eq!(r1.matches[0].name, "main.rs");

        let r2 = idx.query("navera cargo", 10);
        assert_eq!(r2.matches.len(), 1);
        assert_eq!(r2.matches[0].name, "Cargo.toml");

        let _ = fs::remove_dir_all(&tmp);
    }
}
