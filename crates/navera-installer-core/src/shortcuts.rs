use std::path::Path;

pub fn create_shortcuts(
    install_dir: &Path,
    desktop: bool,
    start_menu: bool,
) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::process::Command;
        let target = install_dir.join("navera-app.exe");
        let target_str = target.to_string_lossy().replace('\'', "''");
        let work_str = install_dir.to_string_lossy().replace('\'', "''");

        let mut script = String::from("$ws = New-Object -ComObject WScript.Shell;");
        if desktop {
            script.push_str(&format!(
                "$d = [Environment]::GetFolderPath('Desktop');                  $s = $ws.CreateShortcut("$d\\Navera.lnk");                  $s.TargetPath = '{target_str}';                  $s.WorkingDirectory = '{work_str}';                  $s.Description = 'Navera — Native Rust File Explorer';                  $s.Save();"
            ));
        }
        if start_menu {
            script.push_str(&format!(
                "$p = Join-Path ([Environment]::GetFolderPath('Programs')) 'Navera';                  New-Item -ItemType Directory -Force -Path $p | Out-Null;                  $s = $ws.CreateShortcut("$p\\Navera.lnk");                  $s.TargetPath = '{target_str}';                  $s.WorkingDirectory = '{work_str}';                  $s.Save();"
            ));
        }
        let _ = Command::new("powershell.exe")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
            .status();
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (install_dir, desktop, start_menu);
        Ok(())
    }
}

pub fn remove_shortcuts() -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::process::Command;
        let script = r#"
            $d = Join-Path ([Environment]::GetFolderPath('Desktop')) 'Navera.lnk'
            if (Test-Path $d) { Remove-Item -Force $d }
            $p = Join-Path ([Environment]::GetFolderPath('Programs')) 'Navera'
            if (Test-Path $p) { Remove-Item -Recurse -Force $p }
        "#;
        let _ = Command::new("powershell.exe")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", script])
            .status();
        Ok(())
    }
    #[cfg(not(windows))]
    {
        Ok(())
    }
}
