use std::path::Path;

use serde::Deserialize;

use crate::support::error::{AppError, AppResult};

pub const WEB_ORIGIN: &str = "https://today.ai";
pub const API_ORIGIN: &str = "https://today.ai/api/cloud";
pub const TOKEN_AUDIENCE: &str = "https://api.today.ai";
pub const APP_VERSION: &str = "1.29.1";
pub const APP_BUILD: u64 = 3414;
pub const CLIENT_PLATFORM: &str = "android";
pub const CLIENT_TIMEZONE: &str = "Asia/Shanghai";
pub const DEFAULT_PORT: u16 = 8787;
pub const POLL_INTERVAL_MS: u64 = 1200;
pub const POLL_TIMEOUT_SECS: u64 = 240;

pub fn web_origin() -> String {
    std::env::var("TODAY_WEB").unwrap_or_else(|_| String::from(WEB_ORIGIN))
}

pub fn api_origin() -> String {
    std::env::var("TODAY_API").unwrap_or_else(|_| String::from(API_ORIGIN))
}

pub fn bind_host() -> String {
    std::env::var("TODAY_BIND").unwrap_or_else(|_| String::from("0.0.0.0"))
}

pub fn token_audience() -> String {
    std::env::var("TODAY_AUDIENCE").unwrap_or_else(|_| String::from(TOKEN_AUDIENCE))
}

#[derive(Debug, Clone)]
pub struct Config {
    pub settings: Settings,
    pub bridge: Bridge,
    pub admin_key: String,
}

#[derive(Debug, Clone)]
pub struct Settings {
    pub sleep_seconds: u64,
    pub round_robin_accounts: bool,
    pub sticky_chats_per_account: u64,
    pub session_reuse: bool,
    pub round_robin_proxy: bool,
    pub sticky_uses_per_proxy: u64,
}

#[derive(Debug, Clone)]
pub struct Bridge {
    pub port: u16,
}

#[derive(Debug, Deserialize)]
struct Raw {
    #[serde(default)]
    settings: RawSettings,
    #[serde(default)]
    bridge: RawBridge,
    #[serde(default)]
    admin_key: String,
}

#[derive(Debug, Default, Deserialize)]
struct RawSettings {
    sleep_seconds: Option<u64>,
    round_robin_accounts: Option<bool>,
    sticky_chats_per_account: Option<u64>,
    session_reuse: Option<bool>,
    round_robin_proxy: Option<bool>,
    sticky_uses_per_proxy: Option<u64>,
}

#[derive(Debug, Default, Deserialize)]
struct RawBridge {
    port: Option<u16>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            sleep_seconds: 3600,
            round_robin_accounts: true,
            sticky_chats_per_account: 0,
            session_reuse: true,
            round_robin_proxy: true,
            sticky_uses_per_proxy: 0,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Config {
            settings: Settings::default(),
            bridge: Bridge { port: DEFAULT_PORT },
            admin_key: String::new(),
        }
    }
}

impl Config {
    pub fn load() -> AppResult<Config> {
        Self::from_path(Path::new(crate::support::consts::CONFIG_FILE))
    }

    pub fn from_path(path: &Path) -> AppResult<Config> {
        let text = std::fs::read_to_string(path)
            .map_err(|err| AppError::io(format!("{} could not be read: {}", path.display(), err)))?;
        let raw: Raw = serde_json::from_str(&text)
            .map_err(|err| AppError::json(format!("{} is not valid: {}", path.display(), err)))?;
        let mut config = Config::default();
        if let Some(value) = raw.settings.sleep_seconds {
            config.settings.sleep_seconds = value;
        }
        if let Some(value) = raw.settings.round_robin_accounts {
            config.settings.round_robin_accounts = value;
        }
        if let Some(value) = raw.settings.sticky_chats_per_account {
            config.settings.sticky_chats_per_account = value;
        }
        if let Some(value) = raw.settings.session_reuse {
            config.settings.session_reuse = value;
        }
        if let Some(value) = raw.settings.round_robin_proxy {
            config.settings.round_robin_proxy = value;
        }
        if let Some(value) = raw.settings.sticky_uses_per_proxy {
            config.settings.sticky_uses_per_proxy = value;
        }
        if let Some(value) = raw.bridge.port {
            config.bridge.port = value;
        }
        config.admin_key = raw.admin_key.trim().to_string();
        Ok(config)
    }

    pub fn user_agent(&self) -> String {
        format!(
            "Today/{} Version/{} Build/{} Device/(Linux; Android 15) NetType/WIFI",
            APP_VERSION, APP_VERSION, APP_BUILD
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_minimal_config_uses_the_builtin_origins() {
        let dir = std::env::temp_dir().join(format!("tbcfg_test_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        std::fs::write(
            &path,
            r#"{"settings": {"sleep_seconds": 60}, "bridge": {"port": 9000}, "admin_key": "abc"}"#,
        )
        .unwrap();
        let config = Config::from_path(&path).unwrap();
        assert_eq!(config.settings.sleep_seconds, 60);
        assert_eq!(config.bridge.port, 9000);
        assert_eq!(config.admin_key, "abc");
        assert_eq!(API_ORIGIN, "https://today.ai/api/cloud");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_routing_switches_default_to_round_robin() {
        let config = Config::default();
        assert!(config.settings.round_robin_accounts);
        assert!(config.settings.round_robin_proxy);
        assert!(config.settings.session_reuse);
        assert_eq!(config.settings.sticky_chats_per_account, 0);
        assert_eq!(config.settings.sticky_uses_per_proxy, 0);
    }

    #[test]
    fn the_routing_switches_are_read_from_the_file() {
        let dir = std::env::temp_dir().join(format!("tbcfg_route_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        std::fs::write(
            &path,
            r#"{"settings": {"round_robin_accounts": false, "sticky_chats_per_account": 4, "session_reuse": false, "round_robin_proxy": false, "sticky_uses_per_proxy": 2}}"#,
        )
        .unwrap();
        let config = Config::from_path(&path).unwrap();
        assert!(!config.settings.round_robin_accounts);
        assert_eq!(config.settings.sticky_chats_per_account, 4);
        assert!(!config.settings.session_reuse);
        assert!(!config.settings.round_robin_proxy);
        assert_eq!(config.settings.sticky_uses_per_proxy, 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_user_agent_carries_the_app_version() {
        let config = Config::default();
        assert!(config.user_agent().starts_with("Today/1.29.1"));
    }
}
