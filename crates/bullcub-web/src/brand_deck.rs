use crate::price_chart::PriceChart;
use crate::state::AppCtx;
use bullcub_core::{
    asset_universe, build_mini_sparkline_path, format_mc, generate_simulated_bars,
    get_brand_visual, get_brawler_profile, get_kid_speed_vibe, get_or_create_asset_def,
    place_order, AssetType, ChartRange, OrderSide, OrderStatus, OrderType, PlaceOrderInput,
};
use leptos::prelude::*;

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

    let bars_sig = Signal::derive(move || {
        let sym = ctx.selected_symbol.get();
        let range = chart_range.get();
        let now_ms = js_sys::Date::now() as i64;
        let anchor = ctx.quotes.get().get(&sym).map(|q| q.price);
        generate_simulated_bars(&sym, range, now_ms, anchor)
    });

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
                        order_err.set(None);
                        let cur_sym = ctx.selected_symbol.get_untracked();
                        let q_map = ctx.quotes.get_untracked();
                        let Some(q) = q_map.get(&cur_sym) else {
                            order_err.set(Some("Quote loading...".into()));
                            return;
                        };
                        let amt: f64 = mc_input.get_untracked().trim().parse().unwrap_or(0.0);
                        let lim: Option<f64> = if order_type.get_untracked() == OrderType::Limit {
                            limit_input.get_untracked().trim().parse().ok()
                        } else {
                            None
                        };
                        let tag = thesis_tag.get_untracked();
                        let note = thesis_note.get_untracked().trim().to_string();

                        let res = place_order(
                            &ctx.sim_state.get_untracked(),
                            PlaceOrderInput {
                                symbol: cur_sym.clone(),
                                side: order_side.get_untracked(),
                                order_type: order_type.get_untracked(),
                                mc_amount: amt,
                                limit_price: lim,
                                thesis_tag: tag.clone(),
                                thesis_note: note.clone(),
                            },
                            q,
                        );

                        match res {
                            Err(e) => order_err.set(Some(e)),
                            Ok((next_state, ord)) => {
                                let filled_count = next_state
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
                                let earned_drop = if filled_count % 2 == 1 { 1u32 } else { 0u32 };

                                ctx.sim_state.set(next_state);
                                ctx.game_meta.update(|m| {
                                    m.cub_stars += bonus_stars;
                                    m.starr_drops_ready += earned_drop;
                                });

                                if note.len() >= 2 {
                                    let side_str = if ord.side == OrderSide::Buy { "BUY" } else { "SELL" };
                                    ctx.post_reflection(cur_sym.clone(), side_str.into(), tag, note);
                                }
                                thesis_note.set(String::new());
                                ctx.pop_confetti();
                                let verb = if ord.side == OrderSide::Buy { "Locked in" } else { "Cashed out" };
                                let drop_txt = if earned_drop > 0 { " + 1 Starr Drop!" } else { "" };
                                ctx.show_toast(format!(
                                    "{verb} {} @ {} (+{bonus_stars} ★{drop_txt})",
                                    ord.symbol,
                                    format_mc(ord.fill_price.unwrap_or(q.price), 2)
                                ));
                                ctx.fetch_classroom_sync();
                            }
                        }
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
                                                <div class="stat-label">"1-Year Low / High"</div>
                                                <div class="stat-value" style="font-size:13px">
                                                    {format!("{:.0}–{:.0} MC", asset.week52_low, asset.week52_high)}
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

                                // Right Column: Order Ticket (Buy / Sell + Mandatory "Why?" Hot Take)
                                <aside class="panel panel-pad" style="align-self:start">
                                    <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:12px">
                                        <h2 class="panel-title">{format!("Draft {}", asset.symbol)}</h2>
                                        <span class="mono" style="font-size:12px;font-weight:700;color:var(--duo-green-dark)">
                                            {move || format!("Cash: {}", format_mc(ctx.sim_state.get().cash, 0))}
                                        </span>
                                    </div>

                                    <div class="segmented" style="width:100%;display:grid;grid-template-columns:1fr 1fr;margin-bottom:12px">
                                        <button
                                            type="button"
                                            class=move || if order_side.get() == OrderSide::Buy { "seg-btn active" } else { "seg-btn" }
                                            on:click=move |_| order_side.set(OrderSide::Buy)
                                        >
                                            "Buy (Draft)"
                                        </button>
                                        <button
                                            type="button"
                                            class=move || if order_side.get() == OrderSide::Sell { "seg-btn active" } else { "seg-btn" }
                                            on:click=move |_| order_side.set(OrderSide::Sell)
                                        >
                                            "Sell (Cash Out)"
                                        </button>
                                    </div>

                                    <div style="display:flex;gap:6px;margin-bottom:12px">
                                        <button
                                            type="button"
                                            class=move || if order_type.get() == OrderType::Market { "pill-btn active" } else { "pill-btn" }
                                            on:click=move |_| order_type.set(OrderType::Market)
                                        >
                                            "Instant Fill"
                                        </button>
                                        <button
                                            type="button"
                                            class=move || if order_type.get() == OrderType::Limit { "pill-btn active" } else { "pill-btn" }
                                            on:click=move |_| {
                                                order_type.set(OrderType::Limit);
                                                if limit_input.get_untracked().is_empty() {
                                                    if let Some(q) = ctx.quotes.get_untracked().get(&ctx.selected_symbol.get_untracked()) {
                                                        limit_input.set(format!("{:.2}", q.price));
                                                    }
                                                }
                                            }
                                        >
                                            "Target Price Sniper"
                                        </button>
                                    </div>

                                    <label style="display:block;font-size:12px;font-weight:700;color:var(--text-secondary);margin-bottom:4px">
                                        "Amount in Virtual Market Coins (MC)"
                                    </label>
                                    <input
                                        id="order-mc-input"
                                        type="number"
                                        class="field-input mono"
                                        prop:value=move || mc_input.get()
                                        on:input=move |ev| mc_input.set(event_target_value(&ev))
                                    />

                                    <div style="display:flex;gap:6px;flex-wrap:wrap;margin:8px 0 12px">
                                        {["250", "500", "1000", "2000"].into_iter().map(|preset| view! {
                                            <button
                                                type="button"
                                                class="pill-btn mono"
                                                on:click=move |_| mc_input.set(preset.to_string())
                                            >
                                                {preset} " MC"
                                            </button>
                                        }).collect_view()}
                                    </div>

                                    <Show when=move || order_type.get() == OrderType::Limit>
                                        <div style="margin-bottom:12px">
                                            <label style="display:block;font-size:12px;font-weight:700;color:var(--text-secondary);margin-bottom:4px">
                                                "Target Limit Price (MC)"
                                            </label>
                                            <input
                                                type="number"
                                                step="0.01"
                                                class="field-input mono"
                                                prop:value=move || limit_input.get()
                                                on:input=move |ev| limit_input.set(event_target_value(&ev))
                                            />
                                        </div>
                                    </Show>

                                    <label style="display:block;font-size:12px;font-weight:700;color:var(--text-secondary);margin-bottom:6px">
                                        "Why This Pick? (+30 ★ Bonus for Hot Take!)"
                                    </label>
                                    <div style="display:flex;gap:6px;flex-wrap:wrap;margin-bottom:8px">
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

                                    {move || order_err.get().map(|err| view! {
                                        <div class="alert-box warn" style="margin-top:10px">{err}</div>
                                    })}

                                    <button
                                        id="place-order-submit-btn"
                                        type="button"
                                        class="duo-btn-green"
                                        style="width:100%;margin-top:14px"
                                        on:click=submit_order
                                    >
                                        {move || {
                                            let s = ctx.selected_symbol.get();
                                            if order_side.get() == OrderSide::Buy {
                                                format!("⚡ Lock In {s} Order")
                                            } else {
                                                format!("💸 Cash Out {s}")
                                            }
                                        }}
                                    </button>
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
                            <div class="duo-unit-kicker">"BRAND DECK · BRAWLER RARITY ROSTER"</div>
                            <h1 class="duo-unit-title">"Draft Your Squad. No NPC Picks."</h1>
                        </div>
                        <button
                            type="button"
                            class="duo-guide-btn"
                            on:click=move |_| ctx.open_brand("SPY")
                        >
                            "🛡️ Grab Legendary Tank (SPY)"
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
                                    "Tap any Brawler card to inspect its live Rust SVG chart & drop your pick."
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
                            placeholder="🔍 Search Roblox, Nike, NVIDIA, 500 Companies, or type ANY US ticker..."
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
                                let brawler = get_brawler_profile(&asset, change_pct);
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
                                        {owned.then(|| view! { <span class="duo-owned-ribbon">"IN SQUAD"</span> })}

                                        <div class="duo-brand-banner" style=format!("background:{}", visual.gradient)>
                                            <span class="duo-brand-icon">{visual.emoji}</span>
                                            <span class=format!("duo-vibe-chip {vibe_tone}")>
                                                {vibe_emoji} " " {vibe_label}
                                            </span>
                                        </div>

                                        <div class="duo-brand-body">
                                            <div class="brawler-rarity-row">
                                                <span
                                                    class="brawler-rarity-pill"
                                                    style=format!("background:{};color:{}", brawler.rarity_color, brawler.rarity_text)
                                                >
                                                    {brawler.rarity}
                                                </span>
                                                <span class="brawler-role-label">{brawler.role}</span>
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

                                            <div class="brawler-mini-stats">
                                                <div class="brawler-stat-pill">
                                                    <div class="brawler-stat-head"><span>"Hype"</span><span>{brawler.hype}</span></div>
                                                    <div class="brawler-stat-bar"><span style=format!("width:{}%;background:#FF2A85", brawler.hype) /></div>
                                                </div>
                                                <div class="brawler-stat-pill">
                                                    <div class="brawler-stat-head"><span>"Shield"</span><span>{brawler.shield}</span></div>
                                                    <div class="brawler-stat-bar"><span style=format!("width:{}%;background:#00E5FF", brawler.shield) /></div>
                                                </div>
                                                <div class="brawler-stat-pill">
                                                    <div class="brawler-stat-head"><span>"Clutch"</span><span>{brawler.clutch}</span></div>
                                                    <div class="brawler-stat-bar"><span style=format!("width:{}%;background:#78F000", brawler.clutch) /></div>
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
                                                        stroke=if up { "#22c55e" } else { "#f43f5e" }
                                                        stroke-width="3"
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
