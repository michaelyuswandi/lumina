import type { SlideTransitionType } from "./types";

export type LineFrameMode = "none" | "sideRules" | "underline";

export interface MotionChar {
  ch: string;
  delayMs: number;
}

export interface EchoChar {
  ch: string;
  delayMs: number;
  durMs: number;
}

export interface MotionWord {
  text: string;
  delayMs: number;
  chars: MotionChar[];
}

export interface MotionLine {
  text: string;
  isEmphasis: boolean;
  frameMode: LineFrameMode;
  words: MotionWord[];
}

export function isKineticLyricTx(tx: SlideTransitionType | undefined): boolean {
  return (
    tx === "autoSection" ||
    tx === "letterCascade" ||
    tx === "kineticSplit" ||
    tx === "chorusEcho" ||
    tx === "accentFrame" ||
    tx === "wordRise" ||
    tx === "wordBlur" ||
    tx === "softTypewriter"
  );
}

/**
 * Resolves `autoSection` into a section-appropriate kinetic preset:
 * - Short single-line Chorus / Reff (`GLORIA`) -> `chorusEcho` (5-layer echo stack)
 * - Multi-line Chorus / Verse -> `kineticSplit` (editorial light + bold italic)
 * - Pre-Chorus / PC -> `accentFrame` (ruled framing + bold italic emphasis)
 * - Bridge / B -> `letterCascade` (cinematic staggered letters)
 */
export function resolveEffectiveKineticTx(
  tx: SlideTransitionType,
  slideLabel = "",
  groupLabel = "",
  text = "",
): SlideTransitionType {
  if (tx !== "autoSection") return tx;
  const tag = `${groupLabel} ${slideLabel}`.trim().toLowerCase();
  const nonEmpty = text.split("\n").map((l) => l.trim()).filter(Boolean);
  const isShortSingleLine = nonEmpty.length <= 1 && (nonEmpty[0]?.length ?? 0) <= 18;
  if (/\b(pre[\s-]?chorus|pc\d*)\b/.test(tag)) return "accentFrame";
  if (/\b(chorus|reff|ref|c\d*|gloria)\b/.test(tag)) {
    return isShortSingleLine ? "chorusEcho" : "kineticSplit";
  }
  if (/\b(bridge|br|b\d*)\b/.test(tag)) return "letterCascade";
  return "kineticSplit";
}

export function kineticBadgeLabel(
  tx: SlideTransitionType | undefined,
  slideLabel = "",
  groupLabel = "",
  text = "",
): string | null {
  if (!tx || !isKineticLyricTx(tx)) return null;
  const eff = resolveEffectiveKineticTx(tx, slideLabel, groupLabel, text);
  if (eff === "chorusEcho") return "ECHO";
  if (eff === "accentFrame") return "FRAME";
  if (eff === "letterCascade") return "CASC";
  if (eff === "wordRise" || eff === "wordBlur") return "WORD";
  if (eff === "softTypewriter") return "TYPE";
  return "SPLIT";
}

function hash01(seed: number): number {
  const x = Math.sin(seed * 12.9898 + 78.233) * 43758.5453;
  return x - Math.floor(x);
}

function parseLineFrame(raw: string): { clean: string; explicitMode: LineFrameMode } {
  const trimmed = raw.trim();
  const sideMatch = trimmed.match(/^(?:—|--)\s*(.+?)\s*(?:—|--)$/);
  if (sideMatch) {
    return { clean: sideMatch[1].trim(), explicitMode: "sideRules" };
  }
  const underMatch = trimmed.match(/^_(.+?)_$/);
  if (underMatch && !underMatch[1].includes("_")) {
    return { clean: underMatch[1].trim(), explicitMode: "underline" };
  }
  return { clean: raw, explicitMode: "none" };
}

export function buildEchoChars(text: string, layerOffset = 0): EchoChar[] {
  return Array.from(text).map((ch, idx) => {
    const seed = idx * 17.3 + layerOffset * 41.7;
    return {
      ch: ch === " " ? "\u00A0" : ch,
      delayMs: Math.round(hash01(seed) * 1900),
      durMs: Math.round(1800 + hash01(seed + 9.1) * 1400),
    };
  });
}

export function buildMotionLines(
  lines: string[],
  tx: SlideTransitionType,
  durationMs = 640,
  baseDelayMs = 0,
): MotionLine[] {
  const scale = Math.min(1.85, Math.max(0.45, durationMs / 520));
  const parsed = lines.map(parseLineFrame);
  const hasExplicitFrame = parsed.some((p) => p.explicitMode !== "none");
  let wordIdx = 0;

  return parsed.map(({ clean, explicitMode }, lineIdx) => {
    const isEmphasis =
      (tx === "kineticSplit" || tx === "accentFrame") &&
      lines.length >= 2 &&
      lineIdx === lines.length - 1;

    let frameMode: LineFrameMode = explicitMode;
    if (frameMode === "none" && !hasExplicitFrame && tx === "accentFrame") {
      frameMode = lines.length >= 2 ? (lineIdx === 0 ? "sideRules" : "none") : "underline";
    }

    let lineCharIdx = 0;
    const rawWords = clean.split(/(\s+)/).filter((w) => w.length > 0);
    const words: MotionWord[] = rawWords.map((w) => {
      const isSpace = /^\s+$/.test(w);
      const wDelay = isSpace ? 0 : Math.round(baseDelayMs + wordIdx * 85 * scale);
      if (!isSpace) wordIdx++;

      const chars: MotionChar[] = Array.from(w).map((ch) => {
        const idx = lineCharIdx++;
        if (ch === " ") return { ch: "\u00A0", delayMs: 0 };
        if (tx === "softTypewriter") {
          return { ch, delayMs: Math.round(baseDelayMs + (lineIdx * 180 + idx * 28) * scale) };
        }
        const seq = idx * 34;
        const organic = hash01(idx * 1.7 + lineIdx * 31) * (tx === "letterCascade" ? 320 : 125);
        return { ch, delayMs: Math.round(baseDelayMs + (lineIdx * 210 + seq + organic) * scale) };
      });
      return { text: w, delayMs: wDelay, chars };
    });

    return { text: clean, isEmphasis, frameMode, words };
  });
}
