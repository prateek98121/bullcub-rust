use crate::avatar::BullCubAvatar;
use crate::state::{AppCtx, TabId};
use bullcub_core::{headline_challenges, HeadlineAnswer};
use leptos::prelude::*;

#[derive(Clone, PartialEq)]
struct PathStep {
    id: &'static str,
    emoji: &'static str,
    title: &'static str,
    sub: &'static str,
    stars: u32,
    done: bool,
    is_boss: bool,
}

#[component]
pub fn LearnPathTab() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let headline_idx = RwSignal::new(0usize);
    let picked = RwSignal::new(None::<HeadlineAnswer>);

    let challenges = headline_challenges();
    let challenges_for_view = challenges.clone();

    let steps_sig = Memo::new(move |_| {
        let sim = ctx.sim_state.get();
        let meta = ctx.game_meta.get();
        let m = ctx.metrics();
        let notes = sim
            .orders
            .iter()
            .filter(|o| o.thesis_note.trim().len() >= 5)
            .count();

        vec![
            PathStep {
                id: "shield",
                emoji: "🛡️",
                title: "Grab a 500-Company Shield",
                sub: "Own 500 top US companies at once so 1 drop can't sink your bag",
                stars: 80,
                done: m.has_basket,
                is_boss: false,
            },
            PathStep {
                id: "brand",
                emoji: "🎸",
                title: "Draft 2 Brands You Actually Use",
                sub: "Roblox, Nike, Apple, NVIDIA — build a balanced squad",
                stars: 80,
                done: sim.positions.len() >= 2,
                is_boss: false,
            },
            PathStep {
                id: "thesis",
                emoji: "✍️",
                title: "Write a 1-Sentence Reason (\"Why?\")",
                sub: "Explain your pick in one clear sentence — no blind guessing",
                stars: 70,
                done: notes >= 1,
                is_boss: false,
            },
            PathStep {
                id: "patch",
                emoji: "⚡",
                title: "Call 1 Market News Headline",
                sub: "Up, Down, or Bouncy? Score Cub Stars + a Star Chest",
                stars: 60,
                done: !meta.completed_headlines.is_empty(),
                is_boss: false,
            },
            PathStep {
                id: "boss",
                emoji: "🔥",
                title: "Survive the 10-Month Boss Fight",
                sub: "Outlast the Month 4 crash & beat the S&P 500 Basket",
                stars: 150,
                done: meta.boss_games_finished > 0,
                is_boss: true,
            },
        ]
    });

    let on_step_action = move |id: &'static str| match id {
        "shield" => ctx.open_brand("SPY"),
        "brand" => {
            ctx.active_tab.set(TabId::Shop);
            ctx.studio_open.set(false);
        }
        "thesis" => ctx.open_brand("NVDA"),
        "patch" => {
            if let Some(win) = web_sys::window() {
                if let Some(doc) = win.document() {
                    if let Some(el) = doc.get_element_by_id("headline-predictor-card") {
                        el.scroll_into_view();
                    }
                }
            }
        }
        _ => ctx.active_tab.set(TabId::Boss),
    };

    let offsets = ["", "offset-left", "", "offset-right", ""];
    let level_tiers = [
        (150u32, "Explorer", "🥉"),
        (350u32, "Builder", "🥈"),
        (650u32, "Analyst", "🥇"),
        (1000u32, "Captain", "💎"),
        (1500u32, "Master", "👑"),
    ];

    let level_sig = Signal::derive(move || ctx.progress().level);
    let cosmetic_sig = Signal::derive(move || ctx.game_meta.get().equipped_cosmetic);

    view! {
        <div class="duo-learn-grid">
            <div>
                // Hero Unit Banner
                <div class="duo-unit-banner">
                    <div>
                        <div class="duo-unit-kicker">
                            {move || {
                                let steps = steps_sig.get();
                                let done = steps.iter().filter(|s| s.done).count();
                                let g = ctx.game_meta.get().grade.to_uppercase();
                                format!("SEASON 01 · {g} GRADE · {done}/{} CLEARED", steps.len())
                            }}
                        </div>
                        <h1 class="duo-unit-title">"Build Smart. Stay Calm."</h1>
                    </div>
                    <button
                        type="button"
                        class="duo-guide-btn"
                        on:click=move |_| ctx.show_class_modal.set(true)
                    >
                        {move || {
                            let code = ctx.identity.get().class_code;
                            if code.is_empty() {
                                "Join a class".to_string()
                            } else {
                                format!("Room {code}")
                            }
                        }}
                    </button>
                </div>

                // Star Chest banner
                <Show when={move || ctx.game_meta.get().chests_ready > 0}>
                    <div class="star-chest-banner">
                        <div style="display:flex;align-items:center;gap:12px">
                            <img
                                src="/art/bullcub-star-chest.webp"
                                alt="Star Chest ready"
                                style="width:54px;height:54px;border-radius:50%;border:2.5px solid #FFD000;box-shadow:0 0 18px rgba(255,208,0,0.5);object-fit:cover"
                            />
                            <div>
                                <div style="font-family:var(--font-display);font-size:16px;font-weight:900;color:#926000">
                                    {move || {
                                        let n = ctx.game_meta.get().chests_ready;
                                        format!("{n} STAR CHEST{} READY!", if n > 1 { "S" } else { "" })
                                    }}
                                </div>
                                <div style="font-size:12.5px;font-weight:700;color:#475569">
                                    "Open it for Cub Stars and your next title!"
                                </div>
                            </div>
                        </div>
                        <button
                            id="open-star-chest-btn"
                            type="button"
                            class="duo-btn-green"
                            style="background:#f59e0b;color:#ffffff;box-shadow:0 3px 0 #d97706"
                            on:click=move |_| ctx.show_star_chest.set(true)
                        >
                            "⭐ Open Chest"
                        </button>
                    </div>
                </Show>

                // Rockstar BullCub Speech Callout
                <div class="duo-mascot-callout">
                    <div class="duo-mascot-art-frame">
                        <img src="/art/bullcub-rockstar.webp" alt="BullCub Rockstar Mascot" />
                    </div>
                    <div class="duo-speech-bubble">
                        <div style="font-size:10.5px;font-weight:700;letter-spacing:0.06em;text-transform:uppercase;color:var(--duo-green-dark);margin-bottom:4px">
                            "BULLCUB COACH"
                        </div>
                        {move || {
                            let steps = steps_sig.get();
                            let nick = ctx.identity.get().nickname;
                            let done_cnt = steps.iter().filter(|s| s.done).count();
                            let active = steps.iter().find(|s| !s.done);
                            match active {
                                None => format!("Awesome work, {nick} — you cleared all 5 Season 1 steps! Replay the 10-Month Boss Fight or defend your spot on Squad League."),
                                Some(cur) if done_cnt == 0 => format!("Welcome {nick}! You start with 10,000 pretend Market Coins. Spread your picks instead of betting everything on one brand — tap \"{}\" below to begin.", cur.title),
                                Some(cur) => format!("Strong start, {nick} ({done_cnt}/5 cleared). Next up: \"{}\" for +{} ★.", cur.title, cur.stars),
                            }
                        }}
                    </div>
                </div>

                // Level Road strip
                <div class="level-road-strip">
                    <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:7px">
                        <span style="font-family:var(--font-display);font-size:13px;font-weight:700;text-transform:uppercase;letter-spacing:0.04em;color:#b45309">
                            "🏆 Level Road"
                        </span>
                        <span class="mono" style="font-size:12.5px;font-weight:700;color:#0f172a">
                            {move || format!("{} / 1,500 XP", ctx.progress().xp)}
                        </span>
                    </div>
                    <div class="duo-progress-track">
                        <div
                            class="duo-progress-fill gold"
                            style=move || {
                                let pct = ((ctx.progress().xp as f64 / 1500.0) * 100.0).round().clamp(6.0, 100.0);
                                format!("width:{pct}%")
                            }
                        />
                    </div>
                    <div class="level-milestones">
                        {level_tiers.into_iter().map(|(req, label, emoji)| {
                            view! {
                                <div class={move || if ctx.progress().xp >= req { "level-node reached" } else { "level-node" }}>
                                    <div>{emoji} " " {label}</div>
                                    <div class="mono" style="font-size:10px;opacity:0.78">{req}</div>
                                </div>
                            }
                        }).collect_view()}
                    </div>
                </div>

                // Winding Stepping-Stone Path with Curved SVG Road
                <div class="duo-path-stage">
                    <svg class="duo-path-svg-road" viewBox="0 0 360 760" preserveAspectRatio="none" aria-hidden="true">
                        <path
                            d="M 180 48 C 180 120, 112 130, 112 200 C 112 275, 180 285, 180 360 C 180 435, 248 445, 248 520 C 248 595, 180 610, 180 685"
                            fill="none"
                            stroke="#e2e8f0"
                            stroke-width="10"
                            stroke-linecap="round"
                        />
                        <path
                            d="M 180 48 C 180 120, 112 130, 112 200 C 112 275, 180 285, 180 360 C 180 435, 248 445, 248 520 C 248 595, 180 610, 180 685"
                            fill="none"
                            stroke="#0ea5e9"
                            stroke-width="3"
                            stroke-dasharray="8 10"
                            stroke-linecap="round"
                            opacity="0.7"
                        />
                    </svg>

                    <div class="duo-path-wrap" aria-label="Season 01 Investing Quest Path">
                        {move || {
                            let steps = steps_sig.get();
                            let active_idx = steps.iter().position(|s| !s.done);
                            steps.into_iter().enumerate().map(|(idx, step)| {
                                let is_current = active_idx == Some(idx);
                                let variant = if step.done {
                                    "done"
                                } else if step.is_boss {
                                    "purple"
                                } else if is_current {
                                    "active"
                                } else {
                                    "upcoming"
                                };
                                let offset = offsets[idx % offsets.len()];
                                let row_cls = format!("duo-path-node-row {offset} {}", if is_current { "is-current" } else { "" });
                                let btn_cls = format!("duo-node-btn {variant}");
                                let step_id = step.id;
                                view! {
                                    <div class=row_cls>
                                        {is_current.then(|| view! { <div class="duo-start-pill">"NEXT STEP"</div> })}
                                        <button
                                            id=format!("path-node-{}", step.id)
                                            type="button"
                                            class=btn_cls
                                            on:click=move |_| on_step_action(step_id)
                                        >
                                            <span>{if step.done { "✓" } else { step.emoji }}</span>
                                        </button>
                                        <div class="duo-node-label">
                                            <div class="duo-node-title">{step.title}</div>
                                            <div class="duo-node-sub">
                                                {if step.done {
                                                    "Cleared · Tap to replay".to_string()
                                                } else {
                                                    format!("{} · +{} ★", step.sub, step.stars)
                                                }}
                                            </div>
                                        </div>
                                    </div>
                                }
                            }).collect_view()
                        }}
                    </div>
                </div>

                // 60-Second Market News Predictor Card
                <div id="headline-predictor-card" class="predictor-card" style="margin-top:14px">
                    {move || {
                        let total_cards = challenges_for_view.len();
                        let ch = &challenges_for_view[headline_idx.get() % total_cards];
                        let already_done = ctx.game_meta.get().completed_headlines.iter().any(|id| id == ch.id);
                        let p = picked.get();
                        let ch_id = ch.id;
                        let ch_ans = ch.answer;
                        let ch_stars = ch.reward_stars;
                        let ch_exp = ch.explanation;

                        let make_guess = move |choice: HeadlineAnswer| {
                            if picked.get().is_some() { return; }
                            picked.set(Some(choice));
                            let correct = choice == ch_ans;
                            ctx.game_meta.update(|m| {
                                if !m.completed_headlines.iter().any(|x| x == ch_id) {
                                    m.completed_headlines.push(ch_id.to_string());
                                    m.cub_stars += if correct { ch_stars } else { 10 };
                                    if correct {
                                        m.streak += 1;
                                        m.chests_ready += 1;
                                    }
                                }
                            });
                            if correct {
                                ctx.pop_confetti();
                                ctx.show_toast(format!("Great call! +{ch_stars} ★ + 1 Star Chest!"));
                            } else {
                                ctx.show_toast("Tough call — good practice! +10 ★ for trying.");
                            }
                        };

                        let opts = [
                            (HeadlineAnswer::Up, "Likely Up", "🚀"),
                            (HeadlineAnswer::Bouncy, "Bouncy / Mixed", "🎢"),
                            (HeadlineAnswer::Down, "Likely Down", "📉"),
                        ];

                        view! {
                            <div>
                                <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap">
                                    <div style="display:flex;align-items:center;gap:9px">
                                        <span style="font-size:20px">"⚡"</span>
                                        <div>
                                            <div style="font-family:var(--font-display);font-size:16px;font-weight:700;letter-spacing:-0.02em">
                                                "Headline Predictor: Up, Down, or Bouncy?"
                                            </div>
                                            <div style="font-size:12px;font-weight:500;color:var(--text-secondary)">
                                                "Predict how this news moves the stock — nail it for Cub Stars + a Star Chest!"
                                            </div>
                                        </div>
                                    </div>
                                    <span class="meta-tag" style="background:var(--duo-gold-soft);color:#b45309;border:1px solid #fde68a">
                                        {format!("+{} ★{}", ch.reward_stars, if already_done { " · Done" } else { "" })}
                                    </span>
                                </div>

                                <div style="padding:15px 16px;border-radius:13px;background:#f8fafc;border:1px solid var(--border-subtle);margin-top:12px">
                                    <div style="font-size:11px;font-weight:700;text-transform:uppercase;color:#0284c7;letter-spacing:0.06em">
                                        {format!("MARKET NEWS · {} ({})", ch.brand, ch.symbol)}
                                    </div>
                                    <div style="font-family:var(--font-display);font-size:16.5px;font-weight:700;margin-top:5px;line-height:1.35;color:#0f172a;letter-spacing:-0.015em">
                                        "“" {ch.headline} "”"
                                    </div>
                                </div>

                                <div class="predictor-choice-grid" style="margin-top:12px">
                                    {opts.into_iter().map(|(ans, label, emoji)| {
                                        let is_picked = p == Some(ans);
                                        let is_right = p.is_some() && ans == ch_ans;
                                        let cls = if is_right {
                                            "predictor-btn correct"
                                        } else if is_picked && !is_right {
                                            "predictor-btn wrong"
                                        } else {
                                            "predictor-btn"
                                        };
                                        view! {
                                            <button
                                                type="button"
                                                disabled=p.is_some()
                                                class=cls
                                                on:click=move |_| make_guess(ans)
                                            >
                                                <span style="font-size:19px">{emoji}</span>
                                                <span>{label}</span>
                                            </button>
                                        }
                                    }).collect_view()}
                                </div>

                                {p.map(|chosen| {
                                    let is_ok = chosen == ch_ans;
                                    view! {
                                        <div class=if is_ok { "alert-box success" } else { "alert-box info" } style="margin-top:12px">
                                            <div style="flex:1">
                                                <strong>
                                                    {if is_ok {
                                                        "Spot on! You read the headline carefully: "
                                                    } else {
                                                        "Close — here’s how investors usually read this news: "
                                                    }}
                                                </strong>
                                                {ch_exp}
                                            </div>
                                        </div>
                                    }
                                })}

                                <div style="display:flex;justify-content:space-between;align-items:center;margin-top:12px">
                                    <span style="font-size:12px;font-weight:600;color:var(--text-muted)">
                                        {format!("Card {} of {}", (headline_idx.get() % total_cards) + 1, total_cards)}
                                    </span>
                                    <button
                                        type="button"
                                        class="duo-btn-blue"
                                        on:click=move |_| {
                                            picked.set(None);
                                            headline_idx.update(|i| *i = (*i + 1) % total_cards);
                                        }
                                    >
                                        "Next Headline"
                                    </button>
                                </div>
                            </div>
                        }
                    }}
                </div>
            </div>

            // Right Rail: Profile Card + Daily Quests + Zero-Cash Promise
            <aside class="stack">
                <div class="duo-card panel-pad">
                    <div style="display:flex;align-items:center;gap:14px">
                        <BullCubAvatar level=level_sig cosmetic=cosmetic_sig size=60 />
                        <div style="flex:1;min-width:0">
                            <div style="font-size:11px;font-weight:700;text-transform:uppercase;color:var(--duo-green-dark);letter-spacing:0.05em">
                                {move || {
                                    let p = ctx.progress();
                                    format!("LVL {} · {}", p.level, p.title)
                                }}
                            </div>
                            <div style="font-family:var(--font-display);font-size:18px;font-weight:800;letter-spacing:-0.02em">
                                {move || ctx.identity.get().nickname}
                            </div>
                            <div style="display:inline-block;margin-top:3px;padding:2px 9px;border-radius:999px;background:var(--duo-gold-soft);border:1px solid #fde68a;color:#b45309;font-size:11px;font-weight:700">
                                {move || format!("“{}”", ctx.game_meta.get().equipped_title)}
                            </div>
                        </div>
                    </div>

                    <div class="duo-progress-track" style="margin-top:12px">
                        <div
                            class="duo-progress-fill"
                            style=move || {
                                let pct = ctx.progress().level_progress_pct.max(8);
                                format!("width:{pct}%")
                            }
                        />
                    </div>
                    <div style="font-size:11.5px;font-weight:700;color:var(--text-muted);margin-top:5px">
                        {move || {
                            let p = ctx.progress();
                            if p.level >= 6 {
                                format!("{} XP · Max Level Reached!", p.xp)
                            } else {
                                format!("{} XP · Next Level at {} XP", p.xp, p.next_level_xp)
                            }
                        }}
                    </div>

                    <button
                        type="button"
                        class="duo-btn-blue"
                        style="width:100%;margin-top:12px"
                        on:click=move |_| {
                            ctx.backpack_subtab.set("locker".into());
                            ctx.active_tab.set(TabId::Backpack);
                        }
                    >
                        {move || format!("✨ Drip & Titles ({} ★)", ctx.game_meta.get().cub_stars)}
                    </button>
                </div>

                <div class="duo-card panel-pad">
                    <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:12px">
                        <h2 class="panel-title">"Daily Quests"</h2>
                        <span style="font-size:12px;font-weight:800;color:var(--duo-orange)">
                            {move || format!("🔥 {} Day Streak", ctx.game_meta.get().streak)}
                        </span>
                    </div>

                    <div class="stack" style="gap:14px">
                        <div>
                            <div style="display:flex;justify-content:space-between;font-size:13px;font-weight:700;margin-bottom:5px">
                                <span>"✍️ Write 1 Trade Reason (“Why?”)"</span>
                                <span class="mono">
                                    {move || {
                                        let n = ctx.sim_state.get().orders.iter().filter(|o| o.thesis_note.trim().len() >= 5).count().min(1);
                                        format!("{n} / 1")
                                    }}
                                </span>
                            </div>
                            <div class="duo-progress-track">
                                <div
                                    class="duo-progress-fill gold"
                                    style=move || {
                                        let n = ctx.sim_state.get().orders.iter().filter(|o| o.thesis_note.trim().len() >= 5).count().min(1);
                                        format!("width:{}%", n * 100)
                                    }
                                />
                            </div>
                        </div>

                        <div>
                            <div style="display:flex;justify-content:space-between;font-size:13px;font-weight:700;margin-bottom:5px">
                                <span>"⚡ Call 2 Market Headlines"</span>
                                <span class="mono">
                                    {move || format!("{} / 2", ctx.game_meta.get().completed_headlines.len().min(2))}
                                </span>
                            </div>
                            <div class="duo-progress-track">
                                <div
                                    class="duo-progress-fill blue"
                                    style=move || {
                                        let n = ctx.game_meta.get().completed_headlines.len().min(2);
                                        format!("width:{}%", n * 50)
                                    }
                                />
                            </div>
                        </div>

                        <div>
                            <div style="display:flex;justify-content:space-between;font-size:13px;font-weight:700;margin-bottom:5px">
                                <span>"🧊 Keep Calm Score 80+"</span>
                                <span class="mono">{move || format!("{} / 100", ctx.metrics().calm_score)}</span>
                            </div>
                            <div class="duo-progress-track">
                                <div
                                    class="duo-progress-fill purple"
                                    style=move || format!("width:{}%", ctx.metrics().calm_score.min(100))
                                />
                            </div>
                        </div>
                    </div>
                </div>

                <div class="duo-card panel-pad" style="background:#f3fde8">
                    <div style="display:flex;align-items:center;gap:8px;font-family:var(--font-display);font-weight:800;color:var(--duo-green-dark)">
                        "⚡ ZERO REAL CASH. ALL LEARNING."
                    </div>
                    <p style="margin:6px 0 0;font-size:12.5px;font-weight:600;color:var(--text-secondary);line-height:1.45">
                        "No pay-to-win, no credit cards, no emails. Earn " <strong>"Star Chests"</strong> " & "
                        <strong>"Cub Stars (★)"</strong> " strictly from smart market moves. Powered 100% by "
                        <strong>"Rust + WASM"</strong> "."
                    </p>
                </div>
            </aside>
        </div>
    }
}
