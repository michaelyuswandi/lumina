import type { MediaAsset, PresentationItem } from "./types";
import type { MediaCategoryTag, MediaIndexTag, SongIndexTag, WorshipMood, WorshipTempo } from "./bgIndexTypes";

const THEME_RULES: [string, string[]][] = [
  ["christmas", ["natal", "christmas", "palungan", "betlehem", "bethlehem", "bintang timur", "malam kudus", "silent night", "immanuel", "emanuel", "gembala", "manger", "noel", "advent", "xmas"]],
  ["easter", ["paskah", "easter", "bangkit", "kubur kosong", "empty tomb", "kebangkitan", "risen", "resurrection", "jumat agung", "maut dikalahkan"]],
  ["cross", ["salib", "cross", "golgota", "kalvari", "calvary", "darah", "blood", "mahkota duri", "tercurah"]],
  ["fire", ["api", "fire", "roh kudus", "holy spirit", "urapan", "anoint", "pencurahan", "pentecost", "menyala", "flame"]],
  ["water", ["sungai", "river", "air hidup", "laut", "ocean", "gelombang", "rusa", "hujan", "rain", "water"]],
  ["sky", ["langit", "sky", "awan", "cloud", "angkasa", "rajawali", "eagle", "heaven", "surga"]],
  ["light", ["terang", "light", "cahaya", "fajar", "dawn", "kemuliaan", "glory", "bersinar", "shine", "rays"]],
  ["nature", ["gunung", "mountain", "bukit", "lembah", "ciptaan", "creation", "semesta", "bintang", "star"]],
  ["prayer", ["doa", "prayer", "hadirat", "presence", "bersujud", "hening", "serahkan", "surrender", "pulihkan", "hatiku", "kudus", "holy"]],
  ["thanksgiving", ["syukur", "thank", "sorak", "rejoice", "menari", "dance", "tepuk tangan", "haleluya", "hallelujah", "sukacita", "joy"]],
];

const FAST_WORDS = ["sorak", "menari", "tepuk tangan", "bersorak", "rejoice", "dance", "celebrate", "praise", "haleluya", "fast", "upbeat", "energy", "cepat"];
const SLOW_WORDS = ["hening", "bersujud", "hadirat", "salib", "darah", "serahkan", "pulihkan", "rindu", "tenang", "surrender", "holy", "silent", "slow", "calm", "ambient"];

export function inferMediaTagHeuristic(asset: MediaAsset, now = Date.now()): MediaIndexTag {
  const lower = `${asset.name} ${asset.collections.join(" ")}`.toLowerCase();
  let category: MediaCategoryTag = "motionBg";
  if (/karaoke|lirik|lyric|sing along|sing-along|minus one|minusone|instrumental|vocal guide|teks lagu/.test(lower)) {
    category = "karaoke";
  } else if (/countdown|timer|hitam mundur|hitung mundur|pre-service/.test(lower)) {
    category = "countdown";
  } else if (/khotbah|sermon|renungan|kesaksian|announcement|pengumuman|iklan/.test(lower)) {
    category = "sermonClip";
  }
  const themes = THEME_RULES.filter(([, kws]) => kws.some((k) => lower.includes(k))).map(([t]) => t).slice(0, 3);
  if (!themes.length) themes.push(/partic|sparkle|glitter|dust|bokeh/.test(lower) ? "particles" : "abstract");
  const tempo: WorshipTempo = FAST_WORDS.some((k) => lower.includes(k)) ? "fast" : SLOW_WORDS.some((k) => lower.includes(k)) ? "slow" : "medium";
  const mood: WorshipMood = themes.includes("christmas") || themes.includes("easter")
    ? "celebration"
    : themes.includes("cross") ? "solemn" : tempo === "fast" ? "praise" : "worship";
  const palette = themes.includes("christmas") || themes.includes("fire") ? "warm_gold"
    : themes.includes("cross") ? "crimson"
    : themes.includes("water") || themes.includes("sky") ? "deep_blue" : "neutral_dark";
  return { category, mood, tempo, themes, palette, brightness: "dark", indexedAtMs: now, source: "heuristic" };
}

export function inferSongTagHeuristic(item: PresentationItem, now = Date.now()): SongIndexTag {
  const text = `${item.title} ${item.author} ${item.slides.map((s) => s.lines).join(" ")}`.toLowerCase();
  const cols = item.collections.map((c) => c.toLowerCase());
  const themes = THEME_RULES.filter(([, kws]) => kws.some((k) => text.includes(k))).map(([t]) => t).slice(0, 3);
  const seasonal = themes.includes("christmas") || cols.some((c) => c.includes("natal")) ? "christmas"
    : themes.includes("easter") || themes.includes("cross") || cols.some((c) => c.includes("paskah")) ? "easter" : null;
  let fast = FAST_WORDS.filter((k) => text.includes(k)).length;
  let slow = SLOW_WORDS.filter((k) => text.includes(k)).length;
  if (cols.some((c) => c.includes("praise"))) fast += 2;
  if (cols.some((c) => c.includes("worship"))) slow += 2;
  const tempo: WorshipTempo = fast > slow ? "fast" : slow > 0 ? "slow" : "medium";
  const mood: WorshipMood = seasonal === "christmas" ? "celebration"
    : themes.includes("cross") ? "solemn" : tempo === "fast" ? "praise" : "worship";
  const palette = themes.includes("christmas") || themes.includes("fire") ? "warm_gold"
    : themes.includes("cross") ? "crimson"
    : themes.includes("water") || themes.includes("sky") ? "deep_blue" : "dark_purple";
  return { mood, tempo, themes, palette, seasonal, indexedAtMs: now, source: "heuristic" };
}
