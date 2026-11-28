use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const REPO: &str = "REDTY12/ONYX";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const MIN_SIZE: u64 = 1_000_000;

#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    assets: Vec<Asset>,
}

pub struct UpdateInfo {
    pub version: String,
    pub force: bool,
    pub url: String,
}

fn hidden(command: &mut Command) -> &mut Command {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    command
}

fn run_powershell(script: &str) -> Option<String> {
    let output = hidden(&mut Command::new("powershell"))
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            script,
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).to_string())
}

fn parse_version(raw: &str) -> (u32, u32, u32) {
    let clean = raw.trim().trim_start_matches('v').trim_start_matches('V');
    let mut parts = clean.split('.');
    let major = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
    let patch = parts
        .next()
        .map(|p| p.split('-').next().unwrap_or("0"))
        .and_then(|p| p.parse().ok())
        .unwrap_or(0);
    (major, minor, patch)
}

fn fetch_release() -> Option<Release> {
    let script = format!(
        "$ProgressPreference='SilentlyContinue'; [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12; $r = Invoke-RestMethod -Uri 'https://api.github.com/repos/{}/releases/latest' -Headers @{{'User-Agent'='Onyx-Updater';'Accept'='application/vnd.github+json'}}; $r | ConvertTo-Json -Depth 6 -Compress",
        REPO
    );
    let raw = run_powershell(&script)?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    serde_json::from_str::<Release>(trimmed).ok()
}

pub fn check() -> Option<UpdateInfo> {
    let release = fetch_release()?;
    let remote = parse_version(&release.tag_name);
    let local = parse_version(CURRENT_VERSION);
    if remote <= local {
        return None;
    }
    let body_lower = release.body.to_lowercase();
    let force = body_lower.contains("[force]")
        || body_lower.contains("force: true")
        || body_lower.contains("force=true");
    let asset = release
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case("onyx.exe"))
        .or_else(|| {
            release.assets.iter().find(|a| {
                let name = a.name.to_lowercase();
                name.ends_with(".exe") && !name.contains("setup") && !name.contains("uninstall")
            })
        })?;
    Some(UpdateInfo {
        version: release.tag_name.trim_start_matches('v').to_string(),
        force,
        url: asset.browser_download_url.clone(),
    })
}

pub fn download(info: &UpdateInfo, target: &Path) -> bool {
    if target.exists() {
        let _ = fs::remove_file(target);
    }
    let script = format!(
        "$ProgressPreference='SilentlyContinue'; [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12; Invoke-WebRequest -Uri '{}' -OutFile '{}' -UseBasicParsing -Headers @{{'User-Agent'='Onyx-Updater'}}",
        info.url.replace('\'', ""),
        target.display().to_string().replace('\'', "")
    );
    if run_powershell(&script).is_none() {
        let _ = fs::remove_file(target);
        return false;
    }
    match fs::metadata(target) {
        Ok(meta) => {
            if meta.len() < MIN_SIZE {
                let _ = fs::remove_file(target);
                false
            } else {
                true
            }
        }
        Err(_) => false,
    }
}

pub fn cleanup_old() {
    if let Ok(current) = std::env::current_exe() {
        if let Some(dir) = current.parent() {
            let _ = fs::remove_file(dir.join("onyx.old.exe"));
        }
    }
}

pub fn swap_in(new_path: &Path) -> bool {
    let current = match std::env::current_exe() {
        Ok(path) => path,
        Err(_) => return false,
    };
    let dir = match current.parent() {
        Some(dir) => dir.to_path_buf(),
        None => return false,
    };
    let old = dir.join("onyx.old.exe");
    let _ = fs::remove_file(&old);
    if fs::rename(&current, &old).is_err() {
        return false;
    }
    if fs::rename(new_path, &current).is_err() {
        let _ = fs::rename(&old, &current);
        return false;
    }
    true
}

pub fn pending_path() -> PathBuf {
    let dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));
    dir.join("onyx.new.exe")
}
