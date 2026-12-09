use crate::models::{
    AssetType, ChartRange, GameProgress, OhlcvBar, Order, OrderSide, OrderStatus, OrderType,
    PortfolioMetrics, Position, Quote, SimState,
};
use crate::universe::{get_or_create_asset_def, hash_ticker};
use chrono::Utc;
use std::collections::BTreeMap;

struct Mulberry32 {
    state: u32,
}

impl Mulberry32 {
    fn new(seed: u32) -> Self {
        Self { state: seed }
    }

    fn next_f64(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x6d2b79f5);
        let mut r = (self.state ^ (self.state >> 15)).wrapping_mul(1 | self.state);
        r ^= r.wrapping_add((r ^ (r >> 7)).wrapping_mul(61 | r));
        ((r ^ (r >> 14)) as f64) / 4294967296.0
    }

    fn box_muller(&mut self) -> f64 {
        let u1 = self.next_f64().max(1e-7);
        let u2 = self.next_f64();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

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

pub fn get_simulated_live_quote(symbol: &str, now_ms: i64) -> Quote {
    let asset = get_or_create_asset_def(symbol);
    let seed = hash_ticker(&asset.symbol);
    let t_sec = now_ms as f64 / 1000.0;
    let phase1 = ((seed % 360) as f64) * (std::f64::consts::PI / 180.0);
    let phase2 = (((seed >> 4) % 360) as f64) * (std::f64::consts::PI / 180.0);

    let day_drift_pct = (t_sec / 1800.0 + phase1).sin() * asset.volatility * 0.032
        + (t_sec / 210.0 + phase2).sin() * asset.volatility * 0.012
        + (t_sec / 23.0 + phase1 * 1.7).cos() * asset.volatility * 0.0038;

    let prev_close = asset.base_price;
    let price = round2(prev_close * (1.0 + day_drift_pct));
    let half_spread = round2((price * asset.spread_bps) / 10000.0).max(0.01);
    let bid = round2(price - half_spread);
    let ask = round2(price + half_spread);
    let open = round2(prev_close * (1.0 + phase1.sin() * 0.004));
    let high = round2(open.max(price).max(prev_close) * (1.0 + asset.volatility * 0.018));
    let low = round2(open.min(price).min(prev_close) * (1.0 - asset.volatility * 0.018));
    let change = round2(price - prev_close);
    let change_pct = round2((change / prev_close) * 100.0);
    let volume_progress = ((t_sec % 23400.0) / 23400.0).clamp(0.15, 1.0);
    let volume = (asset.avg_volume as f64 * volume_progress).round() as u64;

    Quote {
        symbol: asset.symbol,
        price,
        bid,
        ask,
        open,
        high,
        low,
        prev_close,
        change,
        change_pct,
        volume,
        timestamp: Utc::now().to_rfc3339(),
        source: "rust-simulated".into(),
    }
}

pub fn generate_simulated_bars(
    symbol: &str,
    range: ChartRange,
    now_ms: i64,
    target_end_price: Option<f64>,
) -> Vec<OhlcvBar> {
    let asset = get_or_create_asset_def(symbol);
    let now_sec = now_ms / 1000;

    let (count, step_sec, dt, vol_scale): (usize, i64, f64, f64) = match range {
        ChartRange::D1 => (64, 300, 1.0 / (252.0 * 78.0), 1.0 / 78.0),
        ChartRange::W1 => (55, 1800, 1.0 / (252.0 * 13.0), 1.0 / 13.0),
        ChartRange::M1 => (24, 86400, 1.0 / 252.0, 1.0),
        ChartRange::M3 => (60, 86400, 1.0 / 252.0, 1.0),
        ChartRange::Y1 => (120, 86400 * 2, 2.0 / 252.0, 2.0),
    };

    let seed = hash_ticker(&format!("{}-{}-rust-v1", asset.symbol, range.as_str()));
    let mut rng = Mulberry32::new(seed);
    let sigma = asset.volatility;
    let mu = asset.drift;

    let mut raw_closes = Vec::with_capacity(count);
    raw_closes.push(100.0);
    for i in 1..count {
        let z = rng.box_muller();
        let prev = raw_closes[i - 1];
        let ret = (mu - 0.5 * sigma * sigma) * dt + sigma * dt.sqrt() * z;
        raw_closes.push(prev * ret.exp());
    }

    let end_anchor =
        target_end_price.unwrap_or_else(|| get_simulated_live_quote(&asset.symbol, now_ms).price);
    let scale = end_anchor / *raw_closes.last().unwrap_or(&100.0);

    let start_sec = now_sec - (count as i64) * step_sec;
    let mut bars = Vec::with_capacity(count);
    let mut prev_close = raw_closes[0] * scale;

    for (i, raw) in raw_closes.iter().enumerate() {
        let close = round2(raw * scale);
        let open = if i == 0 {
            round2(close * (1.0 + (rng.next_f64() - 0.5) * 0.006))
        } else {
            prev_close
        };
        let intra_vol = (sigma * dt.sqrt() * (0.45 + rng.next_f64() * 0.75)).max(0.002);
        let high = round2(open.max(close) * (1.0 + intra_vol * rng.next_f64())).max(open).max(close);
        let low = round2(open.min(close) * (1.0 - intra_vol * rng.next_f64()))
            .min(open)
            .min(close)
            .max(0.01);
        let volume = (asset.avg_volume as f64 * vol_scale * (0.65 + rng.next_f64() * 0.9)).round() as u64;

        bars.push(OhlcvBar {
            time: start_sec + (i as i64) * step_sec,
            open,
            high,
            low,
            close,
            volume,
        });
        prev_close = close;
    }

    bars
}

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

pub fn place_order(
    state: &SimState,
    input: PlaceOrderInput,
    quote: &Quote,
) -> Result<(SimState, Order), String> {
    if input.mc_amount <= 0.0 {
        return Err("Enter at least 10 MC to place an order.".into());
    }
    let price = match input.order_type {
        OrderType::Market => match input.side {
            OrderSide::Buy => quote.ask.max(0.01),
            OrderSide::Sell => quote.bid.max(0.01),
        },
        OrderType::Limit => input.limit_price.unwrap_or(quote.price).max(0.01),
    };

    let qty = ((input.mc_amount / price) * 10000.0).round() / 10000.0;
    if qty <= 0.0 {
        return Err("Order size too small.".into());
    }

    let mut next = state.clone();
    let order_id = format!("ord-{}-{}", input.symbol, Utc::now().timestamp_millis());
    let should_fill_now = match (input.order_type, input.side) {
        (OrderType::Market, _) => true,
        (OrderType::Limit, OrderSide::Buy) => quote.ask <= price,
        (OrderType::Limit, OrderSide::Sell) => quote.bid >= price,
    };

    match input.side {
        OrderSide::Buy => {
            let cost = round2(qty * price);
            if cost > next.cash + 0.01 {
                return Err(format!(
                    "Not enough Market Coins! Need {} but you have {}.",
                    format_mc(cost, 2),
                    format_mc(next.cash, 2)
                ));
            }
            next.cash = round2((next.cash - cost).max(0.0));
            if should_fill_now {
                let entry = next
                    .positions
                    .entry(input.symbol.clone())
                    .or_insert(Position {
                        symbol: input.symbol.clone(),
                        quantity: 0.0,
                        avg_cost: 0.0,
                    });
                let total_cost = entry.quantity * entry.avg_cost + qty * price;
                entry.quantity = ((entry.quantity + qty) * 10000.0).round() / 10000.0;
                entry.avg_cost = round2(total_cost / entry.quantity.max(1e-6));
            }
        }
        OrderSide::Sell => {
            let held = next
                .positions
                .get(&input.symbol)
                .map(|p| p.quantity)
                .unwrap_or(0.0);
            if held <= 0.0 {
                return Err(format!("You don't own any {} to sell yet!", input.symbol));
            }
            let sell_qty = qty.min(held);
            if should_fill_now {
                let proceeds = round2(sell_qty * price);
                if let Some(pos) = next.positions.get_mut(&input.symbol) {
                    let pnl = round2((price - pos.avg_cost) * sell_qty);
                    next.realized_pnl = round2(next.realized_pnl + pnl);
                    pos.quantity = ((pos.quantity - sell_qty) * 10000.0).round() / 10000.0;
                }
                if next
                    .positions
                    .get(&input.symbol)
                    .map(|p| p.quantity <= 0.0001)
                    .unwrap_or(false)
                {
                    next.positions.remove(&input.symbol);
                }
                next.cash = round2(next.cash + proceeds);
            }
        }
    }

    let ord = Order {
        id: order_id,
        symbol: input.symbol,
        side: input.side,
        order_type: input.order_type,
        quantity: qty,
        limit_price: input.limit_price,
        fill_price: if should_fill_now { Some(price) } else { None },
        status: if should_fill_now {
            OrderStatus::Filled
        } else {
            OrderStatus::Open
        },
        thesis_tag: input.thesis_tag,
        thesis_note: input.thesis_note,
        created_at: Utc::now().to_rfc3339(),
    };
    next.orders.insert(0, ord.clone());
    Ok((next, ord))
}

pub fn cancel_order(state: &SimState, order_id: &str) -> SimState {
    let mut next = state.clone();
    for ord in &mut next.orders {
        if ord.id == order_id && ord.status == OrderStatus::Open {
            ord.status = OrderStatus::Canceled;
            if ord.side == OrderSide::Buy {
                let refund = round2(ord.quantity * ord.limit_price.unwrap_or(0.0));
                next.cash = round2(next.cash + refund);
            }
        }
    }
    next
}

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

    let equity = round2(state.cash + invested_value);
    let total_return_mc = round2(equity - state.starting_cash);
    let total_return_pct = if state.starting_cash > 0.0 {
        round2((total_return_mc / state.starting_cash) * 100.0)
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
        cash: round2(state.cash),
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
