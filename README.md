# BullCub — 100% Full-Stack Rust (Leptos WASM + Axum)

A free, mobile-first, middle-school-only (Grades 6–8) virtual investing game built **100% in Rust** — zero Node.js, zero React, zero TypeScript.

## Workspace Crates
- `crates/bullcub-core`: Shared pure-Rust domain models, 32-brand US stock/ETF universe, Brawl Stars Brawler stat sheets, deterministic GBM market engine, order simulator, Trophy Road & 10-Month Boss Stage math (compiles to both native `x86_64` and `wasm32-unknown-unknown`).
- `crates/bullcub-server`: **Axum 0.8 + Tokio** backend serving `/api/market/*`, atomic per-room `/api/classroom` (with Upstash Redis REST + local `.data/classrooms.json` persistence), and the static Leptos WASM bundle.
- `crates/bullcub-web`: **Leptos 0.7 CSR** reactive UI compiled to WebAssembly via Trunk, including a pure-Rust interactive SVG Area/Candlestick chart, Starr Drop tap-upgrade modal, Boss Stage, Squad League podium, and Teacher Pro Console with pure-Rust CSV exports.

## Build & Run
```bash
# 1. Build Leptos WASM frontend into ./dist
(cd crates/bullcub-web && trunk build --release)

# 2. Build & run the Axum backend on port 3000
cargo run --release -p bullcub-server
```
