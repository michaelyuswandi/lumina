import type { SlideElement } from "./types";

export type ExtendedShapeKind =
  | "rect" | "rounded" | "circle" | "pill" | "triangle" | "diamond" | "pentagon" | "hexagon" | "octagon"
  | "line" | "lineArrow" | "arrowRight" | "arrowLeft" | "arrowUp" | "arrowDown" | "doubleArrow"
  | "badge" | "star" | "burst" | "parallelogram" | "speechBubble" | "ring"
  | "cross" | "heart" | "sparkle" | "shield" | "banner" | "cornerFrame";

export type ShapeCategoryId = "basic" | "arrows" | "badges" | "church";

export interface ShapeCatalogItem {
  id: ExtendedShapeKind;
  label: string;
  cat: ShapeCategoryId;
  w?: number;
  h?: number;
}

export const SHAPE_CATEGORIES: ReadonlyArray<{ id: ShapeCategoryId; label: string }> = [
  { id: "basic", label: "Basic" },
  { id: "arrows", label: "Arrows & Lines" },
  { id: "badges", label: "Badges & Callouts" },
  { id: "church", label: "Church & Accent" },
];

export const SHAPE_CATALOG: ReadonlyArray<ShapeCatalogItem> = [
  { id: "rounded", label: "Rounded Box", cat: "basic", w: 46, h: 34 },
  { id: "rect", label: "Rectangle", cat: "basic", w: 46, h: 34 },
  { id: "pill", label: "Pill", cat: "basic", w: 32, h: 12 },
  { id: "circle", label: "Circle / Oval", cat: "basic", w: 22, h: 38 },
  { id: "triangle", label: "Triangle", cat: "basic", w: 24, h: 36 },
  { id: "diamond", label: "Diamond", cat: "basic", w: 22, h: 36 },
  { id: "pentagon", label: "Pentagon", cat: "basic", w: 22, h: 36 },
  { id: "hexagon", label: "Hexagon", cat: "basic", w: 24, h: 36 },
  { id: "octagon", label: "Octagon", cat: "basic", w: 22, h: 36 },
  { id: "line", label: "Line", cat: "arrows", w: 44, h: 2 },
  { id: "lineArrow", label: "Line Arrow", cat: "arrows", w: 36, h: 10 },
  { id: "arrowRight", label: "Arrow Right", cat: "arrows", w: 28, h: 20 },
  { id: "arrowLeft", label: "Arrow Left", cat: "arrows", w: 28, h: 20 },
  { id: "arrowUp", label: "Arrow Up", cat: "arrows", w: 18, h: 32 },
  { id: "arrowDown", label: "Arrow Down", cat: "arrows", w: 18, h: 32 },
  { id: "doubleArrow", label: "Double Arrow", cat: "arrows", w: 34, h: 18 },
  { id: "badge", label: "Chevron Badge", cat: "badges", w: 34, h: 16 },
  { id: "star", label: "5-Point Star", cat: "badges", w: 22, h: 36 },
  { id: "burst", label: "Starburst Seal", cat: "badges", w: 24, h: 40 },
  { id: "parallelogram", label: "Slanted Card", cat: "badges", w: 42, h: 24 },
  { id: "speechBubble", label: "Speech Callout", cat: "badges", w: 36, h: 28 },
  { id: "ring", label: "Hollow Ring", cat: "badges", w: 22, h: 38 },
  { id: "cross", label: "Cross", cat: "church", w: 18, h: 42 },
  { id: "heart", label: "Heart", cat: "church", w: 22, h: 36 },
  { id: "sparkle", label: "4-Point Sparkle", cat: "church", w: 20, h: 34 },
  { id: "shield", label: "Faith Shield", cat: "church", w: 22, h: 38 },
  { id: "banner", label: "Ribbon Banner", cat: "church", w: 46, h: 16 },
  { id: "cornerFrame", label: "Corner Frame", cat: "church", w: 68, h: 52 },
];

export interface ShapeStylePreset {
  id: string;
  label: string;
  swatch: string;
  patch: Partial<SlideElement>;
}

export const SHAPE_STYLE_PRESETS: ReadonlyArray<ShapeStylePreset> = [
  { id: "glass", label: "Glass Card", swatch: "linear-gradient(135deg, rgba(15,23,42,0.72), rgba(51,65,85,0.5))", patch: { fillColor: "rgba(15, 23, 42, 0.58)", fillGradient: null, strokeColor: "rgba(255,255,255,0.22)", strokeWidthPx: 1.5, backdropBlurPx: 14, boxShadow: "medium" } },
  { id: "gold", label: "Gold Accent", swatch: "linear-gradient(135deg, #f59e0b, #fde047)", patch: { fillColor: "#f59e0b", fillGradient: "linear-gradient(135deg, #d97706 0%, #fbbf24 100%)", strokeColor: "#fef3c7", strokeWidthPx: 1.5, backdropBlurPx: 0, boxShadow: "soft" } },
  { id: "dark", label: "Dark Scrim", swatch: "#090d16", patch: { fillColor: "rgba(9, 13, 22, 0.86)", fillGradient: null, strokeColor: "rgba(255,255,255,0.1)", strokeWidthPx: 1, backdropBlurPx: 4, boxShadow: "dramatic" } },
  { id: "outline", label: "Clean Outline", swatch: "transparent", patch: { fillColor: "transparent", fillGradient: null, strokeColor: "#ffffff", strokeWidthPx: 3, backdropBlurPx: 0, boxShadow: "none" } },
  { id: "royal", label: "Royal Blue", swatch: "linear-gradient(135deg, #1d4ed8, #0f172a)", patch: { fillColor: "#1d4ed8", fillGradient: "linear-gradient(135deg, #2563eb 0%, #1e1b4b 100%)", strokeColor: "rgba(147,197,253,0.45)", strokeWidthPx: 1.5, backdropBlurPx: 0, boxShadow: "medium" } },
  { id: "crimson", label: "Crimson", swatch: "linear-gradient(135deg, #be123c, #4c0519)", patch: { fillColor: "#be123c", fillGradient: "linear-gradient(135deg, #e11d48 0%, #4c0519 100%)", strokeColor: "rgba(253,164,175,0.4)", strokeWidthPx: 1.5, backdropBlurPx: 0, boxShadow: "medium" } },
];

const POLYGON_POINTS: Record<string, string> = {
  triangle: "50,4 96,94 4,94",
  diamond: "50,3 97,50 50,97 3,50",
  pentagon: "50,4 96,38 78,94 22,94 4,38",
  hexagon: "25,5 75,5 97,50 75,95 25,95 3,50",
  octagon: "30,4 70,4 96,30 96,70 70,96 30,96 4,70 4,30",
  star: "50,4 63,34 96,38 71,61 78,94 50,77 22,94 29,61 4,38 37,34",
  burst: "50,2 59,18 76,8 76,26 95,25 85,42 98,56 82,65 88,83 70,82 65,98 50,86 35,98 30,82 12,83 18,65 2,56 15,42 5,25 24,26 24,8 41,18",
  arrowRight: "4,30 62,30 62,10 96,50 62,90 62,70 4,70",
  arrowLeft: "96,30 38,30 38,10 4,50 38,90 38,70 96,70",
  arrowUp: "50,4 90,38 70,38 70,96 30,96 30,38 10,38",
  arrowDown: "30,4 70,4 70,62 90,62 50,96 10,62 30,62",
  doubleArrow: "4,50 28,16 28,34 72,34 72,16 96,50 72,84 72,66 28,66 28,84",
  badge: "4,14 86,14 96,50 86,86 4,86 14,50",
  parallelogram: "18,10 96,10 82,90 4,90",
  cross: "39,4 61,4 61,28 88,28 88,48 61,48 61,96 39,96 39,48 12,48 12,28 39,28",
  banner: "2,14 98,14 90,50 98,86 2,86 10,50",
};

const SVG_PATHS: Record<string, string> = {
  speechBubble: "M 14,10 H 86 Q 94,10 94,18 V 64 Q 94,72 86,72 H 40 L 20,92 L 24,72 H 14 Q 6,72 6,64 V 18 Q 6,10 14,10 Z",
  ring: "M 50,4 A 46,46 0 1,0 50,96 A 46,46 0 1,0 50,4 Z M 50,22 A 28,28 0 1,1 50,78 A 28,28 0 1,1 50,22 Z",
  heart: "M 50,90 C 20,68 4,48 4,28 C 4,13 16,4 29,4 C 38,4 46,9 50,17 C 54,9 62,4 71,4 C 84,4 96,13 96,28 C 96,48 80,68 50,90 Z",
  sparkle: "M 50,3 Q 54,46 97,50 Q 54,54 50,97 Q 46,54 3,50 Q 46,46 50,3 Z",
  shield: "M 50,4 L 90,18 V 48 C 90,73 72,88 50,96 C 28,88 10,73 10,48 V 18 Z",
  lineArrow: "M 4,50 H 82 M 72,22 L 94,50 L 72,78",
  cornerFrame: "M 4,26 V 4 H 26 M 74,4 H 96 V 26 M 96,74 V 96 H 74 M 26,96 H 4 V 74",
};

export function isStrokeOnlyShape(kind: string): boolean {
  return kind === "lineArrow" || kind === "cornerFrame";
}

export function isPolygonShape(kind: string): boolean {
  return kind in POLYGON_POINTS || kind in SVG_PATHS;
}

export function shapeSvgPath(kind: string): string | null {
  return SVG_PATHS[kind] ?? null;
}

export function shapeSvgPoints(kind: string): string {
  return POLYGON_POINTS[kind] ?? "0,0 100,0 100,100 0,100";
}

export function strokeDashArray(dash?: string | null, width = 2): string | undefined {
  const w = Math.max(1.5, width);
  if (dash === "dashed") return `${w * 3.2} ${w * 2.2}`;
  if (dash === "dotted") return `${w} ${w * 1.8}`;
  return undefined;
}

export interface ParsedLinearGrad {
  angleDeg: number;
  stops: Array<{ color: string; offset: string }>;
}

export function parseLinearGradientCss(css?: string | null): ParsedLinearGrad | null {
  if (!css || !css.includes("linear-gradient(")) return null;
  const inner = css.slice(css.indexOf("(") + 1, css.lastIndexOf(")"));
  const parts = inner.split(/,(?![^(]*\))/).map((s) => s.trim()).filter(Boolean);
  if (parts.length < 2) return null;
  let angleDeg = 135;
  let startIdx = 0;
  const degMatch = parts[0].match(/^(-?\d+(?:\.\d+)?)deg$/i);
  if (degMatch) {
    angleDeg = Number(degMatch[1]);
    startIdx = 1;
  }
  const colorParts = parts.slice(startIdx);
  if (colorParts.length < 2) return null;
  const stops = colorParts.map((raw, i) => {
    const m = raw.match(/^(.*?)\s+(\d+(?:\.\d+)?%)$/);
    if (m) return { color: m[1].trim(), offset: m[2] };
    return { color: raw, offset: `${Math.round((i / (colorParts.length - 1)) * 100)}%` };
  });
  return { angleDeg, stops };
}

export function tracePolygonOnCanvas(
  ctx: CanvasRenderingContext2D,
  kind: string,
  x: number,
  y: number,
  w: number,
  h: number,
): void {
  const pathStr = SVG_PATHS[kind];
  if (pathStr && typeof Path2D !== "undefined") {
    ctx.save();
    ctx.translate(x, y);
    ctx.scale(w / 100, h / 100);
    ctx.beginPath();
    const p = new Path2D(pathStr);
    ctx.fill(p);
    ctx.restore();
    return;
  }
  const pts = shapeSvgPoints(kind)
    .split(" ")
    .map((pair) => {
      const [px, py] = pair.split(",").map(Number);
      return { x: x + (px / 100) * w, y: y + (py / 100) * h };
    });
  if (pts.length === 0) return;
  ctx.beginPath();
  ctx.moveTo(pts[0].x, pts[0].y);
  for (let i = 1; i < pts.length; i++) ctx.lineTo(pts[i].x, pts[i].y);
  ctx.closePath();
}
