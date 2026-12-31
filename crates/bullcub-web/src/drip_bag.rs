use crate::avatar::BullCubAvatar;
use crate::state::AppCtx;
use bullcub_core::{format_mc, locker_items, CosmeticId, OrderSide, OrderStatus};
use leptos::prelude::*;

#[component]
pub fn DripBagTab() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let items = locker_items();

    let level_sig = Signal::derive(move || ctx.progress().level);
    let cosmetic_sig = Signal::derive(move || ctx.game_meta.get().equipped_cosmetic);

    let buy_or_equip = move |id: CosmeticId, cost: u32| {
        let mut toast_msg = None;
        let mut celebrate = false;
        ctx.game_meta.update(|m| {
            if m.unlocked_cosmetics.contains(&id) {
                m.equipped_cosmetic = id;
                toast_msg = Some("Fresh drip equipped!".to_string());
            } else if m.cub_stars >= cost {
                m.cub_stars -= cost;
                m.unlocked_cosmetics.push(id);
                m.equipped_cosmetic = id;
                celebrate = true;
                toast_msg = Some(format!("Unlocked fresh BullCub drip (-{cost} ★)!"));
            }
        });
        if celebrate {
            ctx.pop_confetti();
        }
        if let Some(msg) = toast_msg {
            ctx.show_toast(msg);
        }
    };

    let reset_portfolio = move |_| ctx.reset_portfolio();

    view! {
        <div class="stack">
            <div class="duo-unit-banner gold">
                <div>
                    <div class="duo-unit-kicker">"DRIP BAG · PORTFOLIO & LOCKER"</div>
                    <h1 class="duo-unit-title">"Your Bag, Your Titles, Your Drip."</h1>
                </div>
                <div class="segmented" style="background:rgba(255,255,255,0.22);border:1px solid rgba(255,255,255,0.35)">
                    <button
                        type="button"
                        class=move || if ctx.backpack_subtab.get() == "portfolio" { "seg-btn active" } else { "seg-btn" }
                        on:click=move |_| ctx.backpack_subtab.set("portfolio".into())
                    >
                        "💼 Portfolio"
                    </button>
                    <button
                        type="button"
                        class=move || if ctx.backpack_subtab.get() == "locker" { "seg-btn active" } else { "seg-btn" }
                        on:click=move |_| ctx.backpack_subtab.set("locker".into())
                    >
                        "✨ Drip & Titles"
                    </button>
                </div>
            </div>

            <Show
                when=move || ctx.backpack_subtab.get() == "portfolio"
                fallback=move || {
                    let items_view = items.clone();
                    view! {
                        <div class="stack">
                            // Companion & Locker Cosmetics
                            <div class="panel panel-pad">
                                <div style="display:flex;justify-content:space-between;align-items:center;gap:16px;flex-wrap:wrap;margin-bottom:16px">
                                    <div style="display:flex;align-items:center;gap:14px">
                                        <BullCubAvatar level=level_sig cosmetic=cosmetic_sig size=64 />
                                        <div>
                                            <div style="font-size:11.5px;font-weight:700;color:var(--duo-blue-dark);text-transform:uppercase">
                                                {move || format!("Evolving Companion · PWR {}", ctx.progress().level)}
                                            </div>
                                            <h2 style="margin:2px 0;font-size:18px;font-weight:800">
                                                {move || ctx.progress().title}
                                            </h2>
                                            <div style="font-size:12.5px;color:var(--text-secondary)">
                                                "Spend Cub Stars (★) strictly on cosmetic drip — never affects your Market Coins."
                                            </div>
                                        </div>
                                    </div>
                                    <div class="duo-stat-pill stars" style="font-size:15px;padding:8px 14px">
                                        {move || format!("⭐ {} Cub Stars", ctx.game_meta.get().cub_stars)}
                                    </div>
                                </div>

                                <div class="locker-grid">
                                    {items_view.into_iter().map(|item| {
                                        let id = item.id;
                                        let cost = item.cost_stars;
                                        let static_cosmetic = Signal::derive(move || id);
                                        view! {
                                            <button
                                                type="button"
                                                class=move || if ctx.game_meta.get().equipped_cosmetic == id { "locker-item equipped" } else { "locker-item" }
                                                disabled=move || {
                                                    let m = ctx.game_meta.get();
                                                    !m.unlocked_cosmetics.contains(&id) && m.cub_stars < cost
                                                }
                                                on:click=move |_| buy_or_equip(id, cost)
                                            >
                                                <BullCubAvatar level=level_sig cosmetic=static_cosmetic size=52 />
                                                <div style="font-weight:700;font-size:13px;margin-top:8px">{item.name}</div>
                                                <div style="font-size:11.5px;color:var(--text-muted);margin-bottom:8px">{item.tagline}</div>
                                                {move || {
                                                    let m = ctx.game_meta.get();
                                                    if m.equipped_cosmetic == id {
                                                        view! { <span class="change-badge gain">"Equipped"</span> }.into_any()
                                                    } else if m.unlocked_cosmetics.contains(&id) {
                                                        view! { <span class="meta-tag">"Tap to Equip"</span> }.into_any()
                                                    } else {
                                                        view! { <span class="mono" style="font-size:11.5px;font-weight:700;color:var(--duo-blue-dark)">{format!("🔒 {cost} ★")}</span> }.into_any()
                                                    }
                                                }}
                                            </button>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>

                            // Titles
                            <div class="panel panel-pad">
                                <h2 class="panel-title" style="margin-bottom:4px">"🏆 Titles"</h2>
                                <div class="panel-subtitle" style="margin-bottom:12px">
                                    "Each Star Chest unlocks the next title — show yours off on your profile card!"
                                </div>
                                <div style="display:flex;gap:8px;flex-wrap:wrap">
                                    {move || ctx.game_meta.get().owned_titles.into_iter().map(|t| {
                                        let t_cmp = t.clone();
                                        let t_click = t.clone();
                                        view! {
                                            <button
                                                type="button"
                                                class=move || if ctx.game_meta.get().equipped_title == t_cmp { "duo-cat-pill active" } else { "duo-cat-pill" }
                                                on:click=move |_| {
                                                    let chosen = t_click.clone();
                                                    ctx.game_meta.update(|m| m.equipped_title = chosen.clone());
                                                    ctx.show_toast(format!("Equipped title “{chosen}”!"));
                                                }
                                            >
                                                "“" {t} "”"
                                            </button>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                        </div>
                    }
                }
            >
                // Portfolio Sub-Tab
                <div class="stack">
                    <div class="kpi-grid">
                        <div class="stat-cell">
                            <div class="stat-label">"Total Market Coins"</div>
                            <div class="stat-value">{move || format_mc(ctx.metrics().equity, 2)}</div>
                        </div>
                        <div class="stat-cell">
                            <div class="stat-label">"Safe Cash Reserve"</div>
                            <div class="stat-value">{move || format_mc(ctx.metrics().cash, 2)}</div>
                        </div>
                        <div class="stat-cell">
                            <div class="stat-label">"Invested in Squad"</div>
                            <div class="stat-value">{move || format_mc(ctx.metrics().invested_value, 2)}</div>
                        </div>
                        <div class="stat-cell">
                            <div class="stat-label">"Calm Score"</div>
                            <div class="stat-value">{move || format!("{} / 100", ctx.metrics().calm_score)}</div>
                        </div>
                    </div>

                    // Positions Table
                    <div class="panel panel-pad">
                        <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:12px;flex-wrap:wrap;gap:8px">
                            <h2 class="panel-title">"Active Squad Positions"</h2>
                            <button
                                type="button"
                                class="btn-secondary"
                                disabled=move || ctx.resets_locked.get()
                                on:click=reset_portfolio
                            >
                                {move || if ctx.resets_locked.get() {
                                    "🔒 Resets Locked by Teacher"
                                } else {
                                    "↻ Reset to 10,000 MC"
                                }}
                            </button>
                        </div>

                        {move || {
                            let sim = ctx.sim_state.get();
                            let quotes = ctx.quotes.get();
                            if sim.positions.is_empty() {
                                return view! {
                                    <div style="padding:24px;text-align:center;color:var(--text-muted);font-size:13.5px">
                                        "No brands in your squad yet! Head to Brand Deck to draft your first pick (try SPY!)."
                                    </div>
                                }.into_any();
                            }
                            view! {
                                <div class="table-wrap">
                                    <table class="data-table">
                                        <thead>
                                            <tr>
                                                <th>"Brand"</th>
                                                <th>"Slices"</th>
                                                <th>"Avg Cost"</th>
                                                <th>"Live Price"</th>
                                                <th>"Value"</th>
                                                <th>"P&L"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {sim.positions.values().cloned().map(|pos| {
                                                let px = quotes.get(&pos.symbol).map(|q| q.price).unwrap_or(pos.avg_cost);
                                                let val = pos.quantity * px;
                                                let pnl = (px - pos.avg_cost) * pos.quantity;
                                                let sym_click = pos.symbol.clone();
                                                view! {
                                                    <tr style="cursor:pointer" on:click=move |_| ctx.open_brand(&sym_click)>
                                                        <td class="mono" style="font-weight:700">{pos.symbol}</td>
                                                        <td class="mono">{format!("{:.3}", pos.quantity)}</td>
                                                        <td class="mono">{format_mc(pos.avg_cost, 2)}</td>
                                                        <td class="mono">{format_mc(px, 2)}</td>
                                                        <td class="mono" style="font-weight:700">{format_mc(val, 2)}</td>
                                                        <td>
                                                            <span class={if pnl >= 0.0 { "change-badge gain" } else { "change-badge loss" }}>
                                                                {format!("{}{}", if pnl >= 0.0 { "+" } else { "" }, format_mc(pnl, 2))}
                                                            </span>
                                                        </td>
                                                    </tr>
                                                }
                                            }).collect_view()}
                                        </tbody>
                                    </table>
                                </div>
                            }.into_any()
                        }}
                    </div>

                    // Open Target Orders + Order Journal
                    <div class="panel panel-pad">
                        <h2 class="panel-title" style="margin-bottom:10px">"Order History & Reflections"</h2>
                        {move || {
                            let orders = ctx.sim_state.get().orders;
                            if orders.is_empty() {
                                return view! {
                                    <div style="padding:18px;text-align:center;color:var(--text-muted);font-size:13px">
                                        "Your executed trades and “Why This Pick?” reflections will show up here."
                                    </div>
                                }.into_any();
                            }
                            view! {
                                <div class="table-wrap">
                                    <table class="data-table">
                                        <thead>
                                            <tr>
                                                <th>"Order"</th>
                                                <th>"Status"</th>
                                                <th>"Reason"</th>
                                                <th>"Reflection"</th>
                                                <th>"Action"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {orders.into_iter().take(20).map(|o| {
                                                let oid = o.id.clone();
                                                let is_open = o.status == OrderStatus::Open;
                                                let side_txt = if o.side == OrderSide::Buy { "BUY" } else { "SELL" };
                                                view! {
                                                    <tr>
                                                        <td class="mono" style="font-weight:700">
                                                            {format!("{side_txt} {} ({:.2})", o.symbol, o.quantity)}
                                                        </td>
                                                        <td>
                                                            <span class=match o.status {
                                                                OrderStatus::Filled => "change-badge gain",
                                                                OrderStatus::Open => "meta-tag",
                                                                OrderStatus::Canceled => "change-badge loss",
                                                            }>
                                                                {format!("{:?}", o.status).to_uppercase()}
                                                            </span>
                                                        </td>
                                                        <td><span class="meta-tag">{o.thesis_tag}</span></td>
                                                        <td style="font-size:12.5px">{o.thesis_note}</td>
                                                        <td>
                                                            {is_open.then(|| view! {
                                                                <button
                                                                    type="button"
                                                                    class="btn-secondary"
                                                                    style="padding:4px 10px;font-size:11.5px"
                                                                    on:click=move |_| ctx.cancel_order(oid.clone())
                                                                >
                                                                    "Cancel"
                                                                </button>
                                                            })}
                                                        </td>
                                                    </tr>
                                                }
                                            }).collect_view()}
                                        </tbody>
                                    </table>
                                </div>
                            }.into_any()
                        }}
                    </div>
                </div>
            </Show>
        </div>
    }
}
