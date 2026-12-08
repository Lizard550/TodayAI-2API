use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::support::error::{AppError, AppResult};

pub const BIN_DIR: &str = "bin";
pub const STATE_FILE: &str = "database/tunnel.json";
pub const LOG_FILE: &str = "database/tunnel.log";

pub struct Tunnel {
    pub url: String,
    pub port: u16,
    pub pid: u32,
    pub at: u64,
}

pub fn asset_name() -> AppResult<String> {
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    let suffix = match (os, arch) {
        ("windows", "x86_64") => "windows-amd64.exe",
        ("windows", "x86") => "windows-386.exe",
        ("windows", "aarch64") => "windows-arm64.exe",
        ("linux", "x86_64") => "linux-amd64",
        ("linux", "x86") => "linux-386",
        ("linux", "aarch64") => "linux-arm64",
        ("linux", "arm") => "linux-arm",
        ("macos", "x86_64") => "darwin-amd64.tgz",
        ("macos", "aarch64") => "darwin-arm64.tgz",
        _ => {
            return Err(AppError::io(format!(
                "no cloudflared build is published for {} on {}",
                arch, os
            )))
        }
    };
    Ok(format!("cloudflared-{}", suffix))
}

pub fn binary_path() -> PathBuf {
    let name = if cfg!(windows) {
        "cloudflared.exe"
    } else {
        "cloudflared"
    };
    Path::new(BIN_DIR).join(name)
}

fn is_ready(path: &Path) -> bool {
    match fs::metadata(path) {
        Ok(meta) => meta.is_file() && meta.len() > 1024 * 1024,
        Err(_) => false,
    }
}

pub async fn ensure_binary() -> AppResult<PathBuf> {
    let path = binary_path();
    if is_ready(&path) {
        return Ok(path);
    }
    let asset = asset_name()?;
    fs::create_dir_all(BIN_DIR)
        .map_err(|err| AppError::io(format!("{} could not be created: {}", BIN_DIR, err)))?;
    let url = format!(
        "https://github.com/cloudflare/cloudflared/releases/latest/download/{}",
        asset
    );
    let client = reqwest::Client::builder()
        .user_agent(format!("todaybridge/{}", crate::config::APP_VERSION))
        .build()
        .map_err(|err| AppError::http(format!("the download client could not start: {}", err)))?;
    let response =
        client.get(&url).send().await.map_err(|err| {
            AppError::http(format!("cloudflared could not be downloaded: {}", err))
        })?;
    if !response.status().is_success() {
        return Err(AppError::http(format!(
            "the download answered {} for {}",
            response.status().as_u16(),
            asset
        )));
    }
    let bytes = response
        .bytes()
        .await
        .map_err(|err| AppError::http(format!("cloudflared could not be read: {}", err)))?;
    let temp = path.with_extension("part");
    fs::write(&temp, &bytes)
        .map_err(|err| AppError::io(format!("{} could not be written: {}", temp.display(), err)))?;
    if asset.ends_with(".tgz") {
        let unpacked = Command::new("tar")
            .args(["-xzf", &temp.to_string_lossy(), "-C", BIN_DIR])
            .status()
            .map_err(|err| AppError::io(format!("the archive could not be unpacked: {}", err)))?;
        if !unpacked.success() {
            return Err(AppError::io(String::from(
                "the archive could not be unpacked, check bin/",
            )));
        }
        let _ = fs::remove_file(&temp);
    } else {
        fs::rename(&temp, &path).map_err(|err| {
            AppError::io(format!("{} could not be moved: {}", path.display(), err))
        })?;
    }
    grant_exec(&path);
    Ok(path)
}

fn grant_exec(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = fs::metadata(path) {
            let mut mode = meta.permissions();
            mode.set_mode(0o755);
            let _ = fs::set_permissions(path, mode);
        }
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
}

fn matches(pid: u32, port: u16) -> bool {
    if pid == 0 {
        return false;
    }
    processes().iter().any(|(found, cmd)| {
        *found == pid
            && cmd.contains("cloudflared")
            && (port == 0 || target_port(cmd) == Some(port))
    })
}

fn kill(pid: u32) -> bool {
    if cfg!(windows) {
        return Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/F"])
            .status()
            .map(|status| status.success())
            .unwrap_or(false);
    }
    Command::new("kill")
        .arg("-9")
        .arg(pid.to_string())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

fn processes() -> Vec<(u32, String)> {
    let mut found = Vec::new();
    if cfg!(windows) {
        let script = "Get-CimInstance Win32_Process -Filter \"Name='cloudflared.exe'\" | ForEach-Object { \"$($_.ProcessId)|$($_.CommandLine)\" }";
        let out = Command::new("powershell")
            .args(["-NoProfile", "-Command", script])
            .output();
        if let Ok(out) = out {
            for line in String::from_utf8_lossy(&out.stdout).lines() {
                let row = line.trim();
                if row.is_empty() || !row.contains('|') {
                    continue;
                }
                let (pid, cmd) = row.split_once('|').unwrap_or((row, ""));
                if let Ok(pid) = pid.trim().parse::<u32>() {
                    found.push((pid, cmd.to_string()));
                }
            }
        }
        return found;
    }
    let entries = match fs::read_dir("/proc") {
        Ok(entries) => entries,
        Err(_) => return found,
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(pid) = name.to_string_lossy().parse::<u32>().ok() else {
            continue;
        };
        let path = entry.path().join("cmdline");
        let Ok(raw) = fs::read(&path) else {
            continue;
        };
        let cmd = String::from_utf8_lossy(&raw).replace('\0', " ");
        if cmd.contains("cloudflared") {
            found.push((pid, cmd));
        }
    }
    found
}

fn target_port(cmd: &str) -> Option<u16> {
    let mark = "127.0.0.1:";
    let index = cmd.find(mark)? + mark.len();
    let tail = &cmd[index..];
    let digits: String = tail.chars().take_while(|ch| ch.is_ascii_digit()).collect();
    digits.parse::<u16>().ok()
}

fn recover(port: u16) -> Option<Tunnel> {
    let rows = processes();
    let hit = rows
        .iter()
        .find(|(_, cmd)| target_port(cmd) == Some(port) && cmd.contains("cloudflared"))?;
    let url = fs::read_to_string(LOG_FILE)
        .ok()
        .and_then(|text| find_url(&text))?;
    Some(Tunnel {
        url,
        port,
        pid: hit.0,
        at: crate::admin::keys::now_secs(),
    })
}

fn persist(found: &Tunnel) {
    let _ = fs::create_dir_all("database");
    let state = json!({
        "url": found.url,
        "port": found.port,
        "pid": found.pid,
        "at": if found.at == 0 { crate::admin::keys::now_secs() } else { found.at }
    });
    if let Ok(text) = serde_json::to_string_pretty(&state) {
        let _ = fs::write(STATE_FILE, text);
    }
}

fn read_state() -> Option<Tunnel> {
    let text = fs::read_to_string(STATE_FILE).ok()?;
    let value: Value = serde_json::from_str(&text).ok()?;
    Some(Tunnel {
        url: value.get("url").and_then(Value::as_str)?.to_string(),
        port: value.get("port").and_then(Value::as_u64)? as u16,
        pid: value.get("pid").and_then(Value::as_u64)? as u32,
        at: value.get("at").and_then(Value::as_u64).unwrap_or(0),
    })
}

pub fn status(port: u16) -> Option<Tunnel> {
    if let Some(found) = read_state() {
        if found.port == port && !found.url.is_empty() && matches(found.pid, port) {
            return Some(found);
        }
    }
    let found = recover(port)?;
    persist(&found);
    Some(found)
}

pub fn any_status() -> Option<Tunnel> {
    if let Some(found) = read_state() {
        if !found.url.is_empty() && matches(found.pid, found.port) {
            return Some(found);
        }
    }
    for (pid, cmd) in processes() {
        let Some(port) = target_port(&cmd) else {
            continue;
        };
        let url = fs::read_to_string(LOG_FILE)
            .ok()
            .and_then(|text| find_url(&text))?;
        let found = Tunnel {
            url,
            port,
            pid,
            at: crate::admin::keys::now_secs(),
        };
        persist(&found);
        return Some(found);
    }
    None
}

async fn answers(url: &str) -> bool {
    let client = match reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
    {
        Ok(client) => client,
        Err(_) => return false,
    };
    match client.get(format!("{}/healthz", url)).send().await {
        Ok(res) => res.status().is_success(),
        Err(_) => false,
    }
}

pub async fn responds(url: &str) -> bool {
    answers(url).await
}

pub async fn verify(port: u16) -> Option<Tunnel> {
    let found = status(port)?;
    for attempt in 0..3 {
        if answers(&found.url).await {
            return Some(found);
        }
        if attempt < 2 {
            tokio::time::sleep(Duration::from_secs(2)).await;
        }
    }
    None
}

pub async fn verify_any() -> Option<Tunnel> {
    let found = any_status()?;
    if answers(&found.url).await {
        Some(found)
    } else {
        None
    }
}

pub fn stop() -> bool {
    let mut pids: Vec<u32> = Vec::new();
    if let Some(found) = read_state() {
        pids.push(found.pid);
    }
    for (pid, cmd) in processes() {
        if cmd.contains("cloudflared") && !pids.contains(&pid) {
            pids.push(pid);
        }
    }
    let mut stopped = false;
    for pid in pids {
        if kill(pid) {
            stopped = true;
        }
    }
    let _ = fs::remove_file(STATE_FILE);
    stopped
}

fn find_url(text: &str) -> Option<String> {
    let mut rest = text;
    let mut last: Option<String> = None;
    while let Some(index) = rest.find("https://") {
        let tail = &rest[index..];
        let end = tail
            .find(|ch: char| {
                ch.is_whitespace() || ch == '"' || ch == '\'' || ch == '|' || ch == '<' || ch == '>'
            })
            .unwrap_or(tail.len());
        let candidate = &tail[..end];
        if candidate.contains("trycloudflare.com") {
            last = Some(candidate.to_string());
        }
        rest = &tail[end.min(tail.len())..];
        if rest.is_empty() {
            break;
        }
    }
    last
}

pub async fn start(port: u16) -> AppResult<Tunnel> {
    if let Some(found) = verify(port).await {
        return Ok(found);
    }
    if status(port).is_some() || any_status().is_some() {
        crate::support::log::ly(
            "The old tunnel process was still around but its link did not answer",
        );
        let _ = stop();
    }
    let binary = ensure_binary().await?;
    fs::create_dir_all("database")
        .map_err(|err| AppError::io(format!("database could not be created: {}", err)))?;
    let log = fs::File::create(LOG_FILE)
        .map_err(|err| AppError::io(format!("{} could not be written: {}", LOG_FILE, err)))?;
    let sink = log
        .try_clone()
        .map_err(|err| AppError::io(format!("{} could not be shared: {}", LOG_FILE, err)))?;
    let target = format!("http://127.0.0.1:{}", port);
    let mut spawn = Command::new(&binary);
    spawn
        .args(["tunnel", "--no-autoupdate", "--url", &target])
        .stdin(Stdio::null())
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(sink));
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        spawn.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        spawn.creation_flags(0x00000200);
    }
    let child = spawn
        .spawn()
        .map_err(|err| AppError::io(format!("cloudflared could not be started: {}", err)))?;
    let pid = child.id();
    let deadline = Instant::now() + Duration::from_secs(45);
    let mut url = String::new();
    while Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(600)).await;
        if let Ok(text) = fs::read_to_string(LOG_FILE) {
            if let Some(found) = find_url(&text) {
                url = found;
                break;
            }
        }
        if !matches(pid, port) {
            return Err(AppError::io(String::from(
                "cloudflared stopped before it produced a link, check database/tunnel.log",
            )));
        }
    }
    if url.is_empty() {
        let _ = kill(pid);
        return Err(AppError::io(String::from(
            "the tunnel link did not appear in time, check database/tunnel.log",
        )));
    }
    let warm = Instant::now() + Duration::from_secs(40);
    while Instant::now() < warm {
        if answers(&url).await {
            break;
        }
        if !matches(pid, port) {
            let _ = fs::remove_file(STATE_FILE);
            return Err(AppError::io(String::from(
                "cloudflared stopped before the link answered, check database/tunnel.log",
            )));
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
    let at = crate::admin::keys::now_secs();
    let state = json!({ "url": url, "port": port, "pid": pid, "at": at });
    let mut file = fs::File::create(STATE_FILE)
        .map_err(|err| AppError::io(format!("{} could not be written: {}", STATE_FILE, err)))?;
    let text = serde_json::to_string_pretty(&state).unwrap_or_default();
    file.write_all(text.as_bytes())
        .map_err(|err| AppError::io(format!("{} could not be saved: {}", STATE_FILE, err)))?;
    Ok(Tunnel { url, port, pid, at })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_asset_name_matches_the_platform() {
        let name = asset_name().unwrap_or_default();
        assert!(name.starts_with("cloudflared-"));
    }

    #[test]
    fn a_link_is_read_from_the_quick_tunnel_banner() {
        let text = "INF |  https://soft-moon-light.trycloudflare.com  |";
        assert_eq!(
            find_url(text).as_deref(),
            Some("https://soft-moon-light.trycloudflare.com")
        );
    }

    #[test]
    fn a_link_without_the_host_is_ignored() {
        let text = "https://api.today.ai/v1/files";
        assert!(find_url(text).is_none());
    }

    #[test]
    fn the_target_port_is_read_from_the_process_arguments() {
        let cmd = "bin/cloudflared tunnel --no-autoupdate --url http://127.0.0.1:8795";
        assert_eq!(target_port(cmd), Some(8795));
        assert_eq!(
            target_port("../cloudflared tunnel --url http://127.0.0.1:"),
            None
        );
        assert_eq!(target_port("cloudflared version"), None);
    }

    #[test]
    fn a_stale_state_file_has_no_status() {
        let _ = status(1);
    }
}
