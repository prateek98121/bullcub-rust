use crate::state::AppCtx;
use bullcub_core::{
    boss_assets, boss_game_rounds, boss_month_returns, boss_verdict, format_mc, BossVerdict,
    BossWeather, BOSS_STORM_LIMIT_PCT,
};
use leptos::prelude::*;
use std::collections::BTreeMap;

#[derive(Clone)]
struct RoundRecap {
    month: u32,
    player_pct: f64,
    spy_pct: f64,
    headline: &'static str,
    asset_returns: Vec<(&'static str, f64)>,
}

fn boss_reward(v: BossVerdict) -> u32 {
    match v {
        BossVerdict::Cleared => 150,
        BossVerdict::Survived => 100,
        BossVerdict::Busted => 50,
    }
}

fn default_weights() -> BTreeMap<&'static str, i32> {
    BTreeMap::from([
        ("SPY", 40),
        ("AAPL", 20),
        ("MCD", 20),
        ("RBLX", 10),
        ("NVDA", 10),
        ("NKE", 0),
    ])
}

#[component]
pub fn BossGameTab() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let month_idx = RwSignal::new(0usize);
    let weights = RwSignal::new(default_weights());
    let coins = RwSignal::new(10_000.0_f64);
    let spy_coins = RwSignal::new(10_000.0_f64);
    let peak_coins = RwSignal::new(10_000.0_f64);
    let worst_dip = RwSignal::new(0.0_f64);
    let balance_sum = RwSignal::new(0u32);
    let last_recap = RwSignal::new(None::<RoundRecap>);
    let reward_claimed = RwSignal::new(false);
    // Each run gets its own random shocks, so replays play out differently.
    let new_seed = || (js_sys::Math::random() * 9.0e15) as u64;
    let run_seed = RwSignal::new(new_seed());

    let assets = boss_assets();
    let rounds = boss_game_rounds();

    let allocated_pct = Signal::derive(move || weights.get().values().sum::<i32>());

    let adjust = move |sym: &'static str, delta: i32| {
        weights.update(|w| {
            let cur = *w.get(sym).unwrap_or(&0);
            let next = (cur + delta).clamp(0, 60);
            let others: i32 = w.iter().filter(|(k, _)| **k != sym).map(|(_, v)| *v).sum();
            if others + next <= 100 {
                w.insert(sym, next);
            }
        });
    };

    let apply_preset = move |preset: &'static str| {
        let next = match preset {
            "calm" => BTreeMap::from([
                ("SPY", 50), ("MCD", 30), ("AAPL", 10), ("NVDA", 0), ("RBLX", 0), ("NKE", 0),
            ]),
            "bold" => BTreeMap::from([
                ("SPY", 20), ("AAPL", 20), ("NVDA", 30), ("RBLX", 20), ("NKE", 10), ("MCD", 0),
            ]),
            _ => default_weights(),
        };
        weights.set(next);
    };

    let rounds_play = rounds.clone();
    let assets_play = assets.clone();
    let play_month = move |_| {
        let idx = month_idx.get();
        if idx >= rounds_play.len() {
            return;
        }
        let round = &rounds_play[idx];
        let w_map = weights.get();
        let rets = boss_month_returns(idx, run_seed.get_untracked());
        let ret_for = |sym: &str| rets.iter().find(|(s, _)| *s == sym).map(|(_, r)| *r).unwrap_or(0.0);

        let mut weighted_ret = 0.0_f64;
        let mut non_zero = 0u32;
        for a in &assets_play {
            let pct = *w_map.get(a.symbol).unwrap_or(&0);
            if pct > 0 {
                non_zero += 1;
            }
            weighted_ret += (pct as f64 / 100.0) * ret_for(a.symbol);
        }

        let next_coins = (coins.get() * (1.0 + weighted_ret) * 100.0).round() / 100.0;
        let spy_ret = ret_for("SPY");
        let next_spy = (spy_coins.get() * (1.0 + spy_ret) * 100.0).round() / 100.0;

        let next_peak = peak_coins.get().max(next_coins);
        let dip = if next_peak > 0.0 {
            ((next_peak - next_coins) / next_peak) * 100.0
        } else {
            0.0
        };
        let next_worst = (worst_dip.get().max(dip) * 10.0).round() / 10.0;
        let has_basket = *w_map.get("SPY").unwrap_or(&0) >= 20;
        let bal = (non_zero * 20 + if has_basket { 20 } else { 0 }).min(100);

        coins.set(next_coins);
        spy_coins.set(next_spy);
        peak_coins.set(next_peak);
        worst_dip.set(next_worst);
        balance_sum.update(|s| *s += bal);
        let asset_returns = rets
            .iter()
            .map(|(s, r)| (*s, (r * 1000.0).round() / 10.0))
            .collect();
        last_recap.set(Some(RoundRecap {
            month: round.month,
            player_pct: (weighted_ret * 1000.0).round() / 10.0,
            spy_pct: (spy_ret * 1000.0).round() / 10.0,
            headline: round.headline,
            asset_returns,
        }));

        let next_idx = idx + 1;
        month_idx.set(next_idx);

        if next_idx >= rounds_play.len() && !reward_claimed.get() {
            reward_claimed.set(true);
            let verdict = boss_verdict(next_coins, next_spy, next_worst);
            let reward = boss_reward(verdict);
            ctx.game_meta.update(|m| {
                m.cub_stars += reward;
                m.chests_ready += 1;
                m.boss_games_finished += 1;
            });
            ctx.pop_confetti();
            ctx.show_toast(match verdict {
                BossVerdict::Cleared => format!("Boss Cleared! Beat the S&P 500 and stayed calm → +{reward} ★ + 1 Star Chest!"),
                BossVerdict::Survived => format!("Boss Survived! +{reward} ★ + 1 Star Chest!"),
                BossVerdict::Busted => format!("The storm got you (more than {BOSS_STORM_LIMIT_PCT:.0}% drop). +{reward} ★ + 1 Star Chest for finishing!"),
            });
        }
    };

    let restart = move |_| {
        run_seed.set(new_seed());
        month_idx.set(0);
        weights.set(default_weights());
        coins.set(10_000.0);
        spy_coins.set(10_000.0);
        peak_coins.set(10_000.0);
        worst_dip.set(0.0);
        balance_sum.set(0);
        last_recap.set(None);
        reward_claimed.set(false);
    };

    let rounds_dots = rounds.clone();

    view! {
        <div class="stack">
            <div class="boss-hero">
                <div class="boss-art-banner">
                    <img src="/art/bullcub-storm-punk.webp" alt="BullCub 10-Month Market Apocalypse Boss Stage" />
                    <div class="boss-art-overlay">
                        <div style="display:flex;justify-content:space-between;align-items:flex-end;gap:14px;flex-wrap:wrap">
                            <div>
                                <div class="duo-unit-kicker" style="background:#FF2A85;color:#FFFFFF">
                                    {move || "5-MIN BOSS STAGE".to_string()}
                                </div>
                                <h1 class="duo-unit-title" style="margin-top:6px">"10-Month Market Apocalypse"</h1>
                                <p style="margin:4px 0 0;font-size:13px;color:#E2E8F0;max-width:540px;font-weight:600">
                                    "Survive 10 wild headlines without panic-selling like a rookie. Outlast the Month 4 crash and rack up "
                                    <strong>"Cub Stars"</strong> " for your Drip Locker!"
                                </p>
                            </div>

                            <div style="display:flex;gap:10px;flex-wrap:wrap">
                                <div style="background:rgba(12,15,26,0.88);border:2px solid #78F000;border-radius:13px;padding:8px 13px">
                                    <div style="font-size:10px;font-weight:800;color:#78F000;letter-spacing:0.06em">
                                        {move || format!("YOU ({})", ctx.identity.get().nickname)}
                                    </div>
                                    <div class="mono" style="font-size:16px;font-weight:800;color:#ffffff">
                                        {move || {
                                            let c = coins.get();
                                            let pct = ((c - 10_000.0) / 10_000.0 * 1000.0).round() / 10.0;
                                            format!("{} ({}{pct}%)", format_mc(c, 0), if pct >= 0.0 { "+" } else { "" })
                                        }}
                                    </div>
                                </div>

                                <div style="background:rgba(12,15,26,0.88);border:2px solid #00E5FF;border-radius:13px;padding:8px 13px">
                                    <div style="font-size:10px;font-weight:800;color:#00E5FF;letter-spacing:0.06em">
                                        "S&P 500 BASKET"
                                    </div>
                                    <div class="mono" style="font-size:16px;font-weight:800;color:#ffffff">
                                        {move || {
                                            let s = spy_coins.get();
                                            let pct = ((s - 10_000.0) / 10_000.0 * 1000.0).round() / 10.0;
                                            format!("{} ({}{pct}%)", format_mc(s, 0), if pct >= 0.0 { "+" } else { "" })
                                        }}
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>

                // 10-Month Progress Pills
                <div class="boss-months-grid">
                    {rounds_dots.into_iter().enumerate().map(|(i, r)| {
                        view! {
                            <div
                                title=r.label
                                style=move || {
                                    let idx = month_idx.get();
                                    let (bg, col) = if i < idx {
                                        ("#fef3c7", "#b45309")
                                    } else if i == idx {
                                        ("#22c55e", "#ffffff")
                                    } else if r.weather == BossWeather::Stormy {
                                        ("#fff1f2", "#e11d48")
                                    } else {
                                        ("#f1f5f9", "#475569")
                                    };
                                    format!("text-align:center;padding:6px 2px;border-radius:9px;font-size:11.5px;font-weight:700;border:1px solid rgba(15,23,42,0.08);background:{bg};color:{col}")
                                }
                            >
                                {format!("M{}", r.month)}
                            </div>
                        }
                    }).collect_view()}
                </div>
            </div>

            <Show
                when=move || month_idx.get() < 10
                fallback=move || {
                    let c = coins.get();
                    let s = spy_coins.get();
                    let verdict = boss_verdict(c, s, worst_dip.get());
                    let reward = boss_reward(verdict);
                    let g_pct = ((c - 10_000.0) / 10_000.0 * 1000.0).round() / 10.0;
                    let s_pct = ((s - 10_000.0) / 10_000.0 * 1000.0).round() / 10.0;
                    let calm = (100.0 - worst_dip.get() * 3.2).round().clamp(20.0, 100.0) as i32;
                    let avg_bal = (balance_sum.get() / 10).min(100);
                    view! {
                        <div class="panel panel-pad">
                            <div style="display:flex;justify-content:space-between;align-items:center;gap:12px;flex-wrap:wrap;margin-bottom:16px">
                                <div>
                                    <span class="change-badge gain" style="margin-bottom:6px">
                                        {format!("Challenge Complete · Earned +{reward} Cub Stars!")}
                                    </span>
                                    <h2 style="margin:4px 0 0;font-size:20px;font-weight:800">
                                        {match verdict {
                                            BossVerdict::Cleared => format!("Awesome run, {}! You beat the S&P 500 Basket without panicking!", ctx.identity.get().nickname),
                                            BossVerdict::Survived => format!("Storm survived, {}! Check your 4 Podium Awards below:", ctx.identity.get().nickname),
                                            BossVerdict::Busted => format!("Ouch, {}! Your pie dropped more than {BOSS_STORM_LIMIT_PCT:.0}% at one point. Try spreading it out.", ctx.identity.get().nickname),
                                        }}
                                    </h2>
                                </div>
                                <button type="button" class="btn-primary" on:click=restart>
                                    "↻ Play Another 10 Months"
                                </button>
                            </div>

                            <div class="kpi-grid" style="margin-bottom:0">
                                <div class="stat-cell">
                                    <div class="stat-label">"🏆 Top Growth"</div>
                                    <div class="stat-value">{format_mc(c, 0)}</div>
                                    <div style="font-size:12px;color:var(--text-secondary);margin-top:4px">
                                        {format!("{}{g_pct}% vs SPY {}{s_pct}%", if g_pct >= 0.0 {"+"} else {""}, if s_pct >= 0.0 {"+"} else {""})}
                                    </div>
                                </div>
                                <div class="stat-cell">
                                    <div class="stat-label">"🛡️ Steadiest Hands"</div>
                                    <div class="stat-value">{format!("{calm} / 100")}</div>
                                    <div style="font-size:12px;color:var(--text-secondary);margin-top:4px">
                                        {format!("Worst storm dip: -{:.1}%", worst_dip.get())}
                                    </div>
                                </div>
                                <div class="stat-cell">
                                    <div class="stat-label">"⚖️ Balanced Basket"</div>
                                    <div class="stat-value">{format!("{avg_bal} / 100")}</div>
                                    <div style="font-size:12px;color:var(--text-secondary);margin-top:4px">
                                        {if avg_bal >= 75 { "Gold Diversification!" } else { "Try adding more brands next round" }}
                                    </div>
                                </div>
                                <div class="stat-cell">
                                    <div class="stat-label">"✨ Locker Reward"</div>
                                    <div class="stat-value">{format!("+{reward} ★")}</div>
                                    <div style="font-size:12px;color:var(--text-secondary);margin-top:4px">
                                        "Plus +1 Star Chest waiting on The Path!"
                                    </div>
                                </div>
                            </div>
                        </div>
                    }
                }
            >
                <div class="two-col-layout">
                    <div class="panel panel-pad">
                        <div style="display:flex;justify-content:space-between;align-items:center;gap:10px;flex-wrap:wrap;margin-bottom:12px">
                            <div>
                                <h2 class="panel-title">{move || format!("Build Your 100% Pie for Month {}", month_idx.get() + 1)}</h2>
                                <div class="panel-subtitle">
                                    "Invested: " <strong class="mono">{move || format!("{}%", allocated_pct.get())}</strong>
                                    " · Safe Coin Reserve: " <strong class="mono">{move || format!("{}%", (100 - allocated_pct.get()).max(0))}</strong>
                                </div>
                            </div>
                            <div style="display:flex;gap:6px;flex-wrap:wrap">
                                <button type="button" class="pill-btn" on:click=move |_| apply_preset("balanced")>"Balanced Mix"</button>
                                <button type="button" class="pill-btn" on:click=move |_| apply_preset("calm")>"Storm Shield"</button>
                                <button type="button" class="pill-btn" on:click=move |_| apply_preset("bold")>"Bold Growth"</button>
                            </div>
                        </div>

                        <div class="boss-alloc-list">
                            {assets.clone().into_iter().map(|asset| {
                                let sym = asset.symbol;
                                view! {
                                    <div class="boss-alloc-row">
                                        <div style="min-width:0">
                                            <div style="display:flex;align-items:center;gap:7px">
                                                <strong>{asset.symbol}</strong>
                                                <span style="font-size:12.5px;color:var(--text-secondary)">{asset.name}</span>
                                                <span class=format!("bounce-pill {}", asset.kind.css_tone())>{asset.kind.label()}</span>
                                            </div>
                                            <div class="boss-bar-track" style="margin-top:6px">
                                                <div
                                                    class="boss-bar-fill"
                                                    style=move || {
                                                        let pct = *weights.get().get(sym).unwrap_or(&0) as f64;
                                                        format!("width:{}%", (pct * 1.65).min(100.0))
                                                    }
                                                />
                                            </div>
                                        </div>
                                        <div class="boss-stepper">
                                            <button
                                                type="button"
                                                class="stepper-btn"
                                                on:click=move |_| adjust(sym, -10)
                                                disabled={move || *weights.get().get(sym).unwrap_or(&0) <= 0}
                                            >
                                                "−"
                                            </button>
                                            <span class="mono" style="min-width:42px;text-align:center;font-weight:700">
                                                {move || format!("{}%", weights.get().get(sym).unwrap_or(&0))}
                                            </span>
                                            <button
                                                type="button"
                                                class="stepper-btn"
                                                on:click=move |_| adjust(sym, 10)
                                                disabled={move || allocated_pct.get() >= 100 || *weights.get().get(sym).unwrap_or(&0) >= 60}
                                            >
                                                "+"
                                            </button>
                                        </div>
                                    </div>
                                }
                            }).collect_view()}
                        </div>

                        {move || {
                            let cur_month = (month_idx.get() + 1) as u32;
                            let locked = ctx.teacher_paced.get()
                                && (ctx.boss_headline_paused.get() || cur_month > ctx.unlocked_boss_month.get());
                            locked.then(|| view! {
                                <div class="guardrail-banner warn" style="margin-top:12px">
                                    <span>
                                        {if ctx.boss_headline_paused.get() {
                                            "Teacher paused the room for class discussion! Check your pie and wait to resume.".to_string()
                                        } else {
                                            format!("Teacher-Paced Mode: Waiting for your teacher to unlock Month {cur_month} for Room {}.", ctx.identity.get().class_code)
                                        }}
                                    </span>
                                </div>
                            })
                        }}

                        <div style="margin-top:16px;display:flex;justify-content:space-between;align-items:center;gap:10px;flex-wrap:wrap">
                            <span style="font-size:12px;color:var(--text-muted)">
                                {move || if ctx.teacher_paced.get() {
                                    format!("Teacher-Paced · Unlocked up to Month {}/10", ctx.unlocked_boss_month.get())
                                } else {
                                    format!("Max 60% per pick · Drop more than {BOSS_STORM_LIMIT_PCT:.0}% and the storm wins · Every run is different")
                                }}
                            </span>
                            <div style="display:flex;gap:8px;flex-wrap:wrap">
                                <Show when=move || ctx.identity.get().is_teacher()>
                                    <button
                                        type="button"
                                        class="btn-secondary"
                                        on:click=move |_| ctx.show_teacher_console.set(true)
                                    >
                                        "Teacher Controls"
                                    </button>
                                </Show>
                                <button
                                    id="boss-play-month-btn"
                                    type="button"
                                    class="btn-primary"
                                    style="padding:11px 20px;font-size:14px"
                                    on:click=play_month.clone()
                                    disabled=move || {
                                        let cur_month = (month_idx.get() + 1) as u32;
                                        ctx.teacher_paced.get()
                                            && (ctx.boss_headline_paused.get() || cur_month > ctx.unlocked_boss_month.get())
                                    }
                                >
                                    {move || {
                                        let cur_month = (month_idx.get() + 1) as u32;
                                        if ctx.teacher_paced.get() && ctx.boss_headline_paused.get() {
                                            "Paused by Teacher".to_string()
                                        } else if ctx.teacher_paced.get() && cur_month > ctx.unlocked_boss_month.get() {
                                            format!("Waiting for Month {cur_month}")
                                        } else {
                                            format!("⏩ Play Month {cur_month} of 10")
                                        }
                                    }}
                                </button>
                            </div>
                        </div>
                    </div>

                    <div class="stack">
                        {move || {
                            let all_rounds = boss_game_rounds();
                            let idx = month_idx.get().min(all_rounds.len() - 1);
                            let round = &all_rounds[idx];
                            view! {
                                <div class="panel panel-pad">
                                    <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:10px">
                                        <span style="font-size:12px;font-weight:700;color:var(--text-muted);text-transform:uppercase">
                                            {round.label}
                                        </span>
                                        <span class=format!("weather-badge {}", round.weather.css_class())>
                                            {round.weather.label()}
                                        </span>
                                    </div>
                                    <div class="helper-box" style="font-size:13px;color:var(--text-primary);font-weight:500">
                                        "Coach Tip: " {round.lesson_hint}
                                    </div>

                                    {last_recap.get().map(|recap| view! {
                                        <div style="margin-top:14px;padding-top:12px;border-top:1px solid var(--border-subtle)">
                                            <div style="font-size:11.5px;font-weight:700;color:var(--text-muted);text-transform:uppercase">
                                                {format!("Month {} Headline & Score", recap.month)}
                                            </div>
                                            <p style="margin:5px 0 10px;font-size:13.5px;font-weight:600">
                                                "“" {recap.headline} "”"
                                            </p>
                                            <div style="display:flex;gap:10px;flex-wrap:wrap">
                                                <span class={if recap.player_pct >= 0.0 { "change-badge gain" } else { "change-badge loss" }}>
                                                    {format!("You: {}{:.1}%", if recap.player_pct >= 0.0 { "+" } else { "" }, recap.player_pct)}
                                                </span>
                                                <span class={if recap.spy_pct >= 0.0 { "change-badge gain" } else { "change-badge loss" }}>
                                                    {format!("SPY Basket: {}{:.1}%", if recap.spy_pct >= 0.0 { "+" } else { "" }, recap.spy_pct)}
                                                </span>
                                            </div>
                                            <div style="margin-top:10px">
                                                <div style="font-size:11px;font-weight:700;color:var(--text-muted);text-transform:uppercase;margin-bottom:6px">
                                                    "How Each Pick Moved"
                                                </div>
                                                <div style="display:flex;gap:6px;flex-wrap:wrap">
                                                    {recap.asset_returns.into_iter().map(|(sym, pct)| view! {
                                                        <span class={if pct >= 0.0 { "change-badge gain mono" } else { "change-badge loss mono" }} style="font-size:11px">
                                                            {format!("{sym} {}{:.1}%", if pct >= 0.0 { "+" } else { "" }, pct)}
                                                        </span>
                                                    }).collect_view()}
                                                </div>
                                            </div>
                                        </div>
                                    })}
                                </div>
                            }
                        }}

                        <div class="panel panel-pad">
                            <h3 class="panel-title" style="margin-bottom:10px">"Live Boss Stats"</h3>
                            <div style="display:grid;grid-template-columns:1fr 1fr;gap:10px">
                                <div class="stat-cell">
                                    <div class="stat-label">"Calm Score"</div>
                                    <div class="stat-value">
                                        {move || {
                                            let c = (100.0 - worst_dip.get() * 3.2).round().clamp(20.0, 100.0) as i32;
                                            format!("{c} / 100")
                                        }}
                                    </div>
                                </div>
                                <div class="stat-cell">
                                    <div class="stat-label">"Basket Balance"</div>
                                    <div class="stat-value">
                                        {move || {
                                            let idx = month_idx.get() as u32;
                                            let b = balance_sum.get().checked_div(idx).unwrap_or(80);
                                            format!("{b} / 100")
                                        }}
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </Show>
        </div>
    }
}
