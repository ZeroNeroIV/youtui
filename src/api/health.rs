pub static INVIDIOUS_INSTANCES: &[&str] = &[
    "https://invidious.flokinet.to",
    "https://invidious.privacydev.net",
    "https://yt.artemislena.eu",
    "https://iv.melmac.space",
    "https://invidious.namazso.eu",
    "https://inv.riverside.rocks",
    "https://invidious.kavin.rocks",
];

pub fn instances() -> &'static [&'static str] {
    INVIDIOUS_INSTANCES
}

pub fn next_instance(current: &str) -> &'static str {
    let cur = current.trim_end_matches('/');
    let idx = INVIDIOUS_INSTANCES
        .iter()
        .position(|i| i.trim_end_matches('/') == cur)
        .unwrap_or(0);
    INVIDIOUS_INSTANCES[(idx + 1) % INVIDIOUS_INSTANCES.len()]
}
