use crate::state::AppCtx;
use bullcub_core::{
    boss_game_rounds, format_mc, generate_six_char_nickname, next_locked_title,
    sanitize_six_char, STAR_CHEST_STARS,
};
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

#[component]
pub fn StarChestModal() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    // A Star Chest always gives the same reward: fixed Cub Stars plus the
    // next locked title. No random rarity rolls.
    let opened = RwSignal::new(None::<Option<&'static str>>);

    let open_chest = move |_| {
        if opened.get().is_some() {
            return;
        }
        let owned = ctx.game_meta.get_untracked().owned_titles;
        opened.set(Some(next_locked_title(&owned)));
    };

    let claim = move |_| {
        if let Some(title) = opened.get() {
            ctx.game_meta.update(|m| {
                m.cub_stars += STAR_CHEST_STARS;
                m.chests_ready = m.chests_ready.saturating_sub(1);
                if let Some(t) = title {
                    if !m.owned_titles.iter().any(|o| o == t) {
                        m.owned_titles.push(t.to_string());
                    }
                    m.equipped_title = t.to_string();
                }
            });
            ctx.pop_confetti();
            ctx.show_toast(match title {
                Some(t) => format!("+{STAR_CHEST_STARS} ★ & unlocked “{t}”!"),
                None => format!("+{STAR_CHEST_STARS} Cub Stars!"),
            });
        }
        ctx.show_star_chest.set(false);
    };

    view! {
        <div
            class="modal-backdrop"
            role="dialog"
            aria-modal="true"
            on:click=move |_| {
                if opened.get().is_some() {
                    claim(());
                } else {
                    ctx.show_star_chest.set(false);
                }
            }
        >
            <div
                class="modal-card"
                style="max-width:440px;text-align:center;background:#ffffff;box-shadow:0 0 40px rgba(255, 208, 0, 0.6), 0 24px 60px rgba(15,23,42,0.22)"
                on:click=move |ev| ev.stop_propagation()
            >
                <div class="panel-header">
                    <h2 class="panel-title">"✨ Star Chest"</h2>
                    <button
                        type="button"
                        class="btn-secondary"
                        on:click=move |_| {
                            if opened.get().is_some() {
                                claim(());
                            } else {
                                ctx.show_star_chest.set(false);
                            }
                        }
                    >
                        "✕"
                    </button>
                </div>

                <div class="modal-body" style="align-items:center;padding:26px 22px 24px;gap:16px">
                    <button
                        id="star-chest-btn"
                        type="button"
                        class={move || if opened.get().is_some() { "star-chest-btn shake" } else { "star-chest-btn" }}
                        on:click=open_chest
                    >
                        <img src="/art/bullcub-star-chest.webp" alt="Star Chest" />
                    </button>

                    {move || match opened.get() {
                        None => view! {
                            <div class="stack" style="align-items:center;gap:10px">
                                <div style="font-family:var(--font-display);font-size:19px;font-weight:800;color:#0f172a">
                                    "Tap to open!"
                                </div>
                                <div style="font-size:12.5px;font-weight:500;color:var(--text-secondary)">
                                    {format!("Every chest: +{STAR_CHEST_STARS} Cub Stars and your next title. Earned from smart market moves.")}
                                </div>
                            </div>
                        }.into_any(),
                        Some(title) => view! {
                            <div class="stack" style="width:100%;gap:12px">
                                <div style="background:#fffbeb;border:1px solid #fde68a;border-radius:14px;padding:14px;display:flex;flex-direction:column;gap:8px">
                                    <div style="font-size:21px;font-weight:800;color:#b45309">
                                        {format!("⭐ +{STAR_CHEST_STARS} Cub Stars")}
                                    </div>
                                    {title.map(|t| view! {
                                        <div style="font-size:13.5px;font-weight:700;color:#0284c7">
                                            {format!("🏆 New Title: “{t}”")}
                                        </div>
                                    })}
                                </div>
                                <button
                                    id="claim-star-chest-btn"
                                    type="button"
                                    class="duo-btn-green"
                                    style="width:100%"
                                    on:click=move |_| claim(())
                                >
                                    "Claim"
                                </button>
                            </div>
                        }.into_any(),
                    }}
                </div>
            </div>
        </div>
    }
}

fn copy_to_clipboard(text: &str) -> bool {
    if let Some(win) = web_sys::window() {
        let clip = win.navigator().clipboard();
        let _ = clip.write_text(text);
        return true;
    }
    false
}

#[component]
pub fn ClassroomModal() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let init_id = ctx.identity.get_untracked();
    let nick_in = RwSignal::new(init_id.nickname);
    let code_in = RwSignal::new(init_id.class_code);
    let grade_in = RwSignal::new(ctx.game_meta.get_untracked().grade);
    let custom_name = RwSignal::new(String::new());
    let key_in = RwSignal::new(String::new());
    let transfer_in = RwSignal::new(String::new());
    let form_err = RwSignal::new(None::<String>);
    let busy = RwSignal::new(false);

    let save_join = move |_| {
        let nick = sanitize_six_char(&nick_in.get_untracked());
        let code = sanitize_six_char(&code_in.get_untracked());
        let g = grade_in.get_untracked();
        if code.len() != 6 {
            form_err.set(Some("Class codes have 6 letters and numbers. Ask your teacher.".into()));
            return;
        }
        if nick.len() < 3 {
            form_err.set(Some("Pick a nickname with 3 to 6 letters or numbers.".into()));
            return;
        }
        busy.set(true);
        spawn_local(async move {
            let res = ctx.join_room(code.clone(), nick.clone(), g.clone()).await;
            busy.set(false);
            match res {
                Ok(()) => {
                    ctx.game_meta.update(|m| m.grade = g.clone());
                    ctx.show_class_modal.set(false);
                    ctx.show_toast(format!("Joined class {code} as {nick} ({g} Grade)!"));
                }
                Err(e) => form_err.set(Some(e)),
            }
        });
    };

    let restore_device = move |_| {
        let code = transfer_in.get_untracked();
        form_err.set(None);
        busy.set(true);
        spawn_local(async move {
            let res = ctx.restore_transfer_code(code).await;
            busy.set(false);
            match res {
                Ok(()) => {
                    ctx.show_class_modal.set(false);
                    ctx.show_toast("Portfolio & class restored on this device!");
                }
                Err(e) => form_err.set(Some(e)),
            }
        });
    };

    let create_room = move |_| {
        let room_label = custom_name.get_untracked().trim().to_string();
        busy.set(true);
        spawn_local(async move {
            let res = ctx.create_room(room_label).await;
            busy.set(false);
            match res {
                Ok((code, _key)) => {
                    ctx.show_class_modal.set(false);
                    ctx.show_teacher_console.set(true);
                    ctx.show_toast(format!("Created class {code}! Share the code with students."));
                }
                Err(e) => form_err.set(Some(e)),
            }
        });
    };

    let unlock_teacher = move |_| {
        let code = sanitize_six_char(&code_in.get_untracked());
        let key = key_in.get_untracked().trim().to_lowercase();
        busy.set(true);
        spawn_local(async move {
            let res = ctx.unlock_teacher(code, key).await;
            busy.set(false);
            match res {
                Ok(()) => {
                    ctx.show_class_modal.set(false);
                    ctx.show_teacher_console.set(true);
                }
                Err(e) => form_err.set(Some(e)),
            }
        });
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
                        "No emails or passwords. Students join with a made-up nickname and the 6-character class code from their teacher. Don't use your real name."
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
                                on:click=move |_| nick_in.set(generate_six_char_nickname((js_sys::Math::random() * 1e15) as u64))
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

                    {move || form_err.get().map(|e| view! {
                        <div class="alert-box warn">{e}</div>
                    })}

                    <button type="button" class="duo-btn-green" style="width:100%" disabled=move || busy.get() on:click=save_join>
                        "Join Class"
                    </button>

                    <div style="border-top:1px solid var(--border-subtle);padding-top:12px;display:flex;flex-direction:column;gap:8px">
                        <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap">
                            <span style="font-size:12px;font-weight:700;color:var(--text-secondary)">"Switching Chromebooks?"</span>
                            <button
                                type="button"
                                class="btn-secondary"
                                style="padding:5px 10px;font-size:11.5px"
                                on:click=move |_| {
                                    let tok = ctx.identity.get_untracked().token;
                                    if tok.is_empty() {
                                        ctx.show_toast("Connect to BullCub first to get a Transfer Code.");
                                    } else {
                                        copy_to_clipboard(&tok);
                                        ctx.show_toast("Copied your private Transfer Code! Keep it secret.");
                                    }
                                }
                            >
                                "📋 Copy My Transfer Code"
                            </button>
                        </div>
                        <div style="display:flex;gap:8px">
                            <input
                                type="text"
                                class="field-input mono"
                                placeholder="Paste Transfer Code to restore portfolio"
                                prop:value=move || transfer_in.get()
                                on:input=move |ev| transfer_in.set(event_target_value(&ev))
                            />
                            <button type="button" class="btn-secondary" disabled=move || busy.get() on:click=restore_device>
                                "Restore"
                            </button>
                        </div>
                    </div>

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
                            <button type="button" class="btn-secondary" style="flex:1" disabled=move || busy.get() on:click=create_room>
                                "+ Create New Class"
                            </button>
                        </div>
                        <div style="font-size:12px;color:var(--text-secondary)">
                            "Teacher on a new device? Type your class code above and your teacher key here."
                        </div>
                        <div style="display:flex;gap:8px">
                            <input
                                type="text"
                                class="field-input mono"
                                placeholder="Teacher key"
                                prop:value=move || key_in.get()
                                on:input=move |ev| key_in.set(event_target_value(&ev))
                            />
                            <button type="button" class="duo-btn-blue" disabled=move || busy.get() on:click=unlock_teacher>
                                "🎓 Open Console"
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
    let show_key = RwSignal::new(false);

    let export_reflections = move |_| {
        let code = ctx.identity.get_untracked().class_code;
        let refs = ctx.room_reflections.get_untracked();
        let mut lines = vec!["ClassCode,Nickname,Grade,Brand,Side,ReasonTag,ReflectionNote,Approved,Timestamp".to_string()];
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
                    if r.approved { "yes" } else { "no" },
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
        let mut lines = vec!["ClassCode,Nickname,Grade,MarketCoins,GrowthPct,CalmScore,Positions,FilledTrades,Resets,LastActive".to_string()];
        for m in members {
            lines.push(
                [
                    code.clone(),
                    m.nickname,
                    m.grade,
                    format!("{:.2}", m.equity),
                    format!("{:.2}%", m.return_pct),
                    m.calm_score.to_string(),
                    m.positions.to_string(),
                    m.filled_trades.to_string(),
                    m.reset_count.to_string(),
                    m.last_active,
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

                <Show
                    when=move || ctx.identity.get().is_teacher()
                    fallback=move || view! {
                        <div class="modal-body">
                            <div class="helper-box" style="font-size:13px">
                                "Teacher tools need this class's teacher key. Open “🎓 Class” and use "
                                <strong>"Create New Class"</strong>
                                " or enter your class code and teacher key."
                            </div>
                        </div>
                    }
                >
                <div class="modal-body" style="gap:16px">
                    <div class="helper-box" style="font-size:12.5px;display:flex;justify-content:space-between;align-items:center;gap:10px;flex-wrap:wrap">
                        <div>
                            "Class code for students: " <strong class="mono">{move || ctx.identity.get().class_code}</strong>
                            " · Teacher key (hidden for projector safety): "
                            <strong class="mono">
                                {move || if show_key.get() {
                                    ctx.identity.get().teacher_key
                                } else {
                                    "••••••••••••••••".to_string()
                                }}
                            </strong>
                        </div>
                        <div style="display:flex;gap:6px;flex-wrap:wrap">
                            <button
                                type="button"
                                class="btn-secondary"
                                style="padding:4px 10px;font-size:11.5px"
                                on:click=move |_| show_key.update(|v| *v = !*v)
                            >
                                {move || if show_key.get() { "🙈 Hide Key" } else { "👁 Show Key" }}
                            </button>
                            <button
                                type="button"
                                class="btn-secondary"
                                style="padding:4px 10px;font-size:11.5px"
                                on:click=move |_| {
                                    let k = ctx.identity.get_untracked().teacher_key;
                                    copy_to_clipboard(&k);
                                    ctx.show_toast("Copied secret teacher key to clipboard.");
                                }
                            >
                                "📋 Copy Key"
                            </button>
                        </div>
                    </div>
                    <div style="display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:10px">
                        <div class="stat-cell">
                            <div class="stat-label">"Students"</div>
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
                            <div class="stat-label">"Notes"</div>
                            <div class="stat-value">{move || ctx.room_reflections.get().len()}</div>
                        </div>
                        <div class="stat-cell">
                            <div class="stat-label">"Waiting for You"</div>
                            <div class="stat-value">{move || ctx.room_reflections.get().iter().filter(|r| !r.approved).count()}</div>
                        </div>
                    </div>

                    // Live Kahoot-Style Pacing & Classroom Controls Deck
                    <div style="padding:14px 16px;border-radius:14px;background:#0f172a;color:#fff;display:flex;flex-direction:column;gap:12px">
                        <div style="display:flex;justify-content:space-between;align-items:center;gap:10px;flex-wrap:wrap">
                            <div>
                                <div style="font-size:11px;font-weight:700;text-transform:uppercase;color:#fcd34d">
                                    "Live Classroom Pacing & Guardrails"
                                </div>
                                <div style="font-size:15px;font-weight:700;margin-top:2px">
                                    {move || if ctx.teacher_paced.get() {
                                        format!("Teacher-Paced Active · Unlocked up to Month {} of 10", ctx.unlocked_boss_month.get())
                                    } else {
                                        "Self-Paced Mode (Students advance Boss Game on their own)".to_string()
                                    }}
                                </div>
                            </div>

                            <div style="display:flex;gap:8px;flex-wrap:wrap">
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
                                    "Teacher-Paced Boss"
                                </label>
                                <label style="display:inline-flex;align-items:center;gap:7px;padding:6px 12px;border-radius:8px;background:rgba(255,255,255,0.12);cursor:pointer;font-size:12.5px;font-weight:600">
                                    <input
                                        id="teacher-lock-resets-toggle"
                                        type="checkbox"
                                        prop:checked=move || ctx.resets_locked.get()
                                        on:change=move |ev| {
                                            let checked = event_target_checked(&ev);
                                            ctx.update_resets_locked(checked);
                                        }
                                    />
                                    "🔒 Lock Resets"
                                </label>
                            </div>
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
                                <div class="panel-subtitle">"Students see a note only after you approve it. Delete anything with real names or personal info."</div>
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

                        <div class="panel table-wrap" style="max-height:240px;overflow-y:auto">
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
                                                <th>"Status"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {filtered.into_iter().map(|r| {
                                                let approve_id = r.id.clone();
                                                let delete_id = r.id.clone();
                                                let approved = r.approved;
                                                view! {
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
                                                    <td style="white-space:nowrap">
                                                        {if approved {
                                                            view! { <span class="change-badge gain">"Shown"</span> }.into_any()
                                                        } else {
                                                            view! {
                                                                <button
                                                                    type="button"
                                                                    class="duo-btn-green"
                                                                    style="padding:4px 10px;font-size:11.5px"
                                                                    on:click=move |_| ctx.moderate_reflection(approve_id.clone(), "approve")
                                                                >
                                                                    "Approve"
                                                                </button>
                                                            }.into_any()
                                                        }}
                                                        <button
                                                            type="button"
                                                            class="btn-secondary"
                                                            style="padding:4px 10px;font-size:11.5px;margin-left:6px"
                                                            on:click=move |_| ctx.moderate_reflection(delete_id.clone(), "delete")
                                                        >
                                                            "Delete"
                                                        </button>
                                                    </td>
                                                </tr>
                                            }}).collect_view()}
                                        </tbody>
                                    </table>
                                }.into_any()
                            }}
                        </div>
                    </div>

                    // Class Roster Management (free stuck nicknames from wiped Chromebooks)
                    <div>
                        <h3 class="panel-title">"Class Roster & Nickname Recovery"</h3>
                        <div class="panel-subtitle" style="margin-bottom:8px">
                            "Remove a nickname if a student switched Chromebooks without their Transfer Code and needs to rejoin."
                        </div>
                        <div class="panel table-wrap" style="max-height:190px;overflow-y:auto">
                            {move || {
                                let members = ctx.room_members.get();
                                if members.is_empty() {
                                    return view! {
                                        <div style="padding:16px;text-align:center;color:var(--text-muted);font-size:13px">
                                            "No students have joined yet."
                                        </div>
                                    }.into_any();
                                }
                                view! {
                                    <table class="data-table">
                                        <thead>
                                            <tr>
                                                <th>"Nickname"</th>
                                                <th>"Coins"</th>
                                                <th>"Calm"</th>
                                                <th>"Resets"</th>
                                                <th>"Action"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {members.into_iter().map(|m| {
                                                let nick_rm = m.nickname.clone();
                                                view! {
                                                    <tr>
                                                        <td class="mono" style="font-weight:700">{m.nickname} " (" {m.grade} ")"</td>
                                                        <td class="mono">{format_mc(m.equity, 0)}</td>
                                                        <td class="mono">{format!("{}/100", m.calm_score)}</td>
                                                        <td class="mono">{m.reset_count}</td>
                                                        <td>
                                                            <button
                                                                type="button"
                                                                class="btn-secondary"
                                                                style="padding:4px 10px;font-size:11.5px"
                                                                on:click=move |_| ctx.remove_member(nick_rm.clone())
                                                            >
                                                                "Remove"
                                                            </button>
                                                        </td>
                                                    </tr>
                                                }
                                            }).collect_view()}
                                        </tbody>
                                    </table>
                                }.into_any()
                            }}
                        </div>
                    </div>
                </div>
                </Show>
            </div>
        </div>
    }
}
