use crate::state::AppCtx;
use bullcub_core::format_mc;
use leptos::prelude::*;

#[component]
pub fn SquadLeagueTab() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();

    view! {
        <div class="stack">
            <div class="boss-hero" style="padding:14px">
                <div class="squad-hero-banner">
                    <div class="squad-hero-copy">
                        <div>
                            <div class="duo-unit-kicker" style="background:#f59e0b;color:#ffffff">
                                {move || {
                                    let code = ctx.identity.get().class_code;
                                    if code.is_empty() { "SQUAD LEAGUE".to_string() } else { format!("SQUAD LEAGUE · CLASS {code}") }
                                }}
                            </div>
                            <h1 class="duo-unit-title" style="margin-top:8px">
                                {move || {
                                    let n = ctx.room_name.get();
                                    if n.is_empty() { "Join a class to compete".to_string() } else { n }
                                }}
                            </h1>
                            <p style="margin:6px 0 0;font-size:13px;color:#cbd5e1;font-weight:500;max-width:520px">
                                "Made-up nicknames only · Scores come straight from the BullCub market, so nobody can fake them."
                            </p>
                        </div>
                        <div style="display:flex;gap:8px;flex-wrap:wrap;margin-top:4px">
                            <Show when=move || ctx.identity.get().is_teacher()>
                                <button
                                    id="open-teacher-console-btn"
                                    type="button"
                                    class="duo-btn-blue"
                                    on:click=move |_| ctx.show_teacher_console.set(true)
                                >
                                    "🎓 Teacher Console"
                                </button>
                            </Show>
                            <button
                                type="button"
                                class="duo-guide-btn"
                                on:click=move |_| ctx.refresh_room()
                            >
                                "↻ Refresh Standings"
                            </button>
                        </div>
                    </div>
                    <div class="squad-hero-art">
                        <img src="/art/bullcub-trophy-punk.webp" alt="BullCub Squad League Trophy" />
                    </div>
                </div>
            </div>

            // Stepped Olympic Top-3 Podium
            <div class="duo-podium-card">
                <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap">
                    <h2 class="panel-title">"🏆 Class Top-3 Podium"</h2>
                    <span class="meta-tag">{move || format!("{} ranked", ctx.room_members.get().len())}</span>
                </div>
                {move || {
                    let members = ctx.room_members.get();
                    if members.is_empty() {
                        let msg = if ctx.identity.get().class_code.is_empty() {
                            "You're not in a class yet. Tap 🎓 Join a class and enter your teacher's code."
                        } else {
                            "No classmates yet. Share the class code!"
                        };
                        return view! {
                            <div style="padding:24px 0 28px;text-align:center;color:var(--text-muted)">{msg}</div>
                        }.into_any();
                    }
                    let my_nick = ctx.identity.get().nickname;
                    // Arrange as 2nd · 1st · 3rd Olympic podium when 2+ players exist.
                    let slots: Vec<(usize, &'static str, &'static str)> = match members.len() {
                        1 => vec![(0, "🥇 #1", "first")],
                        2 => vec![(1, "🥈 #2", "second"), (0, "🥇 #1", "first")],
                        _ => vec![(1, "🥈 #2", "second"), (0, "🥇 #1", "first"), (2, "🥉 #3", "third")],
                    };
                    let grid_style = if slots.len() < 3 {
                        format!("grid-template-columns:repeat({},minmax(0,220px));justify-content:center", slots.len())
                    } else {
                        String::new()
                    };
                    view! {
                        <div class="duo-podium-grid" style=grid_style>
                            {slots.into_iter().map(|(idx, medal, tier_cls)| {
                                let m = members[idx].clone();
                                let is_me = m.nickname == my_nick;
                                view! {
                                    <div class="duo-podium-slot">
                                        <div style="margin-bottom:8px">
                                            <div style="font-family:var(--font-display);font-size:15px;font-weight:800;color:var(--text-primary)">
                                                {m.nickname} {if is_me { " (YOU)" } else { "" }}
                                            </div>
                                            <div style="font-size:11.5px;color:var(--text-muted);font-weight:600">
                                                {format!("Calm {}/100 · {} picks", m.calm_score, m.positions)}
                                            </div>
                                        </div>
                                        <div class=format!("duo-podium-block {tier_cls}")>
                                            <span style="font-family:var(--font-display);font-weight:800;font-size:14px">{medal}</span>
                                            <span class="mono" style="font-size:15px;font-weight:800">{format_mc(m.equity, 0)}</span>
                                            <span class="mono" style="font-size:11.5px;font-weight:700;opacity:0.88">
                                                {format!("{}{:.2}%", if m.return_pct >= 0.0 { "+" } else { "" }, m.return_pct)}
                                            </span>
                                        </div>
                                    </div>
                                }
                            }).collect_view()}
                        </div>
                    }.into_any()
                }}
            </div>

            // Class Strategy Awards (rewards calm & diversification, not just lucky high-beta bets)
            {move || {
                let members = ctx.room_members.get();
                if members.is_empty() {
                    return view! { <div /> }.into_any();
                }
                let steadiest = members
                    .iter()
                    .max_by(|a, b| a.calm_score.cmp(&b.calm_score).then_with(|| a.equity.total_cmp(&b.equity)))
                    .cloned();
                let diversified = members
                    .iter()
                    .max_by(|a, b| a.positions.cmp(&b.positions).then_with(|| a.calm_score.cmp(&b.calm_score)))
                    .cloned();
                let top_growth = members.first().cloned();
                view! {
                    <div class="panel panel-pad">
                        <h2 class="panel-title" style="margin-bottom:4px">"🏅 Class Strategy Awards"</h2>
                        <div class="panel-subtitle" style="margin-bottom:14px">
                            "Smart investing isn’t just raw coins — calm risk management and diversification earn top honors too."
                        </div>
                        <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:12px">
                            {steadiest.map(|m| view! {
                                <div style="padding:14px;border-radius:14px;background:#f0f9ff;border:1.5px solid #7dd3fc">
                                    <div style="font-size:11.5px;font-weight:800;color:#0369a1;text-transform:uppercase">"🛡️ Steadiest Hands"</div>
                                    <div style="font-family:var(--font-display);font-size:18px;font-weight:800;margin-top:4px">{m.nickname}</div>
                                    <div class="mono" style="font-size:13px;font-weight:700;color:#0284c7">{format!("Calm Score {} / 100", m.calm_score)}</div>
                                </div>
                            })}
                            {diversified.map(|m| view! {
                                <div style="padding:14px;border-radius:14px;background:#ecfdf3;border:1.5px solid #86efac">
                                    <div style="font-size:11.5px;font-weight:800;color:#15803d;text-transform:uppercase">"🧺 Best Diversified"</div>
                                    <div style="font-family:var(--font-display);font-size:18px;font-weight:800;margin-top:4px">{m.nickname}</div>
                                    <div class="mono" style="font-size:13px;font-weight:700;color:#16a34a">{format!("{} active picks", m.positions)}</div>
                                </div>
                            })}
                            {top_growth.map(|m| view! {
                                <div style="padding:14px;border-radius:14px;background:#fffbeb;border:1.5px solid #fcd34d">
                                    <div style="font-size:11.5px;font-weight:800;color:#b45309;text-transform:uppercase">"📈 Top Growth"</div>
                                    <div style="font-family:var(--font-display);font-size:18px;font-weight:800;margin-top:4px">{m.nickname}</div>
                                    <div class="mono" style="font-size:13px;font-weight:700;color:#d97706">{format!("{} ({}{:.2}%)", format_mc(m.equity, 0), if m.return_pct >= 0.0 { "+" } else { "" }, m.return_pct)}</div>
                                </div>
                            })}
                        </div>
                    </div>
                }.into_any()
            }}

            // Full Standings Table
            <div class="panel panel-pad">
                <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:10px;flex-wrap:wrap;gap:8px">
                    <h2 class="panel-title">"Full Classroom Standings"</h2>
                    <span class="meta-tag">
                        {move || format!("{} players", ctx.room_members.get().len())}
                    </span>
                </div>

                <div class="table-wrap">
                    <table class="data-table">
                        <thead>
                            <tr>
                                <th>"Rank"</th>
                                <th>"Nickname"</th>
                                <th>"Grade"</th>
                                <th>"Market Coins"</th>
                                <th>"Growth"</th>
                                <th>"Calm Score"</th>
                                <th>"Trades"</th>
                                <th>"Resets"</th>
                            </tr>
                        </thead>
                        <tbody>
                            {move || {
                                let my_nick = ctx.identity.get().nickname;
                                ctx.room_members.get().into_iter().enumerate().map(|(i, m)| {
                                    let is_me = m.nickname == my_nick;
                                    view! {
                                        <tr style=if is_me { "background:#f0fdf4;font-weight:700" } else { "" }>
                                            <td class="mono" style="font-weight:700">{format!("#{}", i + 1)}</td>
                                            <td class="mono" style="font-weight:700">
                                                {m.nickname} {is_me.then(|| view! { <span class="etf-tag" style="margin-left:6px">"YOU"</span> })}
                                            </td>
                                            <td>{m.grade}</td>
                                            <td class="mono" style="font-weight:700">{format_mc(m.equity, 0)}</td>
                                            <td>
                                                <span class={if m.return_pct >= 0.0 { "change-badge gain" } else { "change-badge loss" }}>
                                                    {format!("{}{:.2}%", if m.return_pct >= 0.0 { "+" } else { "" }, m.return_pct)}
                                                </span>
                                            </td>
                                            <td class="mono">{format!("{} / 100", m.calm_score)}</td>
                                            <td class="mono">{m.filled_trades}</td>
                                            <td class="mono" style={if m.reset_count > 0 { "color:#d97706;font-weight:700" } else { "color:var(--text-muted)" }}>
                                                {m.reset_count}
                                            </td>
                                        </tr>
                                    }
                                }).collect_view()
                            }}
                        </tbody>
                    </table>
                </div>
            </div>

            // Approved Class Reflections (visible to students once approved by teacher)
            <div class="panel panel-pad">
                <h2 class="panel-title" style="margin-bottom:4px">"💬 Class Investing Reflections"</h2>
                <div class="panel-subtitle" style="margin-bottom:12px">
                    "Teacher-approved “Why This Pick?” notes from classmates."
                </div>
                {move || {
                    let approved: Vec<_> = ctx
                        .room_reflections
                        .get()
                        .into_iter()
                        .filter(|r| r.approved)
                        .take(15)
                        .collect();
                    if approved.is_empty() {
                        return view! {
                            <div style="padding:18px;text-align:center;color:var(--text-muted);font-size:13px">
                                "No approved class reflections yet. Add a 1-sentence reason on your next trade!"
                            </div>
                        }.into_any();
                    }
                    view! {
                        <div class="stack" style="gap:10px">
                            {approved.into_iter().map(|r| view! {
                                <div style="padding:12px 14px;border-radius:12px;background:#f8fafc;border:1px solid var(--border-subtle)">
                                    <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap;margin-bottom:4px">
                                        <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap">
                                            <span class="mono" style="font-weight:700;font-size:13px">{r.nickname}</span>
                                            <span class=if r.side == "BUY" { "change-badge gain" } else { "change-badge loss" }>
                                                {format!("{} {}", r.side, r.symbol)}
                                            </span>
                                            <span class="meta-tag">{r.tag}</span>
                                        </div>
                                        <span style="font-size:11px;color:var(--text-muted)">{format!("{} Grade", r.grade)}</span>
                                    </div>
                                    <div style="font-size:13px;color:var(--text-primary);line-height:1.45">{r.note}</div>
                                </div>
                            }).collect_view()}
                        </div>
                    }.into_any()
                }}
            </div>
        </div>
    }
}
