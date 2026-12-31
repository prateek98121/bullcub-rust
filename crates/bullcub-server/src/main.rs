mod store;

use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use bullcub_core::{
    asset_universe, bars_for_range, cancel_order, class_code_from_bytes, compute_portfolio_metrics,
    get_or_create_asset_def, place_order, quote_at_tick, sanitize_six_char, settle_open_orders,
    ChartRange, ClassroomMember, ClassroomView, Market, OhlcvBar, OrderSide, OrderStatus,
    OrderType, PlaceOrderInput, PortfolioView, Quote, SimState, StudentReflection,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use store::{
    new_token, Db, Player, Room, Store, MAX_MEMBERS_PER_ROOM, MAX_PLAYERS,
    MAX_REFLECTIONS_PER_ROOM, MAX_ROOMS,
};
use tower_http::compression::CompressionLayer;
use tower_http::services::{ServeDir, ServeFile};

type AppState = Arc<Store>;

// ---------------------------------------------------------------------------
// Errors & auth helpers
// ---------------------------------------------------------------------------

struct ApiError(StatusCode, String);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(serde_json::json!({ "error": self.1 }))).into_response()
    }
}

fn err(code: StatusCode, msg: impl Into<String>) -> ApiError {
    ApiError(code, msg.into())
}

type ApiResult<T> = Result<Json<T>, ApiError>;

fn bearer(headers: &HeaderMap) -> Option<&str> {
    headers
        .get("authorization")?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
        .map(str::trim)
}

fn teacher_key(headers: &HeaderMap) -> Option<&str> {
    headers.get("x-teacher-key")?.to_str().ok().map(str::trim)
}

fn player_token(headers: &HeaderMap, db: &Db) -> Result<String, ApiError> {
    match bearer(headers) {
        Some(t) if db.players.contains_key(t) => Ok(t.to_string()),
        _ => Err(err(StatusCode::UNAUTHORIZED, "Unknown player. Reload the page.")),
    }
}

fn room_code(raw: &str) -> String {
    sanitize_six_char(raw)
}

fn now_iso() -> String {
    Utc::now().to_rfc3339()
}

fn now_tick(market: &Market) -> i64 {
    market.current_tick(Utc::now().timestamp_millis())
}

fn quotes_for<'a>(market: &Market, symbols: impl Iterator<Item = &'a String>, tick: i64) -> BTreeMap<String, Quote> {
    symbols
        .map(|s| (s.clone(), quote_at_tick(market, s, tick)))
        .collect()
}

/// Fills any open limit orders that the market has reached; returns `true` if any changed.
fn settle(db: &mut Db, token: &str, tick: i64) -> bool {
    let market = db.market();
    let Some(p) = db.players.get_mut(token) else {
        return false;
    };
    let before = p.sim.orders.iter().filter(|o| o.status == OrderStatus::Open).count();
    if before == 0 {
        return false;
    }
    p.sim = settle_open_orders(&p.sim, &market, tick);
    let after = p.sim.orders.iter().filter(|o| o.status == OrderStatus::Open).count();
    before != after
}

fn portfolio_view(db: &Db, token: &str, tick: i64) -> PortfolioView {
    let sim = db.players[token].sim.clone();
    let quotes = quotes_for(&db.market(), sim.positions.keys(), tick);
    PortfolioView {
        metrics: compute_portfolio_metrics(&sim, &quotes),
        sim,
    }
}

// ---------------------------------------------------------------------------
// Market
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
struct QuotesQuery {
    symbols: Option<String>,
}

#[derive(Serialize)]
struct QuotesResponse {
    quotes: BTreeMap<String, Quote>,
}

async fn api_quotes(State(st): State<AppState>, Query(q): Query<QuotesQuery>) -> Json<QuotesResponse> {
    let symbols: Vec<String> = match q.symbols {
        Some(s) if !s.trim().is_empty() => s
            .split(',')
            .map(|x| x.trim().to_uppercase())
            .filter(|x| !x.is_empty())
            .take(60)
            .collect(),
        _ => asset_universe().into_iter().map(|a| a.symbol).collect(),
    };
    let market = st.lock().market();
    let quotes = quotes_for(&market, symbols.iter(), now_tick(&market))
        .into_values()
        .map(|q| (q.symbol.clone(), q))
        .collect();
    Json(QuotesResponse { quotes })
}

#[derive(Deserialize)]
struct BarsQuery {
    symbol: Option<String>,
    range: Option<String>,
}

#[derive(Serialize)]
struct BarsResponse {
    symbol: String,
    range: String,
    bars: Vec<OhlcvBar>,
}

async fn api_bars(State(st): State<AppState>, Query(q): Query<BarsQuery>) -> Json<BarsResponse> {
    let raw_sym = q.symbol.unwrap_or_else(|| "SPY".into());
    let sym = get_or_create_asset_def(&raw_sym).symbol;
    let range = ChartRange::from_str_lossy(&q.range.unwrap_or_else(|| "1M".into()));
    let market = st.lock().market();
    Json(BarsResponse {
        bars: bars_for_range(&market, &sym, range, Utc::now().timestamp_millis()),
        symbol: sym,
        range: range.as_str().to_string(),
    })
}

async fn api_health() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok", "timestamp": now_iso() }))
}

// ---------------------------------------------------------------------------
// Players & portfolios
// ---------------------------------------------------------------------------

#[derive(Serialize)]
struct NewPlayer {
    token: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PlayerProfile {
    nickname: Option<String>,
    grade: String,
    class_code: Option<String>,
}

async fn api_new_player(State(st): State<AppState>) -> ApiResult<NewPlayer> {
    let mut db = st.lock();
    if db.players.len() >= MAX_PLAYERS {
        return Err(err(StatusCode::SERVICE_UNAVAILABLE, "BullCub is full right now. Try later."));
    }
    let token = new_token();
    db.players.insert(
        token.clone(),
        Player {
            sim: SimState::default(),
            nickname: None,
            grade: "7th".into(),
            room: None,
            reset_count: 0,
            last_active: now_iso(),
        },
    );
    st.mark_dirty();
    Ok(Json(NewPlayer { token }))
}

async fn api_me(State(st): State<AppState>, headers: HeaderMap) -> ApiResult<PlayerProfile> {
    let db = st.lock();
    let token = player_token(&headers, &db)?;
    let p = &db.players[&token];
    Ok(Json(PlayerProfile {
        nickname: p.nickname.clone(),
        grade: p.grade.clone(),
        class_code: p.room.clone(),
    }))
}

async fn api_portfolio(State(st): State<AppState>, headers: HeaderMap) -> ApiResult<PortfolioView> {
    let mut db = st.lock();
    let token = player_token(&headers, &db)?;
    let tick = now_tick(&db.market());
    if settle(&mut db, &token, tick) {
        st.mark_dirty();
    }
    Ok(Json(portfolio_view(&db, &token, tick)))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OrderBody {
    symbol: String,
    side: OrderSide,
    order_type: OrderType,
    mc_amount: f64,
    limit_price: Option<f64>,
    #[serde(default)]
    thesis_tag: String,
    #[serde(default)]
    thesis_note: String,
}

#[derive(Serialize)]
struct OrderResponse {
    portfolio: PortfolioView,
    order: bullcub_core::Order,
}

async fn api_place_order(
    State(st): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<OrderBody>,
) -> ApiResult<OrderResponse> {
    let mut db = st.lock();
    let token = player_token(&headers, &db)?;
    let tick = now_tick(&db.market());
    settle(&mut db, &token, tick);
    let quote = quote_at_tick(&db.market(), &body.symbol, tick);
    let input = PlaceOrderInput {
        symbol: body.symbol,
        side: body.side,
        order_type: body.order_type,
        mc_amount: body.mc_amount,
        limit_price: body.limit_price,
        thesis_tag: body.thesis_tag,
        thesis_note: body.thesis_note,
    };
    let player = db.players.get_mut(&token).expect("checked above");
    let (next, order) = place_order(&player.sim, input, &quote, &now_iso())
        .map_err(|e| err(StatusCode::BAD_REQUEST, e))?;
    player.sim = next;
    player.last_active = now_iso();
    st.mark_dirty();
    Ok(Json(OrderResponse {
        portfolio: portfolio_view(&db, &token, tick),
        order,
    }))
}

async fn api_cancel_order(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(order_id): Path<String>,
) -> ApiResult<PortfolioView> {
    let mut db = st.lock();
    let token = player_token(&headers, &db)?;
    let tick = now_tick(&db.market());
    settle(&mut db, &token, tick);
    let player = db.players.get_mut(&token).expect("checked above");
    player.sim = cancel_order(&player.sim, &order_id);
    st.mark_dirty();
    Ok(Json(portfolio_view(&db, &token, tick)))
}

async fn api_reset_portfolio(State(st): State<AppState>, headers: HeaderMap) -> ApiResult<PortfolioView> {
    let mut db = st.lock();
    let token = player_token(&headers, &db)?;
    if let Some(code) = db.players[&token].room.as_deref() {
        if db.rooms.get(code).is_some_and(|r| r.resets_locked) {
            return Err(err(
                StatusCode::FORBIDDEN,
                "Your teacher locked portfolio resets for this class.",
            ));
        }
    }
    let player = db.players.get_mut(&token).expect("checked above");
    player.sim = SimState::default();
    player.reset_count = player.reset_count.saturating_add(1);
    player.last_active = now_iso();
    st.mark_dirty();
    Ok(Json(portfolio_view(&db, &token, now_tick(&db.market()))))
}

// ---------------------------------------------------------------------------
// Classrooms
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
struct CreateRoomBody {
    #[serde(default)]
    name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CreateRoomResponse {
    code: String,
    teacher_key: String,
    room: ClassroomView,
}

async fn api_create_room(
    State(st): State<AppState>,
    Json(body): Json<CreateRoomBody>,
) -> ApiResult<CreateRoomResponse> {
    let mut db = st.lock();
    if db.rooms.len() >= MAX_ROOMS {
        return Err(err(StatusCode::SERVICE_UNAVAILABLE, "No more classes can be created right now."));
    }
    let code = loop {
        let c = class_code_from_bytes(rand::random());
        if !db.rooms.contains_key(&c) {
            break c;
        }
    };
    let name: String = body.name.trim().chars().take(48).collect();
    let room = Room {
        name: if name.is_empty() { format!("Class {code}") } else { name },
        code: code.clone(),
        teacher_key: new_token(),
        created_at: now_iso(),
        teacher_paced: false,
        unlocked_boss_month: 1,
        boss_headline_paused: false,
        resets_locked: false,
        members: BTreeMap::new(),
        reflections: Vec::new(),
    };
    let teacher_key = room.teacher_key.clone();
    db.rooms.insert(code.clone(), room);
    st.mark_dirty();
    let (view, _) = room_view(&mut db, &code, true);
    Ok(Json(CreateRoomResponse { code, teacher_key, room: view }))
}

fn room_view(db: &mut Db, code: &str, is_teacher: bool) -> (ClassroomView, bool) {
    let tick = now_tick(&db.market());
    let tokens: Vec<(String, String)> = db.rooms[code]
        .members
        .iter()
        .map(|(n, t)| (n.clone(), t.clone()))
        .collect();
    let mut members = Vec::new();
    let mut settled_any = false;
    for (nickname, token) in tokens {
        if settle(db, &token, tick) {
            settled_any = true;
        }
        let Some(p) = db.players.get(&token) else { continue };
        let quotes = quotes_for(&db.market(), p.sim.positions.keys(), tick);
        let m = compute_portfolio_metrics(&p.sim, &quotes);
        members.push(ClassroomMember {
            nickname,
            grade: p.grade.clone(),
            equity: m.equity,
            return_pct: m.total_return_pct,
            calm_score: m.calm_score,
            positions: m.unique_positions,
            filled_trades: p.sim.orders.iter().filter(|o| o.status == OrderStatus::Filled).count(),
            reset_count: p.reset_count,
            last_active: p.last_active.clone(),
        });
    }
    members.sort_by(|a, b| b.equity.total_cmp(&a.equity));
    let room = &db.rooms[code];
    (
        ClassroomView {
            code: room.code.clone(),
            name: room.name.clone(),
            teacher_paced: room.teacher_paced,
            unlocked_boss_month: room.unlocked_boss_month,
            boss_headline_paused: room.boss_headline_paused,
            resets_locked: room.resets_locked,
            members,
            reflections: room
                .reflections
                .iter()
                .filter(|r| is_teacher || r.approved)
                .cloned()
                .collect(),
            is_teacher,
        },
        settled_any,
    )
}

/// Who is asking about `code`: its teacher, one of its students, or nobody.
fn room_access(db: &Db, code: &str, headers: &HeaderMap) -> Result<(bool, Option<String>), ApiError> {
    let room = db
        .rooms
        .get(code)
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "No class with that code."))?;
    if teacher_key(headers) == Some(room.teacher_key.as_str()) {
        return Ok((true, None));
    }
    if let Some(t) = bearer(headers) {
        if room.members.values().any(|m| m == t) {
            return Ok((false, Some(t.to_string())));
        }
    }
    Err(err(StatusCode::FORBIDDEN, "Join this class first."))
}

fn require_teacher(db: &Db, code: &str, headers: &HeaderMap) -> Result<(), ApiError> {
    match room_access(db, code, headers) {
        Ok((true, _)) => Ok(()),
        Ok(_) => Err(err(StatusCode::FORBIDDEN, "Only the teacher can do that.")),
        Err(ApiError(StatusCode::FORBIDDEN, _)) => Err(err(StatusCode::FORBIDDEN, "Only the teacher can do that.")),
        Err(e) => Err(e),
    }
}

async fn api_get_room(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(code): Path<String>,
) -> ApiResult<ClassroomView> {
    let mut db = st.lock();
    let code = room_code(&code);
    let (is_teacher, _) = room_access(&db, &code, &headers)?;
    let (view, settled_any) = room_view(&mut db, &code, is_teacher);
    if settled_any {
        st.mark_dirty();
    }
    Ok(Json(view))
}

#[derive(Deserialize)]
struct JoinBody {
    nickname: String,
    #[serde(default)]
    grade: String,
}

async fn api_join_room(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(code): Path<String>,
    Json(body): Json<JoinBody>,
) -> ApiResult<ClassroomView> {
    let mut db = st.lock();
    let token = player_token(&headers, &db)?;
    let code = room_code(&code);
    let room = db
        .rooms
        .get(&code)
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "No class with that code. Check with your teacher."))?;
    let nickname = sanitize_six_char(&body.nickname);
    if nickname.len() < 3 {
        return Err(err(StatusCode::BAD_REQUEST, "Nicknames need 3 to 6 letters or numbers."));
    }
    match room.members.get(&nickname) {
        Some(t) if *t != token => {
            return Err(err(StatusCode::CONFLICT, "That nickname is taken in this class. Pick another."))
        }
        Some(_) => {}
        None if room.members.len() >= MAX_MEMBERS_PER_ROOM => {
            return Err(err(StatusCode::CONFLICT, "This class is full."))
        }
        None => {}
    }
    let grade = match body.grade.as_str() {
        g @ ("6th" | "7th" | "8th") => g.to_string(),
        _ => "7th".to_string(),
    };

    // Leave any previous class, or a previous nickname in this one.
    let old_room = db.players[&token].room.clone();
    if let Some(old) = old_room {
        if let Some(r) = db.rooms.get_mut(&old) {
            r.members.retain(|_, t| *t != token);
        }
    }
    db.rooms
        .get_mut(&code)
        .expect("checked above")
        .members
        .insert(nickname.clone(), token.clone());
    let p = db.players.get_mut(&token).expect("checked above");
    p.nickname = Some(nickname);
    p.grade = grade;
    p.room = Some(code.clone());
    p.last_active = now_iso();
    st.mark_dirty();
    let (view, _) = room_view(&mut db, &code, false);
    Ok(Json(view))
}

#[derive(Deserialize)]
struct ReflectionBody {
    symbol: String,
    side: String,
    tag: String,
    note: String,
}

async fn api_post_reflection(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(code): Path<String>,
    Json(body): Json<ReflectionBody>,
) -> Result<StatusCode, ApiError> {
    let mut db = st.lock();
    let code = room_code(&code);
    let (_, token) = room_access(&db, &code, &headers)?;
    let token = token.ok_or_else(|| err(StatusCode::FORBIDDEN, "Only students post reflections."))?;
    let note: String = body.note.trim().chars().take(280).collect();
    if note.chars().count() < 2 {
        return Err(err(StatusCode::BAD_REQUEST, "Write a little more."));
    }
    let player = &db.players[&token];
    let entry = StudentReflection {
        id: format!("ref-{}", new_token()),
        nickname: player.nickname.clone().unwrap_or_default(),
        grade: player.grade.clone(),
        symbol: body
            .symbol
            .to_uppercase()
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-')
            .take(10)
            .collect(),
        side: if body.side.eq_ignore_ascii_case("SELL") { "SELL" } else { "BUY" }.into(),
        tag: body.tag.trim().chars().take(40).collect(),
        note,
        created_at: now_iso(),
        approved: false,
    };
    let room = db.rooms.get_mut(&code).expect("checked above");
    room.reflections.insert(0, entry);
    room.reflections.truncate(MAX_REFLECTIONS_PER_ROOM);
    st.mark_dirty();
    Ok(StatusCode::ACCEPTED)
}

async fn api_moderate_reflection(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path((code, id, action)): Path<(String, String, String)>,
) -> ApiResult<ClassroomView> {
    let mut db = st.lock();
    let code = room_code(&code);
    require_teacher(&db, &code, &headers)?;
    let room = db.rooms.get_mut(&code).expect("checked above");
    match action.as_str() {
        "approve" => room.reflections.iter_mut().filter(|r| r.id == id).for_each(|r| r.approved = true),
        "delete" => room.reflections.retain(|r| r.id != id),
        _ => return Err(err(StatusCode::NOT_FOUND, "Unknown action.")),
    }
    st.mark_dirty();
    let (view, _) = room_view(&mut db, &code, true);
    Ok(Json(view))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PacingBody {
    teacher_paced: Option<bool>,
    unlocked_boss_month: Option<u32>,
    boss_headline_paused: Option<bool>,
    resets_locked: Option<bool>,
}

async fn api_pacing(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(code): Path<String>,
    Json(body): Json<PacingBody>,
) -> ApiResult<ClassroomView> {
    let mut db = st.lock();
    let code = room_code(&code);
    require_teacher(&db, &code, &headers)?;
    let room = db.rooms.get_mut(&code).expect("checked above");
    if let Some(v) = body.teacher_paced {
        room.teacher_paced = v;
    }
    if let Some(m) = body.unlocked_boss_month {
        room.unlocked_boss_month = m.clamp(1, 10);
    }
    if let Some(p) = body.boss_headline_paused {
        room.boss_headline_paused = p;
    }
    if let Some(locked) = body.resets_locked {
        room.resets_locked = locked;
    }
    st.mark_dirty();
    let (view, _) = room_view(&mut db, &code, true);
    Ok(Json(view))
}

/// Lets a teacher remove a student from the class (e.g. to free a nickname
/// after a shared Chromebook was wiped).
async fn api_remove_member(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path((code, raw_nick)): Path<(String, String)>,
) -> ApiResult<ClassroomView> {
    let mut db = st.lock();
    let code = room_code(&code);
    require_teacher(&db, &code, &headers)?;
    let nick = sanitize_six_char(&raw_nick);
    let removed_token = db
        .rooms
        .get_mut(&code)
        .expect("checked above")
        .members
        .remove(&nick);
    if let Some(token) = removed_token {
        if let Some(p) = db.players.get_mut(&token) {
            if p.room.as_deref() == Some(code.as_str()) {
                p.room = None;
            }
        }
        st.mark_dirty();
    }
    let (view, _) = room_view(&mut db, &code, true);
    Ok(Json(view))
}

// ---------------------------------------------------------------------------
// App
// ---------------------------------------------------------------------------

fn api_router(state: AppState) -> Router {
    Router::new()
        .route("/api/health", get(api_health))
        .route("/api/market/quotes", get(api_quotes))
        .route("/api/market/bars", get(api_bars))
        .route("/api/player", post(api_new_player))
        .route("/api/me", get(api_me))
        .route("/api/portfolio", get(api_portfolio))
        .route("/api/portfolio/reset", post(api_reset_portfolio))
        .route("/api/orders", post(api_place_order))
        .route("/api/orders/{id}/cancel", post(api_cancel_order))
        .route("/api/rooms", post(api_create_room))
        .route("/api/rooms/{code}", get(api_get_room))
        .route("/api/rooms/{code}/join", post(api_join_room))
        .route("/api/rooms/{code}/pacing", post(api_pacing))
        .route("/api/rooms/{code}/members/{nickname}/remove", post(api_remove_member))
        .route("/api/rooms/{code}/reflections", post(api_post_reflection))
        .route("/api/rooms/{code}/reflections/{id}/{action}", post(api_moderate_reflection))
        .with_state(state)
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            sig.recv().await;
        } else {
            std::future::pending::<()>().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "bullcub_server=info,tower_http=info".into()),
        )
        .init();

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3000);
    let root = PathBuf::from(std::env::var("BULLCUB_ROOT").unwrap_or_else(|_| ".".to_string()));
    let dist_dir = root.join("dist");
    let static_dir = root.join("static");

    let store = match Store::open(root.join(".data/bullcub.json")) {
        Ok(s) => Arc::new(s),
        Err(e) => {
            eprintln!("Could not open BullCub data: {e}");
            std::process::exit(1);
        }
    };

    // Write changes to disk every 2 seconds.
    let flusher = store.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(std::time::Duration::from_secs(2));
        loop {
            tick.tick().await;
            let s = flusher.clone();
            if let Ok(Err(e)) = tokio::task::spawn_blocking(move || s.flush()).await {
                tracing::error!("saving data failed: {e}");
            }
        }
    });

    let spa_service = ServeDir::new(&dist_dir)
        .append_index_html_on_directories(true)
        .fallback(ServeFile::new(dist_dir.join("index.html")));

    let app = api_router(store.clone())
        .nest_service("/art", ServeDir::new(static_dir.join("art")))
        .route_service("/bullcub-icon.svg", ServeFile::new(static_dir.join("bullcub-icon.svg")))
        .route_service(
            "/manifest.webmanifest",
            ServeFile::new(static_dir.join("manifest.webmanifest")),
        )
        .route_service("/sw.js", ServeFile::new(static_dir.join("sw.js")))
        .fallback_service(spa_service)
        .layer(CompressionLayer::new());

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("BullCub listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr).await.expect("bind port");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("server error");
    if let Err(e) = store.flush() {
        eprintln!("final save failed: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    fn app() -> Router {
        api_router(Arc::new(Store::in_memory(7)))
    }

    async fn call(
        app: &Router,
        method: &str,
        uri: &str,
        auth: Option<&str>,
        teacher: Option<&str>,
        body: Option<serde_json::Value>,
    ) -> (StatusCode, serde_json::Value) {
        let mut req = Request::builder().method(method).uri(uri);
        if let Some(t) = auth {
            req = req.header("authorization", format!("Bearer {t}"));
        }
        if let Some(k) = teacher {
            req = req.header("x-teacher-key", k);
        }
        let req = match body {
            Some(b) => req
                .header("content-type", "application/json")
                .body(Body::from(b.to_string()))
                .unwrap(),
            None => req.body(Body::empty()).unwrap(),
        };
        let res = app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let json = serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null);
        (status, json)
    }

    async fn new_player(app: &Router) -> String {
        let (s, v) = call(app, "POST", "/api/player", None, None, None).await;
        assert_eq!(s, StatusCode::OK);
        v["token"].as_str().unwrap().to_string()
    }

    async fn new_room(app: &Router) -> (String, String) {
        let (s, v) = call(app, "POST", "/api/rooms", None, None, Some(serde_json::json!({"name": "Period 3"}))).await;
        assert_eq!(s, StatusCode::OK);
        (v["code"].as_str().unwrap().into(), v["teacherKey"].as_str().unwrap().into())
    }

    async fn join(app: &Router, code: &str, token: &str, nick: &str) -> StatusCode {
        call(app, "POST", &format!("/api/rooms/{code}/join"), Some(token), None,
             Some(serde_json::json!({"nickname": nick, "grade": "7th"}))).await.0
    }

    #[tokio::test]
    async fn unknown_room_is_404_and_is_not_created() {
        let app = app();
        let t = new_player(&app).await;
        let (s, _) = call(&app, "GET", "/api/rooms/GROW42", Some(&t), None, None).await;
        assert_eq!(s, StatusCode::NOT_FOUND);
        assert_eq!(join(&app, "GROW42", &t, "OWL482").await, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn new_market_opens_at_base_prices() {
        let app = app();
        let (_, v) = call(&app, "GET", "/api/market/quotes?symbols=SPY", None, None, None).await;
        let p = v["quotes"]["SPY"]["price"].as_f64().unwrap();
        assert!((p / 598.40 - 1.0).abs() < 0.02, "SPY opened at {p}");
    }

    #[tokio::test]
    async fn room_codes_are_random_six_chars() {
        let app = app();
        let (a, _) = new_room(&app).await;
        let (b, _) = new_room(&app).await;
        assert_eq!(a.len(), 6);
        assert_ne!(a, b);
    }

    #[tokio::test]
    async fn leaderboard_uses_server_portfolio_not_client_numbers() {
        let app = app();
        let (code, _) = new_room(&app).await;
        let t = new_player(&app).await;
        assert_eq!(join(&app, &code, &t, "OWL482").await, StatusCode::OK);
        let (s, _) = call(&app, "POST", "/api/orders", Some(&t), None, Some(serde_json::json!({
            "symbol": "SPY", "side": "BUY", "orderType": "MARKET", "mcAmount": 5000.0,
            // Extra fields a cheater might add are ignored.
            "equity": 99999999.0
        }))).await;
        assert_eq!(s, StatusCode::OK);
        let (_, room) = call(&app, "GET", &format!("/api/rooms/{code}"), Some(&t), None, None).await;
        let eq = room["members"][0]["equity"].as_f64().unwrap();
        assert!(eq > 9_000.0 && eq < 11_000.0, "equity {eq}");
        assert_eq!(room["members"][0]["filledTrades"], 1);
    }

    #[tokio::test]
    async fn nickname_cannot_be_hijacked() {
        let app = app();
        let (code, _) = new_room(&app).await;
        let a = new_player(&app).await;
        let b = new_player(&app).await;
        assert_eq!(join(&app, &code, &a, "OWL482").await, StatusCode::OK);
        assert_eq!(join(&app, &code, &b, "OWL482").await, StatusCode::CONFLICT);
        // The owner can rejoin with the same nickname.
        assert_eq!(join(&app, &code, &a, "OWL482").await, StatusCode::OK);
    }

    #[tokio::test]
    async fn only_teacher_can_change_pacing() {
        let app = app();
        let (code, key) = new_room(&app).await;
        let t = new_player(&app).await;
        join(&app, &code, &t, "SKY209").await;
        let body = serde_json::json!({"teacherPaced": true, "unlockedBossMonth": 4});
        let (s, _) = call(&app, "POST", &format!("/api/rooms/{code}/pacing"), Some(&t), None, Some(body.clone())).await;
        assert_eq!(s, StatusCode::FORBIDDEN);
        let (s, _) = call(&app, "POST", &format!("/api/rooms/{code}/pacing"), None, Some("wrong"), Some(body.clone())).await;
        assert_eq!(s, StatusCode::FORBIDDEN);
        let (s, v) = call(&app, "POST", &format!("/api/rooms/{code}/pacing"), None, Some(&key), Some(body)).await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(v["unlockedBossMonth"], 4);
    }

    #[tokio::test]
    async fn outsiders_cannot_read_a_room() {
        let app = app();
        let (code, _) = new_room(&app).await;
        let t = new_player(&app).await;
        let (s, _) = call(&app, "GET", &format!("/api/rooms/{code}"), Some(&t), None, None).await;
        assert_eq!(s, StatusCode::FORBIDDEN);
        let (s, _) = call(&app, "GET", &format!("/api/rooms/{code}"), None, None, None).await;
        assert_eq!(s, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn reflections_wait_for_teacher_approval() {
        let app = app();
        let (code, key) = new_room(&app).await;
        let t = new_player(&app).await;
        join(&app, &code, &t, "ZAP714").await;
        let (s, _) = call(&app, "POST", &format!("/api/rooms/{code}/reflections"), Some(&t), None,
            Some(serde_json::json!({"symbol":"SPY","side":"BUY","tag":"Index Basket","note":"500 companies"}))).await;
        assert_eq!(s, StatusCode::ACCEPTED);

        let (_, student_view) = call(&app, "GET", &format!("/api/rooms/{code}"), Some(&t), None, None).await;
        assert_eq!(student_view["reflections"].as_array().unwrap().len(), 0);

        let (_, teacher_view) = call(&app, "GET", &format!("/api/rooms/{code}"), None, Some(&key), None).await;
        let id = teacher_view["reflections"][0]["id"].as_str().unwrap().to_string();
        assert_eq!(teacher_view["reflections"][0]["approved"], false);

        let (s, _) = call(&app, "POST", &format!("/api/rooms/{code}/reflections/{id}/approve"), Some(&t), None, None).await;
        assert_eq!(s, StatusCode::FORBIDDEN, "students cannot approve");
        let (s, _) = call(&app, "POST", &format!("/api/rooms/{code}/reflections/{id}/approve"), None, Some(&key), None).await;
        assert_eq!(s, StatusCode::OK);
        let (_, student_view) = call(&app, "GET", &format!("/api/rooms/{code}"), Some(&t), None, None).await;
        assert_eq!(student_view["reflections"][0]["note"], "500 companies");
    }

    #[tokio::test]
    async fn class_has_no_fake_players() {
        let app = app();
        let (code, key) = new_room(&app).await;
        let (_, v) = call(&app, "GET", &format!("/api/rooms/{code}"), None, Some(&key), None).await;
        assert_eq!(v["members"].as_array().unwrap().len(), 0);
        assert_eq!(v["reflections"].as_array().unwrap().len(), 0);
    }

    #[tokio::test]
    async fn bad_orders_are_rejected_with_a_message() {
        let app = app();
        let t = new_player(&app).await;
        let (s, v) = call(&app, "POST", "/api/orders", Some(&t), None, Some(serde_json::json!({
            "symbol": "SPY", "side": "BUY", "orderType": "MARKET", "mcAmount": 50000.0
        }))).await;
        assert_eq!(s, StatusCode::BAD_REQUEST);
        assert!(v["error"].as_str().unwrap().contains("Not enough"));
        let (s, _) = call(&app, "POST", "/api/orders", None, None, Some(serde_json::json!({
            "symbol": "SPY", "side": "BUY", "orderType": "MARKET", "mcAmount": 50.0
        }))).await;
        assert_eq!(s, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn class_size_is_capped() {
        let app = app();
        let (code, _) = new_room(&app).await;
        for i in 0..MAX_MEMBERS_PER_ROOM {
            let t = new_player(&app).await;
            assert_eq!(join(&app, &code, &t, &format!("K{i:03}")).await, StatusCode::OK);
        }
        let t = new_player(&app).await;
        assert_eq!(join(&app, &code, &t, "LATE1").await, StatusCode::CONFLICT);
    }

    #[test]
    fn store_round_trips_through_disk() {
        let dir = std::env::temp_dir().join(format!("bullcub-test-{}", new_token()));
        let path = dir.join("bullcub.json");
        let seed = {
            let s = Store::open(path.clone()).unwrap();
            let mut db = s.lock();
            db.players.insert("tok".into(), Player {
                sim: SimState::default(),
                nickname: Some("OWL482".into()),
                grade: "6th".into(),
                room: None,
                reset_count: 0,
                last_active: now_iso(),
            });
            let seed = (db.market_seed, db.market_epoch_ms);
            drop(db);
            s.mark_dirty();
            s.flush().unwrap();
            seed
        };
        let s = Store::open(path).unwrap();
        let db = s.lock();
        assert_eq!((db.market_seed, db.market_epoch_ms), seed, "market must survive restarts");
        assert_eq!(db.players["tok"].grade, "6th");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[tokio::test]
    async fn teacher_can_lock_resets_and_track_reset_count() {
        let app = app();
        let (code, key) = new_room(&app).await;
        let t = new_player(&app).await;
        assert_eq!(join(&app, &code, &t, "OWL482").await, StatusCode::OK);

        // Reset works before lock and increments resetCount.
        let (s, _) = call(&app, "POST", "/api/portfolio/reset", Some(&t), None, None).await;
        assert_eq!(s, StatusCode::OK);
        let (_, room) = call(&app, "GET", &format!("/api/rooms/{code}"), Some(&t), None, None).await;
        assert_eq!(room["members"][0]["resetCount"], 1);
        assert_eq!(room["resetsLocked"], false);

        // Teacher locks resets.
        let (s, room) = call(
            &app,
            "POST",
            &format!("/api/rooms/{code}/pacing"),
            None,
            Some(&key),
            Some(serde_json::json!({"resetsLocked": true})),
        )
        .await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(room["resetsLocked"], true);

        // Student reset is now blocked.
        let (s, v) = call(&app, "POST", "/api/portfolio/reset", Some(&t), None, None).await;
        assert_eq!(s, StatusCode::FORBIDDEN);
        assert!(v["error"].as_str().unwrap().contains("locked"));
    }

    #[tokio::test]
    async fn teacher_can_remove_member_to_free_nickname() {
        let app = app();
        let (code, key) = new_room(&app).await;
        let a = new_player(&app).await;
        let b = new_player(&app).await;
        assert_eq!(join(&app, &code, &a, "OWL482").await, StatusCode::OK);
        assert_eq!(join(&app, &code, &b, "OWL482").await, StatusCode::CONFLICT);

        // Student cannot remove members.
        let (s, _) = call(&app, "POST", &format!("/api/rooms/{code}/members/OWL482/remove"), Some(&a), None, None).await;
        assert_eq!(s, StatusCode::FORBIDDEN);

        // Teacher removes OWL482; another device can now claim it.
        let (s, v) = call(&app, "POST", &format!("/api/rooms/{code}/members/OWL482/remove"), None, Some(&key), None).await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(v["members"].as_array().unwrap().len(), 0);
        assert_eq!(join(&app, &code, &b, "OWL482").await, StatusCode::OK);
    }

    #[tokio::test]
    async fn player_can_restore_profile_via_api_me() {
        let app = app();
        let (code, _) = new_room(&app).await;
        let t = new_player(&app).await;
        assert_eq!(join(&app, &code, &t, "FOX321").await, StatusCode::OK);

        let (s, v) = call(&app, "GET", "/api/me", Some(&t), None, None).await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(v["nickname"], "FOX321");
        assert_eq!(v["grade"], "7th");
        assert_eq!(v["classCode"], code);

        let (s, _) = call(&app, "GET", "/api/me", Some("bogus-token"), None, None).await;
        assert_eq!(s, StatusCode::UNAUTHORIZED);
    }
}
