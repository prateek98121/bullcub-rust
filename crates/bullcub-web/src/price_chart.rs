use bullcub_core::{format_mc, OhlcvBar};
use leptos::prelude::*;

/// Pure-Rust interactive SVG Area & Candlestick chart (zero JS charting dependencies).
#[component]
pub fn PriceChart(
    #[prop(into)] bars: Signal<Vec<OhlcvBar>>,
    #[prop(into)] candles_mode: Signal<bool>,
    #[prop(into)] is_positive: Signal<bool>,
    #[prop(into)] avg_cost: Signal<Option<f64>>,
    #[prop(into)] symbol: Signal<String>,
) -> impl IntoView {
    let hover_idx = RwSignal::new(None::<usize>);

    view! {
        <div style="width:100%;height:100%;display:flex;flex-direction:column;gap:8px">
            {move || {
                let data = bars.get();
                if data.is_empty() {
                    return view! {
                        <div style="padding:48px;text-align:center;color:var(--text-muted);font-weight:600">
                            "Loading Rust chart engine..."
                        </div>
                    }.into_any();
                }

                let w = 680.0_f64;
                let h = 250.0_f64;
                let pad_l = 14.0_f64;
                let pad_r = 66.0_f64;
                let pad_t = 16.0_f64;
                let pad_b = 24.0_f64;
                let plot_w = w - pad_l - pad_r;
                let plot_h = h - pad_t - pad_b;

                let mut min_p = data.iter().map(|b| b.low).fold(f64::INFINITY, f64::min);
                let mut max_p = data.iter().map(|b| b.high).fold(f64::NEG_INFINITY, f64::max);
                if let Some(cost) = avg_cost.get() {
                    min_p = min_p.min(cost);
                    max_p = max_p.max(cost);
                }
                let span = (max_p - min_p).max(0.5);
                min_p -= span * 0.06;
                max_p += span * 0.06;
                let span = (max_p - min_p).max(0.5);

                let n = data.len();
                let x_at = |i: usize| -> f64 {
                    if n <= 1 { pad_l + plot_w / 2.0 }
                    else { pad_l + (i as f64 / (n - 1) as f64) * plot_w }
                };
                let y_at = |p: f64| -> f64 {
                    pad_t + ((max_p - p) / span) * plot_h
                };

                let stroke_col = if is_positive.get() { "#16a34a" } else { "#e11d48" };
                let grad_id = format!("area-grad-{}", symbol.get().replace('.', "_"));

                let mut line_d = String::new();
                for (i, b) in data.iter().enumerate() {
                    let x = x_at(i);
                    let y = y_at(b.close);
                    if i == 0 {
                        line_d.push_str(&format!("M{x:.1} {y:.1}"));
                    } else {
                        line_d.push_str(&format!(" L{x:.1} {y:.1}"));
                    }
                }
                let area_d = format!(
                    "{line_d} L{:.1} {:.1} L{:.1} {:.1} Z",
                    x_at(n - 1),
                    pad_t + plot_h,
                    x_at(0),
                    pad_t + plot_h
                );

                let grid_levels: Vec<(f64, String)> = (0..4)
                    .map(|k| {
                        let frac = k as f64 / 3.0;
                        let px = max_p - frac * span;
                        (y_at(px), format!("{px:.0}"))
                    })
                    .collect();

                let active_bar = hover_idx
                    .get()
                    .and_then(|i| data.get(i).cloned())
                    .or_else(|| data.last().cloned());

                let candle_w = (plot_w / n.max(1) as f64 * 0.62).clamp(2.5, 11.0);
                let is_candles = candles_mode.get();

                view! {
                    <div style="width:100%">
                        {active_bar.map(|b| view! {
                            <div style="display:flex;justify-content:space-between;align-items:center;font-size:11.5px;color:var(--text-secondary);padding:0 4px 6px;flex-wrap:wrap;gap:8px">
                                <span class="mono" style="font-weight:700">
                                    "O: " {format!("{:.2}", b.open)}
                                    " · H: " {format!("{:.2}", b.high)}
                                    " · L: " {format!("{:.2}", b.low)}
                                    " · C: " {format_mc(b.close, 2)}
                                </span>
                                <span class="meta-tag" style="font-size:10.5px">"🦀 Pure Rust SVG Engine"</span>
                            </div>
                        })}

                        <svg
                            viewBox=format!("0 0 {w} {h}")
                            style="width:100%;height:260px;display:block;overflow:visible"
                            on:mouseleave=move |_| hover_idx.set(None)
                        >
                            <defs>
                                <linearGradient id=grad_id.clone() x1="0" y1="0" x2="0" y2="1">
                                    <stop offset="0%" stop-color=stroke_col stop-opacity="0.22" />
                                    <stop offset="100%" stop-color=stroke_col stop-opacity="0.0" />
                                </linearGradient>
                            </defs>

                            {grid_levels.into_iter().map(|(gy, label)| view! {
                                <g>
                                    <line x1=pad_l y1=gy x2=w-pad_r y2=gy stroke="#e2e8f0" stroke-width="1" stroke-dasharray="3 4" />
                                    <text x=w-pad_r+8.0 y=gy+4.0 fill="#64748b" font-size="10.5" font-family="JetBrains Mono, monospace">
                                        {label} " MC"
                                    </text>
                                </g>
                            }).collect_view()}

                            {avg_cost.get().map(|cost| {
                                let cy = y_at(cost);
                                view! {
                                    <g>
                                        <line x1=pad_l y1=cy x2=w-pad_r y2=cy stroke="#0284c7" stroke-width="1.5" stroke-dasharray="5 5" />
                                        <text x=pad_l+4.0 y=cy-5.0 fill="#0284c7" font-size="10" font-weight="700">
                                            "Your Avg " {format_mc(cost, 2)}
                                        </text>
                                    </g>
                                }
                            })}

                            {if is_candles {
                                data.iter().enumerate().map(|(i, b)| {
                                    let cx = x_at(i);
                                    let up = b.close >= b.open;
                                    let col = if up { "#16a34a" } else { "#e11d48" };
                                    let top = y_at(b.open.max(b.close));
                                    let bot = y_at(b.open.min(b.close));
                                    let body_h = (bot - top).max(2.0);
                                    view! {
                                        <g on:mouseenter=move |_| hover_idx.set(Some(i)) style="cursor:crosshair">
                                            <line x1=cx y1=y_at(b.high) x2=cx y2=y_at(b.low) stroke=col stroke-width="1.5" />
                                            <rect x=cx-candle_w/2.0 y=top width=candle_w height=body_h rx="1.5" fill=col />
                                        </g>
                                    }
                                }).collect_view().into_any()
                            } else {
                                view! {
                                    <g>
                                        <path d=area_d fill=format!("url(#{})", grad_id) />
                                        <path d=line_d fill="none" stroke=stroke_col stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round" />
                                        {data.iter().enumerate().map(|(i, b)| {
                                            let cx = x_at(i);
                                            let cy = y_at(b.close);
                                            let is_hov = hover_idx.get() == Some(i);
                                            view! {
                                                <g on:mouseenter=move |_| hover_idx.set(Some(i)) style="cursor:crosshair">
                                                    <rect x=cx-6.0 y=pad_t width="12" height=plot_h fill="transparent" />
                                                    {is_hov.then(|| view! {
                                                        <g>
                                                            <line x1=cx y1=pad_t x2=cx y2=pad_t+plot_h stroke="#94a3b8" stroke-width="1" stroke-dasharray="3 3" />
                                                            <circle cx=cx cy=cy r="5" fill="#ffffff" stroke=stroke_col stroke-width="2.5" />
                                                        </g>
                                                    })}
                                                </g>
                                            }
                                        }).collect_view()}
                                    </g>
                                }.into_any()
                            }}
                        </svg>
                    </div>
                }.into_any()
            }}
        </div>
    }
}
