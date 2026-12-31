mod avatar;
mod boss_game;
mod brand_deck;
mod drip_bag;
mod learn_path;
mod modals;
mod price_chart;
mod squad_league;
mod state;

use avatar::BullCubAvatar;
use boss_game::BossGameTab;
use brand_deck::BrandDeckTab;
use bullcub_core::format_mc;
use drip_bag::DripBagTab;
use learn_path::LearnPathTab;
use leptos::prelude::*;
use modals::{ClassroomModal, StarChestModal, TeacherConsoleModal};
use squad_league::SquadLeagueTab;
use state::{AppCtx, TabId};
use wasm_bindgen_futures::spawn_local;

#[component]
fn App() -> impl IntoView {
    let ctx = AppCtx::init();
    provide_context(ctx);

    // Quotes every 8s; portfolio (fills open limit orders) and class every 32s.
    spawn_local(async move {
        let mut n: u32 = 0;
        loop {
            gloo_timers::future::TimeoutFuture::new(8_000).await;
            n = n.wrapping_add(1);
            ctx.refresh_quotes();
            if n.is_multiple_of(4) {
                ctx.refresh_portfolio();
                ctx.refresh_room();
            }
        }
    });

    let class_label = move || {
        let code = ctx.identity.get().class_code;
        if code.is_empty() { "Join a class".to_string() } else { code }
    };

    let level_sig = Signal::derive(move || ctx.progress().level);
    let cosmetic_sig = Signal::derive(move || ctx.game_meta.get().equipped_cosmetic);

    let nav_items = [
        (TabId::Learn, "nav-learn", "The Path", "Path", "🧭", "#ecfdf3"),
        (TabId::Shop, "nav-shop", "Brand Deck", "Brands", "🎸", "#f0f9ff"),
        (TabId::Boss, "nav-boss", "Boss Stage", "Boss", "🔥", "#fff1f2"),
        (TabId::Backpack, "nav-backpack", "Drip Bag", "Bag", "🎒", "#fffbeb"),
        (TabId::Leagues, "nav-leagues", "Squad League", "Squad", "🏆", "#f5f3ff"),
    ];

    view! {
        <div class="duo-app">
            // Left Sidebar (Desktop)
            <aside class="duo-sidebar" aria-label="Primary Navigation">
                <a
                    href="#top"
                    class="duo-brand-logo"
                    on:click=move |ev| {
                        ev.prevent_default();
                        ctx.active_tab.set(TabId::Learn);
                    }
                >
                    <BullCubAvatar level=level_sig cosmetic=cosmetic_sig size=40 />
                    <div>
                        <div class="duo-brand-wordmark">
                            "Bull" <span style="color:var(--duo-green)">"Cub"</span>
                        </div>
                        <div class="duo-brand-sub">"Grades 6–8"</div>
                    </div>
                </a>

                <nav class="duo-side-nav">
                    {nav_items.into_iter().map(|(tab, id, label, _mob, emoji, bg)| view! {
                        <button
                            id=id
                            type="button"
                            class=move || if ctx.active_tab.get() == tab { "duo-nav-item active" } else { "duo-nav-item" }
                            on:click=move |_| {
                                ctx.active_tab.set(tab);
                                if tab == TabId::Shop {
                                    ctx.studio_open.set(false);
                                }
                            }
                        >
                            <span class="duo-nav-icon-badge" style=format!("background:{bg}")>{emoji}</span>
                            <span>{label}</span>
                        </button>
                    }).collect_view()}
                </nav>

                <div class="duo-sidebar-footer">
                    <button
                        type="button"
                        class="duo-room-pill"
                        style="width:100%;justify-content:center"
                        on:click=move |_| ctx.show_class_modal.set(true)
                    >
                        "🎓 "
                        <span class="mono">{class_label}</span>
                        " · "
                        <span class="mono">{move || ctx.identity.get().nickname}</span>
                    </button>
                </div>
            </aside>

            // Main Content Column
            <div class="duo-content-col">
                <header class="duo-stats-bar">
                    <div class="duo-mobile-brand">
                        <BullCubAvatar level=level_sig cosmetic=cosmetic_sig size=34 />
                        <span class="duo-brand-wordmark" style="font-size:20px">
                            "Bull" <span style="color:var(--duo-green)">"Cub"</span>
                        </span>
                    </div>

                    <div class="duo-stats-pills">
                        <div class="duo-stat-pill streak" title="Daily Streak">
                            <span>"🔥 " {move || ctx.game_meta.get().streak}</span>
                        </div>

                        <div class="duo-stat-pill stars" title="Spend Cub Stars in Drip Locker">
                            <span>"⭐ " {move || format!("{} ★", ctx.game_meta.get().cub_stars)}</span>
                        </div>

                        <div class="duo-stat-pill coins" title="Total Virtual Market Coins">
                            <span class="mono">{move || format_mc(ctx.metrics().equity, 0)}</span>
                            <span
                                class={move || if ctx.metrics().total_return_pct >= 0.0 { "change-badge gain" } else { "change-badge loss" }}
                                style="font-size:11px;padding:1px 6px"
                            >
                                {move || {
                                    let raw = ctx.metrics().total_return_pct;
                                    let p = if raw.abs() < 0.05 { 0.0 } else { raw };
                                    format!("{}{:.1}%", if p >= 0.0 { "+" } else { "" }, p)
                                }}
                            </span>
                        </div>
                    </div>

                    <button
                        id="open-classroom-btn"
                        type="button"
                        class="duo-room-pill"
                        on:click=move |_| ctx.show_class_modal.set(true)
                        title="Switch Class Code or Nickname"
                    >
                        "🎓 " <span class="mono">{class_label}</span>
                    </button>
                </header>

                <main class="duo-stage">
                    {move || match ctx.active_tab.get() {
                        TabId::Learn => view! { <LearnPathTab /> }.into_any(),
                        TabId::Shop => view! { <BrandDeckTab /> }.into_any(),
                        TabId::Boss => view! { <BossGameTab /> }.into_any(),
                        TabId::Backpack => view! { <DripBagTab /> }.into_any(),
                        TabId::Leagues => view! { <SquadLeagueTab /> }.into_any(),
                    }}
                </main>
            </div>

            // Mobile Bottom Navigation
            <nav class="mobile-bottom-nav" aria-label="Mobile Navigation">
                {nav_items.into_iter().map(|(tab, _id, _label, mob, emoji, _bg)| view! {
                    <button
                        type="button"
                        class=move || if ctx.active_tab.get() == tab { "mobile-nav-btn active" } else { "mobile-nav-btn" }
                        on:click=move |_| {
                            ctx.active_tab.set(tab);
                            if tab == TabId::Shop {
                                ctx.studio_open.set(false);
                            }
                        }
                    >
                        <span style="font-size:19px">{emoji}</span>
                        <span>{mob}</span>
                    </button>
                }).collect_view()}
            </nav>

            // Modals
            <Show when=move || ctx.show_star_chest.get()>
                <StarChestModal />
            </Show>
            <Show when=move || ctx.show_class_modal.get()>
                <ClassroomModal />
            </Show>
            <Show when=move || ctx.show_teacher_console.get()>
                <TeacherConsoleModal />
            </Show>

            // Confetti Celebration Burst
            {move || {
                let tick = ctx.confetti_tick.get();
                (tick > 0).then(|| {
                    let colors = ["#22c55e", "#0ea5e9", "#f59e0b", "#f43f5e", "#7c3aed", "#06b6d4"];
                    view! {
                        <div class="duo-confetti-layer" aria-hidden="true" data-tick=tick>
                            {(0..18usize).map(|i| {
                                let angle = (i as f64 / 18.0) * std::f64::consts::TAU + (tick as f64 * 0.37);
                                let dist = 90.0 + ((i * 37 + tick as usize * 13) % 95) as f64;
                                let tx = (angle.cos() * dist).round() as i32;
                                let ty = (angle.sin() * dist - 25.0).round() as i32;
                                let rot = ((i as i32 * 55 + tick as i32 * 40) % 360) - 180;
                                let col = colors[(i + tick as usize) % colors.len()];
                                view! {
                                    <span
                                        class="duo-confetti-piece"
                                        style=format!(
                                            "width:9px;height:13px;background:{col};--tx:{tx}px;--ty:{ty}px;--rot:{rot}deg"
                                        )
                                    />
                                }
                            }).collect_view()}
                        </div>
                    }
                })
            }}

            // Toast Notification
            {move || ctx.toast.get().map(|msg| view! {
                <div class="toast" role="status">{msg}</div>
            })}
        </div>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}
