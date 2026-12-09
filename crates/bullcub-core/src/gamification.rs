use crate::models::{
    BossAsset, BossKind, BossMonthRound, BossWeather, CosmeticId, HeadlineAnswer,
    HeadlineChallenge, LockerItem,
};

pub const THREE_LETTER_PREFIXES: &[&str] = &[
    "OWL", "FOX", "SKY", "ACE", "ZAP", "NEO", "JET", "CUB", "RAY", "FIN", "SUN", "GEM", "ORB",
    "REX", "MAX", "LEO", "KAI", "BLU", "RED", "SOL", "PAW", "ZEN", "ARC", "VEX",
];

pub const FOUR_LETTER_WORDS: &[&str] = &[
    "STAR", "MOON", "GROW", "MINT", "PEAK", "BULL", "CALM", "NEST", "SEED", "ZOOM", "WAVE", "GOLD",
    "COIN", "TREE", "KITE", "JUMP",
];

pub const MASTERY_TITLES: &[&str] = &[
    "No Cap Analyst",
    "CEO of Chill",
    "Built Different",
    "S&P Diff",
    "Clutch Master",
    "Main Character",
    "Zero Panic",
    "Aura +1000",
];

pub fn generate_six_char_nickname(seed: u64) -> String {
    let prefix = THREE_LETTER_PREFIXES[(seed as usize) % THREE_LETTER_PREFIXES.len()];
    let digits = 100 + (((seed >> 4) as usize) % 900);
    format!("{prefix}{digits}")
}

pub fn generate_class_code(seed: u64) -> String {
    let word = FOUR_LETTER_WORDS[(seed as usize) % FOUR_LETTER_WORDS.len()];
    let num = 10 + (((seed >> 5) as usize) % 90);
    format!("{word}{num}")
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
