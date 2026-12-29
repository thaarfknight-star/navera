use std::path::Path;

pub const UNINSTALL_REG_SUBKEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Navera";

pub fn register_uninstall_entry(
    install_dir: &Path,
    version: &str,
    estimated_kb: u32,
) -> Result<(), String> {
    #[cfg(windows)]
    {
        use winreg::enums::HKEY_CURRENT_USER;
        use winreg::RegKey;

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let (key, _) = hkcu
            .create_subkey(UNINSTALL_REG_SUBKEY)
            .map_err(|e| format!("Registry write failed: {e}"))?;

        let uninstaller = install_dir.join("navera-uninstall.exe");
        let app_exe = install_dir.join("navera-app.exe");
        let _ = key.set_value("DisplayName", &"Navera");
        let _ = key.set_value("DisplayVersion", &version);
        let _ = key.set_value("Publisher", &"Taha Arefi");
        let _ = key.set_value("URLInfoAbout", &"https://github.com/thaarfknight-star/navera");
        let _ = key.set_value("InstallLocation", &install_dir.to_string_lossy().to_string());
        let _ = key.set_value("DisplayIcon", &app_exe.to_string_lossy().to_string());
        let _ = key.set_value(
            "UninstallString",
            &format!("\"{}\" --uninstall", uninstaller.display()),
        );
        let _ = key.set_value("EstimatedSize", &estimated_kb);
        let _ = key.set_value("NoModify", &1u32);
        let _ = key.set_value("NoRepair", &0u32);
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (install_dir, version, estimated_kb);
        Ok(())
    }
}

pub fn remove_uninstall_entry() -> Result<(), String> {
    #[cfg(windows)]
    {
        use winreg::enums::HKEY_CURRENT_USER;
        use winreg::RegKey;

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let _ = hkcu.delete_subkey_all(UNINSTALL_REG_SUBKEY);
        Ok(())
    }
    #[cfg(not(windows))]
    {
        Ok(())
    }
}
