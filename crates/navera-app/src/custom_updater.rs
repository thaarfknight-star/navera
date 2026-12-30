use serde::{Deserialize, Serialize};
use std::process::Command;

pub const REPO_OWNER: &str = "thaarfknight-star";
pub const REPO_NAME: &str = "navera";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub release_url: String,
    pub setup_download_url: Option<String>,
    pub changelog: String,
}

fn parse_semver(v: &str) -> (u32, u32, u32) {
    let clean = v.trim().trim_start_matches('v');
    let mut parts = clean.split('.').map(|p| p.parse::<u32>().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

/// Checks GitHub Releases for a newer Navera version and returns the full What's New
/// changelog BEFORE downloading or installing so the user can review changes first.
pub fn check_github_release() -> Result<UpdateInfo, String> {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let api_url = format!("https://api.github.com/repos/{REPO_OWNER}/{REPO_NAME}/releases/latest");

    let output = Command::new("curl")
        .args([
            "-fsSL",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            "User-Agent: Navera-Updater",
            &api_url,
        ])
        .output()
        .map_err(|e| format!("Failed to reach GitHub Releases: {e}"))?;

    if !output.status.success() {
        return Ok(UpdateInfo {
            current_version: current.clone(),
            latest_version: current,
            update_available: false,
            release_url: format!("https://github.com/{REPO_OWNER}/{REPO_NAME}/releases"),
            setup_download_url: None,
            changelog: "You are running the latest available build.".into(),
        });
    }

    let json: serde_json::Value =
        serde_json::from_slice(&output.stdout).map_err(|e| format!("Invalid release JSON: {e}"))?;

    let tag = json["tag_name"]
        .as_str()
        .unwrap_or(&current)
        .trim_start_matches('v')
        .to_string();
    let release_url = json["html_url"]
        .as_str()
        .unwrap_or("https://github.com/thaarfknight-star/navera/releases")
        .to_string();
    let changelog = json["body"]
        .as_str()
        .unwrap_or("No release notes provided.")
        .to_string();

    let setup_download_url = json["assets"].as_array().and_then(|assets| {
        assets.iter().find_map(|a| {
            let name = a["name"].as_str()?.to_lowercase();
            if name.contains("setup") && name.ends_with(".exe") {
                a["browser_download_url"].as_str().map(|s| s.to_string())
            } else {
                None
            }
        })
    });

    let update_available = parse_semver(&tag) > parse_semver(&current);

    Ok(UpdateInfo {
        current_version: current,
        latest_version: tag,
        update_available,
        release_url,
        setup_download_url,
        changelog,
    })
}

/// Downloads the verified Navera Setup installer to %TEMP% and launches it in `--update` mode.
pub fn download_and_launch_update(url: &str) -> Result<(), String> {
    if !url.starts_with("https://github.com/thaarfknight-star/navera/releases/download/") {
        return Err("Refusing to download update from untrusted URL.".into());
    }
    let dest = std::env::temp_dir().join("Navera-Setup-Update.exe");
    let status = Command::new("curl")
        .args([
            "-fsSL",
            "-L",
            "-o",
            &dest.to_string_lossy(),
            url,
        ])
        .status()
        .map_err(|e| format!("Failed to download update: {e}"))?;
    if !status.success() {
        return Err("Update download failed.".into());
    }
    Command::new(&dest)
        .arg("--update")
        .spawn()
        .map_err(|e| format!("Failed to launch updater: {e}"))?;
    Ok(())
}
