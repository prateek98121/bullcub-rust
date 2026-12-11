# BullCub

A free, mobile-first virtual investing game for middle school (grades 6–8), built in Rust: Leptos (WebAssembly) in the browser, Axum on the server, and a shared `bullcub-core` crate.

No real money, no emails, no passwords. Students join a class with a made-up nickname and a 6-character class code from their teacher.

## How it works

- **The server owns every portfolio.** The browser sends orders; the server fills them against its own simulated market and computes every number on the class leaderboard. Editing browser storage changes nothing.
- **The market is a seeded random walk with drift.** Each asset follows geometric Brownian motion using its `drift` and `volatility`. The seed is generated on first start, kept secret on the server, and saved with the data, so prices cannot be predicted from the browser. One simulated trading day passes every 4 real hours (48 ticks of 5 minutes). Every trade pays at least a 0.10% half-spread, so trading in and out costs coins, while a held index basket grows over time.
- **Money is whole cents.** Cash is stored as integer cents of Market Coins.
- **Limit orders** reserve cash (buys) or shares (sells) and fill when the market reaches the target, checked each time the portfolio is loaded.
- **Classes.** A teacher creates a class and gets a random class code plus a secret teacher key. Only the teacher key can change Boss pacing or approve reflections. Students' written "why this pick?" notes stay hidden from classmates until the teacher approves them. Classes cap at 50 students.
- **Boss Stage.** Ten scripted months, each with random shocks so every run plays out differently. A run is lost if the pie ever drops more than 15% from its peak.
- **Rewards** (Cub Stars, Star Chests, titles, cosmetics) are personal and stay on the device. Star Chests give a fixed reward; there are no random rarity rolls.

## Crates

- `crates/bullcub-core`: domain models, the 32-brand stock/ETF universe, market engine, order logic, Boss Stage math. Compiles natively and to `wasm32-unknown-unknown`.
- `crates/bullcub-server`: Axum API plus static file serving. Data is kept in memory and saved to `.data/bullcub.json` every 2 seconds and on shutdown.
- `crates/bullcub-web`: Leptos CSR app built with Trunk.

## API

| Method & path | Who | What |
|---|---|---|
| `GET /api/market/quotes?symbols=SPY,AAPL` | anyone | Current quotes |
| `GET /api/market/bars?symbol=SPY&range=1M` | anyone | Chart bars (`1D`, `1W`, `1M`, `3M`, `1Y`) |
| `POST /api/player` | anyone | Creates a player, returns a token |
| `GET /api/portfolio` | player | Portfolio (fills reached limit orders first) |
| `POST /api/orders` | player | Places an order |
| `POST /api/orders/{id}/cancel` | player | Cancels an open order |
| `POST /api/portfolio/reset` | player | Back to 10,000 MC |
| `POST /api/rooms` | anyone | Creates a class, returns code + teacher key |
| `GET /api/rooms/{code}` | member or teacher | Leaderboard, pacing, reflections |
| `POST /api/rooms/{code}/join` | player | Joins with a nickname |
| `POST /api/rooms/{code}/reflections` | member | Submits a note for approval |
| `POST /api/rooms/{code}/reflections/{id}/approve` or `/delete` | teacher | Moderates a note |
| `POST /api/rooms/{code}/pacing` | teacher | Boss Stage pacing |

Players send `Authorization: Bearer <token>`; teachers send `X-Teacher-Key: <key>`.

## Build & run

```bash
# 1. Build the frontend into ./dist
(cd crates/bullcub-web && trunk build --release)

# 2. Run the server on port 3000
cargo run --release -p bullcub-server

# Tests
cargo test -p bullcub-core -p bullcub-server
```

With Docker, mount a volume for the data file:

```bash
docker build -t bullcub .
docker run -p 3000:3000 -v bullcub-data:/app/.data bullcub
```

## Limits to know

- Room and player creation is capped (2,000 classes, 20,000 players) but not rate-limited. Put the server behind a reverse proxy with per-IP rate limits before sharing it widely.
- Personal rewards live in browser storage, so a determined kid can give themselves Cub Stars. They never reach the leaderboard.
