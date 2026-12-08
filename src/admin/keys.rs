use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use rand::RngCore;
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use crate::support::error::{AppError, AppResult};
use crate::support::log::mask_secret;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Quota {
    #[serde(default)]
    pub tokens: u64,
    #[serde(default)]
    pub requests: u64,
    #[serde(default)]
    pub used_tokens: u64,
    #[serde(default)]
    pub used_requests: u64,
    #[serde(default = "default_reset")]
    pub reset: String,
    #[serde(default = "default_reset_time")]
    pub reset_time: String,
    #[serde(default)]
    pub last_reset: u64,
}

fn default_reset() -> String {
    String::from("none")
}

fn default_reset_time() -> String {
    String::from("03:00")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Key {
    pub id: String,
    pub secret: String,
    pub name: String,
    pub status: String,
    #[serde(default)]
    pub rpm: u64,
    #[serde(default)]
    pub quota: Quota,
    #[serde(default)]
    pub created: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Store {
    #[serde(default)]
    pub keys: Vec<Key>,
    #[serde(skip)]
    pub stamps: HashMap<String, Vec<u64>>,
}

#[derive(Clone)]
pub struct Ledger {
    store: Arc<Mutex<Store>>,
    path: PathBuf,
}

impl Ledger {
    pub fn load(path: &Path) -> AppResult<Ledger> {
        let store = match std::fs::read_to_string(path) {
            Ok(text) => serde_json::from_str::<Store>(&text).map_err(|err| {
                AppError::json(format!("{} is not valid: {}", path.display(), err))
            })?,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Store::default(),
            Err(err) => {
                return Err(AppError::io(format!(
                    "{} could not be read: {}",
                    path.display(),
                    err
                )))
            }
        };
        Ok(Ledger {
            store: Arc::new(Mutex::new(store)),
            path: path.to_path_buf(),
        })
    }

    pub async fn save(&self) -> AppResult<()> {
        let store = self.store.lock().await;
        let text = serde_json::to_string_pretty(&*store).map_err(|err| {
            AppError::json(format!("the key store could not be encoded: {}", err))
        })?;
        std::fs::write(&self.path, text).map_err(|err| {
            AppError::io(format!(
                "{} could not be written: {}",
                self.path.display(),
                err
            ))
        })
    }

    pub async fn list(&self) -> Vec<Key> {
        self.store.lock().await.keys.clone()
    }

    pub async fn label(&self, secret: &str) -> String {
        if secret.is_empty() {
            return String::from("none");
        }
        let store = self.store.lock().await;
        match store.keys.iter().find(|key| key.secret == secret) {
            Some(key) => key.name.clone(),
            None => String::from("admin"),
        }
    }

    pub async fn is_empty(&self) -> bool {
        self.store.lock().await.keys.is_empty()
    }

    pub async fn add(&self, key: Key) -> AppResult<()> {
        {
            let mut store = self.store.lock().await;
            store.keys.push(key);
        }
        self.save().await
    }

    pub async fn remove(&self, id: &str) -> AppResult<bool> {
        let found = {
            let mut store = self.store.lock().await;
            let before = store.keys.len();
            store.keys.retain(|key| key.id != id);
            before != store.keys.len()
        };
        if found {
            self.save().await?;
        }
        Ok(found)
    }

    pub async fn set_status(&self, id: &str, status: &str) -> AppResult<bool> {
        let found = {
            let mut store = self.store.lock().await;
            let mut found = false;
            for key in store.keys.iter_mut() {
                if key.id == id {
                    key.status = status.to_string();
                    found = true;
                }
            }
            found
        };
        if found {
            self.save().await?;
        }
        Ok(found)
    }

    pub async fn topup(&self, id: &str, tokens: u64) -> AppResult<bool> {
        let found = {
            let mut store = self.store.lock().await;
            let mut found = false;
            for key in store.keys.iter_mut() {
                if key.id == id {
                    key.quota.tokens = key.quota.tokens.saturating_add(tokens);
                    found = true;
                }
            }
            found
        };
        if found {
            self.save().await?;
        }
        Ok(found)
    }

    pub async fn reset_counters(&self, id: &str) -> AppResult<bool> {
        let found = {
            let mut store = self.store.lock().await;
            let mut found = false;
            for key in store.keys.iter_mut() {
                if key.id == id {
                    key.quota.used_tokens = 0;
                    key.quota.used_requests = 0;
                    key.quota.last_reset = now_secs();
                    found = true;
                }
            }
            found
        };
        if found {
            self.save().await?;
        }
        Ok(found)
    }

    pub async fn check(&self, secret: &str) -> Outcome {
        let mut store = self.store.lock().await;
        let now = now_secs();
        let Some(position) = store.keys.iter().position(|key| key.secret == secret) else {
            return Outcome::Unknown;
        };
        let mut counter_reset = false;
        let mut window_id = String::new();
        let mut rpm = 0u64;
        {
            let key = &mut store.keys[position];
            if key.status != "active" {
                return Outcome::Revoked;
            }
            let due = match key.quota.reset.as_str() {
                "daily" => now.saturating_sub(86_400) >= key.quota.last_reset,
                "weekly" => now.saturating_sub(604_800) >= key.quota.last_reset,
                "monthly" => now.saturating_sub(2_592_000) >= key.quota.last_reset,
                _ => false,
            };
            if due {
                key.quota.used_tokens = 0;
                key.quota.used_requests = 0;
                key.quota.last_reset = now;
                counter_reset = true;
            }
            if key.quota.requests > 0 && key.quota.used_requests >= key.quota.requests {
                return Outcome::Requests;
            }
            if key.quota.tokens > 0 && key.quota.used_tokens >= key.quota.tokens {
                return Outcome::Tokens;
            }
            if key.rpm > 0 {
                window_id = key.id.clone();
                rpm = key.rpm;
            }
        }
        if rpm > 0 {
            let window = store.stamps.entry(window_id).or_default();
            let cutoff = now.saturating_sub(60);
            window.retain(|stamp| *stamp >= cutoff);
            if window.len() as u64 >= rpm {
                return Outcome::Rate;
            }
            window.push(now);
        }
        drop(store);
        if counter_reset {
            let _ = self.save().await;
        }
        Outcome::Allowed
    }

    pub async fn spend(&self, secret: &str, tokens: u64) -> AppResult<()> {
        {
            let mut store = self.store.lock().await;
            for key in store.keys.iter_mut() {
                if key.secret == secret {
                    key.quota.used_tokens = key.quota.used_tokens.saturating_add(tokens);
                    key.quota.used_requests = key.quota.used_requests.saturating_add(1);
                }
            }
        }
        self.save().await
    }
}

pub enum Outcome {
    Allowed,
    Unknown,
    Revoked,
    Tokens,
    Requests,
    Rate,
}

pub fn parse_amount(raw: &str) -> AppResult<u64> {
    let raw = raw.trim().to_uppercase();
    if raw.is_empty() || raw == "UNLIMITED" {
        return Ok(0);
    }
    let (number, mult) = if let Some(rest) = raw.strip_suffix('K') {
        (rest, 1_000u64)
    } else if let Some(rest) = raw.strip_suffix('M') {
        (rest, 1_000_000u64)
    } else if let Some(rest) = raw.strip_suffix('B') {
        (rest, 1_000_000_000u64)
    } else {
        (raw.as_str(), 1u64)
    };
    let value: u64 = number
        .parse()
        .map_err(|_| AppError::config(format!("the amount {} is not a number", raw)))?;
    Ok(value.saturating_mul(mult))
}

pub fn new_id() -> String {
    let mut bytes = [0u8; 6];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    let mut out = String::from("id_");
    for byte in bytes {
        out.push_str(&format!("{:02x}", byte));
    }
    out
}

pub fn new_secret() -> String {
    let mut bytes = [0u8; 48];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    let alphabet: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    let mut out = String::with_capacity(48);
    for byte in bytes {
        out.push(alphabet[(byte as usize) % alphabet.len()] as char);
    }
    format!("sk-today-{}", out)
}

pub fn mask(secret: &str) -> String {
    mask_secret(secret)
}

pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|item| item.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!("tbkeys_{}_{}.json", tag, std::process::id()))
    }

    #[tokio::test]
    async fn a_new_secret_has_the_expected_shape() {
        let secret = new_secret();
        assert!(secret.starts_with("sk-today-"));
        assert_eq!(secret.len(), 57);
        assert!(new_id().starts_with("id_"));
    }

    #[tokio::test]
    async fn a_key_can_be_created_revoked_and_removed() {
        let path = temp_path("crud");
        let _ = std::fs::remove_file(&path);
        let ledger = Ledger::load(&path).unwrap();
        let secret = new_secret();
        ledger
            .add(Key {
                id: new_id(),
                secret: secret.clone(),
                name: String::from("primary"),
                status: String::from("active"),
                rpm: 0,
                quota: Quota::default(),
                created: now_secs(),
            })
            .await
            .unwrap();
        assert_eq!(ledger.list().await.len(), 1);
        assert!(matches!(ledger.check(&secret).await, Outcome::Allowed));
        let id = ledger.list().await[0].id.clone();
        ledger.set_status(&id, "revoked").await.unwrap();
        assert!(matches!(ledger.check(&secret).await, Outcome::Revoked));
        assert!(ledger.remove(&id).await.unwrap());
        assert!(matches!(ledger.check(&secret).await, Outcome::Unknown));
        let _ = std::fs::remove_file(&path);
    }

    #[tokio::test]
    async fn a_request_quota_stops_the_key() {
        let path = temp_path("quota");
        let _ = std::fs::remove_file(&path);
        let ledger = Ledger::load(&path).unwrap();
        let secret = new_secret();
        ledger
            .add(Key {
                id: new_id(),
                secret: secret.clone(),
                name: String::from("limited"),
                status: String::from("active"),
                rpm: 0,
                quota: Quota {
                    requests: 1,
                    ..Quota::default()
                },
                created: now_secs(),
            })
            .await
            .unwrap();
        assert!(matches!(ledger.check(&secret).await, Outcome::Allowed));
        ledger.spend(&secret, 10).await.unwrap();
        assert!(matches!(ledger.check(&secret).await, Outcome::Requests));
        let _ = std::fs::remove_file(&path);
    }

    #[tokio::test]
    async fn an_amount_is_read_with_its_suffix() {
        assert_eq!(parse_amount("2K").unwrap(), 2_000);
        assert_eq!(parse_amount("3M").unwrap(), 3_000_000);
        assert_eq!(parse_amount("unlimited").unwrap(), 0);
        assert_eq!(parse_amount("").unwrap(), 0);
        assert!(parse_amount("abc").is_err());
    }
}
