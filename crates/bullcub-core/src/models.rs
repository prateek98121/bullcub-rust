use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum AssetType {
    Stock,
    Etf,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetDef {
    pub symbol: String,
    pub name: String,
    pub kid_tagline: String,
    pub asset_type: AssetType,
    pub sector: String,
    pub exchange: String,
    pub base_price: f64,
    pub volatility: f64,
    pub drift: f64,
    pub spread_bps: f64,
    pub avg_volume: u64,
    pub market_cap_b: Option<f64>,
    pub pe_ratio: Option<f64>,
    pub dividend_yield: f64,
    pub expense_ratio: Option<f64>,
    pub beta: f64,
    pub week52_high: f64,
    pub week52_low: f64,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Quote {
    pub symbol: String,
    /// Global market tick this quote belongs to (see `engine::current_tick`).
    pub tick: i64,
    pub price: f64,
    pub bid: f64,
    pub ask: f64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub prev_close: f64,
    pub change: f64,
    pub change_pct: f64,
    pub volume: u64,
    pub timestamp: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OhlcvBar {
    pub time: i64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChartRange {
    #[serde(rename = "1D")]
    D1,
    #[serde(rename = "1W")]
    W1,
    #[serde(rename = "1M")]
    M1,
    #[serde(rename = "3M")]
    M3,
    #[serde(rename = "1Y")]
    Y1,
}

impl ChartRange {
    pub fn as_str(&self) -> &'static str {
        match self {
            ChartRange::D1 => "1D",
            ChartRange::W1 => "1W",
            ChartRange::M1 => "1M",
            ChartRange::M3 => "3M",
            ChartRange::Y1 => "1Y",
        }
    }

    pub fn from_str_lossy(s: &str) -> Self {
        match s.to_uppercase().as_str() {
            "1D" => ChartRange::D1,
            "1W" => ChartRange::W1,
            "3M" => ChartRange::M3,
            "1Y" => ChartRange::Y1,
            _ => ChartRange::M1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum OrderSide {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum OrderType {
    Market,
    Limit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum OrderStatus {
    Filled,
    Open,
    Canceled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Order {
    pub id: String,
    pub symbol: String,
    pub side: OrderSide,
    pub order_type: OrderType,
    pub quantity: f64,
    pub limit_price: Option<f64>,
    pub fill_price: Option<f64>,
    pub status: OrderStatus,
    pub thesis_tag: String,
    pub thesis_note: String,
    pub created_at: String,
    /// Market tick the order was placed on; open limit orders are checked from here on.
    pub created_tick: i64,
    /// Cash (cents) held back for an open limit buy; refunded on cancel.
    pub reserved_cents: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Position {
    pub symbol: String,
    pub quantity: f64,
    pub avg_cost: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SimState {
    /// All cash amounts are whole cents of Market Coins (1 MC = 100 cents).
    pub starting_cash_cents: i64,
    pub cash_cents: i64,
    pub positions: BTreeMap<String, Position>,
    pub orders: Vec<Order>,
    pub realized_pnl_cents: i64,
    /// Monotonic counter so order IDs stay unique even after history trimming.
    #[serde(default)]
    pub next_order_seq: u64,
}

pub const STARTING_CASH_CENTS: i64 = 1_000_000;

impl Default for SimState {
    fn default() -> Self {
        Self {
            starting_cash_cents: STARTING_CASH_CENTS,
            cash_cents: STARTING_CASH_CENTS,
            positions: BTreeMap::new(),
            orders: Vec::new(),
            realized_pnl_cents: 0,
            next_order_seq: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PortfolioMetrics {
    pub equity: f64,
    pub cash: f64,
    pub invested_value: f64,
    pub total_return_mc: f64,
    pub total_return_pct: f64,
    pub calm_score: u32,
    pub unique_positions: usize,
    pub has_basket: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CosmeticId {
    None,
    Cap,
    Shades,
    Headphones,
    Umbrella,
    Crown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LockerItem {
    pub id: CosmeticId,
    pub name: &'static str,
    pub cost_stars: u32,
    pub tagline: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum HeadlineAnswer {
    Up,
    Down,
    Bouncy,
}

#[derive(Debug, Clone)]
pub struct HeadlineChallenge {
    pub id: &'static str,
    pub symbol: &'static str,
    pub brand: &'static str,
    pub headline: &'static str,
    pub context: &'static str,
    pub answer: HeadlineAnswer,
    pub explanation: &'static str,
    pub reward_stars: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossKind {
    Basket,
    Calm,
    Growth,
    Wild,
}

impl BossKind {
    pub fn label(&self) -> &'static str {
        match self {
            BossKind::Basket => "Basket",
            BossKind::Calm => "Calm",
            BossKind::Growth => "Growth",
            BossKind::Wild => "Wild",
        }
    }

    pub fn css_tone(&self) -> &'static str {
        match self {
            BossKind::Basket | BossKind::Calm => "calm",
            BossKind::Growth => "medium",
            BossKind::Wild => "wild",
        }
    }
}

#[derive(Debug, Clone)]
pub struct BossAsset {
    pub symbol: &'static str,
    pub name: &'static str,
    pub tagline: &'static str,
    pub kind: BossKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossWeather {
    Sunny,
    Cloudy,
    Stormy,
}

impl BossWeather {
    pub fn css_class(&self) -> &'static str {
        match self {
            BossWeather::Sunny => "sunny",
            BossWeather::Cloudy => "cloudy",
            BossWeather::Stormy => "stormy",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            BossWeather::Sunny => "☀️ Sunny",
            BossWeather::Cloudy => "⛅ Cloudy",
            BossWeather::Stormy => "⛈️ Storm Alert!",
        }
    }
}

#[derive(Debug, Clone)]
pub struct BossMonthRound {
    pub month: u32,
    pub label: &'static str,
    pub weather: BossWeather,
    pub headline: &'static str,
    pub lesson_hint: &'static str,
    pub returns: [(&'static str, f64); 6],
}

impl BossMonthRound {
    pub fn return_for(&self, sym: &str) -> f64 {
        self.returns
            .iter()
            .find(|(s, _)| *s == sym)
            .map(|(_, r)| *r)
            .unwrap_or(0.0)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StudentReflection {
    pub id: String,
    pub nickname: String,
    pub grade: String,
    pub symbol: String,
    pub side: String,
    pub tag: String,
    pub note: String,
    pub created_at: String,
    /// Classmates only see a reflection after the teacher approves it.
    pub approved: bool,
}

/// One row of a class leaderboard. Every number is computed by the server from
/// the student's server-side portfolio, never reported by the browser.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassroomMember {
    pub nickname: String,
    pub grade: String,
    pub equity: f64,
    pub return_pct: f64,
    pub calm_score: u32,
    pub positions: usize,
    pub filled_trades: usize,
    #[serde(default)]
    pub reset_count: u32,
    pub last_active: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassroomView {
    pub code: String,
    pub name: String,
    pub teacher_paced: bool,
    pub unlocked_boss_month: u32,
    pub boss_headline_paused: bool,
    #[serde(default)]
    pub resets_locked: bool,
    pub members: Vec<ClassroomMember>,
    /// Approved reflections for students; all reflections for the teacher.
    pub reflections: Vec<StudentReflection>,
    pub is_teacher: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PortfolioView {
    pub sim: SimState,
    pub metrics: PortfolioMetrics,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameProgress {
    pub xp: u32,
    pub level: u32,
    pub title: String,
    pub next_level_xp: u32,
    pub level_progress_pct: u32,
}

#[derive(Debug, Clone)]
pub struct BrandVisual {
    pub emoji: &'static str,
    pub bg: &'static str,
    pub gradient: &'static str,
    pub short_name: String,
}

#[derive(Debug, Clone)]
pub struct StatCard {
    pub tier: &'static str,
    pub tier_color: &'static str,
    pub tier_text: &'static str,
    pub role: &'static str,
    pub hype: u32,
    pub shield: u32,
    pub clutch: u32,
}
