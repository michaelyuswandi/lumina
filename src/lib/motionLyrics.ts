import type { SlideTransitionType } from "./types";

export interface MotionChar {
  ch: string;
  delayMs: number;
}

export interface MotionWord {
  text: string;
  delayMs: number;
  chars: MotionChar[];
}

export interface MotionLine {
  text: string;
  isEmphasis: boolean;
  words: MotionWord[];
}

export function isKineticLyricTx(tx: SlideTransitionType | undefined): boolean {
  return tx === "letterCascade" || tx === "kineticSplit" || tx === "chorusEcho" || tx === "accentFrame";
}

function hash01(seed: number): number {
  const x = Math.sin(seed * 12.9898 + 78.233) * 43758.5453;
  return x - Math.floor(x);
}

export function buildMotionLines(
  lines: string[],
  tx: SlideTransitionType,
  durationMs = 380,
): MotionLine[] {
  const scale = Math.min(1.6, Math.max(0.5, durationMs / 380));
  let wordIdx = 0;
  let charIdx = 0;

  return lines.map((lineText, lineIdx) => {
    const isEmphasis =
      (tx === "kineticSplit" || tx === "accentFrame") &&
      lines.length >= 2 &&
      lineIdx === lines.length - 1;

    const rawWords = lineText.split(/(\s+)/).filter((w) => w.length > 0);
    const words: MotionWord[] = rawWords.map((w) => {
      const isSpace = /^\s+$/.test(w);
      const wDelay = isSpace ? 0 : Math.round(wordIdx * 55 * scale);
      if (!isSpace) wordIdx++;

      const chars: MotionChar[] = Array.from(w).map((ch) => {
        const idx = charIdx++;
        if (ch === " ") return { ch: "\u00A0", delayMs: 0 };
        const jitter = tx === "letterCascade" ? hash01(idx + lineIdx * 31) * 240 : idx * 22;
        return { ch, delayMs: Math.round((lineIdx * 80 + jitter) * scale) };
      });
      return { text: w, delayMs: wDelay, chars };
    });

    return { text: lineText, isEmphasis, words };
  });
}
