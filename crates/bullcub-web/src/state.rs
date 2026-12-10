use bullcub_core::{
    asset_universe, compute_game_progress, compute_portfolio_metrics, generate_six_char_nickname,
    get_or_create_asset_def, get_simulated_live_quote, AssetDef, ClassroomApiResponse,
    ClassroomMember, CosmeticId, GameProgress, PortfolioMetrics, Quote, SimState,
    StudentReflection,
};
use gloo_net::http::Request;
use gloo_storage::{LocalStorage, Storage};
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

const SIM_STORAGE_KEY: &str = "bullcub_rust_sim_v1";
const META_STORAGE_KEY: &str = "bullcub_rust_meta_v1";
const ID_STORAGE_KEY: &str = "bullcub_rust_identity_v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabId {
    Learn,
    Shop,
    Boss,
    Backpack,
    Leagues,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerIdentity {
    pub nickname: String,
    pub class_code: String,
    pub role: String,
}

impl Default for PlayerIdentity {
    fn default() -> Self {
        let seed = (js_sys::Date::now() as u64) ^ 0x5f3759df;
        Self {
            nickname: generate_six_char_nickname(seed),
            class_code: "GROW42".into(),
            role: "student".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameMeta {
    pub grade: String,
    pub cub_stars: u32,
    pub streak: u32,
    pub starr_drops_ready: u32,
    pub equipped_cosmetic: CosmeticId,
    pub unlocked_cosmetics: Vec<CosmeticId>,
    pub owned_titles: Vec<String>,
    pub equipped_title: String,
    pub completed_headlines: Vec<String>,
    pub boss_games_finished: usize,
}

impl Default for GameMeta {
    fn default() -> Self {
        Self {
            grade: "7th".into(),
            cub_stars: 60,
            streak: 1,
            starr_drops_ready: 1,
            equipped_cosmetic: CosmeticId::None,
            unlocked_cosmetics: vec![CosmeticId::None],
            owned_titles: vec!["Locked In".into()],
            equipped_title: "Locked In".into(),
            completed_headlines: Vec::new(),
            boss_games_finished: 0,
        }
    }
}

#[derive(Clone, Copy)]
pub struct AppCtx {
    pub active_tab: RwSignal<TabId>,
    pub studio_open: RwSignal<bool>,
    pub selected_symbol: RwSignal<String>,
    pub backpack_subtab: RwSignal<String>,
    pub sim_state: RwSignal<SimState>,
    pub game_meta: RwSignal<GameMeta>,
    pub identity: RwSignal<PlayerIdentity>,
    pub custom_assets: RwSignal<Vec<AssetDef>>,
    pub quotes: RwSignal<BTreeMap<String, Quote>>,
    pub room_name: RwSignal<String>,
    pub room_storage_mode: RwSignal<String>,
    pub teacher_paced: RwSignal<bool>,
    pub unlocked_boss_month: RwSignal<u32>,
    pub boss_headline_paused: RwSignal<bool>,
    pub room_members: RwSignal<Vec<ClassroomMember>>,
    pub room_reflections: RwSignal<Vec<StudentReflection>>,
    pub show_starr_drop: RwSignal<bool>,
    pub show_class_modal: RwSignal<bool>,
    pub show_teacher_console: RwSignal<bool>,
    pub toast: RwSignal<Option<String>>,
    pub confetti_tick: RwSignal<u32>,
}

impl AppCtx {
    pub fn init() -> Self {
        let sim: SimState = LocalStorage::get(SIM_STORAGE_KEY).unwrap_or_default();
        let meta: GameMeta = LocalStorage::get(META_STORAGE_KEY).unwrap_or_default();
        let id: PlayerIdentity = LocalStorage::get(ID_STORAGE_KEY).unwrap_or_default();

        let now_ms = js_sys::Date::now() as i64;
        let mut init_quotes = BTreeMap::new();
        for a in asset_universe() {
            init_quotes.insert(a.symbol.clone(), get_simulated_live_quote(&a.symbol, now_ms));
        }

        let ctx = Self {
            active_tab: RwSignal::new(TabId::Learn),
            studio_open: RwSignal::new(false),
            selected_symbol: RwSignal::new("SPY".into()),
            backpack_subtab: RwSignal::new("portfolio".into()),
            sim_state: RwSignal::new(sim),
            game_meta: RwSignal::new(meta),
            identity: RwSignal::new(id),
            custom_assets: RwSignal::new(Vec::new()),
            quotes: RwSignal::new(init_quotes),
            room_name: RwSignal::new("Period GROW42 Market Squad".into()),
            room_storage_mode: RwSignal::new("rust-local-file".into()),
            teacher_paced: RwSignal::new(false),
            unlocked_boss_month: RwSignal::new(1),
            boss_headline_paused: RwSignal::new(false),
            room_members: RwSignal::new(Vec::new()),
            room_reflections: RwSignal::new(Vec::new()),
            show_starr_drop: RwSignal::new(false),
            show_class_modal: RwSignal::new(false),
            show_teacher_console: RwSignal::new(false),
            toast: RwSignal::new(None),
            confetti_tick: RwSignal::new(0),
        };

        // Persist changes to LocalStorage automatically
        Effect::new(move |_| {
            let s = ctx.sim_state.get();
            let _ = LocalStorage::set(SIM_STORAGE_KEY, &s);
        });
        Effect::new(move |_| {
            let m = ctx.game_meta.get();
            let _ = LocalStorage::set(META_STORAGE_KEY, &m);
        });
        Effect::new(move |_| {
            let i = ctx.identity.get();
            let _ = LocalStorage::set(ID_STORAGE_KEY, &i);
        });

        // Initial classroom sync & quote poll
        ctx.fetch_classroom_sync();
        ctx.refresh_quotes();

        ctx
    }

    pub fn show_toast(&self, msg: impl Into<String>) {
        let text = msg.into();
        let toast_sig = self.toast;
        toast_sig.set(Some(text.clone()));
        spawn_local(async move {
            gloo_timers::future::TimeoutFuture::new(3400).await;
            if toast_sig.get_untracked().as_deref() == Some(text.as_str()) {
                toast_sig.set(None);
            }
        });
    }

    pub fn pop_confetti(&self) {
        self.confetti_tick.update(|n| *n = n.wrapping_add(1));
        if let Some(win) = web_sys::window() {
            let nav = win.navigator();
            if let Ok(vibrate_fn) = js_sys::Reflect::get(&nav, &"vibrate".into()) {
                if let Some(func) = vibrate_fn.dyn_ref::<js_sys::Function>() {
                    let _ = func.call1(&nav, &wasm_bindgen::JsValue::from_f64(25.0));
                }
            }
        }
    }

    pub fn metrics(&self) -> PortfolioMetrics {
        compute_portfolio_metrics(&self.sim_state.get(), &self.quotes.get())
    }

    pub fn progress(&self) -> GameProgress {
        let sim = self.sim_state.get();
        let meta = self.game_meta.get();
        let filled = sim
            .orders
            .iter()
            .filter(|o| o.status == bullcub_core::OrderStatus::Filled)
            .count();
        let notes = sim
            .orders
            .iter()
            .filter(|o| o.thesis_note.trim().len() >= 5)
            .count();
        compute_game_progress(
            filled,
            meta.completed_headlines.len(),
            meta.boss_games_finished,
            notes,
            sim.positions.len(),
        )
    }

    pub fn open_brand(&self, sym: &str) {
        let def = get_or_create_asset_def(sym);
        let s = def.symbol.clone();
        if !asset_universe().iter().any(|a| a.symbol == s) {
            self.custom_assets.update(|list| {
                if !list.iter().any(|a| a.symbol == s) {
                    list.push(def);
                }
            });
        }
        if !self.quotes.get_untracked().contains_key(&s) {
            let now_ms = js_sys::Date::now() as i64;
            self.quotes.update(|q| {
                q.insert(s.clone(), get_simulated_live_quote(&s, now_ms));
            });
        }
        self.selected_symbol.set(s);
        self.active_tab.set(TabId::Shop);
        self.studio_open.set(true);
    }

    pub fn refresh_quotes(&self) {
        let ctx = *self;
        spawn_local(async move {
            let mut syms: Vec<String> = asset_universe().into_iter().map(|a| a.symbol).collect();
            for c in ctx.custom_assets.get_untracked() {
                if !syms.contains(&c.symbol) {
                    syms.push(c.symbol);
                }
            }
            let url = format!("/api/market/quotes?symbols={}", syms.join(","));
            if let Ok(resp) = Request::get(&url).send().await {
                if let Ok(json) = resp.json::<serde_json::Value>().await {
                    if let Some(qval) = json.get("quotes") {
                        if let Ok(parsed) =
                            serde_json::from_value::<BTreeMap<String, Quote>>(qval.clone())
                        {
                            ctx.quotes.set(parsed);
                        }
                    }
                }
            }
        });
    }

    pub fn apply_room_response(&self, data: ClassroomApiResponse) {
        self.room_name.set(data.name);
        self.room_storage_mode.set(data.storage_mode);
        self.teacher_paced.set(data.teacher_paced);
        self.unlocked_boss_month.set(data.unlocked_boss_month);
        self.boss_headline_paused.set(data.boss_headline_paused);
        self.room_members.set(data.members);
        self.room_reflections.set(data.reflections);
    }

    pub fn fetch_classroom_sync(&self) {
        let ctx = *self;
        let id = self.identity.get_untracked();
        let meta = self.game_meta.get_untracked();
        let sim = self.sim_state.get_untracked();
        let quotes = self.quotes.get_untracked();
        let m = compute_portfolio_metrics(&sim, &quotes);
        let filled = sim
            .orders
            .iter()
            .filter(|o| o.status == bullcub_core::OrderStatus::Filled)
            .count();
        let notes = sim
            .orders
            .iter()
            .filter(|o| o.thesis_note.trim().len() >= 5)
            .count();
        let prog = compute_game_progress(
            filled,
            meta.completed_headlines.len(),
            meta.boss_games_finished,
            notes,
            sim.positions.len(),
        );

        let payload = serde_json::json!({
            "action": "sync",
            "code": id.class_code,
            "member": {
                "nickname": id.nickname,
                "grade": meta.grade,
                "equity": m.equity,
                "returnPct": m.total_return_pct,
                "sharpe": m.calm_score as f64,
                "maxDrawdownPct": 1.2,
                "badgesCount": meta.unlocked_cosmetics.len() as u32,
                "xp": prog.xp,
                "level": prog.level,
                "notesCount": notes as u32,
                "updatedAt": ""
            }
        });

        spawn_local(async move {
            if let Ok(req) = Request::post("/api/classroom").json(&payload) {
                if let Ok(resp) = req.send().await {
                    if let Ok(data) = resp.json::<ClassroomApiResponse>().await {
                        ctx.apply_room_response(data);
                    }
                }
            }
        });
    }

    pub fn post_reflection(&self, symbol: String, side: String, tag: String, note: String) {
        let ctx = *self;
        let id = self.identity.get_untracked();
        let grade = self.game_meta.get_untracked().grade;
        let payload = serde_json::json!({
            "action": "reflection",
            "code": id.class_code,
            "reflection": {
                "nickname": id.nickname,
                "grade": grade,
                "symbol": symbol,
                "side": side,
                "tag": tag,
                "note": note,
            }
        });
        spawn_local(async move {
            if let Ok(req) = Request::post("/api/classroom").json(&payload) {
                if let Ok(resp) = req.send().await {
                    if let Ok(data) = resp.json::<ClassroomApiResponse>().await {
                        ctx.apply_room_response(data);
                    }
                }
            }
        });
    }

    pub fn update_pacing(
        &self,
        teacher_paced: Option<bool>,
        unlocked_boss_month: Option<u32>,
        boss_headline_paused: Option<bool>,
    ) {
        let ctx = *self;
        let code = self.identity.get_untracked().class_code;
        let payload = serde_json::json!({
            "action": "pacing",
            "code": code,
            "teacherPaced": teacher_paced,
            "unlockedBossMonth": unlocked_boss_month,
            "bossHeadlinePaused": boss_headline_paused,
        });
        spawn_local(async move {
            if let Ok(req) = Request::post("/api/classroom").json(&payload) {
                if let Ok(resp) = req.send().await {
                    if let Ok(data) = resp.json::<ClassroomApiResponse>().await {
                        let msg = if data.teacher_paced {
                            format!(
                                "Live Class Pacing active · Month {}{}",
                                data.unlocked_boss_month,
                                if data.boss_headline_paused {
                                    " (Paused)"
                                } else {
                                    ""
                                }
                            )
                        } else {
                            "Classroom Boss Game set to Self-Paced Mode.".into()
                        };
                        ctx.apply_room_response(data);
                        ctx.show_toast(msg);
                    }
                }
            }
        });
    }
}
