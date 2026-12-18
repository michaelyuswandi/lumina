use serde_json::{json, Value};

pub(super) const VALID_ENGINES: &[&str] = &[
    "paintedHill", "livingImage", "doorway", "shatteredSun", "rays", "columns", "prism",
    "floodlights", "lightWall", "eclipse", "bokeh", "goldSparkle", "embers", "starfield",
    "clouds", "aurora", "ripples", "fluted", "iridescence", "gold", "marble", "ribbon",
    "lightRings", "neonFrames", "topo", "hex", "bars", "dots", "grid", "nebula",
    "filmGrain", "ambient", "bethlehemStar", "snowfall", "candlelight", "stainedGlass",
    "livingWater", "nativityManger", "christmasTree", "christmasOrnaments",
    "christmasGarland", "candleSanctuary", "bethlehemCity", "artDecoFrame",
    "goldVerticalBars", "christmasTreeTiles", "gloriaStarburst", "celestialCathedral",
    "sacredNightSky", "angelicVeil", "royalJubilee", "triumphBurst",
    "festiveConfetti", "winterWonderland", "bethlehemGlory", "candlelightGlow",
];

pub(super) const VALID_SYMBOLS: &[&str] = &["none", "cross", "three", "arch", "star", "dove", "crown"];
pub(super) const VALID_MOTIONS: &[&str] = &["none", "snow", "goldDust", "bokeh", "godRays", "embers", "starlight", "angelicRays", "candleGold"];
pub(super) const SYMBOL_ENGINES: &[&str] = &["paintedHill", "doorway", "shatteredSun", "eclipse", "bethlehemStar"];

pub(super) fn infer_category(engine: &str) -> &'static str {
    match engine {
        "paintedHill" | "livingImage" | "doorway" | "shatteredSun" => "scenic",
        "rays" | "columns" | "prism" | "floodlights" | "lightWall" | "eclipse"
        | "gloriaStarburst" | "celestialCathedral" | "royalJubilee" | "triumphBurst" => "light",
        "bokeh" | "goldSparkle" | "embers" | "starfield" => "particles",
        "clouds" | "aurora" | "ripples" | "angelicVeil" => "atmosphere",
        "fluted" | "iridescence" | "gold" | "marble" | "ribbon" => "glass",
        "lightRings" | "neonFrames" | "topo" | "hex" | "bars" | "dots" | "grid" => "geometric",
        "nebula" | "filmGrain" | "ambient" => "cosmic",
        _ => "christmas",
    }
}

pub(super) fn shader_catalog_fields() -> Value {
    json!({
        "shaderPresetPrefix": "shader:<engineId>",
        "shaderPresetFormat": "shader:<engineId>?c1=HEX&c2=HEX&ac=HEX&spd=0.1..2.0&int=0.15..1.4&scl=0.5..2.2&ang=0..360&bl=0..16&dim=0..0.8&br=0.4..1.8&ct=0.6..1.6&sat=0..1.8&v=0|1|2&sym=none|cross|three|arch|star|dove|crown&aud=0|1",
        "shaderParams": {
            "c1": "Base/darkest hex color without # (keep dark 030612..140c10 for white lyrics)",
            "c2": "Midtone hex color without # (e.g. 162a54)",
            "ac": "Accent/highlight hex color without # (e.g. fbbf24)",
            "spd": "Motion speed 0.1..2.0 (slow/solemn worship: 0.35-0.52, upbeat praise: 0.72-0.95)",
            "int": "Glow/intensity 0.15..1.4 (safe lyric range: 0.70-0.95)",
            "scl": "Pattern scale 0.5..2.2",
            "ang": "Rotation angle 0..360 degrees",
            "bl": "Soft blur 0..16 px (use 2-5 for readability over busy/particle shaders)",
            "dim": "Vignette darken 0..0.8 (use 0.12-0.25 for crisp lyrics)",
            "br": "Brightness 0.4..1.8 (default 1.05)",
            "ct": "Contrast 0.6..1.6 (default 1.05)",
            "sat": "Saturation 0..1.8 (default 1.1)",
            "v": "Visual variant 0, 1, or 2 (changes geometry/style)",
            "sym": "Overlay symbol (ONLY works on symbolEngines): none, cross, three, arch, star, dove, crown",
            "aud": "1 to enable audio beat-reactive pulse",
            "img": "Media asset ID (only for livingImage)",
            "mot": "Particle motion overlay for livingImage: none, snow, goldDust, bokeh, godRays, embers, starlight, angelicRays, candleGold"
        },
        "shaderSymbols": VALID_SYMBOLS,
        "symbolEngines": SYMBOL_ENGINES,
        "recommendedByMood": {
            "slowWorship": ["sacredNightSky", "angelicVeil", "celestialCathedral", "aurora", "clouds", "livingWater", "fluted", "marble"],
            "solemnCross": ["paintedHill", "candleSanctuary", "stainedGlass", "doorway", "eclipse"],
            "upbeatPraise": ["royalJubilee", "triumphBurst", "gloriaStarburst", "goldSparkle", "lightRings", "neonFrames"],
            "silentChristmas": ["sacredNightSky", "bethlehemStar", "candlelightGlow", "bethlehemGlory", "snowfall"],
            "joyfulChristmas": ["gloriaStarburst", "royalJubilee", "winterWonderland", "festiveConfetti", "christmasTree"]
        },
        "shaderCategories": ["scenic", "christmas", "light", "particles", "atmosphere", "glass", "geometric", "cosmic"],
        "shaderEnginesByCategory": {
            "scenic": [
                "paintedHill [slow/solemn: hilltop silhouette, supports sym]",
                "doorway [slow/easter: glowing portal arch, supports sym]",
                "shatteredSun [medium/glory: dramatic sun shards, supports sym]",
                "livingImage [custom bgImage + animated particle overlay]"
            ],
            "light": [
                "rays [slow/warm: god rays]", "columns [medium/worship: vertical light pillars]",
                "prism [medium/modern: chromatic flare]", "floodlights [medium/stage: concert beams]",
                "lightWall [medium/warm: soft LED wall]", "eclipse [slow/solemn: halo ring, supports sym]",
                "gloriaStarburst [upbeat/praise: radial celebration burst]",
                "celestialCathedral [slow/reverent: sacred cathedral light beams]",
                "royalJubilee [upbeat/praise: energetic royal gold rays]",
                "triumphBurst [upbeat/praise: high-energy praise burst]"
            ],
            "particles": [
                "bokeh [medium/warm: soft floating orbs]", "goldSparkle [medium/praise: shimmering gold dust]",
                "embers [medium/fire: rising warm sparks]", "starfield [slow/cosmic: deep parallax stars]"
            ],
            "atmosphere": [
                "clouds [slow/worship: soft sky clouds]", "aurora [slow/worship: flowing aurora curtains]",
                "ripples [slow/peace: gentle water caustics]", "angelicVeil [slow/reverent: soft ethereal silk veil]"
            ],
            "glass": [
                "fluted [slow/clean: ribbed glass refraction]", "iridescence [medium/modern: pearlescent sheen]",
                "gold [slow/luxury: liquid metallic silk]", "marble [slow/editorial: organic ink veins]",
                "ribbon [medium/worship: flowing light ribbons]"
            ],
            "geometric": [
                "lightRings [upbeat/youth: concentric pulse rings]", "neonFrames [upbeat/youth: modern neon tunnel]",
                "topo [medium/clean: topographic contour lines]", "hex [upbeat/youth: beat-reactive hex grid]",
                "bars [upbeat/praise: angled light bars]", "dots [medium/modern: dot matrix wave]",
                "grid [upbeat/retro: retro horizon grid]"
            ],
            "cosmic": [
                "nebula [slow/worship: deep space clouds]", "filmGrain [slow/minimal: warm cinema grain]",
                "ambient [slow/minimal: breathing soft gradient]"
            ],
            "christmas": [
                "sacredNightSky [slow/silent night: deep starry sky]",
                "bethlehemStar [slow/silent night: guiding star over hills, supports sym]",
                "bethlehemGlory [slow/reverent: warm starlight & golden mist]",
                "candlelightGlow [slow/intimate: warm soft candle bokeh]",
                "candleSanctuary [slow/solemn: sanctuary candles]",
                "candlelight [slow/intimate: glowing candle flames]",
                "snowfall [slow/winter: gentle falling snow]",
                "winterWonderland [medium/winter: crisp snowy shimmer]",
                "stainedGlass [slow/cathedral: cathedral stained glass glow]",
                "livingWater [slow/peace: flowing dark crystal water]",
                "nativityManger [slow/scenic: manger silhouette scene]",
                "bethlehemCity [slow/scenic: quiet town skyline]",
                "artDecoFrame [medium/editorial: geometric gold frame]",
                "goldVerticalBars [upbeat/celebration: bright vertical gold bars]",
                "christmasTree [festive/decorative: glowing tree silhouette]",
                "christmasOrnaments [festive/decorative: hanging ornament shapes]",
                "christmasGarland [festive/decorative: pine garland border]",
                "christmasTreeTiles [festive/decorative: repeating tree tile pattern]",
                "festiveConfetti [upbeat/party: colorful celebration confetti]"
            ]
        },
        "shaderEngines": VALID_ENGINES
    })
}
