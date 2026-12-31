//! All server state: the secret market seed, every player's portfolio, and
//! every classroom. Kept in memory and flushed to one JSON file.

use bullcub_core::{Market, SimState, StudentReflection};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};

pub const MAX_PLAYERS: usize = 20_000;
pub const MAX_ROOMS: usize = 2_000;
pub const MAX_MEMBERS_PER_ROOM: usize = 50;
pub const MAX_REFLECTIONS_PER_ROOM: usize = 200;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Player {
    pub sim: SimState,
    pub nickname: Option<String>,
    pub grade: String,
    pub room: Option<String>,
    #[serde(default)]
    pub reset_count: u32,
    pub last_active: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Room {
    pub code: String,
    pub name: String,
    pub teacher_key: String,
    pub created_at: String,
    pub teacher_paced: bool,
    pub unlocked_boss_month: u32,
    pub boss_headline_paused: bool,
    #[serde(default)]
    pub resets_locked: bool,
    /// nickname -> player token
    pub members: BTreeMap<String, String>,
    pub reflections: Vec<StudentReflection>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Db {
    pub market_seed: u64,
    /// When this server's market started; prices equal base prices here.
    #[serde(default)]
    pub market_epoch_ms: i64,
    pub players: HashMap<String, Player>,
    pub rooms: BTreeMap<String, Room>,
}

impl Db {
    pub fn market(&self) -> Market {
        Market {
            seed: self.market_seed,
            epoch_ms: self.market_epoch_ms,
        }
    }
}

pub struct Store {
    db: Mutex<Db>,
    path: Option<PathBuf>,
    dirty: AtomicBool,
}

impl Store {
    /// Loads the data file, or starts fresh with a new random market seed.
    pub fn open(path: PathBuf) -> std::io::Result<Self> {
        let db = match std::fs::read_to_string(&path) {
            Ok(raw) => serde_json::from_str(&raw).map_err(|e| {
                std::io::Error::other(format!("{} is not valid BullCub data: {e}", path.display()))
            })?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Db {
                market_seed: rand::random(),
                market_epoch_ms: chrono::Utc::now().timestamp_millis(),
                ..Db::default()
            },
            Err(e) => return Err(e),
        };
        let store = Self {
            db: Mutex::new(db),
            path: Some(path),
            dirty: AtomicBool::new(true),
        };
        store.flush()?;
        Ok(store)
    }

    /// For tests: nothing is written to disk.
    #[cfg(test)]
    pub fn in_memory(seed: u64) -> Self {
        Self {
            db: Mutex::new(Db {
                market_seed: seed,
                market_epoch_ms: chrono::Utc::now().timestamp_millis(),
                ..Db::default()
            }),
            path: None,
            dirty: AtomicBool::new(false),
        }
    }

    pub fn lock(&self) -> MutexGuard<'_, Db> {
        self.db.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn mark_dirty(&self) {
        self.dirty.store(true, Ordering::Release);
    }

    /// Writes the data file if anything changed since the last flush.
    pub fn flush(&self) -> std::io::Result<()> {
        let Some(path) = &self.path else { return Ok(()) };
        if !self.dirty.swap(false, Ordering::AcqRel) {
            return Ok(());
        }
        let json = {
            let db = self.lock();
            serde_json::to_vec(&*db).map_err(std::io::Error::other)?
        };
        let result = (|| {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let tmp = path.with_extension("json.tmp");
            std::fs::write(&tmp, json)?;
            std::fs::rename(&tmp, path)
        })();
        if result.is_err() {
            self.mark_dirty();
        }
        result
    }
}

/// Random lowercase-hex token with 128 bits of entropy.
pub fn new_token() -> String {
    let bytes: [u8; 16] = rand::random();
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
