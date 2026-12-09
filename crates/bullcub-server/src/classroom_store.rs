use bullcub_core::{
    sanitize_six_char, ClassroomApiResponse, ClassroomMember, ClassroomRoom, StudentReflection,
};
use chrono::Utc;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct ClassroomStore {
    rooms: Arc<Mutex<BTreeMap<String, ClassroomRoom>>>,
    data_path: PathBuf,
    upstash_url: Option<String>,
    upstash_token: Option<String>,
    http: reqwest::Client,
}

impl ClassroomStore {
    pub fn new(data_path: PathBuf) -> Self {
        let upstash_url = std::env::var("UPSTASH_REDIS_REST_URL")
            .ok()
            .filter(|s| !s.trim().is_empty());
        let upstash_token = std::env::var("UPSTASH_REDIS_REST_TOKEN")
            .ok()
            .filter(|s| !s.trim().is_empty());

        let mut initial_rooms = BTreeMap::new();
        if let Ok(raw) = std::fs::read_to_string(&data_path) {
            if let Ok(parsed) = serde_json::from_str::<BTreeMap<String, ClassroomRoom>>(&raw) {
                initial_rooms = parsed;
            }
        }

        Self {
            rooms: Arc::new(Mutex::new(initial_rooms)),
            data_path,
            upstash_url,
            upstash_token,
            http: reqwest::Client::new(),
        }
    }

    pub fn storage_mode(&self) -> String {
        if self.upstash_url.is_some() && self.upstash_token.is_some() {
            "upstash-redis".into()
        } else {
            "rust-local-file".into()
        }
    }

    fn seed_room(code: &str, name: Option<String>) -> ClassroomRoom {
        let now = Utc::now().to_rfc3339();
        let mut members = BTreeMap::new();
        let bots = [
            ("OWL482", "7th", 10_640.0, 6.4, 92.0, 4, 480, 3),
            ("SKY209", "6th", 10_420.0, 4.2, 88.0, 3, 390, 3),
            ("ZAP714", "8th", 10_215.0, 2.15, 81.0, 2, 260, 2),
            ("CUB931", "7th", 9_910.0, -0.9, 86.0, 2, 190, 2),
        ];
        for (nick, grade, eq, ret, calm, badges, xp, lvl) in bots {
            members.insert(
                nick.to_string(),
                ClassroomMember {
                    nickname: nick.to_string(),
                    grade: Some(grade.to_string()),
                    equity: eq,
                    return_pct: ret,
                    sharpe: calm,
                    max_drawdown_pct: 2.1,
                    badges_count: badges,
                    xp,
                    level: lvl,
                    notes_count: Some(1),
                    updated_at: now.clone(),
                },
            );
        }

        let reflections = vec![
            StudentReflection {
                id: "seed-ref-1".into(),
                nickname: "OWL482".into(),
                grade: "7th".into(),
                symbol: "SPY".into(),
                side: "BUY".into(),
                tag: "Index Basket".into(),
                note: "Grabbed SPY first so 500 companies carry my portfolio instead of gambling on 1 meme pick.".into(),
                created_at: now.clone(),
            },
            StudentReflection {
                id: "seed-ref-2".into(),
                nickname: "SKY209".into(),
                grade: "6th".into(),
                symbol: "NVDA".into(),
                side: "BUY".into(),
                tag: "I Use This Brand".into(),
                note: "Every gaming PC and AI server uses their chips, keeping my slice small because it is super spicy.".into(),
                created_at: now.clone(),
            },
        ];

        ClassroomRoom {
            code: code.to_string(),
            name: name.unwrap_or_else(|| format!("Period {code} Market Squad")),
            created_at: now,
            teacher_paced: false,
            unlocked_boss_month: 1,
            boss_headline_paused: false,
            members,
            reflections,
        }
    }

    async fn load_upstash_room(&self, code: &str) -> Option<ClassroomRoom> {
        let (url, token) = (self.upstash_url.as_ref()?, self.upstash_token.as_ref()?);
        let key = format!("bullcub:room:{code}");
        let res = self
            .http
            .get(format!("{url}/get/{key}"))
            .bearer_auth(token)
            .send()
            .await
            .ok()?;
        let body: serde_json::Value = res.json().await.ok()?;
        let raw = body.get("result")?.as_str()?;
        serde_json::from_str(raw).ok()
    }

    async fn save_upstash_room(&self, room: &ClassroomRoom) {
        let (Some(url), Some(token)) = (&self.upstash_url, &self.upstash_token) else {
            return;
        };
        if let Ok(json_str) = serde_json::to_string(room) {
            let key = format!("bullcub:room:{}", room.code);
            let _ = self
                .http
                .post(format!("{url}/set/{key}?EX=2592000"))
                .bearer_auth(token)
                .body(json_str)
                .send()
                .await;
        }
    }

    fn persist_local(&self, map: &BTreeMap<String, ClassroomRoom>) {
        if let Some(parent) = self.data_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(map) {
            let tmp = self.data_path.with_extension("json.tmp");
            if std::fs::write(&tmp, json).is_ok() {
                let _ = std::fs::rename(&tmp, &self.data_path);
            }
        }
    }

    fn to_response(&self, room: &ClassroomRoom) -> ClassroomApiResponse {
        let mut members: Vec<ClassroomMember> = room.members.values().cloned().collect();
        members.sort_by(|a, b| {
            b.equity
                .partial_cmp(&a.equity)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        ClassroomApiResponse {
            code: room.code.clone(),
            name: room.name.clone(),
            storage_mode: self.storage_mode(),
            teacher_paced: room.teacher_paced,
            unlocked_boss_month: room.unlocked_boss_month,
            boss_headline_paused: room.boss_headline_paused,
            members,
            reflections: room.reflections.clone(),
        }
    }

    pub async fn get_room(&self, raw_code: &str) -> ClassroomApiResponse {
        let code = sanitize_six_char(raw_code);
        let code = if code.is_empty() {
            "GROW42".to_string()
        } else {
            code
        };

        let mut guard = self.rooms.lock().await;
        if let Some(room) = guard.get(&code) {
            return self.to_response(room);
        }
        if let Some(remote) = self.load_upstash_room(&code).await {
            let resp = self.to_response(&remote);
            guard.insert(code, remote);
            return resp;
        }
        let seeded = Self::seed_room(&code, None);
        let resp = self.to_response(&seeded);
        guard.insert(code, seeded);
        self.persist_local(&guard);
        resp
    }

    pub async fn update_room<F>(&self, raw_code: &str, mutator: F) -> ClassroomApiResponse
    where
        F: FnOnce(&mut ClassroomRoom),
    {
        let code = sanitize_six_char(raw_code);
        let code = if code.is_empty() {
            "GROW42".to_string()
        } else {
            code
        };

        let mut guard = self.rooms.lock().await;
        if !guard.contains_key(&code) {
            let initial = match self.load_upstash_room(&code).await {
                Some(r) => r,
                None => Self::seed_room(&code, None),
            };
            guard.insert(code.clone(), initial);
        }

        let room = guard.get_mut(&code).unwrap();
        mutator(room);
        let snapshot = room.clone();
        self.persist_local(&guard);
        drop(guard);

        self.save_upstash_room(&snapshot).await;
        self.to_response(&snapshot)
    }
}
