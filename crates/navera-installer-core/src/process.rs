use std::path::Path;

/// Gracefully stops running Navera Explorer instances before install, update, or uninstall.
pub fn stop_running_navera() -> Result<usize, String> {
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::CloseHandle;
        use windows::Win32::System::Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
            TH32CS_SNAPPROCESS,
        };
        use windows::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};

        let mut stopped = 0usize;
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)
                .map_err(|e| format!("Snapshot failed: {e}"))?;
            let mut entry = PROCESSENTRY32W {
                dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            if Process32FirstW(snap, &mut entry).is_ok() {
                loop {
                    let end = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(0);
                    let name = String::from_utf16_lossy(&entry.szExeFile[..end]).to_lowercase();
                    if name == "navera-app.exe" || name == "navera-explorer.exe" {
                        if let Ok(h) = OpenProcess(PROCESS_TERMINATE, false, entry.th32ProcessID) {
                            let _ = TerminateProcess(h, 0);
                            let _ = CloseHandle(h);
                            stopped += 1;
                        }
                    }
                    if Process32NextW(snap, &mut entry).is_err() {
                        break;
                    }
                }
            }
            let _ = CloseHandle(snap);
        }
        Ok(stopped)
    }
    #[cfg(not(windows))]
    {
        Ok(0)
    }
}

/// Returns available disk space in bytes for the target installation path.
pub fn free_disk_space_bytes(path: &Path) -> u64 {
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use windows::core::PCWSTR;
        use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

        let mut probe = path.to_path_buf();
        while !probe.exists() {
            if let Some(parent) = probe.parent() {
                probe = parent.to_path_buf();
            } else {
                break;
            }
        }
        let target = if probe.exists() {
            probe.to_string_lossy().to_string()
        } else {
            "C:\\".to_string()
        };
        let wide: Vec<u16> = OsStr::new(&target)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let mut free_avail = 0u64;
        unsafe {
            if GetDiskFreeSpaceExW(PCWSTR(wide.as_ptr()), Some(&mut free_avail), None, None).is_ok()
            {
                return free_avail;
            }
        }
        0
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        20 * 1024 * 1024 * 1024
    }
}
