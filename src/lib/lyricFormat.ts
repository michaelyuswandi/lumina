import type { Slide, SongStyleOverride } from "./types";

const SECTION_LINE_RE =
  /^(\[[^\]]{1,26}\]|(?:verse|bait|chorus|reff|bridge|pre-chorus|pre chorus|tag|intro|outro|ending)(?:\s+\d+)?:?)$/i;

/** Strip section header tags like [Verse 1] or Chorus: so tags never render on screen. */
export function stripSectionTag(raw: string): string {
  const lines = raw.replace(/\r\n/g, "\n").split("\n");
  if (lines.length > 0 && SECTION_LINE_RE.test(lines[0].trim())) {
    lines.shift();
  }
  return lines.join("\n").trim();
}

export function extractTagLabel(line: string): string | null {
  const trimmed = line.trim();
  if (!SECTION_LINE_RE.test(trimmed)) return null;
  const inner = trimmed.replace(/^\[|\]$/g, "").replace(/:$/, "").trim().toLowerCase();
  if (inner.startsWith("verse") || inner.startsWith("bait")) {
    return `V${inner.split(/\s+/)[1] || "1"}`;
  }
  if (inner.startsWith("pre-chorus") || inner.startsWith("pre chorus")) return "PC";
  if (inner.startsWith("chorus") || inner.startsWith("reff")) return "C";
  if (inner.startsWith("bridge")) return "B";
  if (inner.startsWith("tag")) return "T";
  return inner.slice(0, 8).toUpperCase();
}

export function parseRawToSlidesClient(raw: string): Slide[] {
  const blocks = raw.replace(/\r\n/g, "\n").split(/\n\s*\n/).map((b) => b.trim()).filter(Boolean);
  const slides: Slide[] = [];
  let pending: string | null = null;
  let activeBase: string | null = null;
  let activePart = 0;
  for (const block of blocks) {
    const lines = block.split("\n");
    const tag = extractTagLabel(lines[0] ?? "");
    if (tag) {
      const body = lines.slice(1).join("\n").trim();
      if (!body) {
        pending = tag;
        continue;
      }
      const idx = slides.length + 1;
      activeBase = tag;
      activePart = 1;
      slides.push({ id: `s-${idx}`, label: tag, lines: body, backgroundMediaId: null, styleOverride: null });
      pending = null;
    } else {
      const idx = slides.length + 1;
      let label: string;
      if (pending) {
        label = pending;
        activeBase = pending;
        activePart = 1;
      } else if (activeBase) {
        activePart += 1;
        label = `${activeBase}(${activePart})`;
      } else {
        label = `S${idx}`;
      }
      slides.push({
        id: `s-${idx}`,
        label,
        lines: block,
        backgroundMediaId: null,
        styleOverride: null,
      });
      pending = null;
    }
  }
  return slides.length > 0
    ? slides
    : [{ id: "s-1", label: "S1", lines: "", backgroundMediaId: null, styleOverride: null }];
}

export function autoSplitLyrics(raw: string, linesPerSlide: number): string {
  const blocks = raw.replace(/\r\n/g, "\n").split(/\n\s*\n/);
  const result: string[] = [];
  for (const block of blocks) {
    const lines = block.split("\n").map((l) => l.trim()).filter(Boolean);
    if (lines.length === 0) continue;
    const tag = SECTION_LINE_RE.test(lines[0]) ? lines.shift() ?? null : null;
    if (lines.length === 0) {
      if (tag) result.push(tag);
      continue;
    }
    for (let i = 0; i < lines.length; i += linesPerSlide) {
      const chunk = lines.slice(i, i + linesPerSlide);
      result.push(i === 0 && tag ? `${tag}\n${chunk.join("\n")}` : chunk.join("\n"));
    }
  }
  return result.join("\n\n");
}

export function cleanStyleOverride(o: SongStyleOverride): SongStyleOverride | null {
  return Object.values(o).some((v) => v !== null && v !== undefined) ? o : null;
}

export function mergeSimpleLyricsWithSlideMeta(raw: string, previous: Slide[]): Slide[] {
  return parseRawToSlidesClient(raw).map((s, idx) => {
    const prev = previous[idx];
    return prev ? { ...prev, ...s, backgroundMediaId: prev.backgroundMediaId, styleOverride: prev.styleOverride } : s;
  });
}

export function slideIndexAtCursor(raw: string, cursorPos: number): { index: number; text: string } {
  const parsed = parseRawToSlidesClient(raw);
  const before = raw.replace(/\r\n/g, "\n").slice(0, Math.max(0, cursorPos));
  const sepMatches = before.match(/\n\s*\n/g);
  const rawIdx = sepMatches ? sepMatches.length : 0;
  const idx = Math.min(parsed.length - 1, rawIdx);
  return { index: idx, text: parsed[idx]?.lines ?? "" };
}
