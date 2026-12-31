use crate::models::{
    BossAsset, BossKind, BossMonthRound, BossWeather, CosmeticId, HeadlineAnswer,
    HeadlineChallenge, LockerItem,
};

pub const THREE_LETTER_PREFIXES: &[&str] = &[
    "OWL", "FOX", "SKY", "ACE", "ZAP", "NEO", "JET", "CUB", "RAY", "FIN", "SUN", "GEM", "ORB",
    "REX", "MAX", "LEO", "KAI", "BLU", "RED", "SOL", "PAW", "ZEN", "ARC", "VEX",
];

/// Titles unlock in this order, one per Star Chest.
pub const MASTERY_TITLES: &[&str] = &[
    "Calm Strategist",
    "Index Captain",
    "Storm Survivor",
    "Market Analyst",
    "Steady Hands",
    "Portfolio Pro",
    "Zero Panic",
    "Diversification Ace",
];

pub fn generate_six_char_nickname(seed: u64) -> String {
    let prefix = THREE_LETTER_PREFIXES[(seed as usize) % THREE_LETTER_PREFIXES.len()];
    let digits = 100 + (((seed >> 4) as usize) % 900);
    format!("{prefix}{digits}")
}

/// Class codes avoid look-alike characters (0/O, 1/I/L).
pub const CLASS_CODE_ALPHABET: &[u8] = b"23456789ABCDEFGHJKMNPQRSTUVWXYZ";

/// Builds a 6-character class code from 6 random bytes. The server passes
/// bytes from a secure random source, so codes cannot be guessed.
pub fn class_code_from_bytes(bytes: [u8; 6]) -> String {
    bytes
        .iter()
        .map(|b| CLASS_CODE_ALPHABET[*b as usize % CLASS_CODE_ALPHABET.len()] as char)
        .collect()
}

/// Cub Stars from one Star Chest. Fixed: no random rarity rolls.
pub const STAR_CHEST_STARS: u32 = 60;

/// The next title a Star Chest unlocks, if any are still locked.
pub fn next_locked_title(owned: &[String]) -> Option<&'static str> {
    MASTERY_TITLES
        .iter()
        .copied()
        .find(|t| !owned.iter().any(|o| o == t))
}

pub fn sanitize_six_char(input: &str) -> String {
    input
        .to_uppercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(6)
        .collect()
}

pub fn locker_items() -> Vec<LockerItem> {
    vec![
        LockerItem {
            id: CosmeticId::None,
            name: "Classic Cub",
            cost_stars: 0,
            tagline: "Default clean look",
        },
        LockerItem {
            id: CosmeticId::Cap,
            name: "Scout Cap",
            cost_stars: 60,
            tagline: "Ready to explore brands",
        },
        LockerItem {
            id: CosmeticId::Shades,
            name: "Cool Shades",
            cost_stars: 120,
            tagline: "Calm under pressure",
        },
        LockerItem {
            id: CosmeticId::Headphones,
            name: "Focus Beats",
            cost_stars: 180,
            tagline: "Tuned into market trends",
        },
        LockerItem {
            id: CosmeticId::Umbrella,
            name: "Storm Umbrella",
            cost_stars: 240,
            tagline: "Built for market rain",
        },
        LockerItem {
            id: CosmeticId::Crown,
            name: "Basket Crown",
            cost_stars: 360,
            tagline: "Top class investor gear",
        },
    ]
}

pub fn headline_challenges() -> Vec<HeadlineChallenge> {
    vec![
        HeadlineChallenge {
            id: "hc-1",
            symbol: "SONY",
            brand: "Sony (PlayStation)",
            headline: "Holiday PlayStation console & game sales crush expectations by 28%!",
            context: "Players bought millions more consoles and subscriptions than analysts expected.",
            answer: HeadlineAnswer::Up,
            explanation: "Stronger-than-expected sales usually boost investor excitement and push the stock UP.",
            reward_stars: 40,
        },
        HeadlineChallenge {
            id: "hc-2",
            symbol: "NKE",
            brand: "Nike",
            headline: "Rival sneaker brands steal store shelf space; quarterly shoe sales slip 9%.",
            context: "Lower sales mean smaller profits than investors hoped for.",
            answer: HeadlineAnswer::Down,
            explanation: "When a brand loses shoppers to competitors, its price often dips DOWN.",
            reward_stars: 40,
        },
        HeadlineChallenge {
            id: "hc-3",
            symbol: "RBLX",
            brand: "Roblox",
            headline: "Daily players hit an all-time record, but company spends heavily on new servers.",
            context: "Great user growth, yet higher costs delay big profits.",
            answer: HeadlineAnswer::Bouncy,
            explanation: "Mixed good + costly news makes investors argue—causing wild BOUNCY swings!",
            reward_stars: 45,
        },
        HeadlineChallenge {
            id: "hc-4",
            symbol: "SPY",
            brand: "S&P 500 Basket (SPY)",
            headline: "Store prices cool down and US job growth stays healthy across industries.",
            context: "Good news for shoppers and hundreds of businesses at once.",
            answer: HeadlineAnswer::Up,
            explanation: "Calm inflation plus steady jobs helps the whole 500-company basket move UP.",
            reward_stars: 40,
        },
        HeadlineChallenge {
            id: "hc-5",
            symbol: "DIS",
            brand: "Disney",
            headline: "Summer theme park attendance drops during heat wave; blockbuster movie delayed.",
            context: "Two major money-makers slow down in the same quarter.",
            answer: HeadlineAnswer::Down,
            explanation: "Delayed hits and fewer park visitors usually weigh the stock price DOWN.",
            reward_stars: 40,
        },
        HeadlineChallenge {
            id: "hc-6",
            symbol: "TSLA",
            brand: "Tesla",
            headline: "Surprise robotaxi demo goes viral, while car price cuts shrink profit per vehicle.",
            context: "Huge future hype paired with tighter short-term margins.",
            answer: HeadlineAnswer::Bouncy,
            explanation: "Big hype + lower short-term profit is classic fuel for BOUNCY up-and-down trading.",
            reward_stars: 45,
        },
        HeadlineChallenge {
            id: "hc-7",
            symbol: "COST",
            brand: "Costco",
            headline: "93% of families renew their warehouse memberships and store traffic climbs 6%.",
            context: "Loyal recurring membership fees create dependable profits year after year.",
            answer: HeadlineAnswer::Up,
            explanation: "High renewal rates give investors confidence in steady earnings, pushing the stock UP.",
            reward_stars: 40,
        },
        HeadlineChallenge {
            id: "hc-8",
            symbol: "NVDA",
            brand: "NVIDIA",
            headline: "AI chip orders double, but strict new export rules limit sales in a major region.",
            context: "Massive demand collides with a sudden limit on where chips can be shipped.",
            answer: HeadlineAnswer::Bouncy,
            explanation: "Huge growth news paired with regulatory headwinds creates tug-of-war BOUNCY swings.",
            reward_stars: 45,
        },
        HeadlineChallenge {
            id: "hc-9",
            symbol: "SBUX",
            brand: "Starbucks",
            headline: "Higher menu prices push budget-conscious commuters to brew coffee at home; store visits fall 7%.",
            context: "Fewer daily customers shrinks same-store sales.",
            answer: HeadlineAnswer::Down,
            explanation: "Falling foot traffic hurts revenue growth and usually pulls a retail brand DOWN.",
            reward_stars: 40,
        },
        HeadlineChallenge {
            id: "hc-10",
            symbol: "MSFT",
            brand: "Microsoft",
            headline: "Cloud server subscriptions jump 31% and Minecraft launches a hit education pack.",
            context: "High-margin recurring software revenue grows faster than forecasts.",
            answer: HeadlineAnswer::Up,
            explanation: "Fast-growing subscription businesses earn higher valuations and tend to move UP.",
            reward_stars: 40,
        },
        HeadlineChallenge {
            id: "hc-11",
            symbol: "JNJ",
            brand: "Johnson & Johnson",
            headline: "Company raises its yearly dividend for the 62nd straight year as medical device demand stays steady.",
            context: "Healthcare demand rarely drops even when shoppers cut back on gadgets.",
            answer: HeadlineAnswer::Up,
            explanation: "Reliable profit-sharing and steady healthcare sales attract calm buyers, nudging the stock UP.",
            reward_stars: 40,
        },
        HeadlineChallenge {
            id: "hc-12",
            symbol: "NFLX",
            brand: "Netflix",
            headline: "Hit sci-fi series breaks streaming records, but a sudden rise in show production budgets squeezes cash.",
            context: "Viewers love the content, yet investors worry about how much it cost to make.",
            answer: HeadlineAnswer::Bouncy,
            explanation: "Strong viewer numbers vs. rising spending makes bulls and bears clash—sparking BOUNCY trading.",
            reward_stars: 45,
        },
    ]
}

pub fn boss_assets() -> Vec<BossAsset> {
    vec![
        BossAsset {
            symbol: "SPY",
            name: "S&P 500 Basket",
            tagline: "500 Top Companies",
            kind: BossKind::Basket,
        },
        BossAsset {
            symbol: "AAPL",
            name: "Apple",
            tagline: "Phones & Apps",
            kind: BossKind::Growth,
        },
        BossAsset {
            symbol: "RBLX",
            name: "Roblox",
            tagline: "Gaming Platform",
            kind: BossKind::Wild,
        },
        BossAsset {
            symbol: "MCD",
            name: "McDonald's",
            tagline: "Everyday Food",
            kind: BossKind::Calm,
        },
        BossAsset {
            symbol: "NVDA",
            name: "NVIDIA",
            tagline: "Gaming & AI Chips",
            kind: BossKind::Wild,
        },
        BossAsset {
            symbol: "NKE",
            name: "Nike",
            tagline: "Sneakers & Sports",
            kind: BossKind::Growth,
        },
    ]
}

pub fn boss_game_rounds() -> Vec<BossMonthRound> {
    vec![
        BossMonthRound {
            month: 1,
            label: "Month 1 · Kickoff",
            weather: BossWeather::Sunny,
            headline: "Back-to-school shopping beats forecasts—gadgets and sneakers lead!",
            lesson_hint: "Try spreading your 100% pie across at least 3 picks (including a Basket).",
            returns: [("SPY", 0.03), ("AAPL", 0.05), ("RBLX", 0.04), ("MCD", 0.015), ("NVDA", 0.06), ("NKE", 0.05)],
        },
        BossMonthRound {
            month: 2,
            label: "Month 2 · Gaming Boom",
            weather: BossWeather::Sunny,
            headline: "Viral multiplayer update sends gaming hours & GPU demand soaring!",
            lesson_hint: "Wild picks can jump fast—keep an eye on how big one slice gets.",
            returns: [("SPY", 0.025), ("AAPL", 0.02), ("RBLX", 0.14), ("MCD", 0.01), ("NVDA", 0.12), ("NKE", -0.01)],
        },
        BossMonthRound {
            month: 3,
            label: "Month 3 · Inflation Surprise",
            weather: BossWeather::Cloudy,
            headline: "Grocery & shipping costs rise faster than expected—investors get nervous.",
            lesson_hint: "Calm everyday brands and Index Baskets soften bumps when costs jump.",
            returns: [("SPY", -0.025), ("AAPL", -0.035), ("RBLX", -0.09), ("MCD", 0.02), ("NVDA", -0.07), ("NKE", -0.04)],
        },
        BossMonthRound {
            month: 4,
            label: "Month 4 · Sudden Market Storm!",
            weather: BossWeather::Stormy,
            headline: "Global scare sparks a sharp sell-off! Scary red numbers everywhere.",
            lesson_hint: "Remember: panic-selling everything at the bottom locks in losses!",
            returns: [("SPY", -0.085), ("AAPL", -0.10), ("RBLX", -0.19), ("MCD", -0.03), ("NVDA", -0.16), ("NKE", -0.11)],
        },
        BossMonthRound {
            month: 5,
            label: "Month 5 · Choppy Aftershock",
            weather: BossWeather::Stormy,
            headline: "Headlines stay gloomy, though steady value meals and baskets hold firmer.",
            lesson_hint: "Holding some Cash Coins or Calm brands helps you sleep during storms.",
            returns: [("SPY", -0.03), ("AAPL", -0.02), ("RBLX", -0.08), ("MCD", 0.015), ("NVDA", -0.05), ("NKE", -0.04)],
        },
        BossMonthRound {
            month: 6,
            label: "Month 6 · Turning Point",
            weather: BossWeather::Cloudy,
            headline: "Central bank steps in to calm markets; patient buyers start returning.",
            lesson_hint: "Recoveries often start while news still feels scary.",
            returns: [("SPY", 0.055), ("AAPL", 0.07), ("RBLX", 0.11), ("MCD", 0.025), ("NVDA", 0.13), ("NKE", 0.05)],
        },
        BossMonthRound {
            month: 7,
            label: "Month 7 · Big Earnings Beat",
            weather: BossWeather::Sunny,
            headline: "Major phone and chip launches break pre-order records worldwide!",
            lesson_hint: "Quality companies that stayed strong during storms often lead rebounds.",
            returns: [("SPY", 0.045), ("AAPL", 0.085), ("RBLX", 0.06), ("MCD", 0.02), ("NVDA", 0.14), ("NKE", 0.04)],
        },
        BossMonthRound {
            month: 8,
            label: "Month 8 · Competitor Shakeup",
            weather: BossWeather::Cloudy,
            headline: "Sneaker rivalry heats up while gaming platforms face stricter screen-time news.",
            lesson_hint: "Notice how diversification protects you when 1–2 brands stumble.",
            returns: [("SPY", 0.02), ("AAPL", 0.03), ("RBLX", -0.07), ("MCD", 0.025), ("NVDA", 0.04), ("NKE", -0.08)],
        },
        BossMonthRound {
            month: 9,
            label: "Month 9 · Holiday Rally",
            weather: BossWeather::Sunny,
            headline: "Strong holiday spending lifts both baskets and everyday consumer brands!",
            lesson_hint: "One final month left—will you lock in steady gains or chase risk?",
            returns: [("SPY", 0.04), ("AAPL", 0.05), ("RBLX", 0.09), ("MCD", 0.03), ("NVDA", 0.07), ("NKE", 0.06)],
        },
        BossMonthRound {
            month: 10,
            label: "Month 10 · Finale!",
            weather: BossWeather::Sunny,
            headline: "Year wraps up strong—time to check your Podium Awards vs. the S&P 500 Basket!",
            lesson_hint: "Check whether your choices beat SPY and stayed calm during Month 4.",
            returns: [("SPY", 0.03), ("AAPL", 0.04), ("RBLX", 0.05), ("MCD", 0.02), ("NVDA", 0.06), ("NKE", 0.03)],
        },
    ]
}

/// A Boss run loses if the pie ever drops this far below its peak.
pub const BOSS_STORM_LIMIT_PCT: f64 = 15.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossVerdict {
    /// Beat the S&P 500 basket without breaking the storm limit.
    Cleared,
    /// Stayed inside the storm limit but trailed the S&P 500 basket.
    Survived,
    /// Dropped more than the storm limit at some point.
    Busted,
}

/// Monthly shock size for each kind of pick. Wild picks swing much more.
fn boss_noise_sd(kind: BossKind) -> f64 {
    match kind {
        BossKind::Basket => 0.01,
        BossKind::Calm => 0.015,
        BossKind::Growth => 0.035,
        BossKind::Wild => 0.07,
    }
}

/// This run's return for each Boss asset in `month_idx`: the scripted story
/// for the month plus a random shock, so no single pie wins every replay.
/// SPY gets the same shock in the player's pie and in the benchmark.
pub fn boss_month_returns(month_idx: usize, run_seed: u64) -> Vec<(&'static str, f64)> {
    let rounds = boss_game_rounds();
    let round = &rounds[month_idx.min(rounds.len() - 1)];
    boss_assets()
        .into_iter()
        .enumerate()
        .map(|(i, a)| {
            let mut x = run_seed
                ^ ((month_idx as u64 + 1) << 40)
                ^ ((i as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15));
            let mut next = || {
                x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
                let mut z = x;
                z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
                z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
                ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
            };
            let (u1, u2) = (next().max(1e-12), next());
            let z = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();
            let r = round.return_for(a.symbol) + boss_noise_sd(a.kind) * z;
            (a.symbol, r.max(-0.6))
        })
        .collect()
}

pub fn boss_verdict(final_coins: f64, spy_final: f64, worst_dip_pct: f64) -> BossVerdict {
    if worst_dip_pct > BOSS_STORM_LIMIT_PCT {
        BossVerdict::Busted
    } else if final_coins >= spy_final {
        BossVerdict::Cleared
    } else {
        BossVerdict::Survived
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plays all 10 months with fixed weights (percent per symbol; the rest
    /// stays in cash). Returns (final, spy_final, worst_dip_pct).
    fn play(weights: &[(&str, f64)], seed: u64) -> (f64, f64, f64) {
        let (mut coins, mut spy, mut peak, mut worst): (f64, f64, f64, f64) = (10_000.0, 10_000.0, 10_000.0, 0.0);
        for m in 0..10 {
            let rets = boss_month_returns(m, seed);
            let r = |s: &str| rets.iter().find(|(k, _)| *k == s).unwrap().1;
            let port: f64 = weights.iter().map(|(s, w)| w / 100.0 * r(s)).sum();
            coins *= 1.0 + port;
            spy *= 1.0 + r("SPY");
            peak = peak.max(coins);
            worst = worst.max((peak - coins) / peak * 100.0);
        }
        (coins, spy, worst)
    }

    fn clear_rate(weights: &[(&str, f64)]) -> f64 {
        let n = 500;
        let cleared = (0..n)
            .filter(|&s| {
                let (c, spy, dip) = play(weights, s);
                boss_verdict(c, spy, dip) == BossVerdict::Cleared
            })
            .count();
        cleared as f64 / n as f64
    }

    #[test]
    fn replays_differ() {
        assert_ne!(boss_month_returns(0, 1), boss_month_returns(0, 2));
        assert_eq!(boss_month_returns(3, 7), boss_month_returns(3, 7));
    }

    #[test]
    fn going_all_in_on_wild_picks_rarely_clears() {
        // Max allowed in the UI is 60% per pick.
        let wild = clear_rate(&[("NVDA", 60.0), ("RBLX", 40.0)]);
        let balanced = clear_rate(&[
            ("SPY", 40.0),
            ("AAPL", 20.0),
            ("MCD", 20.0),
            ("RBLX", 10.0),
            ("NVDA", 10.0),
        ]);
        assert!(wild < 0.10, "all-wild cleared {wild}");
        assert!(balanced > wild + 0.15, "balanced {balanced} vs wild {wild}");
    }

    #[test]
    fn no_single_pie_always_clears() {
        let best = [
            clear_rate(&[("SPY", 40.0), ("AAPL", 30.0), ("MCD", 30.0)]),
            clear_rate(&[("SPY", 40.0), ("AAPL", 20.0), ("MCD", 20.0), ("NVDA", 20.0)]),
            clear_rate(&[("AAPL", 40.0), ("MCD", 60.0)]),
        ];
        for r in best {
            assert!(r < 0.95, "a pie cleared {r} of runs");
        }
    }
}
