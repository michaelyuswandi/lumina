export const SUBTITLE_FONT_CSS = '-apple-system, BlinkMacSystemFont, "Inter", "Segoe UI", Roboto, sans-serif';

export function resolveObsTypography(
  cleanSub: boolean,
  scale: number,
  shadowPx: number,
  resolved: { fontCss: string; fontWeight: number; textColor: string; uppercase: boolean; fontSizePx: number },
  targetHeight: 720 | 1080,
) {
  if (cleanSub) {
    const basePx = targetHeight === 1080
      ? Math.round(Math.min(108, Math.max(36, 68 * scale)))
      : Math.round(Math.min(72, Math.max(24, 46 * scale)));
    return {
      fontCss: SUBTITLE_FONT_CSS,
      fontWeight: 600,
      textColor: "#f8fafc",
      uppercase: false,
      baseFontPx: basePx,
      textShadow: `0 2px ${Math.max(4, shadowPx * 2)}px rgba(0, 0, 0, 0.92), 0 1px 2px rgba(0, 0, 0, 0.96)`,
    };
  }
  const basePx = targetHeight === 1080
    ? Math.round(Math.min(108, Math.max(36, resolved.fontSizePx * 1.12 * scale)))
    : Math.round(Math.min(72, Math.max(24, resolved.fontSizePx * 0.75 * scale)));
  return {
    fontCss: resolved.fontCss,
    fontWeight: resolved.fontWeight,
    textColor: resolved.textColor || "#ffffff",
    uppercase: resolved.uppercase,
    baseFontPx: basePx,
    textShadow: `0 3px ${Math.max(4, shadowPx * 4)}px rgba(0, 0, 0, 0.96), 0 1px 4px rgba(0, 0, 0, 0.98)`,
  };
}

/**
 * Formats multi-line lyrics for compact 2-line lower-third presentation.
 * When enabled and text has 3+ lines, pairs consecutive short lines with " • "
 * so a 4-line projector slide renders cleanly as 2 sleek lines in OBS / NDI.
 */
export function formatLowerThirdText(text: string, compact: boolean): string {
  const trimmed = text.trim();
  if (!compact || !trimmed) return trimmed;
  const lines = trimmed
    .split("\n")
    .map((l) => l.trim())
    .filter(Boolean);
  if (lines.length <= 2) return lines.join("\n");

  // Preserve trailing scripture citation line ("— Yohanes 3:16 (TB)") on its own if present
  let footer: string | null = null;
  if (lines.length >= 2 && lines[lines.length - 1].startsWith("—")) {
    footer = lines.pop() ?? null;
  }

  const out: string[] = [];
  for (let i = 0; i < lines.length; i += 2) {
    const a = lines[i];
    const b = lines[i + 1];
    out.push(b ? `${a}  •  ${b}` : a);
  }
  if (footer) out.push(footer);
  return out.join("\n");
}

export function wrapCanvasLines(ctx: CanvasRenderingContext2D, text: string, maxW: number): string[] {
  const out: string[] = [];
  for (const para of text.split("\n")) {
    const words = para.trim().split(/\s+/).filter(Boolean);
    if (words.length === 0) {
      out.push("");
      continue;
    }
    let line = words[0];
    for (let i = 1; i < words.length; i++) {
      const next = `${line} ${words[i]}`;
      if (ctx.measureText(next).width <= maxW) line = next;
      else {
        out.push(line);
        line = words[i];
      }
    }
    out.push(line);
  }
  return out;
}

export interface CanvasFitResult {
  fontPx: number;
  lines: string[];
  lineH: number;
  refH: number;
  totalH: number;
}

export function fitCanvasLowerThird(
  ctx: CanvasRenderingContext2D,
  text: string,
  opts: {
    baseFontPx: number;
    minFontPx: number;
    fontWeight: number | string;
    fontCss: string;
    maxWidthPx: number;
    maxHeightPx: number;
    barPadY: number;
    hasRef: boolean;
    autoFit: boolean;
  },
): CanvasFitResult {
  const measureAt = (fontPx: number): CanvasFitResult => {
    ctx.font = `${opts.fontWeight} ${fontPx}px ${opts.fontCss}`;
    const lines = wrapCanvasLines(ctx, text, opts.maxWidthPx);
    const lineH = Math.round(fontPx * 1.24);
    const refH = opts.hasRef ? Math.round(fontPx * 0.65) : 0;
    const totalH = lines.length * lineH + refH + opts.barPadY * 2;
    return { fontPx, lines, lineH, refH, totalH };
  };

  let best = measureAt(opts.baseFontPx);
  if (!opts.autoFit || best.totalH <= opts.maxHeightPx) return best;

  let lo = opts.minFontPx;
  let hi = opts.baseFontPx;
  best = measureAt(lo);
  while (lo <= hi) {
    const mid = Math.floor((lo + hi) / 2);
    const cur = measureAt(mid);
    if (cur.totalH <= opts.maxHeightPx) {
      best = cur;
      lo = mid + 1;
    } else {
      hi = mid - 1;
    }
  }
  return best;
}

/**
 * Binary-searches font size on an inner lower-third element so text fits
 * inside a locked-height OBS lower-third bar without resizing the box.
 */
export function fitDomLowerThirdFont(
  el: HTMLElement,
  basePx: number,
  minPx: number,
  maxInnerH: number,
): number {
  const fits = (px: number): boolean => {
    el.style.fontSize = `${px}px`;
    return el.scrollHeight <= maxInnerH && el.scrollWidth <= el.clientWidth + 1;
  };
  if (fits(basePx)) return basePx;
  let lo = minPx;
  let hi = basePx - 1;
  let best = minPx;
  while (lo <= hi) {
    const mid = Math.floor((lo + hi) / 2);
    if (fits(mid)) {
      best = mid;
      lo = mid + 1;
    } else {
      hi = mid - 1;
    }
  }
  el.style.fontSize = `${best}px`;
  return best;
}
