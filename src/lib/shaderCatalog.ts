export type ShaderEngineId =
  | "paintedHill" | "doorway" | "columns" | "lightRings" | "neonFrames"
  | "iridescence" | "floodlights" | "goldSparkle" | "filmGrain" | "shatteredSun"
  | "bokeh" | "rays" | "clouds" | "fluted" | "nebula" | "gold"
  | "aurora" | "embers" | "starfield" | "ripples" | "prism" | "marble"
  | "ribbon" | "topo" | "hex" | "bars" | "dots" | "grid" | "eclipse" | "ambient"
  | "bethlehemStar" | "snowfall" | "candlelight" | "stainedGlass" | "livingWater"
  | "nativityManger" | "christmasTree" | "christmasOrnaments" | "christmasGarland" | "candleSanctuary" | "bethlehemCity"
  | "lightWall" | "livingImage" | "artDecoFrame" | "goldVerticalBars" | "christmasTreeTiles"
  | "gloriaStarburst" | "celestialCathedral" | "sacredNightSky" | "angelicVeil" | "royalJubilee" | "triumphBurst"
  | "festiveConfetti" | "winterWonderland" | "bethlehemGlory" | "candlelightGlow";

export type BgCategoryId = "scenic" | "christmas" | "light" | "particles" | "atmosphere" | "glass" | "geometric" | "cosmic";
export type ShaderSymbolId = "none" | "cross" | "three" | "arch" | "star" | "dove" | "crown";
export type ImageMotionId = "none" | "snow" | "goldDust" | "bokeh" | "godRays" | "embers" | "starlight" | "angelicRays" | "candleGold";

export interface PaletteSwatch { name: string; c1: string; c2: string; ac: string; }

export interface ShaderConfig {
  engine: ShaderEngineId; c1: string; c2: string; ac: string;
  speed: number; intensity: number; scale: number; angle: number; blur: number; dim: number;
  brightness: number; contrast: number; saturation: number; variant: number;
  symbol: ShaderSymbolId; audioReactive: boolean; imageId: string; imageMotion: ImageMotionId;
}

export interface StudioBgItem {
  id: string;
  name: string;
  category: BgCategoryId;
  preset: string;
  palettes?: readonly PaletteSwatch[];
  isCustom?: boolean;
  favorite?: boolean;
  textColor?: string | null;
  scrimOpacity?: number | null;
}

export const SHADER_ENGINES: ReadonlyArray<{ id: ShaderEngineId; label: string; cat: BgCategoryId; hasSymbol?: boolean }> = [
  { id: "paintedHill", label: "Painted Hill", cat: "scenic", hasSymbol: true },
  { id: "livingImage", label: "Custom Image + Motion", cat: "scenic" },
  { id: "doorway", label: "Glowing Doorway", cat: "scenic", hasSymbol: true },
  { id: "shatteredSun", label: "Shattered Sun", cat: "scenic", hasSymbol: true },
  { id: "rays", label: "God Rays", cat: "light" },
  { id: "columns", label: "Glowing Columns", cat: "light" },
  { id: "prism", label: "Prism Flare", cat: "light" },
  { id: "floodlights", label: "Stage Floodlights", cat: "light" },
  { id: "lightWall", label: "Light Wall", cat: "light" },
  { id: "eclipse", label: "Halo / Eclipse", cat: "light", hasSymbol: true },
  { id: "bokeh", label: "Soft Bokeh", cat: "particles" },
  { id: "goldSparkle", label: "Gold Sparkle", cat: "particles" },
  { id: "embers", label: "Rising Embers", cat: "particles" },
  { id: "starfield", label: "Deep Starfield", cat: "particles" },
  { id: "clouds", label: "Worship Clouds", cat: "atmosphere" },
  { id: "aurora", label: "Aurora Curtain", cat: "atmosphere" },
  { id: "ripples", label: "Water Ripples", cat: "atmosphere" },
  { id: "fluted", label: "Fluted Glass", cat: "glass" },
  { id: "iridescence", label: "Iridescence", cat: "glass" },
  { id: "gold", label: "Liquid Silk", cat: "glass" },
  { id: "marble", label: "Marble Ink", cat: "glass" },
  { id: "ribbon", label: "Silk Ribbon", cat: "glass" },
  { id: "lightRings", label: "Light Rings", cat: "geometric" },
  { id: "neonFrames", label: "Neon Frames", cat: "geometric" },
  { id: "topo", label: "Topo Contours", cat: "geometric" },
  { id: "hex", label: "Hexagon Pulse", cat: "geometric" },
  { id: "bars", label: "Light Bars", cat: "geometric" },
  { id: "dots", label: "Dot Matrix Wave", cat: "geometric" },
  { id: "grid", label: "Horizon Grid", cat: "geometric" },
  { id: "nebula", label: "Cosmic Nebula", cat: "cosmic" },
  { id: "filmGrain", label: "Vintage Film Grain", cat: "cosmic" },
  { id: "ambient", label: "Ambient Breath", cat: "cosmic" },
  { id: "bethlehemStar", label: "Star of Bethlehem", cat: "christmas", hasSymbol: true },
  { id: "snowfall", label: "Silent Night Snowfall", cat: "christmas" },
  { id: "candlelight", label: "Candlelight Vigil", cat: "christmas" },
  { id: "stainedGlass", label: "Cathedral Stained Glass", cat: "christmas" },
  { id: "livingWater", label: "Living Water", cat: "christmas" },
  { id: "nativityManger", label: "Nativity Manger", cat: "christmas" },
  { id: "christmasTree", label: "Christmas Tree", cat: "christmas" },
  { id: "christmasOrnaments", label: "Christmas Ornaments", cat: "christmas" },
  { id: "christmasGarland", label: "Pine Garland & Lights", cat: "christmas" },
  { id: "candleSanctuary", label: "Candlelight Sanctuary", cat: "christmas" },
  { id: "bethlehemCity", label: "Bethlehem Skyline", cat: "christmas" },
  { id: "artDecoFrame", label: "Art Deco Gold Frame", cat: "christmas" },
  { id: "goldVerticalBars", label: "Gold Vertical Bars", cat: "christmas" },
  { id: "christmasTreeTiles", label: "Christmas Tree Tiles", cat: "christmas" },
  { id: "gloriaStarburst", label: "Gloria Starburst", cat: "light" },
  { id: "celestialCathedral", label: "Celestial Cathedral", cat: "light" },
  { id: "sacredNightSky", label: "Sacred Night Sky", cat: "christmas" },
  { id: "angelicVeil", label: "Angelic Veil", cat: "atmosphere" },
  { id: "royalJubilee", label: "Royal Jubilee", cat: "light" },
  { id: "triumphBurst", label: "Triumph Burst", cat: "light" },
  { id: "festiveConfetti", label: "Festive Sparkle & Ribbons", cat: "christmas" },
  { id: "winterWonderland", label: "Winter Wonderland Aurora", cat: "christmas" },
  { id: "bethlehemGlory", label: "Bethlehem Glory Rays", cat: "christmas" },
  { id: "candlelightGlow", label: "Candlelight Bokeh Sanctuary", cat: "christmas" },
];

export const SHADER_SYMBOLS: ReadonlyArray<{ id: ShaderSymbolId; label: string }> = [
  { id: "none", label: "None" },
  { id: "cross", label: "Single Cross" },
  { id: "three", label: "Three Crosses" },
  { id: "arch", label: "Open Arch" },
  { id: "star", label: "Bethlehem Star" },
  { id: "dove", label: "Dove (Spirit)" },
  { id: "crown", label: "Crown of Thorns" },
];

export const BG_CATEGORIES: ReadonlyArray<{ id: BgCategoryId; label: string }> = [
  { id: "scenic", label: "Scenic & Cross" },
  { id: "christmas", label: "Christmas & Sacred" },
  { id: "light", label: "Light & Stage" },
  { id: "particles", label: "Particles & Gold" },
  { id: "atmosphere", label: "Atmosphere" },
  { id: "glass", label: "Glass & Liquid" },
  { id: "geometric", label: "Geometric & Neon" },
  { id: "cosmic", label: "Cosmic & Film" },
];

export const MOOD_PALETTES: readonly PaletteSwatch[] = [
  { name: "Sunset", c1: "#1a0e1a", c2: "#6b2d3b", ac: "#f4a261" },
  { name: "Dawn", c1: "#0c1b2a", c2: "#1b4353", ac: "#fce3b4" },
  { name: "Violet", c1: "#100821", c2: "#3b175c", ac: "#e8b4f8" },
  { name: "Gold", c1: "#120d06", c2: "#4a3010", ac: "#fbbf24" },
  { name: "Navy", c1: "#070b18", c2: "#162a54", ac: "#60a5fa" },
  { name: "Emerald", c1: "#051412", c2: "#0d3b32", ac: "#34d399" },
  { name: "Crimson", c1: "#120608", c2: "#3d0d16", ac: "#f43f5e" },
  { name: "Obsidian", c1: "#06070a", c2: "#1b2029", ac: "#cbd5e1" },
];

export const IMAGE_MOTIONS: ReadonlyArray<{ id: ImageMotionId; label: string }> = [
  { id: "none", label: "Camera Breath Only" },
  { id: "snow", label: "Snowfall" },
  { id: "goldDust", label: "Gold Dust" },
  { id: "bokeh", label: "Soft Bokeh" },
  { id: "godRays", label: "God Rays" },
  { id: "embers", label: "Rising Embers" },
  { id: "starlight", label: "Starlight Sparkle" },
  { id: "angelicRays", label: "Angelic Rays + Gold Dust" },
  { id: "candleGold", label: "Manger Glow + Gold Dust" },
];

const BASE_ATMOS = { angle: 0, blur: 0, dim: 0.1, brightness: 1.05, contrast: 1.05, saturation: 1.1, variant: 0, symbol: "none" as ShaderSymbolId, audioReactive: false, imageId: "", imageMotion: "snow" as ImageMotionId };

const ENGINE_DEFAULTS: Record<ShaderEngineId, Omit<ShaderConfig, "engine">> = {
  paintedHill: { ...BASE_ATMOS, c1: "#1a0e1a", c2: "#6b2d3b", ac: "#f4a261", speed: 0.5, intensity: 0.9, scale: 1.0, dim: 0.05, symbol: "cross" },
  doorway: { ...BASE_ATMOS, c1: "#050608", c2: "#161a24", ac: "#f8fafc", speed: 0.45, intensity: 0.95, scale: 1.0, dim: 0.05 },
  shatteredSun: { ...BASE_ATMOS, c1: "#1c0a06", c2: "#541e12", ac: "#fdba74", speed: 0.55, intensity: 0.9, scale: 1.0, angle: 28, dim: 0.08 },
  columns: { ...BASE_ATMOS, c1: "#0f0806", c2: "#36180d", ac: "#f59e0b", speed: 0.55, intensity: 0.85, scale: 1.0 },
  lightRings: { ...BASE_ATMOS, c1: "#05060a", c2: "#151a2e", ac: "#f59e0b", speed: 0.75, intensity: 0.9, scale: 1.0 },
  neonFrames: { ...BASE_ATMOS, c1: "#05040a", c2: "#1b0b2e", ac: "#ec4899", speed: 0.7, intensity: 0.9, scale: 1.0 },
  iridescence: { ...BASE_ATMOS, c1: "#0c0f1a", c2: "#263c52", ac: "#f472b6", speed: 0.6, intensity: 0.85, scale: 1.0 },
  floodlights: { ...BASE_ATMOS, c1: "#0d0906", c2: "#331e10", ac: "#fde68a", speed: 0.55, intensity: 0.9, scale: 1.0 },
  goldSparkle: { ...BASE_ATMOS, c1: "#120b05", c2: "#3d220b", ac: "#fbbf24", speed: 0.65, intensity: 0.9, scale: 1.0 },
  filmGrain: { ...BASE_ATMOS, c1: "#0b0c0e", c2: "#181a1f", ac: "#e2e8f0", speed: 0.9, intensity: 0.85, scale: 1.0, dim: 0.18 },
  bokeh: { ...BASE_ATMOS, c1: "#0a0d1f", c2: "#1c122e", ac: "#f2a640", speed: 0.7, intensity: 0.8, scale: 1.0 },
  rays: { ...BASE_ATMOS, c1: "#080d17", c2: "#172438", ac: "#e0b86b", speed: 0.7, intensity: 0.8, scale: 1.0 },
  clouds: { ...BASE_ATMOS, c1: "#0a0f24", c2: "#241a3d", ac: "#7385c7", speed: 0.6, intensity: 0.75, scale: 1.0 },
  fluted: { ...BASE_ATMOS, c1: "#0a1424", c2: "#296b94", ac: "#d9ad5c", speed: 0.65, intensity: 0.8, scale: 1.0 },
  nebula: { ...BASE_ATMOS, c1: "#080514", c2: "#2e52d1", ac: "#ad3894", speed: 0.6, intensity: 0.8, scale: 1.0 },
  gold: { ...BASE_ATMOS, c1: "#0d0a08", c2: "#3b290e", ac: "#d9a441", speed: 0.6, intensity: 0.85, scale: 1.0 },
  aurora: { ...BASE_ATMOS, c1: "#050c14", c2: "#0c3d47", ac: "#34d399", speed: 0.65, intensity: 0.85, scale: 1.0 },
  embers: { ...BASE_ATMOS, c1: "#120604", c2: "#381108", ac: "#fb923c", speed: 0.8, intensity: 0.85, scale: 1.0 },
  starfield: { ...BASE_ATMOS, c1: "#04060d", c2: "#111a36", ac: "#cbd5e1", speed: 0.5, intensity: 0.85, scale: 1.0 },
  ripples: { ...BASE_ATMOS, c1: "#050f1a", c2: "#0f3454", ac: "#38bdf8", speed: 0.6, intensity: 0.8, scale: 1.0 },
  prism: { ...BASE_ATMOS, c1: "#090a14", c2: "#1e293b", ac: "#f472b6", speed: 0.6, intensity: 0.8, scale: 1.0, angle: 25 },
  marble: { ...BASE_ATMOS, c1: "#0b0d14", c2: "#27274a", ac: "#e2b872", speed: 0.5, intensity: 0.8, scale: 1.0 },
  ribbon: { ...BASE_ATMOS, c1: "#070914", c2: "#1e1b4b", ac: "#60a5fa", speed: 0.65, intensity: 0.85, scale: 1.0 },
  topo: { ...BASE_ATMOS, c1: "#060b12", c2: "#13293d", ac: "#38bdf8", speed: 0.45, intensity: 0.75, scale: 1.0 },
  hex: { ...BASE_ATMOS, c1: "#070912", c2: "#1b2038", ac: "#818cf8", speed: 0.6, intensity: 0.75, scale: 1.0 },
  bars: { ...BASE_ATMOS, c1: "#070a14", c2: "#1d2b4f", ac: "#60a5fa", speed: 0.7, intensity: 0.8, scale: 1.0, angle: 30 },
  dots: { ...BASE_ATMOS, c1: "#070812", c2: "#171f3b", ac: "#38bdf8", speed: 0.65, intensity: 0.8, scale: 1.0 },
  grid: { ...BASE_ATMOS, c1: "#080614", c2: "#24144a", ac: "#ec4899", speed: 0.7, intensity: 0.85, scale: 1.0 },
  eclipse: { ...BASE_ATMOS, c1: "#05060a", c2: "#1e182e", ac: "#f59e0b", speed: 0.55, intensity: 0.9, scale: 1.0 },
  ambient: { ...BASE_ATMOS, c1: "#0a0e1a", c2: "#1e2942", ac: "#d97706", speed: 0.5, intensity: 0.8, scale: 1.0, angle: 135 },
  bethlehemStar: { ...BASE_ATMOS, c1: "#040816", c2: "#12244a", ac: "#fde68a", speed: 0.55, intensity: 0.95, scale: 1.0, dim: 0.06 },
  snowfall: { ...BASE_ATMOS, c1: "#060d1f", c2: "#152c4e", ac: "#e2e8f0", speed: 0.6, intensity: 0.9, scale: 1.0, dim: 0.08 },
  candlelight: { ...BASE_ATMOS, c1: "#0f0704", c2: "#381608", ac: "#fbbf24", speed: 0.65, intensity: 0.9, scale: 1.0, dim: 0.08 },
  stainedGlass: { ...BASE_ATMOS, c1: "#0d0a1a", c2: "#3b1d5e", ac: "#f59e0b", speed: 0.55, intensity: 0.85, scale: 1.0, dim: 0.1 },
  livingWater: { ...BASE_ATMOS, c1: "#04101c", c2: "#0e3b5c", ac: "#7dd3fc", speed: 0.6, intensity: 0.85, scale: 1.0, dim: 0.08 },
  nativityManger: { ...BASE_ATMOS, c1: "#050b1c", c2: "#162d54", ac: "#fde68a", speed: 0.55, intensity: 0.95, scale: 1.0, dim: 0.06 },
  christmasTree: { ...BASE_ATMOS, c1: "#06140e", c2: "#143826", ac: "#fbbf24", speed: 0.6, intensity: 0.95, scale: 1.0, dim: 0.08 },
  christmasOrnaments: { ...BASE_ATMOS, c1: "#140407", c2: "#540f1c", ac: "#fbbf24", speed: 0.65, intensity: 0.95, scale: 1.0, dim: 0.08 },
  christmasGarland: { ...BASE_ATMOS, c1: "#09120d", c2: "#1f3326", ac: "#fbbf24", speed: 0.6, intensity: 0.95, scale: 1.0, dim: 0.08 },
  candleSanctuary: { ...BASE_ATMOS, c1: "#0d0604", c2: "#361509", ac: "#fbbf24", speed: 0.65, intensity: 0.95, scale: 1.0, dim: 0.08 },
  bethlehemCity: { ...BASE_ATMOS, c1: "#040817", c2: "#132952", ac: "#fde68a", speed: 0.55, intensity: 0.95, scale: 1.0, dim: 0.06 },
  lightWall: { ...BASE_ATMOS, c1: "#060402", c2: "#3b220a", ac: "#d97706", speed: 0.65, intensity: 0.95, scale: 1.0, dim: 0.12 },
  livingImage: { ...BASE_ATMOS, c1: "#050814", c2: "#18294a", ac: "#fde68a", speed: 0.55, intensity: 0.9, scale: 1.0, dim: 0.08 },
  artDecoFrame: { ...BASE_ATMOS, c1: "#05190d", c2: "#0d3b1e", ac: "#eab308", speed: 0.55, intensity: 0.95, scale: 1.0, dim: 0.08 },
  goldVerticalBars: { ...BASE_ATMOS, c1: "#04140a", c2: "#0d381c", ac: "#facc15", speed: 0.7, intensity: 0.95, scale: 1.0, dim: 0.08 },
  christmasTreeTiles: { ...BASE_ATMOS, c1: "#05190d", c2: "#0d3b1e", ac: "#eab308", speed: 0.6, intensity: 0.9, scale: 1.0, dim: 0.08 },
  gloriaStarburst: { ...BASE_ATMOS, c1: "#050a1c", c2: "#16295c", ac: "#fbbf24", speed: 0.72, intensity: 0.95, scale: 1.0, dim: 0.08 },
  celestialCathedral: { ...BASE_ATMOS, c1: "#04121d", c2: "#0d374f", ac: "#f5d061", speed: 0.58, intensity: 0.95, scale: 1.0, dim: 0.08 },
  sacredNightSky: { ...BASE_ATMOS, c1: "#030714", c2: "#0c1d42", ac: "#e6d3a7", speed: 0.42, intensity: 0.86, scale: 1.0, dim: 0.10 },
  angelicVeil: { ...BASE_ATMOS, c1: "#030714", c2: "#0c1d42", ac: "#e6d3a7", speed: 0.46, intensity: 0.88, scale: 1.0, dim: 0.10 },
  royalJubilee: { ...BASE_ATMOS, c1: "#061029", c2: "#142e66", ac: "#facc15", speed: 0.82, intensity: 0.96, scale: 1.0, dim: 0.08 },
  triumphBurst: { ...BASE_ATMOS, c1: "#18060d", c2: "#4a1226", ac: "#fbbf24", speed: 0.90, intensity: 0.98, scale: 1.0, dim: 0.08 },
  festiveConfetti: { ...BASE_ATMOS, c1: "#1a050b", c2: "#571122", ac: "#fbbf24", speed: 0.78, intensity: 0.95, scale: 1.0, dim: 0.08 },
  winterWonderland: { ...BASE_ATMOS, c1: "#041216", c2: "#0e3a38", ac: "#fde68a", speed: 0.65, intensity: 0.94, scale: 1.0, dim: 0.08 },
  bethlehemGlory: { ...BASE_ATMOS, c1: "#040817", c2: "#132a54", ac: "#fde68a", speed: 0.52, intensity: 0.95, scale: 1.0, dim: 0.08 },
  candlelightGlow: { ...BASE_ATMOS, c1: "#0d0603", c2: "#381808", ac: "#fbbf24", speed: 0.44, intensity: 0.92, scale: 1.0, dim: 0.08 },
};

const VALID_ENGINES = new Set<string>(SHADER_ENGINES.map((e) => e.id));
const VALID_SYMBOLS = new Set<string>(["none", "cross", "three", "arch", "star", "dove", "crown"]);
const VALID_MOTIONS = new Set<string>(["none", "snow", "goldDust", "bokeh", "godRays", "embers", "starlight", "angelicRays", "candleGold"]);
const normHex = (raw: string | null | undefined, fb: string) => {
  if (!raw) return fb;
  const h = raw.replace(/^#/, "").trim();
  return /^[0-9a-fA-F]{6}$/.test(h) ? `#${h.toLowerCase()}` : fb;
};
const clamp = (v: number, lo: number, hi: number, fb: number) => (Number.isFinite(v) ? Math.min(hi, Math.max(lo, v)) : fb);
const numParam = (p: URLSearchParams, key: string, lo: number, hi: number, fb: number) => {
  const raw = p.get(key);
  if (raw === null || raw === "") return fb;
  return clamp(Number(raw), lo, hi, fb);
};

export function symbolToFloat(s: ShaderSymbolId): number {
  return s === "cross" ? 1 : s === "three" ? 2 : s === "arch" ? 3 : s === "star" ? 4 : s === "dove" ? 5 : s === "crown" ? 6 : 0;
}

export function motionToFloat(m: ImageMotionId): number {
  return m === "snow" ? 1 : m === "goldDust" ? 2 : m === "bokeh" ? 3 : m === "godRays" ? 4 : m === "embers" ? 5 : m === "starlight" ? 6 : m === "angelicRays" ? 7 : m === "candleGold" ? 8 : 0;
}

export function defaultShaderConfig(engine: ShaderEngineId = "paintedHill"): ShaderConfig {
  return { engine, ...ENGINE_DEFAULTS[engine] };
}

export function encodeShaderPreset(cfg: ShaderConfig): string {
  const p = new URLSearchParams();
  p.set("c1", cfg.c1.replace("#", ""));
  p.set("c2", cfg.c2.replace("#", ""));
  p.set("ac", cfg.ac.replace("#", ""));
  p.set("spd", cfg.speed.toFixed(2));
  p.set("int", cfg.intensity.toFixed(2));
  p.set("scl", cfg.scale.toFixed(2));
  if (cfg.angle) p.set("ang", String(Math.round(cfg.angle)));
  if (cfg.blur) p.set("bl", String(Math.round(cfg.blur)));
  if (cfg.dim) p.set("dim", cfg.dim.toFixed(2));
  if (Math.abs(cfg.brightness - 1.05) > 0.01) p.set("br", cfg.brightness.toFixed(2));
  if (Math.abs(cfg.contrast - 1.05) > 0.01) p.set("ct", cfg.contrast.toFixed(2));
  if (Math.abs(cfg.saturation - 1.1) > 0.01) p.set("sat", cfg.saturation.toFixed(2));
  if (cfg.variant) p.set("v", String(cfg.variant));
  if (cfg.symbol && cfg.symbol !== "none") p.set("sym", cfg.symbol);
  if (cfg.audioReactive) p.set("aud", "1");
  if (cfg.imageId) p.set("img", cfg.imageId);
  if (cfg.imageMotion && cfg.imageMotion !== "snow") p.set("mot", cfg.imageMotion);
  return `shader:${cfg.engine}?${p.toString()}`;
}

export function parseShaderPreset(raw: string): ShaderConfig {
  const clean = raw.startsWith("shader:") ? raw.slice(7) : raw;
  const [engRaw, qs = ""] = clean.split("?");
  const engine: ShaderEngineId = VALID_ENGINES.has(engRaw) ? (engRaw as ShaderEngineId) : "bokeh";
  const def = ENGINE_DEFAULTS[engine];
  if (!qs) return { engine, ...def };
  const p = new URLSearchParams(qs);
  const symRaw = p.get("sym");
  const motRaw = p.get("mot");
  return {
    engine,
    c1: normHex(p.get("c1"), def.c1),
    c2: normHex(p.get("c2"), def.c2),
    ac: normHex(p.get("ac"), def.ac),
    speed: numParam(p, "spd", 0.1, 2.5, def.speed),
    intensity: numParam(p, "int", 0.1, 1.5, def.intensity),
    scale: numParam(p, "scl", 0.4, 2.5, def.scale),
    angle: numParam(p, "ang", 0, 360, def.angle),
    blur: numParam(p, "bl", 0, 18, def.blur),
    dim: numParam(p, "dim", 0, 0.85, def.dim),
    brightness: numParam(p, "br", 0.4, 1.8, def.brightness),
    contrast: numParam(p, "ct", 0.6, 1.6, def.contrast),
    saturation: numParam(p, "sat", 0.0, 1.8, def.saturation),
    variant: numParam(p, "v", 0, 3, def.variant),
    symbol: symRaw && VALID_SYMBOLS.has(symRaw) ? (symRaw as ShaderSymbolId) : def.symbol,
    audioReactive: p.get("aud") === "1",
    imageId: p.get("img") ?? "",
    imageMotion: motRaw && VALID_MOTIONS.has(motRaw) ? (motRaw as ImageMotionId) : def.imageMotion,
  };
}

export function applyPaletteToPreset(rawPreset: string, pal: PaletteSwatch): string {
  const cfg = parseShaderPreset(rawPreset);
  return encodeShaderPreset({ ...cfg, c1: pal.c1, c2: pal.c2, ac: pal.ac });
}

export function shaderCssPreview(preset: string): string {
  const c = parseShaderPreset(preset);
  if (c.engine === "rays" || c.engine === "bars" || c.engine === "columns") {
    return `linear-gradient(${135 + c.angle}deg, ${c.c1} 10%, ${c.c2} 55%, ${c.ac} 115%)`;
  }
  if (c.engine === "eclipse" || c.engine === "bokeh" || c.engine === "paintedHill") {
    return `radial-gradient(circle at 50% 45%, ${c.ac}88 0%, ${c.c2} 52%, ${c.c1} 100%)`;
  }
  return `radial-gradient(circle at 25% 20%, ${c.ac}66 0%, transparent 55%), linear-gradient(145deg, ${c.c1} 0%, ${c.c2} 65%, ${c.c1} 100%)`;
}
