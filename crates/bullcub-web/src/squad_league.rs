use crate::state::AppCtx;
use bullcub_core::format_mc;
use leptos::prelude::*;

#[component]
pub fn SquadLeagueTab() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();

    view! {
        <div class="stack">
            <div class="boss-hero">
                <div class="boss-art-banner" style="min-height:200px">
                    <img src="/art/bullcub-trophy-punk.webp" alt="BullCub Squad League Esports Podium" />
                    <div class="boss-art-overlay">
                        <div style="display:flex;justify-content:space-between;align-items:flex-end;gap:14px;flex-wrap:wrap">
                            <div>
                                <div class="duo-unit-kicker" style="background:#f59e0b;color:#ffffff">
                                    {move || {
                                        let code = ctx.identity.get().class_code;
                                        if code.is_empty() { "SQUAD LEAGUE".to_string() } else { format!("SQUAD LEAGUE · CLASS {code}") }
                                    }}
                                </div>
                                <h1 class="duo-unit-title" style="margin-top:6px">
                                    {move || {
                                        let n = ctx.room_name.get();
                                        if n.is_empty() { "Join a class to compete".to_string() } else { n }
                                    }}
                                </h1>
                                <p style="margin:4px 0 0;font-size:13px;color:#e2e8f0;font-weight:600">
                                    "Made-up nicknames only · Scores come straight from the BullCub market, so nobody can fake them."
                                </p>
                            </div>
                            <div style="display:flex;gap:8px;flex-wrap:wrap">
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
                    </div>
                </div>
            </div>

            // Esports Top-3 Podium
            <div class="panel panel-pad">
                <h2 class="panel-title" style="margin-bottom:14px">"🏆 Class Top-3 Podium"</h2>
                {move || {
                    let members = ctx.room_members.get();
                    if members.is_empty() {
                        let msg = if ctx.identity.get().class_code.is_empty() {
                            "You're not in a class yet. Tap 🎓 Join a class and enter your teacher's code."
                        } else {
                            "No classmates yet. Share the class code!"
                        };
                        return view! {
                            <div style="padding:20px;text-align:center;color:var(--text-muted)">{msg}</div>
                        }.into_any();
                    }
                    let top3: Vec<_> = members.iter().take(3).cloned().collect();
                    let medals = [("🥇 #1", "#fffbeb", "#f59e0b"), ("🥈 #2", "#f8fafc", "#94a3b8"), ("🥉 #3", "#fff7ed", "#d97706")];
                    view! {
                        <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:12px">
                            {top3.into_iter().enumerate().map(|(i, m)| {
                                let (medal, bg, border) = medals[i];
                                let is_me = m.nickname == ctx.identity.get().nickname;
                                view! {
                                    <div style=format!("padding:16px;border-radius:16px;background:{bg};border:1.5px solid {border};display:flex;flex-direction:column;gap:6px")>
                                        <div style="display:flex;justify-content:space-between;align-items:center">
                                            <span style="font-family:var(--font-display);font-weight:800;font-size:14px">{medal}</span>
                                            <span class="meta-tag">{format!("{} picks", m.positions)}</span>
                                        </div>
                                        <div style="font-family:var(--font-display);font-size:20px;font-weight:800">
                                            {m.nickname} {if is_me { " (YOU)" } else { "" }}
                                        </div>
                                        <div class="mono" style="font-size:16px;font-weight:700;color:var(--duo-green-dark)">
                                            {format_mc(m.equity, 0)}
                                        </div>
                                        <div style="font-size:12px;color:var(--text-secondary);font-weight:600">
                                            {format!("{}{:.2}% · Calm {}/100 · {} trades", if m.return_pct >= 0.0 {"+"} else {""}, m.return_pct, m.calm_score, m.filled_trades)}
                                        </div>
                                    </div>
                                }
                            }).collect_view()}
                        </div>
                    }.into_any()
                }}
            </div>

            // Full Standings Table
            <div class="panel panel-pad">
                <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:10px;flex-wrap:wrap;gap:8px">
                    <h2 class="panel-title">"Full Classroom Standings"</h2>
                    <span class="meta-tag">
                        {move || format!("{} players", ctx.room_members.get().len())}
                    </span>
                </div>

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
                                    </tr>
                                }
                            }).collect_view()
                        }}
                    </tbody>
                </table>
            </div>
        </div>
    }
}
