use crate::IndexedEntry;

#[cfg(windows)]
pub fn enumerate_ntfs_volume(drive_letter: char, max_entries: usize) -> Result<Vec<IndexedEntry>, String> {
    use std::collections::HashMap;
    use std::ffi::{c_void, OsStr};
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{CloseHandle, GENERIC_READ};
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ,
        FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows::Win32::System::IO::DeviceIoControl;
    use windows::Win32::System::Ioctl::{
        FSCTL_ENUM_USN_DATA, FSCTL_QUERY_USN_JOURNAL, MFT_ENUM_DATA_V0, USN_JOURNAL_DATA_V0,
        USN_RECORD_V2,
    };

    struct MftNode {
        parent_ref: u64,
        name: String,
        is_dir: bool,
    }

    let vol_str = format!(r"\\.\{}:", drive_letter.to_ascii_uppercase());
    let wide: Vec<u16> = OsStr::new(&vol_str)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let handle = unsafe {
        CreateFileW(
            PCWSTR(wide.as_ptr()),
            GENERIC_READ.0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            None,
        )
    }
    .map_err(|e| format!("Cannot open raw NTFS volume {vol_str} (elevation required): {e}"))?;

    let mut journal = USN_JOURNAL_DATA_V0::default();
    let mut bytes_returned = 0u32;
    let q_res = unsafe {
        DeviceIoControl(
            handle,
            FSCTL_QUERY_USN_JOURNAL,
            None,
            0,
            Some((&mut journal as *mut USN_JOURNAL_DATA_V0).cast::<c_void>()),
            std::mem::size_of::<USN_JOURNAL_DATA_V0>() as u32,
            Some(&mut bytes_returned),
            None,
        )
    };
    if let Err(e) = q_res {
        unsafe {
            let _ = CloseHandle(handle);
        }
        return Err(format!("FSCTL_QUERY_USN_JOURNAL failed on {vol_str}: {e}"));
    }

    let mut enum_data = MFT_ENUM_DATA_V0 {
        StartFileReferenceNumber: 0,
        LowUsn: 0,
        HighUsn: journal.NextUsn,
    };

    let cap = if max_entries == 0 { 65_536 } else { max_entries.min(65_536) };
    let mut nodes: HashMap<u64, MftNode> = HashMap::with_capacity(cap);
    let mut buf = vec![0u8; 64 * 1024];

    loop {
        if max_entries > 0 && nodes.len() >= max_entries {
            break;
        }
        let mut out_bytes = 0u32;
        let res = unsafe {
            DeviceIoControl(
                handle,
                FSCTL_ENUM_USN_DATA,
                Some((&enum_data as *const MFT_ENUM_DATA_V0).cast::<c_void>()),
                std::mem::size_of::<MFT_ENUM_DATA_V0>() as u32,
                Some(buf.as_mut_ptr().cast::<c_void>()),
                buf.len() as u32,
                Some(&mut out_bytes),
                None,
            )
        };
        if res.is_err() || out_bytes <= 8 {
            break;
        }

        let next_ref = u64::from_le_bytes(buf[0..8].try_into().unwrap_or([0; 8]));
        let mut offset = 8usize;
        let limit = out_bytes as usize;

        while offset + std::mem::size_of::<USN_RECORD_V2>() <= limit {
            let rec_ptr = unsafe { buf.as_ptr().add(offset).cast::<USN_RECORD_V2>() };
            let rec = unsafe { std::ptr::read_unaligned(rec_ptr) };
            let rec_len = rec.RecordLength as usize;
            if rec_len == 0 || offset + rec_len > limit {
                break;
            }
            if rec.MajorVersion == 2 {
                let name_offset = offset + rec.FileNameOffset as usize;
                let name_bytes = rec.FileNameLength as usize;
                if name_offset + name_bytes <= offset + rec_len && name_bytes >= 2 {
                    let utf16_len = name_bytes / 2;
                    let mut utf16 = Vec::with_capacity(utf16_len);
                    for i in 0..utf16_len {
                        let lo = buf[name_offset + i * 2];
                        let hi = buf[name_offset + i * 2 + 1];
                        utf16.push(u16::from_le_bytes([lo, hi]));
                    }
                    let name = String::from_utf16_lossy(&utf16);
                    if !name.is_empty() && !name.starts_with('$') {
                        let is_dir = (rec.FileAttributes & FILE_ATTRIBUTE_DIRECTORY.0) != 0;
                        nodes.insert(
                            rec.FileReferenceNumber,
                            MftNode {
                                parent_ref: rec.ParentFileReferenceNumber,
                                name,
                                is_dir,
                            },
                        );
                        if max_entries > 0 && nodes.len() >= max_entries {
                            break;
                        }
                    }
                }
            }
            offset += rec_len;
        }

        if next_ref == enum_data.StartFileReferenceNumber {
            break;
        }
        enum_data.StartFileReferenceNumber = next_ref;
    }

    unsafe {
        let _ = CloseHandle(handle);
    }

    const NTFS_ROOT_FRN_MASK: u64 = 0x0000_FFFF_FFFF_FFFF;
    const NTFS_ROOT_FRN: u64 = 5;

    let root_prefix = format!("{}:\\", drive_letter.to_ascii_uppercase());
    let mut path_cache: HashMap<u64, Option<String>> = HashMap::with_capacity(nodes.len());

    /// Resolves an MFT parent reference to a full path. Returns `None` for orphaned nodes
    /// whose parent chain does not reach the NTFS volume root (FRN 5) rather than
    /// fabricating an incorrect `C:\<name>` root path.
    fn resolve_parent(
        id: u64,
        nodes: &HashMap<u64, MftNode>,
        cache: &mut HashMap<u64, Option<String>>,
        root_prefix: &str,
        depth: u8,
    ) -> Option<String> {
        if (id & NTFS_ROOT_FRN_MASK) == NTFS_ROOT_FRN {
            return Some(root_prefix.to_string());
        }
        if depth > 64 {
            return None;
        }
        if let Some(cached) = cache.get(&id) {
            return cached.clone();
        }
        let resolved = match nodes.get(&id) {
            Some(node) if node.parent_ref != id => {
                let p = resolve_parent(node.parent_ref, nodes, cache, root_prefix, depth + 1)?;
                Some(if p.ends_with('\\') {
                    format!("{p}{}", node.name)
                } else {
                    format!("{p}\\{}", node.name)
                })
            }
            Some(_) => Some(root_prefix.to_string()),
            None => None,
        };
        cache.insert(id, resolved.clone());
        resolved
    }

    let mut entries = Vec::with_capacity(nodes.len());
    for (&file_ref, node) in &nodes {
        let Some(parent) = resolve_parent(node.parent_ref, &nodes, &mut path_cache, &root_prefix, 0) else {
            continue;
        };
        let full_path = if parent.ends_with('\\') {
            format!("{parent}{}", node.name)
        } else {
            format!("{parent}\\{}", node.name)
        };
        entries.push(IndexedEntry {
            name_lower: node.name.to_lowercase(),
            name: node.name.clone(),
            path: full_path,
            parent,
            is_dir: node.is_dir,
            size_bytes: 0,
        });
        let _ = file_ref;
    }

    Ok(entries)
}

#[cfg(not(windows))]
pub fn enumerate_ntfs_volume(_drive_letter: char, _max_entries: usize) -> Result<Vec<IndexedEntry>, String> {
    Err("NTFS USN enumeration is only available on Windows".to_string())
}
