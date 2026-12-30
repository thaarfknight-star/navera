use crate::crypto::sha256_bytes;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

pub const PAYLOAD_MAGIC: &[u8; 12] = b"NAVERA_PK_V1";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PayloadEntry {
    pub relative_path: String,
    pub sha256: String,
    pub raw_len: u64,
    pub compressed_len: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PayloadManifest {
    pub app_name: String,
    pub version: String,
    pub entries: Vec<PayloadEntry>,
}

/// Appends a zstd-compressed payload bundle and NVPK trailer to a stub executable.
pub fn pack_files(
    stub_exe: &Path,
    output_exe: &Path,
    version: &str,
    files: &[(String, &Path)],
) -> Result<PayloadManifest, String> {
    fs::copy(stub_exe, output_exe).map_err(|e| format!("Copy stub failed: {e}"))?;
    let mut out = fs::OpenOptions::new()
        .append(true)
        .open(output_exe)
        .map_err(|e| e.to_string())?;

    let payload_start = out.seek(SeekFrom::End(0)).map_err(|e| e.to_string())?;
    let mut entries = Vec::new();

    for (rel, src) in files {
        let raw = fs::read(src).map_err(|e| format!("Read {} failed: {e}", src.display()))?;
        let hash = sha256_bytes(&raw);
        let compressed = zstd::encode_all(&raw[..], 11).map_err(|e| e.to_string())?;
        out.write_all(&compressed).map_err(|e| e.to_string())?;
        entries.push(PayloadEntry {
            relative_path: rel.clone(),
            sha256: hash,
            raw_len: raw.len() as u64,
            compressed_len: compressed.len() as u64,
        });
    }

    let manifest = PayloadManifest {
        app_name: "Navera".into(),
        version: version.into(),
        entries,
    };
    let manifest_bytes = serde_json::to_vec(&manifest).map_err(|e| e.to_string())?;
    out.write_all(&manifest_bytes).map_err(|e| e.to_string())?;
    out.write_all(&(payload_start as u64).to_le_bytes())
        .map_err(|e| e.to_string())?;
    out.write_all(&(manifest_bytes.len() as u64).to_le_bytes())
        .map_err(|e| e.to_string())?;
    out.write_all(PAYLOAD_MAGIC).map_err(|e| e.to_string())?;
    out.flush().map_err(|e| e.to_string())?;

    Ok(manifest)
}

/// Extracts and SHA-256 verifies all embedded files from the self-extracting setup binary.
pub fn extract_embedded(
    self_exe: &Path,
    dest_dir: &Path,
    mut on_entry: impl FnMut(&str, usize, usize),
) -> Result<PayloadManifest, String> {
    let mut f = File::open(self_exe).map_err(|e| e.to_string())?;
    let total_len = f.metadata().map_err(|e| e.to_string())?.len();
    let trailer_size = 8 + 8 + PAYLOAD_MAGIC.len() as u64;
    if total_len < trailer_size {
        return Err("Executable has no embedded Navera payload".into());
    }

    f.seek(SeekFrom::End(-(trailer_size as i64)))
        .map_err(|e| e.to_string())?;
    let mut trailer = vec![0u8; trailer_size as usize];
    f.read_exact(&mut trailer).map_err(|e| e.to_string())?;

    if &trailer[16..] != PAYLOAD_MAGIC {
        return Err("No embedded Navera payload marker found".into());
    }
    let payload_start = u64::from_le_bytes(trailer[0..8].try_into().unwrap());
    let manifest_len = u64::from_le_bytes(trailer[8..16].try_into().unwrap());

    let manifest_offset = total_len - trailer_size - manifest_len;
    f.seek(SeekFrom::Start(manifest_offset))
        .map_err(|e| e.to_string())?;
    let mut manifest_buf = vec![0u8; manifest_len as usize];
    f.read_exact(&mut manifest_buf).map_err(|e| e.to_string())?;
    let manifest: PayloadManifest =
        serde_json::from_slice(&manifest_buf).map_err(|e| format!("Corrupt manifest: {e}"))?;

    f.seek(SeekFrom::Start(payload_start))
        .map_err(|e| e.to_string())?;
    fs::create_dir_all(dest_dir).map_err(|e| e.to_string())?;

    let count = manifest.entries.len();
    for (idx, entry) in manifest.entries.iter().enumerate() {
        on_entry(&entry.relative_path, idx + 1, count);
        let mut comp = vec![0u8; entry.compressed_len as usize];
        f.read_exact(&mut comp).map_err(|e| e.to_string())?;
        let raw = zstd::decode_all(&comp[..]).map_err(|e| format!("Decompress failed: {e}"))?;
        let actual_hash = sha256_bytes(&raw);
        if actual_hash != entry.sha256 {
            return Err(format!(
                "Integrity check failed for {}: expected {}, got {}",
                entry.relative_path, entry.sha256, actual_hash
            ));
        }
        let target = dest_dir.join(&entry.relative_path);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::write(&target, &raw).map_err(|e| e.to_string())?;
    }

    Ok(manifest)
}


/// Reads the embedded `PayloadManifest` trailer without extracting files,
/// so the installer UI can display the exact required disk space.
pub fn read_embedded_manifest(self_exe: &Path) -> Result<PayloadManifest, String> {
    let mut f = File::open(self_exe).map_err(|e| e.to_string())?;
    let total_len = f.metadata().map_err(|e| e.to_string())?.len();
    let trailer_size = 8 + 8 + PAYLOAD_MAGIC.len() as u64;
    if total_len < trailer_size {
        return Err("Executable has no embedded Navera payload".into());
    }
    f.seek(SeekFrom::End(-(trailer_size as i64)))
        .map_err(|e| e.to_string())?;
    let mut trailer = vec![0u8; trailer_size as usize];
    f.read_exact(&mut trailer).map_err(|e| e.to_string())?;
    if &trailer[16..] != PAYLOAD_MAGIC {
        return Err("No embedded Navera payload marker found".into());
    }
    let manifest_len = u64::from_le_bytes(trailer[8..16].try_into().unwrap());
    let manifest_offset = total_len
        .checked_sub(trailer_size + manifest_len)
        .ok_or_else(|| "Invalid embedded manifest offset".to_string())?;
    f.seek(SeekFrom::Start(manifest_offset))
        .map_err(|e| e.to_string())?;
    let mut manifest_buf = vec![0u8; manifest_len as usize];
    f.read_exact(&mut manifest_buf).map_err(|e| e.to_string())?;
    serde_json::from_slice(&manifest_buf).map_err(|e| format!("Corrupt manifest: {e}"))
}
