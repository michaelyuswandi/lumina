import type { SlideElement } from "./types";

export type ResizeHandle = "nw" | "n" | "ne" | "e" | "se" | "s" | "sw" | "w";

export interface RectPct {
  xPct: number;
  yPct: number;
  wPct: number;
  hPct: number;
}

export type AlignMode = "left" | "centerH" | "right" | "top" | "centerV" | "bottom";
export type DistributeMode = "horizontal" | "vertical";

const r1 = (n: number) => Math.round(n * 10) / 10;

export function elementHeightPct(el: SlideElement): number {
  return el.kind === "shape" && el.shapeKind === "line" ? Math.max(1.5, el.hPct) : el.hPct;
}

export function computeResizedRect(
  orig: RectPct,
  handle: ResizeHandle,
  dxPct: number,
  dyPct: number,
  keepAspect: boolean,
  fromCenter: boolean,
): RectPct {
  let { xPct: x, yPct: y, wPct: w, hPct: h } = orig;
  const minW = 2;
  const minH = 2;
  const aspect = orig.hPct > 0 ? orig.wPct / orig.hPct : 1;

  const mult = fromCenter ? 2 : 1;
  let nw = w;
  let nh = h;
  let nx = x;
  let ny = y;

  if (handle.includes("e")) nw = Math.max(minW, w + dxPct * mult);
  if (handle.includes("w")) nw = Math.max(minW, w - dxPct * mult);
  if (handle.includes("s")) nh = Math.max(minH, h + dyPct * mult);
  if (handle.includes("n")) nh = Math.max(minH, h - dyPct * mult);

  if (keepAspect && (handle === "nw" || handle === "ne" || handle === "se" || handle === "sw")) {
    if (Math.abs(nw - w) / Math.max(1, w) >= Math.abs(nh - h) / Math.max(1, h)) {
      nh = Math.max(minH, nw / aspect);
    } else {
      nw = Math.max(minW, nh * aspect);
    }
  }

  if (fromCenter) {
    nx = x + (w - nw) / 2;
    ny = y + (h - nh) / 2;
  } else {
    if (handle.includes("w")) nx = x + (w - nw);
    if (handle.includes("n")) ny = y + (h - nh);
  }

  return {
    xPct: r1(Math.max(-20, Math.min(98, nx))),
    yPct: r1(Math.max(-20, Math.min(98, ny))),
    wPct: r1(Math.min(120, nw)),
    hPct: r1(Math.min(120, nh)),
  };
}

export function computeSnappedMove(
  orig: RectPct,
  dxPct: number,
  dyPct: number,
  others: SlideElement[],
  snapEnabled: boolean,
): { xPct: number; yPct: number; guideX: number | null; guideY: number | null } {
  let nx = Math.max(-15, Math.min(97, orig.xPct + dxPct));
  let ny = Math.max(-15, Math.min(97, orig.yPct + dyPct));
  if (!snapEnabled) return { xPct: r1(nx), yPct: r1(ny), guideX: null, guideY: null };

  const snapX = [50, 5, 10, 90, 95, ...others.flatMap((o) => [o.xPct, o.xPct + o.wPct / 2, o.xPct + o.wPct])];
  const snapY = [50, 5, 10, 90, 95, ...others.flatMap((o) => [o.yPct, o.yPct + o.hPct / 2, o.yPct + o.hPct])];

  let guideX: number | null = null;
  let guideY: number | null = null;

  for (const t of snapX) {
    if (Math.abs(nx + orig.wPct / 2 - t) < 1.2) { nx = t - orig.wPct / 2; guideX = t; break; }
    if (Math.abs(nx - t) < 0.9) { nx = t; guideX = t; break; }
    if (Math.abs(nx + orig.wPct - t) < 0.9) { nx = t - orig.wPct; guideX = t; break; }
  }
  for (const t of snapY) {
    if (Math.abs(ny + orig.hPct / 2 - t) < 1.2) { ny = t - orig.hPct / 2; guideY = t; break; }
    if (Math.abs(ny - t) < 0.9) { ny = t; guideY = t; break; }
    if (Math.abs(ny + orig.hPct - t) < 0.9) { ny = t - orig.hPct; guideY = t; break; }
  }

  return { xPct: r1(nx), yPct: r1(ny), guideX, guideY };
}

export function selectionBounds(elements: SlideElement[]): RectPct | null {
  if (elements.length === 0) return null;
  let minX = Infinity;
  let minY = Infinity;
  let maxX = -Infinity;
  let maxY = -Infinity;
  for (const el of elements) {
    minX = Math.min(minX, el.xPct);
    minY = Math.min(minY, el.yPct);
    maxX = Math.max(maxX, el.xPct + el.wPct);
    maxY = Math.max(maxY, el.yPct + el.hPct);
  }
  return { xPct: minX, yPct: minY, wPct: maxX - minX, hPct: maxY - minY };
}

export function rectsIntersect(a: RectPct, b: RectPct): boolean {
  return a.xPct < b.xPct + b.wPct && a.xPct + a.wPct > b.xPct && a.yPct < b.yPct + b.hPct && a.yPct + a.hPct > b.yPct;
}

export function alignElements(
  all: SlideElement[],
  selectedIds: string[],
  mode: AlignMode,
): SlideElement[] {
  const sel = all.filter((e) => selectedIds.includes(e.id));
  if (sel.length === 0) return all;
  const ref: RectPct =
    sel.length === 1
      ? { xPct: 0, yPct: 0, wPct: 100, hPct: 100 }
      : (selectionBounds(sel) ?? { xPct: 0, yPct: 0, wPct: 100, hPct: 100 });

  return all.map((el) => {
    if (!selectedIds.includes(el.id)) return el;
    switch (mode) {
      case "left": return { ...el, xPct: r1(ref.xPct) };
      case "centerH": return { ...el, xPct: r1(ref.xPct + (ref.wPct - el.wPct) / 2) };
      case "right": return { ...el, xPct: r1(ref.xPct + ref.wPct - el.wPct) };
      case "top": return { ...el, yPct: r1(ref.yPct) };
      case "centerV": return { ...el, yPct: r1(ref.yPct + (ref.hPct - el.hPct) / 2) };
      case "bottom": return { ...el, yPct: r1(ref.yPct + ref.hPct - el.hPct) };
    }
  });
}

export function distributeElements(
  all: SlideElement[],
  selectedIds: string[],
  mode: DistributeMode,
): SlideElement[] {
  const sel = all.filter((e) => selectedIds.includes(e.id));
  if (sel.length < 3) return all;

  const sorted = [...sel].sort((a, b) => (mode === "horizontal" ? a.xPct - b.xPct : a.yPct - b.yPct));
  const first = sorted[0];
  const last = sorted[sorted.length - 1];
  const spanStart = mode === "horizontal" ? first.xPct : first.yPct;
  const spanEnd = mode === "horizontal" ? last.xPct + last.wPct : last.yPct + last.hPct;
  const totalSize = sorted.reduce((acc, e) => acc + (mode === "horizontal" ? e.wPct : e.hPct), 0);
  const gap = (spanEnd - spanStart - totalSize) / (sorted.length - 1);

  const posMap = new Map<string, number>();
  let cursor = spanStart;
  for (const el of sorted) {
    posMap.set(el.id, r1(cursor));
    cursor += (mode === "horizontal" ? el.wPct : el.hPct) + gap;
  }

  return all.map((el) => {
    const pos = posMap.get(el.id);
    if (pos === undefined) return el;
    return mode === "horizontal" ? { ...el, xPct: pos } : { ...el, yPct: pos };
  });
}
