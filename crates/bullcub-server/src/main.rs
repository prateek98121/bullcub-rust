mod classroom_store;

use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use bullcub_core::{
    asset_universe, generate_simulated_bars, get_simulated_live_quote, sanitize_six_char,
    ChartRange, ClassroomMember, OhlcvBar, Quote, StudentReflection,
};
use chrono::Utc;
use classroom_store::ClassroomStore;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::PathBuf;
use tower_http::compression::CompressionLayer;
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};

#[derive(Clone)]
struct AppState {
    classrooms: ClassroomStore,
}

#[derive(Deserialize)]
struct QuotesQuery {
    symbols: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct QuotesResponse {
    quotes: BTreeMap<String, Quote>,
    source: String,
    engine: String,
}

async fn api_quotes(Query(q): Query<QuotesQuery>) -> impl IntoResponse {
    let now_ms = Utc::now().timestamp_millis();
    let symbols: Vec<String> = match q.symbols {
        Some(s) if !s.trim().is_empty() => s
            .split(',')
            .map(|x| x.trim().to_uppercase())
            .filter(|x| !x.is_empty())
            .take(60)
            .collect(),
        _ => asset_universe().into_iter().map(|a| a.symbol).collect(),
    };

    let mut quotes = BTreeMap::new();
    for sym in symbols {
        let quote = get_simulated_live_quote(&sym, now_ms);
        quotes.insert(quote.symbol.clone(), quote);
    }

    Json(QuotesResponse {
        quotes,
        source: "rust-simulated".into(),
        engine: "bullcub-rust-axum".into(),
    })
}

#[derive(Deserialize)]
struct BarsQuery {
    symbol: Option<String>,
    range: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BarsResponse {
    symbol: String,
    range: String,
    bars: Vec<OhlcvBar>,
    source: String,
}

async fn api_bars(Query(q): Query<BarsQuery>) -> impl IntoResponse {
    let sym = q.symbol.unwrap_or_else(|| "SPY".into());
    let range = ChartRange::from_str_lossy(&q.range.unwrap_or_else(|| "1M".into()));
    let now_ms = Utc::now().timestamp_millis();
    let bars = generate_simulated_bars(&sym, range, now_ms, None);

    Json(BarsResponse {
        symbol: sym.to_uppercase(),
        range: range.as_str().to_string(),
        bars,
        source: "rust-simulated".into(),
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StatusResponse {
    status: String,
    engine: String,
    market_open: bool,
    provider: String,
    timestamp: String,
}

async fn api_status() -> impl IntoResponse {
    Json(StatusResponse {
        status: "ok".into(),
        engine: "Rust 100% (Axum + Leptos WASM)".into(),
        market_open: true,
        provider: "24/7 Simulated Rust Engine".into(),
        timestamp: Utc::now().to_rfc3339(),
    })
}

#[derive(Deserialize)]
struct ClassroomQuery {
    code: Option<String>,
}

async fn api_classroom_get(
    State(state): State<AppState>,
    Query(q): Query<ClassroomQuery>,
) -> impl IntoResponse {
    let code = q.code.unwrap_or_else(|| "GROW42".into());
    Json(state.classrooms.get_room(&code).await)
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReflectionInput {
    nickname: String,
    grade: Option<String>,
    symbol: String,
    side: String,
    tag: String,
    note: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ClassroomPostBody {
    action: String,
    code: String,
    name: Option<String>,
    member: Option<ClassroomMember>,
    reflection: Option<ReflectionInput>,
    teacher_paced: Option<bool>,
    unlocked_boss_month: Option<u32>,
    boss_headline_paused: Option<bool>,
}

async fn api_classroom_post(
    State(state): State<AppState>,
    Json(body): Json<ClassroomPostBody>,
) -> impl IntoResponse {
    let code = body.code.clone();
    let resp = state
        .classrooms
        .update_room(&code, |room| match body.action.as_str() {
            "create" => {
                if let Some(name) = body.name.clone().filter(|n| !n.trim().is_empty()) {
                    room.name = name.trim().chars().take(48).collect();
                }
            }
            "sync" => {
                if let Some(mut m) = body.member.clone() {
                    let clean_nick = sanitize_six_char(&m.nickname);
                    if !clean_nick.is_empty() {
                        m.nickname = clean_nick.clone();
                        m.updated_at = Utc::now().to_rfc3339();
                        room.members.insert(clean_nick, m);
                    }
                }
            }
            "reflection" => {
                if let Some(r) = body.reflection.clone() {
                    let clean_nick = sanitize_six_char(&r.nickname);
                    let note: String = r.note.trim().chars().take(280).collect();
                    if !clean_nick.is_empty() && !note.is_empty() {
                        let entry = StudentReflection {
                            id: format!("ref-{}-{}", clean_nick, Utc::now().timestamp_millis()),
                            nickname: clean_nick,
                            grade: r.grade.unwrap_or_else(|| "7th".into()),
                            symbol: r.symbol.to_uppercase(),
                            side: r.side.to_uppercase(),
                            tag: r.tag,
                            note,
                            created_at: Utc::now().to_rfc3339(),
                        };
                        room.reflections.insert(0, entry);
                        room.reflections.truncate(120);
                    }
                }
            }
            "pacing" => {
                if let Some(tp) = body.teacher_paced {
                    room.teacher_paced = tp;
                }
                if let Some(m) = body.unlocked_boss_month {
                    room.unlocked_boss_month = m.clamp(1, 10);
                }
                if let Some(p) = body.boss_headline_paused {
                    room.boss_headline_paused = p;
                }
            }
            _ => {}
        })
        .await;

    (StatusCode::OK, Json(resp))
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

    let root = PathBuf::from(
        std::env::var("BULLCUB_ROOT").unwrap_or_else(|_| ".".to_string()),
    );
    let dist_dir = root.join("dist");
    let static_dir = root.join("static");
    let data_file = root.join(".data/classrooms.json");

    let state = AppState {
        classrooms: ClassroomStore::new(data_file),
    };

    let spa_service = ServeDir::new(&dist_dir)
        .append_index_html_on_directories(true)
        .fallback(ServeFile::new(dist_dir.join("index.html")));

    let app = Router::new()
        .route("/api/health", get(api_status))
        .route("/api/market/status", get(api_status))
        .route("/api/market/quotes", get(api_quotes))
        .route("/api/market/bars", get(api_bars))
        .route("/api/classroom", get(api_classroom_get).post(api_classroom_post))
        .nest_service("/art", ServeDir::new(static_dir.join("art")))
        .route_service(
            "/bullcub-icon.svg",
            ServeFile::new(static_dir.join("bullcub-icon.svg")),
        )
        .route_service(
            "/manifest.webmanifest",
            ServeFile::new(static_dir.join("manifest.webmanifest")),
        )
        .route_service("/sw.js", ServeFile::new(static_dir.join("sw.js")))
        .fallback_service(spa_service)
        .layer(CompressionLayer::new())
        .layer(CorsLayer::permissive())
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("BullCub Full-Stack Rust server listening on http://{addr}");
    println!("BullCub Full-Stack Rust (Axum + Leptos WASM) listening on http://0.0.0.0:{port}");

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
