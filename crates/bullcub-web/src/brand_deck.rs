use crate::price_chart::PriceChart;
use crate::state::{AppCtx, OrderRequest};
use bullcub_core::{
    asset_universe, build_mini_sparkline_path, format_mc, get_brand_visual, get_kid_speed_vibe,
    get_or_create_asset_def, get_stat_card, AssetType, ChartRange, OhlcvBar, OrderSide,
    OrderStatus, OrderType,
};
use gloo_net::http::Request;
use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

#[derive(serde::Deserialize)]
struct BarsResponse {
    bars: Vec<OhlcvBar>,
}

const REASON_TAGS: &[&str] = &[
    "Index Basket",
    "I Use This Brand",
    "Steady Profits",
    "Long-Term Growth",
    "Balancing Risk",
];

#[component]
pub fn BrandDeckTab() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let search_q = RwSignal::new(String::new());
    let category = RwSignal::new("ALL".to_string());

    // Brand Studio state
    let chart_range = RwSignal::new(ChartRange::M1);
    let candles_mode = RwSignal::new(false);
    let order_side = RwSignal::new(OrderSide::Buy);
    let order_type = RwSignal::new(OrderType::Market);
    let mc_input = RwSignal::new("500".to_string());
    let limit_input = RwSignal::new(String::new());
    let thesis_tag = RwSignal::new("Index Basket".to_string());
    let thesis_note = RwSignal::new(String::new());
    let order_err = RwSignal::new(None::<String>);

    let all_assets = Memo::new(move |_| {
        let mut list = asset_universe();
        for c in ctx.custom_assets.get() {
            if !list.iter().any(|a| a.symbol == c.symbol) {
                list.push(c);
            }
        }
        list
    });

    // Chart bars come from the server (the market's random seed is secret).
    // Refetch when the symbol, range, or market tick changes.
    let bars = RwSignal::new(Vec::<OhlcvBar>::new());
    Effect::new(move |_| {
        let sym = ctx.selected_symbol.get();
        let range = chart_range.get();
        let _tick = ctx.quotes.with(|q| q.get(&sym).map(|q| q.tick));
        spawn_local(async move {
            let url = format!("/api/market/bars?symbol={sym}&range={}", range.as_str());
            if let Ok(resp) = Request::get(&url).send().await {
                if let Ok(r) = resp.json::<BarsResponse>().await {
                    if ctx.selected_symbol.get_untracked() == sym && chart_range.get_untracked() == range {
                        bars.set(r.bars);
                    }
                }
            }
        });
    });
    let bars_sig = Signal::derive(move || bars.get());
    let submitting = RwSignal::new(false);

    let active_symbol_sig = Signal::derive(move || ctx.selected_symbol.get());
    let is_pos_sig = Signal::derive(move || {
        let sym = ctx.selected_symbol.get();
        ctx.quotes
            .get()
            .get(&sym)
            .map(|q| q.change_pct >= 0.0)
            .unwrap_or(true)
    });
    let avg_cost_sig = Signal::derive(move || {
        let sym = ctx.selected_symbol.get();
        ctx.sim_state
            .get()
            .positions
            .get(&sym)
            .map(|p| p.avg_cost)
    });

    view! {
        <div>
            <Show
                when=move || !ctx.studio_open.get()
                fallback=move || {
                    let sym = ctx.selected_symbol.get();
                    let asset = get_or_create_asset_def(&sym);
                    let visual = get_brand_visual(&asset);
                    let (vibe_emoji, vibe_label, vibe_tone) = get_kid_speed_vibe(asset.beta);

                    let submit_order = move |_| {
                        if submitting.get_untracked() {
                            return;
                        }
                        order_err.set(None);
                        let cur_sym = ctx.selected_symbol.get_untracked();
                        let amt: f64 = mc_input.get_untracked().trim().parse().unwrap_or(0.0);
                        let lim: Option<f64> = if order_type.get_untracked() == OrderType::Limit {
                            limit_input.get_untracked().trim().parse().ok()
                        } else {
                            None
                        };
                        let tag = thesis_tag.get_untracked();
                        let note = thesis_note.get_untracked().trim().to_string();
                        let req = OrderRequest {
                            symbol: cur_sym.clone(),
                            side: order_side.get_untracked(),
                            order_type: order_type.get_untracked(),
                            mc_amount: amt,
                            limit_price: lim,
                            thesis_tag: tag.clone(),
                            thesis_note: note.clone(),
                        };
                        submitting.set(true);
                        spawn_local(async move {
                            let res = ctx.submit_order(req).await;
                            submitting.set(false);
                            let ord = match res {
                                Err(e) => {
                                    order_err.set(Some(e));
                                    return;
                                }
                                Ok(o) => o,
                            };
                            let filled_count = ctx
                                .sim_state
                                .get_untracked()
                                .orders
                                .iter()
                                .filter(|o| o.status == OrderStatus::Filled)
                                .count();
                            let mut bonus_stars = 25u32;
                            if note.len() >= 5 {
                                bonus_stars += 30;
                            }
                            if ord.order_type == OrderType::Limit {
                                bonus_stars += 25;
                            }
                            let earned_chest = ord.status == OrderStatus::Filled && filled_count % 2 == 1;
                            ctx.game_meta.update(|m| {
                                m.cub_stars += bonus_stars;
                                if earned_chest {
                                    m.chests_ready += 1;
                                }
                            });

                            if note.len() >= 2 {
                                let side_str = if ord.side == OrderSide::Buy { "BUY" } else { "SELL" };
                                ctx.post_reflection(cur_sym.clone(), side_str.into(), tag, note);
                            }
                            thesis_note.set(String::new());
                            ctx.pop_confetti();
                            let chest_txt = if earned_chest { " + 1 Star Chest!" } else { "" };
                            let msg = match ord.fill_price {
                                Some(px) => {
                                    let verb = if ord.side == OrderSide::Buy { "Locked in" } else { "Cashed out" };
                                    format!("{verb} {} @ {} (+{bonus_stars} ★{chest_txt})", ord.symbol, format_mc(px, 2))
                                }
                                None => format!(
                                    "Target order set for {} @ {} (+{bonus_stars} ★)",
                                    ord.symbol,
                                    format_mc(ord.limit_price.unwrap_or(0.0), 2)
                                ),
                            };
                            ctx.show_toast(msg);
                            ctx.refresh_room();
                        });
                    };

                    view! {
                        <div class="stack">
                            <div style="display:flex;justify-content:space-between;align-items:center;gap:10px;flex-wrap:wrap">
                                <button
                                    id="back-to-shop-btn"
                                    type="button"
                                    class="btn-secondary"
                                    on:click=move |_| ctx.studio_open.set(false)
                                >
                                    "← Back to Brand Deck"
                                </button>
                                <span class=format!("duo-vibe-chip {vibe_tone}") style="font-size:13px;padding:6px 12px">
                                    {vibe_emoji} " " {vibe_label} " Speed"
                                </span>
                            </div>

                            <div class="duo-studio-grid">
                                <section class="stack">
                                    <div class="panel">
                                        <div class="chart-header">
                                            <div style="display:flex;align-items:center;gap:12px">
                                                <span class="duo-brand-icon" style=format!("background:{};width:54px;height:54px;font-size:28px", visual.bg)>
                                                    {visual.emoji}
                                                </span>
                                                <div>
                                                    <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap">
                                                        <h1 style="margin:0;font-size:22px;font-weight:800">{visual.short_name.clone()}</h1>
                                                        <span class="meta-tag mono">{asset.symbol.clone()}</span>
                                                        {(asset.asset_type == AssetType::Etf).then(|| view! {
                                                            <span class="etf-tag">"Safety Basket"</span>
                                                        })}
                                                    </div>
                                                    <div style="font-size:13.5px;font-weight:600;color:var(--text-secondary);margin-top:2px">
                                                        {asset.kid_tagline.clone()}
                                                    </div>
                                                </div>
                                            </div>

                                            <div style="text-align:right">
                                                {move || {
                                                    let s = ctx.selected_symbol.get();
                                                    let q = ctx.quotes.get().get(&s).cloned();
                                                    match q {
                                                        Some(q) => view! {
                                                            <div>
                                                                <div class="asset-price-hero">{format_mc(q.price, 2)}</div>
                                                                <span class={if q.change_pct >= 0.0 { "change-badge gain" } else { "change-badge loss" }}>
                                                                    {format!("{}{:.2}% today", if q.change_pct >= 0.0 { "+" } else { "" }, q.change_pct)}
                                                                </span>
                                                            </div>
                                                        }.into_any(),
                                                        None => view! { <div class="asset-price-hero">"—"</div> }.into_any(),
                                                    }
                                                }}
                                            </div>
                                        </div>

                                        <div class="chart-toolbar">
                                            <div class="segmented" role="group" aria-label="Chart timeframe">
                                                {[ChartRange::D1, ChartRange::W1, ChartRange::M1, ChartRange::M3, ChartRange::Y1].into_iter().map(|r| {
                                                    view! {
                                                        <button
                                                            type="button"
                                                            class=move || if chart_range.get() == r { "seg-btn active" } else { "seg-btn" }
                                                            on:click=move |_| chart_range.set(r)
                                                        >
                                                            {r.as_str()}
                                                        </button>
                                                    }
                                                }).collect_view()}
                                            </div>
                                            <div class="segmented">
                                                <button
                                                    type="button"
                                                    class=move || if !candles_mode.get() { "seg-btn active" } else { "seg-btn" }
                                                    on:click=move |_| candles_mode.set(false)
                                                >
                                                    "Line"
                                                </button>
                                                <button
                                                    type="button"
                                                    class=move || if candles_mode.get() { "seg-btn active" } else { "seg-btn" }
                                                    on:click=move |_| candles_mode.set(true)
                                                >
                                                    "Candles"
                                                </button>
                                            </div>
                                        </div>

                                        <div class="chart-container" style="padding:12px 16px">
                                            <PriceChart
                                                bars=bars_sig
                                                candles_mode=candles_mode
                                                is_positive=is_pos_sig
                                                avg_cost=avg_cost_sig
                                                symbol=active_symbol_sig
                                            />
                                        </div>

                                        <div class="stats-grid">
                                            <div class="stat-cell">
                                                <div class="stat-label">"Speed Vibe"</div>
                                                <div class="stat-value">{vibe_emoji} " " {vibe_label}</div>
                                            </div>
                                            <div class="stat-cell">
                                                <div class="stat-label">{move || format!("{} Low / High", chart_range.get().as_str())}</div>
                                                <div class="stat-value" style="font-size:13px">
                                                    {move || {
                                                        let b = bars.get();
                                                        let lo = b.iter().map(|x| x.low).fold(f64::MAX, f64::min);
                                                        let hi = b.iter().map(|x| x.high).fold(f64::MIN, f64::max);
                                                        if b.is_empty() { "…".to_string() } else { format!("{lo:.0}–{hi:.0} MC") }
                                                    }}
                                                </div>
                                            </div>
                                            <div class="stat-cell">
                                                <div class="stat-label">"Dividend Share"</div>
                                                <div class="stat-value">{format!("{:.2}%", asset.dividend_yield)}</div>
                                            </div>
                                            <div class="stat-cell">
                                                <div class="stat-label">"Sector"</div>
                                                <div class="stat-value" style="font-size:13px">{asset.sector.clone()}</div>
                                            </div>
                                        </div>

                                        <div style="padding:0 18px 18px">
                                            <div class="helper-box" style="font-size:13px;color:var(--text-primary)">
                                                <strong>"Quick Intel: "</strong> {asset.summary.clone()}
                                            </div>
                                        </div>
                                    </div>
                                </section>

                                // Right Column: Sticky Order Ticket (Buy / Sell + Live Preview + "Why?")
                                <aside class="panel order-ticket">
                                    <div class="side-tabs">
                                        <button
                                            type="button"
                                            class=move || if order_side.get() == OrderSide::Buy { "side-tab buy active" } else { "side-tab buy" }
                                            on:click=move |_| order_side.set(OrderSide::Buy)
                                        >
                                            "Buy (Draft)"
                                        </button>
                                        <button
                                            type="button"
                                            class=move || if order_side.get() == OrderSide::Sell { "side-tab sell active" } else { "side-tab sell" }
                                            on:click=move |_| order_side.set(OrderSide::Sell)
                                        >
                                            "Sell (Cash Out)"
                                        </button>
                                    </div>

                                    <div class="ticket-body">
                                        <div style="display:flex;justify-content:space-between;align-items:center;gap:8px">
                                            <h2 class="panel-title">{format!("Draft {}", asset.symbol)}</h2>
                                            <span class="mono" style="font-size:12px;font-weight:700;color:var(--duo-green-dark)">
                                                {move || format!("Cash: {}", format_mc(ctx.metrics().cash, 0))}
                                            </span>
                                        </div>

                                        <div style="display:flex;gap:6px">
                                            <button
                                                type="button"
                                                class=move || if order_type.get() == OrderType::Market { "pill-btn active" } else { "pill-btn" }
                                                style="flex:1"
                                                on:click=move |_| order_type.set(OrderType::Market)
                                            >
                                                "Instant Fill"
                                            </button>
                                            <button
                                                type="button"
                                                class=move || if order_type.get() == OrderType::Limit { "pill-btn active" } else { "pill-btn" }
                                                style="flex:1"
                                                on:click=move |_| {
                                                    order_type.set(OrderType::Limit);
                                                    if limit_input.get_untracked().is_empty() {
                                                        if let Some(q) = ctx.quotes.get_untracked().get(&ctx.selected_symbol.get_untracked()) {
                                                            limit_input.set(format!("{:.2}", q.price));
                                                        }
                                                    }
                                                }
                                            >
                                                "Target Sniper"
                                            </button>
                                        </div>

                                        <div class="field-group">
                                            <label class="field-label" for="order-mc-input">
                                                "Amount in Virtual Market Coins (MC)"
                                            </label>
                                            <input
                                                id="order-mc-input"
                                                type="number"
                                                class="field-input mono"
                                                prop:value=move || mc_input.get()
                                                on:input=move |ev| mc_input.set(event_target_value(&ev))
                                            />
                                            <div style="display:flex;gap:6px;flex-wrap:wrap;margin-top:2px">
                                                {["250", "500", "1000", "2000"].into_iter().map(|preset| view! {
                                                    <button
                                                        type="button"
                                                        class="pill-btn mono"
                                                        on:click=move |_| mc_input.set(preset.to_string())
                                                    >
                                                        {preset} " MC"
                                                    </button>
                                                }).collect_view()}
                                                {move || {
                                                    let is_sell = order_side.get() == OrderSide::Sell;
                                                    let s = ctx.selected_symbol.get();
                                                    let held_val = ctx.sim_state.get().positions.get(&s).map(|p| {
                                                        let px = ctx.quotes.get().get(&s).map(|q| q.bid).unwrap_or(p.avg_cost);
                                                        (p.quantity * px).ceil()
                                                    });
                                                    (is_sell && held_val.is_some()).then(|| {
                                                        let all_val = held_val.unwrap_or(0.0);
                                                        view! {
                                                            <button
                                                                type="button"
                                                                class="pill-btn mono"
                                                                on:click=move |_| mc_input.set(format!("{all_val:.0}"))
                                                            >
                                                                "Sell All"
                                                            </button>
                                                        }
                                                    })
                                                }}
                                            </div>
                                        </div>

                                        <Show when=move || order_type.get() == OrderType::Limit>
                                            <div class="field-group">
                                                <label class="field-label" for="order-limit-input">
                                                    "Target Limit Price (MC)"
                                                </label>
                                                <input
                                                    id="order-limit-input"
                                                    type="number"
                                                    step="0.01"
                                                    class="field-input mono"
                                                    prop:value=move || limit_input.get()
                                                    on:input=move |ev| limit_input.set(event_target_value(&ev))
                                                />
                                            </div>
                                        </Show>

                                        // Live Order Preview
                                        {move || {
                                            let s = ctx.selected_symbol.get();
                                            let side = order_side.get();
                                            let otype = order_type.get();
                                            let amt = mc_input.get().trim().parse::<f64>().unwrap_or(0.0).max(0.0);
                                            let q = ctx.quotes.get().get(&s).cloned();
                                            let market_px = q.as_ref().map(|x| if side == OrderSide::Buy { x.ask } else { x.bid }).unwrap_or(0.0);
                                            let exec_px = if otype == OrderType::Limit {
                                                limit_input.get().trim().parse::<f64>().ok().filter(|p| *p > 0.0).unwrap_or(market_px)
                                            } else {
                                                market_px
                                            };
                                            let est_slices = if exec_px > 0.0 { amt / exec_px } else { 0.0 };
                                            let cash = ctx.metrics().cash;
                                            let held_qty = ctx.sim_state.get().positions.get(&s).map(|p| p.quantity).unwrap_or(0.0);
                                            let price_label = match (otype, side) {
                                                (OrderType::Limit, _) => "Target Price",
                                                (OrderType::Market, OrderSide::Buy) => "Est. Fill (Ask)",
                                                (OrderType::Market, OrderSide::Sell) => "Est. Fill (Bid)",
                                            };
                                            view! {
                                                <div class="order-summary">
                                                    <div class="summary-line">
                                                        <span>{price_label}</span>
                                                        <span class="mono" style="font-weight:700;color:var(--text-primary)">
                                                            {if exec_px > 0.0 { format_mc(exec_px, 2) } else { "—".to_string() }}
                                                        </span>
                                                    </div>
                                                    <div class="summary-line">
                                                        <span>"Est. Slices"</span>
                                                        <span class="mono" style="font-weight:700;color:var(--text-primary)">
                                                            {format!("{est_slices:.3} shares")}
                                                        </span>
                                                    </div>
                                                    <div class="summary-line total">
                                                        <span>{if side == OrderSide::Buy { "Cash After Order" } else { "Slices Owned" }}</span>
                                                        <span class="mono">
                                                            {if side == OrderSide::Buy {
                                                                format_mc((cash - amt).max(0.0), 2)
                                                            } else {
                                                                format!("{held_qty:.3} shares")
                                                            }}
                                                        </span>
                                                    </div>
                                                </div>
                                            }
                                        }}

                                        <div class="field-group">
                                            <label class="field-label" for="order-thesis-note">
                                                "Why This Pick? (+30 ★ Bonus)"
                                            </label>
                                            <div style="display:flex;gap:6px;flex-wrap:wrap">
                                                {REASON_TAGS.iter().map(|&tag| view! {
                                                    <button
                                                        type="button"
                                                        class=move || if thesis_tag.get() == tag { "pill-btn active" } else { "pill-btn" }
                                                        on:click=move |_| thesis_tag.set(tag.to_string())
                                                    >
                                                        {tag}
                                                    </button>
                                                }).collect_view()}
                                            </div>
                                            <input
                                                id="order-thesis-note"
                                                type="text"
                                                class="field-input"
                                                placeholder="e.g., Grabbing SPY so 500 companies protect my bag..."
                                                prop:value=move || thesis_note.get()
                                                on:input=move |ev| thesis_note.set(event_target_value(&ev))
                                            />
                                        </div>

                                        {move || order_err.get().map(|err| view! {
                                            <div class="alert-box warn">{err}</div>
                                        })}

                                        <button
                                            id="place-order-submit-btn"
                                            type="button"
                                            class=move || if order_side.get() == OrderSide::Buy { "duo-btn-green" } else { "duo-btn-pink" }
                                            style="width:100%"
                                            disabled=move || submitting.get()
                                            on:click=submit_order
                                        >
                                            {move || {
                                                let s = ctx.selected_symbol.get();
                                                if order_side.get() == OrderSide::Buy {
                                                    format!("⚡ Confirm {s} Buy")
                                                } else {
                                                    format!("💸 Confirm {s} Sell")
                                                }
                                            }}
                                        </button>
                                    </div>
                                </aside>
                            </div>
                        </div>
                    }
                }
            >
                // Brand Deck Grid View
                <div>
                    <div class="duo-unit-banner blue">
                        <div>
                            <div class="duo-unit-kicker">"BRAND DECK · STOCKS & INDEX BASKETS"</div>
                            <h1 class="duo-unit-title">"Build Your Balanced Squad."</h1>
                        </div>
                        <button
                            type="button"
                            class="duo-guide-btn"
                            on:click=move |_| ctx.open_brand("SPY")
                        >
                            "🛡️ Grab 500-Company Basket (SPY)"
                        </button>
                    </div>

                    <div class="duo-weather-card sunny">
                        <div style="display:flex;align-items:center;gap:12px">
                            <span style="font-size:28px">"🔥"</span>
                            <div>
                                <div style="font-family:var(--font-display);font-size:15.5px;font-weight:800">
                                    "Market Vibe: Live 24/7 Rust Engine"
                                </div>
                                <div style="font-size:13px;font-weight:600;color:var(--text-secondary)">
                                    "Tap any brand card to see its live chart & make your pick."
                                </div>
                            </div>
                        </div>
                        <span class="meta-tag">"🧊 Chill · ⚡ Spicy · 🔥 Chaos"</span>
                    </div>

                    <div style="position:relative;margin-bottom:12px">
                        <input
                            id="brand-search-input"
                            type="text"
                            class="field-input"
                            style="font-size:15px"
                            placeholder="🔍 Search Roblox, Nike, SPY, or any US ticker..."
                            prop:value=move || search_q.get()
                            on:input=move |ev| search_q.set(event_target_value(&ev))
                        />
                    </div>

                    {move || {
                        let q = search_q.get().trim().to_uppercase();
                        let valid_custom = !q.is_empty()
                            && q.len() <= 6
                            && q.chars().all(|c| c.is_ascii_alphanumeric() || c == '.')
                            && !all_assets.get().iter().any(|a| a.symbol == q);
                        valid_custom.then(|| {
                            let cand = q.clone();
                            view! {
                                <button
                                    type="button"
                                    class="duo-btn-blue"
                                    style="width:100%;margin-bottom:14px"
                                    on:click=move |_| ctx.open_brand(&cand)
                                >
                                    {format!("+ Pull Up Custom Ticker “{q}”")}
                                </button>
                            }
                        })
                    }}

                    <div class="duo-cat-strip">
                        {[
                            ("ALL", "All", "⚡"),
                            ("BASKETS", "Legendary Tanks", "🛡️"),
                            ("GAMING", "Gaming & Media", "🎮"),
                            ("TECH", "Mythic Tech", "💻"),
                            ("EVERYDAY", "Support Brands", "👟"),
                            ("CALM", "Chill Picks", "🧊"),
                            ("OWNED", "My Squad", "🎒"),
                        ].into_iter().map(|(id, label, emoji)| {
                            let id_s = id.to_string();
                            let id_click = id_s.clone();
                            view! {
                                <button
                                    type="button"
                                    class=move || if category.get() == id_s { "duo-cat-pill active" } else { "duo-cat-pill" }
                                    on:click=move |_| category.set(id_click.clone())
                                >
                                    <span>{emoji}</span>
                                    <span>{label}</span>
                                </button>
                            }
                        }).collect_view()}
                    </div>

                    <div class="duo-brand-grid">
                        {move || {
                            let q_str = search_q.get().trim().to_lowercase();
                            let cat = category.get();
                            let quotes = ctx.quotes.get();
                            let positions = ctx.sim_state.get().positions;

                            all_assets.get().into_iter().filter(|a| {
                                let match_q = q_str.is_empty()
                                    || a.symbol.to_lowercase().contains(&q_str)
                                    || a.name.to_lowercase().contains(&q_str)
                                    || a.kid_tagline.to_lowercase().contains(&q_str);
                                if !match_q { return false; }
                                match cat.as_str() {
                                    "BASKETS" => a.asset_type == AssetType::Etf,
                                    "GAMING" => a.sector == "Gaming & Fun" || a.sector == "Entertainment",
                                    "TECH" => a.sector == "Tech & Gadgets" || a.sector == "Semiconductors",
                                    "EVERYDAY" => a.sector == "Food & Drinks" || a.sector == "Shopping" || a.sector == "Fashion & Sports",
                                    "CALM" => a.beta <= 0.95,
                                    "OWNED" => positions.contains_key(&a.symbol),
                                    _ => true,
                                }
                            }).map(|asset| {
                                let visual = get_brand_visual(&asset);
                                let (vibe_emoji, vibe_label, vibe_tone) = get_kid_speed_vibe(asset.beta);
                                let q = quotes.get(&asset.symbol);
                                let change_pct = q.map(|x| x.change_pct).unwrap_or(0.0);
                                let price = q.map(|x| x.price).unwrap_or(asset.base_price);
                                let card = get_stat_card(&asset, change_pct);
                                let up = change_pct >= 0.0;
                                let owned = positions.contains_key(&asset.symbol);
                                let spark = build_mini_sparkline_path(&asset.symbol, change_pct);
                                let sym_click = asset.symbol.clone();
                                let card_id = format!("brand-card-{}", asset.symbol);

                                view! {
                                    <button
                                        id=card_id
                                        type="button"
                                        class=if owned { "duo-brand-card owned" } else { "duo-brand-card" }
                                        on:click=move |_| ctx.open_brand(&sym_click)
                                    >
                                        <div class="duo-brand-banner" style=format!("background:{}", visual.gradient)>
                                            <span class="duo-brand-icon">{visual.emoji}</span>
                                            <span class=format!("duo-vibe-chip {vibe_tone}")>
                                                {vibe_emoji} " " {vibe_label}
                                            </span>
                                        </div>

                                        <div class="duo-brand-body">
                                            <div class="stat-card-rarity-row">
                                                <div style="display:flex;align-items:center;gap:6px;flex-wrap:wrap">
                                                    <span
                                                        class="stat-card-rarity-pill"
                                                        style=format!("background:{};color:{}", card.tier_color, card.tier_text)
                                                    >
                                                        {card.tier}
                                                    </span>
                                                    {owned.then(|| view! { <span class="in-squad-pill">"✓ In Squad"</span> })}
                                                </div>
                                                <span class="stat-card-role-label">{card.role}</span>
                                            </div>

                                            <div>
                                                <div class="duo-brand-name">
                                                    {visual.short_name} " "
                                                    <span class="mono" style="font-size:11.5px;font-weight:700;color:var(--text-muted)">
                                                        {asset.symbol}
                                                    </span>
                                                </div>
                                                <div class="duo-brand-tagline">{asset.kid_tagline}</div>
                                            </div>

                                            <div class="stat-card-mini-stats">
                                                <div class="stat-card-stat-pill">
                                                    <div class="stat-card-stat-head"><span>"Hype"</span><span>{card.hype}</span></div>
                                                    <div class="stat-card-stat-bar"><span style=format!("width:{}%;background:#e11d48", card.hype) /></div>
                                                </div>
                                                <div class="stat-card-stat-pill">
                                                    <div class="stat-card-stat-head"><span>"Shield"</span><span>{card.shield}</span></div>
                                                    <div class="stat-card-stat-bar"><span style=format!("width:{}%;background:#0284c7", card.shield) /></div>
                                                </div>
                                                <div class="stat-card-stat-pill">
                                                    <div class="stat-card-stat-head"><span>"Clutch"</span><span>{card.clutch}</span></div>
                                                    <div class="stat-card-stat-bar"><span style=format!("width:{}%;background:#16a34a", card.clutch) /></div>
                                                </div>
                                            </div>

                                            <div class="duo-brand-footer">
                                                <div>
                                                    <div class="duo-brand-price">{format_mc(price, 0)}</div>
                                                    <span class=if up { "change-badge gain" } else { "change-badge loss" } style="margin-top:3px">
                                                        {format!("{}{:.2}%", if up { "+" } else { "" }, change_pct)}
                                                    </span>
                                                </div>
                                                <svg width="82" height="30" viewBox="0 0 82 30" aria-hidden="true">
                                                    <path
                                                        d=spark
                                                        fill="none"
                                                        stroke=if up { "#16a34a" } else { "#e11d48" }
                                                        stroke-width="2.8"
                                                        stroke-linecap="round"
                                                        stroke-linejoin="round"
                                                    />
                                                </svg>
                                            </div>
                                        </div>
                                    </button>
                                }
                            }).collect_view()
                        }}
                    </div>
                </div>
            </Show>
        </div>
    }
}
