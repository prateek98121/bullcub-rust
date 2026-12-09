use crate::state::{AppCtx, PlayerIdentity};
use bullcub_core::{
    boss_game_rounds, format_mc, generate_class_code, generate_six_char_nickname,
    sanitize_six_char, ClassroomApiResponse, StarrDropReward, StarrRarity, MASTERY_TITLES,
};
use gloo_net::http::Request;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

#[component]
pub fn StarrDropModal() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let taps = RwSignal::new(0u32);
    let rarity_idx = RwSignal::new(0usize);
    let reward = RwSignal::new(None::<StarrDropReward>);

    let tap_orb = move |_| {
        if reward.get().is_some() {
            return;
        }
        let next_taps = taps.get() + 1;
        taps.set(next_taps);

        let mut next_idx = rarity_idx.get();
        if next_taps < 4 {
            let roll = js_sys::Math::random();
            if roll < 0.52 && next_idx < 4 {
                next_idx += 1;
            } else if roll < 0.64 && next_idx < 3 {
                next_idx += 2;
            }
            rarity_idx.set(next_idx);
            return;
        }

        let final_rarity = StarrRarity::ORDER[next_idx];
        let owned = ctx.game_meta.get_untracked().owned_titles;
        let locked: Vec<&&str> = MASTERY_TITLES
            .iter()
            .filter(|t| !owned.iter().any(|o| o == **t))
            .collect();
        let should_drop = !locked.is_empty() && (next_idx >= 2 || js_sys::Math::random() < 0.45);
        let title_unlocked = if should_drop {
            let pick_i = (js_sys::Math::random() * locked.len() as f64).floor() as usize;
            Some(locked[pick_i.min(locked.len() - 1)].to_string())
        } else {
            None
        };

        reward.set(Some(StarrDropReward {
            rarity: final_rarity,
            stars: final_rarity.stars(),
            title_unlocked,
            headline: final_rarity.hype(),
        }));
    };

    let claim = move |_| {
        if let Some(r) = reward.get() {
            let title_clone = r.title_unlocked.clone();
            ctx.game_meta.update(|m| {
                m.cub_stars += r.stars;
                m.starr_drops_ready = m.starr_drops_ready.saturating_sub(1);
                if let Some(t) = title_clone.clone() {
                    if !m.owned_titles.contains(&t) {
                        m.owned_titles.push(t.clone());
                    }
                    m.equipped_title = t;
                }
            });
            ctx.pop_confetti();
            ctx.show_toast(match r.title_unlocked {
                Some(t) => format!("{} DROP! +{} ★ & unlocked “{t}”!", r.rarity.label(), r.stars),
                None => format!("{} DROP! Bagged +{} Cub Stars!", r.rarity.label(), r.stars),
            });
            ctx.fetch_classroom_sync();
        }
        ctx.show_starr_drop.set(false);
    };

    view! {
        <div
            class="modal-backdrop"
            role="dialog"
            aria-modal="true"
            on:click=move |_| {
                if reward.get().is_some() {
                    claim(());
                } else {
                    ctx.show_starr_drop.set(false);
                }
            }
        >
            <div
                class="modal-card"
                style=move || {
                    let r = StarrRarity::ORDER[rarity_idx.get()];
                    format!("max-width:440px;text-align:center;background:#ffffff;box-shadow:0 0 40px {}, 0 24px 60px rgba(15,23,42,0.22)", r.glow())
                }
                on:click=move |ev| ev.stop_propagation()
            >
                <div class="panel-header">
                    <h2 class="panel-title">"✨ Starr Drop"</h2>
                    <button
                        type="button"
                        class="btn-secondary"
                        on:click=move |_| {
                            if reward.get().is_some() {
                                claim(());
                            } else {
                                ctx.show_starr_drop.set(false);
                            }
                        }
                    >
                        "✕"
                    </button>
                </div>

                <div class="modal-body" style="align-items:center;padding:26px 22px 24px;gap:16px">
                    <div
                        style=move || {
                            let r = StarrRarity::ORDER[rarity_idx.get()];
                            format!("display:inline-block;padding:5px 16px;border-radius:999px;background:{};color:{};font-family:var(--font-display);font-size:14px;font-weight:800;letter-spacing:0.08em;box-shadow:0 6px 18px -4px {}", r.bg(), r.text(), r.glow())
                        }
                    >
                        {move || StarrRarity::ORDER[rarity_idx.get()].label()}
                    </div>

                    <button
                        id="starr-drop-orb-btn"
                        type="button"
                        class={move || if taps.get() > 0 { "starr-orb-btn shake" } else { "starr-orb-btn" }}
                        style=move || {
                            let r = StarrRarity::ORDER[rarity_idx.get()];
                            format!("box-shadow:0 0 36px {}, 0 12px 28px rgba(15,23,42,0.2)", r.glow())
                        }
                        on:click=tap_orb
                    >
                        <img src="/art/bullcub-starr-drop.jpg" alt="Starr Drop Mystery Orb" />
                    </button>

                    {move || match reward.get() {
                        None => {
                            let t = taps.get();
                            let left = 4u32.saturating_sub(t);
                            let r = StarrRarity::ORDER[rarity_idx.get()];
                            view! {
                                <div class="stack" style="align-items:center;gap:10px">
                                    <div style="font-family:var(--font-display);font-size:19px;font-weight:800;color:#0f172a">
                                        {if t == 0 { "Tap to upgrade!" } else if left == 1 { "One more tap to crack!" } else { "Keep tapping!" }}
                                    </div>
                                    <div style="display:flex;gap:8px;justify-content:center">
                                        {(0..4u32).map(|i| view! {
                                            <span style=format!("width:12px;height:12px;border-radius:50%;background:{}", if i < t { r.bg() } else { "#e2e8f0" }) />
                                        }).collect_view()}
                                    </div>
                                    <div style="font-size:12.5px;font-weight:500;color:var(--text-secondary)">
                                        "100% free reward · Earned from smart market moves"
                                    </div>
                                </div>
                            }.into_any()
                        }
                        Some(drop) => view! {
                            <div class="stack" style="width:100%;gap:12px">
                                <div style="font-family:var(--font-display);font-size:17px;font-weight:800;color:#0f172a">
                                    {drop.headline}
                                </div>
                                <div style="background:#fffbeb;border:1px solid #fde68a;border-radius:14px;padding:14px;display:flex;flex-direction:column;gap:8px">
                                    <div style="font-size:21px;font-weight:800;color:#b45309">
                                        {format!("⭐ +{} Cub Stars", drop.stars)}
                                    </div>
                                    {drop.title_unlocked.map(|t| view! {
                                        <div style="font-size:13.5px;font-weight:700;color:#0284c7">
                                            {format!("🏆 New Mastery Title: “{t}”")}
                                        </div>
                                    })}
                                </div>
                                <button
                                    id="claim-starr-drop-btn"
                                    type="button"
                                    class="duo-btn-green"
                                    style="width:100%"
                                    on:click=move |_| claim(())
                                >
                                    "Claim Loot"
                                </button>
                            </div>
                        }.into_any()
                    }}
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn ClassroomModal() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let init_id = ctx.identity.get_untracked();
    let nick_in = RwSignal::new(init_id.nickname);
    let code_in = RwSignal::new(init_id.class_code);
    let grade_in = RwSignal::new(ctx.game_meta.get_untracked().grade);
    let custom_name = RwSignal::new(String::new());

    let save_join = move |_| {
        let clean_nick = sanitize_six_char(&nick_in.get());
        let clean_code = sanitize_six_char(&code_in.get());
        let final_nick = if clean_nick.is_empty() {
            generate_six_char_nickname(js_sys::Date::now() as u64)
        } else {
            clean_nick
        };
        let final_code = if clean_code.is_empty() {
            "GROW42".to_string()
        } else {
            clean_code
        };
        let g = grade_in.get();
        ctx.identity.set(PlayerIdentity {
            nickname: final_nick.clone(),
            class_code: final_code.clone(),
            role: "student".into(),
        });
        ctx.game_meta.update(|m| m.grade = g.clone());
        ctx.show_class_modal.set(false);
        ctx.show_toast(format!("Joined Room {final_code} as {final_nick} ({g} Grade)!"));
        ctx.fetch_classroom_sync();
    };

    let create_room = move |_| {
        let new_code = generate_class_code(js_sys::Date::now() as u64);
        let room_label = custom_name.get().trim().to_string();
        let clean_nick = sanitize_six_char(&nick_in.get());
        let final_nick = if clean_nick.is_empty() {
            "TCH101".to_string()
        } else {
            clean_nick
        };

        ctx.identity.set(PlayerIdentity {
            nickname: final_nick,
            class_code: new_code.clone(),
            role: "teacher".into(),
        });
        let code_for_req = new_code.clone();
        spawn_local(async move {
            let payload = serde_json::json!({
                "action": "create",
                "code": code_for_req,
                "name": if room_label.is_empty() { format!("Period {code_for_req} Market Squad") } else { room_label }
            });
            if let Ok(req) = Request::post("/api/classroom").json(&payload) {
                if let Ok(resp) = req.send().await {
                    if let Ok(data) = resp.json::<ClassroomApiResponse>().await {
                        ctx.apply_room_response(data);
                    }
                }
            }
            ctx.fetch_classroom_sync();
        });
        ctx.show_class_modal.set(false);
        ctx.show_toast(format!("Created Room {new_code}! Share this 6-letter code with your class."));
    };

    view! {
        <div
            class="modal-backdrop"
            role="dialog"
            aria-modal="true"
            on:click=move |_| ctx.show_class_modal.set(false)
        >
            <div class="modal-card" style="max-width:480px" on:click=move |ev| ev.stop_propagation()>
                <div class="panel-header">
                    <h2 class="panel-title">"🎓 Class Room & Anonymous ID"</h2>
                    <button type="button" class="btn-secondary" on:click=move |_| ctx.show_class_modal.set(false)>"✕"</button>
                </div>

                <div class="modal-body" style="gap:14px">
                    <div class="helper-box" style="font-size:12.5px">
                        "Zero emails, zero passwords, 100% COPPA-safe. Students join with a 6-character nickname and a 6-character Class Code."
                    </div>

                    <div>
                        <label style="display:block;font-size:12px;font-weight:700;margin-bottom:4px">"Your 6-Char Anonymous Nickname"</label>
                        <div style="display:flex;gap:8px">
                            <input
                                type="text"
                                class="field-input mono"
                                maxlength="6"
                                prop:value=move || nick_in.get()
                                on:input=move |ev| nick_in.set(sanitize_six_char(&event_target_value(&ev)))
                            />
                            <button
                                type="button"
                                class="btn-secondary"
                                on:click=move |_| nick_in.set(generate_six_char_nickname((js_sys::Date::now() as u64).wrapping_mul(31)))
                            >
                                "🎲 Random"
                            </button>
                        </div>
                    </div>

                    <div>
                        <label style="display:block;font-size:12px;font-weight:700;margin-bottom:4px">"Middle School Grade"</label>
                        <div style="display:flex;gap:8px">
                            {["6th", "7th", "8th"].into_iter().map(|g| view! {
                                <button
                                    type="button"
                                    class=move || if grade_in.get() == g { "duo-cat-pill active" } else { "duo-cat-pill" }
                                    on:click=move |_| grade_in.set(g.to_string())
                                >
                                    {g} " Grade"
                                </button>
                            }).collect_view()}
                        </div>
                    </div>

                    <div>
                        <label style="display:block;font-size:12px;font-weight:700;margin-bottom:4px">"6-Char Class Code"</label>
                        <input
                            type="text"
                            class="field-input mono"
                            maxlength="6"
                            prop:value=move || code_in.get()
                            on:input=move |ev| code_in.set(sanitize_six_char(&event_target_value(&ev)))
                        />
                    </div>

                    <button type="button" class="duo-btn-green" style="width:100%" on:click=save_join>
                        "Join / Update Classroom"
                    </button>

                    <div style="border-top:1px solid var(--border-subtle);padding-top:12px;display:flex;flex-direction:column;gap:8px">
                        <div style="font-size:12px;font-weight:700;color:var(--text-secondary)">"Teacher Tools"</div>
                        <input
                            type="text"
                            class="field-input"
                            placeholder="Optional new room name (e.g. Period 3 Econ)"
                            prop:value=move || custom_name.get()
                            on:input=move |ev| custom_name.set(event_target_value(&ev))
                        />
                        <div style="display:flex;gap:8px;flex-wrap:wrap">
                            <button type="button" class="btn-secondary" style="flex:1" on:click=create_room>
                                "+ Create New Class Code"
                            </button>
                            <button
                                type="button"
                                class="duo-btn-blue"
                                style="flex:1"
                                on:click=move |_| {
                                    ctx.show_class_modal.set(false);
                                    ctx.show_teacher_console.set(true);
                                }
                            >
                                "🎓 Teacher Console"
                            </button>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    }
}

fn escape_csv(val: &str) -> String {
    if val.contains(',') || val.contains('"') || val.contains('\n') {
        format!("\"{}\"", val.replace('"', "\"\""))
    } else {
        val.to_string()
    }
}

fn trigger_csv_download(filename: &str, content: &str) {
    let Some(win) = web_sys::window() else { return };
    let Some(doc) = win.document() else { return };
    let arr = js_sys::Array::new();
    arr.push(&wasm_bindgen::JsValue::from_str(content));
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type("text/csv;charset=utf-8;");
    if let Ok(blob) = web_sys::Blob::new_with_str_sequence_and_options(&arr, &opts) {
        if let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) {
            if let Ok(el) = doc.create_element("a") {
                if let Ok(a) = el.dyn_into::<web_sys::HtmlAnchorElement>() {
                    a.set_href(&url);
                    a.set_download(filename);
                    a.click();
                }
            }
            let _ = web_sys::Url::revoke_object_url(&url);
        }
    }
}

#[component]
pub fn TeacherConsoleModal() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let filter_text = RwSignal::new(String::new());

    let export_reflections = move |_| {
        let code = ctx.identity.get_untracked().class_code;
        let refs = ctx.room_reflections.get_untracked();
        let mut lines = vec!["ClassCode,Nickname,Grade,Brand,Side,ReasonTag,ReflectionNote,Timestamp".to_string()];
        for r in refs {
            lines.push(
                [
                    code.as_str(),
                    &r.nickname,
                    &r.grade,
                    &r.symbol,
                    &r.side,
                    &r.tag,
                    &r.note,
                    &r.created_at,
                ]
                .into_iter()
                .map(escape_csv)
                .collect::<Vec<_>>()
                .join(","),
            );
        }
        trigger_csv_download(
            &format!("bullcub-{}-reflections.csv", code.to_lowercase()),
            &lines.join("\n"),
        );
        ctx.show_toast("Downloaded student reflections CSV!");
    };

    let export_gradebook = move |_| {
        let code = ctx.identity.get_untracked().class_code;
        let members = ctx.room_members.get_untracked();
        let mut lines = vec!["ClassCode,Nickname,Grade,MarketCoins,GrowthPct,CalmScore,Badges,XP,Level,LastActive".to_string()];
        for m in members {
            let grade = m.grade.unwrap_or_else(|| "7th".into());
            lines.push(
                [
                    code.clone(),
                    m.nickname,
                    grade,
                    format!("{:.2}", m.equity),
                    format!("{:.2}%", m.return_pct),
                    format!("{:.0}", m.sharpe),
                    m.badges_count.to_string(),
                    m.xp.to_string(),
                    m.level.to_string(),
                    m.updated_at,
                ]
                .iter()
                .map(|s| escape_csv(s))
                .collect::<Vec<_>>()
                .join(","),
            );
        }
        trigger_csv_download(
            &format!("bullcub-{}-gradebook.csv", code.to_lowercase()),
            &lines.join("\n"),
        );
        ctx.show_toast("Downloaded classroom gradebook CSV!");
    };

    view! {
        <div
            class="modal-backdrop"
            role="dialog"
            aria-modal="true"
            on:click=move |_| ctx.show_teacher_console.set(false)
        >
            <div class="modal-card" style="max-width:820px" on:click=move |ev| ev.stop_propagation()>
                <div class="panel-header">
                    <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap">
                        <h2 class="panel-title">
                            {move || format!("🎓 Teacher Pro Console — {}", ctx.room_name.get())}
                        </h2>
                        <span class="meta-tag mono">{move || ctx.identity.get().class_code}</span>
                    </div>
                    <button type="button" class="btn-secondary" on:click=move |_| ctx.show_teacher_console.set(false)>"✕"</button>
                </div>

                <div class="modal-body" style="gap:16px">
                    <div style="display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:10px">
                        <div class="stat-cell">
                            <div class="stat-label">"Students Online"</div>
                            <div class="stat-value">{move || ctx.room_members.get().len()}</div>
                        </div>
                        <div class="stat-cell">
                            <div class="stat-label">"Class Avg Coins"</div>
                            <div class="stat-value" style="font-size:13.5px">
                                {move || {
                                    let ms = ctx.room_members.get();
                                    let avg = if ms.is_empty() {
                                        10_000.0
                                    } else {
                                        ms.iter().map(|m| m.equity).sum::<f64>() / ms.len() as f64
                                    };
                                    format_mc(avg, 0)
                                }}
                            </div>
                        </div>
                        <div class="stat-cell">
                            <div class="stat-label">"Analyst Notes"</div>
                            <div class="stat-value">{move || ctx.room_reflections.get().len()}</div>
                        </div>
                        <div class="stat-cell">
                            <div class="stat-label">"Room Sync"</div>
                            <div class="stat-value" style="font-size:12px">
                                {move || if ctx.room_storage_mode.get() == "upstash-redis" { "Cloud Multi-Device" } else { "Rust Persisted" }}
                            </div>
                        </div>
                    </div>

                    // Live Kahoot-Style Pacing Deck
                    <div style="padding:14px 16px;border-radius:14px;background:#0f172a;color:#fff;display:flex;flex-direction:column;gap:12px">
                        <div style="display:flex;justify-content:space-between;align-items:center;gap:10px;flex-wrap:wrap">
                            <div>
                                <div style="font-size:11px;font-weight:700;text-transform:uppercase;color:#fcd34d">
                                    "Live Classroom Pacing (Kahoot Style)"
                                </div>
                                <div style="font-size:15px;font-weight:700;margin-top:2px">
                                    {move || if ctx.teacher_paced.get() {
                                        format!("Teacher-Paced Active · Unlocked up to Month {} of 10", ctx.unlocked_boss_month.get())
                                    } else {
                                        "Self-Paced Mode (Students advance Boss Game on their own)".to_string()
                                    }}
                                </div>
                            </div>

                            <label style="display:inline-flex;align-items:center;gap:7px;padding:6px 12px;border-radius:8px;background:rgba(255,255,255,0.12);cursor:pointer;font-size:12.5px;font-weight:600">
                                <input
                                    id="teacher-paced-toggle"
                                    type="checkbox"
                                    prop:checked=move || ctx.teacher_paced.get()
                                    on:change=move |ev| {
                                        let checked = event_target_checked(&ev);
                                        ctx.update_pacing(Some(checked), None, None);
                                    }
                                />
                                "Teacher-Paced Mode"
                            </label>
                        </div>

                        <Show when=move || ctx.teacher_paced.get()>
                            <div style="font-size:12.5px;color:#cbd5e1">
                                <strong>{move || format!("Month {} Headline: ", ctx.unlocked_boss_month.get())}</strong>
                                {move || {
                                    let all_rounds = boss_game_rounds();
                                    let idx = (ctx.unlocked_boss_month.get().saturating_sub(1) as usize).min(all_rounds.len() - 1);
                                    format!("“{}”", all_rounds[idx].headline)
                                }}
                            </div>
                            <div style="display:flex;gap:8px;flex-wrap:wrap">
                                <button
                                    id="teacher-advance-month-btn"
                                    type="button"
                                    class="duo-btn-green"
                                    style="padding:8px 14px;font-size:12.5px"
                                    disabled={move || ctx.unlocked_boss_month.get() >= 10}
                                    on:click=move |_| {
                                        let next = (ctx.unlocked_boss_month.get() + 1).min(10);
                                        ctx.update_pacing(None, Some(next), Some(false));
                                    }
                                >
                                    {move || format!("⏩ Unlock Month {} for Class", (ctx.unlocked_boss_month.get() + 1).min(10))}
                                </button>
                                <button
                                    id="teacher-pause-btn"
                                    type="button"
                                    class="btn-secondary"
                                    on:click=move |_| {
                                        let paused = !ctx.boss_headline_paused.get();
                                        ctx.update_pacing(None, None, Some(paused));
                                    }
                                >
                                    {move || if ctx.boss_headline_paused.get() { "▶ Resume Class" } else { "⏸ Pause to Discuss" }}
                                </button>
                                <button
                                    type="button"
                                    class="btn-secondary"
                                    on:click=move |_| ctx.update_pacing(None, Some(1), Some(false))
                                >
                                    "↻ Reset to Month 1"
                                </button>
                            </div>
                        </Show>
                    </div>

                    // Reflections Feed & CSV Grading Exports
                    <div>
                        <div style="display:flex;justify-content:space-between;align-items:center;gap:10px;flex-wrap:wrap;margin-bottom:10px">
                            <div>
                                <h3 class="panel-title">"Student “Why This Pick?” Reflections"</h3>
                                <div class="panel-subtitle">"Anonymous 6-letter nicknames only (COPPA-safe) · Export to CSV for grading"</div>
                            </div>
                            <div style="display:flex;gap:8px;flex-wrap:wrap">
                                <button
                                    id="export-reflections-csv-btn"
                                    type="button"
                                    class="btn-secondary"
                                    on:click=export_reflections
                                >
                                    "⬇ Export Notes CSV"
                                </button>
                                <button
                                    id="export-gradebook-csv-btn"
                                    type="button"
                                    class="btn-primary"
                                    on:click=export_gradebook
                                >
                                    "⬇ Export Gradebook CSV"
                                </button>
                            </div>
                        </div>

                        <input
                            type="text"
                            class="field-input"
                            style="margin-bottom:10px"
                            placeholder="🔍 Filter by 6-letter nickname, brand (SPY, RBLX), or reason..."
                            prop:value=move || filter_text.get()
                            on:input=move |ev| filter_text.set(event_target_value(&ev))
                        />

                        <div class="panel" style="max-height:240px;overflow-y:auto">
                            {move || {
                                let q = filter_text.get().trim().to_lowercase();
                                let filtered: Vec<_> = ctx.room_reflections.get().into_iter().filter(|r| {
                                    q.is_empty()
                                        || r.nickname.to_lowercase().contains(&q)
                                        || r.symbol.to_lowercase().contains(&q)
                                        || r.tag.to_lowercase().contains(&q)
                                        || r.note.to_lowercase().contains(&q)
                                }).collect();

                                if filtered.is_empty() {
                                    return view! {
                                        <div style="padding:20px;text-align:center;color:var(--text-muted);font-size:13px">
                                            "No student reflections yet. Notes appear here automatically when students explain a pick!"
                                        </div>
                                    }.into_any();
                                }

                                view! {
                                    <table class="data-table">
                                        <thead>
                                            <tr>
                                                <th>"Student"</th>
                                                <th>"Pick"</th>
                                                <th>"Reason Tag"</th>
                                                <th>"Written Reflection"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {filtered.into_iter().map(|r| view! {
                                                <tr>
                                                    <td class="mono" style="font-weight:700;white-space:nowrap">
                                                        {r.nickname} " "
                                                        <span style="font-weight:500;color:var(--text-muted);font-size:11px">
                                                            {format!("({})", r.grade)}
                                                        </span>
                                                    </td>
                                                    <td style="white-space:nowrap">
                                                        <span class=if r.side == "BUY" { "change-badge gain" } else { "change-badge loss" }>
                                                            {format!("{} {}", r.side, r.symbol)}
                                                        </span>
                                                    </td>
                                                    <td><span class="meta-tag">{r.tag}</span></td>
                                                    <td style="font-size:12.5px">{r.note}</td>
                                                </tr>
                                            }).collect_view()}
                                        </tbody>
                                    </table>
                                }.into_any()
                            }}
                        </div>
                    </div>
                </div>
            </div>
        </div>
    }
}
