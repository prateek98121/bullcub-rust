use bullcub_core::{
    asset_universe, compute_game_progress, compute_portfolio_metrics, generate_six_char_nickname,
    get_or_create_asset_def, AssetDef, ClassroomMember, ClassroomView, CosmeticId, GameProgress,
    Order, OrderSide, OrderType, PortfolioMetrics, PortfolioView, Quote, SimState,
    StudentReflection,
};
use gloo_net::http::{Request, RequestBuilder, Response};
use gloo_storage::{LocalStorage, Storage};
use leptos::prelude::*;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::collections::BTreeMap;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

const META_STORAGE_KEY: &str = "bullcub_rust_meta_v1";
const ID_STORAGE_KEY: &str = "bullcub_rust_identity_v2";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabId {
    Learn,
    Shop,
    Boss,
    Backpack,
    Leagues,
}

/// Who this browser is. The token proves it to the server; the portfolio
/// itself lives on the server.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PlayerIdentity {
    pub token: String,
    pub nickname: String,
    /// Empty when not in a class.
    pub class_code: String,
    /// Set only on the teacher's device for `class_code`.
    pub teacher_key: String,
}

impl Default for PlayerIdentity {
    fn default() -> Self {
        Self {
            token: String::new(),
            nickname: generate_six_char_nickname((js_sys::Math::random() * 1e15) as u64),
            class_code: String::new(),
            teacher_key: String::new(),
        }
    }
}

impl PlayerIdentity {
    pub fn is_teacher(&self) -> bool {
        !self.teacher_key.is_empty() && !self.class_code.is_empty()
    }
}

/// Personal rewards. These stay on this device and never feed the class
/// leaderboard, which only shows numbers the server computes.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameMeta {
    pub grade: String,
    pub cub_stars: u32,
    pub streak: u32,
    #[serde(alias = "starrDropsReady")]
    pub chests_ready: u32,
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
            chests_ready: 1,
            equipped_cosmetic: CosmeticId::None,
            unlocked_cosmetics: vec![CosmeticId::None],
            owned_titles: vec!["Calm Rookie".into()],
            equipped_title: "Calm Rookie".into(),
            completed_headlines: Vec::new(),
            boss_games_finished: 0,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PlayerProfile {
    nickname: Option<String>,
    grade: String,
    class_code: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderRequest {
    pub symbol: String,
    pub side: OrderSide,
    pub order_type: OrderType,
    pub mc_amount: f64,
    pub limit_price: Option<f64>,
    pub thesis_tag: String,
    pub thesis_note: String,
}

#[derive(Deserialize)]
struct OrderResponse {
    portfolio: PortfolioView,
    order: Order,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateRoomResponse {
    code: String,
    teacher_key: String,
    room: ClassroomView,
}

#[derive(Deserialize)]
struct NewPlayer {
    token: String,
}

#[derive(Deserialize)]
struct QuotesResponse {
    quotes: BTreeMap<String, Quote>,
}

/// An API failure: HTTP status (0 = network) and a kid-friendly message.
#[derive(Debug, Clone)]
pub struct ApiErr {
    pub status: u16,
    pub message: String,
}

async fn read<T: DeserializeOwned>(resp: Result<Response, gloo_net::Error>) -> Result<T, ApiErr> {
    let resp = resp.map_err(|_| ApiErr {
        status: 0,
        message: "Can't reach BullCub. Check your internet.".into(),
    })?;
    let status = resp.status();
    if !resp.ok() {
        let message = resp
            .json::<serde_json::Value>()
            .await
            .ok()
            .and_then(|v| v.get("error").and_then(|e| e.as_str()).map(String::from))
            .unwrap_or_else(|| format!("Something went wrong ({status})."));
        return Err(ApiErr { status, message });
    }
    resp.json::<T>().await.map_err(|_| ApiErr {
        status,
        message: "Unexpected reply from server.".into(),
    })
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
    pub teacher_paced: RwSignal<bool>,
    pub unlocked_boss_month: RwSignal<u32>,
    pub boss_headline_paused: RwSignal<bool>,
    pub resets_locked: RwSignal<bool>,
    pub room_members: RwSignal<Vec<ClassroomMember>>,
    pub room_reflections: RwSignal<Vec<StudentReflection>>,
    pub show_star_chest: RwSignal<bool>,
    pub show_class_modal: RwSignal<bool>,
    pub show_teacher_console: RwSignal<bool>,
    pub toast: RwSignal<Option<String>>,
    pub confetti_tick: RwSignal<u32>,
}

impl AppCtx {
    pub fn init() -> Self {
        let meta: GameMeta = LocalStorage::get(META_STORAGE_KEY).unwrap_or_default();
        let id: PlayerIdentity = LocalStorage::get(ID_STORAGE_KEY).unwrap_or_default();

        let ctx = Self {
            active_tab: RwSignal::new(TabId::Learn),
            studio_open: RwSignal::new(false),
            selected_symbol: RwSignal::new("SPY".into()),
            backpack_subtab: RwSignal::new("portfolio".into()),
            sim_state: RwSignal::new(SimState::default()),
            game_meta: RwSignal::new(meta),
            identity: RwSignal::new(id),
            custom_assets: RwSignal::new(Vec::new()),
            quotes: RwSignal::new(BTreeMap::new()),
            room_name: RwSignal::new(String::new()),
            teacher_paced: RwSignal::new(false),
            unlocked_boss_month: RwSignal::new(1),
            boss_headline_paused: RwSignal::new(false),
            resets_locked: RwSignal::new(false),
            room_members: RwSignal::new(Vec::new()),
            room_reflections: RwSignal::new(Vec::new()),
            show_star_chest: RwSignal::new(false),
            show_class_modal: RwSignal::new(false),
            show_teacher_console: RwSignal::new(false),
            toast: RwSignal::new(None),
            confetti_tick: RwSignal::new(0),
        };

        Effect::new(move |_| {
            let m = ctx.game_meta.get();
            let _ = LocalStorage::set(META_STORAGE_KEY, &m);
        });
        Effect::new(move |_| {
            let i = ctx.identity.get();
            let _ = LocalStorage::set(ID_STORAGE_KEY, &i);
        });

        ctx.refresh_quotes();
        spawn_local(async move {
            ctx.ensure_player().await;
            ctx.refresh_portfolio();
            ctx.refresh_room();
        });

        ctx
    }

    // ----- HTTP helpers -------------------------------------------------

    fn authed(&self, rb: RequestBuilder) -> RequestBuilder {
        let id = self.identity.get_untracked();
        let mut rb = rb;
        if !id.token.is_empty() {
            rb = rb.header("Authorization", &format!("Bearer {}", id.token));
        }
        if !id.teacher_key.is_empty() {
            rb = rb.header("X-Teacher-Key", &id.teacher_key);
        }
        rb
    }

    async fn get<T: DeserializeOwned>(&self, url: &str) -> Result<T, ApiErr> {
        read(self.authed(Request::get(url)).send().await).await
    }

    async fn post<T: DeserializeOwned>(&self, url: &str, body: &impl Serialize) -> Result<T, ApiErr> {
        match self.authed(Request::post(url)).json(body) {
            Ok(req) => read(req.send().await).await,
            Err(_) => Err(ApiErr { status: 0, message: "Could not send request.".into() }),
        }
    }

    /// Makes sure this browser has a server-side player.
    async fn ensure_player(&self) {
        if !self.identity.get_untracked().token.is_empty() {
            return;
        }
        if let Ok(p) = self.post::<NewPlayer>("/api/player", &serde_json::json!({})).await {
            self.identity.update(|i| i.token = p.token);
        }
    }

    /// The server forgot this player (e.g. its data was reset): start over.
    fn handle_unknown_player(&self, e: &ApiErr) -> bool {
        if e.status != 401 {
            return false;
        }
        let ctx = *self;
        ctx.identity.update(|i| {
            i.token.clear();
            i.class_code.clear();
            i.teacher_key.clear();
        });
        spawn_local(async move {
            ctx.ensure_player().await;
            ctx.refresh_portfolio();
        });
        true
    }

    // ----- UI helpers ---------------------------------------------------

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
            self.refresh_quotes();
        }
        self.selected_symbol.set(s);
        self.active_tab.set(TabId::Shop);
        self.studio_open.set(true);
    }

    // ----- Market & portfolio -------------------------------------------

    pub fn refresh_quotes(&self) {
        let ctx = *self;
        spawn_local(async move {
            let mut syms: Vec<String> = asset_universe().into_iter().map(|a| a.symbol).collect();
            for c in ctx.custom_assets.get_untracked() {
                if !syms.contains(&c.symbol) {
                    syms.push(c.symbol);
                }
            }
            for p in ctx.sim_state.get_untracked().positions.keys() {
                if !syms.contains(p) {
                    syms.push(p.clone());
                }
            }
            let url = format!("/api/market/quotes?symbols={}", syms.join(","));
            if let Ok(r) = ctx.get::<QuotesResponse>(&url).await {
                ctx.quotes.set(r.quotes);
            }
        });
    }

    pub fn refresh_portfolio(&self) {
        let ctx = *self;
        spawn_local(async move {
            match ctx.get::<PortfolioView>("/api/portfolio").await {
                Ok(v) => ctx.sim_state.set(v.sim),
                Err(e) => {
                    ctx.handle_unknown_player(&e);
                }
            }
        });
    }

    pub async fn submit_order(&self, req: OrderRequest) -> Result<Order, String> {
        match self.post::<OrderResponse>("/api/orders", &req).await {
            Ok(r) => {
                self.sim_state.set(r.portfolio.sim);
                Ok(r.order)
            }
            Err(e) => {
                self.handle_unknown_player(&e);
                Err(e.message)
            }
        }
    }

    pub fn cancel_order(&self, order_id: String) {
        let ctx = *self;
        spawn_local(async move {
            let url = format!("/api/orders/{order_id}/cancel");
            match ctx.post::<PortfolioView>(&url, &serde_json::json!({})).await {
                Ok(v) => {
                    ctx.sim_state.set(v.sim);
                    ctx.show_toast("Target order canceled and Market Coins returned.");
                }
                Err(e) => ctx.show_toast(e.message),
            }
        });
    }

    pub fn reset_portfolio(&self) {
        let ctx = *self;
        spawn_local(async move {
            match ctx.post::<PortfolioView>("/api/portfolio/reset", &serde_json::json!({})).await {
                Ok(v) => {
                    ctx.sim_state.set(v.sim);
                    ctx.show_toast("Market Coins reset to 10,000.00 MC.");
                    ctx.refresh_room();
                }
                Err(e) => ctx.show_toast(e.message),
            }
        });
    }

    // ----- Classroom ----------------------------------------------------

    fn clear_room(&self) {
        self.room_name.set(String::new());
        self.room_members.set(Vec::new());
        self.room_reflections.set(Vec::new());
        self.teacher_paced.set(false);
        self.boss_headline_paused.set(false);
        self.resets_locked.set(false);
        self.unlocked_boss_month.set(1);
    }

    pub fn apply_room(&self, data: ClassroomView) {
        self.room_name.set(data.name);
        self.teacher_paced.set(data.teacher_paced);
        self.unlocked_boss_month.set(data.unlocked_boss_month);
        self.boss_headline_paused.set(data.boss_headline_paused);
        self.resets_locked.set(data.resets_locked);
        self.room_members.set(data.members);
        self.room_reflections.set(data.reflections);
    }

    pub fn refresh_room(&self) {
        let ctx = *self;
        let code = self.identity.get_untracked().class_code;
        if code.is_empty() {
            self.clear_room();
            return;
        }
        spawn_local(async move {
            match ctx.get::<ClassroomView>(&format!("/api/rooms/{code}")).await {
                Ok(v) => ctx.apply_room(v),
                Err(e) if e.status == 403 || e.status == 404 => {
                    ctx.identity.update(|i| {
                        i.class_code.clear();
                        i.teacher_key.clear();
                    });
                    ctx.clear_room();
                    ctx.show_toast(format!("Class {code} isn't available. Join with a new code."));
                }
                Err(e) => {
                    ctx.handle_unknown_player(&e);
                }
            }
        });
    }

    pub async fn join_room(&self, code: String, nickname: String, grade: String) -> Result<(), String> {
        self.ensure_player().await;
        let url = format!("/api/rooms/{code}/join");
        let body = serde_json::json!({ "nickname": nickname, "grade": grade });
        let view = self.post::<ClassroomView>(&url, &body).await.map_err(|e| e.message)?;
        self.identity.update(|i| {
            if i.class_code != code {
                i.teacher_key.clear();
            }
            i.class_code = code;
            i.nickname = nickname;
        });
        self.apply_room(view);
        Ok(())
    }

    /// Creates a class. Returns (code, teacher key).
    pub async fn create_room(&self, name: String) -> Result<(String, String), String> {
        let r = self
            .post::<CreateRoomResponse>("/api/rooms", &serde_json::json!({ "name": name }))
            .await
            .map_err(|e| e.message)?;
        self.identity.update(|i| {
            i.class_code = r.code.clone();
            i.teacher_key = r.teacher_key.clone();
        });
        self.apply_room(r.room);
        Ok((r.code, r.teacher_key))
    }

    /// Lets a teacher open their class on another device.
    pub async fn unlock_teacher(&self, code: String, key: String) -> Result<(), String> {
        let resp = Request::get(&format!("/api/rooms/{code}"))
            .header("X-Teacher-Key", &key)
            .send()
            .await;
        let view = read::<ClassroomView>(resp).await.map_err(|e| e.message)?;
        if !view.is_teacher {
            return Err("That teacher key doesn't match this class.".into());
        }
        self.identity.update(|i| {
            i.class_code = code;
            i.teacher_key = key;
        });
        self.apply_room(view);
        Ok(())
    }

    /// Restores a student's server-side portfolio & class on a new device using
    /// their Transfer Code (player token).
    pub async fn restore_transfer_code(&self, raw_token: String) -> Result<(), String> {
        let token = raw_token.trim().to_lowercase();
        if token.len() < 16 {
            return Err("Enter your full Transfer Code from your other device.".into());
        }
        let resp = Request::get("/api/me")
            .header("Authorization", &format!("Bearer {token}"))
            .send()
            .await;
        let profile = read::<PlayerProfile>(resp)
            .await
            .map_err(|_| "That Transfer Code wasn't recognized. Double-check it.".to_string())?;
        self.identity.update(|i| {
            i.token = token;
            i.teacher_key.clear();
            if let Some(n) = profile.nickname {
                i.nickname = n;
            }
            i.class_code = profile.class_code.unwrap_or_default();
        });
        self.game_meta.update(|m| m.grade = profile.grade);
        self.refresh_portfolio();
        self.refresh_room();
        Ok(())
    }

    pub fn post_reflection(&self, symbol: String, side: String, tag: String, note: String) {
        let ctx = *self;
        let code = self.identity.get_untracked().class_code;
        if code.is_empty() {
            return;
        }
        spawn_local(async move {
            let url = format!("/api/rooms/{code}/reflections");
            let body = serde_json::json!({ "symbol": symbol, "side": side, "tag": tag, "note": note });
            let ok = match ctx.authed(Request::post(&url)).json(&body) {
                Ok(req) => req.send().await.map(|r| r.ok()).unwrap_or(false),
                Err(_) => false,
            };
            if ok {
                ctx.show_toast("Your reflection was sent to your teacher to approve.");
            }
        });
    }

    pub fn moderate_reflection(&self, id: String, action: &'static str) {
        let ctx = *self;
        let code = self.identity.get_untracked().class_code;
        spawn_local(async move {
            let url = format!("/api/rooms/{code}/reflections/{id}/{action}");
            match ctx.post::<ClassroomView>(&url, &serde_json::json!({})).await {
                Ok(v) => ctx.apply_room(v),
                Err(e) => ctx.show_toast(e.message),
            }
        });
    }

    pub fn remove_member(&self, nickname: String) {
        let ctx = *self;
        let code = self.identity.get_untracked().class_code;
        spawn_local(async move {
            let url = format!("/api/rooms/{code}/members/{nickname}/remove");
            match ctx.post::<ClassroomView>(&url, &serde_json::json!({})).await {
                Ok(v) => {
                    ctx.apply_room(v);
                    ctx.show_toast(format!("Removed {nickname} from class {code}."));
                }
                Err(e) => ctx.show_toast(e.message),
            }
        });
    }

    pub fn update_resets_locked(&self, locked: bool) {
        let ctx = *self;
        let code = self.identity.get_untracked().class_code;
        let payload = serde_json::json!({ "resetsLocked": locked });
        spawn_local(async move {
            match ctx.post::<ClassroomView>(&format!("/api/rooms/{code}/pacing"), &payload).await {
                Ok(data) => {
                    let msg = if data.resets_locked {
                        "Portfolio resets locked for this class."
                    } else {
                        "Portfolio resets unlocked for this class."
                    };
                    ctx.apply_room(data);
                    ctx.show_toast(msg);
                }
                Err(e) => ctx.show_toast(e.message),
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
            "teacherPaced": teacher_paced,
            "unlockedBossMonth": unlocked_boss_month,
            "bossHeadlinePaused": boss_headline_paused,
        });
        spawn_local(async move {
            match ctx.post::<ClassroomView>(&format!("/api/rooms/{code}/pacing"), &payload).await {
                Ok(data) => {
                    let msg = if data.teacher_paced {
                        format!(
                            "Live Class Pacing active · Month {}{}",
                            data.unlocked_boss_month,
                            if data.boss_headline_paused { " (Paused)" } else { "" }
                        )
                    } else {
                        "Classroom Boss Game set to Self-Paced Mode.".into()
                    };
                    ctx.apply_room(data);
                    ctx.show_toast(msg);
                }
                Err(e) => ctx.show_toast(e.message),
            }
        });
    }
}
