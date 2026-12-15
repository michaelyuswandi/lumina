import {
  encodeShaderPreset,
  type BgCategoryId,
  type PaletteSwatch,
  type ShaderEngineId,
  type ShaderSymbolId,
  type StudioBgItem,
} from "./shaderCatalog";

const PAL_WARM: readonly PaletteSwatch[] = [
  { name: "Sunset", c1: "#1a0e1a", c2: "#6b2d3b", ac: "#f4a261" },
  { name: "Dawn", c1: "#0c1b2a", c2: "#1b4353", ac: "#fce3b4" },
  { name: "Violet", c1: "#100821", c2: "#3b175c", ac: "#e8b4f8" },
  { name: "Gold", c1: "#120d06", c2: "#4a3010", ac: "#fbbf24" },
];

const PAL_STAGE: readonly PaletteSwatch[] = [
  { name: "Amber", c1: "#0f0806", c2: "#36180d", ac: "#f59e0b" },
  { name: "Navy", c1: "#050a14", c2: "#0e2240", ac: "#38bdf8" },
  { name: "Crimson", c1: "#120608", c2: "#3d0d16", ac: "#f43f5e" },
  { name: "Emerald", c1: "#051412", c2: "#0d3b32", ac: "#34d399" },
];

const PAL_NEON: readonly PaletteSwatch[] = [
  { name: "Cyber", c1: "#05040a", c2: "#1b0b2e", ac: "#ec4899" },
  { name: "Electric", c1: "#040814", c2: "#0e2a47", ac: "#22d3ee" },
  { name: "Royal", c1: "#090518", c2: "#291454", ac: "#a855f7" },
  { name: "Solar", c1: "#0d0804", c2: "#381c08", ac: "#fbbf24" },
];

type SeedTuple = [
  id: string,
  name: string,
  cat: BgCategoryId,
  eng: ShaderEngineId,
  pals: readonly PaletteSwatch[],
  sym?: ShaderSymbolId,
  speed?: number,
  ang?: number,
  variant?: number,
];

const SEEDS: readonly SeedTuple[] = [
  // Scenic & Cross (8)
  ["bg-scn-1", "Painted Hill", "scenic", "paintedHill", PAL_WARM, "cross", 0.5, 0, 0],
  ["bg-scn-2", "Three Crosses", "scenic", "paintedHill", [PAL_WARM[1], PAL_WARM[0], PAL_WARM[2], PAL_WARM[3]], "three", 0.45, 0, 1],
  ["bg-scn-3", "Doorway", "scenic", "doorway", [{ name: "Pure", c1: "#050608", c2: "#161a24", ac: "#f8fafc" }, ...PAL_STAGE.slice(0, 3)], "none", 0.45, 0, 0],
  ["bg-scn-4", "Shattered Sun", "scenic", "shatteredSun", PAL_STAGE, "none", 0.55, 28, 0],
  ["bg-scn-5", "Radiant Cross", "scenic", "eclipse", PAL_WARM, "cross", 0.5, 0, 1],
  ["bg-scn-6", "Calvary Horizon", "scenic", "eclipse", PAL_STAGE, "three", 0.45, 0, 0],
  ["bg-scn-7", "Open Tomb Arch", "scenic", "doorway", PAL_WARM, "arch", 0.45, 0, 1],
  ["bg-scn-8", "Hillside Dawn", "scenic", "paintedHill", [PAL_WARM[3], PAL_WARM[1], PAL_WARM[0], PAL_WARM[2]], "none", 0.5, 0, 2],
  // Christmas & Sacred (23)
  ["bg-xms-fc1", "Festive Sparkle & Ribbons", "christmas", "festiveConfetti", [{ name: "Crimson Gold", c1: "#1a050b", c2: "#571122", ac: "#fbbf24" }, { name: "Royal Party", c1: "#070c22", c2: "#1c336e", ac: "#fde047" }, { name: "Evergreen Joy", c1: "#051810", c2: "#12422d", ac: "#facc15" }, PAL_NEON[2]], "none", 0.78, 0, 0],
  ["bg-xms-ww1", "Winter Wonderland Aurora", "christmas", "winterWonderland", [{ name: "Emerald Aurora", c1: "#041216", c2: "#0e3a38", ac: "#fde68a" }, { name: "Midnight Frost", c1: "#040a1a", c2: "#12325c", ac: "#e0f2fe" }, PAL_WARM[2], PAL_STAGE[2]], "none", 0.65, 0, 0],
  ["bg-xms-bg1", "Bethlehem Glory Rays", "christmas", "bethlehemGlory", [{ name: "Midnight Gold", c1: "#040817", c2: "#132a54", ac: "#fde68a" }, { name: "Royal Violet", c1: "#0e061e", c2: "#331459", ac: "#fbbf24" }, PAL_WARM[3], PAL_STAGE[2]], "none", 0.52, 0, 0],
  ["bg-xms-cg1", "Candlelight Bokeh Sanctuary", "christmas", "candlelightGlow", [{ name: "Warm Vigil", c1: "#0d0603", c2: "#381808", ac: "#fbbf24" }, { name: "Crimson Candle", c1: "#140507", c2: "#451018", ac: "#fde68a" }, PAL_STAGE[1], PAL_WARM[2]], "none", 0.44, 0, 0],
  ["bg-xms-ad1", "Art Deco Gold Frame", "christmas", "artDecoFrame", [{ name: "Emerald Gold", c1: "#05190d", c2: "#0d3b1e", ac: "#eab308" }, { name: "Royal Navy", c1: "#050b1c", c2: "#122b54", ac: "#fbbf24" }, { name: "Crimson Gold", c1: "#180509", c2: "#4a101b", ac: "#fde68a" }, PAL_WARM[2]], "none", 0.55, 0, 0],
  ["bg-xms-ad2", "Chorus Gold Vertical Bars", "christmas", "goldVerticalBars", [{ name: "Emerald Gold", c1: "#04140a", c2: "#0d381c", ac: "#facc15" }, { name: "Royal Gold", c1: "#070b18", c2: "#162a54", ac: "#fbbf24" }, PAL_STAGE[2], PAL_NEON[2]], "none", 0.7, 0, 0],
  ["bg-xms-ad3", "Christmas Tree Pattern", "christmas", "christmasTreeTiles", [{ name: "Emerald Gold", c1: "#05190d", c2: "#0d3b1e", ac: "#eab308" }, { name: "Burgundy", c1: "#170508", c2: "#45101a", ac: "#fbbf24" }, PAL_STAGE[1], PAL_WARM[3]], "none", 0.6, 0, 0],
  ["bg-lgt-gloria", "Gloria Starburst", "light", "gloriaStarburst", [{ name: "Midnight Gold", c1: "#050a1c", c2: "#16295c", ac: "#fbbf24" }, { name: "Imperial Crimson", c1: "#13060d", c2: "#3d1228", ac: "#fbbf24" }, PAL_WARM[3], PAL_STAGE[3]], "none", 0.72, 0, 0],
  ["bg-lgt-cath", "Celestial Cathedral", "light", "celestialCathedral", [{ name: "Celestial Teal", c1: "#04121d", c2: "#0d374f", ac: "#f5d061" }, { name: "Sovereign Gold", c1: "#0d0904", c2: "#362309", ac: "#fde047" }, PAL_WARM[1], PAL_WARM[2]], "none", 0.58, 0, 0],
  ["bg-xms-sn", "Sacred Night Sky", "christmas", "sacredNightSky", [{ name: "Midnight Champagne", c1: "#030714", c2: "#0c1d42", ac: "#e6d3a7" }, PAL_STAGE[1], PAL_WARM[2], PAL_WARM[3]], "none", 0.42, 0, 0],
  ["bg-atm-veil", "Angelic Veil", "atmosphere", "angelicVeil", [{ name: "Midnight Champagne", c1: "#030714", c2: "#0c1d42", ac: "#e6d3a7" }, PAL_WARM[1], PAL_WARM[2], PAL_WARM[3]], "none", 0.46, 0, 0],
  ["bg-lgt-jub", "Royal Jubilee", "light", "royalJubilee", [{ name: "Sapphire Gold", c1: "#061029", c2: "#142e66", ac: "#facc15" }, { name: "Crimson Gold", c1: "#18060d", c2: "#4a1226", ac: "#fbbf24" }, PAL_NEON[2], PAL_STAGE[3]], "none", 0.82, 0, 0],
  ["bg-lgt-tri", "Triumph Burst", "light", "triumphBurst", [{ name: "Imperial Crimson", c1: "#18060d", c2: "#4a1226", ac: "#fbbf24" }, { name: "Sovereign Gold", c1: "#120a04", c2: "#422808", ac: "#fef08a" }, PAL_STAGE[1], PAL_NEON[2]], "none", 0.90, 0, 0],
  ["bg-xms-nat1", "Nativity Manger", "christmas", "nativityManger", [{ name: "Bethlehem", c1: "#050b1c", c2: "#162d54", ac: "#fde68a" }, PAL_WARM[3], PAL_WARM[0], PAL_WARM[2]], "none", 0.55, 0, 0],
  ["bg-xms-nat2", "Nativity Lyric Frame", "christmas", "nativityManger", [{ name: "Silent Night", c1: "#040917", c2: "#102347", ac: "#fbbf24" }, PAL_WARM[1], PAL_WARM[2], PAL_STAGE[2]], "none", 0.5, 0, 1],
  ["bg-xms-tr1", "Christmas Tree Glow", "christmas", "christmasTree", [{ name: "Evergreen", c1: "#06140e", c2: "#143826", ac: "#fbbf24" }, { name: "Crimson", c1: "#18060a", c2: "#4a101c", ac: "#fde68a" }, PAL_STAGE[1], PAL_WARM[3]], "none", 0.6, 0, 0],
  ["bg-xms-tr2", "Twin Pines Lyric Frame", "christmas", "christmasTree", [{ name: "Winter Pine", c1: "#051018", c2: "#123240", ac: "#fde68a" }, { name: "Festive", c1: "#0a1710", c2: "#3b1018", ac: "#fbbf24" }, PAL_STAGE[1], PAL_WARM[2]], "none", 0.55, 0, 1],
  ["bg-xms-orn1", "Christmas Ornaments", "christmas", "christmasOrnaments", [{ name: "Velvet Red", c1: "#140407", c2: "#540f1c", ac: "#fbbf24" }, { name: "Royal Gold", c1: "#090c1a", c2: "#1a2f59", ac: "#fde68a" }, { name: "Emerald", c1: "#05140e", c2: "#0e3d2b", ac: "#f59e0b" }, PAL_WARM[2]], "none", 0.65, 0, 0],
  ["bg-xms-orn2", "Ornaments Lyric Frame", "christmas", "christmasOrnaments", [{ name: "Crimson Gold", c1: "#120408", c2: "#450d18", ac: "#fbbf24" }, PAL_STAGE[1], PAL_STAGE[3], PAL_WARM[3]], "none", 0.6, 0, 1],
  ["bg-xms-gar1", "Pine Garland & Lights", "christmas", "christmasGarland", [{ name: "Warm Pine", c1: "#09120d", c2: "#1f3326", ac: "#fbbf24" }, { name: "Burgundy", c1: "#140609", c2: "#3d121c", ac: "#fde68a" }, PAL_STAGE[1], PAL_WARM[3]], "none", 0.6, 0, 0],
  ["bg-xms-gar2", "Fairy Lights Curtain", "christmas", "christmasGarland", [{ name: "Gold Glow", c1: "#0d0905", c2: "#2e1d0b", ac: "#fde68a" }, PAL_STAGE[1], PAL_STAGE[2], PAL_WARM[2]], "none", 0.6, 0, 2],
  ["bg-xms-cnd1", "Candlelight Sanctuary", "christmas", "candleSanctuary", [{ name: "Vigil", c1: "#0d0604", c2: "#361509", ac: "#fbbf24" }, PAL_STAGE[2], PAL_STAGE[1], PAL_WARM[2]], "none", 0.65, 0, 0],
  ["bg-xms-cty1", "Bethlehem Night City", "christmas", "bethlehemCity", [{ name: "Indigo", c1: "#040817", c2: "#132952", ac: "#fde68a" }, PAL_WARM[0], PAL_WARM[2], PAL_WARM[3]], "none", 0.55, 0, 0],
  ["bg-xms-1", "Star of Bethlehem", "christmas", "bethlehemStar", [PAL_WARM[1], PAL_WARM[3], PAL_STAGE[1], PAL_WARM[2]], "none", 0.55, 0, 0],
  ["bg-xms-3", "Silent Night Snowfall", "christmas", "snowfall", [PAL_STAGE[1], PAL_NEON[1], PAL_WARM[2], PAL_STAGE[3]], "none", 0.6, 0, 0],
  ["bg-xms-6", "Cathedral Stained Glass", "christmas", "stainedGlass", [PAL_WARM[2], PAL_STAGE[1], PAL_STAGE[2], PAL_WARM[3]], "none", 0.55, 0, 0],
  ["bg-xms-7", "Pentecost Dove", "christmas", "paintedHill", [PAL_WARM[1], PAL_WARM[3], PAL_STAGE[1], PAL_WARM[2]], "dove", 0.5, 0, 0],
  ["bg-xms-8", "Crown of Thorns", "christmas", "eclipse", [PAL_STAGE[2], PAL_WARM[0], PAL_WARM[2], PAL_STAGE[0]], "crown", 0.5, 0, 0],
  ["bg-xms-9", "Living Water", "christmas", "livingWater", [PAL_STAGE[1], PAL_STAGE[3], PAL_NEON[1], PAL_WARM[1]], "none", 0.6, 0, 0],
  ["bg-xms-10", "Resurrection Dawn", "christmas", "doorway", [PAL_WARM[3], PAL_WARM[0], PAL_WARM[1], PAL_STAGE[0]], "arch", 0.5, 0, 1],
  // Light & Stage (9)
  ["bg-lgt-1", "Glowing Columns", "light", "columns", PAL_STAGE, "none", 0.55, 0, 0],
  ["bg-lgt-2", "Prism Flare", "light", "prism", PAL_NEON, "none", 0.6, 25, 0],
  ["bg-lgt-3", "Floodlights", "light", "floodlights", PAL_STAGE, "none", 0.55, 0, 0],
  ["bg-lgt-4", "Golden God Rays", "light", "rays", PAL_STAGE, "none", 0.65, 0, 0],
  ["bg-lgt-5", "Cathedral Sunbeams", "light", "rays", PAL_WARM, "none", 0.55, 25, 1],
  ["bg-lgt-6", "Light Threads", "light", "bars", [PAL_STAGE[1], PAL_STAGE[0], PAL_NEON[0], PAL_STAGE[3]], "none", 0.65, 35, 1],
  ["bg-lgt-7", "Solar Halo", "light", "eclipse", PAL_WARM, "none", 0.5, 0, 0],
  ["bg-lgt-8", "Sanctuary Blue Beams", "light", "rays", [PAL_STAGE[1], PAL_NEON[1], PAL_WARM[2], PAL_STAGE[3]], "none", 0.6, 340, 0],
  ["bg-lgt-9", "Stage Spotlight Grid", "light", "floodlights", PAL_NEON, "none", 0.65, 0, 1],
  ["bg-lgt-10", "Amber Light Wall", "light", "lightWall", [{ name: "Amber", c1: "#060402", c2: "#3b220a", ac: "#d97706" }, PAL_STAGE[1], PAL_STAGE[2], PAL_WARM[2]], "none", 0.65, 0, 0],
  ["bg-lgt-11", "Stage Wave Light Wall", "light", "lightWall", PAL_NEON, "none", 0.7, 0, 1],
  // Particles & Gold (8)
  ["bg-prt-1", "Gold Sparkle", "particles", "goldSparkle", [PAL_WARM[3], PAL_STAGE[0], PAL_WARM[2], PAL_STAGE[1]], "none", 0.65, 0, 0],
  ["bg-prt-2", "Warm Worship Bokeh", "particles", "bokeh", PAL_STAGE, "none", 0.7, 0, 0],
  ["bg-prt-3", "Hexagon Bokeh", "particles", "bokeh", PAL_WARM, "none", 0.6, 0, 2],
  ["bg-prt-4", "Hearth Embers", "particles", "embers", PAL_STAGE, "none", 0.8, 0, 0],
  ["bg-prt-5", "Emerald Fireflies", "particles", "embers", [PAL_STAGE[3], PAL_STAGE[1], PAL_WARM[3], PAL_NEON[2]], "none", 0.55, 0, 1],
  ["bg-prt-6", "Deep Starfield", "particles", "starfield", [PAL_STAGE[1], PAL_NEON[2], PAL_WARM[0], PAL_STAGE[3]], "none", 0.5, 0, 0],
  ["bg-prt-7", "Christmas Snowfall", "particles", "starfield", [PAL_NEON[1], PAL_STAGE[1], PAL_WARM[2], PAL_WARM[3]], "none", 0.75, 0, 1],
  ["bg-prt-8", "Rose Gold Dust", "particles", "goldSparkle", [PAL_WARM[0], PAL_WARM[2], PAL_WARM[3], PAL_STAGE[2]], "none", 0.55, 0, 1],
  // Atmosphere (6)
  ["bg-atm-1", "Aurora Borealis", "atmosphere", "aurora", [PAL_STAGE[3], PAL_NEON[1], PAL_WARM[2], PAL_WARM[3]], "none", 0.65, 0, 0],
  ["bg-atm-2", "Arctic Violet Aurora", "atmosphere", "aurora", PAL_NEON, "none", 0.6, 0, 1],
  ["bg-atm-3", "Soft Worship Clouds", "atmosphere", "clouds", PAL_WARM, "none", 0.6, 0, 0],
  ["bg-atm-4", "Rising Mist", "atmosphere", "clouds", PAL_STAGE, "none", 0.5, 0, 1],
  ["bg-atm-5", "Still Water Caustics", "atmosphere", "ripples", [PAL_STAGE[1], PAL_STAGE[3], PAL_NEON[1], PAL_WARM[3]], "none", 0.6, 0, 0],
  ["bg-atm-6", "Teal Ocean Calm", "atmosphere", "ripples", [PAL_STAGE[3], PAL_STAGE[1], PAL_WARM[2], PAL_STAGE[0]], "none", 0.5, 0, 1],
  // Glass & Liquid (7)
  ["bg-gls-1", "Iridescence", "glass", "iridescence", PAL_NEON, "none", 0.6, 0, 0],
  ["bg-gls-2", "Fluted Cathedral Glass", "glass", "fluted", PAL_STAGE, "none", 0.65, 0, 0],
  ["bg-gls-3", "Liquid Gold Silk", "glass", "gold", [PAL_WARM[3], PAL_STAGE[0], PAL_WARM[2], PAL_STAGE[1]], "none", 0.6, 0, 0],
  ["bg-gls-4", "Royal Marble Ink", "glass", "marble", PAL_WARM, "none", 0.5, 0, 0],
  ["bg-gls-5", "Sapphire Silk Ribbon", "glass", "ribbon", [PAL_STAGE[1], PAL_NEON[0], PAL_WARM[3], PAL_STAGE[3]], "none", 0.65, 0, 0],
  ["bg-gls-6", "Frosted Ruby Glass", "glass", "fluted", [PAL_STAGE[2], PAL_WARM[0], PAL_NEON[2], PAL_STAGE[1]], "none", 0.6, 0, 1],
  ["bg-gls-7", "Amber Glory Ribbon", "glass", "ribbon", PAL_STAGE, "none", 0.6, 0, 1],
  // Geometric & Neon (8)
  ["bg-geo-1", "Light Rings", "geometric", "lightRings", PAL_NEON, "none", 0.75, 0, 0],
  ["bg-geo-2", "Neon Frames", "geometric", "neonFrames", PAL_NEON, "none", 0.7, 0, 0],
  ["bg-geo-3", "Spinning Discs", "geometric", "lightRings", PAL_STAGE, "none", 0.65, 0, 1],
  ["bg-geo-4", "Topographic Blue", "geometric", "topo", [PAL_STAGE[1], PAL_WARM[3], PAL_STAGE[3], PAL_NEON[0]], "none", 0.45, 0, 0],
  ["bg-geo-5", "Hexagon Pulse", "geometric", "hex", PAL_NEON, "none", 0.65, 0, 0],
  ["bg-geo-6", "Diagonal Light Bars", "geometric", "bars", PAL_STAGE, "none", 0.7, 30, 0],
  ["bg-geo-7", "Dot Matrix Wave", "geometric", "dots", [PAL_NEON[1], PAL_NEON[0], PAL_STAGE[0], PAL_STAGE[3]], "none", 0.65, 0, 0],
  ["bg-geo-8", "Horizon Synth Grid", "geometric", "grid", PAL_NEON, "none", 0.75, 0, 0],
  // Cosmic & Film (7)
  ["bg-cos-1", "Film Grain", "cosmic", "filmGrain", [{ name: "Noir", c1: "#0b0c0e", c2: "#181a1f", ac: "#e2e8f0" }, ...PAL_WARM.slice(0, 3)], "none", 0.9, 0, 0],
  ["bg-cos-2", "Deep Cosmic Nebula", "cosmic", "nebula", PAL_NEON, "none", 0.6, 0, 0],
  ["bg-cos-3", "Oceanic Nebula", "cosmic", "nebula", [PAL_STAGE[1], PAL_STAGE[3], PAL_NEON[0], PAL_WARM[3]], "none", 0.55, 0, 1],
  ["bg-cos-4", "Prayer Room Navy", "cosmic", "ambient", [PAL_STAGE[1], PAL_WARM[0], PAL_STAGE[3], PAL_NEON[2]], "none", 0.45, 135, 0],
  ["bg-cos-5", "Warm Candle Breath", "cosmic", "ambient", PAL_STAGE, "none", 0.5, 90, 0],
  ["bg-cos-6", "Good Friday Quiet", "cosmic", "ambient", [PAL_STAGE[2], PAL_WARM[0], PAL_NEON[2], PAL_STAGE[1]], "none", 0.4, 180, 0],
  ["bg-cos-7", "Obsidian Minimal Sheen", "cosmic", "ambient", [{ name: "Obsidian", c1: "#050608", c2: "#151922", ac: "#94a3b8" }, ...PAL_STAGE.slice(0, 3)], "none", 0.4, 45, 0],
];

export const BUILT_IN_BACKGROUNDS: readonly StudioBgItem[] = SEEDS.map(
  ([id, name, category, engine, palettes, symbol = "none", speed = 0.65, angle = 0, variant = 0]) => {
    const p0 = palettes[0];
    return {
      id,
      name,
      category,
      palettes,
      preset: encodeShaderPreset({
        engine,
        c1: p0.c1,
        c2: p0.c2,
        ac: p0.ac,
        speed,
        intensity: 0.85,
        scale: 1.0,
        angle,
        blur: 0,
        dim: 0.1,
        brightness: 1.05,
        contrast: 1.05,
        saturation: 1.1,
        variant,
        symbol,
        audioReactive: false,
        imageId: "",
        imageMotion: "snow",
      }),
    };
  },
);
