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
