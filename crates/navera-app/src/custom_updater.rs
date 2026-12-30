use navera_installer_core::crypto::{sha256_file, verify_minisign};
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const REPO_OWNER: &str = "thaarfknight-star";
pub const REPO_NAME: &str = "navera";

/// Optional pinned Minisign public key (base64). When set to a non-empty key,
/// every downloaded update MUST include a valid `.minisig` signature matching this key.
pub const NAVERA_MINISIGN_PUBKEY: &str = "";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub release_url: String,
    pub setup_download_url: Option<String>,
    pub checksums_url: Option<String>,
    pub signature_url: Option<String>,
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

fn http_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(30))
        .user_agent("Navera-Updater/0.1")
        .build()
}

fn validate_release_asset_url(url: &str) -> Result<(), String> {
    let prefix = format!("https://github.com/{REPO_OWNER}/{REPO_NAME}/releases/download/");
    if !url.starts_with(&prefix) {
        return Err("Refusing to download update asset from untrusted URL.".into());
    }
    Ok(())
}

/// Checks GitHub Releases for a newer Navera version using a built-in Rust HTTP client
/// (no external `curl` process or console window). Network or API failures return `Err`
/// rather than falsely claiming the app is up to date.
pub fn check_github_release() -> Result<UpdateInfo, String> {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let api_url = format!("https://api.github.com/repos/{REPO_OWNER}/{REPO_NAME}/releases/latest");

    let resp = http_agent()
        .get(&api_url)
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("Could not reach GitHub Releases: {e}"))?;

    let json: serde_json::Value = resp
        .into_json()
        .map_err(|e| format!("Invalid GitHub Release response: {e}"))?;

    let tag = json["tag_name"]
        .as_str()
        .ok_or_else(|| "GitHub Release response is missing tag_name".to_string())?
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

    let assets = json["assets"].as_array();
    let setup_download_url = assets.and_then(|arr| {
        arr.iter().find_map(|a| {
            let name = a["name"].as_str()?.to_lowercase();
            if name.contains("setup") && name.ends_with(".exe") {
                a["browser_download_url"].as_str().map(|s| s.to_string())
            } else {
                None
            }
        })
    });
    let checksums_url = assets.and_then(|arr| {
        arr.iter().find_map(|a| {
            let name = a["name"].as_str()?;
            if name.eq_ignore_ascii_case("SHA256SUMS.txt") || name.to_lowercase().ends_with(".sha256.txt") {
                a["browser_download_url"].as_str().map(|s| s.to_string())
            } else {
                None
            }
        })
    });
    let signature_url = assets.and_then(|arr| {
        arr.iter().find_map(|a| {
            let name = a["name"].as_str()?.to_lowercase();
            if name.ends_with(".minisig") {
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
        checksums_url,
        signature_url,
        changelog,
    })
}

fn parse_expected_sha256(checksums_text: &str, asset_filename: &str) -> Option<String> {
    let target_lower = asset_filename.to_ascii_lowercase();
    for line in checksums_text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let hash = parts.next()?;
        let name = parts.next().unwrap_or("").trim_start_matches('*');
        if hash.len() == 64
            && hash.chars().all(|c| c.is_ascii_hexdigit())
            && (name.is_empty() || name.to_ascii_lowercase() == target_lower)
        {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

fn create_unique_update_dir() -> Result<PathBuf, String> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "navera-update-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir(&dir).map_err(|e| format!("Failed to create secure temp directory: {e}"))?;
    Ok(dir)
}

/// Downloads the Navera Setup installer into a randomized temp folder, verifies its SHA-256
/// digest against `SHA256SUMS.txt` (and Minisign signature when configured), and launches it
/// in `--update` mode.
pub fn download_and_launch_update(
    url: &str,
    checksums_url: Option<&str>,
    signature_url: Option<&str>,
) -> Result<(), String> {
    validate_release_asset_url(url)?;
    let sum_url = checksums_url
        .ok_or_else(|| "Release is missing SHA256SUMS.txt; refusing to run unverified installer.".to_string())?;
    validate_release_asset_url(sum_url)?;
    if let Some(sig_u) = signature_url {
        validate_release_asset_url(sig_u)?;
    }

    let asset_name = url
        .rsplit('/')
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or("Navera-Setup-Update.exe");

    let agent = http_agent();

    // 1. Fetch expected SHA-256 from SHA256SUMS.txt
    let sums_body = agent
        .get(sum_url)
        .call()
        .map_err(|e| format!("Failed to fetch SHA256SUMS.txt: {e}"))?
        .into_string()
        .map_err(|e| format!("Failed to read SHA256SUMS.txt: {e}"))?;
    let expected_hash = parse_expected_sha256(&sums_body, asset_name)
        .ok_or_else(|| format!("No SHA-256 entry found for {asset_name} in SHA256SUMS.txt"))?;

    // 2. Download installer to a fresh unique directory
    let update_dir = create_unique_update_dir()?;
    let dest = update_dir.join(asset_name);

    let download_res = (|| -> Result<(), String> {
        let resp = agent
            .get(url)
            .call()
            .map_err(|e| format!("Failed to download update installer: {e}"))?;
        let mut reader = resp.into_reader();
        let mut out = File::create(&dest)
            .map_err(|e| format!("Failed to create installer file: {e}"))?;
        io::copy(&mut reader, &mut out)
            .map_err(|e| format!("Failed while writing update installer: {e}"))?;
        Ok(())
    })();

    if let Err(err) = download_res {
        let _ = fs::remove_dir_all(&update_dir);
        return Err(err);
    }

    // 3. Verify SHA-256 digest before executing anything
    let actual_hash = sha256_file(&dest)?;
    if actual_hash != expected_hash {
        let _ = fs::remove_dir_all(&update_dir);
        return Err(format!(
            "Update SHA-256 mismatch: expected {expected_hash}, got {actual_hash}. Download discarded."
        ));
    }

    // 4. Verify Minisign signature when a public key is pinned
    if !NAVERA_MINISIGN_PUBKEY.is_empty() {
        let sig_u = signature_url.ok_or_else(|| {
            let _ = fs::remove_dir_all(&update_dir);
            "Release is missing required .minisig signature.".to_string()
        })?;
        let sig_text = agent
            .get(sig_u)
            .call()
            .map_err(|e| {
                let _ = fs::remove_dir_all(&update_dir);
                format!("Failed to fetch release signature: {e}")
            })?
            .into_string()
            .map_err(|e| {
                let _ = fs::remove_dir_all(&update_dir);
                format!("Failed to read release signature: {e}")
            })?;
        let payload = fs::read(&dest).map_err(|e| {
            let _ = fs::remove_dir_all(&update_dir);
            format!("Failed to read downloaded installer for signature check: {e}")
        })?;
        if let Err(e) = verify_minisign(NAVERA_MINISIGN_PUBKEY, &sig_text, &payload) {
            let _ = fs::remove_dir_all(&update_dir);
            return Err(format!("Update signature verification failed: {e}"));
        }
    }

    Command::new(&dest)
        .arg("--update")
        .spawn()
        .map_err(|e| format!("Failed to launch verified updater: {e}"))?;
    Ok(())
}
