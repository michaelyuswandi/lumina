import { aiConfigApi, loadAiConfigCache } from "./aiConfig";
import { aiVisionCompletion, saveMediaIndexTags, saveSongIndexTags } from "./bgIndexApi";
import { inferMediaTagHeuristic, inferSongTagHeuristic } from "./bgIndexHeuristics";
import {
  CONTROLLED_MOODS,
  CONTROLLED_PALETTES,
  CONTROLLED_THEMES,
  type MediaCategoryTag,
  type MediaIndexTag,
  type SongIndexTag,
  type WorshipMood,
  type WorshipTempo,
} from "./bgIndexTypes";
import type { MediaAsset, PresentationItem, ProjectionSnapshot } from "./types";
import { buildVideoContactSheet } from "./videoContactSheet";

const VIDEO_BATCH = 12;
const SONG_BATCH = 30;
const THEMES_SET = new Set<string>(CONTROLLED_THEMES);

function extractJsonArray(raw: string): any[] {
  const cleaned = raw.trim().replace(/^```(?:json)?\s*/i, "").replace(/```$/i, "").trim();
  const s = cleaned.indexOf("[");
  const e = cleaned.lastIndexOf("]");
  if (s >= 0 && e > s) return JSON.parse(cleaned.slice(s, e + 1));
  return JSON.parse(cleaned);
}

const normMood = (v: unknown, fb: WorshipMood): WorshipMood =>
  CONTROLLED_MOODS.includes(v as WorshipMood) ? (v as WorshipMood) : fb;

const normTempo = (v: unknown, fb: WorshipTempo): WorshipTempo =>
  v === "slow" || v === "medium" || v === "fast" ? v : fb;

const normThemes = (v: unknown, fb: string[]): string[] => {
  if (!Array.isArray(v)) return fb;
  const list = v.map((x) => String(x).toLowerCase()).filter((x) => THEMES_SET.has(x)).slice(0, 3);
  return list.length ? list : fb;
};

const normPalette = (v: unknown, fb: string): string =>
  CONTROLLED_PALETTES.includes(String(v) as any) ? String(v) : fb;

const normCat = (v: unknown, fb: MediaCategoryTag): MediaCategoryTag =>
  v === "motionBg" || v === "karaoke" || v === "sermonClip" || v === "countdown" ? v : fb;

export async function runBatchVideoIndex(
  assets: MediaAsset[],
  mode: "ai" | "heuristic",
  onProgress: (done: number, total: number, note: string) => void,
): Promise<{ snap: ProjectionSnapshot; indexed: number; usedAi: boolean }> {
  const now = Date.now();
  const total = assets.length;
  let usedAi = false;
  const cfg = mode === "ai" ? await aiConfigApi.getConfig().catch(() => loadAiConfigCache()) : loadAiConfigCache();
  const allEntries: [string, MediaIndexTag][] = [];

  for (let i = 0; i < assets.length; i += VIDEO_BATCH) {
    const batch = assets.slice(i, i + VIDEO_BATCH);
    onProgress(i, total, `Memproses video ${i + 1}-${i + batch.length} dari ${total}...`);
    if (mode === "heuristic") {
      batch.forEach((a) => allEntries.push([a.id, inferMediaTagHeuristic(a, now)]));
      continue;
    }
    try {
      const sheet = await buildVideoContactSheet(batch);
      const list = batch.map((a, idx) => `#${idx + 1}: ${a.name}`).join("\n");
      const sys = `Classify church presentation videos into JSON array only. Keys per item: idx (1-based), category ("motionBg"|"karaoke"|"sermonClip"|"countdown"), mood ("worship"|"praise"|"solemn"|"celebration"), tempo ("slow"|"medium"|"fast"), themes (max 3 from: ${CONTROLLED_THEMES.join(",")}), palette (one of: ${CONTROLLED_PALETTES.join(",")}), brightness ("dark"|"medium"|"bright"). IMPORTANT: Any video showing lyrics text, vocal guide, or karaoke title MUST be "karaoke".`;
      const raw = await aiVisionCompletion({
        baseUrl: cfg.baseUrl, apiKey: cfg.apiKey, model: cfg.model,
        systemPrompt: sys, userPrompt: `Analyze contact sheet tiles #1..#${batch.length}:\n${list}`,
        imageDataUrls: sheet ? [sheet] : null,
      });
      const parsed = extractJsonArray(raw);
      usedAi = true;
      batch.forEach((a, idx) => {
        const fb = inferMediaTagHeuristic(a, now);
        const row = parsed.find((r: any) => Number(r?.idx) === idx + 1) ?? parsed[idx] ?? {};
        allEntries.push([a.id, {
          category: normCat(row.category, fb.category),
          mood: normMood(row.mood, fb.mood),
          tempo: normTempo(row.tempo, fb.tempo),
          themes: normThemes(row.themes, fb.themes),
          palette: normPalette(row.palette, fb.palette),
          brightness: row.brightness === "bright" || row.brightness === "medium" ? row.brightness : fb.brightness,
          indexedAtMs: now,
          source: "ai",
        }]);
      });
    } catch {
      batch.forEach((a) => allEntries.push([a.id, inferMediaTagHeuristic(a, now)]));
    }
  }
  const snap = await saveMediaIndexTags(allEntries, true);
  onProgress(total, total, `Selesai: ${allEntries.length} video ter-index.`);
  return { snap, indexed: allEntries.length, usedAi };
}

export async function runBatchSongIndex(
  songs: PresentationItem[],
  mode: "ai" | "heuristic",
  onProgress: (done: number, total: number, note: string) => void,
): Promise<{ snap: ProjectionSnapshot; indexed: number; usedAi: boolean }> {
  const now = Date.now();
  const total = songs.length;
  let usedAi = false;
  const cfg = mode === "ai" ? await aiConfigApi.getConfig().catch(() => loadAiConfigCache()) : loadAiConfigCache();
  const allEntries: [string, SongIndexTag][] = [];

  for (let i = 0; i < songs.length; i += SONG_BATCH) {
    const batch = songs.slice(i, i + SONG_BATCH);
    onProgress(i, total, `Mengindex lagu ${i + 1}-${i + batch.length} dari ${total}...`);
    if (mode === "heuristic") {
      batch.forEach((s) => allEntries.push([s.id, inferSongTagHeuristic(s, now)]));
      continue;
    }
    try {
      const compact = batch.map((s, idx) => ({
        idx: idx + 1,
        title: s.title,
        snippet: s.slides.slice(0, 3).map((sl) => sl.lines).join(" / ").replace(/\s+/g, " ").slice(0, 220),
      }));
      const sys = `Tag Indonesian & English worship songs into JSON array only. Keys per item: idx (1-based), mood ("worship"|"praise"|"solemn"|"celebration"), tempo ("slow"|"medium"|"fast"), themes (max 3 from: ${CONTROLLED_THEMES.join(",")}), palette (one of: ${CONTROLLED_PALETTES.join(",")}), seasonal ("christmas"|"easter"|null).`;
      const raw = await aiVisionCompletion({
        baseUrl: cfg.baseUrl, apiKey: cfg.apiKey, model: cfg.model,
        systemPrompt: sys, userPrompt: JSON.stringify(compact), imageDataUrls: null,
      });
      const parsed = extractJsonArray(raw);
      usedAi = true;
      batch.forEach((s, idx) => {
        const fb = inferSongTagHeuristic(s, now);
        const row = parsed.find((r: any) => Number(r?.idx) === idx + 1) ?? parsed[idx] ?? {};
        const seasonal = row.seasonal === "christmas" || row.seasonal === "easter" ? row.seasonal : fb.seasonal ?? null;
        allEntries.push([s.id, {
          mood: normMood(row.mood, fb.mood),
          tempo: normTempo(row.tempo, fb.tempo),
          themes: normThemes(row.themes, fb.themes),
          palette: normPalette(row.palette, fb.palette),
          seasonal, indexedAtMs: now, source: "ai",
        }]);
      });
    } catch {
      batch.forEach((s) => allEntries.push([s.id, inferSongTagHeuristic(s, now)]));
    }
  }
  const snap = await saveSongIndexTags(allEntries, true);
  onProgress(total, total, `Selesai: ${allEntries.length} lagu ter-index.`);
  return { snap, indexed: allEntries.length, usedAi };
}
