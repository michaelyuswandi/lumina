import type { Slide } from "./types";

export interface SmartPasteOptions {
  linesPerSlide?: number;
  maxCharsPerLine?: number;
  stripChords?: boolean;
}

export interface SmartPasteResult {
  title: string;
  author: string;
  slides: Slide[];
  rawLyrics: string;
}

const SECTION_RE =
  /^(?:\[?\s*((?:verse|bait|chorus|reff|refrain|pre-?chorus|bridge|intro|outro|ending|tag|interlude|coda|solo)(?:\s+\d+)?(?:\s*\(\s*\d+x\s*\))?)\s*\]?:?)$/i;

const NUMBERED_STANZA_RE = /^(\d+)[.)]\s*(.*)$/;
const TITLE_META_RE = /^(?:title|judul)\s*[:\-]\s*(.+)$/i;
const AUTHOR_META_RE = /^(?:artist|author|by|pencipta|penyanyi)\s*[:\-]\s*(.+)$/i;
const CHORD_TOKEN_RE = /^[A-G](?:#|b)?(?:m|maj|min|dim|aug|sus|add)?\d*(?:\/[A-G](?:#|b)?)?$/;
const INLINE_CHORD_RE = /\[[A-G](?:#|b)?(?:m|maj|min|dim|aug|sus|add)?\d*(?:\/[A-G](?:#|b)?)?\]/g;

function isChordOnlyLine(line: string): boolean {
  const tokens = line
    .trim()
    .replace(/[|]+/g, " ")
    .split(/\s+/)
    .filter((t) => t && t !== "-");
  if (tokens.length === 0) return false;
  return tokens.every((t) => CHORD_TOKEN_RE.test(t.replace(/[()]/g, "")));
}

function normalizeSectionLabel(raw: string): string {
  const clean = raw.replace(/[\[\]:]/g, "").trim();
  return clean.replace(/\b\w/g, (c) => c.toUpperCase());
}

function wrapLongLine(line: string, maxChars: number): string[] {
  if (line.length <= maxChars) return [line];
  const words = line.split(/\s+/);
  const out: string[] = [];
  let current = "";
  for (const word of words) {
    if (!current) {
      current = word;
    } else if (current.length + 1 + word.length <= maxChars) {
      current += " " + word;
    } else {
      out.push(current);
      current = word;
    }
  }
  if (current) out.push(current);
  return out;
}

function makeSlide(label: string, lines: string[], groupLabel: string | null): Slide {
  return {
    id: crypto.randomUUID(),
    label,
    lines: lines.join("\n"),
    backgroundMediaId: null,
    styleOverride: null,
    groupLabel,
  };
}

/**
 * Rule-based lyric parser for copy-pasted lyrics from the web.
 * Cleans noise, detects section headers, wraps long lines, and splits into N-line slides.
 */
export function parseSmartPaste(rawText: string, options: SmartPasteOptions = {}): SmartPasteResult {
  const linesPerSlide = Math.max(1, Math.min(8, options.linesPerSlide ?? 2));
  const maxCharsPerLine = options.maxCharsPerLine ?? 56;
  const stripChords = options.stripChords ?? true;

  const cleaned = rawText.replace(/[\u200B-\u200D\uFEFF]/g, "").replace(/\u00A0/g, " ");
  const rawLines = cleaned.replace(/\r\n?/g, "\n").split("\n");
  let title = "";
  let author = "";

  interface Section {
    name: string;
    lines: string[];
  }

  const sections: Section[] = [];
  let current: Section = { name: "Verse 1", lines: [] };
  let verseCounter = 1;

  const pushCurrentIfNonEmpty = () => {
    if (current.lines.length > 0) {
      sections.push(current);
    }
  };

  for (const rawLine of rawLines) {
    let line = rawLine.trim();
    if (!line) {
      if (current.lines.length > 0) {
        pushCurrentIfNonEmpty();
        verseCounter += 1;
        current = { name: `Verse ${verseCounter}`, lines: [] };
      }
      continue;
    }

    const titleMatch = line.match(TITLE_META_RE);
    if (titleMatch && !title) {
      title = titleMatch[1].trim();
      continue;
    }
    const authorMatch = line.match(AUTHOR_META_RE);
    if (authorMatch && !author) {
      author = authorMatch[1].trim();
      continue;
    }

    const secMatch = line.match(SECTION_RE);
    if (secMatch) {
      pushCurrentIfNonEmpty();
      const label = normalizeSectionLabel(secMatch[1]);
      const vNum = label.match(/^(?:Verse|Bait)\s+(\d+)/i);
      if (vNum) verseCounter = Math.max(verseCounter, Number(vNum[1]));
      current = { name: label, lines: [] };
      continue;
    }

    const numMatch = line.match(NUMBERED_STANZA_RE);
    if (numMatch && (current.lines.length === 0 || !numMatch[2])) {
      pushCurrentIfNonEmpty();
      const num = Number(numMatch[1]);
      verseCounter = Math.max(verseCounter, num);
      current = { name: `Verse ${num}`, lines: [] };
      line = numMatch[2].trim();
      if (!line) continue;
    }

    if (stripChords) {
      if (isChordOnlyLine(line)) continue;
      line = line.replace(INLINE_CHORD_RE, "").replace(/\s{2,}/g, " ").trim();
      if (!line) continue;
    }

    const wrapped = wrapLongLine(line, maxCharsPerLine);
    current.lines.push(...wrapped);
  }
  pushCurrentIfNonEmpty();

  const slides: Slide[] = [];
  for (const sec of sections) {
    const totalChunks = Math.ceil(sec.lines.length / linesPerSlide);
    for (let i = 0; i < sec.lines.length; i += linesPerSlide) {
      const chunk = sec.lines.slice(i, i + linesPerSlide);
      const chunkIdx = Math.floor(i / linesPerSlide) + 1;
      const label = totalChunks > 1 ? `${sec.name} (${chunkIdx}/${totalChunks})` : sec.name;
      slides.push(makeSlide(label, chunk, sec.name));
    }
  }

  if (!title && slides.length > 0) {
    const firstLine = slides[0].lines.split("\n")[0]?.trim() ?? "";
    title = firstLine.length > 40 ? firstLine.slice(0, 40).trim() + "…" : firstLine;
  }

  const rawLyrics = slides.map((s) => `[${s.label}]\n${s.lines}`).join("\n\n");
  return { title: title || "Untitled Song", author, slides, rawLyrics };
}
