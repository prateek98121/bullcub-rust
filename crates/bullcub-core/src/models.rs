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
    pub starting_cash: f64,
    pub cash: f64,
    pub positions: BTreeMap<String, Position>,
    pub orders: Vec<Order>,
    pub realized_pnl: f64,
}

impl Default for SimState {
    fn default() -> Self {
        Self {
            starting_cash: 10_000.0,
            cash: 10_000.0,
            positions: BTreeMap::new(),
            orders: Vec::new(),
            realized_pnl: 0.0,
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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassroomMember {
    pub nickname: String,
    pub grade: Option<String>,
    pub equity: f64,
    pub return_pct: f64,
    pub sharpe: f64,
    pub max_drawdown_pct: f64,
    pub badges_count: u32,
    pub xp: u32,
    pub level: u32,
    pub notes_count: Option<u32>,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassroomRoom {
    pub code: String,
    pub name: String,
    pub created_at: String,
    pub teacher_paced: bool,
    pub unlocked_boss_month: u32,
    pub boss_headline_paused: bool,
    pub members: BTreeMap<String, ClassroomMember>,
    pub reflections: Vec<StudentReflection>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassroomApiResponse {
    pub code: String,
    pub name: String,
    pub storage_mode: String,
    pub teacher_paced: bool,
    pub unlocked_boss_month: u32,
    pub boss_headline_paused: bool,
    pub members: Vec<ClassroomMember>,
    pub reflections: Vec<StudentReflection>,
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
pub struct BrawlerProfile {
    pub rarity: &'static str,
    pub rarity_color: &'static str,
    pub rarity_text: &'static str,
    pub role: &'static str,
    pub hype: u32,
    pub shield: u32,
    pub clutch: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StarrRarity {
    Rare,
    SuperRare,
    Epic,
    Mythic,
    Legendary,
}

impl StarrRarity {
    pub const ORDER: [StarrRarity; 5] = [
        StarrRarity::Rare,
        StarrRarity::SuperRare,
        StarrRarity::Epic,
        StarrRarity::Mythic,
        StarrRarity::Legendary,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            StarrRarity::Rare => "RARE",
            StarrRarity::SuperRare => "SUPER RARE",
            StarrRarity::Epic => "EPIC",
            StarrRarity::Mythic => "MYTHIC",
            StarrRarity::Legendary => "LEGENDARY",
        }
    }

    pub fn bg(&self) -> &'static str {
        match self {
            StarrRarity::Rare => "#78F000",
            StarrRarity::SuperRare => "#00E5FF",
            StarrRarity::Epic => "#B967FF",
            StarrRarity::Mythic => "#FF2A85",
            StarrRarity::Legendary => "#FFD000",
        }
    }

    pub fn text(&self) -> &'static str {
        match self {
            StarrRarity::Rare => "#091202",
            StarrRarity::SuperRare => "#04131C",
            StarrRarity::Epic => "#FFFFFF",
            StarrRarity::Mythic => "#FFFFFF",
            StarrRarity::Legendary => "#1C1200",
        }
    }

    pub fn glow(&self) -> &'static str {
        match self {
            StarrRarity::Rare => "rgba(120, 240, 0, 0.5)",
            StarrRarity::SuperRare => "rgba(0, 229, 255, 0.55)",
            StarrRarity::Epic => "rgba(185, 103, 255, 0.6)",
            StarrRarity::Mythic => "rgba(255, 42, 133, 0.65)",
            StarrRarity::Legendary => "rgba(255, 208, 0, 0.8)",
        }
    }

    pub fn stars(&self) -> u32 {
        match self {
            StarrRarity::Rare => 35,
            StarrRarity::SuperRare => 55,
            StarrRarity::Epic => 80,
            StarrRarity::Mythic => 110,
            StarrRarity::Legendary => 160,
        }
    }

    pub fn hype(&self) -> &'static str {
        match self {
            StarrRarity::Rare => "Lowkey solid pull.",
            StarrRarity::SuperRare => "Clean upgrade! W drop.",
            StarrRarity::Epic => "Yo, EPIC pull! Let him cook!",
            StarrRarity::Mythic => "MYTHIC!! Straight S-Tier aura!",
            StarrRarity::Legendary => "LEGENDARY DROP!! NO CAP, BUILT DIFFERENT!",
        }
    }
}

#[derive(Debug, Clone)]
pub struct StarrDropReward {
    pub rarity: StarrRarity,
    pub stars: u32,
    pub title_unlocked: Option<String>,
    pub headline: &'static str,
}
