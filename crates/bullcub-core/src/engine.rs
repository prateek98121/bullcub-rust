use crate::models::{
    AssetDef, AssetType, ChartRange, GameProgress, OhlcvBar, Order, OrderSide, OrderStatus,
    OrderType, PortfolioMetrics, Position, Quote, SimState,
};
use crate::universe::{get_or_create_asset_def, hash_ticker};
use chrono::{TimeZone, Utc};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Mutex, OnceLock};

// ---------------------------------------------------------------------------
// Market clock
// ---------------------------------------------------------------------------
//
// The simulated market runs faster than real life so a class unit actually sees
// prices move: one simulated trading day passes every 4 real hours (6 per real
// day). Each simulated day is split into 48 ticks of 5 real minutes.
//
// Prices follow geometric Brownian motion with each asset's `drift` and
// `volatility`, driven by a secret `seed` that only the server knows. Because
// every tick is an independent random step, past prices say nothing about the
// next move: holding a diversified basket earns the drift over time, and
// trading in and out only pays the bid/ask spread.

pub const REAL_MS_PER_SIM_DAY: i64 = 4 * 60 * 60 * 1000;
pub const TICKS_PER_SIM_DAY: i64 = 48;
pub const REAL_MS_PER_TICK: i64 = REAL_MS_PER_SIM_DAY / TICKS_PER_SIM_DAY;
pub const SIM_DAYS_PER_YEAR: f64 = 252.0;
/// Every trade pays at least this half-spread (0.10%), so churning costs money.
pub const MIN_HALF_SPREAD_BPS: f64 = 10.0;
/// Smallest order, in cents (10 MC). Selling a whole position is always allowed.
pub const MIN_ORDER_CENTS: i64 = 1_000;
/// Open limit orders are only checked this far back, to bound work.
const MAX_SETTLE_TICKS: i64 = 20 * TICKS_PER_SIM_DAY;
/// Filled and canceled orders kept in history.
const MAX_ORDER_HISTORY: usize = 200;
/// Checkpoint spacing (in simulated days) so `day_open` stays O(1) over years of uptime.
const DAY_CHECKPOINT_STRIDE: i64 = 64;
/// Bound total cached (seed, asset) series so test sweeps or custom lookups don't grow unbounded.
const MAX_CACHED_SERIES: usize = 256;

type CheckpointKey = (u64, u32, u64, u64);
type CheckpointMap = HashMap<CheckpointKey, BTreeMap<i64, f64>>;

fn day_checkpoints() -> &'static Mutex<CheckpointMap> {
    static CACHE: OnceLock<Mutex<CheckpointMap>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// One simulated market. `seed` must stay secret on the server. At
/// `epoch_ms` (the server's first start) every price equals its `base_price`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Market {
    pub seed: u64,
    pub epoch_ms: i64,
}

impl Market {
    pub fn current_tick(&self, now_ms: i64) -> i64 {
        (now_ms - self.epoch_ms).div_euclid(REAL_MS_PER_TICK)
    }

    pub fn tick_start_ms(&self, tick: i64) -> i64 {
        self.epoch_ms + tick * REAL_MS_PER_TICK
    }
}

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// Deterministic standard normal for (seed, asset, day, slot).
fn normal(seed: u64, sym_hash: u32, day: i64, slot: u64) -> f64 {
    let base = splitmix64(seed ^ ((sym_hash as u64) << 32))
        ^ splitmix64(day as u64)
        ^ slot.wrapping_mul(0xd6e8_feb8_6659_fd93);
    let a = splitmix64(base);
    let b = splitmix64(a);
    let u1 = ((a >> 11) as f64 + 0.5) / (1u64 << 53) as f64;
    let u2 = (b >> 11) as f64 / (1u64 << 53) as f64;
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

struct PathParams {
    seed: u64,
    sym_hash: u32,
    day_mean: f64,
    day_sd: f64,
    tick_sd: f64,
}

impl PathParams {
    fn new(seed: u64, asset: &AssetDef) -> Self {
        let dt = 1.0 / SIM_DAYS_PER_YEAR;
        let day_sd = asset.volatility * dt.sqrt();
        Self {
            seed,
            sym_hash: hash_ticker(&asset.symbol),
            day_mean: (asset.drift - 0.5 * asset.volatility * asset.volatility) * dt,
            day_sd,
            tick_sd: day_sd / (TICKS_PER_SIM_DAY as f64).sqrt(),
        }
    }

    fn cache_key(&self) -> CheckpointKey {
        (
            self.seed,
            self.sym_hash,
            self.day_mean.to_bits(),
            self.day_sd.to_bits(),
        )
    }

    /// Log return of simulated day `day`.
    fn day_return(&self, day: i64) -> f64 {
        self.day_mean + self.day_sd * normal(self.seed, self.sym_hash, day, 0)
    }

    /// Log price (relative to base) at the open of `day`, accelerated with
    /// periodic checkpoints every `DAY_CHECKPOINT_STRIDE` days.
    fn day_open(&self, day: i64) -> f64 {
        if day == 0 {
            return 0.0;
        }
        let key = self.cache_key();
        let (mut cur_day, mut acc) = {
            let guard = day_checkpoints().lock().unwrap_or_else(|e| e.into_inner());
            if let Some(series) = guard.get(&key) {
                if day > 0 {
                    series
                        .range(0..=day)
                        .next_back()
                        .map(|(&d, &v)| (d, v))
                        .unwrap_or((0, 0.0))
                } else {
                    series
                        .range(day..=0)
                        .next()
                        .map(|(&d, &v)| (d, v))
                        .unwrap_or((0, 0.0))
                }
            } else {
                (0, 0.0)
            }
        };

        let mut new_checkpoints = Vec::new();
        if day > cur_day {
            while cur_day < day {
                acc += self.day_return(cur_day);
                cur_day += 1;
                if cur_day % DAY_CHECKPOINT_STRIDE == 0 {
                    new_checkpoints.push((cur_day, acc));
                }
            }
        } else if day < cur_day {
            while cur_day > day {
                cur_day -= 1;
                acc -= self.day_return(cur_day);
                if cur_day % DAY_CHECKPOINT_STRIDE == 0 {
                    new_checkpoints.push((cur_day, acc));
                }
            }
        }

        if !new_checkpoints.is_empty() {
            let mut guard = day_checkpoints().lock().unwrap_or_else(|e| e.into_inner());
            if guard.len() >= MAX_CACHED_SERIES && !guard.contains_key(&key) {
                guard.clear();
            }
            let series = guard.entry(key).or_default();
            for (d, v) in new_checkpoints {
                series.insert(d, v);
            }
        }

        acc
    }

    /// Log prices at ticks 0..=48 of `day`, given its open. A Brownian bridge
    /// between the open and the close, which together with a normally
    /// distributed day return is exactly Brownian motion.
    fn day_ticks(&self, day: i64, open: f64) -> [f64; TICKS_PER_SIM_DAY as usize + 1] {
        let n = TICKS_PER_SIM_DAY as usize;
        let mut walk = [0.0; TICKS_PER_SIM_DAY as usize + 1];
        for k in 1..=n {
            walk[k] = walk[k - 1] + normal(self.seed, self.sym_hash, day, k as u64);
        }
        let ret = self.day_return(day);
        let mut out = [0.0; TICKS_PER_SIM_DAY as usize + 1];
        for k in 0..=n {
            let frac = k as f64 / n as f64;
            out[k] = open + frac * ret + self.tick_sd * (walk[k] - frac * walk[n]);
        }
        out
    }
}

/// Mid prices for every tick in `from..=to` (inclusive), computed incrementally.
pub fn price_path(market: &Market, asset: &AssetDef, from: i64, to: i64) -> Vec<(i64, f64)> {
    let p = PathParams::new(market.seed, asset);
    let mut out = Vec::new();
    if to < from {
        return out;
    }
    let first_day = from.div_euclid(TICKS_PER_SIM_DAY);
    let last_day = to.div_euclid(TICKS_PER_SIM_DAY);
    let mut open = p.day_open(first_day);
    for day in first_day..=last_day {
        let ticks = p.day_ticks(day, open);
        for (k, lp) in ticks.iter().enumerate().take(TICKS_PER_SIM_DAY as usize) {
            let g = day * TICKS_PER_SIM_DAY + k as i64;
            if g >= from && g <= to {
                out.push((g, asset.base_price * lp.exp()));
            }
        }
        open = ticks[TICKS_PER_SIM_DAY as usize];
    }
    out
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn half_spread(asset: &AssetDef, price: f64) -> f64 {
    round2(price * asset.spread_bps.max(MIN_HALF_SPREAD_BPS) / 10_000.0).max(0.01)
}

/// Quote for `symbol` at global tick `tick`.
pub fn quote_at_tick(market: &Market, symbol: &str, tick: i64) -> Quote {
    let asset = get_or_create_asset_def(symbol);
    let day = tick.div_euclid(TICKS_PER_SIM_DAY);
    let day_first = day * TICKS_PER_SIM_DAY;
    let path = price_path(market, &asset, day_first, tick);
    let prev_close = path[0].1;
    let price = path.last().map(|x| x.1).unwrap_or(prev_close);
    let high = path.iter().map(|x| x.1).fold(f64::MIN, f64::max);
    let low = path.iter().map(|x| x.1).fold(f64::MAX, f64::min);
    let hs = half_spread(&asset, price);
    let progress = (tick - day_first + 1) as f64 / TICKS_PER_SIM_DAY as f64;
    let change = price - prev_close;

    Quote {
        symbol: asset.symbol,
        tick,
        price: round2(price),
        bid: round2(price - hs).max(0.01),
        ask: round2(price + hs),
        open: round2(prev_close),
        high: round2(high),
        low: round2(low),
        prev_close: round2(prev_close),
        change: round2(change),
        change_pct: round2(change / prev_close * 100.0),
        volume: (asset.avg_volume as f64 * progress).round() as u64,
        timestamp: Utc
            .timestamp_millis_opt(market.tick_start_ms(tick))
            .single()
            .map(|t| t.to_rfc3339())
            .unwrap_or_default(),
        source: "simulated".into(),
    }
}

pub fn quote_now(market: &Market, symbol: &str, now_ms: i64) -> Quote {
    quote_at_tick(market, symbol, market.current_tick(now_ms))
}

/// OHLC bars for a chart, built from the same price path as quotes.
pub fn bars_for_range(market: &Market, symbol: &str, range: ChartRange, now_ms: i64) -> Vec<OhlcvBar> {
    let asset = get_or_create_asset_def(symbol);
    let now = market.current_tick(now_ms);
    // (number of bars, ticks per bar)
    let (count, per_bar) = match range {
        ChartRange::D1 => (TICKS_PER_SIM_DAY, 1),
        ChartRange::W1 => (40, 6),
        ChartRange::M1 => (21, TICKS_PER_SIM_DAY),
        ChartRange::M3 => (63, TICKS_PER_SIM_DAY),
        ChartRange::Y1 => (126, 2 * TICKS_PER_SIM_DAY),
    };
    let start = now - count * per_bar + 1;
    let path = price_path(market, &asset, start - 1, now);
    let mut bars = Vec::with_capacity(count as usize);
    for chunk_start in (1..path.len()).step_by(per_bar as usize) {
        let chunk = &path[chunk_start..(chunk_start + per_bar as usize).min(path.len())];
        let open = path[chunk_start - 1].1;
        let close = chunk.last().map(|x| x.1).unwrap_or(open);
        let hi = chunk.iter().map(|x| x.1).fold(open, f64::max);
        let lo = chunk.iter().map(|x| x.1).fold(open, f64::min);
        let vol = asset.avg_volume as f64 * per_bar as f64 / TICKS_PER_SIM_DAY as f64;
        bars.push(OhlcvBar {
            time: market.tick_start_ms(chunk[0].0) / 1000,
            open: round2(open),
            high: round2(hi),
            low: round2(lo),
            close: round2(close),
            volume: vol.round() as u64,
        });
    }
    bars
}

// ---------------------------------------------------------------------------
// Formatting
// ---------------------------------------------------------------------------

/// Formats virtual Market Coins (MC) cleanly with zero `$` signs anywhere.
pub fn format_mc(amount: f64, decimals: usize) -> String {
    let neg = amount < 0.0;
    let abs = amount.abs();
    let formatted = format!("{:.*}", decimals, abs);
    let mut parts = formatted.split('.');
    let int_part = parts.next().unwrap_or("0");
    let frac_part = parts.next();

    let mut with_commas = String::with_capacity(int_part.len() + 4);
    for (i, ch) in int_part.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            with_commas.push(',');
        }
        with_commas.push(ch);
    }
    let int_str: String = with_commas.chars().rev().collect();
    let sign = if neg { "-" } else { "" };
    match frac_part {
        Some(f) if decimals > 0 => format!("{sign}{int_str}.{f} MC"),
        _ => format!("{sign}{int_str} MC"),
    }
}

pub fn cents_to_mc(cents: i64) -> f64 {
    cents as f64 / 100.0
}

// ---------------------------------------------------------------------------
// Orders
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct PlaceOrderInput {
    pub symbol: String,
    pub side: OrderSide,
    pub order_type: OrderType,
    pub mc_amount: f64,
    pub limit_price: Option<f64>,
    pub thesis_tag: String,
    pub thesis_note: String,
}

fn round_qty_down(q: f64) -> f64 {
    // The small epsilon absorbs float noise like 1.99999999 -> 2.0.
    ((q * 10_000.0) + 1e-9).floor() / 10_000.0
}

fn value_cents(qty: f64, price: f64) -> i64 {
    (qty * price * 100.0).round() as i64
}

fn qty_held(state: &SimState, symbol: &str) -> f64 {
    state.positions.get(symbol).map(|p| p.quantity).unwrap_or(0.0)
}

fn qty_in_open_sells(state: &SimState, symbol: &str) -> f64 {
    state
        .orders
        .iter()
        .filter(|o| o.status == OrderStatus::Open && o.side == OrderSide::Sell && o.symbol == symbol)
        .map(|o| o.quantity)
        .sum()
}

fn apply_buy_fill(state: &mut SimState, symbol: &str, qty: f64, price: f64) {
    let pos = state.positions.entry(symbol.to_string()).or_insert(Position {
        symbol: symbol.to_string(),
        quantity: 0.0,
        avg_cost: 0.0,
    });
    let total = pos.quantity * pos.avg_cost + qty * price;
    pos.quantity = ((pos.quantity + qty) * 10_000.0).round() / 10_000.0;
    pos.avg_cost = total / pos.quantity;
}

/// Sells up to `qty`; returns the quantity actually sold.
fn apply_sell_fill(state: &mut SimState, symbol: &str, qty: f64, price: f64) -> f64 {
    let Some(pos) = state.positions.get_mut(symbol) else {
        return 0.0;
    };
    let sold = qty.min(pos.quantity);
    state.cash_cents += value_cents(sold, price);
    state.realized_pnl_cents += ((price - pos.avg_cost) * sold * 100.0).round() as i64;
    pos.quantity = ((pos.quantity - sold) * 10_000.0).round() / 10_000.0;
    if pos.quantity <= 0.0 {
        state.positions.remove(symbol);
    }
    sold
}

fn trim_history(state: &mut SimState) {
    let mut kept = 0;
    state.orders.retain(|o| {
        if o.status == OrderStatus::Open {
            return true;
        }
        kept += 1;
        kept <= MAX_ORDER_HISTORY
    });
}

/// Places an order against `quote`. Market orders and limit orders that are
/// already marketable fill immediately at the ask (buys) or bid (sells).
/// Other limit orders stay open and are filled by `settle_open_orders`.
pub fn place_order(
    state: &SimState,
    input: PlaceOrderInput,
    quote: &Quote,
    now_iso: &str,
) -> Result<(SimState, Order), String> {
    let symbol = quote.symbol.clone();
    let amount_cents = (input.mc_amount * 100.0).round() as i64;
    let held = qty_held(state, &symbol);
    let available = (held - qty_in_open_sells(state, &symbol)).max(0.0);

    let limit = match input.order_type {
        OrderType::Market => None,
        OrderType::Limit => match input.limit_price {
            Some(p) if p.is_finite() && p > 0.0 => Some(round2(p).max(0.01)),
            _ => return Err("Enter a target price above 0 MC.".into()),
        },
    };
    let fill_now = match (limit, input.side) {
        (None, _) => true,
        (Some(l), OrderSide::Buy) => quote.ask <= l,
        (Some(l), OrderSide::Sell) => quote.bid >= l,
    };
    let market_px = match input.side {
        OrderSide::Buy => quote.ask,
        OrderSide::Sell => quote.bid,
    };
    // Size the order at the worst price it can fill at, so a buy never costs
    // more than the amount entered.
    let sizing_px = if fill_now { market_px } else { limit.unwrap_or(market_px) };

    let mut next = state.clone();
    let mut reserved_cents = 0;
    let qty = match input.side {
        OrderSide::Buy => {
            if amount_cents < MIN_ORDER_CENTS {
                return Err("Enter at least 10 MC to place an order.".into());
            }
            if amount_cents > state.cash_cents {
                return Err(format!(
                    "Not enough Market Coins! You have {}.",
                    format_mc(cents_to_mc(state.cash_cents), 2)
                ));
            }
            let qty = round_qty_down(amount_cents as f64 / 100.0 / sizing_px);
            if qty <= 0.0 {
                return Err("Order size too small.".into());
            }
            let cost = value_cents(qty, sizing_px);
            next.cash_cents -= cost;
            if fill_now {
                apply_buy_fill(&mut next, &symbol, qty, market_px);
            } else {
                reserved_cents = cost;
            }
            qty
        }
        OrderSide::Sell => {
            if held <= 0.0 {
                return Err(format!("You don't own any {symbol} to sell yet!"));
            }
            if available <= 0.0 {
                return Err(format!("All your {symbol} is already in open sell orders."));
            }
            let wanted = round_qty_down(amount_cents as f64 / 100.0 / sizing_px);
            let qty = wanted.min(available);
            let sells_everything = qty >= available;
            if amount_cents < MIN_ORDER_CENTS && !sells_everything {
                return Err("Enter at least 10 MC to place an order.".into());
            }
            if qty <= 0.0 {
                return Err("Order size too small.".into());
            }
            if fill_now {
                apply_sell_fill(&mut next, &symbol, qty, market_px);
            }
            qty
        }
    };

    next.next_order_seq = next.next_order_seq.max(next.orders.len() as u64) + 1;
    let ord = Order {
        id: format!("ord-{symbol}-{}-{}", quote.tick, next.next_order_seq),
        symbol,
        side: input.side,
        order_type: input.order_type,
        quantity: qty,
        limit_price: limit,
        fill_price: fill_now.then_some(market_px),
        status: if fill_now { OrderStatus::Filled } else { OrderStatus::Open },
        thesis_tag: input.thesis_tag.chars().take(40).collect(),
        thesis_note: input.thesis_note.trim().chars().take(280).collect(),
        created_at: now_iso.to_string(),
        created_tick: quote.tick,
        reserved_cents,
    };
    next.orders.insert(0, ord.clone());
    trim_history(&mut next);
    Ok((next, ord))
}

pub fn cancel_order(state: &SimState, order_id: &str) -> SimState {
    let mut next = state.clone();
    let mut refund = 0;
    for ord in &mut next.orders {
        if ord.id == order_id && ord.status == OrderStatus::Open {
            ord.status = OrderStatus::Canceled;
            refund += ord.reserved_cents;
            ord.reserved_cents = 0;
        }
    }
    next.cash_cents += refund;
    next
}

/// Fills open limit orders whose price was reached at any tick since they were
/// placed, up to `now_tick`. Fills happen at that tick's ask/bid.
pub fn settle_open_orders(state: &SimState, market: &Market, now_tick: i64) -> SimState {
    let mut next = state.clone();
    let open_ids: Vec<String> = next
        .orders
        .iter()
        .filter(|o| o.status == OrderStatus::Open)
        .map(|o| o.id.clone())
        .collect();

    for id in open_ids {
        let Some(idx) = next.orders.iter().position(|o| o.id == id) else {
            continue;
        };
        let ord = next.orders[idx].clone();
        let Some(limit) = ord.limit_price else { continue };
        let asset = get_or_create_asset_def(&ord.symbol);
        let from = (ord.created_tick + 1).max(now_tick - MAX_SETTLE_TICKS);
        let hit = price_path(market, &asset, from, now_tick).into_iter().find_map(|(_, mid)| {
            let hs = half_spread(&asset, mid);
            match ord.side {
                OrderSide::Buy => {
                    let ask = round2(mid + hs);
                    (ask <= limit).then_some(ask)
                }
                OrderSide::Sell => {
                    let bid = round2(mid - hs).max(0.01);
                    (bid >= limit).then_some(bid)
                }
            }
        });
        let Some(px) = hit else { continue };

        match ord.side {
            OrderSide::Buy => {
                apply_buy_fill(&mut next, &ord.symbol, ord.quantity, px);
                // Filled at or below the limit: refund the difference.
                next.cash_cents += ord.reserved_cents - value_cents(ord.quantity, px);
                let o = &mut next.orders[idx];
                o.status = OrderStatus::Filled;
                o.fill_price = Some(px);
                o.reserved_cents = 0;
            }
            OrderSide::Sell => {
                let sold = apply_sell_fill(&mut next, &ord.symbol, ord.quantity, px);
                let o = &mut next.orders[idx];
                if sold > 0.0 {
                    o.status = OrderStatus::Filled;
                    o.quantity = sold;
                    o.fill_price = Some(px);
                } else {
                    o.status = OrderStatus::Canceled;
                }
            }
        }
    }
    next
}

// ---------------------------------------------------------------------------
// Portfolio metrics & progress
// ---------------------------------------------------------------------------

pub fn compute_portfolio_metrics(
    state: &SimState,
    quotes: &BTreeMap<String, Quote>,
) -> PortfolioMetrics {
    let mut invested_value = 0.0;
    let mut weighted_beta = 0.0;
    let mut has_basket = false;

    for pos in state.positions.values() {
        let def = get_or_create_asset_def(&pos.symbol);
        if def.asset_type == AssetType::Etf {
            has_basket = true;
        }
        let px = quotes
            .get(&pos.symbol)
            .map(|q| q.price)
            .unwrap_or(pos.avg_cost);
        let val = pos.quantity * px;
        invested_value += val;
        weighted_beta += val * def.beta;
    }

    let reserved: i64 = state
        .orders
        .iter()
        .filter(|o| o.status == OrderStatus::Open)
        .map(|o| o.reserved_cents)
        .sum();
    let cash = cents_to_mc(state.cash_cents + reserved);
    let starting = cents_to_mc(state.starting_cash_cents);
    let equity = round2(cash + invested_value);
    let total_return_mc = round2(equity - starting);
    let total_return_pct = if starting > 0.0 {
        round2((total_return_mc / starting) * 100.0)
    } else {
        0.0
    };

    let avg_beta = if invested_value > 1.0 {
        weighted_beta / invested_value
    } else {
        0.6
    };
    let div_bonus = (state.positions.len() as f64 * 4.0).min(16.0);
    let basket_bonus = if has_basket { 8.0 } else { 0.0 };
    let calm_score = (108.0 - avg_beta * 22.0 + div_bonus + basket_bonus)
        .round()
        .clamp(45.0, 100.0) as u32;

    PortfolioMetrics {
        equity,
        cash: round2(cents_to_mc(state.cash_cents)),
        invested_value: round2(invested_value),
        total_return_mc,
        total_return_pct,
        calm_score,
        unique_positions: state.positions.len(),
        has_basket,
    }
}

pub fn compute_game_progress(
    filled_orders: usize,
    headlines_done: usize,
    boss_games_done: usize,
    thesis_notes: usize,
    unique_positions: usize,
) -> GameProgress {
    let xp = (filled_orders * 45
        + headlines_done * 55
        + boss_games_done * 140
        + thesis_notes * 50
        + unique_positions * 40) as u32;

    let tiers: [(u32, u32, &str); 6] = [
        (1, 0, "Rookie Saver"),
        (2, 150, "Coin Explorer"),
        (3, 350, "Basket Builder"),
        (4, 650, "Junior Analyst"),
        (5, 1000, "Portfolio Captain"),
        (6, 1500, "Market Master"),
    ];

    let mut cur = tiers[0];
    let mut next = tiers[1];
    for (i, t) in tiers.iter().enumerate() {
        if xp >= t.1 {
            cur = *t;
            next = tiers[(i + 1).min(tiers.len() - 1)];
        }
    }

    let span = (next.1.saturating_sub(cur.1)).max(1);
    let pct = if cur.0 == next.0 {
        100
    } else {
        (((xp - cur.1) * 100) / span).min(100)
    };

    GameProgress {
        xp,
        level: cur.0,
        title: cur.2.to_string(),
        next_level_xp: next.1,
        level_progress_pct: pct,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::STARTING_CASH_CENTS;

    const EPOCH: i64 = 1_764_547_200_000;
    const SEED: Market = Market { seed: 42, epoch_ms: EPOCH };
    const T0: i64 = EPOCH + 400 * REAL_MS_PER_SIM_DAY;

    fn m(seed: u64) -> Market {
        Market { seed, epoch_ms: EPOCH }
    }

    fn buy(state: &SimState, sym: &str, mc: f64, q: &Quote) -> Result<(SimState, Order), String> {
        place_order(
            state,
            PlaceOrderInput {
                symbol: sym.into(),
                side: OrderSide::Buy,
                order_type: OrderType::Market,
                mc_amount: mc,
                limit_price: None,
                thesis_tag: String::new(),
                thesis_note: String::new(),
            },
            q,
            "now",
        )
    }

    fn order(side: OrderSide, ty: OrderType, mc: f64, limit: Option<f64>) -> PlaceOrderInput {
        PlaceOrderInput {
            symbol: "SPY".into(),
            side,
            order_type: ty,
            mc_amount: mc,
            limit_price: limit,
            thesis_tag: String::new(),
            thesis_note: String::new(),
        }
    }

    fn equity(state: &SimState, tick: i64) -> f64 {
        let mut qs = BTreeMap::new();
        for sym in state.positions.keys() {
            qs.insert(sym.clone(), quote_at_tick(&SEED, sym, tick));
        }
        compute_portfolio_metrics(state, &qs).equity
    }

    #[test]
    fn prices_start_at_base_and_are_continuous_across_days() {
        let q = quote_at_tick(&SEED, "SPY", 0);
        assert_eq!(q.price, 598.40);
        let a = get_or_create_asset_def("SPY");
        let path = price_path(&SEED, &a, 40, 60);
        for w in path.windows(2) {
            assert!((w[1].1 / w[0].1 - 1.0).abs() < 0.01, "jump between {w:?}");
        }
    }

    #[test]
    fn quote_is_consistent_with_path_and_spread() {
        let tick = SEED.current_tick(T0) + 17;
        let q = quote_at_tick(&SEED, "NVDA", tick);
        let a = get_or_create_asset_def("NVDA");
        let mid = price_path(&SEED, &a, tick, tick)[0].1;
        assert_eq!(q.price, round2(mid));
        assert!(q.ask > q.price && q.bid < q.price);
        assert!(q.low <= q.price && q.price <= q.high);
        assert!((q.ask - q.bid) / q.price >= 0.0019);
    }

    #[test]
    fn different_seeds_give_different_markets() {
        let t = SEED.current_tick(T0);
        assert_ne!(quote_at_tick(&m(1), "SPY", t).price, quote_at_tick(&m(2), "SPY", t).price);
    }

    #[test]
    fn index_basket_drifts_upward_over_years_on_average() {
        // Across many secret seeds, SPY after ~3 simulated years should be up
        // on average, roughly in line with its 10% drift.
        let a = get_or_create_asset_def("SPY");
        let years = 3.0;
        let tick = (years * SIM_DAYS_PER_YEAR) as i64 * TICKS_PER_SIM_DAY;
        let n = 200;
        let mean_ret: f64 = (0..n)
            .map(|s| price_path(&m(s), &a, tick, tick)[0].1 / a.base_price - 1.0)
            .sum::<f64>()
            / n as f64;
        assert!(mean_ret > 0.15 && mean_ret < 0.50, "mean 3y return {mean_ret}");
    }

    #[test]
    fn rapid_timing_does_not_beat_buy_and_hold() {
        // The old engine let a dip-buying bot make +89% in a week. Now, over
        // many seeds, the same bot should do no better than just holding.
        let start = SEED.current_tick(T0);
        let week = 7 * 6 * TICKS_PER_SIM_DAY; // one real week = 42 simulated days
        let a = get_or_create_asset_def("NVDA");
        let (mut timing_total, mut hold_total) = (0.0, 0.0);
        let seeds = 40;
        for seed in 0..seeds {
            let path = price_path(&m(seed), &a, start, start + week);
            let anchor = path[0].1;
            let mut cash = 10_000.0;
            let mut shares = 0.0;
            for (_, mid) in &path {
                let hs = half_spread(&a, *mid);
                if shares == 0.0 && *mid < anchor * 0.995 {
                    shares = cash / (mid + hs);
                    cash = 0.0;
                } else if shares > 0.0 && *mid > anchor * 1.005 {
                    cash = shares * (mid - hs);
                    shares = 0.0;
                }
            }
            let end = path.last().unwrap().1;
            timing_total += cash + shares * (end - half_spread(&a, end)) - 10_000.0;
            let hs0 = half_spread(&a, anchor);
            hold_total += 10_000.0 / (anchor + hs0) * (end - half_spread(&a, end)) - 10_000.0;
        }
        let timing = timing_total / seeds as f64 / 100.0;
        let hold = hold_total / seeds as f64 / 100.0;
        assert!(timing < 5.0, "timing bot averaged {timing}%/week");
        assert!(timing <= hold + 1.0, "timing {timing}% vs hold {hold}%");
    }

    #[test]
    fn buying_with_all_cash_works() {
        let q = quote_now(&SEED, "SPY", T0);
        let (s, o) = buy(&SimState::default(), "SPY", 10_000.0, &q).unwrap();
        assert_eq!(o.status, OrderStatus::Filled);
        assert!(s.cash_cents >= 0 && s.cash_cents < 100, "left {}", s.cash_cents);
        // Buying again with every remaining coin is also fine (or too small).
        let all = cents_to_mc(s.cash_cents);
        let _ = buy(&s, "SPY", all, &q);
    }

    #[test]
    fn cannot_spend_more_than_cash() {
        let q = quote_now(&SEED, "SPY", T0);
        assert!(buy(&SimState::default(), "SPY", 10_000.01, &q).is_err());
    }

    #[test]
    fn minimum_order_is_ten_mc() {
        let q = quote_now(&SEED, "SPY", T0);
        assert!(buy(&SimState::default(), "SPY", 9.99, &q).is_err());
        assert!(buy(&SimState::default(), "SPY", 10.0, &q).is_ok());
    }

    #[test]
    fn selling_a_small_whole_position_is_allowed() {
        let q = quote_now(&SEED, "SPY", T0);
        let (s, _) = buy(&SimState::default(), "SPY", 12.0, &q).unwrap();
        let r = place_order(&s, order(OrderSide::Sell, OrderType::Market, 5.0, None), &q, "now");
        assert!(r.is_err(), "5 MC partial sell should be rejected");
        let (s2, _) =
            place_order(&s, order(OrderSide::Sell, OrderType::Market, 50.0, None), &q, "now").unwrap();
        assert!(s2.positions.is_empty());
    }

    #[test]
    fn marketable_limit_buy_fills_at_ask_not_limit() {
        let q = quote_now(&SEED, "SPY", T0);
        let lim = q.ask * 1.2;
        let (_, o) = place_order(
            &SimState::default(),
            order(OrderSide::Buy, OrderType::Limit, 1_000.0, Some(lim)),
            &q,
            "now",
        )
        .unwrap();
        assert_eq!(o.status, OrderStatus::Filled);
        assert_eq!(o.fill_price, Some(q.ask));
    }

    #[test]
    fn marketable_limit_sell_fills_at_bid() {
        let q = quote_now(&SEED, "SPY", T0);
        let (s, _) = buy(&SimState::default(), "SPY", 2_000.0, &q).unwrap();
        let (_, o) =
            place_order(&s, order(OrderSide::Sell, OrderType::Limit, 1_000.0, Some(1.0)), &q, "now")
                .unwrap();
        assert_eq!(o.fill_price, Some(q.bid));
    }

    #[test]
    fn open_limit_buy_reserves_cash_and_cancel_refunds_exactly() {
        let q = quote_now(&SEED, "SPY", T0);
        let (s, o) = place_order(
            &SimState::default(),
            order(OrderSide::Buy, OrderType::Limit, 1_000.0, Some(q.price * 0.5)),
            &q,
            "now",
        )
        .unwrap();
        assert_eq!(o.status, OrderStatus::Open);
        assert_eq!(s.cash_cents + o.reserved_cents, STARTING_CASH_CENTS);
        // Reserved cash still counts toward equity.
        assert_eq!(compute_portfolio_metrics(&s, &BTreeMap::new()).equity, 10_000.0);
        let back = cancel_order(&s, &o.id);
        assert_eq!(back.cash_cents, STARTING_CASH_CENTS);
        // Cancelling twice does not refund twice.
        assert_eq!(cancel_order(&back, &o.id).cash_cents, STARTING_CASH_CENTS);
    }

    #[test]
    fn open_limit_buy_fills_when_price_reaches_it() {
        let start = SEED.current_tick(T0);
        let a = get_or_create_asset_def("RBLX");
        let path = price_path(&SEED, &a, start + 1, start + 15 * TICKS_PER_SIM_DAY);
        let low = path.iter().map(|x| x.1).fold(f64::MAX, f64::min);
        let q = quote_at_tick(&SEED, "RBLX", start);
        let limit = round2(low * 1.01);
        assert!(limit < q.ask, "test needs a dip below the current ask");
        let mut input = order(OrderSide::Buy, OrderType::Limit, 1_000.0, Some(limit));
        input.symbol = "RBLX".into();
        let (s, o) = place_order(&SimState::default(), input, &q, "now").unwrap();
        assert_eq!(o.status, OrderStatus::Open);

        let settled = settle_open_orders(&s, &SEED, start + 15 * TICKS_PER_SIM_DAY);
        let filled = &settled.orders[0];
        assert_eq!(filled.status, OrderStatus::Filled);
        let px = filled.fill_price.unwrap();
        assert!(px <= limit);
        assert!(settled.positions.contains_key("RBLX"));
        // Cash: start - cost at fill price (refund of any improvement).
        assert_eq!(
            settled.cash_cents,
            STARTING_CASH_CENTS - value_cents(filled.quantity, px)
        );
        // Settling again changes nothing.
        let again = settle_open_orders(&settled, &SEED, start + 15 * TICKS_PER_SIM_DAY);
        assert_eq!(again.cash_cents, settled.cash_cents);
    }

    #[test]
    fn open_sell_orders_cannot_oversell() {
        let q = quote_now(&SEED, "SPY", T0);
        let (s, _) = buy(&SimState::default(), "SPY", 1_000.0, &q).unwrap();
        let held = s.positions["SPY"].quantity;
        let high = q.price * 3.0;
        let (s, o) =
            place_order(&s, order(OrderSide::Sell, OrderType::Limit, 100_000.0, Some(high)), &q, "now")
                .unwrap();
        assert_eq!(o.status, OrderStatus::Open);
        assert_eq!(o.quantity, held);
        // Everything is committed to the open sell, so a market sell fails.
        assert!(place_order(&s, order(OrderSide::Sell, OrderType::Market, 100.0, None), &q, "now").is_err());
    }

    #[test]
    fn round_trip_costs_the_spread() {
        let q = quote_now(&SEED, "SPY", T0);
        let (s, _) = buy(&SimState::default(), "SPY", 5_000.0, &q).unwrap();
        let (s, _) =
            place_order(&s, order(OrderSide::Sell, OrderType::Market, 100_000.0, None), &q, "now").unwrap();
        assert!(s.cash_cents < STARTING_CASH_CENTS);
        assert!(s.realized_pnl_cents < 0);
        assert!(equity(&s, q.tick) < 10_000.0);
    }

    #[test]
    fn xp_tiers() {
        assert_eq!(compute_game_progress(0, 0, 0, 0, 0).level, 1);
        assert_eq!(compute_game_progress(0, 0, 11, 0, 0).level, 6);
    }

    #[test]
    fn day_open_checkpoints_match_direct_sum() {
        let asset = get_or_create_asset_def("AAPL");
        let p = PathParams::new(987_654_321, &asset);
        for day in [-190_i64, -64, -15, 0, 17, 64, 128, 305, 1000] {
            let expected: f64 = if day >= 0 {
                (0..day).map(|d| p.day_return(d)).sum()
            } else {
                -(day..0).map(|d| p.day_return(d)).sum::<f64>()
            };
            let got = p.day_open(day);
            assert!(
                (got - expected).abs() < 1e-11,
                "day {day}: got {got} vs expected {expected}"
            );
        }
    }

    #[test]
    fn order_ids_stay_unique_after_history_trimming() {
        let q = quote_now(&SEED, "SPY", T0);
        let mut s = SimState {
            cash_cents: 100_000_000,
            ..Default::default()
        };
        let mut ids = std::collections::HashSet::new();
        for _ in 0..205 {
            let (next, o) = buy(&s, "SPY", 10.0, &q).unwrap();
            assert!(ids.insert(o.id.clone()), "duplicate order id {}", o.id);
            s = next;
        }
        // Two open limit orders in the same tick after trimming must have distinct IDs.
        let (s, o1) = place_order(
            &s,
            order(OrderSide::Buy, OrderType::Limit, 100.0, Some(q.price * 0.5)),
            &q,
            "now",
        )
        .unwrap();
        let (s, o2) = place_order(
            &s,
            order(OrderSide::Buy, OrderType::Limit, 100.0, Some(q.price * 0.5)),
            &q,
            "now",
        )
        .unwrap();
        assert_ne!(o1.id, o2.id);
        let after_cancel = cancel_order(&s, &o1.id);
        assert_eq!(
            after_cancel
                .orders
                .iter()
                .filter(|o| o.status == OrderStatus::Open)
                .count(),
            1
        );
    }
}
