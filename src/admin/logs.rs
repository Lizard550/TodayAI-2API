use std::collections::VecDeque;
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

const KEEP: usize = 1000;
const MAX_BYTES: u64 = 24 * 1024 * 1024;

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
    count: Mutex<u64>,
    path: PathBuf,
}

impl Logs {
    pub fn new(path: &Path) -> Logs {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let (ring, count) = load(path);
        Logs {
            ring: Mutex::new(ring),
            count: Mutex::new(count),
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
            self.rotate();
            if let Ok(mut file) = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.path)
            {
                if writeln!(file, "{}", line).is_ok() {
                    let mut count = self.count.lock().unwrap();
                    *count += 1;
                }
            }
        }
    }

    fn rotate(&self) {
        let size = fs::metadata(&self.path).map(|meta| meta.len()).unwrap_or(0);
        if size < MAX_BYTES {
            return;
        }
        let older = self.path.with_extension("1.jsonl");
        let _ = fs::rename(&self.path, &older);
    }

    pub fn query(&self, from: u64, to: u64, limit: usize, needle: &str) -> Vec<Entry> {
        let needle = needle.trim().to_lowercase();
        let limit = limit.max(1);
        if from == 0 && to == 0 {
            let ring = self.ring.lock().unwrap();
            let mut out: Vec<Entry> = ring
                .iter()
                .rev()
                .filter(|entry| matches(entry, &needle))
                .take(limit)
                .cloned()
                .collect();
            out.reverse();
            return out;
        }
        let file = match File::open(&self.path) {
            Ok(file) => file,
            Err(_) => return Vec::new(),
        };
        let mut kept: VecDeque<Entry> = VecDeque::new();
        for line in BufReader::new(file).lines().map_while(Result::ok) {
            let entry: Entry = match serde_json::from_str(&line) {
                Ok(entry) => entry,
                Err(_) => continue,
            };
            if from > 0 && entry.at < from {
                continue;
            }
            if to > 0 && entry.at > to {
                continue;
            }
            if !matches(&entry, &needle) {
                continue;
            }
            if kept.len() == limit {
                kept.pop_front();
            }
            kept.push_back(entry);
        }
        kept.into_iter().collect()
    }

    pub fn clear(&self) {
        self.ring.lock().unwrap().clear();
        *self.count.lock().unwrap() = 0;
        let _ = fs::write(&self.path, "");
        let _ = fs::remove_file(self.path.with_extension("1.jsonl"));
    }

    pub fn total(&self) -> u64 {
        *self.count.lock().unwrap()
    }
}

fn matches(entry: &Entry, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    let hay = format!(
        "{} {} {} {} {}",
        entry.key, entry.route, entry.model, entry.ip, entry.status
    );
    hay.to_lowercase().contains(needle)
}

fn load(path: &Path) -> (VecDeque<Entry>, u64) {
    let mut ring: VecDeque<Entry> = VecDeque::with_capacity(KEEP);
    let mut count = 0u64;
    if let Ok(file) = File::open(path) {
        for line in BufReader::new(file).lines().map_while(Result::ok) {
            let entry: Entry = match serde_json::from_str(&line) {
                Ok(entry) => entry,
                Err(_) => continue,
            };
            count += 1;
            if ring.len() == KEEP {
                ring.pop_front();
            }
            ring.push_back(entry);
        }
    }
    (ring, count)
}
