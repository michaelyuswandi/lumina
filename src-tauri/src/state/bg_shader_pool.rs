use super::index_models::{SongIndexTag, WorshipMood, WorshipTempo};

const CHRISTMAS_POOL: &[&str] = &[
    "shader:bethlehemStar?c1=040816&c2=12244a&ac=fde68a&spd=0.52&int=0.92&scl=1.00&dim=0.08",
    "shader:sacredNightSky?c1=030714&c2=0c1d42&ac=e6d3a7&spd=0.42&int=0.86&scl=1.00&dim=0.10",
    "shader:bethlehemGlory?c1=040817&c2=132a54&ac=fde68a&spd=0.50&int=0.92&scl=1.00&dim=0.08",
    "shader:candlelightGlow?c1=0d0603&c2=381808&ac=fbbf24&spd=0.44&int=0.90&scl=1.00&dim=0.10",
    "shader:winterWonderland?c1=041216&c2=0e3a38&ac=fde68a&spd=0.58&int=0.90&scl=1.00&dim=0.08",
    "shader:snowfall?c1=060d1f&c2=152c4e&ac=e2e8f0&spd=0.55&int=0.88&scl=1.00&dim=0.10",
];

const EASTER_POOL: &[&str] = &[
    "shader:doorway?c1=1a0e1a&c2=6b2d3b&ac=f4a261&spd=0.45&int=0.85&scl=1.00&sym=arch",
    "shader:celestialCathedral?c1=0c0a1d&c2=2b1e4a&ac=fde68a&spd=0.52&int=0.90&scl=1.00&dim=0.08",
    "shader:eclipse?c1=08060e&c2=26183b&ac=f59e0b&spd=0.48&int=0.88&scl=1.00&v=1",
    "shader:gloriaStarburst?c1=0c081a&c2=2a1b4d&ac=fbbf24&spd=0.62&int=0.90&scl=1.00&dim=0.08",
];

const CROSS_POOL: &[&str] = &[
    "shader:paintedHill?c1=1a0e1a&c2=6b2d3b&ac=f4a261&spd=0.48&int=0.82&scl=1.00&sym=cross",
    "shader:paintedHill?c1=120608&c2=3d0d16&ac=fbbf24&spd=0.45&int=0.85&scl=1.00&sym=three",
    "shader:stainedGlass?c1=0d0a1a&c2=3b1d5e&ac=f59e0b&spd=0.45&int=0.82&scl=1.00&dim=0.12",
    "shader:candleSanctuary?c1=0d0604&c2=361509&ac=fbbf24&spd=0.50&int=0.86&scl=1.00&dim=0.10",
];

const FIRE_LIGHT_POOL: &[&str] = &[
    "shader:shatteredSun?c1=0f0806&c2=36180d&ac=f59e0b&spd=0.55&int=0.86&scl=1.00&ang=28",
    "shader:embers?c1=120604&c2=381108&ac=fb923c&spd=0.72&int=0.85&scl=1.00&dim=0.10",
    "shader:rays?c1=0c0805&c2=2e1a0c&ac=fbbf24&spd=0.58&int=0.84&scl=1.00&ang=18",
    "shader:floodlights?c1=0d0906&c2=331e10&ac=fde68a&spd=0.55&int=0.86&scl=1.00&dim=0.10",
    "shader:lightWall?c1=060402&c2=3b220a&ac=d97706&spd=0.60&int=0.88&scl=1.00&dim=0.12",
];

const WATER_SKY_POOL: &[&str] = &[
    "shader:livingWater?c1=04101c&c2=0e3b5c&ac=7dd3fc&spd=0.55&int=0.84&scl=1.00&dim=0.08",
    "shader:ripples?c1=050f1a&c2=0f3454&ac=38bdf8&spd=0.55&int=0.80&scl=1.00&dim=0.10",
    "shader:clouds?c1=0a0f24&c2=1b3358&ac=93c5fd&spd=0.52&int=0.78&scl=1.00&dim=0.10",
    "shader:aurora?c1=050c14&c2=0c3d47&ac=34d399&spd=0.58&int=0.84&scl=1.00&dim=0.10",
];

const PRAISE_POOL: &[&str] = &[
    "shader:royalJubilee?c1=061029&c2=142e66&ac=facc15&spd=0.80&int=0.92&scl=1.00&dim=0.08",
    "shader:triumphBurst?c1=18060d&c2=4a1226&ac=fbbf24&spd=0.85&int=0.92&scl=1.00&dim=0.08",
    "shader:goldSparkle?c1=120b05&c2=3d220b&ac=fbbf24&spd=0.74&int=0.88&scl=1.00&dim=0.08",
    "shader:bokeh?c1=040814&c2=0e2a47&ac=22d3ee&spd=0.75&int=0.82&scl=1.10&v=1",
    "shader:lightRings?c1=05060a&c2=151a2e&ac=f59e0b&spd=0.78&int=0.86&scl=1.00&dim=0.10",
    "shader:prism?c1=090a14&c2=1e293b&ac=f472b6&spd=0.70&int=0.82&scl=1.00&ang=25",
    "shader:bars?c1=070a14&c2=1d2b4f&ac=60a5fa&spd=0.75&int=0.82&scl=1.00&ang=30",
];

const WORSHIP_POOL: &[&str] = &[
    "shader:angelicVeil?c1=070a1a&c2=1b2852&ac=e6d3a7&spd=0.44&int=0.84&scl=1.00&dim=0.10",
    "shader:fluted?c1=0a1424&c2=1e4e6e&ac=d9ad5c&spd=0.52&int=0.80&scl=1.00&v=1",
    "shader:gold?c1=0d0a08&c2=3b290e&ac=d9a441&spd=0.48&int=0.82&scl=1.00&dim=0.10",
    "shader:nebula?c1=080514&c2=21346e&ac=c084fc&spd=0.45&int=0.76&scl=1.00&dim=0.10",
    "shader:ribbon?c1=070914&c2=1e1b4b&ac=60a5fa&spd=0.52&int=0.80&scl=1.00&dim=0.10",
    "shader:marble?c1=0b0d14&c2=27274a&ac=e2b872&spd=0.44&int=0.78&scl=1.00&dim=0.10",
    "shader:celestialCathedral?c1=04121d&c2=0d374f&ac=f5d061&spd=0.50&int=0.86&scl=1.00&dim=0.10",
    "shader:iridescence?c1=0c0f1a&c2=263c52&ac=f472b6&spd=0.48&int=0.80&scl=1.00&dim=0.10",
];

fn pool_for_tag(tag: &SongIndexTag) -> &'static [&'static str] {
    if tag.seasonal.as_deref() == Some("christmas") || tag.themes.iter().any(|t| t == "christmas") {
        return CHRISTMAS_POOL;
    }
    if tag.themes.iter().any(|t| t == "easter") {
        return EASTER_POOL;
    }
    if tag.themes.iter().any(|t| t == "cross") {
        return CROSS_POOL;
    }
    if tag.themes.iter().any(|t| t == "fire" || t == "light") {
        return FIRE_LIGHT_POOL;
    }
    if tag.themes.iter().any(|t| t == "water" || t == "sky") {
        return WATER_SKY_POOL;
    }
    if tag.tempo == WorshipTempo::Fast || tag.mood == WorshipMood::Praise {
        return PRAISE_POOL;
    }
    WORSHIP_POOL
}

/// Picks a themed shader preset while avoiding recently used presets in the same schedule.
pub(super) fn pick_fallback_shader(tag: &SongIndexTag, used: &mut Vec<&'static str>) -> &'static str {
    let pool = pool_for_tag(tag);
    let chosen = pool
        .iter()
        .copied()
        .find(|p| !used.contains(p))
        .unwrap_or_else(|| {
            let last = used.last().copied();
            pool.iter()
                .copied()
                .find(|p| Some(*p) != last)
                .unwrap_or(pool[0])
        });
    used.push(chosen);
    chosen
}
