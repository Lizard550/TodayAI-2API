use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

const KEEP: usize = 1000;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub at: u64,
    pub key: String,
    pub route: String,
    pub model: String,
    pub status: u16,
    pub tokens: u64,
    pub ms: u64,
    pub ip: String,
    pub ua: String,
    pub mode: String,
    pub account: String,
}

pub struct Logs {
    ring: Mutex<VecDeque<Entry>>,
    path: PathBuf,
}

impl Logs {
    pub fn new(path: &Path) -> Logs {
        Logs {
            ring: Mutex::new(VecDeque::with_capacity(KEEP)),
            path: path.to_path_buf(),
        }
    }

    pub fn record(&self, entry: Entry) {
        {
            let mut ring = self.ring.lock().unwrap();
            if ring.len() == KEEP {
                ring.pop_front();
            }
            ring.push_back(entry.clone());
        }
        if let Ok(line) = serde_json::to_string(&entry) {
            use std::io::Write;
            if let Ok(mut file) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.path)
            {
                let _ = writeln!(file, "{}", line);
            }
        }
    }

    pub fn list(&self, limit: usize, needle: &str) -> Vec<Entry> {
        let ring = self.ring.lock().unwrap();
        let needle = needle.trim().to_lowercase();
        let out: Vec<Entry> = ring
            .iter()
            .rev()
            .filter(|entry| {
                if needle.is_empty() {
                    return true;
                }
                let hay = format!(
                    "{} {} {} {} {}",
                    entry.key, entry.route, entry.model, entry.ip, entry.status
                );
                hay.to_lowercase().contains(&needle)
            })
            .take(limit.max(1).min(KEEP))
            .cloned()
            .collect();
        out
    }

    pub fn clear(&self) {
        self.ring.lock().unwrap().clear();
    }

    pub fn total(&self) -> u64 {
        let ring = self.ring.lock().unwrap();
        ring.len() as u64
    }
}
